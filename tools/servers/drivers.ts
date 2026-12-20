// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The driver of each server: what differs between servers in how they are prepared, set up and
 * asked their release. A server of the table without a driver cannot be started.
 */

import type { Driver } from "./info";
import { RefusalError } from "../lib";
import { baikal } from "./baikal";
import { cyrus } from "./cyrus";
import { dovecot } from "./dovecot";
import { james } from "./james";
import { postfix } from "./postfix";
import { radicale } from "./radicale";
import { stalwart } from "./stalwart";

export type { Driver } from "./info";

/** Each driver, by the server table's name. */
export const DRIVERS: Readonly<Record<string, Driver>> = {
  baikal,
  cyrus,
  dovecot,
  james,
  postfix,
  radicale,
  stalwart,
};

/** The driver of a server; a server without one is a refusal. */
export const driverOf = (name: string): Driver => {
  const driver = DRIVERS[name];
  if (typeof driver !== "object") {
    throw new RefusalError(`${name}: no driver in tools/servers/drivers.ts`);
  }
  return driver;
};
