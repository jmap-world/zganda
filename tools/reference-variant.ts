// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Qt's and the KDE libraries' part of `pin` in tools/reference.ts: their versions, on a machine
 * with a zganda-platform variant, and the checksums of their sources.
 */

import * as lib from "./lib";
import { PINS as KDE_PINS, pinKde } from "./reference-kde";
import { PINS, pinQt, pinQtVersion, readReferencePins } from "./reference-pins";
import { $ } from "bun";

/** Writes the variant's Qt version, and returns it; without a variant, the one already written. */
const qtVersion = async (prefix: string): Promise<string> => {
  if (prefix === "") {
    await lib.say(
      "Qt's and KDE's versions are left as written: this machine has no zganda-platform variant",
    );
    const { version } = await readReferencePins();
    return version;
  }
  const qmake = lib.setting("QMAKE");
  const version = lib.firstLine(await $`${qmake} -query QT_VERSION`.quiet().text());
  await pinQtVersion(version);
  return version;
};

export const pinVariant = async (): Promise<void> => {
  const prefix = lib.setting("ZGANDA_PLATFORM_PREFIX");
  const version = await qtVersion(prefix);
  await lib.say(`${PINS}: ${await pinQt()} checksums written for Qt ${version}`);
  await lib.say(`${KDE_PINS}: ${await pinKde(prefix)} packages pinned`);
};
