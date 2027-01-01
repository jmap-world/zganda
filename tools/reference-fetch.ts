// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Fetches the tarballs and documents tools/reference.ts builds the copies from, each verified
 * against its pinned checksum. One already there that matches is not fetched again.
 */

import * as lib from "./lib";
import { $, file, write } from "bun";
import type { Download as Unpacked } from "./reference-pins";

/** A file to fetch and the checksum it must have; where it is unpacked matters to others. */
type Download = Omit<Unpacked, "into">;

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

const fetchVerified = async (download: Download, downloads: string): Promise<void> => {
  const tarball = `${downloads}/${download.name}`;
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

/** Fetches and verifies every download into the directory. */
export const fetchAll = async (wanted: readonly Download[], downloads: string): Promise<void> => {
  await $`mkdir -p ${downloads}`;
  await lib.inOrder(wanted, async (download) => {
    await fetchVerified(download, downloads);
  });
};
