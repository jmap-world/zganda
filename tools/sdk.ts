// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The Flatpak SDK that builds and tests zganda on Linux: Qt and the KDE libraries come from the
 * SDK's /usr, every other tool from mise in the home directory. Commands:
 * `fetch` installs the SDK for the user and moves it to the commit platform.toml pins;
 * `check` exits 1 unless this process runs inside that SDK at that commit;
 * `run -- <command>` runs a command inside the SDK, in the checkout, and exits as it does, or
 * runs it directly when this process is inside the SDK already;
 * `pin` writes the installed commit of this processor, and the other processor's commit of the
 * same release, into platform.toml.
 * The justfile passes a kind of variant to `fetch` and `check`, which matters only on macOS and
 * Windows; it is ignored here.
 */

import * as lib from "./lib";
import * as log from "./sdk-log";
import * as sdk from "./sdk-pins";
import { $, TOML, file, spawn, which, write } from "bun";
import process, { arch, argv } from "node:process";
import { REPO } from "./platform-pins";

const PINS = `${REPO}/platform.toml`;
const COMMAND_ARGUMENT = 2;
const FIRST = 1;
const NONE = 0;
const HOUR_MS = 3_600_000;
/** How far apart Flathub publishes the builds of one release for its processors, at most. */
const SAME_RELEASE_HOURS = 6;

/** The pin, this processor, its reference and its pinned commit. */
interface Target {
  readonly pin: sdk.FlatpakPin;
  readonly arch: sdk.Arch;
  readonly ref: string;
  readonly wanted: string;
}

const readTarget = async (): Promise<Target> => {
  const pin = sdk.parseFlatpakPin(TOML.parse(await file(PINS).text()), PINS);
  const own = sdk.flatpakArch(arch);
  return { arch: own, pin, ref: sdk.refOf(pin, own), wanted: pin.commits[own] };
};

/** The sandbox this process runs in, or false outside one. */
const currentSandbox = async (): Promise<sdk.Sandbox | false> => {
  const info = file(sdk.FLATPAK_INFO);
  if (!(await info.exists())) {
    return false;
  }
  return sdk.parseFlatpakInfo(await info.text());
};

/** Refuses inside a sandbox, where the user's Flatpak installation cannot be reached. */
const refuseInside = async (what: string): Promise<void> => {
  if ((await currentSandbox()) !== false) {
    throw new lib.RefusalError(`${what} runs on the host, outside the SDK`);
  }
};

/** The installed commit of the SDK for this processor, or false when it is not installed. */
const installedCommit = async (target: Target): Promise<string | false> => {
  const shown = await $`flatpak info --user --show-commit ${target.ref}`.quiet().nothrow();
  if (shown.exitCode !== NONE) {
    return false;
  }
  return lib.firstLine(shown.stdout.toString());
};

/** Installs the SDK for the user, with the remote it comes from when that is missing. */
const install = async (target: Target): Promise<void> => {
  const { remote, url } = target.pin;
  await $`flatpak remote-add --user --if-not-exists ${remote} ${url}`;
  await $`flatpak install --user --noninteractive -y ${remote} ${target.ref}`;
};

const fetchCommand = async (): Promise<void> => {
  await refuseInside("`just platform`");
  const target = await readTarget();
  if ((await installedCommit(target)) === false) {
    await install(target);
  }
  if ((await installedCommit(target)) !== target.wanted) {
    await $`flatpak update --user --noninteractive -y --commit=${target.wanted} ${target.ref}`;
  }
  await lib.say(`${target.ref} is at ${target.wanted}`);
};

const checkCommand = async (): Promise<void> => {
  const target = await readTarget();
  const problem = sdk.sandboxProblem(await currentSandbox(), target.pin, target.arch);
  if (problem !== "") {
    throw new lib.RefusalError(problem);
  }
};

/**
 * The mise binary, by the path it was found on rather than its target: a Homebrew link keeps
 * the prefix its loader is found under.
 */
const misePath = (): string => {
  const found = which("mise");
  if (found === null) {
    throw new lib.RefusalError("mise is not on PATH; the SDK runs the pinned tools through it");
  }
  return found;
};

