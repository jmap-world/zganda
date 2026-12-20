// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { $, CryptoHasher, fetch, file as openFile, stderr, stdout, write } from "bun";
import process, { env } from "node:process";

/** Formats a finding as `file:line: what`, or `file: what` when no line is known. */
export const finding = (file: string, line: number | undefined, what: string): string => {
  if (typeof line !== "number") {
    return `${file}: ${what}`;
  }
  return `${file}:${line}: ${what}`;
};

/** Formats a finding about a whole file as `file: what`. */
export const fileFinding = (file: string, what: string): string => `${file}: ${what}`;

/**
 * Lists the files git tracks, relative to the repository root. Bun Shell rejects when git exits
 * with a failure, which fails the process of any script that does not catch it.
 */
export const readTracked = async (): Promise<string[]> => {
  const out = await $`git ls-files -z`.quiet().text();
  return out.split("\0").filter((name) => name !== "");
};

/** A refusal: `runMain` prints its message alone, without a stack, and exits 1. */
export class RefusalError extends Error {
  public override name = "RefusalError";
}

/** Writes one line to standard output. */
export const say = async (text: string): Promise<void> => {
  await write(stdout, `${text}\n`);
};

/** Reads an environment variable, or the empty string when it is not set. */
export const setting = (name: string): string => {
  const value = env[name];
  if (typeof value !== "string") {
    return "";
  }
  return value;
};

/**
 * Runs `main`; a `RefusalError` it throws is printed to standard error and sets the exit code
 * to 1, and any other error is thrown on, which fails the process with its stack.
 */
export const runMain = async (main: () => Promise<void>): Promise<void> => {
  try {
    await main();
  } catch (error) {
    if (!(error instanceof RefusalError)) {
      throw error;
    }
    await write(stderr, `${error.message}\n`);
    process.exitCode = 1;
  }
};

/** Runs `step` on each object in turn, never two at once: for work where order matters. */
export const inOrder = async <Item extends object>(
  items: readonly Item[],
  step: (item: Item) => Promise<void>,
): Promise<void> => {
  const [first, ...rest] = items;
  if (typeof first !== "object") {
    return;
  }
  await step(first);
  await inOrder(rest, step);
};

/** The first line of a command's output, trimmed. */
export const firstLine = (output: string): string => {
  const [line = ""] = output.split("\n");
  return line.trim();
};

/** The SHA-256 checksum of a file, in lower-case hexadecimal. */
export const sha256Of = async (path: string): Promise<string> => {
  const bytes = await openFile(path).bytes();
  return new CryptoHasher("sha256").update(bytes).digest("hex");
};

/** Fetches an address, refusing any answer but success. */
export const fetchOk = async (url: string): Promise<Response> => {
  const response = await fetch(url);
  if (!response.ok) {
    throw new RefusalError(`${url}: HTTP ${response.status}`);
  }
  return response;
};

/** One property of the Qt that `qmake` on the path belongs to, such as `QT_VERSION`. */
export const qmakeQuery = async (property: string): Promise<string> => {
  const output = await $`qmake -query ${property}`.quiet().text();
  return firstLine(output);
};

/** The first line of what `<command> --version` prints. */
export const versionOf = async (command: string): Promise<string> => {
  const output = await $`${command} --version`.quiet().text();
  return firstLine(output);
};
