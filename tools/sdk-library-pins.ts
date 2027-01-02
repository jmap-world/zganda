// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The pin of the library tools/sdk-library.ts builds inside the SDK, and the stamp that says
 * which library and SDK a build of it came from.
 */

import * as lib from "./lib";
import { child, isRecord } from "./workflows";

/** A git commit and a SHA-256, in lower-case hexadecimal. */
const GIT_COMMIT = /^[0-9a-f]{40}$/u;
const SHA256 = /^[0-9a-f]{64}$/u;
/** Where the commit goes in the address of the source archive. */
const COMMIT_PLACE = "{commit}";
const LINE_BREAK = /\r?\n/u;

/** The `[app-components]` table of platform.toml: the library built inside the SDK. */
export interface LibraryPin {
  /** The address of the source archive of `commit`. */
  readonly url: string;
  readonly commit: string;
  /** The SHA-256 of that archive. */
  readonly sha256: string;
}

/** The string under `key` of the table, or a refusal naming the key. */
const valueOf = (table: unknown, key: string, where: string): string => {
  const value = child(table, key, false);
  if (typeof value !== "string" || value === "") {
    throw new lib.RefusalError(`${where}: \`${key}\` is not a string`);
  }
  return value;
};

/** `value`, or a refusal naming it as `what` when it does not match `shape`. */
const matching = (value: string, shape: Readonly<RegExp>, what: string): string => {
  if (!shape.test(value)) {
    throw new lib.RefusalError(`${what} is not of the form ${shape.source}`);
  }
  return value;
};

/** The `[app-components]` table of a parsed platform.toml, refused unless it is whole. */
export const parseLibraryPin = (parsed: unknown, file: string): LibraryPin => {
  const table = child(parsed, "app-components", false);
  const where = `${file}: [app-components]`;
  if (!isRecord(table)) {
    throw new lib.RefusalError(`${where}: no table`);
  }
  const commit = matching(valueOf(table, "commit", where), GIT_COMMIT, `${where}: \`commit\``);
  const url = valueOf(table, "url", where);
  if (!url.includes(COMMIT_PLACE)) {
    throw new lib.RefusalError(`${where}: \`url\` does not hold ${COMMIT_PLACE}`);
  }
  return {
    commit,
    sha256: matching(valueOf(table, "sha256", where), SHA256, `${where}: \`sha256\``),
    url: url.replaceAll(COMMIT_PLACE, commit),
  };
};

/** The stamp of a build of the library: its commit and that of the SDK that built it. */
export const libraryStamp = (pin: Readonly<LibraryPin>, sdkCommit: string): string =>
  `library ${pin.commit}\nsdk ${sdkCommit}\n`;

/** What a build is compared with: the pinned library, and the pinned SDK of this processor. */
export interface Wanted {
  readonly pin: LibraryPin;
  readonly sdkCommit: string;
}

/**
 * What is wrong with the built library, or the empty string when its stamp, false when there is
 * none, says it is the pinned library built with the pinned SDK.
 */
export const libraryProblem = (stamp: string | false, wanted: Wanted): string => {
  const remedy = "run `just platform` outside the SDK";
  if (stamp === false) {
    return `the action library is not built; ${remedy}`;
  }
  if (stamp !== libraryStamp(wanted.pin, wanted.sdkCommit)) {
    const held = stamp.trim().split(LINE_BREAK).join(", ");
    return `the action library is stale: it holds ${held}, not the pinned library ${wanted.pin.commit} built with the SDK ${wanted.sdkCommit}; ${remedy}`;
  }
  return "";
};
