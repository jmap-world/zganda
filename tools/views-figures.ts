// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The figures of the record `just measure-views` writes, worked out from what the views benchmark
 * appended to its samples file: the median and the slowest call of each scenario, and the five
 * limits the work is judged on. Nothing here reads a file or runs a command, so that a test can
 * give it the lines of a run it made up.
 *
 * Every time in a record is in milliseconds. A call is timed twice: to the arrival of the last
 * item the change owes (`toLast`, which the lines are judged on) and to the return of the call
 * that made the change (`toReturn`), which may be longer or shorter, since a view's work can be
 * over before the commit returns.
 */

import type { Call, Spread } from "./views-samples";

const NONE = 0;
const NEXT = 1;
const HALF = 2;
const MILLISECONDS = 1000;

/** What a record says of one scenario, in milliseconds. */
export interface Scenario {
  readonly calls: number;
  /** The median of the items a view was sent and of the identifiers its resets carried. */
  readonly listed: number;
  readonly name: string;
  readonly offers: number;
  readonly toLast: { readonly median: number; readonly slowest: number };
  readonly toReturn: { readonly median: number };
}

/** A scenario shown beside a limit, which the limit does not judge. */
export interface Beside {
  readonly median: number;
  readonly name: string;
}

/** One of the five limits. `median` is absent when the run did not measure it. */
export interface Line {
  readonly beside: readonly Beside[];
  readonly limit: number;
  readonly median?: number;
  readonly name: string;
  /** The scenarios whose medians the line is judged on, the largest of them. */
  readonly of: readonly string[];
  readonly unit: string;
  readonly within?: boolean;
}

/** The medians of the time the store's calls took in two sets of loads, and what they come to. */
export interface LoadComparison {
  readonly base: number;
  readonly head: number;
  readonly ratio: number;
  readonly runs: { readonly base: number; readonly head: number };
}

/** The median of numbers; the mean of the two in the middle when there is an even number. */
export const median = (values: readonly number[]): number => {
  const sorted = values.toSorted((first, second) => first - second);
  const middle = Math.floor(sorted.length / HALF);
  const upper = sorted.at(middle) ?? Number.NaN;
  if (sorted.length % HALF === NONE) {
    return ((sorted.at(middle - NEXT) ?? Number.NaN) + upper) / HALF;
  }
  return upper;
};

/** The largest of numbers, or NaN for none. */
export const slowest = (values: readonly number[]): number => {
  if (values.length === NONE) {
    return Number.NaN;
  }
  return Math.max(...values);
};

/** The nanoseconds in a millisecond, to which the times of a record are rounded. */
const NANOSECONDS = 1_000_000;

/** Seconds as milliseconds, rounded to the nanosecond, as a clock gives no finer time. */
const milliseconds = (seconds: number): number =>
  Math.round(seconds * MILLISECONDS * NANOSECONDS) / NANOSECONDS;

/** The scenario a call made alone and the runs of many calls under one name make together. */
const spreadScenario = (name: string, runs: readonly Spread[]): Scenario => ({
  calls: runs.reduce((sum, run) => sum + run.samples, NONE),
  listed: NONE,
  name,
  offers: NONE,
  toLast: {
    median: milliseconds(median(runs.map((run) => run.median))),
    slowest: milliseconds(slowest(runs.map((run) => run.slowest))),
  },
  toReturn: { median: milliseconds(median(runs.map((run) => run.median))) },
});

/**
 * The scenarios of `calls` and of `spreads`, each with its median and slowest, in the order first
 * met. A name several runs of many calls were made under has the median of their medians and the
 * slowest of their slowest.
 */
export const scenariosOf = (calls: readonly Call[], spreads: readonly Spread[]): Scenario[] => {
  const single = [...new Set(calls.map((call) => call.scenario))].map((name) => {
    const each = calls.filter((call) => call.scenario === name);
    return {
      calls: each.length,
      listed: median(each.map((call) => call.listed)),
      name,
      offers: median(each.map((call) => call.offers)),
      toLast: {
        median: milliseconds(median(each.map((call) => call.toLast))),
        slowest: milliseconds(slowest(each.map((call) => call.toLast))),
      },
      toReturn: { median: milliseconds(median(each.map((call) => call.toReturn))) },
    };
  });
  const many = [...new Set(spreads.map((run) => run.scenario))].map((name) =>
    spreadScenario(
      name,
      spreads.filter((run) => run.scenario === name),
    ),
  );
  return [...single, ...many];
};

/** The largest median, in milliseconds, among the named scenarios; NaN unless all were run. */
const largestMedian = (scenarios: readonly Scenario[], names: readonly string[]): number => {
  const medians = scenarios
    .filter((each) => names.includes(each.name))
    .map((each) => each.toLast.median);
  if (medians.length !== names.length) {
    return Number.NaN;
  }
  return slowest(medians);
};

