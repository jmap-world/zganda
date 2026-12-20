// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The seeding common to every server: the accounts' mail, calendar, address book and Sieve
 * script, each written through the protocol a client would use, so that the seed is itself a
 * first check of each protocol. A seed refuses an account that already holds mail, since a
 * server's import does not notice a message it already has and a second seed would double the
 * mail; the seed's record is written last, so it exists only for a server seeded in full.
 */

import { CA_FILE, readPasswords } from "./secrets";
import { type Endpoint, type Protocol, type Server, readMailPlan } from "./table";
import { type EndpointInfo, type Person, type ServerInfo, writeInfo } from "./info";
import { MAILBOX_NAMES, accountId, countEmails, ensureMailboxes, importMessages } from "./jmap";
import { type MailFile, writeMail } from "./mail";
import { REPOSITORY, inRepository } from "./command";
import { RefusalError, inOrder } from "../lib";
import { SCRIPT, putScript } from "./sieve";
import { appendMessages, ensureImapMailboxes, mailboxCounts } from "./imap";
import { containerAddress, hostPort, imageOf } from "./engine";
import { seedCalendar, seedContacts } from "./dav";
import { driverOf } from "./drivers";
import path from "node:path";

const PEOPLE: readonly Person[] = ["alice", "bob"];
const ROLES = Object.keys(MAILBOX_NAMES);
const DOMAIN = "example.test";
const NONE = 0;

const endpointInfo = async (service: string, endpoint: Endpoint): Promise<EndpointInfo> => {
  const found: EndpointInfo = {
    containerPort: endpoint.port,
    host: "127.0.0.1",
    port: await hostPort(service, endpoint.port),
    security: endpoint.security,
  };
  if (typeof endpoint.path === "string") {
    return Object.assign(found, { path: endpoint.path });
  }
  return found;
};

const endpointsOf = async (server: Server): Promise<ServerInfo["endpoints"]> => {
  const entries = await Promise.all(
    Object.entries(server.endpoints).map(
      async ([key, endpoint]: readonly [string, Endpoint]) =>
        [key, await endpointInfo(server.service, endpoint)] as const,
    ),
  );
  return Object.fromEntries(entries);
};

/**
 * Where the running server is and who may sign in, before anything is seeded: the record the
 * seed completes. The accounts are those of the server named by `accountsOf`. Every port is the
 * engine's answer, never a second copy of compose.yaml's.
 */
export const connectionInfo = async (server: Server): Promise<ServerInfo> => {
  const passwords = await readPasswords(server.accountsOf);
  const account = (person: Person): ServerInfo["accounts"][Person] => ({
    address: `${person}@${DOMAIN}`,
    login: `${person}@${DOMAIN}`,
    password: passwords[person],
  });
  return {
    accounts: { alice: account("alice"), bob: account("bob") },
    address: await containerAddress(server.service),
    ca: path.relative(REPOSITORY, CA_FILE),
    endpoints: await endpointsOf(server),
    format: 1,
    image: await imageOf(server.service),
    name: server.name,
    release: "",
    seeded: { calendarObjects: NONE, cards: NONE, inbox: NONE, messages: NONE, script: "" },
  };
};

/** Whether the server has a mail protocol the seed can fill a mailbox through. */
const holdsMail = (server: Server): boolean =>
  server.protocols.includes("jmap") || server.protocols.includes("imap");

/** How many messages an account holds, by JMAP where the server has it, else by IMAP. */
const heldBy = async (server: Server, info: ServerInfo, person: Person): Promise<number> => {
  if (!holdsMail(server)) {
    return NONE;
  }
  if (server.protocols.includes("jmap")) {
    const count = await countEmails(info, person);
    return count;
  }
  const counts = await mailboxCounts(info, person);
  return Object.values(counts).reduce((sum, count) => sum + count, NONE);
};

