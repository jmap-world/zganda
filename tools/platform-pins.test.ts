// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import {
  buildEnv,
  checkLlvm,
  envFileText,
  fillPlaceholders,
  llvmOfRustc,
  parsePin,
} from "./platform-pins";
import { describe, expect, test } from "bun:test";

const DIGEST_BYTES = 32;
const NOT_TEXT = 1;
const DIGEST = `sha256:${"ab".repeat(DIGEST_BYTES)}`;
const FLAGS = JSON.stringify({
  cflags: ["-Og", "-isysroot", "{sdk}"],
  cxxflags: ["-Og"],
  env: { CC: "{prefix}/toolchain/bin/clang", SOURCE_DATE_EPOCH: 7 },
  ldflags: [],
  rustflags: ["-Ctarget-cpu=apple-m1", "--remap-path-prefix={build}=."],
});

describe("a pin", () => {
  test("is a repository, a tag and the digest of an index", () => {
    const pin = parsePin(
      "macos-arm64-release",
      `ghcr.io/o/p:macos-arm64-release-apple-m1@${DIGEST}`,
    );
    expect(pin.repository).toBe("ghcr.io/o/p");
    expect(pin.tag).toBe("macos-arm64-release-apple-m1");
    expect(pin.digest).toBe(DIGEST);
  });

  test("is refused without a digest, or with a short one", () => {
    expect(() => parsePin("k", "ghcr.io/o/p:tag")).toThrow("is not <repository>");
    expect(() => parsePin("k", "ghcr.io/o/p:tag@sha256:abcd")).toThrow("is not <repository>");
    expect(() => parsePin("k", NOT_TEXT)).toThrow("is not a string");
  });
});

describe("the build environment", () => {
  const filled = fillPlaceholders(FLAGS, { "{build}": "/src", "{prefix}": "/p", "{sdk}": "/sdk" });
  const debug = { digest: DIGEST, key: "macos-arm64-debug" };
  const release = { digest: DIGEST, key: "macos-arm64-release" };
  const variables = buildEnv(filled, "/p", release);

  test("ends CXXFLAGS with the pin's digest, so that a moved pin builds the C++ again", () => {
    expect(variables["CXXFLAGS"]).toBe(`-Og -DZGANDA_PLATFORM_PIN=${"ab".repeat(DIGEST_BYTES)}`);
    expect(variables["CFLAGS"]).not.toContain("ZGANDA_PLATFORM_PIN");
  });

  test("holds the variant's variables and flags with the placeholders filled", () => {
    expect(variables["CC"]).toBe("/p/toolchain/bin/clang");
    expect(variables["SOURCE_DATE_EPOCH"]).toBe("7");
    expect(variables["CFLAGS"]).toBe("-Og -isysroot /sdk");
    expect(variables["ZGANDA_PLATFORM_PREFIX"]).toBe("/p");
    expect(variables["QT_HOST_PATH"]).toBe("/p/host");
  });

  test("is written sorted, each value between single quotes", () => {
    const unsorted = Object.fromEntries([
      ["BB", "two words"],
      ["AA", "$HOME"],
    ]);
    expect(envFileText(unsorted)).toBe("AA='$HOME'\nBB='two words'\n");
  });

  test("refuses a value a single-quoted line cannot hold", () => {
    expect(() => envFileText({ AA: "it's" })).toThrow("holds a quote");
    expect(() => envFileText({ AA: "one\ntwo" })).toThrow("holds a quote");
  });

  test("refuses a flags file without its lists", () => {
    expect(() => buildEnv(JSON.stringify({ env: {} }), "/p", debug)).toThrow(
      "must be a list of strings",
    );
    expect(() => buildEnv("[]", "/p", debug)).toThrow("must hold the variant's flags");
  });
});

describe("rustc's flags", () => {
  const filled = fillPlaceholders(FLAGS, { "{build}": "/src", "{prefix}": "/p", "{sdk}": "/sdk" });
  const of = (kind: string): Record<string, string> =>
    buildEnv(filled, "/p", { digest: DIGEST, key: `macos-arm64-${kind}` });

  test("of a release variant keep the remap of the repository's paths", () => {
    expect(of("release")["CARGO_ENCODED_RUSTFLAGS"]).toBe(
      "-Ctarget-cpu=apple-m1\u001F--remap-path-prefix=/src=.",
    );
  });

  test("of a debug variant leave the remap out, so that the compiler prints real paths", () => {
    expect(of("debug")["CARGO_ENCODED_RUSTFLAGS"]).toBe("-Ctarget-cpu=apple-m1");
    expect(of("debug")["CFLAGS"]).toBe(of("release")["CFLAGS"]);
  });
});

describe("rustc's LLVM", () => {
  test("is read from the verbose version", () => {
    expect(llvmOfRustc("rustc 1.100.1\nhost: aarch64-apple-darwin\nLLVM version: 23.1.5\n")).toBe(
      "23.1.5",
    );
    expect(() => llvmOfRustc("rustc 1.100.1")).toThrow("no `LLVM version:` line");
  });

  test("may be the platform's or older, never newer", () => {
    checkLlvm("23.1.5", "23.1.5");
    checkLlvm("22.9.9", "23.1.5");
    expect(() => {
      checkLlvm("23.1.6", "23.1.5");
    }).toThrow("is newer than the platform's");
    expect(() => {
      checkLlvm("24.0.0", "23.1.5");
    }).toThrow("is newer than the platform's");
  });
});
