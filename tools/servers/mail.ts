// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Runs zganda-testkit's `seed-mail` for a range of the generator's messages and reads what it
 * wrote: one file per message and one record per line saying where the message belongs. The
 * program rewrites its record file on each run but leaves earlier messages beside it, so every
 * call starts from an empty directory of its own.
 */

import { mkdir, rm } from "node:fs/promises";
import { RefusalError } from "../lib";
import { file } from "bun";
import path from "node:path";
import { platform } from "node:process";
import { readMailPlan } from "./table";
import { run } from "./command";

export interface MailFile {
  readonly index: number;
  readonly path: string;
  /** The mailbox's role: inbox, archive, drafts, sent, trash or junk. */
  readonly mailbox: string;
  readonly keywords: readonly string[];
  /** Seconds since the epoch. */
  readonly date: number;
  readonly size: number;
}

const SUCCESS = 0;
const RECORDS = "records.jsonl";

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const recordOf = (line: string, dir: string): MailFile => {
  const parsed: unknown = JSON.parse(line);
  if (!isRecord(parsed)) {
    throw new RefusalError(`${dir}/${RECORDS}: a line is not an object`);
  }
  const { date, file: name, index, keywords, mailbox, size } = parsed;
  if (
    typeof index !== "number" ||
    typeof name !== "string" ||
    typeof mailbox !== "string" ||
    typeof date !== "number" ||
    typeof size !== "number" ||
    !Array.isArray(keywords) ||
    !keywords.every((keyword) => typeof keyword === "string")
  ) {
    throw new RefusalError(`${dir}/${RECORDS}: a record lacks a field: ${line}`);
  }
  return { date, index, keywords: keywords.map(String), mailbox, path: path.join(dir, name), size };
};

/**
 * What a Cargo command is run through. On Linux every build runs inside the Flatpak SDK that holds
 * Qt and the KDE libraries, with the compilers and environment of the gate, so that Cargo reuses
 * the target directory the gate's builds fill rather than building it again for the host. The
 * container engine stays on the host; only Cargo enters the SDK, and inside it already this
 * prefix runs the command as it is.
 */
const platformEnter = (): string[] => {
  if (platform === "linux") {
    return ["bun", "tools/sdk.ts", "run", "--"];
  }
  return [];
};

/**
 * Writes the generator's messages with indices in [start, end) into `dir`, which is emptied first,
 * and returns their records in index order. `dir` lies in the checkout, which the SDK shares.
 */
export const writeMail = async (start: number, end: number, dir: string): Promise<MailFile[]> => {
  const { seed } = await readMailPlan();
  await rm(dir, { force: true, recursive: true });
  await mkdir(dir, { recursive: true });
  const ran = await run([
    ...platformEnter(),
    "cargo",
    "run",
    "--locked",
    "--quiet",
    "-p",
    "zganda-testkit",
    "--bin",
    "seed-mail",
    "--",
    dir,
    String(seed),
    String(start),
    String(end),
  ]);
  if (ran.code !== SUCCESS) {
    throw new RefusalError(`seed-mail failed:\n${ran.stderr.trim()}`);
  }
  const lines = await file(path.join(dir, RECORDS)).text();
  return lines
    .split("\n")
    .filter((line) => line.trim() !== "")
    .map((line) => recordOf(line, dir));
};
