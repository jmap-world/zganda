// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * MSVC on Windows, for tools/platform.ts: the release of the Visual Studio Build Tools that
 * platform.toml pins, the check that the compiler in use is the one the variant was built with,
 * and the variables a build there needs besides the variant's own. The compiler is not part of a
 * variant, since Microsoft does not allow it to be redistributed.
 */

import * as lib from "./lib";
import { TOML, file, spawn, which } from "bun";
import { PINS } from "./platform-pins";
import { arch } from "node:process";
import { child } from "./workflows";
import { fetchAll } from "./reference-fetch";

const SHA256 = /^[0-9a-f]{64}$/u;
// With no arguments `cl` prints, for example,
// "Microsoft (R) C/C++ Optimizing Compiler Version 19.52.37032 for x64".
const CL_VERSION = /\bVersion (?<major>\d+)\.(?<minor>\d+)\.(?<build>\d+)/u;
const MINOR_DIGITS = 2;
const BUILD_DIGITS = 5;
const LAST_NAME = /[^/]+$/u;
/** Where MSYS2's installer puts its programs, gettext's among them. */
const MSYS2_BIN = "C:/msys64/usr/bin";
/** Strawberry Perl's programs, where its installer puts them. */
const PERL_BIN = "C:/Strawberry/perl/bin";

/** The Build Tools release of platform.toml's table `msvc`. */
export interface Msvc {
  /** The release of the Build Tools, such as `18.13.2`. */
  readonly version: string;
  /** The version of the `cl` that release installs, such as `19.52.37032`. */
  readonly compiler: string;
  /** Where Microsoft serves the release's installer. */
  readonly url: string;
  readonly sha256: string;
}

/** The Build Tools pin, from the text of platform.toml. */
export const parseMsvc = (pinsText: string): Msvc => {
  const table = child(TOML.parse(pinsText), "msvc", {});
  const text = (key: string): string => {
    const value = child(table, key, "");
    if (typeof value !== "string" || value === "") {
      throw new lib.RefusalError(`${PINS}: \`msvc.${key}\` is not a string`);
    }
    return value;
  };
  const sha256 = text("sha256");
  if (!SHA256.test(sha256)) {
    throw new lib.RefusalError(`${PINS}: \`msvc.sha256\` is not 64 hexadecimal digits`);
  }
  return { compiler: text("compiler"), sha256, url: text("url"), version: text("version") };
};

/**
 * Downloads the pinned installer into `directory` as `vs_BuildTools.exe`. One with another
 * checksum is refused and deleted.
 */
export const fetchInstaller = async (directory: string): Promise<void> => {
  const { sha256, url } = parseMsvc(await file(PINS).text());
  await fetchAll([{ name: "vs_BuildTools.exe", sha256, url }], directory);
};

/** `_MSC_FULL_VER` as the compiler defines it, such as `195237032`, from what `cl` prints. */
export const fullVersionOf = (banner: string): string => {
  const found = CL_VERSION.exec(banner);
  if (!found) {
    throw new lib.RefusalError("`cl` printed no `Version <major>.<minor>.<build>`");
  }
  const { major = "", minor = "", build = "" } = found.groups ?? {};
  return `${major}${minor.padStart(MINOR_DIGITS, "0")}${build.padStart(BUILD_DIGITS, "0")}`;
};

/**
 * Refuses a `cl` that is not the build of the compiler the variant was made with, older or
 * newer. A release variant's libraries are optimised at the final link, which only that build of
 * the compiler can do. A debug variant would link with another, but one rule serves both.
 */
export const checkMsvc = (banner: string, platformFullVersion: string, pinned: Msvc): void => {
  const found = fullVersionOf(banner);
  if (found !== platformFullVersion) {
    throw new lib.RefusalError(
      `cl's _MSC_FULL_VER ${found} is not the platform's ${platformFullVersion}: install the Visual Studio Build Tools ${pinned.version}, whose cl is ${pinned.compiler}, and run their vcvarsall.bat`,
    );
  }
};

/** The `cl` that vcvarsall.bat put on the path. */
const clPath = (): string => {
  const cl = which("cl");
  if (typeof cl !== "string") {
    throw new lib.RefusalError("`cl` is not on PATH: run vcvarsall.bat <x64|arm64> first");
  }
  return cl.replaceAll("\\", "/");
};

/** What `cl` prints when run with no arguments; it has no option that prints its version. */
export const clBanner = async (): Promise<string> => {
  const compiler = spawn([clPath()], { stderr: "pipe", stdout: "ignore" });
  const [banner] = await Promise.all([compiler.stderr.text(), compiler.exited]);
  return banner;
};

/** The variable that names cargo's linker for a processor, as Bun names processors. */
export const linkerVariable = (processor: string): string => {
  const names: Record<string, string> = { arm64: "AARCH64", x64: "X86_64" };
  const { [processor]: name } = names;
  if (typeof name !== "string") {
    throw new lib.RefusalError(`no Rust target for a ${processor} processor on Windows`);
  }
  return `CARGO_TARGET_${name}_PC_WINDOWS_MSVC_LINKER`;
};

/** Refuses a machine that lacks a program the build runs, naming what installs it. */
const refuseMissing = async (program: string, installer: string): Promise<void> => {
  if (!(await file(program).exists())) {
    throw new lib.RefusalError(`${program} is missing: install ${installer}`);
  }
};

/**
 * What a build on Windows needs besides the variant's own variables:
 *
 * - MSVC's `link.exe` by its full path, beside `cl`, since Git's shell puts a `link` of its own
 *   first on the path;
 * - the directory of gettext's `msgfmt` and `msgmerge`, which KI18n's package asks for and the
 *   variant does not hold. They are MSYS2's, which is never put on the path: its shell and tools
 *   would replace Git's and Windows' own;
 * - the pkg-config that KArchive's package asks for zstd: Strawberry Perl's, a Perl script.
 */
export const windowsEnv = async (): Promise<Record<string, string>> => {
  await refuseMissing(`${MSYS2_BIN}/msgfmt.exe`, "MSYS2");
  await refuseMissing(`${PERL_BIN}/perl.exe`, "Strawberry Perl");
  return {
    [linkerVariable(arch)]: clPath().replace(LAST_NAME, "link.exe"),
    ZGANDA_GETTEXT_DIR: MSYS2_BIN,
    ZGANDA_PERL_DIR: PERL_BIN,
  };
};
