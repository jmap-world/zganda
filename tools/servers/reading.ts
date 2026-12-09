// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * The checks that only read, which leave a server as it was: they tell `up` whether a started
 * server still holds its seed and `status` what answers.
 */

import { type Outcome, check } from "./checks";
import type { Server } from "./table";
import { readInfo } from "./info";

const NONE = 0;

/** Checks the protocols that only read, which leaves the server as it was. */
export const readingChecks = async (server: Server): Promise<Outcome[]> => {
  const info = await readInfo(server.name);
  if (typeof info !== "object") {
    return [];
  }
  const protocols = server.protocols.filter((protocol) => protocol !== "submission");
  const outcomes = await Promise.all(
    protocols.map(async (protocol) => {
      const outcome = await check(info, protocol);
      return outcome;
    }),
  );
  return outcomes;
};

/** Whether the server was seeded and every protocol that only reads still answers as seeded. */
export const stillSeeded = async (server: Server): Promise<boolean> => {
  const outcomes = await readingChecks(server);
  return outcomes.length > NONE && outcomes.every((outcome) => outcome.ok);
};
