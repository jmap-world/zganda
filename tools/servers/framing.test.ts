// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

import { FINDERS, type Framing, NOT_FOUND } from "./framing";
import { describe, expect, test } from "bun:test";

const NO_TAG = "";
const TAG = "a1";

/** Where the answer ends, with the stream still open, for a tagged or untagged reader. */
const endOf = (framing: Framing, text: string, tag = NO_TAG): number =>
  FINDERS[framing](text, false, tag);

describe("where a ManageSieve answer ends", () => {
  test("a non-synchronising literal is stepped over and the answer ends at its OK line", () => {
    const answer = "{5+}\r\nhello\r\nOK\r\n";
    expect(endOf("sieve", answer)).toBe(answer.length);
  });

  test("a synchronising literal is stepped over and the answer ends at its OK line", () => {
    const answer = "{5}\r\nhello\r\nOK\r\n";
    expect(endOf("sieve", answer)).toBe(answer.length);
  });

  test("a literal that has not fully arrived is not yet an answer", () => {
    expect(endOf("sieve", "{5}\r\nhel")).toBe(NOT_FOUND);
  });

  test("an answer with no OK, NO or BYE line yet is not yet an answer", () => {
    expect(endOf("sieve", '"zganda" ACTIVE\r\n')).toBe(NOT_FOUND);
  });

  test("a LOGOUT answer with no line ending ends with the stream", () => {
    const answer = 'OK "Logout completed"';
    expect(FINDERS.sieve(answer, true, NO_TAG)).toBe(answer.length);
  });

  test("a LOGOUT answer with no line ending is not yet an answer while the stream is open", () => {
    expect(endOf("sieve", 'OK "Logout completed"')).toBe(NOT_FOUND);
  });
});

describe("where an IMAP answer ends", () => {
  test("a literal at the end of a line is stepped over before the tagged line", () => {
    const answer = '* LIST () "/" {5}\r\nINBOX\r\na1 OK done\r\n';
    expect(endOf("imap", answer, TAG)).toBe(answer.length);
  });

  test("a literal in the middle of a line is stepped over and the line is finished", () => {
    const answer = "* 1 FETCH (BODY[] {5}\r\nhello)\r\na1 OK\r\n";
    expect(endOf("imap", answer, TAG)).toBe(answer.length);
  });

  test("a line that only looks tagged inside a literal does not end the answer", () => {
    const answer = "* 1 FETCH (BODY[] {7}\r\na1 OK\r\n)\r\na1 OK\r\n";
    expect(endOf("imap", answer, TAG)).toBe(answer.length);
  });

  test("an answer without its tagged line yet is not yet an answer", () => {
    expect(endOf("imap", '* LIST () "/" {5}\r\nINBOX\r\n', TAG)).toBe(NOT_FOUND);
  });

  test("a literal that has not fully arrived is not yet an answer", () => {
    expect(endOf("imap", '* LIST () "/" {5}\r\nIN', TAG)).toBe(NOT_FOUND);
  });

  test("a tagged line without its line ending is not yet an answer", () => {
    expect(endOf("imap", "a1 OK done", TAG)).toBe(NOT_FOUND);
  });

  test("a continuation request ends the server's turn", () => {
    const answer = "+ go ahead\r\n";
    expect(endOf("imap", answer, TAG)).toBe(answer.length);
  });

  test("with no tag the greeting's first line is the answer", () => {
    const greeting = "* OK ready\r\n";
    expect(endOf("imap", `${greeting}* more\r\n`)).toBe(greeting.length);
  });
});

describe("where an SMTP reply ends", () => {
  test("braces in a reply line are text, not a literal", () => {
    const answer = "250-SIZE {5}\r\n250 OK\r\n";
    expect(endOf("smtp", answer)).toBe(answer.length);
  });

  test("a reply whose last line is not final yet is not yet an answer", () => {
    expect(endOf("smtp", "250-SIZE 100\r\n250-8BITMIME\r\n")).toBe(NOT_FOUND);
  });

  test("a final line without its line ending is not yet an answer", () => {
    expect(endOf("smtp", "250-SIZE 100\r\n250 O")).toBe(NOT_FOUND);
  });
});

describe("where an HTTP response ends", () => {
  const head = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n";

  test("a response ends after the number of bytes its Content-Length states", () => {
    const answer = `${head}Content-Length: 5\r\n\r\nhello`;
    expect(endOf("http", `${answer}HTTP/1.1`)).toBe(answer.length);
  });

  test("a response whose stated body has not fully arrived is not yet an answer", () => {
    expect(endOf("http", `${head}Content-Length: 5\r\n\r\nhel`)).toBe(NOT_FOUND);
  });

  test("a chunked response ends after its last chunk and its trailer section", () => {
    const answer = `${head}Transfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\nX-Sum: 1\r\n\r\n`;
    expect(endOf("http", `${answer}HTTP/1.1`)).toBe(answer.length);
  });

  test("a chunked response without its last chunk is not yet an answer", () => {
    expect(endOf("http", `${head}Transfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n`)).toBe(
      NOT_FOUND,
    );
  });

  test("a 204 response ends with its head, whatever length it states", () => {
    const answer = "HTTP/1.1 204 No Content\r\nContent-Length: 5\r\n\r\n";
    expect(endOf("http", answer)).toBe(answer.length);
  });

  test("a response that states no length ends with the stream", () => {
    const answer = `${head}\r\nhello`;
    expect(endOf("http", answer)).toBe(NOT_FOUND);
    expect(FINDERS.http(answer, true, NO_TAG)).toBe(answer.length);
  });
});
