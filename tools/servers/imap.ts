// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * IMAP (RFC 9051, RFC 3501) over a connection of our own, for a server the seed reaches without
 * JMAP: sign in, with STARTTLS first where the endpoint asks for it; count a mailbox with STATUS;
 * make the six mailboxes; and APPEND generated messages with their flags and dates. A mailbox is
 * found by its special-use attribute (RFC 6154) where the server gives one, and by name otherwise.
 */

import { type Person, type ServerInfo, endpointOf } from "./info";
import { RefusalError, inOrder } from "../lib";
import { openLine, startsIn } from "./wire";
import { Buffer } from "node:buffer";
import { MAILBOX_NAMES } from "./jmap";
import type { MailFile } from "./mail";
import { file } from "bun";
import { inRepository } from "./command";

const KEY = "imap";
const STATUS_MESSAGES = /^\* STATUS .*\(.*MESSAGES (?<count>\d+)/mu;
const LIST_LINE =
  /^\* LIST \((?<attributes>[^)]*)\) (?:"[^"]*"|NIL) (?<name>"(?:[^"\\]|\\.)*"|\S+)/u;
const MONTHS = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split(" ");
const MILLISECONDS = 1000;
const PAD = 2;
const FLAGS: Readonly<Record<string, string>> = {
  $answered: String.raw`\Answered`,
  $draft: String.raw`\Draft`,
  $flagged: String.raw`\Flagged`,
  $seen: String.raw`\Seen`,
};
const SPECIAL_USE: Readonly<Record<string, string>> = {
  archive: String.raw`\Archive`,
  drafts: String.raw`\Drafts`,
  junk: String.raw`\Junk`,
  sent: String.raw`\Sent`,
  trash: String.raw`\Trash`,
};

const ascii = (text: string): Uint8Array => Uint8Array.from(Buffer.from(text, "utf8"));
const textOf = (bytes: ArrayLike<number>): string =>
  Buffer.from(Uint8Array.from(bytes)).toString("utf8");

/** A string as an IMAP quoted string. */
const quoted = (text: string): string =>
  `"${text.replaceAll("\\", String.raw`\\`).replaceAll('"', String.raw`\"`)}"`;

const LAST = -1;
const NO_LITERAL = 0;

/** Refuses an answer whose tagged line is not OK, quoting that line. */
const refuseUnlessOk = (tag: string, text: string, answer: string): void => {
  if (new RegExp(`^${tag} OK`, "mu").test(answer)) {
    return;
  }
  const [verb = ""] = text.split(" ");
  const last = answer.trim().split("\r\n").at(LAST) ?? "";
  throw new RefusalError(`IMAP ${verb}: ${last}`);
};

/** An IMAP connection, behind functions that hold it. */
interface Session {
  /**
   * Sends a command under a new tag, with a literal after it when `literal` is not empty, and
   * returns the answer; a tagged NO or BAD is a refusal.
   */
  readonly command: (text: string, literal?: ArrayLike<number>) => Promise<string>;
  readonly startTls: () => Promise<void>;
  readonly logout: () => Promise<void>;
}

/** Opens a connection to the server's IMAP endpoint and reads the greeting. */
const connectTo = async (info: ServerInfo): Promise<Session> => {
  const endpoint = endpointOf(info, KEY);
  const line = await openLine(
    { host: endpoint.host, port: endpoint.port, security: startsIn(endpoint.security) },
    inRepository(info.ca),
  );
  await line.answer("imap");
  const counter = { next: 1 };
  /*
   * A literal is sent synchronising, as every server accepts: the command line ends in `{n}`,
   * and the bytes follow only once the server has answered with a continuation request.
   */
  const exchange = async (
    tag: string,
    text: string,
    literal: ArrayLike<number>,
  ): Promise<string> => {
    if (literal.length === NO_LITERAL) {
      await line.send(ascii(`${tag} ${text}\r\n`));
      return textOf(await line.answer("imap", tag));
    }
    await line.send(ascii(`${tag} ${text} {${literal.length}}\r\n`));
    const ready = textOf(await line.answer("imap", tag));
    if (!ready.startsWith("+")) {
      return ready;
    }
    await line.send(Buffer.concat([Uint8Array.from(literal), ascii("\r\n")]));
    return textOf(await line.answer("imap", tag));
  };
  const command = async (text: string, literal: ArrayLike<number> = []): Promise<string> => {
    const tag = `z${counter.next}`;
    counter.next += 1;
    const answer = await exchange(tag, text, literal);
    refuseUnlessOk(tag, text, answer);
    return answer;
  };
  return {
    command,
    logout: async (): Promise<void> => {
      await command("LOGOUT");
      await line.close();
    },
    startTls: async (): Promise<void> => {
      await line.startTls("localhost");
    },
  };
};

/** Signs in as the account, after STARTTLS where the endpoint asks for it. */
const signIn = async (info: ServerInfo, account: Person): Promise<Session> => {
  const session = await connectTo(info);
  if (endpointOf(info, KEY).security === "starttls") {
    await session.command("STARTTLS");
    await session.startTls();
  }
  const { login, password } = info.accounts[account];
  await session.command(`LOGIN ${quoted(login)} ${quoted(password)}`);
  return session;
};

/** The MESSAGES count of a STATUS answer. */
const messagesIn = (answer: string, mailbox: string): number => {
  const match = STATUS_MESSAGES.exec(answer);
  if (match === null || typeof match.groups !== "object") {
    throw new RefusalError(`IMAP STATUS ${mailbox}: no MESSAGES in ${answer.trim()}`);
  }
  return Number(match.groups["count"]);
};

/** How many messages the account's inbox holds. */
export const inboxCount = async (info: ServerInfo, account: Person): Promise<number> => {
  const session = await signIn(info, account);
  const answer = await session.command("STATUS INBOX (MESSAGES)");
  await session.logout();
  return messagesIn(answer, "INBOX");
};

/** One mailbox of a LIST answer: its name as the server writes it, and its attributes. */
interface Listed {
  readonly name: string;
  readonly attributes: string;
}

const listedIn = (answer: string): Listed[] =>
  answer.split("\r\n").flatMap((entry) => {
    const match = LIST_LINE.exec(entry);
    if (match === null || typeof match.groups !== "object") {
      return [];
    }
    return [{ attributes: match.groups["attributes"] ?? "", name: match.groups["name"] ?? "" }];
  });

const listAll = async (session: Session): Promise<Listed[]> =>
  listedIn(await session.command('LIST "" "*"'));

/** The account's mailboxes, as their names as written in LIST, with how many messages each holds. */
export const mailboxCounts = async (
  info: ServerInfo,
  account: Person,
): Promise<Record<string, number>> => {
  const session = await signIn(info, account);
  const counts: Record<string, number> = {};
  await inOrder(await listAll(session), async (mailbox) => {
    const answer = await session.command(`STATUS ${mailbox.name} (MESSAGES)`);
    counts[mailbox.name] = messagesIn(answer, mailbox.name);
  });
  await session.logout();
  return counts;
};

/** The name, as written in IMAP, of the mailbox of a role, or the empty string when it is missing. */
const nameOfRole = (listed: readonly Listed[], role: string): string => {
  if (role === "inbox") {
    return "INBOX";
  }
  const special = listed.find((mailbox) => mailbox.attributes.includes(SPECIAL_USE[role] ?? "-"));
  if (typeof special === "object") {
    return special.name;
  }
  const named = listed.find((mailbox) => mailbox.name.replaceAll('"', "") === MAILBOX_NAMES[role]);
  if (typeof named === "object") {
    return named.name;
  }
  return "";
};

/** Makes each mailbox of `roles` the account lacks, under its usual name. */
export const ensureImapMailboxes = async (
  info: ServerInfo,
  account: Person,
  roles: readonly string[],
): Promise<void> => {
  const session = await signIn(info, account);
  const listed = await listAll(session);
  const missing = roles
    .filter((role) => nameOfRole(listed, role) === "")
    .map((role) => ({ name: MAILBOX_NAMES[role] ?? role }));
  await inOrder(missing, async ({ name }: Readonly<{ name: string }>) => {
    await session.command(`CREATE ${quoted(name)}`);
  });
  await session.logout();
};

const two = (value: number): string => String(value).padStart(PAD, "0");

/** A date as IMAP's date-time, in UTC: `01-Jan-2000 00:01:18 +0000`. */
const dateTime = (seconds: number): string => {
  const date = new Date(seconds * MILLISECONDS);
  const day = two(date.getUTCDate());
  const month = MONTHS[date.getUTCMonth()] ?? "";
  const time = [date.getUTCHours(), date.getUTCMinutes(), date.getUTCSeconds()]
    .map((part) => two(part))
    .join(":");
  return `"${day}-${month}-${date.getUTCFullYear()} ${time} +0000"`;
};

/** A message's keywords as IMAP flags: the system flags by their names, the rest as keywords. */
const flagsOf = (message: MailFile): string =>
  `(${message.keywords.map((keyword) => FLAGS[keyword] ?? keyword).join(" ")})`;

/** Appends each message to the mailbox of its role, with its flags and its date. */
export const appendMessages = async (
  info: ServerInfo,
  account: Person,
  files: readonly MailFile[],
): Promise<void> => {
  const session = await signIn(info, account);
  const listed = await listAll(session);
  await inOrder(files, async (message) => {
    const mailbox = nameOfRole(listed, message.mailbox);
    if (mailbox === "") {
      throw new RefusalError(`${info.name}: ${account} has no ${message.mailbox} mailbox`);
    }
    const bytes = await file(message.path).bytes();
    await session.command(`APPEND ${mailbox} ${flagsOf(message)} ${dateTime(message.date)}`, bytes);
  });
  await session.logout();
};
