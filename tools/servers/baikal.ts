// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * What is particular to Baikal, run from its publisher's hardened image. The image makes its
 * administrator at the first start from BAIKAL_ADMIN_PASSWORD, which `prepare` writes to an
 * environment file Compose reads. Baikal has no command line or interface for users other than
 * its administration pages, so `createAccounts` does what a person does there: it signs in as the
 * administrator, then posts the form that adds a user, with the session's anti-forgery token the
 * form carries. A user is made with a default calendar and address book of its own. The image
 * serves plain HTTP only. Baikal's version is the tag of the published image.
 */

import type { Driver, Person, ServerInfo } from "./info";
import { type Passwords, readPasswords, writePrivate } from "./secrets";
import { RefusalError, inOrder } from "../lib";
import { baseOf } from "./http";
import { fetch } from "bun";
import { inRepository } from "./command";
import { messageOf } from "./sockets";

const SERVICE = "baikal";
/** The administrator's password; Compose reads it for the `baikal` service. */
const ADMIN_ENV = inRepository("build", "servers", SERVICE, "admin.env");
const PEOPLE = [{ person: "alice" }, { person: "bob" }] as const;
const REQUEST_MILLISECONDS = 30_000;
const SESSION_COOKIE = /^(?<pair>PHPSESSID=[^;]+)/u;
const TOKEN_FIELD = /name="CSRF_TOKEN" value="(?<token>[^"]+)"/u;
const TAG = /:(?<version>\d+\.\d+\.\d+)@/u;
const FOUND = 302;
const START = 0;
const SHOWN = 300;

/** Writes the administrator's password where Compose reads it for the container. */
const prepare = async (passwords: Passwords): Promise<void> => {
  await writePrivate(ADMIN_ENV, `BAIKAL_ADMIN_PASSWORD=${passwords.admin}\n`);
};

/** An administration page's answer: its status, its text and the session cookie in force. */
interface Page {
  readonly status: number;
  readonly text: string;
  readonly cookie: string;
}

/** The session cookie a `Set-Cookie` list starts, or `previous` when it starts none. */
const sessionOf = (lines: readonly string[], previous: string): string => {
  for (const line of lines) {
    const match = SESSION_COOKIE.exec(line);
    if (match !== null && typeof match.groups === "object") {
      return match.groups["pair"] ?? previous;
    }
  }
  return previous;
};

/** The request's own fields: a form is sent as multipart, which Baikal's pages take. */
const postOf = (fields: Readonly<Record<string, string>> | undefined): object => {
  if (typeof fields !== "object") {
    return {};
  }
  const form = new globalThis.FormData();
  for (const [name, value] of Object.entries(fields)) {
    form.append(name, value);
  }
  return { body: form, method: "POST" };
};

/** An administration page, got or posted to in the session `cookie`. */
const page = async (
  info: ServerInfo,
  request: Readonly<{ route: string; cookie: string; form?: Readonly<Record<string, string>> }>,
): Promise<Page> => {
  const url = baseOf(info, "caldav") + request.route;
  const get = {
    headers: { Cookie: request.cookie },
    redirect: "manual" as const,
    signal: globalThis.AbortSignal.timeout(REQUEST_MILLISECONDS),
  };
  const init = Object.assign(get, postOf(request.form));
  try {
    const answer = await fetch(url, init);
    const text = await answer.text();
    const cookie = sessionOf(answer.headers.getSetCookie(), request.cookie);
    return { cookie, status: answer.status, text };
  } catch (error) {
    throw new RefusalError(`${url}: ${messageOf(error)}`);
  }
};

/** Signs in to the administration pages as the administrator and returns the session cookie. */
const signIn = async (info: ServerInfo): Promise<string> => {
  const opened = await page(info, { cookie: "", route: "/admin/" });
  const { admin } = await readPasswords(SERVICE);
  const answered = await page(info, {
    cookie: opened.cookie,
    form: { auth: "1", login: "admin", password: admin },
    route: "/admin/",
  });
  if (answered.status !== FOUND) {
    const shown = answered.text.slice(START, SHOWN);
    throw new RefusalError(
      `${info.name}: the administration sign-in answered HTTP ${answered.status} ${shown}`,
    );
  }
  return answered.cookie;
};

const USERS = "/admin/?/users/";
const NEW_USER = "/admin/?/users/new/1/";

/** Whether the users page lists the login. */
const hasUser = async (info: ServerInfo, cookie: string, login: string): Promise<boolean> => {
  const listed = await page(info, { cookie, route: USERS });
  return listed.text.includes(`<strong>${login}</strong>`);
};

/** The anti-forgery token of a blank new-user form, which belongs to the session. */
const tokenOf = async (info: ServerInfo, cookie: string): Promise<string> => {
  const blank = await page(info, { cookie, route: NEW_USER });
  const match = TOKEN_FIELD.exec(blank.text);
  if (match === null || typeof match.groups !== "object") {
    throw new RefusalError(`${info.name}: the new-user form carries no anti-forgery token`);
  }
  return match.groups["token"] ?? "";
};

/** The fields of the new-user form, with a witness for each, as the page's own form sends. */
const userForm = (
  account: ServerInfo["accounts"]["alice"],
  token: string,
): Readonly<Record<string, string>> => ({
  "Baikal_Model_User::submitted": "1",
  CSRF_TOKEN: token,
  "data[displayname]": account.login,
  "data[email]": account.address,
  "data[password]": account.password,
  "data[passwordconfirm]": account.password,
  "data[username]": account.login,
  refreshed: "0",
  "witness[displayname]": "1",
  "witness[email]": "1",
  "witness[password]": "1",
  "witness[passwordconfirm]": "1",
  "witness[username]": "1",
});

/** Posts the form that adds one user, then checks that the users page lists them. */
const addUser = async (info: ServerInfo, cookie: string, person: Person): Promise<void> => {
  const account = info.accounts[person];
  const token = await tokenOf(info, cookie);
  await page(info, { cookie, form: userForm(account, token), route: NEW_USER });
  if (!(await hasUser(info, cookie, account.login))) {
    throw new RefusalError(`${info.name}: the administration pages did not add ${account.login}`);
  }
};

/** Makes alice and bob through the administration pages, those that exist being left as they are. */
const createAccounts = async (info: ServerInfo): Promise<void> => {
  const cookie = await signIn(info);
  await inOrder(PEOPLE, async ({ person }: Readonly<{ person: Person }>) => {
    if (!(await hasUser(info, cookie, info.accounts[person].login))) {
      await addUser(info, cookie, person);
    }
  });
};

/** The release in the tag of the image Compose runs. */
const release = async (info: ServerInfo): Promise<string> => {
  const match = TAG.exec(info.image.reference);
  if (match === null || typeof match.groups !== "object") {
    throw new RefusalError(`${info.name}: no version in the image ${info.image.reference}`);
  }
  await Promise.resolve();
  return match.groups["version"] ?? "";
};

export const baikal: Driver = {
  afterStart: async (): Promise<void> => {
    await Promise.resolve();
  },
  createAccounts,
  prepare,
  release,
};
