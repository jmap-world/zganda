// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import {
  type BreakPoint,
  CONNECT,
  END,
  type Observation,
  RESPONSE,
  SLOW_CLOSE_MILLISECONDS,
  type Toxic,
  httpBreaks,
  plainBreaks,
  plainEnd,
} from "./breaks";
import { asExpected, endingOf, faultText, scanCuts, windowOf } from "./verdicts";
import { describe, expect, test } from "bun:test";

const REQUEST = 400;
const RESPONSE_LENGTH = 650;
const GREETING = 120;
const COMMAND = 15;
const ANSWER = 140;
const STARTTLS = 34;
const NONE = 0;
const ONE_MORE = 1;
const SIX = 6;
const SCAN_FROM = 10;
const SCAN_STEP = 4;
const SCAN_TO = 22;
const WINDOW_LOW = 110;
const WINDOW_HIGH = 120;
const BELOW_WINDOW = 100;
const ABOVE_WINDOW = 130;

const lengths = { request: REQUEST, response: RESPONSE_LENGTH };
const plain = { answer: ANSWER, command: COMMAND, greeting: GREETING, starttls: STARTTLS };
const steps = {
  command: "a1 CAPABILITY",
  greeting: "the greeting",
  handshake: "the TLS handshake",
};

/** The break of the list named `point`; a test fails if the list has none of that name. */
const named = (points: readonly BreakPoint[], point: string): BreakPoint => {
  const found = points.find((each) => each.point === point);
  if (typeof found !== "object") {
    throw new TypeError(`no break named ${point}`);
  }
  return found;
};

/** The first toxic of a break; a test fails if the break has none. */
const firstToxic = (point: BreakPoint): Toxic => {
  const [toxic] = point.fault.toxics;
  if (typeof toxic !== "object") {
    throw new TypeError(`${point.point} has no toxic`);
  }
  return toxic;
};

/** The byte count of the first toxic of a break. */
const bytesOf = (point: BreakPoint): number => firstToxic(point).attributes["bytes"] ?? NONE;

const seen = (fields: Readonly<Partial<Observation>>): Observation => ({
  closeMilliseconds: fields.closeMilliseconds ?? NONE,
  ending: fields.ending ?? "closed",
  received: fields.received ?? NONE,
  step: fields.step ?? RESPONSE,
});

describe("the breaks of an HTTP request", () => {
  const points = httpBreaks(lengths);

  test("there is one break for each of the six points", () => {
    expect(points).toHaveLength(SIX);
  });

  test("the refused connection is a disabled proxy with no toxic", () => {
    const point = named(points, "before the connection is accepted");
    expect(point.fault).toEqual({ enabled: false, toxics: [] });
  });

  test("a request is cut on the stream towards the server, inside the request", () => {
    const point = named(points, "part-way through the request");
    expect(firstToxic(point).stream).toBe("upstream");
    expect(bytesOf(point)).toBeGreaterThan(NONE);
    expect(bytesOf(point)).toBeLessThan(REQUEST);
  });

  test("a delivered request with its response lost is a cut towards the client at zero", () => {
    const point = named(points, "the whole request delivered, no byte of the response");
    expect(point.fault.toxics).toEqual([
      { attributes: { bytes: 0 }, stream: "downstream", type: "limit_data" },
    ]);
    expect(point.expected.acted).toBe(true);
  });

  test("a response cut part-way expects the bytes before the cut to arrive", () => {
    const point = named(points, "part-way through the response");
    expect(point.expected.received).toBe(bytesOf(point));
    expect(bytesOf(point)).toBeLessThan(RESPONSE_LENGTH);
  });

  test("the whole response is cut at its length and then closed slowly, in that order", () => {
    const point = named(points, "the whole response, then no close");
    expect(point.fault.toxics.map((toxic) => toxic.type)).toEqual(["limit_data", "slow_close"]);
    expect(bytesOf(point)).toBe(RESPONSE_LENGTH);
  });
});

