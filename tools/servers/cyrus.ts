// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * What is particular to Cyrus, run from its project's test-server image. The image accepts any
 * password but `bad`, so the generated passwords are not tested by it. It makes an account when
 * the administration port is given the account's data. An empty list of mailboxes makes no
 * account, so the list holds the inbox alone, and the other mailboxes are made by the seed. The
 * port replaces an account it is given, mail included, so an account that exists is left as it
 * is and the seed's refusal of held mail still sees it. Cyrus names its release in its IMAP greeting.
 */

import type { Driver, ServerInfo } from "./info";
import { RefusalError, inOrder } from "../lib";
import { Buffer } from "node:buffer";
import { baseOf } from "./http";
import { ensureCertificate } from "./secrets";
import { fetch } from "bun";
import { inRepository } from "./command";
import { messageOf } from "./sockets";
import { openLine } from "./wire";

const SERVICE = "cyrus";
const PEOPLE = [{ user: "alice" }, { user: "bob" }] as const;
const REQUEST_MILLISECONDS = 30_000;
const INBOX_ONLY = JSON.stringify({ mailboxes: [{ name: "INBOX", subscribed: true }] });
const GREETING_VERSION = /Cyrus IMAP (?<version>\S+)/u;

/** The server's own certificate stands in for the files its mail server reads. */
const prepare = async (): Promise<void> => {
  await ensureCertificate(SERVICE);
};

/** The administration port's request for an account, without a sign-in. */
const adminRequest = async (url: string, method: string, payload?: string): Promise<Response> => {
  try {
    const answer = await fetch(url, {
      body: payload,
      headers: { "Content-Type": "application/json" },
      method,
      signal: globalThis.AbortSignal.timeout(REQUEST_MILLISECONDS),
    });
    const rest = await answer.arrayBuffer();
    return new globalThis.Response(rest, { status: answer.status });
  } catch (error) {
    throw new RefusalError(`${method} ${url}: ${messageOf(error)}`);
  }
};

/** Makes one account by the administration port, unless it exists. */
const createAccount = async (info: ServerInfo, user: string): Promise<void> => {
  const url = `${baseOf(info, "admin")}/api/${user}`;
  const existing = await adminRequest(url, "GET");
  if (existing.ok) {
    return;
  }
  const made = await adminRequest(url, "PUT", INBOX_ONLY);
  if (!made.ok) {
    throw new RefusalError(`PUT ${url}: HTTP ${made.status}`);
  }
};

/** The release in the version the IMAP greeting names. */
const release = async (info: ServerInfo): Promise<string> => {
  const endpoint = info.endpoints["imap"];
  if (typeof endpoint !== "object") {
    throw new RefusalError(`${info.name}: no IMAP endpoint`);
  }
  const line = await openLine(
    { host: endpoint.host, port: endpoint.port, security: "plain" },
    inRepository(info.ca),
  );
  const greeting = Buffer.from(await line.answer("imap")).toString("utf8");
  await line.close();
  const match = GREETING_VERSION.exec(greeting);
  if (match === null || typeof match.groups !== "object") {
    throw new RefusalError(`${info.name}: no version in the IMAP greeting ${greeting.trim()}`);
  }
  return match.groups["version"] ?? "";
};

export const cyrus: Driver = {
  afterStart: async (): Promise<void> => {
    await Promise.resolve();
  },
  createAccounts: async (info: ServerInfo): Promise<void> => {
    await inOrder(PEOPLE, async ({ user }: Readonly<{ user: string }>) => {
      await createAccount(info, user);
    });
  },
  prepare,
  release,
};
