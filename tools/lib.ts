// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

import { $ } from "bun";

/** Formats a finding as `file:line: what`, or `file: what` when no line is known. */
export const finding = (file: string, line: number | undefined, what: string): string => {
  if (typeof line !== "number") {
    return `${file}: ${what}`;
  }
  return `${file}:${line}: ${what}`;
};

/**
 * Lists the files git tracks, relative to the repository root. Bun Shell rejects when git exits
 * with a failure, which fails the process of any script that does not catch it.
 */
export const readTracked = async (): Promise<string[]> => {
  const out = await $`git ls-files -z`.quiet().text();
  return out.split("\0").filter((name) => name !== "");
};
