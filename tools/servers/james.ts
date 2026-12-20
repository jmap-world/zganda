// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * What is particular to Apache James, run from the image servers/james/Containerfile builds. Every
 * TLS listener of James reads one PKCS #12 keystore under the password its configuration ships
 * with, so the keystore is made from the test certificate before the first start and mounted.
 * WebAdmin refuses every request without the administrator's password, which James reads from
 * the environment file written here. James keeps its users in memory, so a new container has
 * none: the domain and the accounts are made through WebAdmin at each seed. WebAdmin does not
 * report the release, so it is read from the tag of the published image the Containerfile copies.
 */

import type { Driver, ServerInfo } from "./info";
import {
  type Passwords,
  certificatePaths,
  ensureCertificate,
  makeMountable,
  readPasswords,
  writePrivate,
} from "./secrets";
import { RefusalError, inOrder } from "../lib";
import { fetch, file } from "bun";
import { inRepository, run } from "./command";
import { baseOf } from "./http";
import { messageOf } from "./sockets";
import path from "node:path";

const SERVICE = "james";
const DIR = inRepository("build", "servers", SERVICE);
const KEYSTORE = path.join(DIR, "keystore");
/** The WebAdmin password; Compose reads it for the `james` service. */
const WEBADMIN_ENV = path.join(DIR, "webadmin.env");
const CONTAINERFILE = inRepository("servers", SERVICE, "Containerfile");
/** The keystore password every listener of James's shipped configuration names. */
const KEYSTORE_SECRET = "james72laBalle";
const DOMAIN = "example.test";
const PEOPLE = [{ person: "alice" }, { person: "bob" }] as const;
const REQUEST_MILLISECONDS = 30_000;
const SUCCESS = 0;
const PUBLISHED_TAG = /^FROM\s.*apache\/james:memory-(?<version>[^@\s]+)@/mu;

/** Makes the server's certificate, the keystore that holds it, and the WebAdmin environment. */
const prepare = async (passwords: Passwords): Promise<void> => {
  await ensureCertificate(SERVICE);
  const paths = certificatePaths(SERVICE);
  const ran = await run([
    "openssl",
    "pkcs12",
    "-export",
    "-in",
    paths.certificate,
    "-inkey",
    paths.key,
    "-name",
    SERVICE,
    "-out",
    KEYSTORE,
    "-passout",
    `pass:${KEYSTORE_SECRET}`,
  ]);
  if (ran.code !== SUCCESS) {
    throw new RefusalError(`openssl pkcs12 failed:\n${ran.stderr.trim()}`);
  }
  await makeMountable(KEYSTORE);
  await writePrivate(WEBADMIN_ENV, `JAMES_WEBADMIN_PASSWORD=${passwords.admin}\n`);
};

/** Sends a WebAdmin request as the administrator; any status outside 2xx is a refusal. */
const webadmin = async (
  info: ServerInfo,
  request: Readonly<{ method: string; route: string; body?: string }>,
): Promise<void> => {
  const { admin } = await readPasswords(SERVICE);
  const url = `${baseOf(info, "admin")}${request.route}`;
  try {
    const answer = await fetch(url, {
      body: request.body,
      headers: { "Content-Type": "application/json", Password: admin },
      method: request.method,
      signal: globalThis.AbortSignal.timeout(REQUEST_MILLISECONDS),
    });
    const body = await answer.text();
    if (!answer.ok) {
      throw new RefusalError(`${request.method} ${url}: HTTP ${answer.status} ${body.trim()}`);
    }
  } catch (error) {
    if (error instanceof RefusalError) {
      throw error;
    }
    throw new RefusalError(`${request.method} ${url}: ${messageOf(error)}`);
  }
};

/**
 * Makes the domain and the two accounts. `force` sets the password of an account that exists
 * rather than refusing it, so an account always has the password the seed's record names.
 */
const createAccounts = async (info: ServerInfo): Promise<void> => {
  await webadmin(info, { method: "PUT", route: `/domains/${DOMAIN}` });
  await inOrder(PEOPLE, async ({ person }: Readonly<{ person: "alice" | "bob" }>) => {
    const account = info.accounts[person];
    await webadmin(info, {
      body: JSON.stringify({ password: account.password }),
      method: "PUT",
      route: `/users/${encodeURIComponent(account.login)}?force`,
    });
  });
};

/** The release in the tag of the published image the Containerfile copies its files from. */
const release = async (): Promise<string> => {
  const match = PUBLISHED_TAG.exec(await file(CONTAINERFILE).text());
  if (match === null || typeof match.groups !== "object") {
    throw new RefusalError(`${CONTAINERFILE}: no apache/james memory image with a tag`);
  }
  return match.groups["version"] ?? "";
};

export const james: Driver = {
  afterStart: async (): Promise<void> => {
    await Promise.resolve();
  },
  createAccounts,
  prepare,
  release,
};
