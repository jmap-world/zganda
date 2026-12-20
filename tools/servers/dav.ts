// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * CalDAV (RFC 4791) and CardDAV (RFC 6352) as the seed needs them: discovery from the endpoint to
 * the account's principal and its home sets (RFC 6764, RFC 5397), then a calendar made with
 * MKCALENDAR and an address book made with extended MKCOL (RFC 5689), each filled with the seed
 * files by PUT. The seed makes collections of its own, so it never depends on which collections a
 * server makes for a new account.
 */

import type { Person, ServerInfo } from "./info";
import { RefusalError, inOrder } from "../lib";
import { onBase, sendOk } from "./http";
import { file } from "bun";
import { inRepository } from "./command";
import path from "node:path";
import { readdir } from "node:fs/promises";

/**
 * The names of the calendar and of the address book the seed makes in each home. They differ
 * because a server such as Radicale keeps both homes in one collection, where a name is taken once.
 */
export const COLLECTION = "zganda";
export const ADDRESS_BOOK = "zganda-contacts";
export const CALENDAR_DIR = inRepository("servers", "seed", "calendar");
export const CONTACTS_DIR = inRepository("servers", "seed", "contacts");

const XML_TYPE = "application/xml; charset=utf-8";
const XML = { "Content-Type": XML_TYPE };
export const PRINCIPAL_BODY =
  '<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:"><d:prop>' +
  "<d:current-user-principal/></d:prop></d:propfind>";
export const HOMES_BODY =
  '<?xml version="1.0" encoding="utf-8"?><d:propfind xmlns:d="DAV:" ' +
  'xmlns:c="urn:ietf:params:xml:ns:caldav" xmlns:a="urn:ietf:params:xml:ns:carddav"><d:prop>' +
  "<c:calendar-home-set/><a:addressbook-home-set/></d:prop></d:propfind>";
const MKCALENDAR_BODY =
  '<?xml version="1.0" encoding="utf-8"?><c:mkcalendar xmlns:d="DAV:" ' +
  'xmlns:c="urn:ietf:params:xml:ns:caldav"><d:set><d:prop><d:displayname>zganda</d:displayname>' +
  '<c:supported-calendar-component-set><c:comp name="VEVENT"/><c:comp name="VTODO"/>' +
  "</c:supported-calendar-component-set></d:prop></d:set></c:mkcalendar>";
const MKCOL_BODY =
  '<?xml version="1.0" encoding="utf-8"?><d:mkcol xmlns:d="DAV:" ' +
  'xmlns:a="urn:ietf:params:xml:ns:carddav"><d:set><d:prop><d:resourcetype><d:collection/>' +
  "<a:addressbook/></d:resourcetype><d:displayname>zganda</d:displayname></d:prop></d:set>" +
  "</d:mkcol>";

/** The first `href` inside the element `name`, whatever namespace prefix the server chose. */
export const hrefIn = (xml: string, name: string): string => {
  const pattern = new RegExp(
    `<(?:[\\w-]+:)?${name}[^>]*>\\s*<(?:[\\w-]+:)?href[^>]*>(?<href>[^<]+)<`,
    "u",
  );
  const match = pattern.exec(xml);
  if (match === null || typeof match.groups !== "object") {
    return "";
  }
  return (match.groups["href"] ?? "").trim();
};

const propfind = async (
  info: ServerInfo,
  account: Person,
  target: Readonly<{ key: string; url: string; body: string }>,
): Promise<string> => {
  const answer = await sendOk(info, account, {
    body: target.body,
    headers: { "Content-Type": XML_TYPE, Depth: "0" },
    method: "PROPFIND",
    url: onBase(info, target.key, target.url),
  });
  const xml = await answer.text();
  return xml;
};

/** The endpoint discovery starts from: CalDAV's, or CardDAV's on a server without CalDAV. */
const discoveryKey = (info: ServerInfo): string => {
  if ("caldav" in info.endpoints) {
    return "caldav";
  }
  return "carddav";
};

/** The account's calendar home and address book home, as paths on the endpoint. */
export const homes = async (
  info: ServerInfo,
  account: Person,
): Promise<{ readonly calendar: string; readonly addressbook: string }> => {
  const key = discoveryKey(info);
  const { [key]: endpoint = { path: "/" } } = info.endpoints;
  const entry = endpoint.path ?? "/";
  const principal = hrefIn(
    await propfind(info, account, { body: PRINCIPAL_BODY, key, url: entry }),
    "current-user-principal",
  );
  if (principal === "") {
    throw new RefusalError(`${info.name}: ${entry} names no principal for ${account}`);
  }
  const found = await propfind(info, account, { body: HOMES_BODY, key, url: principal });
  return {
    addressbook: hrefIn(found, "addressbook-home-set"),
    calendar: hrefIn(found, "calendar-home-set"),
  };
};

const seedFiles = async (dir: string): Promise<string[]> => {
  const names = await readdir(dir);
  return names.toSorted().map((name) => path.join(dir, name));
};

const putAll = async (
  info: ServerInfo,
  account: Person,
  target: Readonly<{ key: string; collection: string; type: string; files: readonly string[] }>,
): Promise<void> => {
  const seeds = target.files.map((seedFile) => ({ seedFile }));
  await inOrder(seeds, async ({ seedFile }: Readonly<{ seedFile: string }>) => {
    await sendOk(info, account, {
      body: await file(seedFile).text(),
      headers: { "Content-Type": target.type, "If-None-Match": "*" },
      method: "PUT",
      url: onBase(info, target.key, `${target.collection}${path.basename(seedFile)}`),
    });
  });
};

/** Makes the account's calendar `zganda` and puts the seed's iCalendar objects in it. */
export const seedCalendar = async (info: ServerInfo, account: Person): Promise<number> => {
  const { calendar } = await homes(info, account);
  const collection = `${calendar.replace(/\/?$/u, "/")}${COLLECTION}/`;
  await sendOk(info, account, {
    body: MKCALENDAR_BODY,
    headers: XML,
    method: "MKCALENDAR",
    url: onBase(info, "caldav", collection),
  });
  const files = await seedFiles(CALENDAR_DIR);
  await putAll(info, account, {
    collection,
    files,
    key: "caldav",
    type: "text/calendar; charset=utf-8",
  });
  return files.length;
};

/** Makes the account's address book `zganda-contacts` and puts the seed's vCards in it. */
export const seedContacts = async (info: ServerInfo, account: Person): Promise<number> => {
  const { addressbook } = await homes(info, account);
  const collection = `${addressbook.replace(/\/?$/u, "/")}${ADDRESS_BOOK}/`;
  await sendOk(info, account, {
    body: MKCOL_BODY,
    headers: XML,
    method: "MKCOL",
    url: onBase(info, "carddav", collection),
  });
  const files = await seedFiles(CONTACTS_DIR);
  await putAll(info, account, {
    collection,
    files,
    key: "carddav",
    type: "text/vcard; charset=utf-8",
  });
  return files.length;
};