/** What a line is judged on. */
interface Judged {
  readonly beside: readonly Beside[];
  /** The figure, or NaN when the run did not measure it. */
  readonly figure: number;
  readonly limit: number;
  readonly name: string;
  readonly of: readonly string[];
  readonly unit: string;
}

/** A line of a measured figure against its limit. */
const lineOf = ({ beside, figure, limit, name, of, unit }: Judged): Line => {
  if (Number.isNaN(figure)) {
    return { beside, limit, name, of, unit };
  }
  return { beside, limit, median: figure, name, of, unit, within: figure <= limit };
};

/**
 * The first write after a store is opened makes its log and flushes twice, which every other
 * scenario that writes leaves out of its time. It is shown beside the limit on absorbing one
 * change, which it is not judged by.
 */
const FIRST_WRITE = ["absorb/flag_first_write"];

/** The medians of the named scenarios that were run, to show beside a limit. */
const besideOf = (scenarios: readonly Scenario[], names: readonly string[]): Beside[] =>
  scenarios
    .filter((each) => names.includes(each.name))
    .map((each) => ({ median: each.toLast.median, name: each.name }));

/** The ratio of two sets of loads' medians; no comparison, an empty list, for a set with no load. */
export const compareLoads = (
  base: readonly number[],
  head: readonly number[],
): readonly LoadComparison[] => {
  if (base.length === NONE || head.length === NONE) {
    return [];
  }
  const [baseMedian, headMedian] = [median(base), median(head)];
  return [
    {
      base: baseMedian,
      head: headMedian,
      ratio: headMedian / baseMedian,
      runs: { base: base.length, head: head.length },
    },
  ];
};

/**
 * Whether every load report, of both sets, was made the same way. The kind of a report is the text
 * that names the settings of its load that change the time (one mailbox or many, the indexes
 * made after or at once, every commit forced or not), so that two sets that differ in one are not
 * taken for two sets that differ in the counts.
 */
export const sameLoading = (base: readonly string[], head: readonly string[]): boolean =>
  new Set([...base, ...head]).size === NEXT;

/** The ratio of a comparison, or NaN when the run made none. */
const ratioOf = (loads: readonly LoadComparison[]): number => {
  const [first] = loads;
  if (typeof first !== "object") {
    return Number.NaN;
  }
  const { ratio } = first;
  return ratio;
};

/** The limits, in the order they are fixed: milliseconds, a ratio, then milliseconds. */
const OPENING_MS = 250;
const ABSORBING_MS = 16;
const COUNTS_MS = 16;
const LOAD_RATIO = 1.1;
const BEGIN_MS = 1;

/** The plain list opened in each direction, the file just opened and warm. */
const OPENINGS = [
  "open/plain_ascending/cold",
  "open/plain_ascending/warm",
  "open/plain_descending/cold",
  "open/plain_descending/warm",
];

/** One message changed, arriving or destroyed, with the plain list and with the sparse test. */
const ABSORBINGS = [
  "absorb/flag/plain",
  "absorb/flag/sparse",
  "absorb/arrival/plain",
  "absorb/arrival/sparse",
  "absorb/destroy/plain",
  "absorb/destroy/sparse",
];

/** A hundred counts open, and one change made. */
const COUNTS = ["count/absorb_100"];

/** A snapshot begun on a store just opened and on one that is warm. */
const BEGINS = ["place/begin_just_opened", "place/begin_warm"];

/**
 * The five limits, each judged by the largest median of the scenarios it names:
 * the least favourable way to read "the median", so that a line is not met by choosing the kinder
 * list or direction. The fourth is the ratio of the medians of the time the store's calls took to
 * load a million messages with the counts kept and without them.
 */
export const linesOf = (
  scenarios: readonly Scenario[],
  loads: readonly LoadComparison[],
): Line[] => [
  lineOf({
    beside: [],
    figure: largestMedian(scenarios, OPENINGS),
    limit: OPENING_MS,
    name: "opening the plain list",
    of: OPENINGS,
    unit: "ms",
  }),
  lineOf({
    beside: besideOf(scenarios, FIRST_WRITE),
    figure: largestMedian(scenarios, ABSORBINGS),
    limit: ABSORBING_MS,
    name: "absorbing one changed message",
    of: ABSORBINGS,
    unit: "ms",
  }),
  lineOf({
    beside: [],
    figure: largestMedian(scenarios, COUNTS),
    limit: COUNTS_MS,
    name: "absorbing a change with a hundred counts open",
    of: COUNTS,
    unit: "ms",
  }),
  lineOf({
    beside: [],
    figure: ratioOf(loads),
    limit: LOAD_RATIO,
    name: "keeping the counts while loading",
    of: ["load"],
    unit: "ratio",
  }),
  lineOf({
    beside: [],
    figure: largestMedian(scenarios, BEGINS),
    limit: BEGIN_MS,
    name: "beginning one snapshot",
    of: BEGINS,
    unit: "ms",
  }),
];
