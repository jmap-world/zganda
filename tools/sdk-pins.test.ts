// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import {
  type FlatpakPin,
  flatpakArch,
  flatpakRunArgs,
  parseFlatpakInfo,
  parseFlatpakPin,
  sandboxProblem,
} from "./sdk-pins";
import { describe, expect, test } from "bun:test";
import { matchingCommit, parseLog, withCommits } from "./sdk-log";

const COMMIT_DIGITS = 64;
const OURS = "a".repeat(COMMIT_DIGITS);
const THEIRS = "b".repeat(COMMIT_DIGITS);
const OLDER = "c".repeat(COMMIT_DIGITS);
const WINDOW_MS = 21_600_000;
const TABLE = {
  flatpak: {
    branch: "6.12",
    commit: { aarch64: THEIRS, x86_64: OURS },
    remote: "flathub",
    sdk: "org.kde.Sdk",
    url: "https://dl.flathub.org/repo/flathub.flatpakrepo",
  },
};
const PIN: FlatpakPin = parseFlatpakPin(TABLE, "platform.toml");
const INFO = `[Runtime]
name=org.kde.Sdk
runtime=runtime/org.kde.Sdk/x86_64/6.12

[Instance]
instance-id=1
runtime-commit=${OURS}
runtime-extensions=org.kde.Sdk.Locale=${THEIRS}
`;

/** One entry as `flatpak remote-info --log` prints it. */
const log = (commit: string, date: string): string =>
  `        Commit: ${commit}\n        Parent: ${OLDER}\n       Subject: Export\n          Date: ${date} +0000\n`;

describe("the pin", () => {
  test("is read with a commit for each processor", () => {
    expect(PIN.commits.x86_64).toBe(OURS);
    expect(PIN.commits.aarch64).toBe(THEIRS);
  });

  test("is refused when a commit is not 64 hexadecimal digits", () => {
    const short = {
      flatpak: {
        branch: "6.12",
        commit: { aarch64: THEIRS, x86_64: "abc" },
        remote: "flathub",
        sdk: "org.kde.Sdk",
        url: "https://dl.flathub.org/repo/flathub.flatpakrepo",
      },
    };
    expect(() => parseFlatpakPin(short, "platform.toml")).toThrow("x86_64");
  });

  test("names processors as Flatpak does", () => {
    expect(flatpakArch("x64")).toBe("x86_64");
    expect(flatpakArch("arm64")).toBe("aarch64");
    expect(() => flatpakArch("riscv64")).toThrow("riscv64");
  });
});

describe("the sandbox", () => {
  test("is read from /.flatpak-info", () => {
    expect(parseFlatpakInfo(INFO)).toEqual({
      commit: OURS,
      runtime: "runtime/org.kde.Sdk/x86_64/6.12",
    });
  });

  test("of the pinned SDK at the pinned commit is accepted", () => {
    expect(sandboxProblem(parseFlatpakInfo(INFO), PIN, "x86_64")).toBe("");
  });

  test("is missing outside, and the remedy enters it", () => {
    expect(sandboxProblem(false, PIN, "x86_64")).toContain("bun tools/sdk.ts run -- just");
  });

  test("at another commit names `just platform`", () => {
    const older = parseFlatpakInfo(INFO.replace(OURS, OLDER));
    expect(sandboxProblem(older, PIN, "x86_64")).toContain("just platform");
  });

  test("of another runtime enters the SDK", () => {
    const other = parseFlatpakInfo(INFO.replace("org.kde.Sdk/", "org.kde.Platform/"));
    expect(sandboxProblem(other, PIN, "x86_64")).toContain("bun tools/sdk.ts run");
  });
});

describe("the command that enters the SDK", () => {
  test("shares mise's directory outside home read-only and runs through it", () => {
    const setting = {
      checkout: "/home/a/zganda",
      mise: "/opt/brew/bin/mise",
      pin: PIN,
      shared: ["/opt/brew"],
    };
    const args = flatpakRunArgs(setting, ["just", "test"]);
    expect(args).toContain("--filesystem=/opt/brew:ro");
    expect(args).toContain("--env=PATH=/opt/brew/bin:/app/bin:/usr/bin");
    expect(args.slice(args.indexOf("org.kde.Sdk//6.12"))).toEqual([
      "org.kde.Sdk//6.12",
      "exec",
      "--",
      "just",
      "test",
    ]);
  });
});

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
    const changed = withCommits(written, { aarch64: THEIRS, x86_64: OURS });
    expect(changed).toBe(`# kept\n[flatpak.commit]\nx86_64 = "${OURS}"\naarch64 = "${THEIRS}"\n`);
  });

  test("is refused when a processor has no line to replace", () => {
    const written = `[flatpak.commit]\nx86_64 = "${OLDER}"\n`;
    expect(() => withCommits(written, { aarch64: THEIRS, x86_64: OURS })).toThrow("aarch64");
  });
});
