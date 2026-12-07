// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

// Builds the KDE libraries of kde/pins.toml into the prefix ZGANDA_KDE_PREFIX names. Commands:
// `build` (the default) fetches, verifies, unpacks, configures, builds, installs and stamps;
// `check` exits 1 when the stamp does not match the host; `pin` writes each sha256 from KDE's file.

import * as lib from "./lib";
import { $, TOML, file, write } from "bun";
import { argv, platform } from "node:process";

const REPO = import.meta.dir.replace(/\/tools$/u, "");
const PINS = `${REPO}/kde/pins.toml`;
const DOWNLOADS = `${REPO}/build/kde/downloads`;
const SOURCES = `${REPO}/build/kde/src`;
const TREES = `${REPO}/build/kde/build`;
const SHA256 = /^[0-9a-f]{64}$/u;
const NONE = 0;
const COMMAND_ARGUMENT = 2;
const PLATFORM_OPTIONS = `cmake_${platform.replace("darwin", "macos")}`;

/** The options every library is configured with: the KDE spike's common command. */
const COMMON_OPTIONS = `-G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=OFF -DBUILD_QCH=OFF
  -DBUILD_DOCS=OFF -DBUILD_EXAMPLES=OFF -DKF_SKIP_PO_PROCESSING=ON -DCMAKE_INSTALL_LIBDIR=lib
  -DCMAKE_MACOSX_RPATH=ON`.split(/\s+/u);

interface Package {
  readonly name: string;
  readonly series: string;
  readonly version: string;
  readonly sha256: string;
  /** The options for every platform, then those for this one. */
  readonly cmake: readonly string[];
}

const text = (value: unknown, key: string): string => {
  if (typeof value !== "string") {
    throw new lib.RefusalError(`${PINS}: a package has no string \`${key}\``);
  }
  return value;
};

const list = (value: unknown, key: string): string[] => {
  if (!Array.isArray(value) || !value.every((item) => typeof item === "string")) {
    throw new lib.RefusalError(`${PINS}: a package has no list of strings \`${key}\``);
  }
  return value;
};

const toPackage = (raw: unknown): Package => {
  if (typeof raw !== "object" || raw === null) {
    throw new lib.RefusalError(`${PINS}: a [[package]] entry is not a table`);
  }
  const entry = new Map<string, unknown>(Object.entries(raw));
  const series = text(entry.get("series"), "series");
  if (!["frameworks", "plasma", "kirigami-addons"].includes(series)) {
    throw new lib.RefusalError(`${PINS}: unknown series "${series}"`);
  }
  return {
    cmake: [
      ...list(entry.get("cmake"), "cmake"),
      ...list(entry.get(PLATFORM_OPTIONS), PLATFORM_OPTIONS),
    ],
    name: text(entry.get("name"), "name"),
    series,
    sha256: text(entry.get("sha256"), "sha256"),
    version: text(entry.get("version"), "version"),
  };
};

const readPins = async (): Promise<Package[]> => {
  const toml = await file(PINS).text();
  const table = new Map<string, unknown>(Object.entries(TOML.parse(toml)));
  const packages: unknown = table.get("package");
  if (!Array.isArray(packages)) {
    throw new lib.RefusalError(`${PINS}: no [[package]] entries`);
  }
  return packages.map((raw: unknown) => toPackage(raw));
};

const fileName = (pkg: Package): string => `${pkg.name}-${pkg.version}.tar.xz`;

/** The download address, derived from the series, never stored. */
const urlOf = (pkg: Package): string => {
  if (pkg.series === "frameworks") {
    const [major = "", minor = ""] = pkg.version.split(".");
    return `https://download.kde.org/stable/frameworks/${major}.${minor}/${fileName(pkg)}`;
  }
  if (pkg.series === "plasma") {
    return `https://download.kde.org/stable/plasma/${pkg.version}/${fileName(pkg)}`;
  }
  return `https://download.kde.org/stable/kirigami-addons/${fileName(pkg)}`;
};

