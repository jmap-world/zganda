// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The pin table references/kde.toml, for tools/reference.ts: the KDE libraries' source tarballs,
 * their addresses and their checksums. `pin` takes the versions from this machine's
 * zganda-platform variant, when it has one, so that the sources copied are those of the libraries
 * built against.
 * Download addresses are derived from each package's series, name and version, never stored.
 */

import * as lib from "./lib";
import { TOML, file, write } from "bun";

export const PINS = `${import.meta.dir.replace(/\/tools$/u, "")}/references/kde.toml`;
const SERIES = new Set(["frameworks", "plasma", "kirigami-addons", "plasma-wayland-protocols"]);
const SHA256 = /^[0-9a-f]{64}$/u;
/** The indented lines that add to the version later in the file do not match. */
const PACKAGE_VERSION = /^set\(PACKAGE_VERSION "(?<version>\d+\.\d+\.\d+)"\)/mu;
/** The CMake file under a variant's prefix that states the version of each series it names. */
const VERSION_FILES = new Map([
  ["frameworks", "lib/cmake/KF6CoreAddons/KF6CoreAddonsConfigVersion.cmake"],
  ["plasma", "lib/cmake/Breeze/BreezeConfigVersion.cmake"],
  ["kirigami-addons", "lib/cmake/KF6KirigamiAddons/KF6KirigamiAddonsConfigVersion.cmake"],
]);

export interface Package {
  readonly name: string;
  readonly series: string;
  readonly version: string;
  readonly sha256: string;
}

/** What `pin` writes for a package. */
export type Written = Pick<Package, "version" | "sha256">;

const text = (value: unknown, key: string): string => {
  if (typeof value !== "string") {
    throw new lib.RefusalError(`${PINS}: a package has no string \`${key}\``);
  }
  return value;
};

const toPackage = (raw: unknown): Package => {
  if (typeof raw !== "object" || raw === null) {
    throw new lib.RefusalError(`${PINS}: a [[package]] entry is not a table`);
  }
  const entry = new Map<string, unknown>(Object.entries(raw));
  const series = text(entry.get("series"), "series");
  if (!SERIES.has(series)) {
    throw new lib.RefusalError(`${PINS}: unknown series "${series}"`);
  }
  return {
    name: text(entry.get("name"), "name"),
    series,
    sha256: text(entry.get("sha256"), "sha256"),
    version: text(entry.get("version"), "version"),
  };
};

/** Every package of the table, in its order. */
export const readPins = async (): Promise<Package[]> => {
  const toml = await file(PINS).text();
  const table = new Map<string, unknown>(Object.entries(TOML.parse(toml)));
  const packages: unknown = table.get("package");
  if (!Array.isArray(packages)) {
    throw new lib.RefusalError(`${PINS}: no [[package]] entries`);
  }
  return packages.map((raw: unknown) => toPackage(raw));
};

export const fileName = (pkg: Package): string => `${pkg.name}-${pkg.version}.tar.xz`;

/** The download address, derived from the series, never stored. */
export const urlOf = (pkg: Package): string => {
  if (pkg.series === "frameworks") {
    const [major = "", minor = ""] = pkg.version.split(".");
    return `https://download.kde.org/stable/frameworks/${major}.${minor}/${fileName(pkg)}`;
  }
  if (pkg.series === "plasma") {
    return `https://download.kde.org/stable/plasma/${pkg.version}/${fileName(pkg)}`;
  }
  return `https://download.kde.org/stable/${pkg.series}/${fileName(pkg)}`;
};

/** The version a CMake package version file states, named `where` in a refusal. */
export const packageVersionOf = (cmake: string, where: string): string => {
  const found = PACKAGE_VERSION.exec(cmake);
  if (!found) {
    throw new lib.RefusalError(`${where}: no line set(PACKAGE_VERSION "<version>")`);
  }
  const { version = "" } = found.groups ?? {};
  return version;
};

/** Rewrites the `version` and `sha256` lines of each package named in `pins`, and nothing else. */
export const rewrite = (toml: string, pins: Readonly<Record<string, Written>>): string => {
  let current = "";
  return toml
    .split("\n")
    .map((line) => {
      if (line.startsWith("name = ")) {
        [, current = ""] = line.split('"');
      }
      const written = pins[current];
      if (line.startsWith("version = ") && typeof written === "object") {
        return `version = "${written.version}"`;
      }
      if (line.startsWith("sha256 = ") && typeof written === "object") {
        return `sha256 = "${written.sha256}"`;
      }
      return line;
    })
    .join("\n");
};

/**
 * The version of each series that the variant unpacked at `prefix` states; none when `prefix` is
 * empty, which is a machine without a variant.
 */
export const variantVersions = async (prefix: string): Promise<Map<string, string>> => {
  if (prefix === "") {
    return new Map();
  }
  const found = await Promise.all(
    [...VERSION_FILES].map(async ([series, name]: readonly [string, string]) => {
      const path = `${prefix}/${name}`;
      const version = packageVersionOf(await file(path).text(), path);
      return [series, version] as const;
    }),
  );
  return new Map(found);
};

const publishedSum = async (pkg: Package): Promise<string> => {
  const response = await lib.fetchOk(`${urlOf(pkg)}.sha256`);
  const body = await response.text();
  const [sum = ""] = body.trim().split(/\s+/u);
  if (!SHA256.test(sum)) {
    throw new lib.RefusalError(`${urlOf(pkg)}.sha256: no checksum in its first field`);
  }
  return sum;
};

/**
 * Rewrites each package's version to its series' in the variant at `prefix`, keeping the one
 * written for a series with none there, and its checksum to KDE's published one.
 * Returns how many packages it wrote.
 */
export const pinKde = async (prefix: string): Promise<number> => {
  const [packages, versions] = await Promise.all([readPins(), variantVersions(prefix)]);
  const pins: Record<string, Written> = {};
  await lib.inOrder(packages, async (pkg) => {
    const version = versions.get(pkg.series) ?? pkg.version;
    const { name, series } = pkg;
    const sha256 = await publishedSum({ name, series, sha256: pkg.sha256, version });
    pins[name] = { sha256, version };
  });
  const toml = await file(PINS).text();
  await write(PINS, rewrite(toml, pins));
  return packages.length;
};
