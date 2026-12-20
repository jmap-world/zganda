// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The packages of Cargo.lock, for tools/reference.ts: where the source of each locked crate lies,
 * and the CXX-Qt checkout, which also holds CXX-Qt's book and examples.
 */

import * as lib from "./lib";
import { $, file } from "bun";
import path from "node:path";

const REPO = import.meta.dir.replace(/\/tools$/u, "");

/** A locked package from a registry or git, with the directory its source lies in. */
export interface Crate {
  readonly name: string;
  readonly version: string;
  readonly dir: string;
  readonly git: boolean;
}

const fieldOf = (raw: unknown, key: string): string => {
  const value: unknown = new Map<string, unknown>(Object.entries(raw ?? {})).get(key);
  if (typeof value !== "string") {
    throw new lib.RefusalError(`cargo metadata: a package has no string \`${key}\``);
  }
  return value;
};

/** Every package of the lock file but the workspace's own, with the directory of its source. */
export const lockedCrates = async (): Promise<Crate[]> => {
  const metadata: unknown = await $`cargo metadata --format-version 1 --locked`
    .cwd(REPO)
    .quiet()
    .json();
  const packages = new Map<string, unknown>(Object.entries(metadata ?? {})).get("packages");
  if (!Array.isArray(packages)) {
    throw new lib.RefusalError("cargo metadata: no packages");
  }
  return packages.flatMap((raw: unknown) => {
    const source: unknown = new Map<string, unknown>(Object.entries(raw ?? {})).get("source");
    if (typeof source !== "string") {
      return [];
    }
    const dir = path.dirname(fieldOf(raw, "manifest_path"));
    const [name, version] = [fieldOf(raw, "name"), fieldOf(raw, "version")];
    return [{ dir, git: source.startsWith("git+"), name, version }];
  });
};

/** The directory of the checkout a git dependency lies in: Cargo marks it with `.cargo-ok`. */
const checkoutRoot = async (dir: string): Promise<string> => {
  if (await file(`${dir}/.cargo-ok`).exists()) {
    return dir;
  }
  const parent = path.dirname(dir);
  if (parent === dir) {
    throw new lib.RefusalError(`${dir}: in no Cargo git checkout`);
  }
  return checkoutRoot(parent);
};

/** The CXX-Qt crates' git checkout, which also holds the book and the examples. */
export const cxxQtCheckout = async (crates: readonly Crate[]): Promise<string> => {
  const crate = crates.find((each) => each.name === "cxx-qt" && each.git);
  if (typeof crate !== "object") {
    throw new lib.RefusalError("Cargo.lock: no cxx-qt from git");
  }
  const root = await checkoutRoot(crate.dir);
  return root;
};