const prefixOf = (): string => {
  const prefix = lib.setting("ZGANDA_KDE_PREFIX");
  if (prefix === "") {
    throw new lib.RefusalError("ZGANDA_KDE_PREFIX is not set; run through `just` or `mise exec`");
  }
  return prefix;
};

/** The stamp's lines, from the host as it is now. */
const currentStamp = async (): Promise<string[]> => {
  const compiler = lib.setting("CXX") || "c++";
  const [qtVersion, qtPrefix, compilerVersion, uname] = await Promise.all([
    lib.qmakeQuery("QT_VERSION"),
    lib.qmakeQuery("QT_INSTALL_PREFIX"),
    $`${compiler} --version`.quiet().text(),
    $`uname -sm`.quiet().text(),
  ]);
  return [
    `qt-version=${qtVersion}`,
    `qt-prefix=${qtPrefix}`,
    `compiler=${lib.firstLine(compilerVersion)}`,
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
  const found = current
    .filter((line) => !recorded.split("\n").includes(line))
    .map((line) => `the host now has ${line}`);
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
const reusable = async (pkg: Package, path: string): Promise<boolean> => {
  if (!(await file(path).exists())) {
    return false;
  }
  if ((await lib.sha256Of(path)) === pkg.sha256) {
    return true;
  }
  await lib.say(`${fileName(pkg)}: checksum does not match the pin; fetching it again`);
  await file(path).delete();
  return false;
};

/** Makes `build/kde/downloads/<file>` the pinned tarball; refuses a download that differs. */
const fetchVerified = async (pkg: Package): Promise<void> => {
  const path = `${DOWNLOADS}/${fileName(pkg)}`;
  if (await reusable(pkg, path)) {
    return;
  }
  await lib.say(`fetching ${urlOf(pkg)}`);
  await write(path, await lib.fetchOk(urlOf(pkg)));
  const found = await lib.sha256Of(path);
  if (found !== pkg.sha256) {
    throw new lib.RefusalError(`${fileName(pkg)}: expected ${pkg.sha256}, found ${found}`);
  }
};

const configureOptions = (pkg: Package, prefix: string, qtPrefix: string): string[] => {
  const options = [
    ...COMMON_OPTIONS,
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

/** Git stops at build/kde/src, so KDE's CMake reads no state from this repository. */
const buildOne = async (pkg: Package, prefix: string, qtPrefix: string): Promise<void> => {
  const source = `${SOURCES}/${pkg.name}-${pkg.version}`;
  const tree = `${TREES}/${pkg.name}`;
  await lib.say(`== ${pkg.name} ${pkg.version}`);
  await $`rm -rf ${source} ${tree} && tar -xJf ${DOWNLOADS}/${fileName(pkg)} -C ${SOURCES}`;
  if (!(await file(`${source}/CMakeLists.txt`).exists())) {
    throw new lib.RefusalError(`${fileName(pkg)}: did not unpack into ${source}`);
  }
  const options = configureOptions(pkg, prefix, qtPrefix);
  await $`GIT_CEILING_DIRECTORIES=${SOURCES} cmake -S ${source} -B ${tree} ${options}`;
  await $`cmake --build ${tree} && cmake --install ${tree}`;
};

/** Verifies every tarball before anything is unpacked, then builds the prefix afresh. */
const buildAll = async (prefix: string): Promise<void> => {
  const [packages, stamp, qtPrefix] = await Promise.all([
    readPins(),
    currentStamp(),
    lib.qmakeQuery("QT_INSTALL_PREFIX"),
  ]);
  await lib.inOrder(packages, fetchVerified);
  await $`rm -rf ${prefix} ${TREES} && mkdir -p ${prefix} ${SOURCES} ${TREES}`;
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

/** Rewrites the `sha256` line of each package named in `sums`, and nothing else. */
const rewriteSums = (toml: string, sums: Readonly<Record<string, string>>): string => {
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
