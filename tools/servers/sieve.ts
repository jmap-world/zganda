// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * ManageSieve (RFC 5804) over a connection of our own: sign in, with STARTTLS first where the
 * endpoint asks for it, then put and activate the seed's script, or list the account's scripts.
 * A server sends its capabilities again after STARTTLS, and offers PLAIN only then, so the
 * sign-in reads them before it authenticates.
 */

import { type Person, type ServerInfo, endpointOf } from "./info";
import { openLine, startsIn } from "./wire";
import { Buffer } from "node:buffer";
import { RefusalError } from "../lib";
import { file } from "bun";
import { inRepository } from "./command";

/** The name the seed's script is put under, and the file it comes from. */
export const SCRIPT = "zganda";
export const SCRIPT_FILE = inRepository("servers", "seed", "zganda.sieve");

const KEY = "managesieve";
const QUOTED = /^"(?<name>(?:[^"\\]|\\.)*)"/u;
const LAST = -1;

const ascii = (text: string): Uint8Array => Uint8Array.from(Buffer.from(text, "utf8"));
const textOf = (bytes: ArrayLike<number>): string =>
  Buffer.from(Uint8Array.from(bytes)).toString("utf8");

/** The last line of an answer, which says OK, NO or BYE. */
const verdict = (answer: string): string => {
  const lines = answer.trimEnd().split("\r\n");
  return lines.at(LAST) ?? "";
};

/** A ManageSieve connection, behind functions that hold it. */
interface Session {
  /** Reads one answer of the server, such as the greeting. */
  readonly read: () => Promise<string>;
  /** Sends a command and returns the answer; any answer but OK is a refusal naming `what`. */
  readonly command: (text: string, what: string) => Promise<string>;
  readonly startTls: () => Promise<void>;
  /** Says LOGOUT and closes the connection. */
  readonly logout: () => Promise<void>;
  /** Closes the connection without a word, after a refusal. */
  readonly close: () => Promise<void>;
}

/** Opens a connection to the server's ManageSieve endpoint. */
const connectTo = async (info: ServerInfo): Promise<Session> => {
  const endpoint = endpointOf(info, KEY);
  const line = await openLine(
    { host: endpoint.host, port: endpoint.port, security: startsIn(endpoint.security) },
    inRepository(info.ca),
  );
  const read = async (): Promise<string> => textOf(await line.answer("sieve"));
  return {
    close: async (): Promise<void> => {
      await line.close();
    },
    command: async (text: string, what: string): Promise<string> => {
      await line.send(ascii(text));
      const answer = await read();
      if (!/^OK/iu.test(verdict(answer))) {
        throw new RefusalError(`ManageSieve ${what}: ${verdict(answer)}`);
      }
      return answer;
    },
    logout: async (): Promise<void> => {
      await line.send(ascii("LOGOUT\r\n"));
      await read();
      await line.close();
    },
    read,
    startTls: async (): Promise<void> => {
      await line.startTls("localhost");
    },
  };
};

/**
 * Reads the greeting, starts TLS where the endpoint asks for it, and signs in as the account. The
 * server sends its capabilities again after STARTTLS.
 */
const signIn = async (session: Session, info: ServerInfo, account: Person): Promise<void> => {
  await session.read();
  if (endpointOf(info, KEY).security === "starttls") {
    await session.command("STARTTLS\r\n", "STARTTLS");
    await session.startTls();
    await session.read();
  }
  const { login, password } = info.accounts[account];
  const plain = Buffer.from(`\0${login}\0${password}`).toString("base64");
  await session.command(`AUTHENTICATE "PLAIN" "${plain}"\r\n`, `sign-in of ${account}`);
};

/**
 * Opens a connection, signs in as the account, runs `work` and says LOGOUT. A refusal closes the
 * connection before it is passed on, since a server may keep the connection open after a NO, and
 * an open socket would keep the script from ending.
 */
const signedIn = async <Value>(
  info: ServerInfo,
  account: Person,
  work: (session: Session) => Promise<Value>,
): Promise<Value> => {
  const session = await connectTo(info);
  try {
    await signIn(session, info, account);
    const result = await work(session);
    await session.logout();
    return result;
  } catch (error) {
    await session.close();
    throw error;
  }
};

/** Puts the seed's script into the account and makes it the active one. */
export const putScript = async (info: ServerInfo, account: Person): Promise<void> => {
  const script = await file(SCRIPT_FILE).bytes();
  await signedIn(info, account, async (session) => {
    await session.command(
      `PUTSCRIPT "${SCRIPT}" {${script.length}+}\r\n${textOf(script)}\r\n`,
      "PUTSCRIPT",
    );
    await session.command(`SETACTIVE "${SCRIPT}"\r\n`, "SETACTIVE");
  });
};

/** The script name a LISTSCRIPTS line starts with, or the empty string. */
const nameIn = (entry: string): string => {
  const match = QUOTED.exec(entry);
  if (match === null || typeof match.groups !== "object") {
    return "";
  }
  return match.groups["name"] ?? "";
};

/** The names of the account's scripts. */
export const listScripts = async (info: ServerInfo, account: Person): Promise<string[]> => {
  const answer = await signedIn(info, account, async (session) => {
    const listed = await session.command("LISTSCRIPTS\r\n", "LISTSCRIPTS");
    return listed;
  });
  return answer
    .split("\r\n")
    .map((entry) => nameIn(entry))
    .filter((name) => name !== "");
};
