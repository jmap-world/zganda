// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Builds references/ref-docs/, the documentation and source of Qt, the KDE libraries, CXX-Qt,
 * Rust's standard library and every locked crate at the versions the repository pins, and
 * references/ref-standards/, the standards of references/standards.toml, for reading and
 * searching. Downloads stay in build/. Commands: `build` (the default) fetches
 * and verifies every download first, then rebuilds the directory whole and stamps it; `check`
 * exits 1 when the stamp does not match the pins; `pin` writes Qt's checksums for
 * ZGANDA_QT_VERSION, and the checksum of each standard that has none.
 */

import * as lib from "./lib";
import { $, file, write } from "bun";
import {
  type Download,
  PINS,
  type ReferencePins,
  pinQt,
  qtDownloads,
  qtVersion,
  readReferencePins,
} from "./reference-pins";
import { STANDARDS, copyStandards, pinStandards, standardDownloads } from "./reference-standards";
import { fileName, readPins, urlOf } from "./kde-pins";
import { argv } from "node:process";
import path from "node:path";

const REPO = import.meta.dir.replace(/\/tools$/u, "");
const REFERENCES = `${REPO}/references`;
const DOCS = `${REFERENCES}/ref-docs`;
const STANDARDS_OUT = `${REFERENCES}/ref-standards`;
const DOWNLOADS = `${REPO}/build/reference-downloads`;
const STAMP = `${REFERENCES}/STAMP`;
const NONE = 0;
const COMMAND_ARGUMENT = 2;
/** Icons only: no documentation, and the largest tarball of the KDE pin table. */
const KDE_LEFT_OUT = new Set(["breeze-icons"]);
/** Bundled third-party code, test suites and translation catalogues: most of the bytes, and none
 * of the documentation. */
const EXCLUDED = ["--exclude=*/src/3rdparty", "--exclude=*/tests", "--exclude=*/po"];

/** A locked package from a registry or git, with the directory its source lies in. */
interface Crate {
  readonly name: string;
  readonly version: string;
  readonly dir: string;
  readonly git: boolean;
}

/** The KDE packages with documentation, each unpacked into a directory of its bare name. */
const kdeDownloads = async (): Promise<Download[]> => {
  const packages = await readPins();
  return packages
    .filter((pkg) => !KDE_LEFT_OUT.has(pkg.name))
    .map((pkg) => ({ into: pkg.name, name: fileName(pkg), sha256: pkg.sha256, url: urlOf(pkg) }));
};

/** Keeps a download already there only when its checksum matches the pin. */
const reusable = async (download: Download, tarball: string): Promise<boolean> => {
  if (!(await file(tarball).exists())) {
    return false;
  }
  if ((await lib.sha256Of(tarball)) === download.sha256) {
    return true;
  }
  await file(tarball).delete();
  return false;
};

const fetchVerified = async (download: Download): Promise<void> => {
  const tarball = `${DOWNLOADS}/${download.name}`;
  if (await reusable(download, tarball)) {
    return;
  }
  await lib.say(`fetching ${download.url}`);
  await write(tarball, await lib.fetchOk(download.url));
  const found = await lib.sha256Of(tarball);
  if (found !== download.sha256) {
    await file(tarball).delete();
    throw new lib.RefusalError(`${download.name}: expected ${download.sha256}, found ${found}`);
  }
};

/** Fetches and verifies every download before anything is unpacked. */
const fetchAll = async (downloads: readonly Download[]): Promise<void> => {
  await $`mkdir -p ${DOWNLOADS}`;
  await lib.inOrder(downloads, fetchVerified);
};

const fieldOf = (raw: unknown, key: string): string => {
  const value: unknown = new Map<string, unknown>(Object.entries(raw ?? {})).get(key);
  if (typeof value !== "string") {
    throw new lib.RefusalError(`cargo metadata: a package has no string \`${key}\``);
  }
  return value;
};

