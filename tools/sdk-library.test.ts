// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { afterEach, beforeEach, describe, expect, test } from "bun:test";
import { file, write } from "bun";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { REPO } from "./platform-pins";
import { applyPatch } from "./sdk-library";

const BEFORE = "first\nsecond\n";
const AFTER = "first\nchanged\n";
const PATCH = `A line that says why.

diff --git a/src/page.qml b/src/page.qml
--- a/src/page.qml
+++ b/src/page.qml
@@ -1,2 +1,2 @@
 first
-second
+changed
`;

/** A directory inside this checkout, where the library is unpacked too. */
let work = "";

beforeEach(async () => {
  await mkdir(`${REPO}/build`, { recursive: true });
  work = await mkdtemp(`${REPO}/build/patch-test-`);
  await write(`${work}/mend.patch`, PATCH);
});

afterEach(async () => {
  await rm(work, { force: true, recursive: true });
});

describe("the library's patch", () => {
  test("changes the source, though git ignores the directory it is in", async () => {
    await write(`${work}/source/src/page.qml`, BEFORE);
    await applyPatch(`${work}/mend.patch`, `${work}/source`);
    expect(await file(`${work}/source/src/page.qml`).text()).toBe(AFTER);
  });

  test("is refused, by name, when the source is not the one it was made for", async () => {
    await write(`${work}/source/src/page.qml`, AFTER);
    const refusal = await applyPatch(`${work}/mend.patch`, `${work}/source`).catch(String);
    expect(refusal).toContain("mend.patch does not apply");
  });
});
