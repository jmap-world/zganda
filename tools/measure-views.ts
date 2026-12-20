// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Writes the record of one measurement of the store's live views, which `just measure-views`
 * takes:
 *
 *   measure-views.ts --samples <file> --fixture <dir> --messages <n> --load-start <a,b,c>
 *     --out <file> [--load-base <dir> --load-head <dir>]
 *   measure-views.ts load
 *
 * The samples are what the views benchmark appended to its file, one line for each call of a
 * scenario; the record gives each scenario's median and slowest call, the five limits and
 * whether each is met, the peak resident sizes, the machine, the file system the
 * fixture is on, SQLite's version, the build profile and the load average at the start of the run
 * and at its end. `load` prints the load average as three numbers, for the recipe to keep at the
 * start. `--load-base` and `--load-head` name two directories of loads written by
 * `fixture-db --json`, without and with the counts kept, which the fourth line compares.
 * Nothing private is written: no host name, user name or path.
 */

import * as lib from "./lib";
import { Glob, file, write } from "bun";
import {
  type Line,
  type LoadComparison,
  type Scenario,
  compareLoads,
  linesOf,
  sameLoading,
  scenariosOf,
} from "./views-figures";
import { type Machine, compilerOf, fileSystemOf, machineOf, output } from "./bench-machine";
import { type Peak, type Samples, parseSamples } from "./views-samples";
import { child, text } from "./workflows";
import { numberIn, readJson } from "./bench-results";
import { argv } from "node:process";
import { loadavg } from "node:os";
import path from "node:path";

const FORMAT = 1;
const NONE = 0;
const NEXT = 1;
const FIRST_OPTION = 2;
const INDENT = 2;
const LOAD_PLACES = 100;
/** The fewest reports a set of loads may have, for a median to mean something. */
const LOADS_LEAST = 3;

/** What the record says of how some figures were taken. */
const NOTES = [
  "compare/* times building the diffs or the reset, and leaves out offering them to a sink",
  "absorb/flag_first_write includes the first write after the store is opened, which the other absorb scenarios leave out; the limit does not judge it",
  "each peak named *_alone is that of a process making the same writes with no list open",
];

/** What a record holds. */
interface ViewsRecord {
  readonly build: { readonly profile: string; readonly sqlite: string };
  readonly compiler: { readonly llvm: string; readonly rustc: string };
  readonly fileSystem: string;
  readonly format: number;
  readonly lines: readonly Line[];
  readonly load: { readonly end: readonly number[]; readonly start: readonly number[] };
  /** The comparison of the loads, or an empty list when none was asked for. */
  readonly loads: readonly LoadComparison[];
  readonly machine: Machine;
  readonly messages: number;
  /** What a reader of the record needs to know of how a figure was taken. */
  readonly notes: readonly string[];
  readonly peaks: readonly Peak[];
  readonly scenarios: readonly Scenario[];
  readonly source: { readonly clean: boolean; readonly commit: string };
  readonly taken: string;
}

/** The value after an option such as `--out`, or the empty string when the option is absent. */
const optionOf = (args: readonly string[], option: string): string => {
  const index = args.indexOf(option);
  const value = args.at(index + NEXT);
  if (index < NONE || typeof value !== "string") {
    return "";
  }
  return value;
};

/** The value after an option that must be given; a missing option is a refusal. */
const requiredOption = (args: readonly string[], option: string): string => {
  const value = optionOf(args, option);
  if (value === "") {
    throw new lib.RefusalError(`${option} <value> is needed`);
  }
  return value;
};

/** Numbers rounded to two places, as a load average is read. */
const rounded = (values: readonly number[]): number[] =>
  values.map((value) => Math.round(value * LOAD_PLACES) / LOAD_PLACES);

/** The load average of the last one, five and fifteen minutes. */
const currentLoad = (): number[] => rounded(loadavg());

/** The numbers in a text such as `1.25,0.5,0.31`, which is what `load` prints. */
const loadFrom = (given: string): number[] =>
  given
    .split(",")
    .map(Number)
    .filter((part) => !Number.isNaN(part));

/** What a load must have been of to be compared with the run: its size and its build. */
interface Expected {
  readonly messages: number;
  readonly profile: string;
}

/** A load report's time of the store's calls, in seconds, and how its load was made. */
interface Loaded {
  readonly kind: string;
  readonly seconds: number;
}

/** The settings of a load that change its time, as text to compare. */
const kindOf = (report: unknown): string =>
  JSON.stringify(
    ["one_mailbox", "indexes_after", "force_every_commit"].map((key) => child(report, key, "")),
  );

