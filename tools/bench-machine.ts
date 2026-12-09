// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * The machine and the toolchain a benchmark run was taken on, read from the commands each
 * operating system has. Nothing private is read: no host name, user name, serial number or path.
 * On macOS, `sysctl` gives the model and the chip without the serial number `system_profiler`
 * would print. A fact the machine does not give is empty text or, for a number, `NaN`; a record
 * writes either as `null`.
 */

import * as lib from "./lib";
import { $, file } from "bun";
import process from "node:process";

const KIBIBYTE = 1024;
const VERSION = /\d[\d.]*/u;

/** The machine a run was taken on. */
export interface Machine {
  readonly arch: string;
  readonly chip: string;
  readonly cores: {
    readonly efficiency: number;
    readonly performance: number;
  };
  /** The caller's description of the machine a virtual one runs on. */
  readonly host: string;
  readonly kernel: string;
  readonly memoryBytes: number;
  readonly model: string;
  readonly os: string;
  readonly osVersion: string;
  readonly power: "mains" | "battery" | "unknown";
  readonly virtual: boolean;
}

/** The compiler, and on Linux the programs that count instructions. */
export interface Toolchain {
  readonly gungraunRunner: string;
  readonly llvm: string;
  readonly rustc: string;
  readonly valgrind: string;
}

/** Whether this is Linux, where Valgrind counts instructions; otherwise it is macOS. */
export const isLinux = (): boolean => process.platform === "linux";

/** The trimmed output of a command that must succeed. */
export const output = async (command: string, args: readonly string[]): Promise<string> => {
  const out = await $`${command} ${args}`.quiet().text();
  return out.trim();
};

/** A whole number from text, or `NaN` when the text holds none. */
const wholeNumber = (value: string): number => {
  if (value.trim() === "") {
    return Number.NaN;
  }
  return Math.trunc(Number(value));
};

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
  return {
    arch,
    chip,
    cores: { efficiency: wholeNumber(efficiency), performance: wholeNumber(performance) },
    host,
    kernel,
    memoryBytes: wholeNumber(memory),
    model,
    os: "macOS",
    osVersion: version,
    power: powerOf(pmset),
    virtual: vmm === "1",
  };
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

/** The memory `/proc/meminfo` gives in kibibytes, in bytes. */
const memoryOf = (meminfo: string): number =>
  wholeNumber(field(meminfo, "MemTotal:").replace(/\s*kB$/u, "")) * KIBIBYTE;

/**
 * A Linux machine. A virtual one may not name its CPU (`lscpu` prints `-`) nor its model, which is
 * why the caller describes the machine it runs on. `lscpu` does not split cores by kind, so both
 * counts are unknown, and Linux gives no power source here.
 */
const linuxMachine = async (host: string): Promise<Machine> => {
  const [lscpu, release, meminfo, virt, kernel, arch] = await Promise.all([
    output("lscpu", []),
    file("/etc/os-release").text(),
    file("/proc/meminfo").text(),
    $`systemd-detect-virt`.quiet().nothrow().text(),
    output("uname", ["-r"]),
    output("uname", ["-m"]),
  ]);
  return {
    arch,
    chip: field(lscpu, "Model name:").replace(/^-$/u, ""),
    cores: { efficiency: Number.NaN, performance: Number.NaN },
    host,
    kernel,
    memoryBytes: memoryOf(meminfo),
    model: "",
    os: releaseField(release, "NAME"),
    osVersion: releaseVersion(release),
    power: "unknown",
    virtual: virt.trim() !== "none",
  };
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

/** The compiler, and on Linux the Valgrind and gungraun runner that count instructions. */
export const toolchainOf = async (): Promise<Toolchain> => {
  const rustc = await output("rustc", ["-vV"]);
  const llvm = field(rustc, "LLVM version:");
  const release = field(rustc, "release:");
  if (!isLinux()) {
    return { gungraunRunner: "", llvm, rustc: release, valgrind: "" };
  }
  const [valgrind, runner] = await Promise.all([
    lib.versionOf("valgrind"),
    lib.versionOf("gungraun-runner"),
  ]);
  return { gungraunRunner: versionIn(runner), llvm, rustc: release, valgrind: versionIn(valgrind) };
};
