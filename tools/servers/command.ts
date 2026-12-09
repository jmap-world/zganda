// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Runs a program and collects what it wrote. The server script drives docker, openssl, curl and
 * cargo; each caller decides what a failure means, so a failed run is a value here, and a program
 * that is not installed is a failed run too, with the exit code a shell gives it.
 */

import { type Subprocess, spawn } from "bun";
import { Buffer } from "node:buffer";

/** What a finished program left: its exit code and its two output streams, as text. */
export interface Ran {
  readonly code: number;
  readonly stdout: string;
  readonly stderr: string;
}

export interface RunOptions {
  /** Bytes written to the program's standard input, which is closed after them. */
  readonly input?: string;
}

const NOT_FOUND = 127;

const started = (
  argv: readonly string[],
  options: RunOptions,
): Subprocess<Buffer, "pipe", "pipe"> | Error => {
  try {
    return spawn([...argv], {
      stderr: "pipe",
      stdin: Buffer.from(options.input ?? ""),
      stdout: "pipe",
    });
  } catch (error) {
    if (error instanceof Error) {
      return error;
    }
    throw error;
  }
};

/** Runs `argv` to its end; never throws for a failure of the program. */
export const run = async (argv: readonly string[], options: RunOptions = {}): Promise<Ran> => {
  const child = started(argv, options);
  if (child instanceof Error) {
    return { code: NOT_FOUND, stderr: child.message, stdout: "" };
  }
  const [stdout, stderr, code] = await Promise.all([
    child.stdout.text(),
    child.stderr.text(),
    child.exited,
  ]);
  return { code, stderr, stdout };
};
