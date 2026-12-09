// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Writes a recording as a WARC 1.1 file (ISO 28500:2017), reads one back, and compares two. A
 * file written twice from the same exchange is the same bytes: record identifiers are numbered,
 * every date is one fixed date, and no digest is written, since each of those would differ from
 * one run to the next. Comparing masks, in both files, the values an exchange declares volatile,
 * and never changes a file.
 *
 * Bytes are held as Latin-1 text, which maps each byte to one character and back, so a block that
 * is not UTF-8 keeps its bytes and a length in characters is a length in bytes. The callers turn
 * bytes into such text and back at the edge, with `fromBytes` and `toBytes`.
 */

import { Buffer } from "node:buffer";
import { RefusalError } from "../lib";

/** The `warcinfo` fields of a recording, in the order they are written. */
export interface Info {
  readonly server: string;
  readonly release: string;
  /** The image's `name:tag`, without its digest, which has its own field. */
  readonly image: string;
  readonly digest: string;
  readonly protocol: string;
  readonly endpoint: string;
  readonly security: string;
  /** The register entries that name the recording. */
  readonly entries: readonly string[];
}

/** One `request` or `response` record; its block is Latin-1 text. */
export interface Entry {
  readonly type: "request" | "response";
  readonly target: string;
  readonly contentType: string;
  readonly security: "plain" | "tls";
  readonly block: string;
}

/** A record as read: its header lines, without line ends, and its block. */
export interface ReadRecord {
  readonly headers: readonly string[];
  readonly block: string;
}

const VERSION = "WARC/1.1";
const DATE = "2026-01-01T00:00:00Z";
const CRLF = "\r\n";
const RECORD_END = "\r\n\r\n";
const ID_DIGITS = 12;
const FIRST_ID = 1;
const LENGTH = /^Content-Length:\s*(?<length>\d+)$/iu;
const LEADING_FLAGS = /^\(\?(?<flags>[ims]+)\)/u;
const MASK = "<volatile>";
const START = 0;
const NOT_FOUND = -1;
const FIRST_NUMBER = 1;
/** The warcinfo fields that a new image or release changes, compared elsewhere or not at all. */
const UNCOMPARED = new Set(["release", "image", "digest"]);

/** Bytes as Latin-1 text. */
export const fromBytes = (bytes: ArrayLike<number>): string =>
  Buffer.from(Uint8Array.from(bytes)).toString("latin1");

/** Latin-1 text as the bytes it stands for. */
export const toBytes = (text: string): Buffer => Buffer.from(text, "latin1");

const recordId = (number: number): string =>
  `<urn:uuid:00000000-0000-0000-0000-${String(number).padStart(ID_DIGITS, "0")}>`;

const record = (headers: readonly string[], block: string): string =>
  [VERSION, ...headers, `Content-Length: ${block.length}`, "", block].join(CRLF) + RECORD_END;

const infoBlock = (info: Info): string =>
  fromBytes(
    Buffer.from(
      [
        `server: ${info.server}`,
        `release: ${info.release}`,
        `image: ${info.image}`,
        `digest: ${info.digest}`,
        `protocol: ${info.protocol}`,
        `endpoint: ${info.endpoint}`,
        `security: ${info.security}`,
        `entries: ${info.entries.join(", ")}`.trimEnd(),
        "",
      ].join(CRLF),
    ),
  );

/** The whole file, as Latin-1 text: a `warcinfo` record, then one record for each entry. */
export const writeWarc = (info: Info, entries: readonly Entry[]): string => {
  const head = record(
    [
      "WARC-Type: warcinfo",
      `WARC-Record-ID: ${recordId(FIRST_ID)}`,
      `WARC-Date: ${DATE}`,
      "Content-Type: application/warc-fields",
    ],
    infoBlock(info),
  );
  const rest = entries.map((entry, index) =>
    record(
      [
        `WARC-Type: ${entry.type}`,
        `WARC-Record-ID: ${recordId(FIRST_ID + FIRST_NUMBER + index)}`,
        `WARC-Date: ${DATE}`,
        `WARC-Target-URI: ${entry.target}`,
        `Content-Type: ${entry.contentType}`,
        `Zganda-Security: ${entry.security}`,
      ],
      entry.block,
    ),
  );
  return [head, ...rest].join("");
};

const lengthOf = (headers: readonly string[]): number => {
  const lengths = headers.flatMap((line) => {
    const match = LENGTH.exec(line);
    if (match === null || typeof match.groups !== "object") {
      return [];
    }
    return [Number(match.groups["length"])];
  });
  const [length] = lengths;
  if (typeof length !== "number") {
    throw new RefusalError("a record has no Content-Length");
  }
  return length;
};

