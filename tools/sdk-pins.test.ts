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
  parseFlatpakPin,
  placeMise,
  subpathArgs,
} from "./sdk-pins";
import { describe, expect, test } from "bun:test";
import { languageProblem, parseFlatpakInfo, sandboxProblem } from "./sdk-sandbox";
import { matchingCommit, parseLog, withCommits } from "./sdk-log";

const COMMIT_DIGITS = 64;
const OURS = "a".repeat(COMMIT_DIGITS);
const THEIRS = "b".repeat(COMMIT_DIGITS);
const OLDER = "c".repeat(COMMIT_DIGITS);
const LLVM = "d".repeat(COMMIT_DIGITS);
const LLVM_ARM = "e".repeat(COMMIT_DIGITS);
const LOCALE_ARM = "f".repeat(COMMIT_DIGITS);
const EXTENSION = {
  branch: "26.08",
  commit: { aarch64: LLVM_ARM, x86_64: LLVM },
  id: "org.freedesktop.Sdk.Extension.llvm23",
};
const LOCALE = {
  branch: "6.12",
  commit: { aarch64: LOCALE_ARM, x86_64: THEIRS },
  id: "org.kde.Sdk.Locale",
  languages: ["fa"],
};
const WINDOW_MS = 21_600_000;
const TABLE = {
  flatpak: {
    branch: "6.12",
    commit: { aarch64: THEIRS, x86_64: OURS },
    extension: EXTENSION,
    locale: LOCALE,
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
runtime-extensions=org.kde.Sdk.Locale=${THEIRS};org.freedesktop.Sdk.Extension.llvm23=${LLVM}
`;

/** One entry as `flatpak remote-info --log` prints it. */
const log = (commit: string, date: string): string =>
  `        Commit: ${commit}\n        Parent: ${OLDER}\n       Subject: Export\n          Date: ${date} +0000\n`;

describe("the pin", () => {
  test("is read with a commit for each processor", () => {
    expect(PIN.sdk.commits.x86_64).toBe(OURS);
    expect(PIN.sdk.commits.aarch64).toBe(THEIRS);
    expect(PIN.extension.commits.aarch64).toBe(LLVM_ARM);
    expect(PIN.locale.commits.aarch64).toBe(LOCALE_ARM);
    expect(PIN.locale.languages).toEqual(["fa"]);
  });

  test("is refused unless its languages are codes", () => {
    for (const languages of [[], ["fa", "../de"], "fa"]) {
      const locale = { branch: "6.12", commit: LOCALE.commit, id: LOCALE.id, languages };
      const table = {
        flatpak: {
          branch: "6.12",
          commit: TABLE.flatpak.commit,
          extension: EXTENSION,
          locale,
          remote: "flathub",
          sdk: "org.kde.Sdk",
          url: TABLE.flatpak.url,
        },
      };
      expect(() => parseFlatpakPin(table, "platform.toml")).toThrow("languages");
    }
  });

  test("is refused when a commit is not 64 hexadecimal digits", () => {
    const short = {
      flatpak: {
        branch: "6.12",
        commit: { aarch64: THEIRS, x86_64: "abc" },
        extension: EXTENSION,
        locale: LOCALE,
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
    const sandbox = parseFlatpakInfo(INFO);
    expect(sandbox.commit).toBe(OURS);
    expect(sandbox.runtime).toBe("runtime/org.kde.Sdk/x86_64/6.12");
    expect(sandbox.extensions["org.freedesktop.Sdk.Extension.llvm23"]).toBe(LLVM);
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

  test("without the pinned extension names `just platform`", () => {
    const without = parseFlatpakInfo(
      INFO.replace(`;org.freedesktop.Sdk.Extension.llvm23=${LLVM}`, ""),
    );
    expect(sandboxProblem(without, PIN, "x86_64")).toContain("llvm23 is not mounted");
    const older = parseFlatpakInfo(INFO.replace(LLVM, OLDER));
    expect(sandboxProblem(older, PIN, "x86_64")).toContain("just platform");
  });

  test("with other translations than the pinned names `just platform`", () => {
    const older = parseFlatpakInfo(INFO.replace(THEIRS, OLDER));
    expect(sandboxProblem(older, PIN, "x86_64")).toContain(`org.kde.Sdk.Locale is ${OLDER}`);
  });

  test("of another runtime enters the SDK", () => {
    const other = parseFlatpakInfo(INFO.replace("org.kde.Sdk/", "org.kde.Platform/"));
    expect(sandboxProblem(other, PIN, "x86_64")).toContain("bun tools/sdk.ts run");
  });
});

describe("the languages of the translations", () => {
  test("are accepted when the pinned ones are among them", () => {
    expect(languageProblem(PIN.locale, ["de", "fa"])).toBe("");
  });

  test("are refused, by name, when a pinned one is missing", () => {
    const problem = languageProblem(PIN.locale, ["de"]);
    expect(problem).toContain("org.kde.Sdk.Locale holds no translations for fa");
    expect(problem).toContain("just platform");
  });

  test("ask nothing of what has none", () => {
    expect(languageProblem(PIN.sdk, [])).toBe("");
  });

  test("are installed beside English and those already there", () => {
    expect(subpathArgs(PIN.locale, ["de", "fa"])).toEqual([
      "--subpath=/de",
      "--subpath=/en",
      "--subpath=/fa",
    ]);
    expect(subpathArgs(PIN.locale, [])).toEqual(["--subpath=/en", "--subpath=/fa"]);
  });

  test("leave what has none installed whole", () => {
    expect(subpathArgs(PIN.extension, [])).toEqual([]);
  });
});

describe("the command that enters the SDK", () => {
  test("shares mise's directory outside home read-only and runs through it", () => {
    const place = { filesystems: ["/opt/brew:ro"], mise: "/opt/brew/bin/mise" };
    const args = flatpakRunArgs({ checkout: "/home/a/zganda", pin: PIN, place }, ["just", "test"]);
    expect(args).toContain("--filesystem=/opt/brew:ro");
    expect(args).toContain("--env=PATH=/opt/brew/bin:/app/bin:/usr/bin:/usr/lib/sdk/llvm23/bin");
    expect(args.slice(args.indexOf("org.kde.Sdk//6.12"))).toEqual([
      "org.kde.Sdk//6.12",
      "exec",
      "--",
      "just",
      "test",
    ]);
  });

  test("finds mise in the home directory without sharing more", () => {
    expect(placeMise("/home/a/.local/bin/mise", "/home/a", "")).toEqual({
      filesystems: [],
      mise: "/home/a/.local/bin/mise",
    });
  });

  test("shares the whole Homebrew prefix of a Homebrew mise", () => {
    const place = placeMise(
      "/home/linuxbrew/.linuxbrew/bin/mise",
      "/home/a",
      "/home/linuxbrew/.linuxbrew",
    );
    expect(place.filesystems).toEqual(["/home/linuxbrew/.linuxbrew:ro"]);
  });

  test("reaches a mise under /usr through the host's system", () => {
    const place = placeMise("/usr/local/bin/mise", "/home/a", "");
    expect(place).toEqual({ filesystems: ["host-os:ro"], mise: "/run/host/usr/local/bin/mise" });
    const args = flatpakRunArgs({ checkout: "/home/a/zganda", pin: PIN, place }, ["just"]);
    expect(args).toContain("--filesystem=host-os:ro");
    expect(args).toContain("--command=/run/host/usr/local/bin/mise");
    expect(args).toContain(
      "--env=PATH=/run/host/usr/local/bin:/app/bin:/usr/bin:/usr/lib/sdk/llvm23/bin",
    );
  });

  test("shares any other directory of mise", () => {
    expect(placeMise("/opt/mise/bin/mise", "/home/a", "").filesystems).toEqual([
      "/opt/mise/bin:ro",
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
