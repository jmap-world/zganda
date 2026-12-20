// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

// Builds the KDE libraries of kde/pins.toml into the prefix ZGANDA_KDE_PREFIX names. Commands:
// `build` (the default) fetches, verifies, unpacks, configures, builds, installs and stamps;
// `check` exits 1 when the stamp does not match the host; `pin` writes each sha256 from KDE's file.

import * as lib from "./lib";
import { $, file, write } from "bun";
import { PINS, type Package, fileName, readPins, rewriteSums, urlOf } from "./kde-pins";
import { argv } from "node:process";
import path from "node:path";

const REPO = import.meta.dir.replace(/\/tools$/u, "");
const SHA256 = /^[0-9a-f]{64}$/u;
const NONE = 0;
const COMMAND_ARGUMENT = 2;

/** The prefix, refused unless it lies inside build/: the build deletes it whole. */
const prefixOf = (): string => {
  const prefix = path.resolve(lib.setting("ZGANDA_KDE_PREFIX") || "/");
  if (!prefix.startsWith(`${REPO}/build/`)) {
    throw new lib.RefusalError(`ZGANDA_KDE_PREFIX is ${prefix}, outside ${REPO}/build/; refused`);
  }
  return prefix;
};

/** Downloads, sources and build trees sit beside the prefix, so two prefixes never share them. */
const workDir = (part: string): string => path.join(path.dirname(prefixOf()), part);

/** The stamp's lines, from the host as it is now. */
const currentStamp = async (): Promise<string[]> => {
  const [qtVersion, qtPrefix, cxx, cc, cmake, ninja, uname] = await Promise.all([
    lib.qmakeQuery("QT_VERSION"),
    lib.qmakeQuery("QT_INSTALL_PREFIX"),
    lib.versionOf(lib.setting("CXX") || "c++"),
    lib.versionOf(lib.setting("CC") || "cc"),
    lib.versionOf("cmake"),
    lib.versionOf("ninja"),
    $`uname -sm`.quiet().text(),
  ]);
  return [
    `qt-version=${qtVersion}`,
    `qt-prefix=${qtPrefix}`,
    `compiler=${cxx}`,
    `c-compiler=${cc}`,
    `cmake=${cmake}`,
    `ninja=${ninja}`,
    `platform=${lib.firstLine(uname)}`,
  ];
};

/** The lines of the prefix's stamp, and its copy of the pin table, that differ from now. */
const differences = async (prefix: string): Promise<string[]> => {
  const [copied, pins, recorded, current] = await Promise.all([
    file(`${prefix}/zganda-pins.toml`).text(),
    file(PINS).text(),
    file(`${prefix}/zganda-stamp.txt`).text(),
    currentStamp(),
  ]);
  /*
   * The stamp must equal the host's lines, as crates/shell/build.rs requires: a line only the
   * stamp has would pass a subset check here and then make the build refuse.
   */
  const stamped = recorded.split("\n").filter((line) => line !== "");
  const found = [
    ...current.filter((line) => !stamped.includes(line)).map((line) => `the host now has ${line}`),
    ...stamped.filter((line) => !current.includes(line)).map((line) => `the stamp has ${line}`),
  ];
  if (found.length === NONE && stamped.join("\n") !== current.join("\n")) {
    found.push("the stamp has its lines in another order");
  }
  if (copied !== pins) {
    found.unshift("kde/pins.toml differs from the stamp's copy");
  }
  return found;
};

/** How the prefix's stamp differs from the host: "missing", "stale: …", or "" when it matches. */
const staleness = async (prefix: string): Promise<string> => {
  const stamped = await Promise.all([
    file(`${prefix}/zganda-stamp.txt`).exists(),
    file(`${prefix}/zganda-pins.toml`).exists(),
  ]);
  if (stamped.includes(false)) {
    return "missing";
  }
  const found = await differences(prefix);
  if (found.length === NONE) {
    return "";
  }
  return `stale: ${found.join("; ")}`;
};

/** Keeps a download already there only when its checksum matches the pin. */
const reusable = async (pkg: Package, tarball: string): Promise<boolean> => {
  if (!(await file(tarball).exists())) {
    return false;
  }
  if ((await lib.sha256Of(tarball)) === pkg.sha256) {
    return true;
  }
  await lib.say(`${fileName(pkg)}: checksum does not match the pin; fetching it again`);
  await file(tarball).delete();
  return false;
};

