// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Prints, as Markdown, what `just coverage` or `just mutation` left in a directory, beside what an
 * earlier run left when there is one: `measure.ts coverage <now> <previous>` and
 * `measure.ts mutation <now> [previous]`. Coverage per crate is read from llvm-cov's summary
 * (`coverage.json`); mutants from every `mutants.out/outcomes.json` at any depth, so the shards of
 * one run, each in a directory of its own, count as one. A mutant is named without its line and
 * column, so that it is the same mutant after code above it moves. A comparison fails nothing.
 */

import * as lib from "./lib";
import { Glob, file } from "bun";
import { child, list, text } from "./workflows";
import { argv } from "node:process";
import path from "node:path";

const NONE = 0;
const FIRST_ARGUMENT = 2;
const PER_CENT = 100;
const PLACES = 2;
const CRATE_DEPTH = 2;
const KINDS = ["lines", "functions", "regions"] as const;

type Kind = (typeof KINDS)[number];

/** Counts of one kind of code: how many there are and how many the tests reached. */
interface Count {
  readonly count: number;
  readonly covered: number;
}

/** Counts of each kind of code. */
type Counts = Readonly<Record<Kind, Count>>;

/** The counts of one crate, or of one file with the crate it belongs to. */
interface CrateCounts {
  readonly counts: Counts;
  readonly crate: string;
}

/** Each measured crate's counts, in the order of the crates' names. */
type Coverage = readonly CrateCounts[];

/** What one run of cargo-mutants found. */
interface Mutation {
  readonly caught: number;
  readonly missed: readonly string[];
  readonly timeout: number;
  readonly total: number;
  readonly unviable: number;
}

/** Whether a directory exists. */
const isDirectory = async (name: string): Promise<boolean> => {
  try {
    const stat = await file(name).stat();
    return stat.isDirectory();
  } catch {
    return false;
  }
};

/** Parsed JSON from a file; a file that is not JSON is a refusal. */
const readJson = async (name: string): Promise<unknown> => {
  try {
    const parsed: unknown = JSON.parse(await file(name).text());
    return parsed;
  } catch {
    throw new lib.RefusalError(`${name}: missing or not JSON`);
  }
};

/** A whole number from parsed JSON; anything else is a refusal. */
const countIn = (value: unknown, where: string): number => {
  if (typeof value !== "number" || !Number.isInteger(value)) {
    throw new lib.RefusalError(`${where}: a count is missing`);
  }
  return value;
};

/** The crate a file belongs to: the first two parts of its path, such as `crates/domain`. */
const crateOf = (name: string): string => name.split("/").slice(NONE, CRATE_DEPTH).join("/");

/** One file's counts from llvm-cov's JSON summary, with the crate it belongs to. */
const fileCounts = (entry: unknown, where: string): CrateCounts => {
  const summary = child(entry, "summary", {});
  const countOf = (kind: Kind): Count => ({
    count: countIn(child(child(summary, kind, {}), "count", ""), where),
    covered: countIn(child(child(summary, kind, {}), "covered", ""), where),
  });
  return {
    counts: {
      functions: countOf("functions"),
      lines: countOf("lines"),
      regions: countOf("regions"),
    },
    crate: crateOf(text(child(entry, "filename", ""))),
  };
};

/** The counts of several files added up. */
const totalOf = (files: readonly CrateCounts[]): Counts => {
  const sum = (kind: Kind): Count => ({
    count: files.reduce((total, one) => total + one.counts[kind].count, NONE),
    covered: files.reduce((total, one) => total + one.counts[kind].covered, NONE),
  });
  return { functions: sum("functions"), lines: sum("lines"), regions: sum("regions") };
};

/** Each crate's counts, summed over its files, from llvm-cov's JSON summary. */
const readCoverage = async (directory: string): Promise<Coverage> => {
  const name = path.join(directory, "coverage.json");
  const json = await readJson(name);
  const [data] = list(child(json, "data", []));
  const files = list(child(data, "files", [])).map((entry) => fileCounts(entry, name));
  if (files.length === NONE) {
    throw new lib.RefusalError(`${name}: no file is measured`);
  }
  const crates = [...new Set(files.map((one) => one.crate))].toSorted();
  return crates.map((crate) => ({
    counts: totalOf(files.filter((one) => one.crate === crate)),
    crate,
  }));
};

/** A mutant's name as cargo-mutants gives it, without the line and column after the file. */
const mutantName = (outcome: unknown): string => {
  const mutant = child(child(outcome, "scenario", {}), "Mutant", {});
  return text(child(mutant, "name", "")).replace(/^(?<file>[^:]+):\d+:\d+:/u, "$<file>:");
};

/** What one of cargo-mutants' `outcomes.json` says, with each missed mutant's name. */
const readOutcomes = async (name: string): Promise<Mutation> => {
  const json = await readJson(name);
  const missed = list(child(json, "outcomes", []))
    .filter((outcome) => text(child(outcome, "summary", "")) === "MissedMutant")
    .map((outcome) => mutantName(outcome));
  return {
    caught: countIn(child(json, "caught", ""), name),
    missed,
    timeout: countIn(child(json, "timeout", ""), name),
    total: countIn(child(json, "total_mutants", ""), name),
    unviable: countIn(child(json, "unviable", ""), name),
  };
};

