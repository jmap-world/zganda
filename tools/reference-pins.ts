// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The pin table references/pins.toml, for tools/reference.ts: KDE's developer site and Qt's
 * tarballs. Qt's version is mise.toml's; download addresses are derived, never stored.
 */

import * as lib from "./lib";
import { TOML, file, write } from "bun";

const REPO = import.meta.dir.replace(/\/tools$/u, "");
export const PINS = `${REPO}/references/pins.toml`;
const MISE = `${REPO}/mise.toml`;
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
  };
};

/**
 * Qt's version, read from mise.toml rather than from the environment: Renovate runs `pin` after
 * moving the version there, without mise.
 */
const readQtVersion = async (): Promise<string> => {
  const toml = await file(MISE).text();
  const version: unknown = tableOf(tableOf(TOML.parse(toml), "").get("env"), "env").get(
    "ZGANDA_QT_VERSION",
  );
  if (typeof version !== "string") {
    throw new lib.RefusalError(`${MISE}: no ZGANDA_QT_VERSION in [env]`);
  }
  return version;
};

const QT_VERSION = await readQtVersion();

export const qtVersion = (): string => QT_VERSION;

const qtTarball = (module: string): string => `${module}-everywhere-src-${qtVersion()}.tar.xz`;

const qtUrl = (module: string): string => {
  const [major = "", minor = ""] = qtVersion().split(".");
  const release = `${major}.${minor}/${qtVersion()}`;
  return `https://download.qt.io/official_releases/qt/${release}/submodules/${qtTarball(module)}`;
};

/** Each Qt module's tarball for ZGANDA_QT_VERSION; refuses one the table has no checksum for. */
export const qtDownloads = (pins: ReferencePins): Download[] =>
  pins.modules.map((module) => {
    const sha256 = pins.sums[qtTarball(module)];
    if (typeof sha256 !== "string") {
      throw new lib.RefusalError(
        `${PINS}: no checksum for ${qtTarball(module)}; run \`bun tools/reference.ts pin\``,
      );
    }
    return { into: module, name: qtTarball(module), sha256, url: qtUrl(module) };
  });

const publishedSum = async (module: string): Promise<string> => {
  const response = await lib.fetchOk(`${qtUrl(module)}.sha256`);
  const body = await response.text();
  const [sum = ""] = body.trim().split(/\s+/u);
  if (!SHA256.test(sum)) {
    throw new lib.RefusalError(`${qtUrl(module)}.sha256: no checksum in its first field`);
  }
  return sum;
};

/** Rewrites everything below the [qt.sha256] line with Qt's published checksums; returns them. */
export const pinQt = async (): Promise<number> => {
  const pins = await readReferencePins();
  const lines = await Promise.all(
    pins.modules.map(async (module) => {
      const sum = await publishedSum(module);
      return `"${qtTarball(module)}" = "${sum}"`;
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
