// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Whether a break did what it should: how the client's failure reads, whether what it saw and
 * what the server did match the break's expectation, and where, in a scan of cuts across the
 * encrypted part of a submission, the client reported a failure and the message was delivered.
 * Also each break and outcome in words, as `faults` prints them.
 */

import {
  type BreakPoint,
  type BreakResult,
  type Ending,
  type Expected,
  type Fault,
  NOT_TIMED,
  type Observation,
  RECEIVED_ANY,
} from "./breaks";

/** The least delay before the close that shows the slow close held it, allowing for timers. */
const SLOW_CLOSE_SEEN = 1500;
const NONE = 0;
const LAST = -1;

/**
 * The byte counts a scan of the window tries: every `step` bytes from `from` up to, and not
 * including, `to`.
 */
export const scanCuts = (span: Readonly<{ from: number; to: number; step: number }>): number[] =>
  Array.from({ length: Math.max(NONE, Math.ceil((span.to - span.from) / span.step)) }).map(
    (_unused, index) => span.from + index * span.step,
  );

/** One try of the scan: where it was cut, whether the client saw success, and the delivery. */
export interface WindowTry {
  readonly bytes: number;
  readonly accepted: boolean;
  readonly delivered: boolean;
}

/** The lowest and highest cut at which the client reported a failure and the server delivered. */
export interface Window {
  readonly found: boolean;
  readonly from: number;
  readonly to: number;
}

/**
 * The window of the tries. `found` is false where no try failed for the client and was
 * delivered all the same.
 */
export const windowOf = (tries: readonly WindowTry[]): Window => {
  const inside = tries.filter((each) => !each.accepted && each.delivered).map((each) => each.bytes);
  if (inside.length === NONE) {
    return { found: false, from: NONE, to: NONE };
  }
  return { found: true, from: Math.min(...inside), to: Math.max(...inside) };
};

/** How the failure the client met reads, as one of the endings. */
export const endingOf = (message: string): Ending => {
  if (/ECONNREFUSED|Failed to connect|refused/iu.test(message)) {
    return "refused";
  }
  if (/ECONNRESET|reset by peer/iu.test(message)) {
    return "reset";
  }
  if (/no answer in|no handshake in/u.test(message)) {
    return "stalled";
  }
  return "closed";
};

/** What the client saw, in words. */
export const seenText = (seen: Observation): string => {
  if (seen.ending === "whole") {
    if (seen.closeMilliseconds === NOT_TIMED) {
      return "every step answered";
    }
    return `every step answered; the server closed ${seen.closeMilliseconds} ms after its answer`;
  }
  if (seen.ending === "refused") {
    return "the connection was refused";
  }
  return `${seen.ending} at ${seen.step}, with ${seen.received} bytes of its answer`;
};

const receivedAsExpected = (expected: Expected, seen: Observation): boolean =>
  expected.received === RECEIVED_ANY || expected.received === seen.received;

/**
 * Whether the row whose last toxic is a slow close kept the connection open for it. Every other
 * row that ends whole is closed by the server at once, and is not timed.
 */
const closeAsExpected = (fault: Fault, seen: Observation): boolean => {
  const last = fault.toxics.at(LAST);
  if (typeof last !== "object" || last.type !== "slow_close") {
    return true;
  }
  return seen.closeMilliseconds >= SLOW_CLOSE_SEEN;
};

/** Whether the client saw what the break should cause, and the server did as expected. */
export const asExpected = (point: BreakPoint, seen: Observation, acted: boolean): boolean =>
  seen.ending === point.expected.ending &&
  seen.step === point.expected.step &&
  receivedAsExpected(point.expected, seen) &&
  closeAsExpected(point.fault, seen) &&
  acted === point.expected.acted;

/** A fault in words: off, or each toxic with its stream and attributes, in order. */
export const faultText = (fault: Fault): string => {
  if (!fault.enabled) {
    return "proxy disabled";
  }
  if (fault.toxics.length === NONE) {
    return "no toxic";
  }
  return fault.toxics
    .map((toxic) => {
      const attributes = Object.keys(toxic.attributes)
        .map((key) => `${key}=${toxic.attributes[key] ?? ""}`)
        .join(" ");
      return `${toxic.type} ${toxic.stream} ${attributes}`;
    })
    .join(", then ");
};

export const yesNo = (value: boolean): string => {
  if (value) {
    return "yes";
  }
  return "no";
};

/** A break and its outcome as one result: what the client saw and what the server did. */
export const resultOf = (
  exchange: string,
  point: BreakPoint,
  outcome: Readonly<{ seen: Observation; acted: boolean; actedText: string }>,
): BreakResult => ({
  acted: outcome.actedText,
  exchange,
  fault: faultText(point.fault),
  ok: asExpected(point, outcome.seen, outcome.acted),
  point: point.point,
  seen: seenText(outcome.seen),
});
