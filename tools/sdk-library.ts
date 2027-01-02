// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The library KDE's Flatpak SDK does not carry, for tools/sdk.ts: built inside the SDK, as a
 * shared library, into build/platform/app-components/, from the source archive platform.toml
 * pins, and stamped with the library's commit and the SDK's.
 */

import * as lib from "./lib";
import * as pins from "./sdk-library-pins";
import { $, TOML, file, write } from "bun";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { REPO } from "./platform-pins";

const PREFIX = `${REPO}/build/platform/app-components`;
const STAMP = `${PREFIX}/zganda-library.ref`;

/** Runs a command inside the SDK, and refuses when it fails. */
export type InSdk = (command: readonly string[]) => Promise<void>;

const readPin = async (): Promise<pins.LibraryPin> => {
  const path = `${REPO}/platform.toml`;
  return pins.parseLibraryPin(TOML.parse(await file(path).text()), path);
};

const readStamp = async (): Promise<string | false> => {
  const stamp = file(STAMP);
  if (!(await stamp.exists())) {
    return false;
  }
  const text = await stamp.text();
  return text;
};

/** Refuses unless the built library is the pinned one, built with the SDK of `sdkCommit`. */
export const check = async (sdkCommit: string): Promise<void> => {
  const problem = pins.libraryProblem(await readStamp(), { pin: await readPin(), sdkCommit });
  if (problem !== "") {
    throw new lib.RefusalError(problem);
  }
};

/**
 * Downloads the source archive into `work`, and unpacks it only once its hash is the pinned
 * one. Returns the directory of the source.
 */
const unpack = async (pin: pins.LibraryPin, work: string): Promise<string> => {
  const [archive, source] = [`${work}/source.tar.gz`, `${work}/source`];
  await write(archive, await lib.fetchOk(pin.url));
  const found = await lib.sha256Of(archive);
  if (found !== pin.sha256) {
    throw new lib.RefusalError(`${pin.url}: the SHA-256 is ${found}, not ${pin.sha256}`);
  }
  await mkdir(source);
  await $`tar -xzf ${archive} -C ${source} --strip-components=1`;
  return source;
};

/**
 * Builds and installs the source into an empty prefix. The stamp holds the commits alone, so
 * after a change to the arguments here, remove the prefix for the library to be built again.
 */
const build = async (source: string, work: string, inSdk: InSdk): Promise<void> => {
  const objects = `${work}/build`;
  await rm(PREFIX, { force: true, recursive: true });
  await inSdk([
    "cmake",
    "-S",
    source,
    "-B",
    objects,
    "-G",
    "Ninja",
    "-DCMAKE_BUILD_TYPE=Release",
    "-DBUILD_SHARED_LIBS=ON",
    "-DBUILD_TESTING=OFF",
    "-DCMAKE_INSTALL_LIBDIR=lib",
    `-DCMAKE_INSTALL_PREFIX=${PREFIX}`,
  ]);
  await inSdk(["cmake", "--build", objects]);
  await inSdk(["cmake", "--install", objects]);
};

/** Builds the library from its pin in a directory of its own, then stamps the build. */
const buildAndStamp = async (pin: pins.LibraryPin, stamp: string, inSdk: InSdk): Promise<void> => {
  await mkdir(`${REPO}/build`, { recursive: true });
  const work = await mkdtemp(`${REPO}/build/app-components-`);
  try {
    await build(await unpack(pin, work), work, inSdk);
    await write(STAMP, stamp);
  } finally {
    await rm(work, { force: true, recursive: true });
  }
};

/** Builds the library afresh unless the one built is the pinned one already. */
export const fetch = async (sdkCommit: string, inSdk: InSdk): Promise<void> => {
  const pin = await readPin();
  if (pins.libraryProblem(await readStamp(), { pin, sdkCommit }) === "") {
    await lib.say(`${PREFIX} is ${pin.commit} already`);
    return;
  }
  await buildAndStamp(pin, pins.libraryStamp(pin, sdkCommit), inSdk);
  await lib.say(`${PREFIX} is ${pin.commit}`);
};