/** Makes `downloads/<file>`, beside the prefix, the pinned tarball; refuses one that differs. */
const fetchVerified = async (pkg: Package): Promise<void> => {
  const tarball = `${workDir("downloads")}/${fileName(pkg)}`;
  if (await reusable(pkg, tarball)) {
    return;
  }
  await lib.say(`fetching ${urlOf(pkg)}`);
  await write(tarball, await lib.fetchOk(urlOf(pkg)));
  const found = await lib.sha256Of(tarball);
  if (found !== pkg.sha256) {
    throw new lib.RefusalError(`${fileName(pkg)}: expected ${pkg.sha256}, found ${found}`);
  }
};

const configureOptions = (pkg: Package, prefix: string, qtPrefix: string): string[] => {
  const options = [
    `-DCMAKE_INSTALL_PREFIX=${prefix}`,
    `-DCMAKE_PREFIX_PATH=${prefix};${qtPrefix}`,
    ...pkg.cmake,
  ];
  if (lib.setting("CC") !== "") {
    options.push(`-DCMAKE_C_COMPILER=${lib.setting("CC")}`);
  }
  if (lib.setting("CXX") !== "") {
    options.push(`-DCMAKE_CXX_COMPILER=${lib.setting("CXX")}`);
  }
  return options;
};

/** Git stops at the sources directory, so KDE's CMake reads no state from this repository. */
const buildOne = async (pkg: Package, prefix: string, qtPrefix: string): Promise<void> => {
  const [sources, tarball] = [workDir("src"), `${workDir("downloads")}/${fileName(pkg)}`];
  const [source, tree] = [`${sources}/${pkg.name}-${pkg.version}`, workDir(`build/${pkg.name}`)];
  await lib.say(`== ${pkg.name} ${pkg.version}`);
  await $`rm -rf ${source} ${tree} && tar -xJf ${tarball} -C ${sources}`;
  if (!(await file(`${source}/CMakeLists.txt`).exists())) {
    throw new lib.RefusalError(`${fileName(pkg)}: did not unpack into ${source}`);
  }
  const options = configureOptions(pkg, prefix, qtPrefix);
  await $`GIT_CEILING_DIRECTORIES=${sources} cmake -S ${source} -B ${tree} ${options}`;
  await $`cmake --build ${tree} && cmake --install ${tree}`;
};

/** Verifies every tarball this platform builds before anything is unpacked, then builds afresh. */
const buildAll = async (prefix: string): Promise<void> => {
  const [pins, stamp, qtPrefix] = await Promise.all([
    readPins(),
    currentStamp(),
    lib.qmakeQuery("QT_INSTALL_PREFIX"),
  ]);
  const packages = pins.filter((pkg) => pkg.here);
  await lib.inOrder(packages, fetchVerified);
  const [sources, trees] = [workDir("src"), workDir("build")];
  await $`rm -rf ${prefix} ${trees} && mkdir -p ${prefix} ${sources} ${trees}`;
  await lib.inOrder(packages, async (pkg) => {
    await buildOne(pkg, prefix, qtPrefix);
  });
  await write(`${prefix}/zganda-pins.toml`, file(PINS));
  await write(`${prefix}/zganda-stamp.txt`, `${stamp.join("\n")}\n`);
};

const build = async (): Promise<void> => {
  const prefix = prefixOf();
  const state = await staleness(prefix);
  if (state === "") {
    await lib.say(`KDE prefix is current: ${prefix}`);
    return;
  }
  await lib.say(`KDE prefix is ${state}; building all`);
  await buildAll(prefix);
  await lib.say(`KDE prefix built: ${prefix}`);
};

const check = async (): Promise<void> => {
  const state = await staleness(prefixOf());
  if (state !== "") {
    throw new lib.RefusalError(`KDE prefix is ${state}; run \`just kde\``);
  }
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

const pin = async (): Promise<void> => {
  const sums: Record<string, string> = {};
  await lib.inOrder(await readPins(), async (pkg) => {
    sums[pkg.name] = await publishedSum(pkg);
  });
  const toml = await file(PINS).text();
  await write(PINS, rewriteSums(toml, sums));
  await lib.say(`${PINS}: ${Object.keys(sums).length} checksums written`);
};

const COMMANDS = new Map([
  ["build", build],
  ["check", check],
  ["pin", pin],
]);

await lib.runMain(async () => {
  const command = argv.at(COMMAND_ARGUMENT) ?? "build";
  const main = COMMANDS.get(command);
  if (typeof main !== "function") {
    throw new lib.RefusalError(`unknown command "${command}"; use build, check or pin`);
  }
  await main();
});
