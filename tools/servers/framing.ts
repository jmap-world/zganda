// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Where a server's answer ends, for each line protocol the server script speaks. A literal, which
 * IMAP and ManageSieve announce as `{n}` or `{n+}` at the end of a line, is stepped over whole, so
 * that its bytes are never read as lines; SMTP has no literals, and an HTTP response ends where
 * its head says.
 */

/** A protocol's own framing, or "close": an answer that runs to the end of the stream. */
export type Framing = "imap" | "smtp" | "sieve" | "http" | "close";

export const NOT_FOUND = -1;

const CRLF = "\r\n";
const CRLF_LENGTH = 2;
const LF_LENGTH = 1;
const START = 0;
const SMTP_CODE_LENGTH = 3;
const LITERAL = /\{(?<length>\d+)\+?\}$/u;
const SIEVE_END = /^(?:OK|NO|BYE)(?:[ (]|$)/iu;

/** Where an answer in `text` ends, or NOT_FOUND while more bytes are needed. */
type Finder = (text: string, ended: boolean, tag: string) => number;

/** Where the line starting at `from` ends, past its CRLF, or NOT_FOUND. */
const lineEnd = (text: string, from: number): number => {
  const at = text.indexOf(CRLF, from);
  if (at === NOT_FOUND) {
    return NOT_FOUND;
  }
  return at + CRLF_LENGTH;
};

/** The length of a `{n}` or `{n+}` literal that ends a line, or NOT_FOUND. */
const literalLength = (line: string): number => {
  const match = LITERAL.exec(line);
  if (match === null || typeof match.groups !== "object") {
    return NOT_FOUND;
  }
  return Number(match.groups["length"]);
};

/**
 * Where the walk is: the offset of the next line, the text of a line a literal interrupted, and
 * whether the protocol has literals at all.
 */
interface Walk {
  readonly from: number;
  readonly prefix: string;
  readonly literals: boolean;
}

/** One line of the walk, with any literal it ends in, or NOT_FOUND when it is not all there. */
interface Step {
  readonly line: string;
  readonly next: number;
  readonly literal: number;
}

const stepAt = (text: string, walk: Walk): Step | number => {
  const end = lineEnd(text, walk.from);
  if (end === NOT_FOUND) {
    return NOT_FOUND;
  }
  const line = walk.prefix + text.slice(walk.from, end - CRLF_LENGTH);
  if (!walk.literals) {
    return { line, literal: NOT_FOUND, next: end };
  }
  const literal = literalLength(line);
  if (literal !== NOT_FOUND && end + literal > text.length) {
    return NOT_FOUND;
  }
  return { line, literal, next: end };
};

/**
 * Walks the lines of `text`, stepping over each literal whole, and returns where the first line
 * `isLast` accepts ends, or NOT_FOUND.
 */
const findLine = (text: string, walk: Walk, isLast: (line: string) => boolean): number => {
  const step = stepAt(text, walk);
  if (typeof step === "number") {
    return step;
  }
  if (step.literal !== NOT_FOUND) {
    // The line goes on after the literal; its marker is dropped so that it is not found again.
    const prefix = step.line.replace(LITERAL, "");
    return findLine(text, { from: step.next + step.literal, literals: true, prefix }, isLast);
  }
  if (isLast(step.line)) {
    return step.next;
  }
  return findLine(text, { from: step.next, literals: walk.literals, prefix: "" }, isLast);
};

const fromStart: Walk = { from: START, literals: true, prefix: "" };
/** SMTP has no literals: a `{n}` in a reply is text. */
const smtpStart: Walk = { from: START, literals: false, prefix: "" };

/**
 * IMAP: the tagged line, or a continuation request, which also ends the server's turn; with no
 * tag, the first line, which is how a greeting is read.
 */
const imapEnd: Finder = (text, _ended, tag) =>
  findLine(
    text,
    fromStart,
    (line) => tag === "" || line.startsWith(`${tag} `) || line.startsWith("+"),
  );

/** SMTP: the line whose code is followed by a space, or by nothing. */
const smtpEnd: Finder = (text) =>
  findLine(
    text,
    smtpStart,
    (line) => line.length === SMTP_CODE_LENGTH || line.charAt(SMTP_CODE_LENGTH) === " ",
  );

/**
 * ManageSieve: the line that starts with OK, NO or BYE. A server that closes the connection
 * straight after its last line may leave out that line's CRLF, as James does after LOGOUT, so
 * once the stream has ended a last line without CRLF also ends the answer.
 */
const sieveEnd: Finder = (text, ended) => {
  const end = findLine(text, fromStart, (line) => SIEVE_END.test(line));
  if (end !== NOT_FOUND || !ended) {
    return end;
  }
  // The last line starts after the last LF, or at the start when there is none.
  const lastLine = text.slice(text.lastIndexOf("\n") + LF_LENGTH);
  if (SIEVE_END.test(lastLine)) {
    return text.length;
  }
  return NOT_FOUND;
};

const HEAD_END = "\r\n\r\n";
const HEX = 16;
const DECIMAL = 10;
const STATUS = /^HTTP\/\d\.\d (?<code>\d{3})/u;
const CONTENT_LENGTH = /^content-length:[ \t]*(?<length>\d+)[ \t]*$/imu;
const CHUNKED = /^transfer-encoding:[^\r\n]*\bchunked\b/imu;
const CHUNK_SIZE = /^(?<size>[\da-f]+)/iu;
const INFORMATIONAL = 100;
const SUCCESSFUL = 200;
const NO_CONTENT = 204;
const NOT_MODIFIED = 304;
const LAST_CHUNK = 0;

/** Where an answer whose head states no length ends: with the stream. */
const atStreamEnd = (text: string, ended: boolean): number => {
  if (ended) {
    return text.length;
  }
  return NOT_FOUND;
};

/** Whether a response with this status has no body, whatever its head says (RFC 9112 6.3). */
const hasNoBody = (head: string): boolean => {
  const match = STATUS.exec(head);
  if (match === null || typeof match.groups !== "object") {
    return false;
  }
  const code = Number.parseInt(match.groups["code"] ?? "", DECIMAL);
  return (
    (code >= INFORMATIONAL && code < SUCCESSFUL) || code === NO_CONTENT || code === NOT_MODIFIED
  );
};

/** A chunk's line: the size it states and where the chunk's data starts. */
interface Chunk {
  readonly size: number;
  readonly data: number;
}

/** The chunk whose line starts at `from`, or NOT_FOUND when it has not arrived or is not one. */
const chunkAt = (text: string, from: number): Chunk | number => {
  const end = lineEnd(text, from);
  if (end === NOT_FOUND) {
    return NOT_FOUND;
  }
  const match = CHUNK_SIZE.exec(text.slice(from, end));
  if (match === null || typeof match.groups !== "object") {
    return NOT_FOUND;
  }
  return { data: end, size: Number.parseInt(match.groups["size"] ?? "", HEX) };
};

/** Where a chunked body that starts at `from` ends, past its trailer section, or NOT_FOUND. */
const chunkedEnd = (text: string, from: number): number => {
  const chunk = chunkAt(text, from);
  if (typeof chunk === "number") {
    return chunk;
  }
  if (chunk.size === LAST_CHUNK) {
    return findLine(text, { from: chunk.data, literals: false, prefix: "" }, (line) => line === "");
  }
  const next = chunk.data + chunk.size + CRLF_LENGTH;
  if (next > text.length) {
    return NOT_FOUND;
  }
  return chunkedEnd(text, next);
};

/** Where a body of the length the head states ends, or NOT_FOUND while it has not all arrived. */
const statedEnd = (text: string, bodyStart: number, stated: number): number => {
  const end = bodyStart + stated;
  if (end > text.length) {
    return NOT_FOUND;
  }
  return end;
};

/** Where the body that follows `head` ends. */
const bodyEnd = (
  text: string,
  message: Readonly<{ head: string; bodyStart: number }>,
  ended: boolean,
): number => {
  if (hasNoBody(message.head)) {
    return message.bodyStart;
  }
  if (CHUNKED.test(message.head)) {
    return chunkedEnd(text, message.bodyStart);
  }
  const length = CONTENT_LENGTH.exec(message.head);
  if (length === null || typeof length.groups !== "object") {
    return atStreamEnd(text, ended);
  }
  return statedEnd(
    text,
    message.bodyStart,
    Number.parseInt(length.groups["length"] ?? "", DECIMAL),
  );
};

/**
 * HTTP: the end of the response, as its head says: no body for a status that has none, the
 * length the head states, or the last chunk and the trailer. A head that states no length runs to
 * the end of the stream, which a request with `Connection: close` brings.
 */
const httpEnd: Finder = (text, ended) => {
  const at = text.indexOf(HEAD_END);
  if (at === NOT_FOUND) {
    return NOT_FOUND;
  }
  return bodyEnd(text, { bodyStart: at + HEAD_END.length, head: text.slice(START, at) }, ended);
};

/** Any protocol, for an answer after which the server closes: the end of the stream. */
const closeEnd: Finder = (text, ended) => atStreamEnd(text, ended);

export const FINDERS: Readonly<Record<Framing, Finder>> = {
  close: closeEnd,
  http: httpEnd,
  imap: imapEnd,
  sieve: sieveEnd,
  smtp: smtpEnd,
};
