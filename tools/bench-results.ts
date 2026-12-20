// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Reading what the benchmark tools leave under the target directory, for the scripts that write
 * a record of a run: criterion's estimates of each wall time, as one result each.
 */

import * as lib from "./lib";
import { Glob, file } from "bun";
import { child, text } from "./workflows";
import path from "node:path";

/** The target directory Cargo builds into and the benchmark tools write under. */
export const TARGET = lib.setting("CARGO_TARGET_DIR") || "target";

/** One measurement. `lower` and `upper` bound a time at 95 %; a count has no bounds. */
export interface Result {
  readonly lower?: number;
  readonly name: string;
  readonly tool: string;
  readonly unit: string;
  readonly upper?: number;
  readonly value: number;
}

/** The value at a path of keys in parsed JSON, or the empty string where the path ends early. */
export const at = (value: unknown, keys: readonly string[]): unknown => {
  const [key, ...rest] = keys;
  if (typeof key !== "string") {
    return value;
  }
  return at(child(value, key, ""), rest);
};

/** Parsed JSON from a file; a file that is missing or not JSON is a refusal. */
export const readJson = async (name: string): Promise<unknown> => {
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
export const filesUnder = async (pattern: string): Promise<string[]> => {
  const names = await Array.fromAsync(new Glob(pattern).scan({ cwd: TARGET, onlyFiles: true }));
  return names.toSorted().map((name) => path.join(TARGET, name));
};

/** A number from parsed JSON, which may be written as a string; anything else is a refusal. */
export const numberIn = (value: unknown, where: string): number => {
  const number = Number(text(value) || Number.NaN);
  if (Number.isNaN(number)) {
    throw new lib.RefusalError(`${where}: a number is missing`);
  }
  return number;
};

/** The median of one criterion benchmark of the last run, with its 95 % bounds. */
export const criterionResult = async (estimates: string): Promise<Result> => {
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

/** The results of every criterion benchmark of the last run whose files match the pattern. */
export const criterionResults = async (pattern: string): Promise<Result[]> => {
  const estimates = await filesUnder(pattern);
  const results = await Promise.all(
    estimates.map(async (name) => {
      const result = await criterionResult(name);
      return result;
    }),
  );
  return results;
};
