// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Where each break of an exchange falls, and whether what followed was what the break should
 * cause. A break is placed by the byte count Toxiproxy's `limit_data` counts on one stream of one
 * connection, so every offset is a sum of known lengths: the bytes the client sends and the
 * bytes the server answered when the same exchange ran whole through the proxy. Nothing here
 * opens a connection.
 */

/** `upstream` carries the client's bytes to the server, `downstream` the server's answers. */
export type Stream = "upstream" | "downstream";

export interface Toxic {
  readonly type: "limit_data" | "reset_peer" | "slow_close";
  readonly stream: Stream;
  readonly attributes: Readonly<Record<string, number>>;
}

/** What a proxy is set to before the first connection: on or off, and its toxics in order. */
export interface Fault {
  readonly enabled: boolean;
  readonly toxics: readonly Toxic[];
}

/**
 * How the connection ended for the client: refused, reset, closed before the answer it waited
 * for ended, silent past its bound, answered with a refusal of the server's own, or every step
 * done.
 */
export type Ending = "refused" | "reset" | "closed" | "stalled" | "rejected" | "whole";

/** What the client saw: how it ended, at which step, and the bytes of that step's answer. */
export interface Observation {
  readonly ending: Ending;
  readonly step: string;
  readonly received: number;
  /**
   * For an exchange that ended whole: how long the server took to close after its answer, or
   * NOT_TIMED where the exchange has no step that waits for the server's close.
   */
  readonly closeMilliseconds: number;
}

/** What a break should cause, and whether the server should have acted on the request. */
export interface Expected {
  readonly ending: Ending;
  readonly step: string;
  readonly received: number;
  readonly acted: boolean;
}

export interface BreakPoint {
  readonly point: string;
  readonly fault: Fault;
  readonly expected: Expected;
}

/** One break as `faults` prints it and the live tier reads it. */
export interface BreakResult {
  readonly exchange: string;
  readonly point: string;
  readonly fault: string;
  readonly seen: string;
  readonly acted: string;
  readonly ok: boolean;
}

/** How long the slow close of the last row holds the connection open after the response. */
export const SLOW_CLOSE_MILLISECONDS = 2000;
const HALF = 2;
const NONE = 0;
/** A received count that any count matches, where the place of a cut in TLS is not known. */
export const RECEIVED_ANY = -1;

/** The time to the close of an exchange that does not wait for the server to close. */
export const NOT_TIMED = -1;
/** The step of an exchange before any byte is exchanged. */
export const CONNECT = "connect";
/** The step of an HTTP exchange that reads the response. */
export const RESPONSE = "the response";
/** The last step of an exchange that ended whole. */
export const END = "end";

const ON: Fault = { enabled: true, toxics: [] };

const cutAt = (stream: Stream, bytes: number): Toxic => ({
  attributes: { bytes },
  stream,
  type: "limit_data",
});

const cut = (stream: Stream, bytes: number): Fault => ({
  enabled: true,
  toxics: [cutAt(stream, bytes)],
});

/** A byte inside an answer or a command, so that a cut there falls part-way through it. */
export const partWay = (length: number): number => Math.floor(length / HALF);

/** The exchange run whole through the proxy, which gives the lengths of the other rows. */
export const unbroken = (acted: boolean): BreakPoint => ({
  expected: { acted, ending: "whole", received: NONE, step: END },
  fault: ON,
  point: "unbroken",
});

/** The JMAP call's two lengths in bytes, the request as sent and the response as answered. */
export interface HttpLengths {
  readonly request: number;
  readonly response: number;
}

/** The six break points of an HTTP request that changes the server, each at a protocol point. */
export const httpBreaks = (lengths: HttpLengths): BreakPoint[] => [
  {
    expected: { acted: false, ending: "refused", received: NONE, step: CONNECT },
    fault: { enabled: false, toxics: [] },
    point: "before the connection is accepted",
  },
  {
    expected: { acted: false, ending: "reset", received: NONE, step: RESPONSE },
    fault: {
      enabled: true,
      toxics: [{ attributes: { timeout: NONE }, stream: "upstream", type: "reset_peer" }],
    },
    point: "accepted, before any request byte",
  },
  {
    expected: { acted: false, ending: "closed", received: NONE, step: RESPONSE },
    fault: cut("upstream", partWay(lengths.request)),
    point: "part-way through the request",
  },
  {
    expected: { acted: true, ending: "closed", received: NONE, step: RESPONSE },
    fault: cut("downstream", NONE),
    point: "the whole request delivered, no byte of the response",
  },
  {
    expected: {
      acted: true,
      ending: "closed",
      received: partWay(lengths.response),
      step: RESPONSE,
    },
    fault: cut("downstream", partWay(lengths.response)),
    point: "part-way through the response",
  },
  {
    expected: { acted: true, ending: "whole", received: NONE, step: END },
    fault: {
      enabled: true,
      toxics: [
        cutAt("downstream", lengths.response),
        {
          attributes: { delay: SLOW_CLOSE_MILLISECONDS },
          stream: "downstream",
          type: "slow_close",
        },
      ],
    },
    point: "the whole response, then no close",
  },
];

/**
 * The plain text before STARTTLS of a line protocol: the server's greeting, its answer to the
 * first command and its answer to STARTTLS, and the first command as the client sends it.
 */
export interface PlainLengths {
  readonly greeting: number;
  readonly command: number;
  readonly answer: number;
  readonly starttls: number;
}

/** The names of the steps of a line exchange where its plain-text breaks fall. */
export interface PlainSteps {
  readonly greeting: string;
  readonly command: string;
  readonly handshake: string;
}

/** The server's plain-text bytes up to and with its answer to STARTTLS. */
export const plainEnd = (lengths: PlainLengths): number =>
  lengths.greeting + lengths.answer + lengths.starttls;

/**
 * The breaks of a line protocol that fall in the plain text before STARTTLS, at protocol points.
 * A server that speaks first is cut on the stream towards the client; the command on the stream
 * towards the server. Nothing in these rows reaches the point where the server acts.
 */
export const plainBreaks = (lengths: PlainLengths, steps: PlainSteps): BreakPoint[] => [
  {
    expected: { acted: false, ending: "refused", received: NONE, step: CONNECT },
    fault: { enabled: false, toxics: [] },
    point: "before the connection is accepted",
  },
  {
    expected: { acted: false, ending: "closed", received: NONE, step: steps.greeting },
    fault: cut("downstream", NONE),
    point: "before the greeting",
  },
  {
    expected: {
      acted: false,
      ending: "closed",
      received: partWay(lengths.greeting),
      step: steps.greeting,
    },
    fault: cut("downstream", partWay(lengths.greeting)),
    point: "part-way through the greeting",
  },
  {
    expected: { acted: false, ending: "closed", received: NONE, step: steps.command },
    fault: cut("upstream", partWay(lengths.command)),
    point: `part-way through ${steps.command}`,
  },
  {
    expected: { acted: false, ending: "closed", received: RECEIVED_ANY, step: steps.handshake },
    fault: cut("downstream", plainEnd(lengths)),
    point: "after the answer to STARTTLS",
  },
];

/** A cut by byte count on the stream towards the client, anywhere in the encrypted part. */
export const tlsCut = (bytes: number): Fault => cut("downstream", bytes);
