// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The pin of the library tools/sdk-library.ts builds inside the SDK, and the stamp that says
 * which library, patch and SDK a build of it came from.
 */

import * as lib from "./lib";
import { child, isRecord } from "./workflows";
import { text } from "./sdk-pins";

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
  const commit = matching(text(table, "commit", where), GIT_COMMIT, `${where}: \`commit\``);
  const url = text(table, "url", where);
  if (!url.includes(COMMIT_PLACE)) {
    throw new lib.RefusalError(`${where}: \`url\` does not hold ${COMMIT_PLACE}`);
  }
  return {
    commit,
    sha256: matching(text(table, "sha256", where), SHA256, `${where}: \`sha256\``),
    url: url.replaceAll(COMMIT_PLACE, commit),
  };
};

/** What a build is compared with. */
export interface Wanted {
  readonly pin: LibraryPin;
  /** The SHA-256 of the patch the source is built with. */
  readonly patchHash: string;
  /** The commit of the pinned SDK of this processor. */
  readonly sdkCommit: string;
}

/** The stamp of a build of the library: its commit, its patch and the SDK that built it. */
export const libraryStamp = (wanted: Wanted): string =>
  `library ${wanted.pin.commit}\npatch ${wanted.patchHash}\nsdk ${wanted.sdkCommit}\n`;

/** A stamp's lines on one line, for a message. */
const inline = (stamp: string): string => stamp.trim().split(LINE_BREAK).join(", ");

/**
 * What is wrong with the built library, or the empty string when its stamp, false when there is
 * none, says it is the pinned library built with its patch and the pinned SDK.
 */
export const libraryProblem = (stamp: string | false, wanted: Wanted): string => {
  const remedy = "run `just platform` outside the SDK";
  if (stamp === false) {
    return `the action library is not built; ${remedy}`;
  }
  const expected = libraryStamp(wanted);
  if (stamp !== expected) {
    return `the action library is stale: it holds ${inline(stamp)}, not ${inline(expected)}; ${remedy}`;
  }
  return "";
};
