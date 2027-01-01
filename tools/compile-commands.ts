// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Writes target/compile_commands.json, the compilation database clangd reads (.clangd points it
 * there), for the shim's C++ and the C++ CXX-Qt generates for it. The cc crate, which CXX-Qt
 * compiles the shim with, writes no such file, but with CC_ENABLE_DEBUG_OUTPUT set it prints each
 * compiler command as a `running:` line in the build script's output. This script builds the shim
 * with that variable set and turns those lines into the database. When Cargo finds the build
 * script fresh and does not run it, the newest output holds no such line; the script then marks
 * build.rs as changed and builds once more.
 */

import * as lib from "./lib";
import { $, Glob, file, write } from "bun";
import path from "node:path";
import { utimes } from "node:fs/promises";

const NONE = 0;
const ROOT = path.resolve(import.meta.dir, "..");
const SHIM = path.join(ROOT, "crates/shim");
const BUILD_SCRIPT = path.join(SHIM, "build.rs");
const OUTPUTS = "target/debug/build/zganda-shim/*/run/stdout";
const DATABASE = path.join(ROOT, "target/compile_commands.json");
const RUNNING = "running: ";
/** One argument as cc prints it: Rust's debug form of a string, which JSON reads the same way. */
const QUOTED = /"(?:[^"\\]|\\.)*"/gu;
const SOURCE = /\.(?:c|cc|cpp|cxx)$/u;
/** The file cc compiles to test whether the compiler accepts a flag; it is not part of the shim. */
const FLAG_CHECK = "flag_check.cpp";

interface Entry {
  readonly arguments: readonly string[];
  readonly directory: string;
  readonly file: string;
}

/** Builds the shim with cc's command lines turned on. */
const build = async (): Promise<void> => {
  await $`CC_ENABLE_DEBUG_OUTPUT=1 cargo build --package zganda-shim --features testing`
    .cwd(ROOT)
    .quiet();
};

/** The text of the build script's newest output, or the empty string when there is none. */
const newestOutput = async (): Promise<string> => {
  let newest = "";
  let newestTime = Number.NEGATIVE_INFINITY;
  for await (const name of new Glob(OUTPUTS).scan({ absolute: true, cwd: ROOT })) {
    const stat = await file(name).stat();
    if (stat.mtimeMs > newestTime) {
      newest = name;
      newestTime = stat.mtimeMs;
    }
  }
  if (newest === "") {
    return "";
  }
  return file(newest).text();
};

/** One argument of a `running:` line, read from its quoted form. */
const unquote = (word: string): unknown => {
  const parsed: unknown = JSON.parse(word);
  return parsed;
};

/** The database entry for one `running:` line, or none when the command compiles no source. */
const entryOf = (line: string): Entry[] => {
  const words = (line.slice(RUNNING.length).match(QUOTED) ?? []).map((word) => unquote(word));
  const args = words.filter((word) => typeof word === "string");
  const source = args.findLast((word) => SOURCE.test(word));
  if (typeof source !== "string" || !args.includes("-c") || source.endsWith(FLAG_CHECK)) {
    return [];
  }
  return [{ arguments: args, directory: SHIM, file: path.resolve(SHIM, source) }];
};

/** Every entry the output's `running:` lines give, the last one for each source file. */
const entriesOf = (output: string): Entry[] => {
  const byFile = new Map<string, Entry>();
  for (const line of output.split("\n")) {
    if (line.startsWith(RUNNING)) {
      for (const entry of entryOf(line)) {
        byFile.set(entry.file, entry);
      }
    }
  }
  return [...byFile.values()];
};

/** Builds the shim and reads its entries, marking build.rs changed first when `rerun` is set. */
const buildAndRead = async (rerun: boolean): Promise<Entry[]> => {
  if (rerun) {
    const now = new Date();
    await utimes(BUILD_SCRIPT, now, now);
  }
  await build();
  return entriesOf(await newestOutput());
};

await lib.runMain(async () => {
  let entries = await buildAndRead(false);
  if (entries.length === NONE) {
    entries = await buildAndRead(true);
  }
  if (entries.length === NONE) {
    throw new lib.RefusalError(`no compiler command in the newest ${OUTPUTS}`);
  }
  await write(DATABASE, `${JSON.stringify(entries)}\n`);
  await lib.say(`${path.relative(ROOT, DATABASE)}: ${entries.length} files`);
});
