// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

// The pin table kde/pins.toml, for tools/kde.ts: its packages, their addresses, their checksums.
// Download addresses are derived from each package's series, name and version, never stored.

import * as lib from "./lib";
import { TOML, file } from "bun";
import { platform } from "node:process";

export const PINS = `${import.meta.dir.replace(/\/tools$/u, "")}/kde/pins.toml`;
const PLATFORMS = ["macos", "linux"];
const HERE = platform.replace("darwin", "macos");
const SERIES = new Set(["frameworks", "plasma", "kirigami-addons", "plasma-wayland-protocols"]);

export interface Package {
  readonly name: string;
  readonly series: string;
  readonly version: string;
  readonly sha256: string;
  /** The table's common options, then this package's for every platform and for this one. */
  readonly cmake: readonly string[];
  /** Whether this host's platform is among the package's `platforms` (all, when absent). */
  readonly here: boolean;
}

const text = (value: unknown, key: string): string => {
  if (typeof value !== "string") {
    throw new lib.RefusalError(`${PINS}: a package has no string \`${key}\``);
  }
  return value;
};

const list = (value: unknown, key: string): string[] => {
  if (!Array.isArray(value) || !value.every((item) => typeof item === "string")) {
    throw new lib.RefusalError(`${PINS}: no list of strings \`${key}\``);
  }
  return value;
};

/** The package's `platforms`, every platform when the key is absent; refuses an unknown one. */
const platformsOf = (present: boolean, value: unknown): string[] => {
  if (!present) {
    return PLATFORMS;
  }
  const named = list(value, "platforms");
  const unknown = named.find((name) => !PLATFORMS.includes(name));
  if (typeof unknown === "string") {
    throw new lib.RefusalError(`${PINS}: unknown platform "${unknown}"`);
  }
  return named;
};

const toPackage = (raw: unknown, common: readonly string[]): Package => {
  if (typeof raw !== "object" || raw === null) {
    throw new lib.RefusalError(`${PINS}: a [[package]] entry is not a table`);
  }
  const entry = new Map<string, unknown>(Object.entries(raw));
  const series = text(entry.get("series"), "series");
  if (!SERIES.has(series)) {
    throw new lib.RefusalError(`${PINS}: unknown series "${series}"`);
  }
  return {
    cmake: [
      ...common,
      ...list(entry.get("cmake"), "cmake"),
      ...list(entry.get(`cmake_${HERE}`), `cmake_${HERE}`),
    ],
    here: platformsOf(entry.has("platforms"), entry.get("platforms")).includes(HERE),
    name: text(entry.get("name"), "name"),
    series,
    sha256: text(entry.get("sha256"), "sha256"),
    version: text(entry.get("version"), "version"),
  };
};

/** Every package of the table, in its order, whichever platforms it is for. */
export const readPins = async (): Promise<Package[]> => {
  const toml = await file(PINS).text();
  const table = new Map<string, unknown>(Object.entries(TOML.parse(toml)));
  const common = list(table.get("common"), "common");
  const packages: unknown = table.get("package");
  if (!Array.isArray(packages)) {
    throw new lib.RefusalError(`${PINS}: no [[package]] entries`);
  }
  return packages.map((raw: unknown) => toPackage(raw, common));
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

/** Rewrites the `sha256` line of each package named in `sums`, and nothing else. */
export const rewriteSums = (toml: string, sums: Readonly<Record<string, string>>): string => {
  let current = "";
  return toml
    .split("\n")
    .map((line) => {
      if (line.startsWith("name = ")) {
        [, current = ""] = line.split('"');
      }
      const sum = sums[current];
      if (line.startsWith("sha256 = ") && typeof sum === "string") {
        return `sha256 = "${sum}"`;
      }
      return line;
    })
    .join("\n");
};
