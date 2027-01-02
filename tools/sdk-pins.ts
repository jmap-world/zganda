// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The Flatpak SDK pin of platform.toml, for tools/sdk.ts: reading it, and building the options
 * that install its components and the `flatpak run` command that enters it.
 */

import * as lib from "./lib";
import { child, hasKey, isRecord, list } from "./workflows";

/** The processors Flathub builds the SDK for, by Flatpak's names. */
export const ARCHES = ["x86_64", "aarch64"] as const;
export type Arch = (typeof ARCHES)[number];

/** A Flatpak commit: the SHA-256 of an OSTree commit object, in lower-case hexadecimal. */
const COMMIT = /^[0-9a-f]{64}$/u;
/** A language as a translations extension names its directory. */
const LANGUAGE = /^[a-z]{2,3}$/u;
/** The language Flatpak installs by default, kept beside the pinned ones. */
const DEFAULT_LANGUAGE = "en";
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
  /** Of an extension of translations, the languages needed; empty for one installed whole. */
  readonly languages: readonly string[];
}

/** The `[flatpak]` table of platform.toml. */
export interface FlatpakPin {
  readonly sdk: Component;
  /**
   * The LLVM extension of the SDK's base. It gives lld, which CXX-Qt's build asks the C++
   * compiler to link with; the SDK itself has only the BFD linker.
   */
  readonly extension: Component;
  /** The translations of Qt and the KDE libraries, an extension of the SDK. */
  readonly locale: Component;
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

/** The languages a table names, or none for a component that is installed whole. */
const languagesOf = (table: unknown, where: string): string[] => {
  if (!hasKey(table, "languages")) {
    return [];
  }
  const named = list(child(table, "languages", []));
  const languages = named.filter((language) => typeof language === "string");
  const valid = languages.filter((language) => LANGUAGE.test(language));
  if (valid.length === START || valid.length !== named.length) {
    throw new lib.RefusalError(`${where}: \`languages\` is not a list of language codes`);
  }
  return valid;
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
    languages: languagesOf(table, where),
  };
};

/** The extension of translations, which Flatpak would install in English alone if none is named. */
const translationsOf = (table: unknown, where: string): Component => {
  const component = componentOf(table, "id", where);
  if (component.languages.length === START) {
    throw new lib.RefusalError(`${where}: \`languages\` is missing`);
  }
  return component;
};

/** The `[flatpak]` table of a parsed platform.toml, refused unless every field is present. */
export const parseFlatpakPin = (parsed: unknown, file: string): FlatpakPin => {
  const table = child(parsed, "flatpak", false);
  const where = `${file}: [flatpak]`;
  return {
    extension: componentOf(child(table, "extension", false), "id", `${where}.extension`),
    locale: translationsOf(child(table, "locale", false), `${where}.locale`),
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

/**
 * The options of `flatpak install` and `flatpak update` that choose the languages of a component:
 * the pinned ones and English, and those found installed, since an update that names any removes
 * the others.
 */
export const subpathArgs = (component: Component, found: readonly string[]): string[] => {
  if (component.languages.length === START) {
    return [];
  }
  const wanted = new Set([DEFAULT_LANGUAGE, ...component.languages, ...found]);
  return [...wanted].toSorted().map((language) => `--subpath=/${language}`);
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
