// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * What the views benchmark appended to its samples file, read into typed values: one line for
 * each call of a scenario, one for each run of spreads beside the views, one for each peak
 * resident size, and one for the build. Every time here is in seconds, as the benchmark wrote it.
 */

import * as lib from "./lib";
import { child, hasKey, text } from "./workflows";
import { numberIn } from "./bench-results";

const NONE = 0;

/** One call of a scenario, in seconds as the benchmark wrote it. */
export interface Call {
  readonly listed: number;
  readonly offers: number;
  readonly scenario: string;
  readonly toLast: number;
  readonly toReturn: number;
}

/** The median and the slowest commit of a run of spreads with and without a view open. */
export interface Spread {
  readonly median: number;
  readonly samples: number;
  readonly scenario: string;
  readonly slowest: number;
}

/** The peak resident size of a process that ran one scenario alone. */
export interface Peak {
  /** Absent where the machine gives a process no peak to read. */
  readonly kilobytes?: number;
  readonly name: string;
}

/** What the benchmark's samples file holds. */
export interface Samples {
  readonly build: { readonly profile: string; readonly sqlite: string };
  readonly calls: readonly Call[];
  readonly spreads: readonly Spread[];
  readonly peaks: readonly Peak[];
}

/** The JSON a line of the samples file holds. */
const parseLine = (line: string, where: string): unknown => {
  try {
    const parsed: unknown = JSON.parse(line);
    return parsed;
  } catch {
    throw new lib.RefusalError(`${where}: a line is not JSON`);
  }
};

/** The peak a line reports; the size is left out when the machine could not read it. */
const peakOf = (json: unknown, name: string, where: string): Peak => {
  const written = text(child(json, "kilobytes", ""));
  if (written === "") {
    return { name };
  }
  return { kilobytes: numberIn(written, where), name };
};

/** The spreads of a run of the writer beside the views. */
const spreadOf = (json: unknown, where: string): Spread => ({
  median: numberIn(child(json, "median", ""), where),
  samples: numberIn(child(json, "samples", ""), where),
  scenario: text(child(json, "scenario", "")),
  slowest: numberIn(child(json, "slowest", ""), where),
});

/** One call of a scenario. */
const callOf = (json: unknown, where: string): Call => ({
  listed: numberIn(child(json, "listed", NONE), where),
  offers: numberIn(child(json, "offers", NONE), where),
  scenario: text(child(json, "scenario", "")),
  toLast: numberIn(child(json, "to_last", ""), where),
  toReturn: numberIn(child(json, "to_return", ""), where),
});

/** The build a line reports, or nothing for a line of another kind. */
const buildOf = (json: unknown): Samples["build"] => {
  const made = child(json, "build", {});
  return {
    profile: text(child(made, "profile", "")),
    sqlite: text(child(made, "sqlite", "")),
  };
};

/** The samples file's text read into calls, commit runs, peaks and the build. */
export const parseSamples = (body: string, where: string): Samples => {
  const lines = body
    .split("\n")
    .filter((each) => each.trim() !== "")
    .map((line) => parseLine(line, where));
  const has = (key: string): readonly unknown[] => lines.filter((json) => hasKey(json, key));
  const named = has("build").map((json) => buildOf(json));
  return {
    build: named.at(NONE) ?? { profile: "", sqlite: "" },
    calls: has("to_last").map((json) => callOf(json, where)),
    peaks: has("peak").map((json) => peakOf(json, text(child(json, "peak", "")), where)),
    spreads: has("median").map((json) => spreadOf(json, where)),
  };
};
