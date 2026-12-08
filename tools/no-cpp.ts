// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

// Fails on any tracked C or C++ source or header outside crates/shim/. CXX-Qt's generated C++ is
// Written under build/, which is not tracked.

import * as lib from "./lib";
import { stderr, write } from "bun";
import process from "node:process";

const CPP_EXTENSION = /\.(?:c|cc|cpp|cxx|h|hh|hpp|hxx|m|mm)$/iu;
const NONE = 0;
const SHIM = "crates/shim/";

await lib.runMain(async () => {
  const names = await lib.readTracked();
  const lines = names
    .filter((name) => CPP_EXTENSION.test(name) && !name.startsWith(SHIM))
    .map((name) => lib.fileFinding(name, "C or C++ outside crates/shim/"));
  if (lines.length > NONE) {
    await write(stderr, `${lines.join("\n")}\n`);
    process.exitCode = 1;
  }
});
