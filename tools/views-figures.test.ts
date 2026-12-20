// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import {
  type Line,
  compareLoads,
  linesOf,
  median,
  sameLoading,
  scenariosOf,
} from "./views-figures";
import { describe, expect, test } from "bun:test";
import { parseSamples } from "./views-samples";

/** A number written as text, so that a test of figures is not read as a list of magic numbers. */
const figure = Number;

/** A list of numbers written as comma-separated text. */
const numbers = (written: string): number[] => written.split(",").map(Number);

/** The first of some objects, which a test has made sure are there. */
const first = <Item extends object>(items: readonly Item[]): Item => {
  const [found] = items;
  if (typeof found !== "object") {
    throw new TypeError("a test expected an item");
  }
  return found;
};

/** A line of the samples file for one call. */
const call = (scenario: string, toLast: string, toReturn: string): string =>
  JSON.stringify({
    listed: figure("3"),
    offers: figure("2"),
    scenario,
    to_last: figure(toLast),
    to_return: figure(toReturn),
  });

/** What a record's scenarios say of the calls in `body`. */
const scenarios = (body: readonly string[]): ReturnType<typeof scenariosOf> =>
  scenariosOf(parseSamples(body.join("\n"), "samples").calls, []);

describe("the median", () => {
  test("of an odd number is the middle one and of an even number the mean of the two", () => {
    expect(median(numbers("3,1,2"))).toBe(figure("2"));
    expect(median(numbers("4,1,2,3"))).toBe(figure("2.5"));
  });
});

describe("the samples file", () => {
  const build = JSON.stringify({ build: { profile: "release", sqlite: "3.50.0" } });
  const commits = JSON.stringify({
    median: figure("0.0004"),
    samples: figure("1000"),
    scenario: "writer/alone",
    slowest: figure("0.01"),
  });
  const peak = JSON.stringify({ kilobytes: figure("1234"), peak: "open_only" });
  const unread = JSON.stringify({ peak: "overflow_batch" });

  test("gives the build, the commits and the peaks as they were written", () => {
    const parsed = parseSamples([build, commits, peak, unread, ""].join("\n"), "samples");
    expect(parsed.build).toEqual({ profile: "release", sqlite: "3.50.0" });
    expect(parsed.spreads.map((run) => run.scenario)).toEqual(["writer/alone"]);
    expect(parsed.peaks).toEqual([
      { kilobytes: figure("1234"), name: "open_only" },
      { name: "overflow_batch" },
    ]);
  });

  test("gives each scenario its median and slowest call in milliseconds", () => {
    const opening = first(
      scenarios([
        call("open/plain_ascending/cold", "0.1", "0.001"),
        call("open/plain_ascending/cold", "0.3", "0.002"),
        call("open/plain_ascending/cold", "0.2", "0.003"),
      ]),
    );
    expect(opening).toMatchObject({ calls: figure("3"), listed: figure("3"), offers: figure("2") });
    expect(opening.toLast.median).toBeCloseTo(figure("200"), figure("6"));
    expect(opening.toLast.slowest).toBeCloseTo(figure("300"), figure("6"));
    expect(opening.toReturn.median).toBeCloseTo(figure("2"), figure("6"));
  });

  test("refuses a line that is not JSON", () => {
    expect(() => parseSamples("{", "samples")).toThrow("not JSON");
  });
});

const NAMES = [
  "open/plain_ascending/cold",
  "open/plain_ascending/warm",
  "open/plain_descending/cold",
  "open/plain_descending/warm",
  "absorb/flag/plain",
  "absorb/flag/sparse",
  "absorb/arrival/plain",
  "absorb/arrival/sparse",
  "absorb/destroy/plain",
  "absorb/destroy/sparse",
  "count/absorb_100",
  "place/begin_just_opened",
  "place/begin_warm",
];

/** The five lines of a run in which every scenario took 0.1 ms but `slowName`, which took `took`. */
const linesWith = (slowName: string, took: string): ReturnType<typeof linesOf> =>
  linesOf(
    scenarios(
      NAMES.map((name) => {
        if (name === slowName) {
          return call(name, took, took);
        }
        return call(name, "0.0001", "0.0001");
      }),
    ),
    [],
  );

describe("the times of a record", () => {
  test("are rounded to the nanosecond", () => {
    const [seconds, expected] = ["0.00008999999999999999", "0.09"];
    const found = first(scenarios([call("open/plain", seconds, seconds)]));
    expect(found.toLast.median).toBe(figure(expected));
  });
});

describe("the limit on absorbing one change", () => {
  test("shows the first write beside it and does not judge by it", () => {
    const lines = linesOf(
      scenarios([
        call("absorb/flag_first_write", "0.009", "0.009"),
        ...["flag", "arrival", "destroy"].flatMap((name) =>
          ["plain", "sparse"].map((listing) =>
            call(`absorb/${name}/${listing}`, "0.0003", "0.0003"),
          ),
        ),
      ]),
      [],
    );
    const absorbing = first(lines.slice(figure("1")));
    expect(absorbing.within).toBe(true);
    expect(absorbing.beside).toEqual([{ median: figure("9"), name: "absorb/flag_first_write" }]);
  });
});

describe("the five lines", () => {
  test("are judged by the largest median of the scenarios each names", () => {
    const opening = first(linesWith("open/plain_descending/warm", "0.3"));
    expect(opening.median).toBeCloseTo(figure("300"), figure("6"));
    expect(opening.within).toBe(false);
    const absorbing = first(linesWith("absorb/destroy/sparse", "0.015").slice(figure("1")));
    expect(absorbing.median).toBeCloseTo(figure("15"), figure("6"));
    expect(absorbing.within).toBe(true);
  });

  test("are left unjudged when a scenario they name was not run", () => {
    const lines = linesOf(scenarios([call("count/absorb_100", "0.001", "0.001")]), []);
    const judged = lines.filter((line) => "within" in line);
    expect(judged.map((line) => line.name)).toEqual([
      "absorbing a change with a hundred counts open",
    ]);
  });
});

/** The fourth line of a run that timed no scenario, on the loads given. */
const loadLine = (base: string, head: string): Line => {
  const loads = compareLoads(numbers(base), numbers(head));
  return first(linesOf([], loads).slice(figure("3")));
};

describe("two sets of loads", () => {
  test("are compared only when every load was made the same way", () => {
    expect(sameLoading(["a", "a"], ["a", "a", "a"])).toBe(true);
    expect(sameLoading(["a", "a"], ["a", "b"])).toBe(false);
    expect(sameLoading(["a"], ["b"])).toBe(false);
  });
});

describe("the line on the load", () => {
  test("is judged by the ratio of the medians of two sets of loads", () => {
    expect(loadLine("10,11,12", "11.5,12.5,13").within).toBe(false);
    expect(loadLine("10,10,10", "10.5,10.5,10.5").within).toBe(true);
    const compared = first(compareLoads(numbers("10,11,12"), numbers("11.5,12.5,13")));
    expect(compared.ratio).toBeCloseTo(figure("12.5") / figure("11"), figure("6"));
  });

  test("is not judged without loads", () => {
    expect(compareLoads([], numbers("1"))).toEqual([]);
    expect("within" in loadLine("", "")).toBe(false);
  });
});