/** Every package of the lock file but the workspace's own, with the directory of its source. */
const lockedCrates = async (): Promise<Crate[]> => {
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
const cxxQtCheckout = async (crates: readonly Crate[]): Promise<string> => {
  const crate = crates.find((each) => each.name === "cxx-qt" && each.git);
  if (typeof crate !== "object") {
    throw new lib.RefusalError("Cargo.lock: no cxx-qt from git");
  }
  const root = await checkoutRoot(crate.dir);
  return root;
};

const rustLibrary = async (): Promise<string> => {
  const output = await $`rustc --print sysroot`.quiet().text();
  const library = `${lib.firstLine(output)}/lib/rustlib/src/rust/library`;
  if (!(await file(`${library}/Cargo.toml`).exists())) {
    throw new lib.RefusalError(`${library}: missing; the rust-src component is not installed`);
  }
  return library;
};

/** The stamp's lines, from this script, the pins and the host as they are now. */
const currentStamp = async (): Promise<string[]> => {
  const [script, pins, standards, kde, lock, rustc, library, uname] = await Promise.all([
    lib.sha256Of(import.meta.path),
    lib.sha256Of(PINS),
    lib.sha256Of(STANDARDS),
    lib.sha256Of(`${REPO}/kde/pins.toml`),
    lib.sha256Of(`${REPO}/Cargo.lock`),
    lib.versionOf("rustc"),
    rustLibrary(),
    $`uname -sm`.quiet().text(),
  ]);
  return [
    `qt-version=${qtVersion()}`,
    `script=${script}`,
    `reference-pins=${pins}`,
    `standards=${standards}`,
    `kde-pins=${kde}`,
    `cargo-lock=${lock}`,
    `rustc=${rustc}`,
    `rust-library=${library}`,
    `platform=${lib.firstLine(uname)}`,
  ];
};

/** The empty string when the stamp matches now; otherwise what is missing or differs. */
const staleness = async (): Promise<string> => {
  const present = await $`test -e ${STAMP} -a -e ${DOCS}/qt -a -e ${STANDARDS_OUT}/rfc`
    .nothrow()
    .quiet();
  if (present.exitCode !== NONE) {
    return "missing";
  }
  const [recorded, current] = await Promise.all([file(STAMP).text(), currentStamp()]);
  const stamped = new Set(recorded.split("\n"));
  const found = current.filter((line) => !stamped.has(line));
  if (found.length === NONE) {
    return "";
  }
  return `stale (now ${found.join("; ")})`;
};

/** Unpacks a tarball into `<into>/<download.into>`, without what EXCLUDED names. */
const unpack = async (download: Download, into: string): Promise<void> => {
  const top = download.name.replace(/\.tar\.xz$/u, "");
  await lib.say(`== ${download.into}`);
  await $`tar -xJf ${DOWNLOADS}/${download.name} -C ${into} ${EXCLUDED}`;
  await $`mv ${into}/${top} ${into}/${download.into}`;
};

/** A shallow, sparse checkout of the pinned commit: git checks every object against its hash. */
const checkoutSite = async (pins: ReferencePins, into: string): Promise<void> => {
  const { commit, paths, repository } = pins.site;
  const patterns = paths.map((each) => `/${each}/`);
  await lib.say("== develop-kde-org");
  // The server's objects are SHA-1; a repository made under a SHA-256 default cannot fetch them.
  await $`git init -q --object-format=sha1 ${into} && git -C ${into} remote add origin ${repository}`;
  await $`git -C ${into} sparse-checkout set --no-cone ${patterns}`;
  await $`git -C ${into} fetch -q --depth 1 --filter=blob:none origin ${commit}`;
  await $`git -C ${into} checkout -q FETCH_HEAD`;
};

/** Copies a directory into `into`, without what EXCLUDED names, as files: links are followed. */
const copyTree = async (from: string, into: string): Promise<void> => {
  await $`mkdir -p ${into}`;
  await $`tar -chf - -C ${from} ${EXCLUDED} . | tar -xf - -C ${into}`;
};

/** Copies Rust's standard library, CXX-Qt's checkout, each locked crate's source and the
 * standards. */
const copySources = async (
  crates: readonly Crate[],
  standards: readonly Download[],
): Promise<void> => {
  const [cxxQt, library] = await Promise.all([cxxQtCheckout(crates), rustLibrary()]);
  await lib.say("== cxx-qt, rust/library, crates");
  await copyTree(cxxQt, `${DOCS}/cxx-qt`);
  await copyTree(library, `${DOCS}/rust/library`);
  await Promise.all(
    crates.map(async (crate) => {
      await copyTree(crate.dir, `${DOCS}/crates/${crate.name}-${crate.version}`);
    }),
  );
  await copyStandards(standards, DOWNLOADS, STANDARDS_OUT);
};

const buildAll = async (): Promise<void> => {
  const [pins, kde, standards, crates] = await Promise.all([
    readReferencePins(),
    kdeDownloads(),
    standardDownloads(),
    lockedCrates(),
  ]);
  const qt = qtDownloads(pins);
  await fetchAll([...qt, ...kde, ...standards]);
  await $`rm -rf ${DOCS} ${STANDARDS_OUT} ${STAMP} && mkdir -p ${DOCS}/qt ${DOCS}/kde ${DOCS}/rust ${DOCS}/crates`;
  await lib.inOrder(qt, async (download) => {
    await unpack(download, `${DOCS}/qt`);
  });
  await lib.inOrder(kde, async (download) => {
    await unpack(download, `${DOCS}/kde`);
  });
  await checkoutSite(pins, `${DOCS}/kde/develop-kde-org`);
  await copySources(crates, standards);
  const stamp = await currentStamp();
  await write(STAMP, `${stamp.join("\n")}\n`);
};

const build = async (): Promise<void> => {
  const state = await staleness();
  if (state === "") {
    await lib.say(`reference copies are current: ${REFERENCES}`);
    return;
  }
  await lib.say(`reference copies are ${state}; building all`);
  await buildAll();
  await lib.say(`reference copies built: ${REFERENCES}`);
};

const check = async (): Promise<void> => {
  const state = await staleness();
  if (state !== "") {
    throw new lib.RefusalError(`reference copies are ${state}; run \`just reference\``);
  }
  await lib.say(`reference copies are current: ${REFERENCES}`);
};

const pin = async (): Promise<void> => {
  const count = await pinQt();
  await lib.say(`${PINS}: ${count} checksums written for Qt ${qtVersion()}`);
  const added = await pinStandards();
  await lib.say(`${STANDARDS}: ${added} new checksums written`);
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
