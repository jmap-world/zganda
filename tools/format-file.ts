// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Formats one file the way `just fmt` formats it, so an edit leaves no work for `fmt-check`.
 * Claude Code runs it after each edit (.claude/settings.json) and passes the edit as JSON on
 * standard input; the path is `tool_input.file_path`. A file outside the repository, or one that
 * `just fmt` does not format, is left as it is. A formatter's failure, such as a syntax error, is
 * printed to standard error with exit code 2, which Claude Code shows to the agent.
 */

import { $, stderr, stdin, write } from "bun";
import path from "node:path";
import process from "node:process";

const BLOCKING_FAILURE = 2;
const NONE = 0;
const SUCCESS = 0;
const ROOT = path.resolve(import.meta.dir, "..");
/** Directories that hold files we did not write: build output and upstream copies. */
const NOT_OURS = ["build/", "references/", "target/", "node_modules/", ".claude/worktrees/", "../"];

/** Each formatter, tried in order: the pattern of the paths it takes, and its command before the path. */
const FORMATTERS: readonly (readonly [string, readonly string[]])[] = [
  [String.raw`\.rs$`, ["rustfmt", "--edition", "2024"]],
  [String.raw`\.qml$`, ["qmlformat", "-i"]],
  ["^crates/shim/cpp/", ["clang-format", "--style=file", "-i"]],
  [String.raw`^crates/store/.*\.sql$`, ["sqlfluff", "fix"]],
  [String.raw`\.(?:ts|json|toml|ya?ml)$`, ["bunx", "--bun", "oxfmt"]],
];

/** The command that formats `name`, a path relative to the root, or an empty list for none. */
const formatterFor = (name: string): string[] => {
  if (NOT_OURS.some((dir) => name.startsWith(dir))) {
    return [];
  }
  for (const [pattern, command] of FORMATTERS) {
    if (new RegExp(pattern, "u").test(name)) {
      return [...command, name];
    }
  }
  return [];
};

/** The edited file's path from the hook's input, or the empty string when it names none. */
const editedPath = (input: unknown): string => {
  if (typeof input !== "object" || input === null || !("tool_input" in input)) {
    return "";
  }
  const toolInput: unknown = input.tool_input;
  if (typeof toolInput !== "object" || toolInput === null || !("file_path" in toolInput)) {
    return "";
  }
  const filePath: unknown = toolInput.file_path;
  if (typeof filePath !== "string") {
    return "";
  }
  return filePath;
};

const input: unknown = await stdin.json();
const edited = path.resolve(editedPath(input));
const command = formatterFor(path.relative(ROOT, edited));
if (command.length > NONE) {
  const result = await $`${command}`.cwd(ROOT).nothrow().quiet();
  if (result.exitCode !== SUCCESS) {
    await write(
      stderr,
      `${command.join(" ")} failed:\n${result.stdout.toString()}${result.stderr.toString()}`,
    );
    process.exitCode = BLOCKING_FAILURE;
  }
}
