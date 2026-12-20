// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The Synthetic Email Corpus, for tools/reference.ts: generated messages, mutated variants and,
 * for each message, the parse three parsers agreed on. The [synthetic-email-corpus] table of
 * references/pins.toml holds the release and its archive's checksum; `pin` takes the checksum
 * GitHub records for the release's asset.
 */

import * as lib from "./lib";
import { $, TOML, file, write } from "bun";
import { type Download, PINS } from "./reference-pins";

const REPOSITORY = "postalsys/synthetic-email-corpus";
const INTO = "synthetic-email-corpus";
const SHA256 = /^[0-9a-f]{64}$/u;
const DIGEST_PREFIX = "sha256:";
/** The table header as a whole line, so that a comment naming it does not match. */
const HEADER = "\n[synthetic-email-corpus]\n";
const SUM_LINE = /^sha256 = "[^"]*"$/mu;
/** The resource files macOS adds, as one argument: Bun's shell would expand the pattern if it
 * were written out. */
const NO_RESOURCE_FILES = "--exclude=._*";
const NOT_FOUND = -1;
const START = 0;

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

/** The release tag and the archive's checksum the table pins. */
const readPin = async (): Promise<readonly [version: string, sha256: string]> => {
  const top = tableOf(TOML.parse(await file(PINS).text()), PINS);
  const table = tableOf(top.get("synthetic-email-corpus"), `${PINS} [synthetic-email-corpus]`);
  const version = textOf(table.get("version"), `${PINS} synthetic-email-corpus.version`);
  return [version, textOf(table.get("sha256"), `${PINS} synthetic-email-corpus.sha256`)];
};

const archiveOf = (version: string): string => `${INTO}-${version}.tar.gz`;

/** The release archive; refuses when its checksum has not been pinned. */
export const corpusDownload = async (): Promise<Download> => {
  const [version, sha256] = await readPin();
  if (!SHA256.test(sha256)) {
    throw new lib.RefusalError(
      `${PINS}: no checksum for ${archiveOf(version)}; run \`bun tools/reference.ts pin\``,
    );
  }
  const url = `https://github.com/${REPOSITORY}/releases/download/${version}/${archiveOf(version)}`;
  return { into: INTO, name: archiveOf(version), sha256, url };
};

/**
 * Unpacks the archive from `downloads` into `<into>/synthetic-email-corpus`. The archive was made
 * on macOS and holds a `._` resource file beside each file, and extended headers that GNU tar
 * warns about; the resource files are left out and the warnings kept off the output.
 */
export const unpackCorpus = async (
  download: Download,
  downloads: string,
  into: string,
): Promise<void> => {
  const [version] = await readPin();
  await lib.say(`== ${download.into}`);
  await $`mkdir -p ${into}`;
  await $`tar -xzf ${downloads}/${download.name} -C ${into} ${NO_RESOURCE_FILES}`.quiet();
  await $`mv ${into}/${version} ${into}/${download.into}`;
};

/** The assets of the release, as GitHub's API lists them. */
const assetsOf = async (version: string): Promise<unknown[]> => {
  const response = await lib.fetchOk(
    `https://api.github.com/repos/${REPOSITORY}/releases/tags/${version}`,
  );
  const assets: unknown = tableOf(await response.json(), `${REPOSITORY} ${version}`).get("assets");
  if (!Array.isArray(assets)) {
    throw new lib.RefusalError(`${REPOSITORY} ${version}: the release lists no assets`);
  }
  const list: unknown[] = assets;
  return list;
};

/** The SHA-256 GitHub records for the release's archive. */
const publishedSum = async (version: string): Promise<string> => {
  const name = archiveOf(version);
  const assets = await assetsOf(version);
  const asset: unknown = assets.find(
    (each: unknown) => tableOf(each, "asset").get("name") === name,
  );
  const digest = textOf(tableOf(asset, name).get("digest"), `${name} digest`);
  const sum = digest.slice(DIGEST_PREFIX.length);
  if (!digest.startsWith(DIGEST_PREFIX) || !SHA256.test(sum)) {
    throw new lib.RefusalError(`${name}: GitHub records no SHA-256, but ${digest}`);
  }
  return sum;
};

/** Rewrites the table's checksum for the release it names. */
export const pinCorpus = async (): Promise<string> => {
  const [version] = await readPin();
  const sum = await publishedSum(version);
  const toml = await file(PINS).text();
  const at = toml.indexOf(HEADER);
  if (at === NOT_FOUND) {
    throw new lib.RefusalError(`${PINS}: no [synthetic-email-corpus] line`);
  }
  const rest = toml.slice(at).replace(SUM_LINE, `sha256 = "${sum}"`);
  await write(PINS, `${toml.slice(START, at)}${rest}`);
  return version;
};
