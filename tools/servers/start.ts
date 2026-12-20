// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Starting one server of the table: its files are prepared when it has no record, its container
 * is started and set up, and it is then seeded, or found to hold its seed still, and checked.
 */

import { type Outcome, checkAll } from "./checks";
import { type Passwords, newPasswords, readPasswords } from "./secrets";
import { compose, requireFreePorts } from "./engine";
import { connectionInfo, seed } from "./seed";
import { readInfo, writeInfo } from "./info";
import { readingChecks, stillSeeded } from "./reading";
import type { Server } from "./table";
import { driverOf } from "./drivers";
import { say } from "../lib";

/**
 * The passwords a server is prepared with: new ones for a server that holds its own accounts, and
 * for one that uses another's accounts, that server's.
 */
const passwordsFor = async (server: Server): Promise<Passwords> => {
  if (server.accountsOf === server.name) {
    const fresh = await newPasswords(server.name);
    return fresh;
  }
  const kept = await readPasswords(server.accountsOf);
  return kept;
};

/** Prepares a server that has no record yet, starts it, and finishes its set-up. */
export const start = async (server: Server): Promise<void> => {
  const driver = driverOf(server.name);
  await requireFreePorts(server.service);
  if (typeof (await readInfo(server.name)) !== "object") {
    await driver.prepare(await passwordsFor(server));
  }
  await compose(["up", "--wait", "--build", server.service]);
  await driver.afterStart(await connectionInfo(server));
};

/**
 * Brings a kept record up to date with the container that now runs: a recreated container may
 * have another address on the project network, and a pulled or rebuilt image another digest.
 * The passwords and the seeded counts stay as they were.
 */
const refreshRecord = async (server: Server): Promise<void> => {
  const kept = await readInfo(server.name);
  if (typeof kept !== "object") {
    return;
  }
  const live = await connectionInfo(server);
  await writeInfo({
    accounts: kept.accounts,
    address: live.address,
    ca: kept.ca,
    endpoints: kept.endpoints,
    format: kept.format,
    image: live.image,
    name: kept.name,
    release: kept.release,
    seeded: kept.seeded,
  });
};

/** Seeds a started server unless it still holds its seed, and returns its outcomes. */
export const seedOrRead = async (server: Server): Promise<Outcome[]> => {
  if (await stillSeeded(server)) {
    await refreshRecord(server);
    await say(`${server.name}: already seeded`);
    const outcomes = await readingChecks(server);
    return outcomes;
  }
  await seed(server);
  const outcomes = await checkAll([server.name]);
  return outcomes;
};
