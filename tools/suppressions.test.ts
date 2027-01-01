// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { $, write } from "bun";
import { afterAll, describe, expect, test } from "bun:test";
import { mkdtemp, rm } from "node:fs/promises";
import path from "node:path";
import { tmpdir } from "node:os";

const SCRIPT = path.join(import.meta.dir, "suppressions.ts");
const ACCEPTED = 0;
const REFUSED = 1;
const directories: string[] = [];

/** What the script says of a tree whose one module, `bridge`, is declared expecting `lints`. */
const check = async (lints: string, source: string): Promise<{ code: number; errors: string }> => {
  const directory = await mkdtemp(path.join(tmpdir(), "zganda-suppressions-"));
  directories.push(directory);
  // The attribute is put together here, so that the script does not find one in this file.
  const attribute = ["#[", "expect", `(${lints}, reason = "the macro's code")]`].join("");
  await write(path.join(directory, "lib.rs"), `${attribute}\npub mod bridge;\n`);
  await write(path.join(directory, "bridge.rs"), source);
  await $`git init --quiet && git add lib.rs bridge.rs`.cwd(directory).quiet();
  const result = await $`bun ${SCRIPT}`.cwd(directory).quiet().nothrow();
  return { code: result.exitCode, errors: result.stderr.toString() };
};

const BRIDGE = "#[cxx_qt::bridge]\npub mod qobject {}\n";

afterAll(async () => {
  await Promise.all(
    directories.map(async (directory) => {
      await rm(directory, { force: true, recursive: true });
    }),
  );
});

describe("the grant for a bridge", () => {
  test("accepts the lints that fire in the code of an enum", async () => {
    const lints = "unnameable_types, clippy::multiple_inherent_impl, missing_debug_implementations";
    expect(await check(lints, BRIDGE)).toEqual({ code: ACCEPTED, errors: "" });
  });

  test("refuses a lint that is not on the list", async () => {
    const { code, errors } = await check("unnameable_types, dead_code", BRIDGE);
    expect(code).toBe(REFUSED);
    expect(errors).toContain("lib.rs:1: suppression: ");
  });

  test("refuses a module that holds no bridge", async () => {
    const { code } = await check("unnameable_types", "pub struct Plain;\n");
    expect(code).toBe(REFUSED);
  });
});
