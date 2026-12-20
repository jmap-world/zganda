// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { type Entry, type Info, difference, readWarc, releaseOf, writeWarc } from "./warc";
import { describe, expect, test } from "bun:test";
import { masked } from "./patterns";

const INFO: Info = {
  digest: "sha256:00",
  endpoint: "jmap",
  entries: [],
  image: "example/server:1.0.0",
  protocol: "jmap",
  release: "1.0.0",
  security: "tls",
  server: "example",
};

const RESPONSE = "HTTP/1.1 200 OK\r\ndate: Mon, 01 Jan 2001 00:00:00 GMT\r\n\r\n{}";

const entry = (type: Entry["type"], block: string): Entry => ({
  block,
  contentType: `application/http;msgtype=${type}`,
  security: "tls",
  target: "https://127.0.0.1:443/jmap/",
  type,
});

const file = (response: string, info: Info = INFO): string =>
  writeWarc(info, [entry("request", "GET / HTTP/1.1\r\n\r\n"), entry("response", response)]);

const DATE = [String.raw`(?m)^[Dd]ate: [^\r]*`];
const MASKED_DATE = { unordered: [], volatile: DATE };

const listing = (items: readonly string[]): string =>
  `HTTP/1.1 207 Multi-Status\r\n\r\n<multistatus>${items.join("")}</multistatus>`;
const RESPONSES = { unordered: ["(?s)<response>.*?</response>"], volatile: DATE };
const ONE = "<response><href>/a.ics</href></response>";
const TWO = "<response><href>/b.ics</href></response>";
const THREE = "<response><href>/c.ics</href></response>";

const ehlo = (mechanisms: string): string =>
  `250-cyrus.example.test\r\n250-AUTH ${mechanisms}\r\n250 8BITMIME\r\n`;
const MECHANISMS = {
  unordered: [String.raw`(?m)(?<=^250-AUTH(?: [A-Z0-9-]+)*) [A-Z0-9-]+`],
  volatile: [],
};

describe("writing a recording", () => {
  test("each record is a version line, headers, its length, a blank line, the block and two CRLFs", () => {
    const text = writeWarc(INFO, [entry("response", "abc")]);
    const second = text.slice(text.lastIndexOf("WARC/1.1"));
    expect(second).toStartWith("WARC/1.1\r\nWARC-Type: response\r\n");
    expect(second).toContain("WARC-Record-ID: <urn:uuid:00000000-0000-0000-0000-000000000002>\r\n");
    expect(second).toContain("WARC-Date: 2026-01-01T00:00:00Z\r\n");
    expect(second).toEndWith("Content-Length: 3\r\n\r\nabc\r\n\r\n");
  });

  test("the first record is a warcinfo whose image and digest are separate fields", () => {
    const [first = { block: "", headers: [] }] = readWarc(file(RESPONSE));
    expect(first.headers).toContain("WARC-Type: warcinfo");
    expect(first.block).toContain("image: example/server:1.0.0\r\ndigest: sha256:00\r\n");
  });

  test("no record carries a digest", () => {
    expect(file(RESPONSE)).not.toContain("Digest");
  });

  test("the same exchange written twice is the same text", () => {
    expect(file(RESPONSE)).toBe(file(RESPONSE));
  });

  test("a block that holds CRLF CRLF and bytes outside ASCII reads back whole", () => {
    const block = "a\r\n\r\nbÿ";
    const blocks = readWarc(file(block)).map((record) => record.block);
    expect(blocks).toContain(block);
  });
});

describe("masking volatile values", () => {
  test("a leading (?m) is read as the multiline flag", () => {
    expect(masked(RESPONSE, DATE)).toBe("HTTP/1.1 200 OK\r\n<volatile>\r\n\r\n{}");
  });
});

describe("comparing a fresh recording with the tracked one", () => {
  test("recordings that differ only in a volatile value agree", () => {
    const later = RESPONSE.replace("2001", "2002");
    expect(difference(file(later), file(RESPONSE), MASKED_DATE)).toBe("");
  });

  test("a changed byte outside the mask names the record and the offset", () => {
    expect(difference(file(`${RESPONSE}x`), file(RESPONSE), MASKED_DATE)).toBe(
      "record 3 differs at byte 33 of its masked block",
    );
  });

  test("a new digest alone is no difference", () => {
    const moved: Info = {
      digest: "sha256:01",
      endpoint: INFO.endpoint,
      entries: INFO.entries,
      image: INFO.image,
      protocol: INFO.protocol,
      release: INFO.release,
      security: INFO.security,
      server: INFO.server,
    };
    expect(difference(file(RESPONSE, moved), file(RESPONSE), MASKED_DATE)).toBe("");
  });

  test("the release is read from the warcinfo", () => {
    expect(releaseOf(file(RESPONSE))).toBe("1.0.0");
  });
});

describe("comparing lists whose order the server does not keep", () => {
  const ALL = file(listing([ONE, TWO, THREE]));
  const OFFERED = file(ehlo("NTLM CRAM-MD5 LOGIN PLAIN"));

  test("a listing whose responses come in another order agrees", () => {
    const fresh = file(listing([THREE, ONE, TWO]));
    expect(difference(fresh, ALL, RESPONSES)).toBe("");
  });

  test("a listing that lacks a response differs", () => {
    const fresh = file(listing([THREE, ONE]));
    expect(difference(fresh, ALL, RESPONSES)).not.toBe("");
  });

  test("a listing with one response more differs", () => {
    const fresh = file(listing([TWO, ONE, THREE, TWO]));
    expect(difference(fresh, ALL, RESPONSES)).not.toBe("");
  });

  test("a changed response differs, whatever the order", () => {
    const changed = THREE.replace("/c.ics", "/d.ics");
    const fresh = file(listing([changed, ONE, TWO]));
    expect(difference(fresh, ALL, RESPONSES)).not.toBe("");
  });

  test("mechanisms offered in another order agree", () => {
    const fresh = file(ehlo("CRAM-MD5 NTLM PLAIN LOGIN"));
    expect(difference(fresh, OFFERED, MECHANISMS)).toBe("");
  });

  test("a mechanism no longer offered differs", () => {
    const fresh = file(ehlo("CRAM-MD5 NTLM PLAIN"));
    expect(difference(fresh, OFFERED, MECHANISMS)).not.toBe("");
  });

  test("only adjacent matches are sorted together, so an item cannot move to another list", () => {
    const tracked = file(listing([ONE, TWO]) + listing([THREE]));
    const fresh = file(listing([ONE]) + listing([TWO, THREE]));
    expect(difference(fresh, tracked, RESPONSES)).not.toBe("");
  });
});
