// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The breaks of IMAP on Stalwart's listener that starts in the clear, at the protocol points of
 * the plain text before STARTTLS. Nothing in the exchange changes the server, so nothing is
 * asked of it afterwards.
 */

import {
  type BreakPoint,
  type BreakResult,
  type PlainLengths,
  plainBreaks,
  unbroken,
} from "./breaks";
import { RefusalError, inOrder } from "../lib";
import { type Run, type Step, step, through } from "./broken";
import type { ServerInfo } from "./info";
import { resultOf } from "./verdicts";

const FIRST = 0;
const SECOND = 1;
const THIRD = 2;
const COMMAND = "a1 CAPABILITY\r\n";

/** IMAP up to STARTTLS and past it, to the end of the session. */
const imapSteps: readonly Step[] = [
  step("the greeting", { accepts: "* OK", framing: "imap" }),
  step("a1 CAPABILITY", { accepts: "* CAPABILITY", framing: "imap", send: COMMAND, tag: "a1" }),
  step("a2 STARTTLS", { accepts: "a2 OK", framing: "imap", send: "a2 STARTTLS\r\n", tag: "a2" }),
  step("the TLS handshake", { handshake: true }),
  step("a3 CAPABILITY", {
    accepts: "* CAPABILITY",
    framing: "imap",
    send: "a3 CAPABILITY\r\n",
    tag: "a3",
  }),
  step("a4 LOGOUT", { accepts: "* BYE", framing: "imap", send: "a4 LOGOUT\r\n", tag: "a4" }),
];

/**
 * The plain-text lengths of a line exchange: the client's first command, and the server's
 * greeting, answer to that command and answer to STARTTLS as they crossed the proxy.
 */
export const plainLengths = (run: Run, command: string): PlainLengths => ({
  answer: run.answers[SECOND] ?? FIRST,
  command: command.length,
  greeting: run.answers[FIRST] ?? FIRST,
  starttls: run.answers[THIRD] ?? FIRST,
});

/** The breaks of IMAP before STARTTLS, after the exchange run whole. */
export const imapResults = async (info: ServerInfo): Promise<BreakResult[]> => {
  const results: BreakResult[] = [];
  const runs: Run[] = [];
  const show = async (point: BreakPoint): Promise<void> => {
    const run = await through(
      info,
      { endpoint: "imap-starttls", fault: point.fault, name: `zganda-imap-${results.length}` },
      imapSteps,
    );
    runs.push(run);
    const actedText = "nothing to act on";
    results.push(resultOf("imap", point, { acted: false, actedText, seen: run.observation }));
  };
  await show(unbroken(false));
  const [whole] = runs;
  if (typeof whole !== "object") {
    throw new RefusalError("imap: the exchange through the proxy did not run");
  }
  const steps = {
    command: "a1 CAPABILITY",
    greeting: "the greeting",
    handshake: "the TLS handshake",
  };
  await inOrder(plainBreaks(plainLengths(whole, COMMAND), steps), show);
  return results;
};
