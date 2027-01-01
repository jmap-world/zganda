// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Builds references/ref-docs/, the documentation and source of Qt, the KDE libraries, CXX-Qt,
 * Rust's standard library and every locked crate, SQLite's documentation, the books of Rust's
 * toolchain and the documentation of the tools, at the versions the repository pins;
 * references/ref-standards/, the standards of references/standards.toml, for reading and
 * searching; and references/ref-corpus/, the Synthetic Email Corpus, for tests.
 * Downloads stay in build/. Commands: `build` (the default) fetches and verifies every download
 * first, then rebuilds the directory whole and stamps it; `check` exits 1 when the stamp does not
 * match the pins; `pin` writes the checksums of Qt's and the KDE libraries' sources, and their
 * versions first on a machine with a zganda-platform variant, the path and checksum of SQLite's
 * documentation for the SQLite in mise.toml, the corpus's checksum for its release, the checksum
 * of each standard that has none, and what `pin-tools` writes: the commit or the checksum of each
 * tool's documentation whose version has moved. `pin-tools` is a command of its own because the
 * tools move often, and the rest of `pin` needs SQLite's shell to be at the current release.
 */

import * as lib from "./lib";
import { $, Glob, file, write } from "bun";
import { type Checkout, copyCheckout } from "./reference-checkout";
import { type Crate, cxxQtCheckout, lockedCrates } from "./reference-crates";
import {
  type Download,
  PINS,
  type ReferencePins,
  qtDownloads,
  readReferencePins,
} from "./reference-pins";
import { PINS as KDE_PINS, fileName, readPins, urlOf } from "./reference-kde";
import { STANDARDS, copyStandards, pinStandards, standardDownloads } from "./reference-standards";
import { booksDownload, pinTools, toolCheckouts, toolKeys } from "./reference-tools";
import { corpusDownload, pinCorpus, unpackCorpus } from "./reference-corpus";
import { missing, rebuild } from "./reference-copies";
import { pinSqlite, sqliteDownload, sqliteVersion, unzipSqlite } from "./reference-sqlite";
import { argv } from "node:process";
import { fetchAll } from "./reference-fetch";
import { pinVariant } from "./reference-variant";
import { unpackBooks } from "./reference-books";

const REPO = import.meta.dir.replace(/\/tools$/u, "");
const REFERENCES = `${REPO}/references`;
const DOCS = `${REFERENCES}/ref-docs`;
const STANDARDS_OUT = `${REFERENCES}/ref-standards`;
const CORPUS = `${REFERENCES}/ref-corpus`;
const DOWNLOADS = `${REPO}/build/reference-downloads`;
const STAMP = `${REFERENCES}/STAMP`;
const NONE = 0;
const COMMAND_ARGUMENT = 2;
/** KDE's developer site, as its table in the pin file and its directory are named. */
const SITE = "develop-kde-org";
/** Icons only: no documentation, and the largest tarball of the KDE pin table. */
const KDE_LEFT_OUT = new Set(["breeze-icons"]);
/** Bundled third-party code, test suites and translation catalogues: most of the bytes, and none
 * of the documentation. */
const EXCLUDED = ["--exclude=*/src/3rdparty", "--exclude=*/tests", "--exclude=*/po"];

/** The KDE packages with documentation, each unpacked into a directory of its bare name. */
const kdeDownloads = async (): Promise<Download[]> => {
  const packages = await readPins();
  return packages
    .filter((pkg) => !KDE_LEFT_OUT.has(pkg.name))
    .map((pkg) => ({ into: pkg.name, name: fileName(pkg), sha256: pkg.sha256, url: urlOf(pkg) }));
};

const rustLibrary = async (): Promise<string> => {
  const output = await $`rustc --print sysroot`.quiet().text();
  const library = `${lib.firstLine(output)}/lib/rustlib/src/rust/library`;
  if (!(await file(`${library}/Cargo.toml`).exists())) {
    throw new lib.RefusalError(`${library}: missing; the rust-src component is not installed`);
  }
  return library;
};

/** A checksum of each script that builds the copies, as `<name> <checksum>`. */
const scriptSums = async (): Promise<string[]> => {
  const names = await Array.fromAsync(new Glob("reference*.ts").scan(import.meta.dir));
  const scripts = names.filter((name) => !name.endsWith(".test.ts")).toSorted();
  const sums = await Promise.all(
    scripts.map(async (name) => {
      const sum = await lib.sha256Of(`${import.meta.dir}/${name}`);
      return `${name} ${sum}`;
    }),
  );
  return sums;
};

/** The stamp's lines, from these scripts, the pins and the host as they are now. */
const currentStamp = async (): Promise<string[]> => {
  const [scripts, qt, pins, standards, kde, lock, rustc, library, uname, tools] = await Promise.all(
    [
      scriptSums(),
      readReferencePins(),
      lib.sha256Of(PINS),
      lib.sha256Of(STANDARDS),
      lib.sha256Of(KDE_PINS),
      lib.sha256Of(`${REPO}/Cargo.lock`),
      lib.versionOf("rustc"),
      rustLibrary(),
      $`uname -sm`.quiet().text(),
      toolKeys(),
    ],
  );
  return [
    `qt-version=${qt.version}`,
    `sqlite-version=${sqliteVersion()}`,
    ...tools.map((key) => `tool-docs=${key}`),
    ...scripts.map((each) => `script=${each}`),
    `reference-pins=${pins}`,
    `standards=${standards}`,
    `kde-pins=${kde}`,
    `cargo-lock=${lock}`,
    `rustc=${rustc}`,
    `rust-library=${library}`,
    `platform=${lib.firstLine(uname)}`,
  ];
};