const refuseHeld = async (server: Server, info: ServerInfo): Promise<void> => {
  await inOrder(
    PEOPLE.map((person) => ({ person })),
    async ({ person }: Readonly<{ person: Person }>) => {
      const held = await heldBy(server, info, person);
      if (held > NONE) {
        throw new RefusalError(
          `${server.name}: ${person} already holds ${held} messages; run \`just servers-reset ${server.name}\``,
        );
      }
    },
  );
};

/**
 * Writes the account's generated messages into its mailboxes, by JMAP or else by IMAP; a server
 * with neither, a calendar and contacts server, holds no mail.
 */
const fillMailboxes = async (
  server: Server,
  info: ServerInfo,
  person: Person,
): Promise<MailFile[]> => {
  const plan = await readMailPlan();
  const [start, end] = plan[person];
  const files = await writeMail(
    start,
    end,
    inRepository("build", "servers", server.name, "mail", person),
  );
  if (server.protocols.includes("jmap")) {
    await ensureMailboxes(info, person, ROLES);
    await importMessages(info, person, files);
    return files;
  }
  await ensureImapMailboxes(info, person, ROLES);
  await appendMessages(info, person, files);
  return files;
};

const seedMail = async (server: Server, info: ServerInfo, person: Person): Promise<MailFile[]> => {
  if (!holdsMail(server)) {
    return [];
  }
  const files = await fillMailboxes(server, info, person);
  return files;
};

/** What one account was seeded with. */
interface Seeded {
  readonly files: readonly MailFile[];
  readonly calendarObjects: number;
  readonly cards: number;
  readonly script: string;
}

/** What `seed` returns when the protocol is listed, and nothing otherwise. */
const ifListed = async (
  where: Readonly<{ listed: readonly Protocol[]; info: ServerInfo; person: Person }>,
  protocol: Protocol,
  seedIt: (info: ServerInfo, person: Person) => Promise<number>,
): Promise<number> => {
  if (!where.listed.includes(protocol)) {
    return NONE;
  }
  const count = await seedIt(where.info, where.person);
  return count;
};

const seedAccount = async (server: Server, info: ServerInfo, person: Person): Promise<Seeded> => {
  const files = await seedMail(server, info, person);
  const listed = server.protocols;
  const calendarObjects = await ifListed({ info, listed, person }, "caldav", seedCalendar);
  const cards = await ifListed({ info, listed, person }, "carddav", seedContacts);
  if (!listed.includes("managesieve")) {
    return { calendarObjects, cards, files, script: "" };
  }
  await putScript(info, person);
  return { calendarObjects, cards, files, script: SCRIPT };
};

/** The JMAP account ids of the two accounts, on a server listed for JMAP. */
const withAccountIds = async (
  server: Server,
  info: ServerInfo,
): Promise<ServerInfo["accounts"]> => {
  if (!server.protocols.includes("jmap")) {
    return info.accounts;
  }
  const withId = async (person: Person): Promise<ServerInfo["accounts"][Person]> => {
    const { address, login, password } = info.accounts[person];
    return { address, jmapAccountId: await accountId(info, person), login, password };
  };
  return { alice: await withId("alice"), bob: await withId("bob") };
};

/** Seeds a started server, writes its record, and returns the record. */
export const seed = async (server: Server): Promise<ServerInfo> => {
  const driver = driverOf(server.name);
  const info = await connectionInfo(server);
  await driver.createAccounts(info);
  await refuseHeld(server, info);
  const alice = await seedAccount(server, info, "alice");
  await seedAccount(server, info, "bob");
  const seeded: ServerInfo = {
    accounts: await withAccountIds(server, info),
    address: info.address,
    ca: info.ca,
    endpoints: info.endpoints,
    format: info.format,
    image: info.image,
    name: info.name,
    release: await driver.release(info),
    seeded: {
      calendarObjects: alice.calendarObjects,
      cards: alice.cards,
      inbox: alice.files.filter((message) => message.mailbox === "inbox").length,
      messages: alice.files.length,
      script: alice.script,
    },
  };
  await writeInfo(seeded);
  return seeded;
};
