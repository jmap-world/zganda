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
 * pins, changed by a patch, and stamped with the library's commit, the patch's hash and the SDK's
 * commit.
 */

import * as lib from "./lib";
import * as pins from "./sdk-library-pins";
import { $, TOML, file, write } from "bun";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { REPO } from "./platform-pins";
import nodePath from "node:path";

const PREFIX = `${REPO}/build/platform/app-components`;
const STAMP = `${PREFIX}/zganda-library.ref`;
const PATCH = `${REPO}/patches/kirigami-app-components/settings-by-keyboard.patch`;
const DONE = 0;

/** Runs a command inside the SDK, and refuses when it fails. */
export type InSdk = (command: readonly string[]) => Promise<void>;

/** What the built library must be, with the SDK of `sdkCommit`. */
const readWanted = async (sdkCommit: string): Promise<pins.Wanted> => {
  const path = `${REPO}/platform.toml`;
  return {
    patchHash: await lib.sha256Of(PATCH),
    pin: pins.parseLibraryPin(TOML.parse(await file(path).text()), path),
    sdkCommit,
  };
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
  const problem = pins.libraryProblem(await readStamp(), await readWanted(sdkCommit));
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
 * Changes `source` by `patch`, or refuses when it does not apply. Git looks for no repository above
 * the source: inside this checkout's, it would skip the files it does not track and still succeed.
 */
export const applyPatch = async (patch: string, source: string): Promise<void> => {
  const applied =
    await $`GIT_CEILING_DIRECTORIES=${nodePath.dirname(source)} git apply --whitespace=nowarn ${patch}`
      .cwd(source)
      .quiet()
      .nothrow();
  if (applied.exitCode !== DONE) {
    throw new lib.RefusalError(`${patch} does not apply: ${applied.stderr.toString().trim()}`);
  }
};

/**
 * Builds and installs the source into an empty prefix. The stamp does not hold the arguments, so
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

/** Builds the patched library from its pin in a directory of its own, then stamps the build. */
const buildAndStamp = async (wanted: pins.Wanted, inSdk: InSdk): Promise<void> => {
  await mkdir(`${REPO}/build`, { recursive: true });
  const work = await mkdtemp(`${REPO}/build/app-components-`);
  try {
    const source = await unpack(wanted.pin, work);
    await applyPatch(PATCH, source);
    await build(source, work, inSdk);
    await write(STAMP, pins.libraryStamp(wanted));
  } finally {
    await rm(work, { force: true, recursive: true });
  }
};

/** Builds the library afresh unless the one built is the pinned one already. */
export const fetch = async (sdkCommit: string, inSdk: InSdk): Promise<void> => {
  const wanted = await readWanted(sdkCommit);
  if (pins.libraryProblem(await readStamp(), wanted) === "") {
    await lib.say(`${PREFIX} is ${wanted.pin.commit} already`);
    return;
  }
  await buildAndStamp(wanted, inSdk);
  await lib.say(`${PREFIX} is ${wanted.pin.commit}`);
};