/** The record that starts at `from`, and where the next one starts. */
const recordAt = (text: string, from: number): { found: ReadRecord; next: number } => {
  const headEnd = text.indexOf(RECORD_END, from);
  if (headEnd === NOT_FOUND || !text.startsWith(`${VERSION}${CRLF}`, from)) {
    throw new RefusalError(`no WARC/1.1 record at byte ${from}`);
  }
  const headers = text.slice(from + VERSION.length + CRLF.length, headEnd).split(CRLF);
  const blockStart = headEnd + RECORD_END.length;
  const blockEnd = blockStart + lengthOf(headers);
  if (text.slice(blockEnd, blockEnd + RECORD_END.length) !== RECORD_END) {
    throw new RefusalError(`the record at byte ${from} does not end where its length says`);
  }
  return {
    found: { block: text.slice(blockStart, blockEnd), headers },
    next: blockEnd + RECORD_END.length,
  };
};

/** The records of a file this module wrote, given as Latin-1 text; anything else refuses. */
export const readWarc = (text: string): ReadRecord[] => {
  const found: ReadRecord[] = [];
  let from = START;
  while (from < text.length) {
    const read = recordAt(text, from);
    found.push(read.found);
    from = read.next;
  }
  return found;
};

/** The value of a field of a `warcinfo` block, or the empty string. */
export const infoField = (block: string, name: string): string => {
  const prefix = `${name}:`;
  const line = block.split(CRLF).find((item) => item.startsWith(prefix)) ?? prefix;
  return line.slice(prefix.length).trim();
};

/**
 * A volatile pattern as a regular expression. The pattern may start with flags in the form
 * `(?m)`, which JavaScript does not read, so they are taken off and given as flags.
 */
export const volatilePattern = (pattern: string): RegExp => {
  const leading = LEADING_FLAGS.exec(pattern);
  if (leading === null || typeof leading.groups !== "object") {
    return new RegExp(pattern, "gu");
  }
  const [whole] = leading;
  return new RegExp(pattern.slice(whole.length), `gu${leading.groups["flags"]}`);
};

/** The text of a block with every volatile match replaced by one fixed mark. */
export const masked = (block: string, patterns: readonly string[]): string => {
  let text = block;
  for (const pattern of patterns) {
    text = text.replaceAll(volatilePattern(pattern), MASK);
  }
  return text;
};

/** The warcinfo lines that are compared: all but those of the release and the image. */
const comparedInfo = (block: string): string =>
  block
    .split(CRLF)
    .filter((line) => {
      const [name = ""] = line.split(":");
      return !UNCOMPARED.has(name);
    })
    .join(CRLF);

/** The header lines that are compared: all but the length, which masking can change. */
const comparedHeaders = (headers: readonly string[]): string =>
  headers.filter((line) => !LENGTH.test(line)).join(CRLF);

/** Where two texts first differ. */
const firstDifference = (left: string, right: string): number => {
  const shorter = Math.min(left.length, right.length);
  let at = START;
  while (at < shorter && left.charAt(at) === right.charAt(at)) {
    at += FIRST_NUMBER;
  }
  return at;
};

/** What is compared of a record's block: the warcinfo's fields, or the masked bytes. */
const comparedBlock = (block: string, index: number, patterns: readonly string[]): string => {
  if (index === START) {
    return comparedInfo(block);
  }
  return masked(block, patterns);
};

/** How a fresh and a tracked record are compared: their place, and the volatile patterns. */
interface Comparison {
  readonly index: number;
  readonly patterns: readonly string[];
}

/** One record's difference, or the empty string. */
const recordDifference = (
  fresh: ReadRecord,
  tracked: ReadRecord,
  comparison: Comparison,
): string => {
  const { index, patterns } = comparison;
  const number = index + FIRST_NUMBER;
  if (comparedHeaders(fresh.headers) !== comparedHeaders(tracked.headers)) {
    return `record ${number} has other headers`;
  }
  const left = comparedBlock(fresh.block, index, patterns);
  const right = comparedBlock(tracked.block, index, patterns);
  if (left === right) {
    return "";
  }
  return `record ${number} differs at byte ${firstDifference(left, right)} of its masked block`;
};

/**
 * Where a fresh recording first differs from the tracked one, after masking, or the empty string
 * when they agree; both are Latin-1 text. The release and the image are not compared here: a new
 * digest alone is no difference, and the release is compared on its own.
 */
export const difference = (fresh: string, tracked: string, patterns: readonly string[]): string => {
  const freshRecords = readWarc(fresh);
  const trackedRecords = readWarc(tracked);
  const found = freshRecords
    .map((item, index) => {
      const other = trackedRecords[index];
      if (typeof other !== "object") {
        return `record ${index + FIRST_NUMBER} is new`;
      }
      return recordDifference(item, other, { index, patterns });
    })
    .find((text) => text !== "");
  if (typeof found === "string") {
    return found;
  }
  if (trackedRecords.length > freshRecords.length) {
    return `record ${freshRecords.length + FIRST_NUMBER} is no longer sent`;
  }
  return "";
};

/** The release in a recording's `warcinfo`, given as Latin-1 text. */
export const releaseOf = (text: string): string => {
  const [first] = readWarc(text);
  if (typeof first !== "object") {
    return "";
  }
  return infoField(first.block, "release");
};