/** The outcomes of every shard in a directory added up, or false when it holds none. */
const readMutation = async (directory: string): Promise<Mutation | false> => {
  if (!(await isDirectory(directory))) {
    return false;
  }
  const names = await Array.fromAsync(
    new Glob("**/mutants.out/outcomes.json").scan({ cwd: directory }),
  );
  if (names.length === NONE) {
    return false;
  }
  const shards = await Promise.all(
    names.map(async (name) => {
      const outcomes = await readOutcomes(path.join(directory, name));
      return outcomes;
    }),
  );
  const sum = (count: (shard: Mutation) => number): number =>
    shards.reduce((total, shard) => total + count(shard), NONE);
  return {
    caught: sum((shard) => shard.caught),
    missed: shards.flatMap((shard) => shard.missed).toSorted(),
    timeout: sum((shard) => shard.timeout),
    total: sum((shard) => shard.total),
    unviable: sum((shard) => shard.unviable),
  };
};

/** A crate's share of one kind of code reached, in per cent, or a dash when it has none. */
const perCent = (coverage: Coverage, crate: string, kind: Kind): string => {
  const found = coverage.find((one) => one.crate === crate);
  if (typeof found !== "object" || found.counts[kind].count === NONE) {
    return "-";
  }
  const { count, covered } = found.counts[kind];
  return `${((covered / count) * PER_CENT).toFixed(PLACES)} %`;
};

/** The coverage table of one measurement. */
const coverageAlone = (now: Coverage): string[] => [
  "| Crate | Lines | Functions | Regions |",
  "| --- | --: | --: | --: |",
  ...now.map(({ crate }) => {
    const figures = KINDS.map((kind) => perCent(now, crate, kind));
    return `| ${crate} | ${figures.join(" | ")} |`;
  }),
];

/** The coverage table of two measurements: each crate's figures now and before. */
const coverageCompared = (now: Coverage, before: Coverage): string[] => {
  const crates = [...new Set([...now, ...before].map((one) => one.crate))].toSorted();
  return [
    "| Crate | Lines | before | Functions | before | Regions | before |",
    "| --- | --: | --: | --: | --: | --: | --: |",
    ...crates.map((crate) => {
      const figures = KINDS.flatMap((kind) => [
        perCent(now, crate, kind),
        perCent(before, crate, kind),
      ]);
      return `| ${crate} | ${figures.join(" | ")} |`;
    }),
  ];
};

/** One line of counts of a mutation run. */
const mutationCounts = (mutation: Mutation): string =>
  `${mutation.total} mutants: ${mutation.caught} caught, ${mutation.missed.length} missed, ` +
  `${mutation.unviable} unviable, ${mutation.timeout} timed out.`;

/** A heading and a list of mutant names, or a line saying there are none. */
const mutantList = (heading: string, names: readonly string[]): string[] => {
  if (names.length === NONE) {
    return [`${heading}: none.`, ""];
  }
  return [`${heading} (${names.length}):`, "", ...names.map((name) => `- \`${name}\``), ""];
};

/** How many times a name is in a list. */
const timesIn = (names: readonly string[], name: string): number =>
  names.filter((other) => other === name).length;

/**
 * The names of `from` that `other` does not hold, counted as a multiset: two missed mutants with
 * one name on different lines are two, so when one of them is caught the other still shows.
 */
const beyond = (from: readonly string[], other: readonly string[]): string[] =>
  from.filter((name, index) => timesIn(from.slice(NONE, index), name) >= timesIn(other, name));

/** The mutation section of two measurements: counts, then the missed mutants new and gone. */
const mutationCompared = (now: Mutation, before: Mutation): string[] => [
  `Now: ${mutationCounts(now)}`,
  `Before: ${mutationCounts(before)}`,
  "",
  ...mutantList("Missed, and new", beyond(now.missed, before.missed)),
  ...mutantList("Missed before, and gone", beyond(before.missed, now.missed)),
];

/** The coverage section: the figures of now, beside those of before when there are any. */
const coverageReport = async (nowName: string, previousName: string): Promise<string[]> => {
  const [now, hasPrevious] = await Promise.all([readCoverage(nowName), isDirectory(previousName)]);
  if (!hasPrevious) {
    return [
      "# Coverage",
      "",
      `There is no previous measurement at ${previousName}: the figures of now are shown alone.`,
      "",
      ...coverageAlone(now),
    ];
  }
  const before = await readCoverage(previousName);
  return ["# Coverage", "", `Before is ${previousName}.`, "", ...coverageCompared(now, before)];
};

/** The mutation section: the figures of now, beside those of before when there are any. */
const mutationReport = async (nowName: string, previousName: string): Promise<string[]> => {
  const [now, before] = await Promise.all([readMutation(nowName), readMutation(previousName)]);
  if (now === false) {
    return ["# Mutation", "", "No mutant was tried."];
  }
  if (before === false) {
    return ["# Mutation", "", mutationCounts(now), "", ...mutantList("Missed", now.missed)];
  }
  return ["# Mutation", "", `Before is ${previousName}.`, "", ...mutationCompared(now, before)];
};

const report = async (args: readonly string[]): Promise<string[]> => {
  const [kind, nowName, previousName] = args;
  if (kind === "coverage" && typeof nowName === "string" && typeof previousName === "string") {
    const coverage = await coverageReport(nowName, previousName);
    return coverage;
  }
  if (kind === "mutation" && typeof nowName === "string") {
    const mutation = await mutationReport(nowName, previousName ?? "");
    return mutation;
  }
  throw new lib.RefusalError(
    "measure.ts needs `coverage <now> <previous>` or `mutation <now> [previous]`",
  );
};

const main = async (): Promise<void> => {
  const lines = await report(argv.slice(FIRST_ARGUMENT));
  await lib.say(lines.join("\n").trimEnd());
};

await lib.runMain(main);
