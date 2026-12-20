// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The documentation of the tools the repository pins, for tools/reference.ts: the books of Rust's
 * toolchain, and each [[tool-docs]] table of references/pins.toml. A tool's version is read where
 * it is pinned; the [tool-docs-pins] table holds the commit or the checksum that belongs to that
 * version, and `pin-tools` rewrites it.
 */

import * as lib from "./lib";
import { $, TOML, YAML, file, write } from "bun";
import { type Download, PINS } from "./reference-pins";
import { booksTarball, booksUrl } from "./reference-books";
import { child, hasKey, isRecord, list, objectsIn, text } from "./workflows";
import type { Checkout } from "./reference-checkout";

const REPO = import.meta.dir.replace(/\/tools$/u, "");
const MISE = `${REPO}/mise.toml`;
const WORKFLOW = `${REPO}/.github/workflows/renovate.yml`;
const RENOVATE = "renovate-image";
const RUST = "rust";
const PIN_COMMAND = "bun tools/reference.ts pin-tools";
/** The table header as a whole line, so that a comment naming it does not match. */
const HEADER = "\n[tool-docs-pins]\n";
/** The lines of the table; it ends at the first other line. */
const TABLE_END = /^(?!")/mu;
const NOT_FOUND = -1;
const START = 0;
const HEX = /^[0-9a-f]+$/u;
/** The digits of a SHA-256 checksum, and of a commit. */
const SUM_DIGITS = 64;
const COMMIT_DIGITS = 40;
/** A fourth number counts the repackagings of one release, as PyPI's clang-format has them. */
const RELEASE = /^\d+\.\d+\.\d+/u;
const IMAGE = /^ghcr\.io\/renovatebot\/renovate:(?<version>\d+\.\d+\.\d+)@\S+$/u;

/** A row of [[tool-docs]], with the version its tool is pinned at. */
export interface ToolDocs {
  readonly name: string;
  readonly version: string;
  readonly repository: string;
  readonly tag: string;
  readonly paths: readonly string[];
  readonly root: string;
  readonly into: string;
}

/** The version of a tool in the [tools] of mise.toml's text: a string, a table, or a list of them
 * whose first entry is the one every command uses. */
export const miseVersion = (toml: string, tool: string): string => {
  const entry = child(child(TOML.parse(toml), "tools", {}), tool, "");
  const [first = entry] = list(entry);
  const version = text(child(first, "version", first));
  if (version === "") {
    throw new lib.RefusalError(`${MISE}: no version of ${tool} in [tools]`);
  }
  return version;
};

/** The version of the Renovate image a workflow's text names. */
export const renovateVersion = (yaml: string): string => {
  const step = objectsIn(YAML.parse(yaml)).find((each) => hasKey(each, RENOVATE));
  const image = text(child(step, RENOVATE, ""));
  if (!IMAGE.test(image)) {
    throw new lib.RefusalError(`${WORKFLOW}: no \`${RENOVATE}\` with a version and a digest`);
  }
  return image.replace(IMAGE, "$<version>");
};

export const readToolVersion = async (tool: string): Promise<string> => {
  if (tool === RENOVATE) {
    return renovateVersion(await file(WORKFLOW).text());
  }
  return miseVersion(await file(MISE).text(), tool);
};

const fieldOf = (row: unknown, key: string): string => {
  const value = text(child(row, key, ""));
  if (value === "") {
    throw new lib.RefusalError(`${PINS}: a [[tool-docs]] table has no \`${key}\``);
  }
  return value;
};

/** A row of [[tool-docs]] read for the version its tool is pinned at. */
export const docsOf = (row: unknown, version: string): ToolDocs => {
  const [release] = RELEASE.exec(version) ?? [];
  if (typeof release !== "string") {
    throw new lib.RefusalError(`${fieldOf(row, "tool")}: ${version} is not a release's version`);
  }
  return {
    into: fieldOf(row, "into"),
    name: fieldOf(row, "name"),
    paths: list(child(row, "paths", [])).map((each) => text(each)),
    repository: fieldOf(row, "repository"),
    root: text(child(row, "root", "")),
    tag: fieldOf(row, "tag").replace("{version}", release),
    version: release,
  };
};

/** The rows of [[tool-docs]], in the table's order. */
export const toolDocs = async (): Promise<ToolDocs[]> => {
  const toml: unknown = TOML.parse(await file(PINS).text());
  const rows = list(child(toml, "tool-docs", []));
  const docs = await Promise.all(
    rows.map(async (row) => {
      const version = await readToolVersion(fieldOf(row, "tool"));
      return docsOf(row, version);
    }),
  );
  return docs;
};

const keyOf = (docs: ToolDocs): string => `${docs.name}-${docs.version}`;

/** The version of Rust whose books are copied. */
const rustVersion = async (): Promise<string> => {
  const version = await readToolVersion(RUST);
  return version;
};

/** What the copies are built for: the key of each in [tool-docs-pins]. */
export const toolKeys = async (): Promise<string[]> => {
  const [rust, docs] = await Promise.all([rustVersion(), toolDocs()]);
  return [booksTarball(rust), ...docs.map((each) => keyOf(each))];
};

const readPins = async (): Promise<Record<string, unknown>> => {
  const table = child(TOML.parse(await file(PINS).text()), "tool-docs-pins", "");
  if (!isRecord(table)) {
    throw new lib.RefusalError(`${PINS}: no table [tool-docs-pins]`);
  }
  return table;
};

const isHash = (value: string, digits: number): boolean =>
  HEX.test(value) && value.length === digits;

/** The key's pin; refuses when the table has none for the version the tool is pinned at. */
export const pinOf = (
  pins: Readonly<Record<string, unknown>>,
  key: string,
  digits: number,
): string => {
  const value = text(child(pins, key, ""));
  if (!isHash(value, digits)) {
    throw new lib.RefusalError(`${PINS}: [tool-docs-pins] lacks ${key}; run \`${PIN_COMMAND}\``);
  }
  return value;
};

/** The component that holds the toolchain's books. */
export const booksDownload = async (): Promise<Download> => {
  const [version, pins] = await Promise.all([rustVersion(), readPins()]);
  const name = booksTarball(version);
  return {
    into: "rust/books",
    name,
    sha256: pinOf(pins, name, SUM_DIGITS),
    url: booksUrl(version),
  };
};

/** A checkout for each row of [[tool-docs]], and the place of its copy. */
export const toolCheckouts = async (): Promise<(Checkout & { readonly into: string })[]> => {
  const [docs, pins] = await Promise.all([toolDocs(), readPins()]);
  return docs.map((each) => ({
    commit: pinOf(pins, keyOf(each), COMMIT_DIGITS),
    into: each.into,
    name: each.name,
    paths: each.paths,
    repository: each.repository,
    root: each.root,
  }));
};

/** The commit in what `git ls-remote` prints for a tag and for `<tag>^{}`, which an annotated tag
 * has besides: there the tag's own line names the tag object, and the other the commit. */
export const taggedCommit = (listing: string, tag: string): string => {
  const refs = new Map(
    listing
      .trim()
      .split("\n")
      .map((line): [string, string] => {
        const [hash = "", ref = ""] = line.split("\t");
        return [ref, hash];
      }),
  );
  const commit = refs.get(`refs/tags/${tag}^{}`) ?? refs.get(`refs/tags/${tag}`) ?? "";
  if (!isHash(commit, COMMIT_DIGITS)) {
    throw new lib.RefusalError(`no tag ${tag}`);
  }
  return commit;
};

const publishedCommit = async (docs: ToolDocs): Promise<string> => {
  const ref = `refs/tags/${docs.tag}`;
  const listing = await $`git ls-remote ${docs.repository} ${ref} ${`${ref}^{}`}`.quiet().text();
  return taggedCommit(listing, docs.tag);
};

const publishedSum = async (version: string): Promise<string> => {
  const response = await lib.fetchOk(`${booksUrl(version)}.sha256`);
  const body = await response.text();
  const [sum = "", name = ""] = body.trim().split(/\s+/u);
  if (!isHash(sum, SUM_DIGITS) || name !== booksTarball(version)) {
    throw new lib.RefusalError(`${booksUrl(version)}.sha256: no checksum of the tarball`);
  }
  return sum;
};

/** The text of references/pins.toml with the lines of [tool-docs-pins] replaced. */
export const withPins = (toml: string, pins: readonly (readonly [string, string])[]): string => {
  const at = toml.indexOf(HEADER);
  if (at === NOT_FOUND) {
    throw new lib.RefusalError(`${PINS}: no [tool-docs-pins] line`);
  }
  const body = at + HEADER.length;
  const rest = toml.slice(body);
  const lines = pins.map(([key, value]) => `"${key}" = "${value}"\n`);
  return `${toml.slice(START, body)}${lines.join("")}${rest.slice(rest.search(TABLE_END))}`;
};

/** A line of [tool-docs-pins]: its key, which names the tool and the version, how many digits the
 * value has, and how the value is looked up. */
export interface Wanted {
  readonly key: string;
  readonly digits: number;
  readonly lookUp: () => Promise<string>;
}

/** The value of each wanted line. One already held for that version is kept and not looked up, so
 * that a tag somebody moves is never taken up by the update of another tool. */
export const refreshedPins = async (
  held: Readonly<Record<string, unknown>>,
  wanted: readonly Wanted[],
): Promise<(readonly [string, string])[]> => {
  const pins = await Promise.all(
    wanted.map(async ({ digits, key, lookUp }): Promise<readonly [string, string]> => {
      const value = text(child(held, key, ""));
      if (isHash(value, digits)) {
        return [key, value];
      }
      return [key, await lookUp()];
    }),
  );
  return pins;
};

const wantedPins = async (): Promise<Wanted[]> => {
  const [rust, docs] = await Promise.all([rustVersion(), toolDocs()]);
  const books: Wanted = {
    digits: SUM_DIGITS,
    key: booksTarball(rust),
    lookUp: async () => {
      const sum = await publishedSum(rust);
      return sum;
    },
  };
  const commits = docs.map((each) => ({
    digits: COMMIT_DIGITS,
    key: keyOf(each),
    lookUp: async (): Promise<string> => {
      const commit = await publishedCommit(each);
      return commit;
    },
  }));
  return [books, ...commits];
};

/** Rewrites [tool-docs-pins] for the versions pinned now, and returns how many lines it has. */
export const pinTools = async (): Promise<number> => {
  const [held, wanted] = await Promise.all([readPins(), wantedPins()]);
  const pins = await refreshedPins(held, wanted);
  await write(PINS, withPins(await file(PINS).text(), pins));
  return pins.length;
};
