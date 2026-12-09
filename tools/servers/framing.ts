// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Where a server's answer ends, for each line protocol the server script speaks. A literal, which
 * IMAP and ManageSieve announce as `{n}` or `{n+}` at the end of a line, is stepped over whole, so
 * that its bytes are never read as lines; SMTP has no literals, and HTTP answers end with the
 * stream.
 */

export type Framing = "imap" | "smtp" | "sieve" | "http";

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

/** HTTP: the end of the stream, since every request asks the server to close. */
const httpEnd: Finder = (text, ended) => {
  if (ended) {
    return text.length;
  }
  return NOT_FOUND;
};

export const FINDERS: Readonly<Record<Framing, Finder>> = {
  http: httpEnd,
  imap: imapEnd,
  sieve: sieveEnd,
  smtp: smtpEnd,
};
