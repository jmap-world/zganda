// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The patterns an exchange declares, applied to a block before two recordings are compared: the
 * volatile values are masked, then the unordered lists are sorted. Both change only the text that
 * is compared, never a file.
 */

/** The patterns of an exchange that a comparison applies to both recordings. */
export interface Patterns {
  readonly volatile: readonly string[];
  readonly unordered: readonly string[];
}

/** One match of an unordered pattern, from `start` to `end`. */
interface Match {
  readonly start: number;
  readonly end: number;
  readonly item: string;
}

/** One list of an unordered pattern: adjacent matches, from `start` to `end`. */
interface Run {
  readonly start: number;
  readonly end: number;
  readonly items: readonly string[];
}

const LEADING_FLAGS = /^\(\?(?<flags>[ims]+)\)/u;
const MASK = "<volatile>";
const START = 0;
const LAST = -1;

/**
 * A pattern of an exchange as a regular expression. The pattern may start with flags in the form
 * `(?m)`, which JavaScript does not read, so they are taken off and given as flags.
 */
export const volatilePattern = (pattern: string): RegExp => {
  const leading = LEADING_FLAGS.exec(pattern);
  if (leading === null || typeof leading.groups !== "object") {
    return new RegExp(pattern, "gu");
  }
  const [whole] = leading;
  return new RegExp(pattern.slice(whole.length), `gu${leading.groups["flags"]}`);
};

/** The text of a block with every volatile match replaced by one fixed mark. */
export const masked = (block: string, patterns: readonly string[]): string => {
  let text = block;
  for (const pattern of patterns) {
    text = text.replaceAll(volatilePattern(pattern), MASK);
  }
  return text;
};

/** Every match of one pattern that is not empty, in the order of the text. */
const matchesOf = (text: string, pattern: string): Match[] => {
  const matches: Match[] = [];
  for (const found of text.matchAll(volatilePattern(pattern))) {
    const [item = ""] = found;
    if (item !== "") {
      matches.push({ end: found.index + item.length, item, start: found.index });
    }
  }
  return matches;
};

/** The runs so far, with one more match added to the last run or starting a new one. */
const withMatch = (runs: readonly Run[], match: Match): readonly Run[] => {
  const last = runs.at(LAST);
  if (typeof last === "object" && last.end === match.start) {
    const joined: Run = { end: match.end, items: [...last.items, match.item], start: last.start };
    return [...runs.slice(START, LAST), joined];
  }
  return [...runs, { end: match.end, items: [match.item], start: match.start }];
};

/** The lists of adjacent matches of one pattern. */
const runsOf = (text: string, pattern: string): readonly Run[] => {
  let runs: readonly Run[] = [];
  for (const match of matchesOf(text, pattern)) {
    runs = withMatch(runs, match);
  }
  return runs;
};

/** The text with the items of each list of one pattern in sorted order. */
const sortedRuns = (text: string, pattern: string): string => {
  let sorted = "";
  let at = START;
  for (const run of runsOf(text, pattern)) {
    sorted += text.slice(at, run.start) + run.items.toSorted().join("");
    at = run.end;
  }
  return sorted + text.slice(at);
};

/**
 * The text of a block with each list of every unordered pattern in sorted order. Only matches
 * with nothing between them form one list, so an item that is missing, added, changed or moved to
 * another list still differs.
 */
export const ordered = (block: string, patterns: readonly string[]): string => {
  let text = block;
  for (const pattern of patterns) {
    text = sortedRuns(text, pattern);
  }
  return text;
};
