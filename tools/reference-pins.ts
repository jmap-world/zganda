// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The pin table references/pins.toml, for tools/reference.ts: KDE's developer site and Qt's
 * tarballs. `pin` takes Qt's version from the qmake of this machine's zganda-platform variant,
 * when it has one; download addresses are derived, never stored.
 */

import * as lib from "./lib";
import { TOML, file, write } from "bun";

const REPO = import.meta.dir.replace(/\/tools$/u, "");
export const PINS = `${REPO}/references/pins.toml`;
const VERSION = /^\d+\.\d+\.\d+$/u;
/** The [qt] header and the version line under it; the corpus's `version` line is another. */
const VERSION_LINE = /^\[qt\]\nversion = "[^"]*"$/mu;
const SHA256 = /^[0-9a-f]{64}$/u;
const COMMIT = /^[0-9a-f]{40}$/u;
/** The table header as a whole line, so that a comment naming it does not match. */
const SUMS_HEADER = "\n[qt.sha256]\n";
const NOT_FOUND = -1;
const START = 0;

/** The checkout of KDE's developer site: which repository, which of its paths, which commit. */
export interface Site {
  readonly repository: string;
  readonly paths: readonly string[];
  readonly commit: string;
}

/** A tarball to fetch, the checksum it must have, and the directory name it unpacks to. */
export interface Download {
  readonly name: string;
  readonly url: string;
  readonly sha256: string;
  readonly into: string;
}

export interface ReferencePins {
  readonly site: Site;
  readonly version: string;
  readonly modules: readonly string[];
  readonly sums: Readonly<Record<string, string>>;
}

const tableOf = (value: unknown, key: string): Map<string, unknown> => {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new lib.RefusalError(`${PINS}: no table [${key}]`);
  }
  return new Map<string, unknown>(Object.entries(value));
};

const textOf = (value: unknown, key: string): string => {
  if (typeof value !== "string") {
    throw new lib.RefusalError(`${PINS}: no string \`${key}\``);
  }
  return value;
};

const listOf = (value: unknown, key: string): string[] => {
  if (!Array.isArray(value) || !value.every((item) => typeof item === "string")) {
    throw new lib.RefusalError(`${PINS}: no list of strings \`${key}\``);
  }
  return value;
};

const siteOf = (value: unknown): Site => {
  const site = tableOf(value, "develop-kde-org");
  const commit = textOf(site.get("commit"), "commit");
  if (!COMMIT.test(commit)) {
    throw new lib.RefusalError(`${PINS}: \`commit\` is not a full commit hash`);
  }
  return {
    commit,
    paths: listOf(site.get("paths"), "paths"),
    repository: textOf(site.get("repository"), "repository"),
  };
};

export const readReferencePins = async (): Promise<ReferencePins> => {
  const toml = await file(PINS).text();
  const top = tableOf(TOML.parse(toml), "");
  const qt = tableOf(top.get("qt"), "qt");
  const sums: Record<string, string> = {};
  for (const [name, sum] of tableOf(qt.get("sha256"), "qt.sha256")) {
    sums[name] = textOf(sum, name);
  }
  return {
    modules: listOf(qt.get("modules"), "modules"),
    site: siteOf(top.get("develop-kde-org")),
    sums,
    version: textOf(qt.get("version"), "version"),
  };
};

/** The table's text with Qt's version replaced. */
export const rewriteQtVersion = (toml: string, version: string): string => {
  if (!VERSION.test(version)) {
    throw new lib.RefusalError(`Qt's version is "${version}", not <major>.<minor>.<patch>`);
  }
  if (!VERSION_LINE.test(toml)) {
    throw new lib.RefusalError(`${PINS}: no \`version\` line under [qt]`);
  }
  return toml.replace(VERSION_LINE, `[qt]\nversion = "${version}"`);
};

export const pinQtVersion = async (version: string): Promise<void> => {
  const toml = await file(PINS).text();
  await write(PINS, rewriteQtVersion(toml, version));
};

const qtTarball = (module: string, version: string): string =>
  `${module}-everywhere-src-${version}.tar.xz`;

const qtUrl = (module: string, version: string): string => {
  const [major = "", minor = ""] = version.split(".");
  const release = `${major}.${minor}/${version}`;
  const name = qtTarball(module, version);
  return `https://download.qt.io/official_releases/qt/${release}/submodules/${name}`;
};

/** Each Qt module's tarball for the pinned version; refuses one the table has no checksum for. */
export const qtDownloads = (pins: ReferencePins): Download[] =>
  pins.modules.map((module) => {
    const name = qtTarball(module, pins.version);
    const sha256 = pins.sums[name];
    if (typeof sha256 !== "string") {
      throw new lib.RefusalError(
        `${PINS}: no checksum for ${name}; run \`bun tools/reference.ts pin\``,
      );
    }
    return { into: module, name, sha256, url: qtUrl(module, pins.version) };
  });

const publishedSum = async (module: string, version: string): Promise<string> => {
  const url = `${qtUrl(module, version)}.sha256`;
  const response = await lib.fetchOk(url);
  const body = await response.text();
  const [sum = ""] = body.trim().split(/\s+/u);
  if (!SHA256.test(sum)) {
    throw new lib.RefusalError(`${url}: no checksum in its first field`);
  }
  return sum;
};

/** Rewrites everything below the [qt.sha256] line with Qt's published checksums; returns them. */
export const pinQt = async (): Promise<number> => {
  const pins = await readReferencePins();
  const lines = await Promise.all(
    pins.modules.map(async (module) => {
      const sum = await publishedSum(module, pins.version);
      return `"${qtTarball(module, pins.version)}" = "${sum}"`;
    }),
  );
  const toml = await file(PINS).text();
  const at = toml.indexOf(SUMS_HEADER);
  if (at === NOT_FOUND) {
    throw new lib.RefusalError(`${PINS}: no [qt.sha256] line`);
  }
  await write(PINS, `${toml.slice(START, at)}${SUMS_HEADER}${lines.join("\n")}\n`);
  return lines.length;
};
