// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * What is particular to Dovecot. Its accounts are the lines of a password file, which `prepare`
 * writes with the generated passwords under the {PLAIN} scheme, so there is nothing to create at
 * the seed. A mailbox is made at the first sign-in, and the seed fills it over IMAP, since
 * Dovecot has no JMAP. The greeting carries no version, and `doveadm` has no option to print
 * one, so the release is read from `dovecot --version` inside the container.
 */

import { type Passwords, ensureCertificate, writeMounted } from "./secrets";
import type { Driver } from "./info";
import { RefusalError } from "../lib";
import { compose } from "./engine";
import { inRepository } from "./command";

const SERVICE = "dovecot";
const USERS = inRepository("build", "servers", SERVICE, "users");
const DOMAIN = "example.test";
const VERSION = /^(?<version>\d+\.\d+\.\d+)/u;

/** Makes the server's certificate and the password file the container mounts. */
const prepare = async (passwords: Passwords): Promise<void> => {
  await ensureCertificate(SERVICE);
  const lines = (["alice", "bob"] as const).map(
    (person) => `${person}@${DOMAIN}:{PLAIN}${passwords[person]}\n`,
  );
  await writeMounted(USERS, lines.join(""));
};

/** The release the server's own command line names. */
const release = async (): Promise<string> => {
  const said = await compose(["exec", "-T", SERVICE, "/dovecot/sbin/dovecot", "--version"]);
  const match = VERSION.exec(said.trim());
  if (match === null || typeof match.groups !== "object") {
    throw new RefusalError(`${SERVICE}: no version in \`dovecot --version\`: ${said.trim()}`);
  }
  return match.groups["version"] ?? "";
};

export const dovecot: Driver = {
  afterStart: async (): Promise<void> => {
    await Promise.resolve();
  },
  createAccounts: async (): Promise<void> => {
    await Promise.resolve();
  },
  prepare,
  release,
};
