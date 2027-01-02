// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { describe, expect, test } from "bun:test";
import { matchingCommit, parseLog, pinMoves, withCommits, withMoves } from "./sdk-log";
import type { Component } from "./sdk-pins";

const COMMIT_DIGITS = 64;
const OURS = "a".repeat(COMMIT_DIGITS);
const THEIRS = "b".repeat(COMMIT_DIGITS);
const OLDER = "c".repeat(COMMIT_DIGITS);
const LLVM = "d".repeat(COMMIT_DIGITS);
const LLVM_ARM = "e".repeat(COMMIT_DIGITS);
const WINDOW_MS = 21_600_000;

const component = (id: string): Component => ({
  branch: "1",
  commits: { aarch64: THEIRS, x86_64: OURS },
  id,
  languages: [],
});
const PIN = {
  extension: component("org.example.Linker"),
  locale: component("org.example.Sdk.Locale"),
  remote: "example",
  sdk: component("org.example.Sdk"),
  url: "https://example.org/example.flatpakrepo",
};

/** One entry as `flatpak remote-info --log` prints it. */
const log = (commit: string, date: string): string =>
  `        Commit: ${commit}\n        Parent: ${OLDER}\n       Subject: Export\n          Date: ${date} +0000\n`;

describe("a new pin", () => {
  test("matches the other processor's build published nearest in time", () => {
    const ours = parseLog(log(OURS, "2026-12-25 22:18:09") + log(OLDER, "2026-12-24 01:45:10"));
    const theirs = parseLog(log(THEIRS, "2026-12-25 22:16:48") + log(OLDER, "2026-12-24 01:40:00"));
    expect(matchingCommit(OURS, { ours, theirs, window: WINDOW_MS })).toBe(THEIRS);
  });

  test("matches nothing published hours apart", () => {
    const ours = parseLog(log(OURS, "2026-12-25 22:18:09"));
    const theirs = parseLog(log(THEIRS, "2026-12-24 01:45:10"));
    expect(matchingCommit(OURS, { ours, theirs, window: WINDOW_MS })).toBe(false);
  });

  test("replaces the commits and keeps every other line", () => {
    const written = `# kept\n[flatpak.commit]\nx86_64 = "${OLDER}"\naarch64 = "${OLDER}"\n`;
    const changed = withCommits(written, "flatpak.commit", { aarch64: THEIRS, x86_64: OURS });
    expect(changed).toBe(`# kept\n[flatpak.commit]\nx86_64 = "${OURS}"\naarch64 = "${THEIRS}"\n`);
  });

  test("replaces only the commits of the table it names", () => {
    const written = `[flatpak.commit]\nx86_64 = "${OLDER}"\naarch64 = "${OLDER}"\n[flatpak.extension.commit]\nx86_64 = "${OLDER}"\naarch64 = "${OLDER}"\n`;
    const changed = withCommits(written, "flatpak.extension.commit", {
      aarch64: LLVM_ARM,
      x86_64: LLVM,
    });
    expect(changed).toBe(
      `[flatpak.commit]\nx86_64 = "${OLDER}"\naarch64 = "${OLDER}"\n[flatpak.extension.commit]\nx86_64 = "${LLVM}"\naarch64 = "${LLVM_ARM}"\n`,
    );
  });

  test("is refused when a processor has no line to replace", () => {
    const written = `[flatpak.commit]\nx86_64 = "${OLDER}"\n`;
    const commits = { aarch64: THEIRS, x86_64: OURS };
    expect(() => withCommits(written, "flatpak.commit", commits)).toThrow("aarch64");
  });
});

describe("the tables a new pin rewrites", () => {
  test("takes the translations of the SDK's release and the linker's of its own", () => {
    const chosen = pinMoves(PIN).map((move) => [move.table, move.component.id, move.release.id]);
    expect(chosen).toEqual([
      ["flatpak.commit", PIN.sdk.id, PIN.sdk.id],
      ["flatpak.extension.commit", PIN.extension.id, PIN.extension.id],
      ["flatpak.locale.commit", PIN.locale.id, PIN.sdk.id],
    ]);
  });

  test("replaces the commits of every table, or of none when one is missing", () => {
    const written = `[flatpak.commit]\nx86_64 = "${OLDER}"\naarch64 = "${OLDER}"\n`;
    const commits = { aarch64: THEIRS, x86_64: OURS };
    const both = `${written}[flatpak.locale.commit]\nx86_64 = "${OLDER}"\naarch64 = "${OLDER}"\n`;
    const moves = [
      { commits, table: "flatpak.commit" },
      { commits, table: "flatpak.locale.commit" },
    ];
    expect(withMoves(both, moves)).not.toContain(OLDER);
    expect(() => withMoves(written, moves)).toThrow("flatpak.locale.commit");
  });
});
