// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The pin table platform.toml and the build environment of a variant, for tools/platform.ts:
 * which variant this machine builds against, and what its flags file says once its
 * placeholders are filled.
 */

import * as lib from "./lib";
import { TOML, file } from "bun";
import { arch, platform } from "node:process";
import { child, isRecord } from "./workflows";

export const REPO = import.meta.dir.replace(/[/\\]tools$/u, "").replaceAll("\\", "/");
export const PINS = `${REPO}/platform.toml`;

/** The file of a variant's base layer that gives its flags to programs built against it. */
export const FLAGS_FILE = "share/zganda-platform/flags.json";

/** The separator of the arguments in `CARGO_ENCODED_RUSTFLAGS`, which may hold spaces. */
const UNIT_SEPARATOR = "\u001F";
const REFERENCE =
  /^(?<repository>[a-z0-9./-]+):(?<tag>[a-z0-9.-]+)@(?<digest>sha256:[0-9a-f]{64})$/u;
const LINE_BREAK = /\r?\n/u;
const LLVM_LINE = /^LLVM version:\s*(?<version>\S+)\s*$/u;
const VERSION = /^(?<major>\d+)\.(?<minor>\d+)\.(?<patch>\d+)$/u;
const SAME = 0;

/** One variant of platform.toml. */
export interface Pin {
  /** `<system>-<processor>-<kind>`, also the name of its directory under build/platform/. */
  readonly key: string;
  /** The whole value, as written: what the unpacked prefix is stamped with. */
  readonly reference: string;
  readonly repository: string;
  /** The variant's name in the registry, such as `macos-arm64-release-apple-m1`. */
  readonly tag: string;
  /** The digest of the variant's index. */
  readonly digest: string;
}

/** A pin from its key and its value `<repository>:<tag>@sha256:<digest>`. */
export const parsePin = (key: string, reference: unknown): Pin => {
  if (typeof reference !== "string") {
    throw new lib.RefusalError(`${PINS}: \`${key}\` is not a string`);
  }
  const found = REFERENCE.exec(reference);
  if (!found) {
    throw new lib.RefusalError(
      `${PINS}: \`${key}\` is not <repository>:<tag>@sha256:<64 hexadecimal digits>`,
    );
  }
  const { repository = "", tag = "", digest = "" } = found.groups ?? {};
  return { digest, key, reference, repository, tag };
};

/** The key of this machine's variant of a kind: `macos-arm64-debug` on an Apple silicon Mac. */
export const hostKey = (kind: string): string => {
  const system = platform.replace("darwin", "macos").replace("win32", "windows");
  return `${system}-${arch}-${kind}`;
};

/** The pin of `key`, refused when platform.toml has none: the machine has no variant. */
export const readPin = async (key: string): Promise<Pin> => {
  const parsed: unknown = TOML.parse(await file(PINS).text());
  if (typeof parsed !== "object" || parsed === null || !("variants" in parsed)) {
    throw new lib.RefusalError(`${PINS}: no table \`variants\``);
  }
  const { variants } = parsed;
  if (!isRecord(variants) || !(key in variants)) {
    throw new lib.RefusalError(`${PINS}: no variant \`${key}\`, the one this machine would use`);
  }
  return parsePin(key, variants[key]);
};

/** A text with each placeholder replaced by its value. */
export const fillPlaceholders = (
  text: string,
  values: Readonly<Record<string, string>>,
): string => {
  let filled = text;
  for (const [name, value] of Object.entries(values)) {
    filled = filled.replaceAll(name, value);
  }
  return filled;
};

const texts = (value: unknown, key: string): string[] => {
  if (!Array.isArray(value) || !value.every((item) => typeof item === "string")) {
    throw new lib.RefusalError(`${FLAGS_FILE}: \`${key}\` must be a list of strings`);
  }
  return value;
};

/** The qmake of the variant in `prefix`, in the form this system writes paths. */
const qmakeOf = (prefix: string): string => {
  const qmake = `${prefix}/bin/qmake`;
  if (platform === "win32") {
    return `${qmake}.exe`.replaceAll("/", "\\");
  }
  return qmake;
};