describe("the breaks of a line protocol before STARTTLS", () => {
  const points = plainBreaks(plain, steps);

  test("the cut after the answer to STARTTLS falls after every plain byte of the server", () => {
    expect(plainEnd(plain)).toBe(GREETING + ANSWER + STARTTLS);
    expect(bytesOf(named(points, "after the answer to STARTTLS"))).toBe(plainEnd(plain));
  });

  test("a cut part-way through the greeting falls inside it", () => {
    const bytes = bytesOf(named(points, "part-way through the greeting"));
    expect(bytes).toBeGreaterThan(NONE);
    expect(bytes).toBeLessThan(GREETING);
  });

  test("a cut part-way through the command is on the stream towards the server", () => {
    const point = named(points, "part-way through a1 CAPABILITY");
    expect(firstToxic(point).stream).toBe("upstream");
    expect(bytesOf(point)).toBeLessThan(COMMAND);
  });

  test("no plain break expects the server to act", () => {
    expect(points.every((point) => !point.expected.acted)).toBe(true);
  });
});

describe("the scan of the encrypted part", () => {
  test("the cuts step from the start up to and not including the end", () => {
    const cuts = scanCuts({ from: SCAN_FROM, step: SCAN_STEP, to: SCAN_TO });
    expect(cuts).toEqual([SCAN_FROM, SCAN_FROM + SCAN_STEP, SCAN_TO - SCAN_STEP]);
  });

  test("an empty span has no cuts", () => {
    expect(scanCuts({ from: SCAN_TO, step: SCAN_STEP, to: SCAN_TO })).toEqual([]);
  });

  test("the window spans the cuts where the client failed and the message was delivered", () => {
    const window = windowOf([
      { accepted: false, bytes: BELOW_WINDOW, delivered: false },
      { accepted: false, bytes: WINDOW_HIGH, delivered: true },
      { accepted: false, bytes: WINDOW_LOW, delivered: true },
      { accepted: true, bytes: ABOVE_WINDOW, delivered: true },
    ]);
    expect(window).toEqual({ found: true, from: WINDOW_LOW, to: WINDOW_HIGH });
  });

  test("no cut that both failed for the client and delivered gives no window", () => {
    const window = windowOf([{ accepted: true, bytes: ABOVE_WINDOW, delivered: true }]);
    expect(window.found).toBe(false);
  });
});

describe("how the client's failure reads", () => {
  test("a refused connection reads as refused", () => {
    expect(endingOf("192.0.2.1:4000: Failed to connect")).toBe("refused");
  });

  test("a reset reads as reset", () => {
    expect(
      endingOf("http: ECONNRESET: connection reset by peer, read before the answer ended"),
    ).toBe("reset");
  });

  test("a silence past the bound reads as stalled", () => {
    expect(endingOf("imap: no answer in 30 s before the answer ended")).toBe("stalled");
  });

  test("an ordinary close reads as closed", () => {
    expect(endingOf("smtp: the server closed the connection before the answer ended")).toBe(
      "closed",
    );
  });
});

describe("whether a break did what it should", () => {
  const points = httpBreaks(lengths);

  test("a delivered request is as expected only if the server acted on it", () => {
    const point = named(points, "the whole request delivered, no byte of the response");
    expect(asExpected(point, seen({}), true)).toBe(true);
    expect(asExpected(point, seen({}), false)).toBe(false);
  });

  test("a response cut part-way is not as expected with another count of bytes", () => {
    const point = named(points, "part-way through the response");
    const exact = seen({ received: bytesOf(point) });
    const more = seen({ received: bytesOf(point) + ONE_MORE });
    expect(asExpected(point, exact, true)).toBe(true);
    expect(asExpected(point, more, true)).toBe(false);
  });

  test("a slow close that closed at once is not as expected", () => {
    const point = named(points, "the whole response, then no close");
    const held = seen({ closeMilliseconds: SLOW_CLOSE_MILLISECONDS, ending: "whole", step: END });
    expect(asExpected(point, held, true)).toBe(true);
    const atOnce = seen({ ending: "whole", step: END });
    expect(asExpected(point, atOnce, true)).toBe(false);
  });

  test("a refusal at the connection is as expected for a disabled proxy", () => {
    const point = named(points, "before the connection is accepted");
    const refused = seen({ ending: "refused", step: CONNECT });
    expect(asExpected(point, refused, false)).toBe(true);
  });
});

describe("a fault in words", () => {
  test("a disabled proxy says so", () => {
    expect(faultText({ enabled: false, toxics: [] })).toBe("proxy disabled");
  });

  test("toxics are named in order with their streams and attributes", () => {
    const point = named(httpBreaks(lengths), "the whole response, then no close");
    expect(faultText(point.fault)).toBe(
      `limit_data downstream bytes=${RESPONSE_LENGTH}, then slow_close downstream delay=${SLOW_CLOSE_MILLISECONDS}`,
    );
  });
});
