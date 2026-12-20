// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * A connection of our own to a line protocol, plain or TLS, and the loop that sends a command and
 * reads the server's answer to its end. The end of an answer is the framing's own: no answer is
 * taken to be complete because the server paused. Every turn's bytes are kept, in order, so a
 * recording can be written from them. A connection that stays silent is closed after a bound, and
 * a connection the server closes before the answer ends is a failure, never a wait.
 */

import { FINDERS, type Framing, NOT_FOUND } from "./framing";
import {
  type Hooks,
  IDLE_SECONDS,
  handlers,
  handshakeWithin,
  messageOf,
  refuseFailed,
} from "./sockets";
import { type Inbox, type Outbox, newInbox, newOutbox } from "./queues";
import { type Socket, type TLSOptions, connect, file } from "bun";
import { Buffer } from "node:buffer";
import { RefusalError } from "../lib";

export type { Framing } from "./framing";

export interface Turn {
  readonly direction: "client" | "server";
  readonly security: "plain" | "tls";
  readonly bytes: Uint8Array;
}

/** Where a connection goes, and whether TLS starts with its first byte. */
export interface Address {
  readonly host: string;
  readonly port: number;
  readonly security: "plain" | "tls";
}

const NOTHING = 0;

/** The open socket under a line, behind functions, so that STARTTLS can replace it. */
interface Channel {
  readonly inbox: Inbox;
  readonly security: () => "plain" | "tls";
  readonly write: (bytes: ArrayLike<number>) => Promise<void>;
  readonly startTls: (serverName: string) => Promise<void>;
  readonly end: () => void;
}

/** A connection to a line protocol: send a command, read the answer, keep every turn. */
export class Line {
  private readonly kept: Turn[] = [];
  private readonly channel: Channel;

  public constructor(channel: Channel) {
    this.channel = channel;
  }

  /** Every turn so far, the client's and the server's, in order. */
  public get turns(): readonly Turn[] {
    return this.kept;
  }

  /** How many bytes have arrived that no answer has taken: the part of an answer cut short. */
  public get unread(): number {
    return this.channel.inbox.pending().length;
  }

  /** Sends bytes, and returns once the socket has taken every one of them. */
  public async send(bytes: ArrayLike<number>): Promise<void> {
    const copy = Uint8Array.from(bytes);
    this.kept.push({ bytes: copy, direction: "client", security: this.channel.security() });
    await this.channel.write(copy);
  }

  /** Reads until the framing says the server's answer has ended, and returns its bytes. */
  public async answer(framing: Framing, tag = ""): Promise<Uint8Array> {
    const { inbox } = this.channel;
    const end = this.frameEnd(framing, tag);
    if (end !== NOT_FOUND) {
      const bytes = inbox.take(end);
      this.kept.push({ bytes, direction: "server", security: this.channel.security() });
      return bytes;
    }
    if (inbox.ended() !== "") {
      throw new RefusalError(`${framing}: ${inbox.ended()} before the answer ended`);
    }
    await inbox.more();
    return this.answer(framing, tag);
  }

  /** Where the answer ends in what has arrived, or NOT_FOUND. */
  private frameEnd(framing: Framing, tag: string): number {
    const { inbox } = this.channel;
    const text = Buffer.from(inbox.pending()).toString("latin1");
    return FINDERS[framing](text, inbox.ended() !== "", tag);
  }

  /** Starts TLS on the connection, after the server has agreed to STARTTLS. */
  public async startTls(serverName: string): Promise<void> {
    await this.channel.startTls(serverName);
  }

  public async close(): Promise<void> {
    this.channel.end();
    await Promise.resolve();
  }
}

/** TLS from the first byte when the address asks for it, trusting only the test authority. */
const tlsFor = (address: Address, authority: string): TLSOptions | false => {
  if (address.security === "tls") {
    return { ca: authority };
  }
  return false;
};

/**
 * How a connection to an endpoint starts: in TLS for "tls", and in the clear for "plain" and for
 * "starttls", whose protocol starts TLS later.
 */
export const startsIn = (security: "plain" | "tls" | "starttls"): "plain" | "tls" => {
  if (security === "tls") {
    return "tls";
  }
  return "plain";
};

