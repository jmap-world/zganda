// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Copies some paths of a git repository at a pinned commit, for tools/reference.ts. git checks
 * every object it receives against its hash, so the commit is the only checksum needed. The
 * checkout is kept beside the other downloads, and the next build fetches only what it lacks.
 */

import * as lib from "./lib";
import { $ } from "bun";

const NONE = 0;
/** What a search of the text cannot use: images, fonts, and the style and scripts of a site. */
const LEFT_OUT = [
  "png",
  "svg",
  "webp",
  "avif",
  "jpg",
  "jpeg",
  "gif",
  "ico",
  "graffle",
  "woff",
  "woff2",
  "ttf",
  "css",
  "js",
].map((extension) => `!*.${extension}`);

/** Which paths of a repository to copy, at which commit. Without a `root` the copy has the
 * repository's own paths; with one, the paths below that directory. */
export interface Checkout {
  readonly name: string;
  readonly repository: string;
  readonly commit: string;
  readonly paths: readonly string[];
  readonly root: string;
}

/** Whether the directory is a checkout of the commit: an interrupted one has no HEAD yet. */
const holds = async (clone: string, commit: string): Promise<boolean> => {
  const head = await $`git -C ${clone} rev-parse -q --verify HEAD`.nothrow().quiet();
  return head.exitCode === NONE && lib.firstLine(head.text()) === commit;
};

const fetchCommit = async (checkout: Checkout, clone: string): Promise<void> => {
  const { commit, repository } = checkout;
  await lib.say(`fetching ${repository} ${commit}`);
  await $`rm -rf ${clone} && mkdir -p ${clone}`;
  // The server's objects are SHA-1; a repository made under a SHA-256 default cannot fetch them.
  await $`git init -q --object-format=sha1 ${clone} && git -C ${clone} remote add origin ${repository}`;
  await $`git -C ${clone} fetch -q --depth 1 --filter=blob:none origin ${commit}`;
};

/** Refuses a path that matches no file of the commit, as when a project moves its documents. */
const refuseUnmatched = async (checkout: Checkout, clone: string): Promise<void> => {
  const found = await $`git -C ${clone} ls-files --error-unmatch -- ${checkout.paths}`
    .nothrow()
    .quiet();
  if (found.exitCode !== NONE) {
    throw new lib.RefusalError(`${checkout.name}: ${found.stderr.toString().trim()}`);
  }
};

const cloneOf = (checkout: Checkout, downloads: string): string =>
  `${downloads}/${checkout.name}-${checkout.commit}`;

/** Puts the checkout's paths at its commit into a shallow, sparse clone under `downloads`, which is
 * fetched when it is not there. */
export const fetchCheckout = async (checkout: Checkout, downloads: string): Promise<void> => {
  const { commit, paths } = checkout;
  const clone = cloneOf(checkout, downloads);
  if (!(await holds(clone, commit))) {
    await fetchCommit(checkout, clone);
  }
  const patterns = [...paths.map((each) => `/${each}`), ...LEFT_OUT];
  await $`git -C ${clone} sparse-checkout set --no-cone ${patterns}`;
  await $`git -C ${clone} checkout -q --force --detach ${commit}`;
  await refuseUnmatched(checkout, clone);
};

/** Copies the checkout's paths into `into`, from the clone `fetchCheckout` left. */
export const copyCheckout = async (
  checkout: Checkout,
  downloads: string,
  into: string,
): Promise<void> => {
  const clone = cloneOf(checkout, downloads);
  await lib.say(`== ${checkout.name}`);
  await $`mkdir -p ${into}`;
  await $`tar -cf - -C ${clone}/${checkout.root} --exclude=./.git . | tar -xf - -C ${into}`;
};
