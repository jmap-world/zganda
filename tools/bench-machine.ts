// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The machine and the toolchain a benchmark run was taken on, read from the commands each
 * operating system has. Nothing private is read: no host name, user name, serial number or path.
 * On macOS, `sysctl` gives the model and the chip without the serial number `system_profiler`
 * would print. A fact that cannot be read is left out, so its key is absent from the record.
 */

import * as lib from "./lib";
import { $, file } from "bun";
import process from "node:process";

const KIBIBYTE = 1024;
const VERSION = /\d[\d.]*/u;
const WHOLE = /^\d+$/u;
const SUCCESS = 0;
const NEXT = 1;
/** What ends a file system's type in the parentheses `mount` prints after a mount point. */
const MOUNT_OPTIONS = /[,)]/u;

/** The column of the mount point in `df -P`'s output, the last; a mount point may hold spaces. */
const MOUNT_COLUMN = 5;

/** What separates the columns of `df -P`'s output. */
const SPACES = /\s+/u;

/** The machine a run was taken on. */
export interface Machine {
  readonly arch: string;
  readonly chip?: string;
  readonly cores?: {
    readonly efficiency?: number;
    readonly performance?: number;
  };
  /** The caller's description of the machine a virtual one runs on. */
  readonly host?: string;
  readonly kernel: string;
  readonly memoryBytes?: number;
  readonly model?: string;
  readonly os: string;
  readonly osVersion: string;
  /** The number of processors the system has, where it gives no cores by kind. */
  readonly processors?: number;
  readonly power: "mains" | "battery" | "unknown";
  readonly virtual?: boolean;
}

/** The compiler, and on Linux the programs that count instructions. */
export interface Toolchain {
  readonly gungraunRunner?: string;
  readonly llvm: string;
  readonly rustc: string;
  readonly valgrind?: string;
}

/** Whether this is Linux, where Valgrind counts instructions; otherwise it is macOS. */
export const isLinux = (): boolean => process.platform === "linux";

/** The trimmed output of a command that must succeed. */
export const output = async (command: string, args: readonly string[]): Promise<string> => {
  const out = await $`${command} ${args}`.quiet().text();
  return out.trim();
};

/** The fact, such as `{ chip }`, when it is known, and `{}` when not, to merge into a record. */
const when = <Fact extends object>(known: boolean, fact: Fact): Partial<Fact> => {
  if (!known) {
    return {};
  }
  return fact;
};

/** Whether text holds a fact: it is not empty. */
const isKnown = (value: string): boolean => value !== "";

/** Whether text is a whole number, as a count must be. */
const isCount = (value: string): boolean => WHOLE.test(value);

/** The value after `key` on the first line that starts with it, as `lscpu` and `rustc -vV` print. */
const field = (lines: string, key: string): string => {
  const line = lines.split("\n").find((candidate) => candidate.startsWith(key));
  if (typeof line !== "string") {
    return "";
  }
  return line.slice(key.length).trim();
};

/** The first version number in a line such as `valgrind-3.26.0`, or the line when it has none. */
const versionIn = (line: string): string => {
  const [found = line] = VERSION.exec(line) ?? [];
  return found;
};

/** The power source `pmset -g batt` names on its first line. */
const powerOf = (pmset: string): Machine["power"] => {
  const line = lib.firstLine(pmset);
  if (line.includes("'AC Power'")) {
    return "mains";
  }
  if (line.includes("'Battery Power'")) {
    return "battery";
  }
  return "unknown";
};

/**
 * A Mac. `hw.perflevel0` is the fastest kind of core and `hw.perflevel1` the next, whatever name
 * the chip generation gives each kind, so they are recorded as performance and efficiency cores.
 */
