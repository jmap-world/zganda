// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Writes a record of one benchmark run with the machine, the toolchain and the commit it was
 * taken on, as neither criterion nor gungraun records the machine. Commands:
 * `write --out <file> [--host <text>]` reads the files the two tools left under the target
 * directory and writes the record; `compare <earlier> <later>` prints each result of the later
 * record beside the earlier one, and says when the machines or the toolchains differ. A
 * comparison informs and fails nothing: a limit on a benchmark is enforced by gungraun alone.
 */

import * as lib from "./lib";
import { type Machine, type Toolchain, machineOf, output, toolchainOf } from "./bench-machine";
import {
  type Result,
  TARGET,
  at,
  criterionResults,
  filesUnder,
  numberIn,
  readJson,
} from "./bench-results";
import { child, isRecord, list, text } from "./workflows";
import { argv } from "node:process";
import { write } from "bun";

const FORMAT = 1;
const NONE = 0;
const NEXT = 1;
const COMMAND_ARGUMENT = 2;
const FIRST_OPTION = 3;
const PER_CENT = 100;
const PLACES = 2;
const INDENT = 2;

interface BenchRecord {
  readonly format: number;
  readonly machine: Machine;
  readonly results: readonly Result[];
  readonly source: { readonly clean: boolean; readonly commit: string };
  readonly taken: string;
  readonly toolchain: Toolchain;
}

/**
 * The instruction count, Callgrind's `Ir`, of one gungraun benchmark's saved summary. A count of
 * 0 is a refusal: Callgrind gives it when the function a benchmark counts from no longer exists
 * by that name, and gungraun's limits, being upper limits, would pass it.
 */
const gungraunResult = async (summary: string): Promise<Result> => {
  const json = await readJson(summary);
  const callgrind = list(child(json, "profiles", [])).find(
    (profile) => text(child(profile, "tool", "")) === "Callgrind",
  );
  const name = text(child(json, "module_path", ""));
  const value = numberIn(
    at(callgrind, ["data", "total", "metrics", "Ir", "values", "new"]),
    summary,
  );
  if (value === NONE) {
    throw new lib.RefusalError(
      `${summary}: ${name} counted no instruction; the function it counts from was renamed or inlined`,
    );
  }
  return { name, tool: "gungraun", unit: "instructions", value };
};

/** Every result the two tools left under the target directory; none is a refusal. */
const resultsUnder = async (): Promise<Result[]> => {
  const [criterion, summaries] = await Promise.all([
    criterionResults("criterion/**/new/estimates.json"),
    filesUnder("gungraun/**/summary.json"),
  ]);
  const counts = await Promise.all(
    summaries.map(async (name) => {
      const result = await gungraunResult(name);
      return result;
    }),
  );
  const results = [...criterion, ...counts];
  if (results.length === NONE) {
    throw new lib.RefusalError(`${TARGET}: no benchmark results; run the benchmarks first`);
  }
  return results;
};

/** The value after an option such as `--out`, or the empty string when it is not given. */
const optionOf = (args: readonly string[], option: string): string => {
  const index = args.indexOf(option);
  if (index < NONE) {
    return "";
  }
  const value = args.at(index + NEXT);
  if (typeof value !== "string") {
    throw new lib.RefusalError(`${option} needs a value`);
  }
  return value;
};

/** The record of the run whose results are under the target directory, taken now. */
const recordOf = async (host: string): Promise<BenchRecord> => {
  const [machine, toolchain, commit, status, results] = await Promise.all([
    machineOf(host),
    toolchainOf(),
    output("git", ["rev-parse", "HEAD"]),
    output("git", ["status", "--porcelain"]),
    resultsUnder(),
  ]);
  return {
    format: FORMAT,
    machine,
    results,
    source: { clean: status === "", commit },
    taken: new Date().toISOString().replace(/\.\d+Z$/u, "Z"),
    toolchain,
  };
};