/** Connects, turning the engine's error for a refused or unreachable address into a refusal. */
const connectTo = async (
  address: Address,
  options: Readonly<{ hooks: Hooks; ca: string }>,
): Promise<Socket<unknown>> => {
  try {
    const socket = await connect({
      hostname: address.host,
      port: address.port,
      socket: handlers(options.hooks),
      tls: tlsFor(address, options.ca),
    });
    return socket;
  } catch (error) {
    throw new RefusalError(`${address.host}:${address.port}: ${messageOf(error)}`);
  }
};

/** Waits for the handshake of a connection that starts in TLS, and refuses if it fails. */
const tlsFromStart = async (
  address: Address,
  handshake: () => Promise<string>,
  close: () => void,
): Promise<void> => {
  if (address.security === "tls") {
    refuseFailed(await handshakeWithin(handshake), close);
  }
};

/** What STARTTLS needs of a connection: its socket, which it replaces, and its queues. */
interface Upgrade {
  readonly current: () => Socket<unknown>;
  readonly replace: (secured: () => Socket<unknown>) => void;
  readonly authority: string;
  readonly inbox: Inbox;
  readonly outbox: Outbox;
}

/** Starts TLS on the socket in use, and refuses unless the handshake succeeds within its bound. */
const upgradeWith =
  (upgrade: Upgrade) =>
  async (serverName: string): Promise<void> => {
    const handshake = Promise.withResolvers<string>();
    const { inbox, outbox } = upgrade;
    const [, secured] = upgrade.current().upgradeTLS({
      socket: handlers({ inbox, live: () => true, outbox, shaken: handshake.resolve }),
      tls: { ca: upgrade.authority, serverName },
    });
    upgrade.replace(() => secured);
    const failure = await handshakeWithin(async () => {
      const outcome = await handshake.promise;
      return outcome;
    });
    refuseFailed(failure, () => {
      secured.end();
    });
    secured.timeout(IDLE_SECONDS);
  };

/** The connection's state: the socket in use and its queues, with how STARTTLS replaces it. */
interface Linked {
  readonly security: () => "plain" | "tls";
  readonly current: () => Socket<unknown>;
  readonly replace: (secured: () => Socket<unknown>) => void;
  readonly inbox: Inbox;
  readonly outbox: Outbox;
  readonly handshake: () => Promise<string>;
}

/** Connects, and returns the connection's state; a connection in TLS has finished its handshake. */
const link = async (address: Address, authority: string): Promise<Linked> => {
  const using = { upgraded: false, write: (_bytes: ArrayLike<number>): number => NOTHING };
  const shake = Promise.withResolvers<string>();
  const inbox = newInbox();
  const outbox = newOutbox((bytes) => using.write(bytes));
  const hooks: Hooks = { inbox, live: () => !using.upgraded, outbox, shaken: shake.resolve };
  const state = {
    security: address.security,
    socket: await connectTo(address, { ca: authority, hooks }),
  };
  using.write = (bytes: ArrayLike<number>): number => state.socket.write(Uint8Array.from(bytes));
  return {
    current: () => state.socket,
    handshake: async (): Promise<string> => {
      const outcome = await shake.promise;
      return outcome;
    },
    inbox,
    outbox,
    replace: (secured: () => Socket<unknown>): void => {
      Object.assign(state, { security: "tls", socket: secured() });
      using.upgraded = true;
    },
    security: () => state.security,
  };
};

/** Opens a connection to `address`, trusting the authority whose PEM file is at `ca`. */
export const openLine = async (address: Address, ca: string): Promise<Line> => {
  const authority = await file(ca).text();
  const linked = await link(address, authority);
  const { current, inbox, outbox } = linked;
  await tlsFromStart(address, linked.handshake, () => {
    current().end();
  });
  current().timeout(IDLE_SECONDS);
  return new Line({
    end: (): void => {
      current().end();
    },
    inbox,
    security: linked.security,
    startTls: upgradeWith({ authority, current, inbox, outbox, replace: linked.replace }),
    write: async (bytes: ArrayLike<number>): Promise<void> => {
      const failure = await outbox.put(bytes);
      if (failure !== "") {
        throw new RefusalError(`sending: ${failure}`);
      }
    },
  });
};
