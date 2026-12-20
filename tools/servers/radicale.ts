// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * What is particular to Radicale. Its accounts are the lines of a password file, which `prepare`
 * writes in the plain format the configuration names, so nothing is created at the seed. A user's
 * own collection is the principal and both home sets at once; Radicale answers for it before
 * anything is stored there, and the seed makes the calendar and the address book inside it. The
 * release is what `radicale --version` prints inside the container.
 */

import { type Passwords, ensureCertificate, writeMounted } from "./secrets";
import type { Driver } from "./info";
import { RefusalError } from "../lib";
import { compose } from "./engine";
import { inRepository } from "./command";

const SERVICE = "radicale";
const USERS = inRepository("build", "servers", SERVICE, "users");
const VERSION = /(?<version>\d+\.\d+\.\d+)/u;

/** Makes the server's certificate and the password file the container mounts. */
const prepare = async (passwords: Passwords): Promise<void> => {
  await ensureCertificate(SERVICE);
  const lines = (["alice", "bob"] as const).map(
    (person) => `${person}@example.test:${passwords[person]}\n`,
  );
  await writeMounted(USERS, lines.join(""));
};

/** The release the server's own command line names. */
const release = async (): Promise<string> => {
  const said = await compose([
    "exec",
    "-T",
    SERVICE,
    "/app/bin/python",
    "/app/bin/radicale",
    "--version",
  ]);
  const match = VERSION.exec(said.trim());
  if (match === null || typeof match.groups !== "object") {
    throw new RefusalError(`${SERVICE}: no version in \`radicale --version\`: ${said.trim()}`);
  }
  return match.groups["version"] ?? "";
};

export const radicale: Driver = {
  afterStart: async (): Promise<void> => {
    await Promise.resolve();
  },
  createAccounts: async (): Promise<void> => {
    await Promise.resolve();
  },
  prepare,
  release,
};
