// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The Flatpak SDK pin of platform.toml, for tools/sdk.ts: reading it, telling whether this
 * process runs inside the pinned SDK with its pinned extension, and building the `flatpak run`
 * command that enters it.
 */

import * as lib from "./lib";
import { child, isRecord } from "./workflows";

/** The processors Flathub builds the SDK for, by Flatpak's names. */
export const ARCHES = ["x86_64", "aarch64"] as const;
export type Arch = (typeof ARCHES)[number];

/** The file Flatpak writes at the root of every sandbox, naming the runtime and its commit. */
export const FLATPAK_INFO = "/.flatpak-info";

/** A Flatpak commit: the SHA-256 of an OSTree commit object, in lower-case hexadecimal. */
const COMMIT = /^[0-9a-f]{64}$/u;
const SECTION = /^\[(?<name>[^\]]+)\]$/u;
const KEY = /^(?<key>[^=#]+)=(?<value>.*)$/u;
const LINE_BREAK = /\r?\n/u;
const START = 0;
const FIRST = 1;

/** The directory an SDK extension is mounted under, in a subdirectory named for its last part. */
const EXTENSIONS = "/usr/lib/sdk";

/** One Flatpak runtime or extension, pinned to a commit for each processor. */
export interface Component {
  /** Its identifier, such as `org.kde.Sdk`. */
  readonly id: string;
  /** Its branch: for the SDK, the Qt and KDE release it carries, such as `6.12`. */
  readonly branch: string;
  readonly commits: Readonly<Record<Arch, string>>;
}

/** The `[flatpak]` table of platform.toml. */
export interface FlatpakPin {
  readonly sdk: Component;
  /**
   * The LLVM extension of the SDK's base. It gives lld, which CXX-Qt's build asks the C++
   * compiler to link with; the SDK itself has only the BFD linker.
   */
  readonly extension: Component;
  /** The name of the remote both are installed from, in the user's installation. */
  readonly remote: string;
  /** Where that remote's description is, for an installation that does not have it yet. */
  readonly url: string;
}

/** Flatpak's name for a processor that Node names `x64` or `arm64`. */
export const flatpakArch = (nodeArch: string): Arch => {
  if (nodeArch === "x64") {
    return "x86_64";
  }
  if (nodeArch === "arm64") {
    return "aarch64";
  }
  throw new lib.RefusalError(`Flathub builds the SDK for x86_64 and aarch64, not ${nodeArch}`);
};

/** The other processor the pin names, whose commit `pin` writes from the remote. */
export const otherArch = (arch: Arch): Arch => {
  if (arch === "x86_64") {
    return "aarch64";
  }
  return "x86_64";
};

/** The string under `key` of a table, or a refusal naming the key. */
export const text = (table: unknown, key: string, where: string): string => {
  const value = child(table, key, false);
  if (typeof value !== "string" || value === "") {
    throw new lib.RefusalError(`${where}: \`${key}\` is not a string`);
  }
  return value;
};

const commitOf = (table: unknown, arch: Arch, where: string): string => {
  const value = text(table, arch, where);
  if (!COMMIT.test(value)) {
    throw new lib.RefusalError(`${where}: \`${arch}\` is not 64 hexadecimal digits`);
  }
  return value;
};

/** A component from its table, whose identifier is under `idKey`, and its `commit` table. */
const componentOf = (table: unknown, idKey: string, where: string): Component => {
  const commits = child(table, "commit", false);
  if (!isRecord(table) || !isRecord(commits)) {
    throw new lib.RefusalError(`${where}: no table, or no \`commit\` table in it`);
  }
  return {
    branch: text(table, "branch", where),
    commits: {
      aarch64: commitOf(commits, "aarch64", `${where}.commit`),
      x86_64: commitOf(commits, "x86_64", `${where}.commit`),
    },
    id: text(table, idKey, where),
  };
};

/** The `[flatpak]` table of a parsed platform.toml, refused unless every field is present. */
export const parseFlatpakPin = (parsed: unknown, file: string): FlatpakPin => {
  const table = child(parsed, "flatpak", false);
  const where = `${file}: [flatpak]`;
  return {
    extension: componentOf(child(table, "extension", false), "id", `${where}.extension`),
    remote: text(table, "remote", where),
    sdk: componentOf(table, "sdk", where),
    url: text(table, "url", where),
  };
};

/** A component's reference for one processor, as Flatpak writes it: `org.kde.Sdk/x86_64/6.12`. */
export const refOf = (component: Component, arch: Arch): string =>
  `${component.id}/${arch}/${component.branch}`;

/** The SDK's reference on the command line of `flatpak run`: `org.kde.Sdk//6.12`. */
export const runRefOf = (pin: FlatpakPin): string => `${pin.sdk.id}//${pin.sdk.branch}`;

/** The programs of the extension, inside the SDK: `/usr/lib/sdk/llvm23/bin`. */
export const extensionBin = (pin: FlatpakPin): string =>
  `${EXTENSIONS}/${pin.extension.id.split(".").at(-FIRST) ?? ""}/bin`;

/** The name of a section header line, or false when the line is not one. */
export const sectionOf = (line: string): string | false => {
  const found = SECTION.exec(line.trim());
  if (!found) {
    return false;
  }
  const { name = "" } = found.groups ?? {};
  return name;
};

/** The keys of a key file such as /.flatpak-info, as `section.key`. */
export const parseKeyFile = (written: string): Map<string, string> => {
  const keys = new Map<string, string>();
  let section = "";
  for (const line of written.split(LINE_BREAK)) {
    const header = sectionOf(line);
    const found = KEY.exec(line.trim());
    if (header !== false) {
      section = header;
    } else if (found) {
      const { key = "", value = "" } = found.groups ?? {};
      keys.set(`${section}.${key}`, value);
    }
  }
  return keys;
};

/** The runtime a sandbox was started from, as its /.flatpak-info names it. */
export interface Sandbox {
  /** `runtime/org.kde.Sdk/x86_64/6.12`. */
  readonly runtime: string;
  readonly commit: string;
  /** The commit of each extension mounted in it, by identifier. */
  readonly extensions: Readonly<Record<string, string>>;
}

/** The extensions of `runtime-extensions=id=commit;id=commit`, by identifier. */
const extensionsOf = (listed: string): Record<string, string> =>
  Object.fromEntries(
    listed
      .split(";")
      .filter((entry) => entry.includes("="))
      .map((entry): [string, string] => {
        const equals = entry.indexOf("=");
        return [entry.slice(START, equals), entry.slice(equals + FIRST)];
      }),
  );

/** The runtime, commit and extensions of a sandbox, from the text of its /.flatpak-info. */
export const parseFlatpakInfo = (written: string): Sandbox => {
  const keys = parseKeyFile(written);
  return {
    commit: keys.get("Instance.runtime-commit") ?? "",
    extensions: extensionsOf(keys.get("Instance.runtime-extensions") ?? ""),
    runtime: keys.get("Runtime.runtime") ?? "",
  };
};

/** What is wrong with the extension mounted in the sandbox, or the empty string. */
const extensionProblem = (sandbox: Sandbox, pin: FlatpakPin, arch: Arch): string => {
  const { id } = pin.extension;
  const { [id]: mounted = "not mounted" } = sandbox.extensions;
  if (mounted !== pin.extension.commits[arch]) {
    return `the extension ${id} is ${mounted}, not the pinned ${pin.extension.commits[arch]}; run \`just platform\` outside the SDK`;
  }
  return "";
};

/**
 * What is wrong with running a build here, or the empty string when this process runs inside the
 * pinned SDK and extension at their pinned commits. Outside any sandbox the remedy is to enter
 * it; at another commit, to move the installation, which only the host can do.
 */
export const sandboxProblem = (sandbox: Sandbox | false, pin: FlatpakPin, arch: Arch): string => {
  const entry = "run the recipe as `bun tools/sdk.ts run -- just <recipe>`";
  if (sandbox === false) {
    return `not inside the ${runRefOf(pin)} SDK; ${entry}`;
  }
  const wanted = `runtime/${refOf(pin.sdk, arch)}`;
  if (sandbox.runtime !== wanted) {
    return `inside the runtime \`${sandbox.runtime}\`, not ${wanted}; ${entry}`;
  }
  if (sandbox.commit !== pin.sdk.commits[arch]) {
    return `inside ${wanted} at commit ${sandbox.commit}, not the pinned ${pin.sdk.commits[arch]}; run \`just platform\` outside the SDK`;
  }
  return extensionProblem(sandbox, pin, arch);
};

/** Where mise is inside the SDK, and what of the host is shared for it. */
export interface MisePlace {
  /** The mise binary's path inside the SDK, which puts the pinned tools on PATH there. */
  readonly mise: string;
  /** Values of `--filesystem` that make it reachable, each read-only. */
  readonly filesystems: readonly string[];
}

/** The host directories that Flatpak keeps for the SDK and refuses to share by path. */
const RESERVED = ["/usr/", "/bin/", "/lib/", "/lib64/", "/sbin/", "/etc/"] as const;

/**
 * How mise, found on the host at `mise`, is reached inside the SDK. One in the home directory is
 * there already. A Homebrew mise needs its whole prefix: it loads Homebrew's own dynamic loader
 * and libraries. One in a directory Flatpak reserves, such as /usr/local/bin, is reached through
 * the host's system, which Flatpak mounts read-only under /run/host. Any other is shared by its
 * directory.
 */
export const placeMise = (mise: string, home: string, homebrew: string): MisePlace => {
  if (home !== "" && mise.startsWith(`${home}/`)) {
    return { filesystems: [], mise };
  }
  if (homebrew !== "" && mise.startsWith(`${homebrew}/`)) {
    return { filesystems: [`${homebrew}:ro`], mise };
  }
  if (RESERVED.some((reserved) => mise.startsWith(reserved))) {
    return { filesystems: ["host-os:ro"], mise: `/run/host${mise}` };
  }
  return { filesystems: [`${mise.slice(START, mise.lastIndexOf("/"))}:ro`], mise };
};

/** What the command that enters the SDK is built from. */
export interface RunSetting {
  readonly pin: FlatpakPin;
  /** The checkout, the working directory inside the SDK. */
  readonly checkout: string;
  readonly place: MisePlace;
}

/**
 * The arguments of `flatpak`, after the program's name, that run a command inside the SDK.
 * `--devel` gives the SDK instead of the platform and allows ptrace, which Valgrind and
 * debuggers need. The home directory holds the checkout, mise and its tools, and Cargo's
 * caches; the network reaches the crates registry and the test servers on the loopback. The
 * window system sockets and the GPU serve the slow group's windows and the measured lists.
 * Flatpak passes the caller's environment on but replaces PATH, so mise's directory is put
 * first again, and the command runs through `mise exec`, which puts the pinned tools on it. The
 * extension's programs come last: lld is found there, while `cc`, `c++` and everything else the
 * SDK has stay the SDK's.
 */
export const flatpakRunArgs = (setting: RunSetting, command: readonly string[]): string[] => {
  const { mise, filesystems } = setting.place;
  const miseDirectory = mise.slice(START, mise.lastIndexOf("/"));
  return [
    "run",
    "--user",
    "--devel",
    "--die-with-parent",
    "--filesystem=home",
    ...filesystems.map((shared) => `--filesystem=${shared}`),
    "--share=network",
    "--share=ipc",
    "--socket=wayland",
    "--socket=fallback-x11",
    "--device=dri",
    `--env=PATH=${miseDirectory}:/app/bin:/usr/bin:${extensionBin(setting.pin)}`,
    `--cwd=${setting.checkout}`,
    `--command=${mise}`,
    runRefOf(setting.pin),
    "exec",
    "--",
    ...command,
  ];
};
