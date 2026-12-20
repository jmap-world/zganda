// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The sink, a Mailpit that holds the outgoing mail of the test servers so that none leaves the
 * machine. The submission check asks its API whether the message it sent arrived there.
 */

import { child, list } from "../workflows";
import type { ServerInfo } from "./info";
import { hostPort } from "./engine";
import { parsedJson } from "./curl";
import { run } from "./command";
import { serverNamed } from "./table";

const SUCCESS = 0;
const MAILPIT_API = 8025;
const NONE = 0;

/** The sink service a server sends to: the shared one, or its own beside it. */
const sinkOf = (server: Readonly<{ sink: string; service: string }>): string => {
  if (server.sink === "shared") {
    return "sink";
  }
  return `${server.service}-sink`;
};

/**
 * A recipient of the check's message as the sink lists it: `to` for an address in the header, and
 * `bcc` for one that only the envelope named.
 */
export interface Recipient {
  readonly field: "to" | "bcc";
  readonly address: string;
}

/** Whether the sink holds the check's message with one recipient listed. */
const sinkHoldsFor = async (
  info: ServerInfo,
  wanted: Readonly<{ recipient: Recipient; token: string }>,
): Promise<boolean> => {
  const server = await serverNamed(info.name);
  const port = await hostPort(sinkOf(server), MAILPIT_API);
  const query = encodeURIComponent(
    `${wanted.recipient.field}:${wanted.recipient.address} subject:${wanted.token}`,
  );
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

/** Whether the sink holds the check's message for each of the recipients. */
export const sinkHolds = async (
  info: ServerInfo,
  wanted: Readonly<{ recipients: readonly Recipient[]; token: string }>,
): Promise<boolean> => {
  const found = await Promise.all(
    wanted.recipients.map(async (recipient) => {
      const holds = await sinkHoldsFor(info, { recipient, token: wanted.token });
      return holds;
    }),
  );
  return found.every(Boolean);
};

/** What the sink held, in words, for the recipients. */
export const sinkSays = (sunk: boolean, recipients: readonly Recipient[]): string => {
  const names = recipients
    .map((recipient) => `${recipient.address} (${recipient.field})`)
    .join(" and ");
  if (sunk) {
    return `the sink holds the copy to ${names}`;
  }
  return `the sink lacks the copy to ${names}`;
};
