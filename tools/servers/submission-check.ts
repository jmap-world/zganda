// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The submission check: alice sends one message, through the server's submission endpoint, to bob
 * and to an address outside every test server. Bob's copy must reach his inbox and the outside
 * copy the sink. It is the one check that sends mail, so it leaves the server changed.
 */

import { type Recipient, sinkHolds, sinkSays } from "./sink";
import { RefusalError, inOrder } from "../lib";
import { type ServerInfo, readInfo } from "./info";
import { curlAs, imapInbox, targetOf } from "./curl";
import { readTable, serverNamed } from "./table";
import { Buffer } from "node:buffer";
import { getRandomValues } from "node:crypto";
import { isRunning } from "./engine";
import { sleep } from "bun";

/** What a check saw, before the server and protocol are put to it. */
export interface Verdict {
  readonly ok: boolean;
  readonly seen: string;
}

/** The address outside every test server that the submission check also sends to. */
export const OUTSIDE = "someone@example.org";

const POLL_TRIES = 20;
const POLL_MILLISECONDS = 500;
const TOKEN_BYTES = 6;
const NONE = 0;
const ONE_MORE = 1;

/**
 * The message the submission check sends. Its header names only the outside address; bob is an
 * envelope recipient alone, so a sink that holds the message shows him as Bcc and the two copies
 * can be told apart.
 */
const checkMessage = (info: ServerInfo, token: string): string =>
  [
    `From: <${info.accounts.alice.address}>`,
    `To: <${OUTSIDE}>`,
    `Subject: submission check ${token}`,
    `Date: ${new Date().toUTCString().replace("GMT", "+0000")}`,
    `Message-ID: <${token}@example.test>`,
    "MIME-Version: 1.0",
    "Content-Type: text/plain; charset=us-ascii",
    "",
    "Sent by the server script's submission check.",
    "",
  ].join("\r\n");

/**
 * What the submission check expects once it has sent: the sink's copies, and bob's inbox count in
 * the record of the server that holds his mail.
 */
interface Expected {
  readonly inbox: number;
  readonly mailboxes: ServerInfo;
  readonly recipients: readonly Recipient[];
  readonly token: string;
}

/** Waits, within a bound, until bob's inbox has its expected count and the sink has every copy. */
const delivered = async (
  info: ServerInfo,
  wanted: Expected,
  tries = POLL_TRIES,
): Promise<Verdict> => {
  const inbox = await imapInbox(wanted.mailboxes, "bob");
  const sunk = await sinkHolds(info, wanted);
  if ((inbox === wanted.inbox && sunk) || tries <= NONE) {
    return {
      ok: inbox === wanted.inbox && sunk,
      seen: `bob's inbox holds ${inbox} of ${wanted.inbox}; ${sinkSays(sunk, wanted.recipients)}`,
    };
  }
  await sleep(POLL_MILLISECONDS);
  const later = await delivered(info, wanted, tries - ONE_MORE);
  return later;
};

/**
 * The record of the server that holds the accounts' mail: the server's own, or that of the server
 * whose accounts it uses, where bob's copy is delivered.
 */
const mailboxesOf = async (info: ServerInfo): Promise<ServerInfo> => {
  const { accountsOf } = await serverNamed(info.name);
  if (accountsOf === info.name) {
    return info;
  }
  const owner = await readInfo(accountsOf);
  if (typeof owner !== "object") {
    throw new RefusalError(
      `uses the accounts of ${accountsOf}, which is not seeded: run \`just servers-up ${accountsOf}\``,
    );
  }
  return owner;
};

/**
 * Refuses, naming the server, when one that a submission passes through does not run: the server
 * whose accounts this one uses, and every server that uses the same accounts. Such servers relay
 * to and deliver through each other, and a stopped one would otherwise show only as a bare reply
 * code from the server that was asked.
 */
const requireCompanions = async (name: string): Promise<void> => {
  const servers = await readTable();
  const { accountsOf } = await serverNamed(name);
  const companions = servers.filter(
    (server) => server.name === accountsOf || server.accountsOf === accountsOf,
  );
  await inOrder(companions, async (companion) => {
    if (!(await isRunning(companion.service))) {
      throw new RefusalError(
        `${companion.name} is not running: run \`just servers-up ${accountsOf}\``,
      );
    }
  });
};

/**
 * Sends one message from alice to bob and to the outside address. Bob's copy is delivered to his
 * inbox, which gains one message, and the outside copy reaches the sink.
 */
export const submissionCheck = async (info: ServerInfo): Promise<Verdict> => {
  await requireCompanions(info.name);
  const mailboxes = await mailboxesOf(info);
  const before = await imapInbox(mailboxes, "bob");
  const token = Buffer.from(getRandomValues(new Uint8Array(TOKEN_BYTES))).toString("hex");
  const target = targetOf(info, "submission", "smtp");
  await curlAs(info, "alice", {
    args: [
      ...target.flags,
      target.url,
      "--login-options",
      "AUTH=PLAIN",
      "--mail-from",
      info.accounts.alice.address,
      "--mail-rcpt",
      info.accounts.bob.address,
      "--mail-rcpt",
      OUTSIDE,
      "--upload-file",
      "-",
    ],
    input: checkMessage(info, token),
  });
  const verdict = await delivered(info, {
    inbox: before + ONE_MORE,
    mailboxes,
    recipients: [{ address: OUTSIDE, field: "to" }],
    token,
  });
  return verdict;
};
