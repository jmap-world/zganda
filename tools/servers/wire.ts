// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * A connection of our own to a line protocol, plain or TLS, and the loop that sends a command and
 * reads the server's answer to its end. The end of an answer is the framing's own: no answer is
 * taken to be complete because the server paused. Every turn's bytes are kept, in order, so a
 * recording can be written from them. A connection that stays silent is closed after a bound, and
 * a connection the server closes before the answer ends is a failure, never a wait.
 */

import { FINDERS, type Framing, NOT_FOUND } from "./framing";
import { type SocketHandler, type TLSOptions, connect, file } from "bun";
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

const IDLE_SECONDS = 30;
const START = 0;
const CLOSED = "the server closed the connection";

/** The bytes a connection has received and not yet handed out, and who waits for more. */
interface Inbox {
  readonly pending: () => Uint8Array;
  readonly take: (end: number) => Uint8Array;
  readonly ended: () => string;
  readonly receive: (bytes: ArrayLike<number>) => void;
  readonly end: (failure: string) => void;
  readonly more: () => Promise<boolean>;
}

const newInbox = (): Inbox => {
  const state = { failure: "", pending: Buffer.alloc(START) };
  const waiters: ((woken: boolean) => void)[] = [];
  const wake = (): void => {
    for (const waiter of waiters.splice(START)) {
      waiter(true);
    }
  };
  return {
    end: (failure: string): void => {
      state.failure ||= failure;
      wake();
    },
    ended: (): string => state.failure,
    more: async (): Promise<boolean> => {
      const { promise, resolve } = Promise.withResolvers<boolean>();
      waiters.push(resolve);
      const woken = await promise;
      return woken;
    },
    pending: (): Uint8Array => state.pending,
    receive: (bytes: ArrayLike<number>): void => {
      state.pending = Buffer.concat([state.pending, Uint8Array.from(bytes)]);
      wake();
    },
    take: (end: number): Uint8Array => {
      const taken = Uint8Array.from(state.pending.subarray(START, end));
      state.pending = state.pending.subarray(end);
      return taken;
    },
  };
};

type Shaken = (failure: string) => void;

/** What the engine's callbacks pass as an error: only its message is read. */
interface Failure {
  readonly message: string;
}

/**
 * The callbacks of one socket. After STARTTLS the plain socket still reports the encrypted bytes
 * it carries, so its callbacks stop feeding the inbox once `live` says the TLS socket has taken
 * over.
 */
const handlers = (inbox: Inbox, shaken: Shaken, live: () => boolean): SocketHandler => ({
  close: (): void => {
    if (live()) {
      inbox.end(CLOSED);
    }
  },
  data: (_socket: unknown, data: ArrayLike<number>): void => {
    if (live()) {
      inbox.receive(data);
    }
  },
  end: (): void => {
    if (live()) {
      inbox.end(CLOSED);
    }
  },
  error: (_socket: unknown, error: Failure): void => {
    if (live()) {
      inbox.end(error.message);
    }
  },
  handshake: (_socket: unknown, success: boolean, authorizationError: Failure | null): void => {
    if (authorizationError !== null) {
      shaken(`TLS: ${authorizationError.message}`);
      return;
    }
    if (success) {
      shaken("");
      return;
    }
    shaken("TLS: the handshake failed");
  },
  timeout: (): void => {
    if (live()) {
      inbox.end(`no answer in ${IDLE_SECONDS} s`);
    }
  },
});

/** The open socket under a line, behind functions, so that STARTTLS can replace it. */
interface Channel {
  readonly inbox: Inbox;
  readonly security: () => "plain" | "tls";
  readonly write: (bytes: ArrayLike<number>) => void;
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

  public async send(bytes: ArrayLike<number>): Promise<void> {
    const copy = Uint8Array.from(bytes);
    this.kept.push({ bytes: copy, direction: "client", security: this.channel.security() });
    this.channel.write(copy);
    await Promise.resolve();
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

/** Refuses with the handshake's failure, if there was one. */
const refuseFailed = (failure: string): void => {
  if (failure !== "") {
    throw new RefusalError(failure);
  }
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

/** Opens a connection to `address`, trusting the authority whose PEM file is at `ca`. */
export const openLine = async (address: Address, ca: string): Promise<Line> => {
  const authority = await file(ca).text();
  const inbox = newInbox();
  const shake = Promise.withResolvers<string>();
  const upgraded = { done: false };
  const socket = await connect({
    hostname: address.host,
    port: address.port,
    socket: handlers(inbox, shake.resolve, () => !upgraded.done),
    tls: tlsFor(address, authority),
  });
  const state = { security: address.security, socket };
  if (address.security === "tls") {
    refuseFailed(await shake.promise);
  }
  state.socket.timeout(IDLE_SECONDS);
  return new Line({
    end: (): void => {
      state.socket.end();
    },
    inbox,
    security: (): "plain" | "tls" => state.security,
    startTls: async (serverName: string): Promise<void> => {
      const handshake = Promise.withResolvers<string>();
      upgraded.done = true;
      const [, secured] = state.socket.upgradeTLS({
        socket: handlers(inbox, handshake.resolve, () => true),
        tls: { ca: authority, serverName },
      });
      refuseFailed(await handshake.promise);
      secured.timeout(IDLE_SECONDS);
      Object.assign(state, { security: "tls", socket: secured });
    },
    write: (bytes: ArrayLike<number>): void => {
      state.socket.write(Uint8Array.from(bytes));
    },
  });
};
