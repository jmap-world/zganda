// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Writes a record of one benchmark run with the machine, the toolchain and the commit it was
 * taken on, as neither criterion nor gungraun records the machine. Commands:
 * `write --out <file> [--host <text>]` reads the files the two tools left under the target
 * directory and writes the record; `compare <earlier> <later>` prints each result of the later
 * record beside the earlier one, and says when the machines or the toolchains differ. A
 * comparison informs and fails nothing: a limit on a benchmark is enforced by gungraun alone.
 */

import * as lib from "./lib";
import { Glob, file, write } from "bun";
import { type Machine, type Toolchain, machineOf, output, toolchainOf } from "./bench-machine";
import { child, isRecord, list, text } from "./workflows";
import { argv } from "node:process";
import path from "node:path";

const FORMAT = 1;
const NONE = 0;
const NEXT = 1;
const COMMAND_ARGUMENT = 2;
const FIRST_OPTION = 3;
const PER_CENT = 100;
const PLACES = 2;
const INDENT = 2;
const TARGET = lib.setting("CARGO_TARGET_DIR") || "target";

/**
 * JSON's `null`, which a record writes for a fact the machine does not give. The scripts hold such
 * a fact as empty text, and an unknown number as `NaN`, which `JSON.stringify` writes as `null`
 * itself.
 */
const JSON_NULL: unknown = JSON.parse("null");

/** One measurement. `lower` and `upper` bound a time at 95 %; a count has no bounds. */
interface Result {
  readonly lower?: number;
  readonly name: string;
  readonly tool: string;
  readonly unit: string;
  readonly upper?: number;
  readonly value: number;
}

interface BenchRecord {
  readonly format: number;
  readonly machine: Machine;
  readonly results: readonly Result[];
  readonly source: { readonly clean: boolean; readonly commit: string };
  readonly taken: string;
  readonly toolchain: Toolchain;
}

/** The value at a path of keys in parsed JSON, or the empty string where the path ends early. */
const at = (value: unknown, keys: readonly string[]): unknown => {
  const [key, ...rest] = keys;
  if (typeof key !== "string") {
    return value;
  }
  return at(child(value, key, ""), rest);
};

/** Parsed JSON from a file; a file that is missing or not JSON is a refusal. */
const readJson = async (name: string): Promise<unknown> => {
  const handle = file(name);
  if (!(await handle.exists())) {
    throw new lib.RefusalError(`${name}: there is no such file`);
  }
  try {
    const parsed: unknown = JSON.parse(await handle.text());
    return parsed;
  } catch {
    throw new lib.RefusalError(`${name}: not JSON`);
  }
};

/** Each file under the target directory that matches the pattern, in a fixed order. */
const filesUnder = async (pattern: string): Promise<string[]> => {
  const names = await Array.fromAsync(new Glob(pattern).scan({ cwd: TARGET, onlyFiles: true }));
  return names.toSorted().map((name) => path.join(TARGET, name));
};

/** A number from parsed JSON, which may be written as a string; anything else is a refusal. */
const numberIn = (value: unknown, where: string): number => {
  const number = Number(text(value) || Number.NaN);
  if (Number.isNaN(number)) {
    throw new lib.RefusalError(`${where}: a number is missing`);
  }
  return number;
};

/** The median of one criterion benchmark of the last run, with its 95 % bounds. */
const criterionResult = async (estimates: string): Promise<Result> => {
  const description = path.join(path.dirname(estimates), "benchmark.json");
  const [json, benchmark] = await Promise.all([readJson(estimates), readJson(description)]);
  const median = child(json, "median", {});
  return {
    lower: numberIn(at(median, ["confidence_interval", "lower_bound"]), estimates),
    name: text(child(benchmark, "full_id", "")),
    tool: "criterion",
    unit: "ns",
    upper: numberIn(at(median, ["confidence_interval", "upper_bound"]), estimates),
    value: numberIn(child(median, "point_estimate", ""), estimates),
  };
};

/** The instruction count, Callgrind's `Ir`, of one gungraun benchmark's saved summary. */
const gungraunResult = async (summary: string): Promise<Result> => {
  const json = await readJson(summary);
  const callgrind = list(child(json, "profiles", [])).find(
    (profile) => text(child(profile, "tool", "")) === "Callgrind",
  );
  return {
    name: text(child(json, "module_path", "")),
    tool: "gungraun",
    unit: "instructions",
    value: numberIn(at(callgrind, ["data", "total", "metrics", "Ir", "values", "new"]), summary),
  };
};

/** Every result the two tools left under the target directory; none is a refusal. */
const resultsUnder = async (): Promise<Result[]> => {
  const [estimates, summaries] = await Promise.all([
    filesUnder("criterion/**/new/estimates.json"),
    filesUnder("gungraun/**/summary.json"),
  ]);
  const results = await Promise.all([
    ...estimates.map(async (name) => {
      const result = await criterionResult(name);
      return result;
    }),
    ...summaries.map(async (name) => {
      const result = await gungraunResult(name);
      return result;
    }),
  ]);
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

/** A value as a record writes it: empty text, a fact not known, as `null`. */
const nullWhenEmpty = (value: unknown): unknown => {
  if (value === "") {
    return JSON_NULL;
  }
  return value;
};

const writeRecord = async (args: readonly string[]): Promise<void> => {
  const out = optionOf(args, "--out");
  if (out === "") {
    throw new lib.RefusalError("write needs --out <file>");
  }
  const record = await recordOf(optionOf(args, "--host"));
  const json = JSON.stringify(record, (_key, value: unknown) => nullWhenEmpty(value), INDENT);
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

/** A line for each fact of the machine or the toolchain on which the two records differ. */
const differences = (earlier: unknown, later: unknown): string[] =>
  FACTS.flatMap(([table, key]) => {
    const before = JSON.stringify(nullWhenEmpty(at(earlier, [table, key])));
    const after = JSON.stringify(nullWhenEmpty(at(later, [table, key])));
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
