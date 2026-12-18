// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Writes the record of one measurement of the store, which `just measure-store` takes:
 * `measure-store.ts --runs <dir> --fixture <dir> --out <file>`. Each load is read from the JSON
 * object `fixture-db --json` printed into `<runs>/<name>.json`, one file for each name of
 * `RUNS`; the reads are criterion's `read` group of the last run under the target directory. The
 * record holds each load's figures with its messages a second, the reads, the machine and the
 * compiler as `bench-machine.ts` gives them, the file system the fixture is on (a flush costs
 * what the file system and the drive make it cost), the SQLite version and the build profile.
 * Nothing private is written: no host name, user name or path.
 */

import * as lib from "./lib";
import { type Machine, compilerOf, isLinux, machineOf, output } from "./bench-machine";
import { type Result, criterionResults, numberIn, readJson } from "./bench-results";
import { child, text } from "./workflows";
import { argv } from "node:process";
import path from "node:path";
import { write } from "bun";

const FORMAT = 1;
const NONE = 0;
const NEXT = 1;
const FIRST_OPTION = 2;
const INDENT = 2;

/** The loads `just measure-store` makes, in the order it makes them, by the name of each file. */
const RUNS = ["load-1", "load-2", "load-3", "indexes-after", "force-every-commit"] as const;

/** What ends a file system's type in the parentheses `mount` prints after a mount point. */
const MOUNT_OPTIONS = /[,)]/u;

/** The column of the mount point in `df -P`'s output, the last; a mount point may hold spaces. */
const MOUNT_COLUMN = 5;

/** What separates the columns of `df -P`'s output. */
const SPACES = /\s+/u;

/** One load of the fixture, as `fixture-db --json` reports it. */
interface Run {
  readonly batches: number;
  readonly forceEveryCommit: boolean;
  readonly indexesAfter: boolean;
  readonly messages: number;
  readonly name: string;
  readonly octets: {
    readonly closed: number;
    readonly database: number;
    readonly log: number;
  };
  /** Messages a second over the store's calls alone, and over the whole load. */
  readonly perSecond: { readonly storeCalls: number; readonly wall: number };
  readonly seconds: {
    readonly assign: number;
    readonly commit: number;
    /** The time to make the indexes again, for a load that dropped them. */
    readonly indexes?: number;
    readonly rest: number;
    readonly wall: number;
  };
}

/** What every load reports alike, and the record keeps once. */
interface Build {
  readonly profile: string;
  readonly sqlite: string;
}

interface StoreRecord extends Build {
  readonly compiler: { readonly llvm: string; readonly rustc: string };
  readonly fileSystem: string;
  readonly format: number;
  readonly machine: Machine;
  readonly reads: readonly Result[];
  readonly runs: readonly Run[];
  readonly source: { readonly clean: boolean; readonly commit: string };
  readonly taken: string;
}

/** The value after an option such as `--out`; a missing option is a refusal. */
const optionOf = (args: readonly string[], option: string): string => {
  const index = args.indexOf(option);
  const value = args.at(index + NEXT);
  if (index < NONE || typeof value !== "string") {
    throw new lib.RefusalError(`${option} <value> is needed`);
  }
  return value;
};

/** A count divided by seconds, or 0 for no time. */
const rate = (count: number, seconds: number): number => {
  if (seconds > NONE) {
    return count / seconds;
  }
  return NONE;
};

/** The time to make the indexes again, which only a load that dropped them reports. */
const indexesOf = (seconds: unknown, where: string): { readonly indexes?: number } => {
  const indexes = child(seconds, "indexes", "");
  if (typeof indexes !== "number") {
    return {};
  }
  return { indexes: numberIn(indexes, where) };
};

/** The times of a load, in seconds, from the `seconds` object `fixture-db` reports. */
const secondsOf = (seconds: unknown, where: string): Run["seconds"] => {
  const times = {
    assign: numberIn(child(seconds, "assign", ""), where),
    commit: numberIn(child(seconds, "commit", ""), where),
    rest: numberIn(child(seconds, "rest", ""), where),
    wall: numberIn(child(seconds, "wall", ""), where),
  };
  return Object.assign(times, indexesOf(seconds, where));
};

/** The lengths of the files of a load, from the `octets` object `fixture-db` reports. */
const octetsOf = (octets: unknown, where: string): Run["octets"] => ({
  closed: numberIn(child(octets, "closed", ""), where),
  database: numberIn(child(octets, "database", ""), where),
  log: numberIn(child(octets, "log", ""), where),
});

