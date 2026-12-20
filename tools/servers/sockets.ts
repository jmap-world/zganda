// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The callbacks of a line's socket and the bounds on waiting for it. Whatever ends the connection
 * (the server closing it, an error, a silence longer than the bound) ends every wait at once:
 * the read of an answer, a send whose bytes are not all taken, and a TLS handshake. A handshake
 * that neither succeeds nor fails is given up after its own bound.
 */

import type { Inbox, Outbox } from "./queues";
import { clearTimeout, setTimeout } from "node:timers";
import { RefusalError } from "../lib";
import type { SocketHandler } from "bun";

export const IDLE_SECONDS = 30;
const HANDSHAKE_SECONDS = 20;
const MILLISECONDS = 1000;
const CLOSED = "the server closed the connection";

export type Shaken = (failure: string) => void;

/** What the engine's callbacks pass as an error: only its message is read. */
interface Failure {
  readonly message: string;
}

/** Where one socket's callbacks report to. */
export interface Hooks {
  readonly inbox: Inbox;
  readonly outbox: Outbox;
  readonly shaken: Shaken;
  /** False once the socket is replaced by a TLS socket. */
  readonly live: () => boolean;
}

/** Ends the connection with a failure: no answer, no send and no handshake waits any longer. */
const fail = (hooks: Hooks, failure: string): void => {
  hooks.shaken(failure);
  if (hooks.live()) {
    hooks.inbox.end(failure);
    hooks.outbox.end(failure);
  }
};

/**
 * The callbacks of one socket. After STARTTLS the plain socket still reports the encrypted bytes
 * it carries, so its callbacks stop feeding the queues once `live` says the TLS socket has taken
 * over.
 */
export const handlers = (hooks: Hooks): SocketHandler => ({
  /*
   * A connection the peer resets is reported here alone, with the error, and not through
   * `error`; its message is kept so that a reset can be told from an ordinary close.
   */
  close: (_socket: unknown, error?: Failure): void => {
    if (typeof error === "object") {
      fail(hooks, error.message);
      return;
    }
    fail(hooks, CLOSED);
  },
  data: (_socket: unknown, data: ArrayLike<number>): void => {
    if (hooks.live()) {
      hooks.inbox.receive(data);
    }
  },
  drain: (): void => {
    if (hooks.live()) {
      hooks.outbox.drained();
    }
  },
  end: (): void => {
    fail(hooks, CLOSED);
  },
  error: (_socket: unknown, error: Failure): void => {
    fail(hooks, error.message);
  },
  handshake: (_socket: unknown, success: boolean, authorizationError: Failure | null): void => {
    if (authorizationError !== null) {
      hooks.shaken(`TLS: ${authorizationError.message}`);
      return;
    }
    if (success) {
      hooks.shaken("");
      return;
    }
    hooks.shaken("TLS: the handshake failed");
  },
  timeout: (): void => {
    fail(hooks, `no answer in ${IDLE_SECONDS} s`);
  },
});

/** The handshake's outcome, or a failure once the bound has passed without one. */
export const handshakeWithin = async (handshake: () => Promise<string>): Promise<string> => {
  const bound = Promise.withResolvers<string>();
  const timer = setTimeout(() => {
    bound.resolve(`TLS: no handshake in ${HANDSHAKE_SECONDS} s`);
  }, HANDSHAKE_SECONDS * MILLISECONDS);
  const outcome = await Promise.race([handshake(), bound.promise]);
  clearTimeout(timer);
  return outcome;
};

/** Refuses with the handshake's failure, if there was one, and closes the socket. */
export const refuseFailed = (failure: string, close: () => void): void => {
  if (failure !== "") {
    close();
    throw new RefusalError(failure);
  }
};

/** The message of anything thrown. */
export const messageOf = (error: unknown): string => {
  if (error instanceof Error) {
    return error.message;
  }
  return String(error);
};
