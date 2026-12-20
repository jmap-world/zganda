// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The breaks of a JMAP call over Stalwart's plain HTTP listener, where every break point is a
 * protocol point: `Mailbox/set` creating a mailbox of a name used once, so that the server can be
 * asked afterwards, on its published HTTPS port, whether it acted on the request.
 */

import {
  type BreakPoint,
  type BreakResult,
  type HttpLengths,
  RESPONSE,
  httpBreaks,
  unbroken,
} from "./breaks";
import { accountId, call, session } from "./jmap";
import { child, list, text } from "../workflows";
import { resultOf, yesNo } from "./verdicts";
import { step, through } from "./broken";
import { Buffer } from "node:buffer";
import type { ServerInfo } from "./info";
import { getRandomValues } from "node:crypto";
import { inOrder } from "../lib";
import { sleep } from "bun";

const USING = ["urn:ietf:params:jmap:core", "urn:ietf:params:jmap:mail"];
const ARGUMENTS = 1;
const FIRST = 0;
const TOKEN_BYTES = 6;
/** How long a request the server acted on is given before the server is asked about it. */
const SETTLE_MILLISECONDS = 1000;

/** Where alice's JMAP requests go and her account, asked on the published HTTPS port. */
interface Target {
  readonly path: string;
  readonly accountId: string;
}

const targetOf = async (info: ServerInfo): Promise<Target> => {
  const apiUrl = text(child(await session(info, "alice"), "apiUrl", ""));
  return { accountId: await accountId(info, "alice"), path: new globalThis.URL(apiUrl).pathname };
};

/**
 * `Mailbox/set` creating one mailbox, over HTTP/1.1, asking the server to close the connection
 * after its answer, so that the answer's end and the close are two points of the exchange.
 */
const mailboxRequest = (info: ServerInfo, target: Target, name: string): string => {
  const body = JSON.stringify({
    methodCalls: [
      ["Mailbox/set", { accountId: target.accountId, create: { new: { name } } }, "c1"],
    ],
    using: USING,
  });
  const { login, password } = info.accounts.alice;
  return [
    `POST ${target.path} HTTP/1.1`,
    "Host: stalwart.example.test",
    `Authorization: Basic ${Buffer.from(`${login}:${password}`).toString("base64")}`,
    "Content-Type: application/json",
    `Content-Length: ${Buffer.byteLength(body)}`,
    "Connection: close",
    "",
    body,
  ].join("\r\n");
};

/** Whether alice holds a mailbox of the name, asked on the published HTTPS port. */
const hasMailbox = async (info: ServerInfo, target: Target, name: string): Promise<boolean> => {
  const [answer] = await call(info, "alice", {
    methodCalls: [["Mailbox/get", { accountId: target.accountId, properties: ["name"] }, "m"]],
    using: USING,
  });
  return list(child(list(answer)[ARGUMENTS], "list", [])).some(
    (mailbox) => text(child(mailbox, "name", "")) === name,
  );
};

/** Each break of the JMAP call, after the call run whole, which gives the response's length. */
export const jmapResults = async (info: ServerInfo): Promise<BreakResult[]> => {
  const target = await targetOf(info);
  const results: BreakResult[] = [];
  const lengths: HttpLengths[] = [];
  /*
   * A token new to this run, of fixed length, so that a mailbox left by an earlier run cannot
   * answer for this one and every request of the run has the same length.
   */
  const token = Buffer.from(getRandomValues(new Uint8Array(TOKEN_BYTES))).toString("hex");
  const show = async (point: BreakPoint): Promise<void> => {
    const mailbox = `zganda-break-${token}-${results.length}`;
    const request = mailboxRequest(info, target, mailbox);
    const done = await through(
      info,
      { endpoint: "http-plain", fault: point.fault, name: `zganda-jmap-${results.length}` },
      [
        step(RESPONSE, { accepts: "HTTP/1.1 200", framing: "http", send: request }),
        step("the close", { timed: true }),
      ],
    );
    await sleep(SETTLE_MILLISECONDS);
    const acted = await hasMailbox(info, target, mailbox);
    lengths.push({ request: Buffer.byteLength(request), response: done.answers[FIRST] ?? FIRST });
    const actedText = `mailbox ${mailbox} exists: ${yesNo(acted)}`;
    results.push(resultOf("jmap", point, { acted, actedText, seen: done.observation }));
  };
  await show(unbroken(true));
  const [whole = { request: FIRST, response: FIRST }] = lengths;
  await inOrder(httpBreaks(whole), show);
  return results;
};
