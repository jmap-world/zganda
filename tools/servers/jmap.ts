// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * JMAP (RFC 8620, RFC 8621) as the seed needs it: the session, method calls, the six mailboxes
 * by role, the upload and import of generated messages, and a count of an account's mail. Calls
 * are made one at a time, since a server limits how many run at once, and every method error is
 * a refusal that quotes the server.
 */

import type { Person, ServerInfo } from "./info";
import { RefusalError, inOrder } from "../lib";
import { child, isRecord, list, text } from "../workflows";
import { entryOf, onBase, sendOk } from "./http";
import type { MailFile } from "./mail";
import { file } from "bun";

const CORE = "urn:ietf:params:jmap:core";
const MAIL = "urn:ietf:params:jmap:mail";
const USING = [CORE, MAIL];
const ENDPOINT = "jmap";
const MILLISECONDS = 1000;
const QUERY_LIMIT = 500;
/**
 * How many messages one Email/import call carries: the most every test server takes. James refuses
 * more than five in one call, and its session document does not say so.
 */
const IMPORT_BATCH = 5;
const START = 0;
const ONE = 1;
const ARGUMENTS = 1;

/** The names a mailbox of each role is made with when the account lacks it. */
export const MAILBOX_NAMES: Readonly<Record<string, string>> = {
  archive: "Archive",
  drafts: "Drafts",
  inbox: "Inbox",
  junk: "Junk",
  sent: "Sent",
  trash: "Trash",
};

/** The session resource, as the server answers it at the endpoint's discovery path. */
export const session = async (info: ServerInfo, account: Person): Promise<unknown> => {
  const answer = await sendOk(info, account, {
    method: "GET",
    url: entryOf(info, ENDPOINT),
  });
  const parsed: unknown = await answer.json();
  return parsed;
};

/** The account's mail account id, from the session's primary accounts. */
export const accountId = async (info: ServerInfo, account: Person): Promise<string> => {
  const primary = child(await session(info, account), "primaryAccounts", {});
  const found = text(child(primary, MAIL, ""));
  if (found === "") {
    throw new RefusalError(`${info.name}: the session of ${account} names no mail account`);
  }
  return found;
};

const refuseErrors = (info: ServerInfo, responses: readonly unknown[]): void => {
  const failed = responses.filter((response) => list(response)[START] === "error");
  if (failed.length > START) {
    throw new RefusalError(`${info.name}: JMAP error ${JSON.stringify(failed)}`);
  }
};

/** A JMAP request: the capabilities it uses and its method calls. */
export interface Calls {
  readonly using: readonly string[];
  readonly methodCalls: readonly unknown[];
}

/** Makes a request of method calls and returns the method responses; any error is a refusal. */
export const call = async (info: ServerInfo, account: Person, calls: Calls): Promise<unknown[]> => {
  const { methodCalls, using } = calls;
  const apiUrl = text(child(await session(info, account), "apiUrl", ""));
  const answer = await sendOk(info, account, {
    body: JSON.stringify({ methodCalls, using }),
    headers: { "Content-Type": "application/json" },
    method: "POST",
    url: onBase(info, ENDPOINT, apiUrl),
  });
  const responses = list(child(await answer.json(), "methodResponses", []));
  refuseErrors(info, responses);
  return responses;
};

/** The arguments of the first method response. */
const firstArguments = (responses: readonly unknown[]): unknown =>
  list(responses[START])[ARGUMENTS];

/** The account's mailboxes, as role to id; a mailbox without a role is left out. */
export const mailboxRoles = async (
  info: ServerInfo,
  account: Person,
): Promise<Map<string, string>> => {
  const id = await accountId(info, account);
  const responses = await call(info, account, {
    methodCalls: [["Mailbox/get", { accountId: id, properties: ["role"] }, "m"]],
    using: USING,
  });
  const mailboxes = list(child(firstArguments(responses), "list", []));
  return new Map(
    mailboxes
      .filter((mailbox) => text(child(mailbox, "role", "")) !== "")
      .map((mailbox) => [text(child(mailbox, "role", "")), text(child(mailbox, "id", ""))]),
  );
};

/** Makes each mailbox of `roles` the account lacks, with its role and usual name. */
export const ensureMailboxes = async (
  info: ServerInfo,
  account: Person,
  roles: readonly string[],
): Promise<void> => {
  const present = await mailboxRoles(info, account);
  const missing = roles.filter((role) => !present.has(role));
  if (missing.length === START) {
    return;
  }
  const create = Object.fromEntries(
    missing.map((role) => [role, { name: MAILBOX_NAMES[role] ?? role, role }]),
  );
  const responses = await call(info, account, {
    methodCalls: [["Mailbox/set", { accountId: await accountId(info, account), create }, "c"]],
    using: USING,
  });
  const notCreated = child(firstArguments(responses), "notCreated", {});
  if (isRecord(notCreated) && Object.keys(notCreated).length > START) {
    throw new RefusalError(`${info.name}: Mailbox/set refused ${JSON.stringify(notCreated)}`);
  }
};