/** One load read from the file `fixture-db --json` wrote, with what it says of the build. */
const readRun = async (directory: string, name: string): Promise<readonly [Run, Build]> => {
  const where = path.join(directory, `${name}.json`);
  const json = await readJson(where);
  const messages = numberIn(child(json, "messages", ""), where);
  const seconds = secondsOf(child(json, "seconds", {}), where);
  const run: Run = {
    batches: numberIn(child(json, "batches", ""), where),
    forceEveryCommit: child(json, "force_every_commit", false) === true,
    indexesAfter: child(json, "indexes_after", false) === true,
    messages,
    name,
    octets: octetsOf(child(json, "octets", {}), where),
    perSecond: {
      storeCalls: rate(messages, seconds.assign + seconds.commit),
      wall: rate(messages, seconds.wall),
    },
    seconds,
  };
  const build = {
    profile: text(child(json, "profile", "")),
    sqlite: text(child(json, "sqlite", "")),
  };
  return [run, build];
};

/** Every load, and the build they all report; loads of different builds are a refusal. */
const readRuns = async (directory: string): Promise<readonly [Run[], Build]> => {
  const read = await Promise.all(
    RUNS.map(async (name) => {
      const run = await readRun(directory, name);
      return run;
    }),
  );
  const builds = new Set(read.map(([, build]: readonly [Run, Build]) => JSON.stringify(build)));
  const [first] = read;
  if (typeof first !== "object" || builds.size !== NEXT) {
    throw new lib.RefusalError(`${directory}: the loads were not made by one build`);
  }
  return [read.map(([run]: readonly [Run, Build]) => run), first[NEXT]];
};

/** The type of the file system `mount` says is mounted at `point`, or the empty string. */
const mountedType = (mounts: string, point: string): string => {
  const marker = ` on ${point} (`;
  const line = mounts.split("\n").find((candidate) => candidate.includes(marker)) ?? "";
  const [type = ""] = line.slice(line.indexOf(marker) + marker.length).split(MOUNT_OPTIONS);
  if (line === "") {
    return "";
  }
  return type;
};

/**
 * The type of the file system `directory` is on, as the operating system names it. On macOS,
 * `stat` cannot name a file system's type, so the mount point is found with `df` and its type
 * read from the line `mount` prints for it.
 */
const fileSystemOf = async (directory: string): Promise<string> => {
  if (isLinux()) {
    const type = await output("findmnt", [
      "--noheadings",
      "--output",
      "FSTYPE",
      "--target",
      directory,
    ]);
    return type;
  }
  const [df, mounts] = await Promise.all([output("df", ["-P", directory]), output("mount", [])]);
  const point = (df.split("\n").at(-NEXT) ?? "").trim().split(SPACES).slice(MOUNT_COLUMN).join(" ");
  const type = mountedType(mounts, point);
  if (type === "") {
    throw new lib.RefusalError(`${directory}: the file system's type cannot be read`);
  }
  return type;
};

/** Criterion's results of the `read` group; none is a refusal. */
const readsOf = async (): Promise<Result[]> => {
  const reads = await criterionResults("criterion/read/**/new/estimates.json");
  if (reads.length === NONE) {
    throw new lib.RefusalError("no read was timed; run the `read` group of the store benchmark");
  }
  return reads;
};

const main = async (): Promise<void> => {
  const args = argv.slice(FIRST_OPTION);
  const [runsDirectory, fixture, out] = ["--runs", "--fixture", "--out"].map((option) =>
    optionOf(args, option),
  );
  if (typeof runsDirectory !== "string" || typeof fixture !== "string" || typeof out !== "string") {
    throw new lib.RefusalError("--runs, --fixture and --out are needed");
  }
  const [[runs, build], reads, machine, compiler, fileSystem, commit, status] = await Promise.all([
    readRuns(runsDirectory),
    readsOf(),
    machineOf(""),
    compilerOf(),
    fileSystemOf(fixture),
    output("git", ["rev-parse", "HEAD"]),
    output("git", ["status", "--porcelain"]),
  ]);
  const record: StoreRecord = {
    compiler,
    fileSystem,
    format: FORMAT,
    machine,
    profile: build.profile,
    reads,
    runs,
    source: { clean: status === "", commit },
    sqlite: build.sqlite,
    taken: new Date().toISOString().replace(/\.\d+Z$/u, "Z"),
  };
  const json = JSON.stringify(record, (_key, value: unknown) => value, INDENT);
  await write(out, `${json}\n`);
  await lib.say(out);
};

await lib.runMain(main);
