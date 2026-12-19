// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * SQLite's documentation, for tools/reference.ts, at the version of SQLite's shell in mise.toml.
 * The zip's path holds its release year, which the version does not give, so the path is read
 * from sqlite.org's download page when pinned and kept in the [sqlite-doc] table of
 * references/pins.toml with the zip's checksum.
 */

import * as lib from "./lib";
import { $, CryptoHasher, TOML, file, write } from "bun";
import { type Download, PINS } from "./reference-pins";

const REPO = import.meta.dir.replace(/\/tools$/u, "");
const MISE = `${REPO}/mise.toml`;
const SHELL = "conda:sqlite";
const SITE = "https://sqlite.org";
const SHA256 = /^[0-9a-f]{64}$/u;
/** The table header as a whole line, so that a comment naming it does not match. */
const HEADER = "\n[sqlite-doc]\n";
/** The lines of the table that `pin` writes; the table ends at the first other line. */
const TABLE_END = /^(?!path |sha256 )/mu;
const NOT_FOUND = -1;
const START = 0;
/** SQLite's number for a version, as its file names write it: 3.55.0 is 3550000. */
const MAJOR = 1_000_000;
const MINOR = 10_000;
const PATCH = 100;
const MISSING = 0;

const tableOf = (value: unknown, where: string): Map<string, unknown> => {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new lib.RefusalError(`${where}: not a table`);
  }
  return new Map<string, unknown>(Object.entries(value));
};

const textOf = (value: unknown, where: string): string => {
  if (typeof value !== "string") {
    throw new lib.RefusalError(`${where}: not a string`);
  }
  return value;
};

/** The version of SQLite's shell in mise.toml's [tools], written as a string or as a table. */
const readVersion = async (): Promise<string> => {
  const tools = tableOf(TOML.parse(await file(MISE).text()), MISE).get("tools");
  const entry: unknown = tableOf(tools, `${MISE} [tools]`).get(SHELL);
  if (typeof entry === "string") {
    return entry;
  }
  return textOf(tableOf(entry, `${MISE} ${SHELL}`).get("version"), `${MISE} ${SHELL}.version`);
};

const VERSION = await readVersion();

export const sqliteVersion = (): string => VERSION;

/** The documentation zip's name for the version in mise.toml. */
const zipName = (): string => {
  const [major = MISSING, minor = MISSING, patch = MISSING] = VERSION.split(".").map(Number);
  return `sqlite-doc-${major * MAJOR + minor * MINOR + patch * PATCH}.zip`;
};

/** The zip to fetch; refuses when the table is pinned for another version than mise.toml's. */
export const sqliteDownload = async (): Promise<Download> => {
  const top = tableOf(TOML.parse(await file(PINS).text()), PINS);
  const table = tableOf(top.get("sqlite-doc"), `${PINS} [sqlite-doc]`);
  const path = textOf(table.get("path"), `${PINS} sqlite-doc.path`);
  const sha256 = textOf(table.get("sha256"), `${PINS} sqlite-doc.sha256`);
  if (!path.endsWith(`/${zipName()}`) || !SHA256.test(sha256)) {
    throw new lib.RefusalError(
      `${PINS}: [sqlite-doc] is not pinned for SQLite ${VERSION}; run \`bun tools/reference.ts pin\``,
    );
  }
  return { into: "sqlite", name: zipName(), sha256, url: `${SITE}/${path}` };
};

/** Unpacks the zip from `downloads` into `<into>/sqlite`. */
export const unzipSqlite = async (
  download: Download,
  downloads: string,
  into: string,
): Promise<void> => {
  await lib.say(`== ${download.into}`);
  await $`unzip -q ${downloads}/${download.name} -d ${into}`;
  await $`mv ${into}/${download.name.replace(/\.zip$/u, "")} ${into}/${download.into}`;
};

/**
 * The zip's path and its SHA3-256 from sqlite.org's download page, whose machine-readable lines
 * read `PRODUCT,<version>,<path>,<size>,<sha3-256>`. The page lists the current release only, so
 * a version is pinned while it is current.
 */
const published = async (): Promise<readonly [path: string, sha3: string]> => {
  const response = await lib.fetchOk(`${SITE}/download.html`);
  const page = await response.text();
  for (const line of page.split("\n")) {
    const [product, version, path = "", , sha3 = ""] = line.trim().split(",");
    if (product === "PRODUCT" && version === VERSION && path.endsWith(`/${zipName()}`)) {
      return [path, sha3];
    }
  }
  throw new lib.RefusalError(
    `${SITE}/download.html: no ${zipName()}; SQLite ${VERSION} is not the current release`,
  );
};

/** The zip's SHA-256, once its SHA3-256 matches the one sqlite.org publishes. */
const verifiedSum = async (path: string, sha3: string): Promise<string> => {
  const response = await lib.fetchOk(`${SITE}/${path}`);
  const bytes = await response.bytes();
  const found = new CryptoHasher("sha3-256").update(bytes).digest("hex");
  if (found !== sha3) {
    throw new lib.RefusalError(`${path}: SHA3-256 ${found}, but sqlite.org publishes ${sha3}`);
  }
  return new CryptoHasher("sha256").update(bytes).digest("hex");
};

/** Rewrites the [sqlite-doc] table of references/pins.toml for the version in mise.toml. */
export const pinSqlite = async (): Promise<void> => {
  const [path, sha3] = await published();
  const sha256 = await verifiedSum(path, sha3);
  const toml = await file(PINS).text();
  const at = toml.indexOf(HEADER);
  if (at === NOT_FOUND) {
    throw new lib.RefusalError(`${PINS}: no [sqlite-doc] line`);
  }
  const rest = toml.slice(at + HEADER.length);
  const table = `${HEADER}path = "${path}"\nsha256 = "${sha256}"\n`;
  await write(PINS, `${toml.slice(START, at)}${table}${rest.slice(rest.search(TABLE_END))}`);
};
