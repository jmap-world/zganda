// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The curl program, run as a seeded account, for the checks: the IMAP inbox count, and DAV
 * discovery to the seeded collection and a count of what it holds. The program is a client that
 * is not ours, so a fault in the seed's own clients cannot hide a fault of the server.
 */

import { ADDRESS_BOOK, COLLECTION, HOMES_BODY, PRINCIPAL_BODY, hrefIn } from "./dav";
import { type Person, type ServerInfo, endpointOf } from "./info";
import { entryOf, onBase } from "./http";
import { inRepository, run } from "./command";
import { RefusalError } from "../lib";
import { randomUUID } from "node:crypto";
import { rm } from "node:fs/promises";
import { writePrivate } from "./secrets";

const SUCCESS = 0;
const CURL_SECONDS = "20";
const START = 0;
const QUOTED = 500;
const STATUS_MESSAGES = /MESSAGES (?<count>\d+)/u;
const DAV_RESPONSE = /<(?:[\w-]+:)?response[\s>]/gu;
const HOME_SETS = { caldav: "calendar-home-set", carddav: "addressbook-home-set" } as const;
const CALENDAR_QUERY =
  '<?xml version="1.0" encoding="utf-8"?><c:calendar-query xmlns:d="DAV:" ' +
  'xmlns:c="urn:ietf:params:xml:ns:caldav"><d:prop><d:getetag/></d:prop><c:filter>' +
  '<c:comp-filter name="VCALENDAR"/></c:filter></c:calendar-query>';
const ADDRESSBOOK_QUERY =
  '<?xml version="1.0" encoding="utf-8"?><a:addressbook-query xmlns:d="DAV:" ' +
  'xmlns:a="urn:ietf:params:xml:ns:carddav"><d:prop><d:getetag/></d:prop><a:filter>' +
  '<a:prop-filter name="FN"/></a:filter></a:addressbook-query>';

/** The name of the collection the seed makes for each protocol. */
const SEEDED = { caldav: COLLECTION, carddav: ADDRESS_BOOK } as const;
const QUERIES = { caldav: CALENDAR_QUERY, carddav: ADDRESSBOOK_QUERY } as const;

/**
 * Runs curl as the account. The credentials go in a config file under build/servers/, never on
 * the command line, where every process on the machine could read them. Each run has its own
 * file, as checks may run at the same time.
 */
export const curlAs = async (
  info: ServerInfo,
  account: Person,
  call: Readonly<{ args: readonly string[]; input?: string }>,
): Promise<string> => {
  const { args, input = "" } = call;
  const config = inRepository("build", "servers", info.name, `${account}-${randomUUID()}.curlrc`);
  const { login, password } = info.accounts[account];
  await writePrivate(
    config,
    `user = "${login}:${password}"\ncacert = "${inRepository(info.ca)}"\n`,
  );
  const ran = await run(
    ["curl", "--silent", "--show-error", "--max-time", CURL_SECONDS, "--config", config, ...args],
    { input },
  );
  await rm(config, { force: true });
  if (ran.code !== SUCCESS) {
    throw new RefusalError(`${ran.stderr.trim()} ${ran.stdout.trim()}`.trim());
  }
  return ran.stdout;
};

export const parsedJson = (raw: string): unknown => {
  try {
    const parsed: unknown = JSON.parse(raw);
    return parsed;
  } catch {
    throw new RefusalError(`not JSON: ${raw.slice(START, QUOTED)}`);
  }
};

/** Where curl reaches an endpoint of a protocol named `scheme`, and the flags that needs. */
interface Target {
  readonly url: string;
  readonly flags: readonly string[];
}

/** The scheme with an `s` for TLS from the first byte, and `--ssl-reqd` for STARTTLS. */
export const targetOf = (info: ServerInfo, key: string, scheme: string): Target => {
  const endpoint = endpointOf(info, key);
  const address = `${endpoint.host}:${endpoint.port}`;
  if (endpoint.security === "tls") {
    return { flags: [], url: `${scheme}s://${address}` };
  }
  if (endpoint.security === "starttls") {
    return { flags: ["--ssl-reqd"], url: `${scheme}://${address}` };
  }
  return { flags: [], url: `${scheme}://${address}` };
};

/** How many messages the account's inbox holds, by curl's IMAP STATUS. */
export const imapInbox = async (info: ServerInfo, account: Person): Promise<number> => {
  const target = targetOf(info, "imap", "imap");
  const printed = await curlAs(info, account, {
    args: [...target.flags, `${target.url}/INBOX`, "--request", "STATUS INBOX (MESSAGES)"],
  });
  const match = STATUS_MESSAGES.exec(printed);
  if (match === null || typeof match.groups !== "object") {
    throw new RefusalError(`STATUS INBOX gave no MESSAGES: ${printed.trim()}`);
  }
  return Number(match.groups["count"]);
};

/** Where discovery leads for a DAV protocol: from the endpoint to the seeded collection. */
const davCollection = async (info: ServerInfo, key: "caldav" | "carddav"): Promise<string> => {
  /*
   * `--post301` keeps the request's body when the well-known address answers 301, as Cyrus's
   * does; without it curl follows the redirect with an empty body, and a PROPFIND without one
   * asks for every property instead of the one wanted.
   */
  const propfind = [
    "--fail-with-body",
    "--location",
    "--post301",
    "--request",
    "PROPFIND",
    "--header",
    "Depth: 0",
  ];
  const xml = ["--header", "Content-Type: application/xml; charset=utf-8", "--data-binary", "@-"];
  const found = await curlAs(info, "alice", {
    args: [...propfind, ...xml, entryOf(info, key)],
    input: PRINCIPAL_BODY,
  });
  const principal = onBase(info, key, hrefIn(found, "current-user-principal"));
  const homes = await curlAs(info, "alice", {
    args: [...propfind, ...xml, principal],
    input: HOMES_BODY,
  });
  const homeSet = HOME_SETS[key];
  const home = hrefIn(homes, homeSet);
  if (home === "") {
    throw new RefusalError(`no ${homeSet} for alice`);
  }
  return onBase(info, key, `${home.replace(/\/?$/u, "/")}${SEEDED[key]}/`);
};

/** How many objects a REPORT of the seeded collection lists. */
export const davCount = async (info: ServerInfo, key: "caldav" | "carddav"): Promise<number> => {
  const collection = await davCollection(info, key);
  const answer = await curlAs(info, "alice", {
    args: [
      "--fail-with-body",
      "--request",
      "REPORT",
      "--header",
      "Depth: 1",
      "--header",
      "Content-Type: application/xml; charset=utf-8",
      "--data-binary",
      "@-",
      collection,
    ],
    input: QUERIES[key],
  });
  const responses = answer.match(DAV_RESPONSE) ?? [];
  return responses.length;
};