const upload = async (
  info: ServerInfo,
  account: Person,
  message: Readonly<{ path: string; uploadUrl: string }>,
): Promise<string> => {
  const bytes = await file(message.path).bytes();
  const answer = await sendOk(info, account, {
    body: bytes,
    headers: { "Content-Type": "message/rfc822" },
    method: "POST",
    url: onBase(info, ENDPOINT, message.uploadUrl),
  });
  return text(child(await answer.json(), "blobId", ""));
};

/** What an import needs besides the messages: the account, its mailboxes and the uploads. */
interface Batch {
  readonly id: string;
  readonly roles: Readonly<Record<string, string>>;
  readonly blobs: Readonly<Record<number, string>>;
  readonly messages: readonly MailFile[];
}

const importEntry = (batch: Batch, message: MailFile): unknown => ({
  blobId: batch.blobs[message.index],
  keywords: Object.fromEntries(message.keywords.map((keyword) => [keyword, true])),
  mailboxIds: { [batch.roles[message.mailbox] ?? message.mailbox]: true },
  receivedAt: new Date(message.date * MILLISECONDS).toISOString(),
});

const importBatch = async (info: ServerInfo, account: Person, batch: Batch): Promise<void> => {
  const emails = Object.fromEntries(
    batch.messages.map((message) => [`m${message.index}`, importEntry(batch, message)]),
  );
  const responses = await call(info, account, {
    methodCalls: [["Email/import", { accountId: batch.id, emails }, "i"]],
    using: USING,
  });
  const notCreated = child(firstArguments(responses), "notCreated", {});
  if (isRecord(notCreated) && Object.keys(notCreated).length > START) {
    throw new RefusalError(`${info.name}: Email/import refused ${JSON.stringify(notCreated)}`);
  }
};

/** The messages in groups of `size`, in order, so that no request grows past a limit. */
const inBatches = (files: readonly MailFile[], size: number): (readonly MailFile[])[] => {
  const groups: (readonly MailFile[])[] = [];
  for (let first = START; first < files.length; first += size) {
    groups.push(files.slice(first, first + size));
  }
  return groups;
};

/** How many objects the session lets one `/set` or `/import` call carry. */
export const maxObjectsInSet = async (info: ServerInfo, account: Person): Promise<number> => {
  const capabilities = child(await session(info, account), "capabilities", {});
  const limit = child(child(capabilities, CORE, {}), "maxObjectsInSet", "");
  if (typeof limit !== "number" || limit < ONE) {
    throw new RefusalError(`${info.name}: the session states no maxObjectsInSet`);
  }
  return limit;
};

/** The messages to import, and how many one Email/import call may carry. */
export interface Import {
  readonly files: readonly MailFile[];
  readonly perCall: number;
}

/**
 * Uploads each message and imports it into the mailbox of its role, with its keywords and its
 * date as the received date, `perCall` messages to a call. The mailboxes must exist (see
 * `ensureMailboxes`).
 */
export const importInCalls = async (
  info: ServerInfo,
  account: Person,
  work: Import,
): Promise<void> => {
  const { files } = work;
  const state = await session(info, account);
  const id = await accountId(info, account);
  const uploadUrl = text(child(state, "uploadUrl", "")).replace("{accountId}", id);
  const blobs: Record<number, string> = {};
  await inOrder(files, async (message) => {
    blobs[message.index] = await upload(info, account, { path: message.path, uploadUrl });
  });
  const roles = Object.fromEntries(await mailboxRoles(info, account));
  await inOrder(inBatches(files, work.perCall), async (messages) => {
    await importBatch(info, account, { blobs, id, messages, roles });
  });
};

/**
 * Uploads each message and imports it, as `importInCalls` does, five to a call: the most every
 * test server takes.
 */
export const importMessages = async (
  info: ServerInfo,
  account: Person,
  files: readonly MailFile[],
): Promise<void> => {
  await importInCalls(info, account, { files, perCall: IMPORT_BATCH });
};

/** How many messages the account holds, in every mailbox. */
export const countEmails = async (info: ServerInfo, account: Person): Promise<number> => {
  const responses = await call(info, account, {
    methodCalls: [
      [
        "Email/query",
        { accountId: await accountId(info, account), calculateTotal: true, limit: QUERY_LIMIT },
        "q",
      ],
    ],
    using: USING,
  });
  const found = firstArguments(responses);
  const total = child(found, "total", "");
  if (typeof total === "number") {
    return total;
  }
  /*
   * James ignores calculateTotal. Its list of ids is then the whole answer only when it is
   * shorter than the limit; a full list may be cut off, which no count can come from.
   */
  const ids = list(child(found, "ids", []));
  if (ids.length < QUERY_LIMIT) {
    return ids.length;
  }
  throw new RefusalError(`${info.name}: Email/query gave no total for a full page of ids`);
};
