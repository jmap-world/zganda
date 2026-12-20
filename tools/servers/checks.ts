// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The check of each listed protocol: a seeded account signs in and finds what the seed left. The
 * checks use curl, a client that is not ours (see curl.ts); ManageSieve, which curl does not
 * speak, goes through sieve.ts. Every check that can trusts the test authority alone. The
 * submission check sends mail, so it runs last, and only where its effect is expected.
 */

import { type Protocol, serverNamed } from "./table";
import { RefusalError, inOrder, say } from "../lib";
import { SCRIPT, listScripts } from "./sieve";
import { type ServerInfo, readInfo } from "./info";
import { type Verdict, submissionCheck } from "./submission-check";
import { child, list, text } from "../workflows";
import { curlAs, davCount, imapInbox, parsedJson } from "./curl";
import { entryOf, onBase } from "./http";

export interface Outcome {
  readonly server: string;
  readonly protocol: Protocol;
  readonly ok: boolean;
  readonly seen: string;
}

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

/** The release the seed recorded, or why there is none. */
const releaseOf = async (server: Readonly<{ name: string }>): Promise<string> => {
  const info = await readInfo(server.name);
  if (typeof info !== "object") {
    return "(not seeded)";
  }
  return info.release;
};

const outcomeLine = (outcome: Outcome): string => {
  if (outcome.ok) {
    return `  ${outcome.protocol}: ok`;
  }
  return `  ${outcome.protocol}: ${outcome.seen}`;
};

/** Prints a server's outcomes under its name and release. */
export const report = async (
  server: Readonly<{ name: string }>,
  outcomes: readonly Outcome[],
): Promise<void> => {
  await say(`${server.name} ${await releaseOf(server)}`);
  await inOrder(outcomes, async (outcome) => {
    await say(outcomeLine(outcome));
  });
};