/** What a build leaves, as paths under references/. */
const expectedPaths = async (): Promise<string[]> => {
  const checkouts = await toolCheckouts();
  const docs = ["qt", `kde/${SITE}`, "cxx-qt", "rust/library", "rust/books", "crates", "sqlite"];
  return [
    STAMP,
    ...[...docs, ...checkouts.map((each) => each.into)].map((each) => `${DOCS}/${each}`),
    `${STANDARDS_OUT}/rfc`,
    CORPUS,
  ].map((each) => each.slice(`${REFERENCES}/`.length));
};

/** The empty string when the stamp matches now; otherwise what is missing or differs. */
const staleness = async (): Promise<string> => {
  const absent = await missing(REFERENCES, await expectedPaths());
  if (absent.length !== NONE) {
    return `missing (${absent.join(", ")})`;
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

/** Copies a directory into `into`, without what EXCLUDED names, as files: links are followed. */
const copyTree = async (from: string, into: string): Promise<void> => {
  await $`mkdir -p ${into}`;
  await $`tar -chf - -C ${from} ${EXCLUDED} . | tar -xf - -C ${into}`;
};

/** Copies Rust's standard library, CXX-Qt's checkout, each locked crate's source and the
 * standards. */
const copySources = async (sources: {
  readonly cxxQt: string;
  readonly library: string;
  readonly crates: readonly Crate[];
  readonly standards: readonly Download[];
}): Promise<void> => {
  const { crates, cxxQt, library, standards } = sources;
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

/** KDE's site and each tool's documentation, with the place of each copy under ref-docs/. */
const allCheckouts = async (
  pins: ReferencePins,
): Promise<(Checkout & { readonly into: string })[]> => {
  const { commit, paths, repository } = pins.site;
  const site = { commit, into: `kde/${SITE}`, name: SITE, paths, repository, root: "" };
  return [site, ...(await toolCheckouts())];
};

/** Unpacks Qt's and the KDE libraries' tarballs, SQLite's zip, the corpus and the books of Rust's
 * toolchain. */
const unpackAll = async (downloads: {
  readonly qt: readonly Download[];
  readonly kde: readonly Download[];
  readonly sqlite: Download;
  readonly corpus: Download;
  readonly books: Download;
}): Promise<void> => {
  await lib.inOrder(downloads.qt, async (download) => {
    await unpack(download, `${DOCS}/qt`);
  });
  await lib.inOrder(downloads.kde, async (download) => {
    await unpack(download, `${DOCS}/kde`);
  });
  await unzipSqlite(downloads.sqlite, DOWNLOADS, DOCS);
  await unpackCorpus(downloads.corpus, DOWNLOADS, CORPUS);
  await unpackBooks(downloads.books, DOWNLOADS, `${DOCS}/${downloads.books.into}`);
};

const buildAll = async (): Promise<void> => {
  const [pins, kde, standards, crates, sqlite, corpus, books] = await Promise.all([
    readReferencePins(),
    kdeDownloads(),
    standardDownloads(),
    lockedCrates(),
    sqliteDownload(),
    corpusDownload(),
    booksDownload(),
  ]);
  const qt = qtDownloads(pins);
  const [checkouts, cxxQt, library] = await Promise.all([
    allCheckouts(pins),
    cxxQtCheckout(crates),
    rustLibrary(),
  ]);
  await rebuild({
    checkouts,
    downloads: DOWNLOADS,
    fetch: async () => {
      await fetchAll([...qt, sqlite, corpus, books, ...kde, ...standards], DOWNLOADS);
    },
    fill: async () => {
      await $`mkdir -p ${DOCS}/qt ${DOCS}/kde ${DOCS}/rust ${DOCS}/crates`;
      await unpackAll({ books, corpus, kde, qt, sqlite });
      await lib.inOrder(checkouts, async (checkout) => {
        await copyCheckout(checkout, DOWNLOADS, `${DOCS}/${checkout.into}`);
      });
      await copySources({ crates, cxxQt, library, standards });
    },
    outputs: [DOCS, STANDARDS_OUT, CORPUS, STAMP],
  });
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

const pinToolDocs = async (): Promise<void> => {
  await lib.say(`${PINS}: ${await pinTools()} pins written for the tools' documentation`);
};

const pin = async (): Promise<void> => {
  await pinVariant();
  await pinSqlite();
  await lib.say(`${PINS}: SQLite's documentation pinned for SQLite ${sqliteVersion()}`);
  await lib.say(`${PINS}: the corpus's checksum written for ${await pinCorpus()}`);
  const added = await pinStandards();
  await lib.say(`${STANDARDS}: ${added} new checksums written`);
  await pinToolDocs();
};

const COMMANDS = new Map([
  ["build", build],
  ["check", check],
  ["pin", pin],
  ["pin-tools", pinToolDocs],
]);

await lib.runMain(async () => {
  const command = argv.at(COMMAND_ARGUMENT) ?? "build";
  const main = COMMANDS.get(command);
  if (typeof main !== "function") {
    throw new lib.RefusalError(`unknown command "${command}"; use build, check, pin or pin-tools`);
  }
  await main();
});