/** The directories outside the home directory that mise needs inside the SDK. */
const sharedFor = (mise: string): string[] => {
  const [home, homebrew] = [lib.setting("HOME"), lib.setting("HOMEBREW_PREFIX")];
  if (home !== "" && mise.startsWith(`${home}/`)) {
    return [];
  }
  if (homebrew !== "" && mise.startsWith(`${homebrew}/`)) {
    return [homebrew];
  }
  return [mise.slice(NONE, mise.lastIndexOf("/"))];
};

/** Refuses unless the installed SDK is at the pinned commit. */
const checkInstalled = async (target: Target): Promise<void> => {
  const installed = await installedCommit(target);
  if (installed === false) {
    throw new lib.RefusalError(`${target.ref} is not installed; run \`just platform\``);
  }
  if (installed !== target.wanted) {
    throw new lib.RefusalError(
      `${target.ref} is at ${installed}, not the pinned ${target.wanted}; run \`just platform\``,
    );
  }
};

/** Runs a command and exits as it does. */
const runAndExit = async (command: readonly string[]): Promise<void> => {
  const child = spawn([...command], { stdio: ["inherit", "inherit", "inherit"] });
  process.exitCode = await child.exited;
};

/**
 * Runs a command inside the SDK. Inside it already, as a recipe that calls another recipe
 * through this command is, the command runs as it is: a sandbox cannot start another.
 */
const runCommand = async (command: readonly string[]): Promise<void> => {
  if ((await currentSandbox()) !== false) {
    await checkCommand();
    await runAndExit(command);
    return;
  }
  const target = await readTarget();
  await checkInstalled(target);
  const mise = misePath();
  const setting = { checkout: REPO, mise, pin: target.pin, shared: sharedFor(mise) };
  await runAndExit(["flatpak", ...sdk.flatpakRunArgs(setting, command)]);
};

/** The remote's log of the SDK for one processor. */
const logOf = async (target: Target, processor: sdk.Arch): Promise<log.LogEntry[]> => {
  const ref = sdk.refOf(target.pin, processor);
  return log.parseLog(await $`flatpak remote-info --user --log ${target.pin.remote} ${ref}`.text());
};

/** Two commits by processor: this processor's and the other's. */
const byArch = (own: sdk.Arch, ours: string, theirs: string): Record<sdk.Arch, string> => {
  if (own === "x86_64") {
    return { aarch64: theirs, x86_64: ours };
  }
  return { aarch64: ours, x86_64: theirs };
};

/** This processor's installed commit and the other processor's of the same release. */
const releaseCommits = async (target: Target): Promise<Record<sdk.Arch, string>> => {
  const installed = await installedCommit(target);
  if (installed === false) {
    throw new lib.RefusalError(`${target.ref} is not installed; install it first`);
  }
  const other = sdk.otherArch(target.arch);
  const logs = {
    ours: await logOf(target, target.arch),
    theirs: await logOf(target, other),
    window: SAME_RELEASE_HOURS * HOUR_MS,
  };
  const matching = log.matchingCommit(installed, logs);
  if (matching === false) {
    throw new lib.RefusalError(
      `${target.pin.remote} has no ${other} build published within ${SAME_RELEASE_HOURS} hours of ${installed}`,
    );
  }
  return byArch(target.arch, installed, matching);
};

const pinCommand = async (): Promise<void> => {
  await refuseInside("`sdk.ts pin`");
  const commits = await releaseCommits(await readTarget());
  await write(PINS, log.withCommits(await file(PINS).text(), commits));
  await lib.say(`x86_64 ${commits.x86_64}\naarch64 ${commits.aarch64}`);
};

const main = async (): Promise<void> => {
  const { [COMMAND_ARGUMENT]: command = "fetch" } = argv;
  const commands: Record<string, () => Promise<void>> = {
    check: checkCommand,
    fetch: fetchCommand,
    pin: pinCommand,
  };
  const chosen = commands[command];
  if (command === "run" && argv.includes("--")) {
    await runCommand(argv.slice(argv.indexOf("--") + FIRST));
  } else if (chosen) {
    await chosen();
  } else {
    throw new lib.RefusalError("usage: sdk.ts fetch|check|pin, or run -- <command>");
  }
};

await lib.runMain(main);
