// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * What is particular to Postfix, which stands in front of Dovecot. Its accounts are Dovecot's:
 * Postfix asks Dovecot to check each sign-in, so it holds no password and has nothing to create.
 * `prepare` writes its certificate and the map of the addresses it delivers to Dovecot, one line
 * an account. The greeting carries no version, so the release is read from `postconf` inside the
 * container.
 */

import { ensureCertificate, writeMounted } from "./secrets";
import type { Driver } from "./info";
import { RefusalError } from "../lib";
import { compose } from "./engine";
import { inRepository } from "./command";

const SERVICE = "postfix";
const MAILBOXES = inRepository("build", "servers", SERVICE, "vmailbox");
const DOMAIN = "example.test";
const VERSION = /^(?<version>\d+\.\d+\.\d+)$/u;

/** Makes the server's certificate and the mailbox map the container mounts. */
const prepare = async (): Promise<void> => {
  await ensureCertificate(SERVICE);
  const lines = (["alice", "bob"] as const).map((person) => `${person}@${DOMAIN} OK\n`);
  await writeMounted(MAILBOXES, lines.join(""));
};

/** The release Postfix's own configuration tool names. */
const release = async (): Promise<string> => {
  const said = await compose(["exec", "-T", SERVICE, "postconf", "-h", "mail_version"]);
  const match = VERSION.exec(said.trim());
  if (match === null || typeof match.groups !== "object") {
    throw new RefusalError(
      `${SERVICE}: no version in \`postconf -h mail_version\`: ${said.trim()}`,
    );
  }
  return match.groups["version"] ?? "";
};

export const postfix: Driver = {
  afterStart: async (): Promise<void> => {
    await Promise.resolve();
  },
  createAccounts: async (): Promise<void> => {
    await Promise.resolve();
  },
  prepare,
  release,
};
