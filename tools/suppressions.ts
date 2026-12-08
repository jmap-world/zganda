// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Finds suppressions in tracked text files, and the ignore and configuration files of betterleaks
 * and gitleaks. Every pattern brackets one character, so this file never matches itself. Markdown
 * is not scanned: the documents quote the forms they forbid. There is no allowlist: an exclusion
 * the owner grants lives in a tool's configuration.
 */

import * as lib from "./lib";
import { $, stderr, write } from "bun";
import path from "node:path";
import process from "node:process";
import { readdir } from "node:fs/promises";

const FORMS = [
  "#!?[[][ ]*(allow|expect)[ ]*[(]",
  "cfg_attr[(].*(allow|expect)[(]",
  "rustfmt[:][:]skip",
  "qmllint[ ]disable",
  "(oxlint|eslint)[-]disable",
  "oxfmt[-]ignore",
  "prettier[-]ignore",
  "@ts[-](ignore|expect-error|nocheck)",
  "clang-format[ ]off",
  "REUSE[-]IgnoreStart",
  "zizmor[:][ ]*ignore",
  "shellcheck[ ]disable",
  "betterleaks[:]allow",
  "gitleaks[:]allow",
];
const IGNORE_FILES = new Set([
  ".betterleaksignore",
  ".gitleaksignore",
  ".betterleaks.toml",
  ".gitleaks.toml",
]);
const NONE = 0;
const NO_MATCH = 1;

/** One finding per line of a tracked text file, other than Markdown, that holds a form. */
const inContents = async (): Promise<string[]> => {
  const patterns = FORMS.flatMap((form) => ["-e", form]);
  const result = await $`git grep -I -i -n -E ${patterns} -- . ${":(exclude)*.md"}`
    .quiet()
    .nothrow();
  if (result.exitCode === NO_MATCH) {
    return [];
  }
  if (result.exitCode !== NONE) {
    throw new lib.RefusalError(`git grep failed: ${result.stderr.toString().trim()}`);
  }
  return result.stdout
    .toString()
    .split("\n")
    .filter((hit) => hit !== "")
    .map((hit) => {
      const [name = "", line = "", ...text] = hit.split(":");
      return lib.finding(name, Number(line), `suppression: ${text.join(":").trim()}`);
    });
};

/** The ignore and configuration files tracked anywhere, and those present in the root. */
const ignoreFiles = async (): Promise<string[]> => {
  const [tracked, root] = await Promise.all([lib.readTracked(), readdir(process.cwd())]);
  const names = [...tracked, ...root].filter((name) => IGNORE_FILES.has(path.basename(name)));
  return [...new Set(names)].map((name) =>
    lib.fileFinding(name, "a file a tool reads to pass over findings"),
  );
};

await lib.runMain(async () => {
  const lines = [...(await inContents()), ...(await ignoreFiles())];
  if (lines.length > NONE) {
    await write(stderr, `${lines.join("\n")}\n`);
    process.exitCode = 1;
  }
});