/**
 * The environment a build against the variant in `prefix` runs with, from the text of its flags
 * file with the placeholders already filled: the variant's own variables and flags, which cargo,
 * the cc crate and CMake all read, its qmake, which CXX-Qt asks, and where CMake finds its
 * packages and the tools of the build machine.
 *
 * CXXFLAGS ends with a definition of the pin's digest, which no source reads. A moved pin
 * unpacks at the same paths, so nothing else tells the cc crate that the headers changed; it
 * builds again when CXXFLAGS changes, and so every C++ build depends on the pin.
 *
 * A debug variant leaves out rustc's remap of paths, which also changes the paths the compiler
 * prints: the expected output of a compile-fail test names the real ones.
 */
export const buildEnv = (
  flagsText: string,
  prefix: string,
  pin: Pick<Pin, "digest" | "key">,
): Record<string, string> => {
  const flags: unknown = JSON.parse(flagsText);
  const own = child(flags, "env", false);
  if (typeof own !== "object" || own === null) {
    throw new lib.RefusalError(`${FLAGS_FILE} must hold the variant's flags and its \`env\``);
  }
  const listed = (key: string): string[] => texts(child(flags, key, false), key);
  const variables: Record<string, string> = {};
  for (const [name, value] of Object.entries(own)) {
    variables[name] = String(value);
  }
  const rustflags = listed("rustflags").filter(
    (flag) => !(pin.key.endsWith("-debug") && flag.startsWith("--remap-path-prefix=")),
  );
  return Object.assign(variables, {
    CARGO_ENCODED_RUSTFLAGS: rustflags.join(UNIT_SEPARATOR),
    CFLAGS: listed("cflags").join(" "),
    CMAKE_PREFIX_PATH: prefix,
    CXXFLAGS: [
      ...listed("cxxflags"),
      `-DZGANDA_PLATFORM_PIN=${pin.digest.replace("sha256:", "")}`,
    ].join(" "),
    LDFLAGS: listed("ldflags").join(" "),
    QMAKE: qmakeOf(prefix),
    QT_HOST_PATH: `${prefix}/host`,
    ZGANDA_PLATFORM_PREFIX: prefix,
  });
};

/**
 * The environment as a file mise loads: one `NAME='value'` a line, sorted. Between single quotes
 * nothing is expanded; a value that holds one, or a line break, cannot be written and is refused.
 */
export const envFileText = (variables: Readonly<Record<string, string>>): string => {
  const lines = Object.keys(variables)
    .toSorted((left, right) => left.localeCompare(right))
    .map((name) => {
      const value = String(variables[name]);
      if (value.includes("'") || LINE_BREAK.test(value)) {
        throw new lib.RefusalError(`${name} holds a quote or a line break: ${value}`);
      }
      return `${name}='${value}'\n`;
    });
  return lines.join("");
};

/** The version on the `LLVM version:` line of `rustc -vV`, such as `23.1.5`. */
export const llvmOfRustc = (rustcVerbose: string): string => {
  for (const line of rustcVerbose.split(LINE_BREAK)) {
    const found = LLVM_LINE.exec(line.trim());
    if (found) {
      const { version = "" } = found.groups ?? {};
      return version;
    }
  }
  throw new lib.RefusalError("`rustc -vV` printed no `LLVM version:` line");
};

const partsOf = (version: string, whose: string): number[] => {
  const found = VERSION.exec(version);
  if (!found) {
    throw new lib.RefusalError(
      `${whose} LLVM version \`${version}\` is not <major>.<minor>.<patch>`,
    );
  }
  const { major = "", minor = "", patch = "" } = found.groups ?? {};
  return [major, minor, patch].map(Number);
};

/**
 * Refuses a rustc whose LLVM is newer than the platform's. The platform's linker reads the
 * bitcode of both in a link with optimisation across languages, and an older LLVM cannot read a
 * newer one's.
 */
export const checkLlvm = (rustcLlvm: string, platformLlvm: string): void => {
  const rustc = partsOf(rustcLlvm, "rustc's");
  const theirs = partsOf(platformLlvm, "the platform's");
  const differs = rustc.findIndex((part, index) => part !== theirs[index]);
  if (differs >= SAME && (rustc[differs] ?? SAME) > (theirs[differs] ?? SAME)) {
    throw new lib.RefusalError(
      `rustc's LLVM ${rustcLlvm} is newer than the platform's LLVM ${platformLlvm}: hold Rust at a release with LLVM ${platformLlvm} or older until the platform's moves`,
    );
  }
};
