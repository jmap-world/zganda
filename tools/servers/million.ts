// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The million-message Stalwart: a second Stalwart in a profile and a volume of its own, loaded
 * with the generator's first million messages in alice's account. Its record is
 * build/servers/stalwart-million.json, the seed's record with two more fields: `loadedUnder`, the
 * image digest the store was written under, and `loaded`, how many messages are in. The record
 * exists from the first batch on, and `loaded` rises only when a whole batch is in. A load that
 * stops between batches resumes at `loaded`. One that stops part-way through a batch leaves the
 * server holding more messages than `loaded`, so its count disagrees with the record. A store is
 * tied to the image that wrote it, so a record from another digest, or one that disagrees with
 * the server's own count, is not trusted: the volume is emptied and all of it is loaded again.
 *
 * The live tier counts what the server holds and skips it when nothing is recorded, since the
 * load takes far longer than the rest of the tier.
 */

import {
  MAILBOX_NAMES,
  accountId,
  countEmails,
  ensureMailboxes,
  importInCalls,
  maxObjectsInSet,
} from "./jmap";
import { type Person, type ServerInfo, infoPath, readInfo, removeInfo, writeInfo } from "./info";
import { RefusalError, inOrder, say } from "../lib";
import { compose, imageOf, isRunning, requireEngine, requireFreePorts } from "./engine";
import { ensureAuthority, newPasswords } from "./secrets";
import type { Server } from "./table";
import { connectionInfo } from "./seed";
import { inRepository } from "./command";
import { rm } from "node:fs/promises";
import { stalwartDriver } from "./stalwart";
import { writeMail } from "./mail";

export const MILLION = "stalwart-million";
/** How many messages the server holds once loaded. */
export const TOTAL = 1_000_000;

const BATCH = 10_000;
const NONE = 0;
const ALICE: Person = "alice";
const ROLES = Object.keys(MAILBOX_NAMES);
const BATCH_DIR = inRepository("build", "servers", "million-batch");
const DRIVER = stalwartDriver(MILLION);

/** The server as the table would describe it; it is in no table, so that no command reaches it. */
const SERVER: Server = {
  accountsOf: MILLION,
  endpoints: {
    "http-plain": { port: 8080, security: "plain" },
    jmap: { path: "/.well-known/jmap", port: 8080, security: "plain" },
  },
  name: MILLION,
  profile: "million",
  protocols: ["jmap"],
  releaseFrom: "startup log",
  service: MILLION,
  sink: "shared",
};

/** The seed's record of the server, with what has been loaded and under which image. */
export interface MillionInfo extends ServerInfo {
  readonly loadedUnder: string;
  readonly loaded: number;
}

/** What a record says about the load. */
interface Load {
  readonly loaded: number;
  readonly loadedUnder: string;
}

/** The record of a server with the state of its load. */
const withLoad = (info: Readonly<ServerInfo>, load: Readonly<Load>): MillionInfo => ({
  accounts: info.accounts,
  address: info.address,
  ca: info.ca,
  endpoints: info.endpoints,
  format: info.format,
  image: info.image,
  loaded: load.loaded,
  loadedUnder: load.loadedUnder,
  name: info.name,
  release: info.release,
  seeded: info.seeded,
});

/** The server's fields that a start or a batch changes. */
type Patch = Readonly<
  Partial<Pick<ServerInfo, "accounts" | "address" | "image" | "release" | "seeded">>
>;

/** The record with the patch's fields in place of its own. */
const patched = (record: Readonly<MillionInfo>, patch: Patch): MillionInfo =>
  withLoad(
    {
      accounts: patch.accounts ?? record.accounts,
      address: patch.address ?? record.address,
      ca: record.ca,
      endpoints: record.endpoints,
      format: record.format,
      image: patch.image ?? record.image,
      name: record.name,
      release: patch.release ?? record.release,
      seeded: patch.seeded ?? record.seeded,
    },
    record,
  );

/** The record with its load fields, or an empty list when the server was never set up. */
const readMillion = async (): Promise<MillionInfo[]> => {
  const info = await readInfo(MILLION);
  if (typeof info !== "object") {
    return [];
  }
  const loaded: unknown = Reflect.get(info, "loaded");
  const loadedUnder: unknown = Reflect.get(info, "loadedUnder");
  if (typeof loaded !== "number" || typeof loadedUnder !== "string") {
    throw new RefusalError(`${infoPath(MILLION)}: no load fields; run \`just servers-million\``);
  }
  return [withLoad(info, { loaded, loadedUnder })];
};

/** Starts the container, which is set up already or is set up now when it has a recovery file. */
const start = async (): Promise<ServerInfo> => {
  await requireFreePorts(SERVER.service);
  await compose(["up", "--wait", SERVER.service]);
  await DRIVER.afterStart(await connectionInfo(SERVER));
  const info = await connectionInfo(SERVER);
  return info;
};

/** Removes the volume and the record, so that the next start is of a new store. */
const empty = async (): Promise<void> => {
  await compose(["down", "--volumes", SERVER.service]);
  await removeInfo(MILLION);
};

