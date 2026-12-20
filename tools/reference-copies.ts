// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * What tools/reference.ts does to the copies as a whole: says which are missing, and replaces
 * them. Nothing of the old copies is deleted until everything the new ones need is fetched and
 * verified, so a failure of the network, or a project that moved its documents, leaves them as
 * they were.
 */

import * as lib from "./lib";
import { type Checkout, fetchCheckout } from "./reference-checkout";
import { $ } from "bun";

const NONE = 0;

/** A rebuild: what it fetches, what it replaces and how it fills that again. */
export interface Rebuild {
  /** Fetches and verifies everything but the checkouts. */
  readonly fetch: () => Promise<void>;
  readonly checkouts: readonly Checkout[];
  /** Where the checkouts are kept. */
  readonly downloads: string;
  /** The old copies, which are deleted. */
  readonly outputs: readonly string[];
  readonly fill: () => Promise<void>;
}

export const rebuild = async (job: Rebuild): Promise<void> => {
  await job.fetch();
  await lib.inOrder(job.checkouts, async (checkout) => {
    await fetchCheckout(checkout, job.downloads);
  });
  await $`rm -rf ${job.outputs}`;
  await job.fill();
};

/** Those of `paths`, which are relative to `root`, that are not there. */
export const missing = async (root: string, paths: readonly string[]): Promise<string[]> => {
  const found = await Promise.all(
    paths.map(async (each) => {
      const test = await $`test -e ${root}/${each}`.nothrow().quiet();
      return test.exitCode === NONE;
    }),
  );
  return paths.filter((_each, index) => found[index] !== true);
};
