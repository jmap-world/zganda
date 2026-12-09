// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * The check of each listed protocol: a seeded account signs in and finds what the seed left. The
 * checks use curl, a client that is not ours (see curl.ts); ManageSieve, which curl does not
 * speak, goes through sieve.ts. Every check that can trusts the test authority alone. The
 * submission check sends mail, so it runs last, and only where its effect is expected.
 */

import { type Protocol, serverNamed } from "./table";
import { RefusalError, inOrder } from "../lib";
import { SCRIPT, listScripts } from "./sieve";
import { type ServerInfo, readInfo } from "./info";
import { child, list, text } from "../workflows";
import { curlAs, davCount, imapInbox, parsedJson, targetOf } from "./curl";
import { entryOf, onBase } from "./http";
import { Buffer } from "node:buffer";
import { getRandomValues } from "node:crypto";
import { hostPort } from "./engine";
import { run } from "./command";
import { sleep } from "bun";

export interface Outcome {
  readonly server: string;
  readonly protocol: Protocol;
  readonly ok: boolean;
  readonly seen: string;
}

/** What a check saw, before the server and protocol are put to it. */
interface Verdict {
  readonly ok: boolean;
  readonly seen: string;
}

/** The address outside every test server that the submission check also sends to. */
export const OUTSIDE = "someone@example.org";

const SUCCESS = 0;
const MAILPIT_API = 8025;
const POLL_TRIES = 20;
const POLL_MILLISECONDS = 500;
const TOKEN_BYTES = 6;
const NONE = 0;
const ONE_MORE = 1;
const QUERY_LIMIT = 500;

const jmapCheck = async (info: ServerInfo): Promise<Verdict> => {
  const session = parsedJson(
    await curlAs(info, "alice", {
      args: ["--fail-with-body", "--location", entryOf(info, "jmap")],
    }),
  );
  const apiUrl = onBase(info, "jmap", text(child(session, "apiUrl", "")));
  const accountId = text(
    child(child(session, "primaryAccounts", {}), "urn:ietf:params:jmap:mail", ""),
  );
  const body = JSON.stringify({
    methodCalls: [["Email/query", { accountId, limit: QUERY_LIMIT }, "q"]],
    using: ["urn:ietf:params:jmap:core", "urn:ietf:params:jmap:mail"],
  });
  const answer = parsedJson(
    await curlAs(info, "alice", {
      args: [
        "--fail-with-body",
        "--header",
        "Content-Type: application/json",
        "--data-binary",
        "@-",
        apiUrl,
      ],
      input: body,
    }),
  );
  const [first] = list(child(answer, "methodResponses", []));
  const ids = list(child(list(first)[ONE_MORE], "ids", [])).length;
  return {
    ok: ids === info.seeded.messages,
    seen: `Email/query found ${ids} of ${info.seeded.messages} messages`,
  };
};

const imapCheck = async (info: ServerInfo): Promise<Verdict> => {
  const count = await imapInbox(info, "alice");
  return {
    ok: count === info.seeded.inbox,
    seen: `STATUS INBOX gave ${count} of ${info.seeded.inbox} messages`,
  };
};

const sieveCheck = async (info: ServerInfo): Promise<Verdict> => {
  const scripts = await listScripts(info, "alice");
  return {
    ok: scripts.includes(SCRIPT),
    seen: `LISTSCRIPTS named ${scripts.join(", ") || "nothing"}`,
  };
};

const caldavCheck = async (info: ServerInfo): Promise<Verdict> => {
  const count = await davCount(info, "caldav");
  const wanted = info.seeded.calendarObjects;
  return { ok: count === wanted, seen: `calendar-query listed ${count} of ${wanted} objects` };
};

const carddavCheck = async (info: ServerInfo): Promise<Verdict> => {
  const count = await davCount(info, "carddav");
  const wanted = info.seeded.cards;
  return { ok: count === wanted, seen: `addressbook-query listed ${count} of ${wanted} cards` };
};

/** The message the submission check sends: to bob, and to an address outside every server. */
const checkMessage = (info: ServerInfo, token: string): string =>
  [
    `From: <${info.accounts.alice.address}>`,
    `To: <${info.accounts.bob.address}>, <${OUTSIDE}>`,
    `Subject: submission check ${token}`,
    `Date: ${new Date().toUTCString().replace("GMT", "+0000")}`,
    `Message-ID: <${token}@example.test>`,
    "MIME-Version: 1.0",
    "Content-Type: text/plain; charset=us-ascii",
    "",
    "Sent by the server script's submission check.",
    "",
  ].join("\r\n");