/** The time the store's calls took in one load report, in seconds, and how it was made. */
const loadTime = (where: string, report: unknown, expected: Expected): Loaded => {
  const [messages, profile] = [
    numberIn(child(report, "messages", ""), where),
    text(child(report, "profile", "")),
  ];
  if (messages !== expected.messages || profile !== expected.profile) {
    throw new lib.RefusalError(
      `${where}: a load of ${messages} messages built as ${profile}, not ${expected.messages} as ${expected.profile}`,
    );
  }
  const seconds = child(report, "seconds", {});
  return {
    kind: kindOf(report),
    seconds:
      numberIn(child(seconds, "assign", ""), where) + numberIn(child(seconds, "commit", ""), where),
  };
};

/** The loads a directory holds, each with its time and how it was made. */
const loadsOf = async (directory: string, expected: Expected): Promise<Loaded[]> => {
  const names = await Array.fromAsync(new Glob("*.json").scan({ cwd: directory, onlyFiles: true }));
  if (names.length < LOADS_LEAST) {
    throw new lib.RefusalError(
      `${directory}: ${names.length} load reports, at least ${LOADS_LEAST} are wanted`,
    );
  }
  const loads = await Promise.all(
    names.toSorted().map(async (name) => {
      const where = path.join(directory, name);
      return loadTime(where, await readJson(where), expected);
    }),
  );
  return loads;
};

/** The comparison of the loads in two directories; none, an empty list, when neither is named. */
const comparisonOf = async (
  args: readonly string[],
  expected: Expected,
): Promise<readonly LoadComparison[]> => {
  const [base, head] = [optionOf(args, "--load-base"), optionOf(args, "--load-head")];
  if (base === "" && head === "") {
    return [];
  }
  if (base === "" || head === "") {
    throw new lib.RefusalError("--load-base and --load-head are given together");
  }
  const [before, after] = await Promise.all([loadsOf(base, expected), loadsOf(head, expected)]);
  if (
    !sameLoading(
      before.map((load) => load.kind),
      after.map((load) => load.kind),
    )
  ) {
    throw new lib.RefusalError(
      `${base} and ${head}: the loads were not all made with the same one_mailbox, indexes_after and force_every_commit`,
    );
  }
  return compareLoads(
    before.map((load) => load.seconds),
    after.map((load) => load.seconds),
  );
};

/** What the record says of the machine and the build it was taken on. */
const environment = async (
  fixture: string,
): Promise<Pick<ViewsRecord, "compiler" | "fileSystem" | "machine" | "source">> => {
  const [machine, compiler, fileSystem, commit, status] = await Promise.all([
    machineOf(""),
    compilerOf(),
    fileSystemOf(fixture),
    output("git", ["rev-parse", "HEAD"]),
    output("git", ["status", "--porcelain"]),
  ]);
  return { compiler, fileSystem, machine, source: { clean: status === "", commit } };
};

/** The required options, in the order asked for. */
const required = (args: readonly string[]): readonly [string, string, string] => [
  requiredOption(args, "--samples"),
  requiredOption(args, "--fixture"),
  requiredOption(args, "--out"),
];

/** What the run measured, and the comparison of the loads it was given. */
interface Measured {
  readonly loads: readonly LoadComparison[];
  readonly parsed: Samples;
  readonly scenarios: readonly Scenario[];
}

/** The record of a run, from what it measured and where it was taken. */
const recordOf = (
  args: readonly string[],
  measured: Measured,
  where: Awaited<ReturnType<typeof environment>>,
): ViewsRecord => {
  const { loads, parsed, scenarios } = measured;
  const { compiler, fileSystem, machine, source } = where;
  return {
    build: parsed.build,
    compiler,
    fileSystem,
    format: FORMAT,
    lines: linesOf(scenarios, loads),
    load: { end: currentLoad(), start: loadFrom(requiredOption(args, "--load-start")) },
    loads,
    machine,
    messages: Number(requiredOption(args, "--messages")),
    notes: NOTES,
    peaks: parsed.peaks,
    scenarios,
    source,
    taken: new Date().toISOString().replace(/\.\d+Z$/u, "Z"),
  };
};

/** What the run measured, from the samples file and the loads it was given. */
const measure = async (args: readonly string[], samples: string): Promise<Measured> => {
  const parsed = parseSamples(await file(samples).text(), samples);
  const scenarios = scenariosOf(parsed.calls, parsed.spreads);
  if (scenarios.length === NONE) {
    throw new lib.RefusalError(`${samples}: no scenario was timed`);
  }
  const expected = {
    messages: Number(requiredOption(args, "--messages")),
    profile: parsed.build.profile,
  };
  return { loads: await comparisonOf(args, expected), parsed, scenarios };
};

const main = async (): Promise<void> => {
  const args = argv.slice(FIRST_OPTION);
  if (args.at(NONE) === "load") {
    await lib.say(currentLoad().join(","));
    return;
  }
  const [samples, fixture, out] = required(args);
  const [measured, where] = await Promise.all([measure(args, samples), environment(fixture)]);
  const record = recordOf(args, measured, where);
  await write(out, `${JSON.stringify(record, (_key, value: unknown) => value, INDENT)}\n`);
  await lib.say(out);
};

await lib.runMain(main);
