// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The table references/standards.toml, for tools/reference.ts: the RFCs by area and the Unicode
 * reports by revision, each with its checksum. Addresses are derived, never stored.
 */

import * as lib from "./lib";
import { $, CryptoHasher, TOML, file, write } from "bun";
import type { Download } from "./reference-pins";

export const STANDARDS = `${import.meta.dir.replace(/\/tools$/u, "")}/references/standards.toml`;
/** The table header as a whole line, so that a comment naming it does not match. */
const SUMS_HEADER = "\n[sha256]\n";
const NOT_FOUND = -1;
const START = 0;
const REPORT = /^tr\d+-\d+$/u;

/** A document to fetch, and the directory under references/ref-standards/ it is copied to. */
interface Document {
  readonly name: string;
  readonly url: string;
  readonly into: string;
}

interface Table {
  readonly documents: readonly Document[];
  readonly sums: Readonly<Record<string, string>>;
}

const tableOf = (value: unknown, key: string): Map<string, unknown> => {
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    throw new lib.RefusalError(`${STANDARDS}: no table [${key}]`);
  }
  return new Map<string, unknown>(Object.entries(value));
};

const rfcsOf = (value: unknown): Document[] =>
  [...tableOf(value, "rfc")].flatMap((entry: readonly [string, unknown]) => {
    const [area, numbers] = entry;
    if (!Array.isArray(numbers) || !numbers.every((each) => Number.isInteger(each))) {
      throw new lib.RefusalError(`${STANDARDS}: \`${area}\` is not a list of RFC numbers`);
    }
    return numbers.map((each: unknown) => ({
      into: `rfc/${area}`,
      name: `rfc${String(each)}.txt`,
      url: `https://www.rfc-editor.org/rfc/rfc${String(each)}.txt`,
    }));
  });

const reportOf = (report: unknown): Document => {
  if (typeof report !== "string" || !REPORT.test(report)) {
    throw new lib.RefusalError(`${STANDARDS}: report "${String(report)}" is not tr<n>-<revision>`);
  }
  const [directory = ""] = report.split("-");
  const name = `${report}.html`;
  return { into: "unicode", name, url: `https://www.unicode.org/reports/${directory}/${name}` };
};

const readTable = async (): Promise<Table> => {
  const toml = await file(STANDARDS).text();
  const top = tableOf(TOML.parse(toml), "");
  const reports: unknown = tableOf(top.get("unicode"), "unicode").get("reports");
  if (!Array.isArray(reports)) {
    throw new lib.RefusalError(`${STANDARDS}: no list \`reports\` in [unicode]`);
  }
  const sums: Record<string, string> = {};
  for (const [name, sum] of tableOf(top.get("sha256"), "sha256")) {
    sums[name] = String(sum);
  }
  return {
    documents: [...rfcsOf(top.get("rfc")), ...reports.map((report: unknown) => reportOf(report))],
    sums,
  };
};

/** Every document of the table with its checksum; refuses one the table has no checksum for. */
export const standardDownloads = async (): Promise<Download[]> => {
  const table = await readTable();
  return table.documents.map((document) => {
    const sha256 = table.sums[document.name];
    if (typeof sha256 !== "string") {
      throw new lib.RefusalError(
        `${STANDARDS}: no checksum for ${document.name}; run \`bun tools/reference.ts pin\``,
      );
    }
    return { into: document.into, name: document.name, sha256, url: document.url };
  });
};

/** Copies each standard from the directory of downloads into its own directory under `into`. */
export const copyStandards = async (
  standards: readonly Download[],
  downloads: string,
  into: string,
): Promise<void> => {
  await lib.say("== standards");
  await lib.inOrder(standards, async (standard) => {
    await $`mkdir -p ${into}/${standard.into}`;
    await $`cp ${downloads}/${standard.name} ${into}/${standard.into}/`;
  });
};

const fetchedSum = async (url: string): Promise<string> => {
  const response = await lib.fetchOk(url);
  const bytes = await response.bytes();
  return new CryptoHasher("sha256").update(bytes).digest("hex");
};

/** The checksums of the documents named, fetched now. */
const fetchSums = async (documents: readonly Document[]): Promise<Record<string, string>> => {
  const sums: Record<string, string> = {};
  await lib.inOrder(documents, async (document) => {
    await lib.say(`fetching ${document.url}`);
    sums[document.name] = await fetchedSum(document.url);
  });
  return sums;
};

/** Rewrites everything below the [sha256] line with the checksums given, sorted by name. */
const writeSums = async (sums: Readonly<Record<string, string>>): Promise<void> => {
  const lines = Object.keys(sums)
    .toSorted()
    .map((name) => `"${name}" = "${sums[name] ?? ""}"`);
  const toml = await file(STANDARDS).text();
  const at = toml.indexOf(SUMS_HEADER);
  if (at === NOT_FOUND) {
    throw new lib.RefusalError(`${STANDARDS}: no [sha256] line`);
  }
  await write(STANDARDS, `${toml.slice(START, at)}${SUMS_HEADER}${lines.join("\n")}\n`);
};

/**
 * Writes the checksum of every document that has none, as fetched now, and keeps every other
 * checksum as it is: a published RFC or report revision never changes. Returns how many it wrote.
 */
export const pinStandards = async (): Promise<number> => {
  const table = await readTable();
  const missing = table.documents.filter((document) => !(document.name in table.sums));
  const fetched = await fetchSums(missing);
  const sums: Record<string, string> = {};
  for (const document of table.documents) {
    sums[document.name] = fetched[document.name] ?? table.sums[document.name] ?? "";
  }
  await writeSums(sums);
  return missing.length;
};