/** The sink service a server sends to: the shared one, or its own beside it. */
const sinkOf = (server: Readonly<{ sink: string; service: string }>): string => {
  if (server.sink === "shared") {
    return "sink";
  }
  return `${server.service}-sink`;
};

/** Whether the sink holds the check's message to the outside address. */
const sinkHolds = async (info: ServerInfo, token: string): Promise<boolean> => {
  const server = await serverNamed(info.name);
  const port = await hostPort(sinkOf(server), MAILPIT_API);
  const query = encodeURIComponent(`to:${OUTSIDE} subject:${token}`);
  const ran = await run([
    "curl",
    "--silent",
    "--fail",
    `http://127.0.0.1:${port}/api/v1/search?query=${query}`,
  ]);
  if (ran.code !== SUCCESS) {
    return false;
  }
  return list(child(parsedJson(ran.stdout), "messages", [])).length > NONE;
};

const sinkSays = (sunk: boolean): string => {
  if (sunk) {
    return `the sink holds the copy to ${OUTSIDE}`;
  }
  return `the sink lacks the copy to ${OUTSIDE}`;
};

/** Waits, within a bound, until bob's inbox has one more message and the sink has its copy. */
const delivered = async (
  info: ServerInfo,
  wanted: Readonly<{ inbox: number; token: string }>,
  tries = POLL_TRIES,
): Promise<Verdict> => {
  const inbox = await imapInbox(info, "bob");
  const sunk = await sinkHolds(info, wanted.token);
  if ((inbox === wanted.inbox && sunk) || tries <= NONE) {
    return {
      ok: inbox === wanted.inbox && sunk,
      seen: `bob's inbox holds ${inbox} of ${wanted.inbox}; ${sinkSays(sunk)}`,
    };
  }
  await sleep(POLL_MILLISECONDS);
  const later = await delivered(info, wanted, tries - ONE_MORE);
  return later;
};

/** How many messages the submission check adds to bob's inbox. */
const arrivals = (relaysOnly: boolean): number => {
  if (relaysOnly) {
    return NONE;
  }
  return ONE_MORE;
};

const submissionCheck = async (info: ServerInfo): Promise<Verdict> => {
  const before = await imapInbox(info, "bob");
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
  const { relaysOnly } = await serverNamed(info.name);
  /* A server that relays to the sink alone leaves bob's inbox as it was; the sink holds the mail. */
  const verdict = await delivered(info, { inbox: before + arrivals(relaysOnly), token });
  return verdict;
};

const CHECKS: Readonly<Record<Protocol, (info: ServerInfo) => Promise<Verdict>>> = {
  caldav: caldavCheck,
  carddav: carddavCheck,
  imap: imapCheck,
  jmap: jmapCheck,
  managesieve: sieveCheck,
  submission: submissionCheck,
};

/** Checks one protocol of a seeded server; a failure of any kind is an outcome, not an error. */
export const check = async (info: ServerInfo, protocol: Protocol): Promise<Outcome> => {
  try {
    const verdict = await CHECKS[protocol](info);
    return { ok: verdict.ok, protocol, seen: verdict.seen, server: info.name };
  } catch (error) {
    if (error instanceof RefusalError) {
      return { ok: false, protocol, seen: error.message, server: info.name };
    }
    throw error;
  }
};

/** The protocols of a server in the order they are checked: the submission check last. */
export const checkOrder = (protocols: readonly Protocol[]): Protocol[] => [
  ...protocols.filter((protocol) => protocol !== "submission"),
  ...protocols.filter((protocol) => protocol === "submission"),
];

/** Checks every listed protocol of each named server; an unseeded server fails on each. */
export const checkAll = async (names: readonly string[]): Promise<Outcome[]> => {
  const outcomes: Outcome[] = [];
  await inOrder(
    names.map((name) => ({ name })),
    async ({ name }: Readonly<{ name: string }>) => {
      const server = await serverNamed(name);
      const info = await readInfo(name);
      await inOrder(
        checkOrder(server.protocols).map((protocol) => ({ protocol })),
        async ({ protocol }: Readonly<{ protocol: Protocol }>) => {
          if (typeof info !== "object") {
            outcomes.push({
              ok: false,
              protocol,
              seen: `not seeded: build/servers/${name}.json is missing`,
              server: name,
            });
            return;
          }
          outcomes.push(await check(info, protocol));
        },
      );
    },
  );
  return outcomes;
};
