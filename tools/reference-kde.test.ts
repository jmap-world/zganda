// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { describe, expect, test } from "bun:test";
import { packageVersionOf, rewrite, variantVersions } from "./reference-kde";

describe("the version a CMake package version file states", () => {
  test("is the line that sets it, not the one that adds the word size to it", () => {
    const cmake = [
      'set(PACKAGE_VERSION "6.33.0")',
      "if(NOT CMAKE_SIZEOF_VOID_P)",
      '  set(PACKAGE_VERSION "6.33.0 (64bit)")',
      "endif()",
    ].join("\r\n");
    expect(packageVersionOf(cmake, "a.cmake")).toBe("6.33.0");
  });

  test("is refused when no line sets one", () => {
    expect(() => packageVersionOf("set(OTHER 1)", "a.cmake")).toThrow("a.cmake: no line");
  });
});

describe("the versions a variant states", () => {
  test("are none without a variant, so that those written are kept", async () => {
    const versions = await variantVersions("");
    expect(versions.size).toBe(Number("0"));
  });
});

/** One table of the pin file, as written there. */
const entry = (name: string, version: string, sha256: string): string =>
  [
    "[[package]]",
    `name = "${name}"`,
    'series = "frameworks"',
    `version = "${version}"`,
    `sha256 = "${sha256}"`,
    "",
  ].join("\n");

describe("rewriting the KDE pin table", () => {
  test("changes the version and checksum of the packages named, and nothing else", () => {
    const toml = ["# a comment", entry("one", "1.0.0", "aa"), entry("two", "1.0.0", "bb")];
    const written = rewrite(toml.join("\n"), { two: { sha256: "cc", version: "2.0.0" } });
    expect(written).toBe(
      ["# a comment", entry("one", "1.0.0", "aa"), entry("two", "2.0.0", "cc")].join("\n"),
    );
  });
});