const macMachine = async (host: string): Promise<Machine> => {
  const [sysctl, version, pmset, kernel, arch] = await Promise.all([
    output("sysctl", [
      "-n",
      "hw.model",
      "machdep.cpu.brand_string",
      "hw.memsize",
      "hw.perflevel0.physicalcpu",
      "hw.perflevel1.physicalcpu",
      "kern.hv_vmm_present",
    ]),
    output("sw_vers", ["-productVersion"]),
    output("pmset", ["-g", "batt"]),
    output("uname", ["-r"]),
    output("uname", ["-m"]),
  ]);
  const [model = "", chip = "", memory = "", performance = "", efficiency = "", vmm = ""] =
    sysctl.split("\n");
  const cores = Object.assign(
    when(isCount(efficiency), { efficiency: Number(efficiency) }),
    when(isCount(performance), { performance: Number(performance) }),
  );
  const base = { arch, cores, kernel, os: "macOS", osVersion: version, power: powerOf(pmset) };
  const described = Object.assign(
    base,
    when(isKnown(chip), { chip }),
    when(isKnown(host), { host }),
    when(isCount(memory), { memoryBytes: Number(memory) }),
  );
  return Object.assign(
    described,
    when(isKnown(model), { model }),
    when(isKnown(vmm), { virtual: vmm === "1" }),
  );
};

/** A key's value in `/etc/os-release`, without its quotes. */
const releaseField = (release: string, key: string): string =>
  field(release, `${key}=`).replaceAll('"', "");

/** The distribution's version with its point release (`26.04.1`), which `VERSION_ID` leaves out. */
const releaseVersion = (release: string): string => {
  const version = releaseField(release, "VERSION");
  if (VERSION.test(version)) {
    return versionIn(version);
  }
  return releaseField(release, "VERSION_ID");
};

/**
 * Whether the machine is a virtual machine, by `systemd-detect-virt --vm`, which prints `none` and
 * exits 1 on real hardware. Only a virtual machine counts: without `--vm` the command also names
 * the container a build runs in (`podman`), which says nothing of the machine. Any other failure,
 * or a missing command, leaves the fact out.
 */
const virtualFact = async (): Promise<Partial<Record<"virtual", boolean>>> => {
  const run = await $`systemd-detect-virt --vm`.quiet().nothrow();
  const answer = run.stdout.toString().trim();
  return when(run.exitCode === SUCCESS || answer === "none", { virtual: answer !== "none" });
};

/**
 * A Linux machine. A virtual one may not name its CPU (`lscpu` prints `-`) nor its model, which is
 * why the caller describes the machine it runs on. `lscpu` does not split cores by kind, so the
 * record has the number of processors instead, and Linux gives no power source here.
 */
const linuxMachine = async (host: string): Promise<Machine> => {
  const [lscpu, release, meminfo, virtual, kernel, arch] = await Promise.all([
    output("lscpu", []),
    file("/etc/os-release").text(),
    file("/proc/meminfo").text(),
    virtualFact(),
    output("uname", ["-r"]),
    output("uname", ["-m"]),
  ]);
  const memory = field(meminfo, "MemTotal:").replace(/\s*kB$/u, "");
  const chip = field(lscpu, "Model name:").replace(/^-$/u, "");
  const processors = field(lscpu, "CPU(s):");
  const power: Machine["power"] = "unknown";
  const base = {
    arch,
    kernel,
    os: releaseField(release, "NAME"),
    osVersion: releaseVersion(release),
    power,
  };
  const described = Object.assign(
    base,
    when(isKnown(chip), { chip }),
    when(isKnown(host), { host }),
  );
  return Object.assign(
    described,
    when(isCount(memory), { memoryBytes: Number(memory) * KIBIBYTE }),
    when(isCount(processors), { processors: Number(processors) }),
    virtual,
  );
};

/** The machine this runs on; `host` is the caller's description, or empty. */
export const machineOf = async (host: string): Promise<Machine> => {
  let machine = macMachine;
  if (isLinux()) {
    machine = linuxMachine;
  }
  const described = await machine(host);
  return described;
};

/** The compiler: `rustc`'s release and the LLVM it is built on. */
export const compilerOf = async (): Promise<Pick<Toolchain, "llvm" | "rustc">> => {
  const rustc = await output("rustc", ["-vV"]);
  return { llvm: field(rustc, "LLVM version:"), rustc: field(rustc, "release:") };
};

/** The compiler, and on Linux the Valgrind and gungraun runner that count instructions. */
export const toolchainOf = async (): Promise<Toolchain> => {
  const compiler = await compilerOf();
  if (!isLinux()) {
    return compiler;
  }
  const [valgrind, runner] = await Promise.all([
    lib.versionOf("valgrind"),
    lib.versionOf("gungraun-runner"),
  ]);
  return Object.assign(compiler, {
    gungraunRunner: versionIn(runner),
    valgrind: versionIn(valgrind),
  });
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
export const fileSystemOf = async (directory: string): Promise<string> => {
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
