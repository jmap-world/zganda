// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The two byte queues of a connection. The inbox holds what has arrived and not yet been read,
 * and wakes whoever waits for more. The outbox holds what the socket has not yet taken: a socket
 * whose buffer is full takes only part of a write, so the rest is written when it drains, and a
 * send is done only when every byte has been taken.
 */

import { Buffer } from "node:buffer";

const START = 0;

/** The bytes a connection has received and not yet handed out, and who waits for more. */
export interface Inbox {
  readonly pending: () => Uint8Array;
  readonly take: (end: number) => Uint8Array;
  readonly ended: () => string;
  readonly receive: (bytes: ArrayLike<number>) => void;
  readonly end: (failure: string) => void;
  readonly more: () => Promise<boolean>;
}

/** Who waits for a value, all woken at once with the same one. */
interface Waiters<Value> {
  readonly add: (waiter: (value: Value) => void) => void;
  readonly wake: (value: Value) => void;
}

const newWaiters = <Value>(): Waiters<Value> => {
  const waiting: ((value: Value) => void)[] = [];
  return {
    add: (waiter: (value: Value) => void): void => {
      waiting.push(waiter);
    },
    wake: (value: Value): void => {
      for (const waiter of waiting.splice(START)) {
        waiter(value);
      }
    },
  };
};

export const newInbox = (): Inbox => {
  const state = { failure: "", pending: Buffer.alloc(START) };
  const waiters = newWaiters<boolean>();
  return {
    end: (failure: string): void => {
      state.failure ||= failure;
      waiters.wake(true);
    },
    ended: (): string => state.failure,
    more: async (): Promise<boolean> => {
      const { promise, resolve } = Promise.withResolvers<boolean>();
      waiters.add(resolve);
      const woken = await promise;
      return woken;
    },
    pending: (): Uint8Array => state.pending,
    receive: (bytes: ArrayLike<number>): void => {
      state.pending = Buffer.concat([state.pending, Uint8Array.from(bytes)]);
      waiters.wake(true);
    },
    take: (end: number): Uint8Array => {
      const taken = Uint8Array.from(state.pending.subarray(START, end));
      state.pending = state.pending.subarray(end);
      return taken;
    },
  };
};

/**
 * The bytes the socket has not yet taken. `put` resolves with the empty string once every byte
 * queued so far is taken, or with the failure that ended the connection first.
 */
export interface Outbox {
  readonly put: (bytes: ArrayLike<number>) => Promise<string>;
  readonly drained: () => void;
  readonly end: (failure: string) => void;
}

/** An outbox writing through `write`, which returns how many bytes the socket took. */
export const newOutbox = (write: (bytes: ArrayLike<number>) => number): Outbox => {
  const state = { failure: "", tail: Buffer.alloc(START) };
  const waiters = newWaiters<string>();
  const flush = (): void => {
    if (state.tail.length > START) {
      state.tail = state.tail.subarray(Math.max(START, write(state.tail)));
    }
    if (state.tail.length === START) {
      waiters.wake("");
    }
  };
  return {
    drained: flush,
    end: (failure: string): void => {
      state.failure ||= failure;
      waiters.wake(state.failure);
    },
    put: async (bytes: ArrayLike<number>): Promise<string> => {
      if (state.failure !== "") {
        return state.failure;
      }
      const { promise, resolve } = Promise.withResolvers<string>();
      waiters.add(resolve);
      state.tail = Buffer.concat([state.tail, Uint8Array.from(bytes)]);
      flush();
      const failure = await promise;
      return failure;
    },
  };
};
