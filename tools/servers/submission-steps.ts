// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * A submission over STARTTLS written out step by step, for the breaks: alice signs in and sends
 * one message to bob and to the outside address, told apart from every other by its token.
 */

import { type Step, step } from "./broken";
import { Buffer } from "node:buffer";
import { OUTSIDE } from "./submission-check";
import type { Observation } from "./breaks";
import type { ServerInfo } from "./info";

/** The client's first command, which a plain-text break cuts part-way. */
export const COMMAND = "EHLO client.example.test\r\n";
const QUIT = "QUIT";

const message = (info: ServerInfo, token: string): string =>
  [
    `From: <${info.accounts.alice.address}>`,
    `To: <${OUTSIDE}>`,
    `Subject: zganda-break ${token}`,
    `Date: ${new Date().toUTCString().replace("GMT", "+0000")}`,
    `Message-ID: <${token}@example.test>`,
    "MIME-Version: 1.0",
    "Content-Type: text/plain; charset=us-ascii",
    "",
    "Sent through the fault-injecting proxy.",
    ".",
    "",
  ].join("\r\n");

const saslPlain = (info: ServerInfo): string => {
  const { login, password } = info.accounts.alice;
  return Buffer.from(`\0${login}\0${password}`).toString("base64");
};

const smtp = (name: string, fields: Readonly<{ accepts: string; send: string }>): Step =>
  step(name, { accepts: fields.accepts, framing: "smtp", send: fields.send });

export const submissionSteps = (info: ServerInfo, token: string): Step[] => [
  smtp("the greeting", { accepts: "220", send: "" }),
  smtp("EHLO", { accepts: "250", send: COMMAND }),
  smtp("STARTTLS", { accepts: "220", send: "STARTTLS\r\n" }),
  step("the TLS handshake", { handshake: true }),
  smtp("EHLO in TLS", { accepts: "250", send: COMMAND }),
  smtp("AUTH", { accepts: "235", send: `AUTH PLAIN ${saslPlain(info)}\r\n` }),
  smtp("MAIL", { accepts: "250", send: `MAIL FROM:<${info.accounts.alice.address}>\r\n` }),
  smtp("RCPT bob", { accepts: "250", send: `RCPT TO:<${info.accounts.bob.address}>\r\n` }),
  smtp("RCPT outside", { accepts: "250", send: `RCPT TO:<${OUTSIDE}>\r\n` }),
  smtp("DATA", { accepts: "354", send: "DATA\r\n" }),
  smtp("the message", { accepts: "250", send: message(info, token) }),
  smtp(QUIT, { accepts: "221", send: `${QUIT}\r\n` }),
];

/** Whether the client saw the server take the message: its answer to the message arrived. */
export const accepted = (seen: Observation): boolean =>
  seen.ending === "whole" || seen.step === QUIT;
