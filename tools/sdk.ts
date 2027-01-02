// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The Flatpak SDK that builds and tests zganda on Linux: Qt and the KDE libraries come from the
 * SDK's /usr, lld from its LLVM extension, every other tool from mise in the home directory.
 * The library the SDK does not carry is built inside it (tools/sdk-library.ts). Commands:
 * `fetch` installs the SDK and the extension for the user, moves each to the commit
 * platform.toml pins, and builds the library;
 * `check` exits 1 unless this process runs inside that SDK and extension at those commits, with
 * the library built from its pin by that SDK;
 * `run -- <command>` runs a command inside the SDK, in the checkout, and exits as it does, or
 * runs it directly when this process is inside the SDK already;
 * `pin` writes the installed commits of this processor, and the other processor's commits of the
 * same releases, into platform.toml.
 * The justfile passes a kind of variant to `fetch` and `check`, which matters only on macOS and
 * Windows; it is ignored here.
 */

import * as lib from "./lib";
import * as library from "./sdk-library";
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

/** The pin and this processor. */
interface Target {
  readonly pin: sdk.FlatpakPin;
  readonly arch: sdk.Arch;
}

/** The SDK and its extension, in the order they are installed. */
const componentsOf = (target: Target): sdk.Component[] => [target.pin.sdk, target.pin.extension];

const readTarget = async (): Promise<Target> => ({
  arch: sdk.flatpakArch(arch),
  pin: sdk.parseFlatpakPin(TOML.parse(await file(PINS).text()), PINS),
});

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

/** The installed commit of a reference, or false when it is not installed. */
const installedCommit = async (ref: string): Promise<string | false> => {
  const shown = await $`flatpak info --user --show-commit ${ref}`.quiet().nothrow();
  if (shown.exitCode !== NONE) {
    return false;
  }
  return lib.firstLine(shown.stdout.toString());
};

/** Installs a component for the user if it is missing, and moves it to its pinned commit. */
const fetchComponent = async (target: Target, component: sdk.Component): Promise<void> => {
  const [ref, wanted] = [sdk.refOf(component, target.arch), component.commits[target.arch]];
  if ((await installedCommit(ref)) === false) {
    await $`flatpak install --user --noninteractive -y ${target.pin.remote} ${ref}`;
  }
  if ((await installedCommit(ref)) !== wanted) {
    await $`flatpak update --user --noninteractive -y --commit=${wanted} ${ref}`;
  }
  await lib.say(`${ref} is at ${wanted}`);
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

/** Runs a command and returns its exit code. */
const exitCodeOf = async (command: readonly string[]): Promise<number> => {
  const child = spawn([...command], { stdio: ["inherit", "inherit", "inherit"] });
  const code = await child.exited;
  return code;
};

/** Runs a command inside the SDK, from outside it, and returns its exit code. */
const enterSdk = async (target: Target, command: readonly string[]): Promise<number> => {
  const place = sdk.placeMise(misePath(), lib.setting("HOME"), lib.setting("HOMEBREW_PREFIX"));
  const setting = { checkout: REPO, pin: target.pin, place };
  const code = await exitCodeOf(["flatpak", ...sdk.flatpakRunArgs(setting, command)]);
  return code;
};

const fetchCommand = async (): Promise<void> => {
  await refuseInside("`just platform`");
  const target = await readTarget();
  const { remote, url } = target.pin;
  await $`flatpak remote-add --user --if-not-exists ${remote} ${url}`;
  await lib.inOrder(componentsOf(target), async (component: sdk.Component) => {
    await fetchComponent(target, component);
  });
  await library.fetch(target.pin.sdk.commits[target.arch], async (command) => {
    const code = await enterSdk(target, command);
    if (code !== NONE) {
      throw new lib.RefusalError(`\`${command.join(" ")}\` exited ${code} inside the SDK`);
    }
  });
};

const checkCommand = async (): Promise<void> => {
  const target = await readTarget();
  const problem = sdk.sandboxProblem(await currentSandbox(), target.pin, target.arch);
  if (problem !== "") {
    throw new lib.RefusalError(problem);
  }
  await library.check(target.pin.sdk.commits[target.arch]);
};

/** Refuses unless a component is installed at its pinned commit. */
const checkInstalled = async (target: Target, component: sdk.Component): Promise<void> => {
  const [ref, wanted] = [sdk.refOf(component, target.arch), component.commits[target.arch]];
  const installed = await installedCommit(ref);
  if (installed === false) {
    throw new lib.RefusalError(`${ref} is not installed; run \`just platform\``);
  }
  if (installed !== wanted) {
    throw new lib.RefusalError(
      `${ref} is at ${installed}, not the pinned ${wanted}; run \`just platform\``,
    );
  }
};

/**
 * Runs a command inside the SDK. Inside it already, as a recipe that calls another recipe
 * through this command is, the command runs as it is: a sandbox cannot start another.
 */
const runCommand = async (command: readonly string[]): Promise<void> => {
  if ((await currentSandbox()) !== false) {
    await checkCommand();
    process.exitCode = await exitCodeOf(command);
    return;
  }
  const target = await readTarget();
  await lib.inOrder(componentsOf(target), async (component: sdk.Component) => {
    await checkInstalled(target, component);
  });
  process.exitCode = await enterSdk(target, command);
};

/** The remote's log of a component for one processor. */
const logOf = async (
  target: Target,
  component: sdk.Component,
  processor: sdk.Arch,
): Promise<log.LogEntry[]> => {
  const ref = sdk.refOf(component, processor);
  return log.parseLog(await $`flatpak remote-info --user --log ${target.pin.remote} ${ref}`.text());
};

/** Two commits by processor: this processor's and the other's. */
const byArch = (own: sdk.Arch, ours: string, theirs: string): Record<sdk.Arch, string> => {
  if (own === "x86_64") {
    return { aarch64: theirs, x86_64: ours };
  }
  return { aarch64: ours, x86_64: theirs };
};

/** A component's installed commit on this processor and the other processor's of its release. */
const releaseCommits = async (
  target: Target,
  component: sdk.Component,
): Promise<Record<sdk.Arch, string>> => {
  const [ref, other] = [sdk.refOf(component, target.arch), sdk.otherArch(target.arch)];
  const installed = await installedCommit(ref);
  if (installed === false) {
    throw new lib.RefusalError(`${ref} is not installed; install it first`);
  }
  const logs = {
    ours: await logOf(target, component, target.arch),
    theirs: await logOf(target, component, other),
    window: SAME_RELEASE_HOURS * HOUR_MS,
  };
  const matching = log.matchingCommit(installed, logs);
  if (matching === false) {
    throw new lib.RefusalError(
      `${target.pin.remote} has no ${other} build of ${component.id} published within ${SAME_RELEASE_HOURS} hours of ${installed}`,
    );
  }
  return byArch(target.arch, installed, matching);
};

const pinCommand = async (): Promise<void> => {
  await refuseInside("`sdk.ts pin`");
  const target = await readTarget();
  const [sdkCommits, extensionCommits] = [
    await releaseCommits(target, target.pin.sdk),
    await releaseCommits(target, target.pin.extension),
  ];
  const written = await file(PINS).text();
  const withSdk = log.withCommits(written, "flatpak.commit", sdkCommits);
  await write(PINS, log.withCommits(withSdk, "flatpak.extension.commit", extensionCommits));
  await lib.say(`${target.pin.sdk.id} ${JSON.stringify(sdkCommits)}`);
  await lib.say(`${target.pin.extension.id} ${JSON.stringify(extensionCommits)}`);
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
