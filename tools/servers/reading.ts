// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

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

/**
 * Whether the server was seeded and every protocol that only reads still answers as seeded. A
 * seeded server with no such protocol, one listed for submission alone, holds nothing to read
 * back, and its record is enough: seeding it again would only run the check that sends mail.
 */
export const stillSeeded = async (server: Server): Promise<boolean> => {
  if (typeof (await readInfo(server.name)) !== "object") {
    return false;
  }
  if (!server.protocols.some((protocol) => protocol !== "submission")) {
    return true;
  }
  const outcomes = await readingChecks(server);
  return outcomes.length > NONE && outcomes.every((outcome) => outcome.ok);
};
