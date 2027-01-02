// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { describe, expect, test } from "bun:test";
import { libraryProblem, libraryStamp, parseLibraryPin } from "./sdk-library-pins";

const GIT_DIGITS = 40;
const SHA_DIGITS = 64;
const COMMIT = "f".repeat(GIT_DIGITS);
const OTHER_COMMIT = "1".repeat(GIT_DIGITS);
const SDK = "a".repeat(SHA_DIGITS);
const OTHER_SDK = "c".repeat(SHA_DIGITS);
const HASH = "2".repeat(SHA_DIGITS);
const PATCH = "3".repeat(SHA_DIGITS);
const OTHER_PATCH = "4".repeat(SHA_DIGITS);
const URL = "https://example.org/library/{commit}.tar.gz";

/** The parsed platform.toml of a table that holds `entries`. */
const written = (entries: readonly (readonly [string, string])[]): unknown => ({
  "app-components": Object.fromEntries(entries),
});

const ENTRIES = [
  ["url", URL],
  ["commit", COMMIT],
  ["sha256", HASH],
] as const;

/** The table's entries with one value changed. */
const changed = (key: string, value: string): unknown => {
  const others = ENTRIES.filter(([name]) => name !== key);
  return written([...others, [key, value]]);
};

const PIN = parseLibraryPin(written(ENTRIES), "platform.toml");
const WANTED = { patchHash: PATCH, pin: PIN, sdkCommit: SDK };

describe("the library's pin", () => {
  test("is read whole, with the commit filled into the address", () => {
    expect(PIN).toEqual({
      commit: COMMIT,
      sha256: HASH,
      url: `https://example.org/library/${COMMIT}.tar.gz`,
    });
  });

  test("is refused, naming the key, when one is missing", () => {
    for (const [key] of ENTRIES) {
      const without = written(ENTRIES.filter(([name]) => name !== key));
      expect(() => parseLibraryPin(without, "platform.toml")).toThrow(`\`${key}\``);
    }
    expect(() => parseLibraryPin({}, "platform.toml")).toThrow("[app-components]");
  });

  test("is refused, naming the key, when a value is not of its shape", () => {
    for (const [key, value] of [
      ["commit", "f5fc86e"],
      ["sha256", COMMIT],
      ["url", "https://example.org/library.tar.gz"],
    ] as const) {
      expect(() => parseLibraryPin(changed(key, value), "platform.toml")).toThrow(`\`${key}\``);
    }
  });
});

describe("the library's stamp", () => {
  test("of the pinned library built with its patch and the pinned SDK is accepted", () => {
    expect(libraryProblem(libraryStamp(WANTED), WANTED)).toBe("");
  });

  test("is missing when the library was never built", () => {
    expect(libraryProblem(false, WANTED)).toContain("just platform");
  });

  test("of another commit of the library is stale", () => {
    const other = parseLibraryPin(changed("commit", OTHER_COMMIT), "platform.toml");
    const problem = libraryProblem(
      libraryStamp({ patchHash: PATCH, pin: other, sdkCommit: SDK }),
      WANTED,
    );
    expect(problem).toContain("just platform");
    expect(problem).toContain(OTHER_COMMIT);
  });

  test("of another commit of the SDK is stale", () => {
    const stamp = libraryStamp({ patchHash: PATCH, pin: PIN, sdkCommit: OTHER_SDK });
    expect(libraryProblem(stamp, WANTED)).toContain("just platform");
  });

  test("of another patch is stale", () => {
    const problem = libraryProblem(
      libraryStamp({ patchHash: OTHER_PATCH, pin: PIN, sdkCommit: SDK }),
      WANTED,
    );
    expect(problem).toContain("just platform");
    expect(problem).toContain(OTHER_PATCH);
  });
});