const writeRecord = async (args: readonly string[]): Promise<void> => {
  const out = optionOf(args, "--out");
  if (out === "") {
    throw new lib.RefusalError("write needs --out <file>");
  }
  const record = await recordOf(optionOf(args, "--host"));
  const json = JSON.stringify(record, (_key, value: unknown) => value, INDENT);
  await write(out, `${json}\n`);
  await lib.say(out);
};

/** Each result of a parsed record, keyed by tool and name. */
const resultsOf = (json: unknown): Map<string, Result> =>
  new Map(
    list(child(json, "results", [])).map((item): [string, Result] => {
      const result: Result = {
        name: text(child(item, "name", "")),
        tool: text(child(item, "tool", "")),
        unit: text(child(item, "unit", "")),
        value: Number(child(item, "value", Number.NaN)),
      };
      return [`${result.tool} ${result.name}`, result];
    }),
  );

/** A number in a short form for reading. */
const shown = (value: number): string => {
  if (Number.isInteger(value)) {
    return String(value);
  }
  return value.toFixed(PLACES);
};

/** The change from one value to another in per cent, signed. */
const changeOf = (earlier: number, later: number): string => {
  const change = ((later - earlier) / earlier) * PER_CENT;
  if (change > NONE) {
    return `+${change.toFixed(PLACES)} %`;
  }
  return `${change.toFixed(PLACES)} %`;
};

/** One later result beside the earlier one, with the difference in per cent. */
const comparisonLine = (key: string, later: Result, earlier: Result | undefined): string => {
  if (typeof earlier !== "object") {
    return `${key}: ${shown(later.value)} ${later.unit} (not in the earlier record)`;
  }
  const change = changeOf(earlier.value, later.value);
  return `${key}: ${shown(earlier.value)} -> ${shown(later.value)} ${later.unit} (${change})`;
};

/** The facts on which two results are compared only with care when they differ. */
const FACTS: readonly (readonly [string, string])[] = [
  ["machine", "model"],
  ["machine", "chip"],
  ["machine", "osVersion"],
  ["machine", "virtual"],
  ["toolchain", "rustc"],
  ["toolchain", "llvm"],
  ["toolchain", "valgrind"],
  ["toolchain", "gungraunRunner"],
];

/** A fact of a parsed record as JSON, or `absent` when the record leaves it out. */
const factShown = (value: unknown): string => {
  if (value === "") {
    return "absent";
  }
  return JSON.stringify(value);
};

/** A line for each fact of the machine or the toolchain on which the two records differ. */
const differences = (earlier: unknown, later: unknown): string[] =>
  FACTS.flatMap(([table, key]) => {
    const before = factShown(at(earlier, [table, key]));
    const after = factShown(at(later, [table, key]));
    if (before === after) {
      return [];
    }
    return [`the ${table}'s ${key} differs: ${before} -> ${after}`];
  });

const compareRecords = async (args: readonly string[]): Promise<void> => {
  const [earlierName, laterName] = args;
  if (typeof earlierName !== "string" || typeof laterName !== "string") {
    throw new lib.RefusalError("compare needs two records: <earlier> <later>");
  }
  const [earlier, later] = await Promise.all([readJson(earlierName), readJson(laterName)]);
  if (!isRecord(earlier) || !isRecord(later)) {
    throw new lib.RefusalError(`${earlierName} or ${laterName}: not a record`);
  }
  const before = resultsOf(earlier);
  const lines = [...resultsOf(later)].map(([key, result]: readonly [string, Result]) =>
    comparisonLine(key, result, before.get(key)),
  );
  await lib.say([...lines, ...differences(earlier, later)].join("\n"));
};

const COMMANDS = new Map([
  ["compare", compareRecords],
  ["write", writeRecord],
]);

await lib.runMain(async () => {
  const command = argv.at(COMMAND_ARGUMENT) ?? "";
  const main = COMMANDS.get(command);
  if (typeof main !== "function") {
    throw new lib.RefusalError(`unknown command "${command}"; use write or compare`);
  }
  await main(argv.slice(FIRST_OPTION));
});
