// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Finds suppressions in tracked text files, and the ignore and configuration files of betterleaks
 * and gitleaks. Every pattern brackets one character, so this file never matches itself. Markdown
 * is scanned only for the forms REUSE, betterleaks and gitleaks read there: the documents quote
 * the rest. There is no allowlist: an accepted exclusion lives in the tool's own configuration.
 */

import * as lib from "./lib";
import { $, stderr, write } from "bun";
import path from "node:path";
import process from "node:process";
import { readdir } from "node:fs/promises";

const SPACE = "[[:space:]]";
const FORMS = [
  `#!?[[]${SPACE}*(allow|expect)${SPACE}*[(]`,
  "cfg_attr[(].*(allow|expect)[(]",
  "rustfmt[:][:]skip",
  `qmllint${SPACE}+disable`,
  "(oxlint|eslint)[-]disable",
  "oxfmt[-]ignore",
  "prettier[-]ignore",
  "@ts[-](ignore|expect-error|nocheck)",
  `clang-format${SPACE}+off`,
  "REUSE[-]Ignore(Start|End)",
  `zizmor[:]${SPACE}*ignore`,
  `shellcheck${SPACE}+disable`,
  "betterleaks[:]allow",
  "gitleaks[:]allow",
  `#pragma${SPACE}+warning${SPACE}+[d]isable`,
  `#nullable${SPACE}+[d]isable`,
  // An applied attribute, so that BannedSymbols.txt, which names the attribute types, is not one.
  `[[]${SPACE}*(assembly${SPACE}*:${SPACE}*)?([[:alnum:]_.:]+[.])?(Unconditional)?SuppressMessage(Attribute)?${SPACE}*[(]`,
];
// Tools that read these inside Markdown too: REUSE's ignore block, and the allow comments.
const MARKDOWN_FORMS = ["REUSE[-]Ignore(Start|End)", "betterleaks[:]allow", "gitleaks[:]allow"];
// Rustfmt breaks a long attribute over lines, which leaves `allow(` or `expect(` first on one.
const RUST_BROKEN = `^${SPACE}*(allow|expect)[(]`;
const IGNORE_FILES = new Set([
  ".betterleaksignore",
  ".gitleaksignore",
  ".betterleaks.toml",
  ".gitleaks.toml",
]);
const NONE = 0;
const NO_MATCH = 1;

/** One finding per line that matches a form in the files the pathspecs name. */
const grep = async (forms: readonly string[], pathspecs: readonly string[]): Promise<string[]> => {
  const patterns = forms.flatMap((form) => ["-e", form]);
  const result = await $`git grep -z -I -i -n -E ${patterns} -- ${pathspecs}`.quiet().nothrow();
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
      const [name = "", line = "", text = ""] = hit.split("\0");
      return lib.finding(name, Number(line), `suppression: ${text.trim()}`);
    });
};

const inContents = async (): Promise<string[]> => {
  const found = await Promise.all([
    grep(FORMS, [".", ":(exclude)*.md"]),
    grep([RUST_BROKEN], ["*.rs"]),
    grep(MARKDOWN_FORMS, ["*.md"]),
  ]);
  return found.flat();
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
