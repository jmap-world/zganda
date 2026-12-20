// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { PLACEHOLDER, fill, parseExchanges, redacted, render, withTag } from "./definition";
import { describe, expect, test } from "bun:test";
import { Buffer } from "node:buffer";

const TWO_DEFINITIONS = 2;

/** The test's stand-in for alice's password; `basic` and `sasl_plain` below encode it. */
const STAND_IN = "secret";

const FIELDS: Readonly<Record<string, string>> = {
  basic: "YWxpY2U6c2VjcmV0",
  host: "127.0.0.1:21001",
  login: "alice@example.test",
  password: STAND_IN,
  sasl_plain: "AGFsaWNlAHNlY3JldA==",
};

describe("filling a turn's template", () => {
  test("each field is replaced by its value", () => {
    expect(fill("LOGIN {login} {password}", FIELDS)).toBe("LOGIN alice@example.test secret");
  });

  test("a field with no value is refused", () => {
    expect(() => fill("{account_id}", FIELDS)).toThrow("{account_id}");
  });

  test("braces that are not a field, as in JSON or an IMAP literal, are kept", () => {
    expect(fill('{"a":{5}}', FIELDS)).toBe('{"a":{5}}');
  });

  test("the IMAP tag is a field like any other", () => {
    expect(fill("{tag} NOOP", withTag(FIELDS, "a1"))).toBe("a1 NOOP");
  });
});

describe("keeping credentials out of a recording", () => {
  test("every credential field holds the placeholder and no other field changes", () => {
    const shown = redacted(FIELDS);
    expect([shown["basic"], shown["password"], shown["sasl_plain"]]).toEqual([
      PLACEHOLDER,
      PLACEHOLDER,
      PLACEHOLDER,
    ]);
    expect(shown["login"]).toBe("alice@example.test");
  });

  test("the bytes sent hold the credential and the bytes recorded do not", () => {
    const turn = render("Authorization: Basic {basic}\r\n\r\n", FIELDS);
    expect(turn.sent).toContain("YWxpY2U6c2VjcmV0");
    expect(turn.recorded).toBe(`Authorization: Basic ${PLACEHOLDER}\r\n\r\n`);
  });

  test("the content length is the byte length of the body sent, the same in both", () => {
    const turn = render("Content-Length: {content_length}\r\n\r\n{password}é", FIELDS);
    const length = Buffer.byteLength("secreté");
    expect(turn.sent).toStartWith(`Content-Length: ${length}\r\n`);
    expect(turn.recorded).toStartWith(`Content-Length: ${length}\r\n`);
  });
});

/** Two definitions of one id, each for the servers its list names. */
const twice = (first: string, second: string): string =>
  [first, second]
    .map((servers) =>
      [
        "[[exchange]]",
        'id = "imap/greeting"',
        `servers = ${servers}`,
        'endpoint = "imap"',
        'framing = "imap"',
        "[[exchange.turn]]",
        'send = ""',
      ].join("\n"),
    )
    .join("\n");

describe("reading the definitions file", () => {
  test("an exchange is read with its protocol, turns, volatile and unordered patterns", () => {
    const [exchange = { protocol: "", turns: [], unordered: [], volatile: [] }] = parseExchanges(
      [
        "[[exchange]]",
        'id = "imap/greeting"',
        'servers = ["dovecot"]',
        'endpoint = "imap"',
        'framing = "imap"',
        "volatile = ['x']",
        "unordered = ['y']",
        "[[exchange.turn]]",
        'send = ""',
        "starttls = true",
      ].join("\n"),
    );
    expect(exchange.protocol).toBe("imap");
    expect(exchange.turns).toEqual([{ expectClose: false, send: "", starttls: true }]);
    expect(exchange.volatile).toEqual(["x"]);
    expect(exchange.unordered).toEqual(["y"]);
  });

  test("an id that is not <protocol>/<exchange> is refused", () => {
    expect(() =>
      parseExchanges(
        '[[exchange]]\nid = "greeting"\nendpoint = "imap"\nframing = "imap"\n[[exchange.turn]]\nsend = ""',
      ),
    ).toThrow("<protocol>/<exchange>");
  });

  test("a framing the recorder does not know is refused", () => {
    expect(() =>
      parseExchanges(
        '[[exchange]]\nid = "pop/greeting"\nendpoint = "pop"\nframing = "pop"\n[[exchange.turn]]\nsend = ""',
      ),
    ).toThrow("framing");
  });
});

describe("which servers an exchange is taken from", () => {
  test("an exchange that names no server is refused, since it would never be taken", () => {
    const head = '[[exchange]]\nid = "imap/greeting"\nendpoint = "imap"\nframing = "imap"\n';
    const turn = '[[exchange.turn]]\nsend = ""';
    expect(() => parseExchanges(`${head}${turn}`)).toThrow("at least one server");
    expect(() => parseExchanges(`${head}servers = []\n${turn}`)).toThrow("at least one server");
  });

  test("one id may be defined again for other servers", () => {
    expect(parseExchanges(twice('["dovecot"]', '["cyrus"]'))).toHaveLength(TWO_DEFINITIONS);
  });

  test("one id defined twice for the same server is refused", () => {
    expect(() => parseExchanges(twice('["dovecot"]', '["cyrus", "dovecot"]'))).toThrow(
      "twice for one server",
    );
  });
});
