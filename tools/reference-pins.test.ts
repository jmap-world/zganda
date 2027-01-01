// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { describe, expect, test } from "bun:test";
import { rewriteQtVersion } from "./reference-pins";

/** A table with another `version` line above [qt]'s. */
const table = (qt: string): string =>
  ["[other]", 'version = "v1.0.0"', "", "[qt]", `version = "${qt}"`, "modules = []", ""].join("\n");

describe("rewriting Qt's version", () => {
  test("changes the line under [qt] alone", () => {
    expect(rewriteQtVersion(table("1.2.3"), "4.5.6")).toBe(table("4.5.6"));
  });

  test("is refused for what is not a version", () => {
    expect(() => rewriteQtVersion(table("1.2.3"), "")).toThrow("not <major>.<minor>.<patch>");
  });

  test("is refused when [qt] has no version line", () => {
    expect(() => rewriteQtVersion("[qt]\nmodules = []\n", "4.5.6")).toThrow("no `version` line");
  });
});
