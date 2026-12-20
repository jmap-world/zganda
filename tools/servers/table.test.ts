// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { describe, expect, test } from "bun:test";
import { serversOf } from "./table";

/** One `[[server]]` table listed for submission, with the extra lines given. */
const server = (name: string, extra = ""): string =>
  [
    "[[server]]",
    `name = "${name}"`,
    `service = "${name}"`,
    `profile = "${name}"`,
    'protocols = ["submission"]',
    'release_from = "image tag"',
    'sink = "shared"',
    extra,
    `[server.endpoints.submission]`,
    "port = 465",
    'security = "tls"',
    "",
  ].join("\n");

describe("a server's `accounts_of`", () => {
  test("naming a server listed before it gives that server's name", () => {
    const servers = serversOf(server("owner") + server("user", 'accounts_of = "owner"'));
    expect(servers.map((each) => each.accountsOf)).toEqual(["owner", "owner"]);
  });

  test("naming a server that is not in the table is refused", () => {
    expect(() => serversOf(server("owner") + server("user", 'accounts_of = "nobody"'))).toThrow(
      'user: `accounts_of` must name a server listed before it that holds its own accounts, not "nobody"',
    );
  });

  test("naming a server that itself uses another's accounts is refused", () => {
    const table =
      server("owner") +
      server("middle", 'accounts_of = "owner"') +
      server("user", 'accounts_of = "middle"');
    expect(() => serversOf(table)).toThrow(
      'user: `accounts_of` must name a server listed before it that holds its own accounts, not "middle"',
    );
  });
});