/** The record of a server just set up: alice's JMAP account id and the release are known. */
const recordOf = async (started: Readonly<ServerInfo>, pinned: string): Promise<MillionInfo> => {
  const { alice, bob } = started.accounts;
  const info = withLoad(started, { loaded: NONE, loadedUnder: pinned });
  const record = patched(info, {
    accounts: {
      alice: {
        address: alice.address,
        jmapAccountId: await accountId(started, ALICE),
        login: alice.login,
        password: alice.password,
      },
      bob,
    },
    release: await DRIVER.release(started),
  });
  return record;
};

/** A new store: set up, with alice's mailboxes made and nothing loaded. */
const fresh = async (pinned: string): Promise<MillionInfo> => {
  await empty();
  await DRIVER.prepare(await newPasswords(MILLION));
  const started = await start();
  await DRIVER.createAccounts(started);
  await ensureMailboxes(started, ALICE, ROLES);
  const record = await recordOf(started, pinned);
  await writeInfo(record);
  return record;
};

/** Whether the server holds as many messages as the record says, as a load that stopped leaves. */
const holdsAsRecorded = async (record: Readonly<MillionInfo>): Promise<boolean> => {
  const held = await countEmails(record, ALICE);
  if (held !== record.loaded) {
    await say(
      `${MILLION}: holds ${held} messages, the record says ${record.loaded}; loading again`,
    );
    return false;
  }
  return true;
};

/**
 * The kept record brought up to date with the running container, or an empty list when it cannot
 * be trusted: it was written under another image, or the server holds another number of messages
 * than the record says.
 */
const resumed = async (kept: Readonly<MillionInfo>, pinned: string): Promise<MillionInfo[]> => {
  if (kept.loadedUnder !== pinned) {
    await say(`${MILLION}: loaded under another image; loading again`);
    return [];
  }
  const started = await start();
  const record = patched(kept, { address: started.address, image: started.image });
  await writeInfo(record);
  if (!(await holdsAsRecorded(record))) {
    return [];
  }
  return [record];
};

/** The record of a started server that is ready to take the next batch. */
const ready = async (): Promise<MillionInfo> => {
  const { digest: pinned } = await imageOf(SERVER.service);
  const [kept] = await readMillion();
  if (typeof kept === "object") {
    const [record] = await resumed(kept, pinned);
    if (typeof record === "object") {
      return record;
    }
  }
  const record = await fresh(pinned);
  return record;
};

/** The messages of one batch: the first index, one past the last, and how many go in a call. */
interface Range {
  readonly first: number;
  readonly last: number;
  readonly perCall: number;
}

/** Writes, imports and forgets messages [first, last), then raises `loaded` in the record. */
const loadBatch = async (
  record: Readonly<MillionInfo>,
  range: Readonly<Range>,
): Promise<MillionInfo> => {
  const files = await writeMail(range.first, range.last, BATCH_DIR);
  await importInCalls(record, ALICE, { files, perCall: range.perCall });
  await rm(BATCH_DIR, { force: true, recursive: true });
  const inbox = files.filter((message) => message.mailbox === "inbox").length;
  const loaded = withLoad(
    patched(record, {
      seeded: {
        calendarObjects: record.seeded.calendarObjects,
        cards: record.seeded.cards,
        inbox: record.seeded.inbox + inbox,
        messages: range.last,
        script: record.seeded.script,
      },
    }),
    { loaded: range.last, loadedUnder: record.loadedUnder },
  );
  await writeInfo(loaded);
  await say(`${MILLION}: ${range.last} of ${TOTAL} messages`);
  return loaded;
};

/** The first index of each batch still to load. */
const startsFrom = (loaded: number): readonly Readonly<{ first: number }>[] =>
  Array.from({ length: Math.ceil((TOTAL - loaded) / BATCH) }, (_item, step) => ({
    first: loaded + step * BATCH,
  }));

/**
 * Starts the server, sets it up when it is new, and loads messages 0 to a million of the mail
 * seed into alice's account in batches of 10,000, each written, imported and deleted in turn.
 * A load that stopped resumes from the record's `loaded`.
 */
export const loadMillion = async (): Promise<void> => {
  await requireEngine();
  await ensureAuthority(false);
  let record = await ready();
  const perCall = await maxObjectsInSet(record, ALICE);
  await inOrder(startsFrom(record.loaded), async (batch: Readonly<{ first: number }>) => {
    record = await loadBatch(record, {
      first: batch.first,
      last: Math.min(batch.first + BATCH, TOTAL),
      perCall,
    });
  });
  await say(`${MILLION}: ${record.loaded} messages loaded`);
};

/**
 * What the loaded server holds in alice's account, "absent" when it was never loaded, or
 * "stopped" when its record exists but its container does not run, as after a restart of the
 * machine.
 */
export const checkMillion = async (): Promise<"absent" | "stopped" | number> => {
  const info = await readInfo(MILLION);
  if (typeof info !== "object") {
    return "absent";
  }
  if (!(await isRunning(SERVER.service))) {
    return "stopped";
  }
  const total = await countEmails(info, ALICE);
  return total;
};
