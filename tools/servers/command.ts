// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Runs a program and collects what it wrote. The server script drives docker, openssl, curl and
 * cargo; each caller decides what a failure means, so a failed run is a value here, and a program
 * that is not installed is a failed run too, with the exit code a shell gives it. Every run is
 * bounded: a program still running at its bound is stopped, and the run fails saying so. Every
 * program runs in the repository's root, from which every path of the script is resolved, so the
 * script works from any working directory.
 */

import { type Subprocess, spawn } from "bun";
import { Buffer } from "node:buffer";
import path from "node:path";

/** What a finished program left: its exit code and its two output streams, as text. */
export interface Ran {
  readonly code: number;
  readonly stdout: string;
  readonly stderr: string;
}

export interface RunOptions {
  /** Bytes written to the program's standard input, which is closed after them. */
  readonly input?: string;
  /** How long the program may run; ten minutes when not given, enough for an image pull. */
  readonly seconds?: number;
}

/** The repository's root. */
export const REPOSITORY = path.resolve(import.meta.dir, "..", "..");

/** A path given from the repository's root, made absolute. */
export const inRepository = (...parts: readonly string[]): string =>
  path.join(REPOSITORY, ...parts);

const NOT_FOUND = 127;
const DEFAULT_SECONDS = 600;
const MILLISECONDS = 1000;
/** The exit code of a program stopped at its bound, as `timeout(1)` gives it. */
const TIMED_OUT = 124;

const started = (
  argv: readonly string[],
  options: RunOptions,
): Subprocess<Buffer, "pipe", "pipe"> | Error => {
  try {
    return spawn([...argv], {
      cwd: REPOSITORY,
      stderr: "pipe",
      stdin: Buffer.from(options.input ?? ""),
      stdout: "pipe",
      timeout: (options.seconds ?? DEFAULT_SECONDS) * MILLISECONDS,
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
  if (child.signalCode !== null) {
    const bound = options.seconds ?? DEFAULT_SECONDS;
    return {
      code: TIMED_OUT,
      stderr: `${stderr}${argv.join(" ")}: stopped after ${bound} s`,
      stdout,
    };
  }
  return { code, stderr, stdout };
};
