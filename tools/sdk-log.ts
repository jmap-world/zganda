// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Moving the Flatpak SDK pin, for `sdk.ts pin`: matching the commits the remote published for
 * each processor from one release, and writing them into platform.toml.
 */

import * as lib from "./lib";
import { ARCHES, type Arch, sectionOf } from "./sdk-pins";

/** A commit and the date on the next `Date:` line, which Flatpak prints in UTC. */
const LOG_ENTRY = /Commit:\s*(?<commit>[0-9a-f]{64})\s[^]*?Date:\s*(?<date>\S+ \S+) \+0000/gu;
const COMMIT_SECTION = "flatpak.commit";
const NONE = 0;

/** One entry of `flatpak remote-info --log`. */
export interface LogEntry {
  readonly commit: string;
  /** Milliseconds since the epoch. */
  readonly date: number;
}

/** The commits and dates of `flatpak remote-info --log`, in the order it prints them. */
export const parseLog = (printed: string): LogEntry[] => {
  const entries: LogEntry[] = [];
  for (const found of printed.matchAll(LOG_ENTRY)) {
    const { commit = "", date = "" } = found.groups ?? {};
    const when = Date.parse(`${date.replace(" ", "T")}Z`);
    if (!Number.isNaN(when)) {
      entries.push({ commit, date: when });
    }
  }
  return entries;
};

/** The logs of both processors and how far apart one release's builds may be published. */
export interface Logs {
  readonly ours: readonly LogEntry[];
  readonly theirs: readonly LogEntry[];
  /** Milliseconds. */
  readonly window: number;
}

/**
 * The commit of the other processor built from the same release as `commit` of this one: the
 * one published nearest in time, within the window. Flathub builds every processor from one push
 * of the runtime's manifest and publishes them minutes apart; a build further away belongs to
 * another push, and none is chosen.
 */
export const matchingCommit = (commit: string, logs: Logs): string | false => {
  const own = logs.ours.find((entry) => entry.commit === commit);
  if (!own) {
    return false;
  }
  const near = logs.theirs
    .filter((entry) => Math.abs(entry.date - own.date) <= logs.window)
    .toSorted((left, right) => Math.abs(left.date - own.date) - Math.abs(right.date - own.date));
  const [nearest] = near;
  if (!nearest) {
    return false;
  }
  return nearest.commit;
};

/** The processor whose commit a line of `[flatpak.commit]` sets, or false. */
const archOfLine = (line: string): Arch | false =>
  ARCHES.find((arch) => new RegExp(`^${arch}\\s*=`, "u").test(line.trim())) ?? false;

/**
 * The text of platform.toml with the commits of `[flatpak.commit]` replaced and every other line
 * as it was, so that its comments stay. A commit whose line is missing is refused, not added.
 */
export const withCommits = (written: string, commits: Readonly<Record<Arch, string>>): string => {
  let section = "";
  const seen = new Set<Arch>();
  const changed = written.split("\n").map((line) => {
    const header = sectionOf(line);
    if (header !== false) {
      section = header;
    }
    const arch = archOfLine(line);
    if (section !== COMMIT_SECTION || arch === false) {
      return line;
    }
    seen.add(arch);
    return `${arch} = "${commits[arch]}"`;
  });
  const missing = ARCHES.filter((arch) => !seen.has(arch));
  if (missing.length > NONE) {
    throw new lib.RefusalError(
      `platform.toml: [${COMMIT_SECTION}] has no line for ${missing.join(", ")}`,
    );
  }
  return changed.join("\n");
};
