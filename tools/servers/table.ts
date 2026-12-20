// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Reads servers/servers.toml, the one table of which server is listed for which protocol, where
 * each listens inside its container, and where its release is read from. Every field is checked
 * here, once, so the rest of the script holds only values the table allows.
 */

import { TOML, file } from "bun";
import { RefusalError } from "../lib";
import { inRepository } from "./command";

export const TABLE = "servers/servers.toml";

export type Protocol = "jmap" | "imap" | "submission" | "managesieve" | "caldav" | "carddav";
export type Security = "plain" | "tls" | "starttls";

export interface Endpoint {
  readonly port: number;
  readonly security: Security;
  readonly path?: string;
}

export interface Server {
  readonly name: string;
  readonly service: string;
  readonly profile: string;
  readonly protocols: readonly Protocol[];
  readonly endpoints: Readonly<Record<string, Endpoint>>;
  readonly releaseFrom: string;
  readonly sink: "shared" | "own";
  /**
   * The server whose accounts sign in to this one, and whose record shows their mail: itself,
   * unless the table's `accounts_of` names another.
   */
  readonly accountsOf: string;
}

/** The seeded mail: the generator's seed, and each account's half-open range of indices. */
export interface MailPlan {
  readonly seed: number;
  readonly alice: readonly [number, number];
  readonly bob: readonly [number, number];
}

const PROTOCOLS: readonly Protocol[] = [
  "jmap",
  "imap",
  "submission",
  "managesieve",
  "caldav",
  "carddav",
];
const SECURITIES: readonly Security[] = ["plain", "tls", "starttls"];
const SINKS: readonly Server["sink"][] = ["shared", "own"];
const RANGE_LENGTH = 2;
const LOWEST_PORT = 1;
const HIGHEST_PORT = 65_535;
const NONE = 0;
const FIRST_NUMBER = 1;

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const refuse = (where: string, what: string): never => {
  throw new RefusalError(`${TABLE}: ${where}: ${what}`);
};

const textAt = (table: Readonly<Record<string, unknown>>, key: string, where: string): string => {
  const value = table[key];
  if (typeof value !== "string" || value === "") {
    return refuse(where, `\`${key}\` must be a non-empty string`);
  }
  return value;
};

const oneOf = <Value extends string>(
  value: unknown,
  allowed: readonly Value[],
  where: string,
): Value => {
  const found = allowed.find((item) => item === value);
  if (typeof found !== "string") {
    return refuse(where, `${JSON.stringify(value)} is not one of ${allowed.join(", ")}`);
  }
  return found;
};

const endpointOf = (value: unknown, where: string): Endpoint => {
  if (!isRecord(value)) {
    return refuse(where, "an endpoint must be a table");
  }
  const { port, path } = value;
  if (
    typeof port !== "number" ||
    !Number.isInteger(port) ||
    port < LOWEST_PORT ||
    port > HIGHEST_PORT
  ) {
    return refuse(where, "`port` must be a port number");
  }
  const security = oneOf(value["security"], SECURITIES, where);
  if (typeof path === "string") {
    return { path, port, security };
  }
  return { port, security };
};

/** The endpoints of a server, refused unless every listed protocol has one. */
const endpointsOf = (
  endpoints: Readonly<Record<string, unknown>>,
  name: string,
  listed: readonly Protocol[],
): Record<string, Endpoint> => {
  const reached = Object.fromEntries(
    Object.entries(endpoints).map(([key, endpoint]: readonly [string, unknown]) => [
      key,
      endpointOf(endpoint, `${name}.${key}`),
    ]),
  );
  const unreached = listed.filter((protocol) => !(protocol in reached));
  if (unreached.length > NONE) {
    return refuse(name, `no endpoint for ${unreached.join(", ")}`);
  }
  return reached;
};

/** The optional `accounts_of`: the server's own name when absent. */
const accountsOfField = (table: Readonly<Record<string, unknown>>, name: string): string => {
  if (!("accounts_of" in table)) {
    return name;
  }
  return textAt(table, "accounts_of", name);
};

/**
 * Refuses a server whose `accounts_of` names no server listed before it, or one that itself uses
 * another's accounts: the owner is started and seeded first, and holds the accounts itself.
 */
const checkAccountsOf = (servers: readonly Server[]): void => {
  const misplaced = servers.find(
    (server, index) =>
      server.accountsOf !== server.name &&
      !servers
        .slice(NONE, index)
        .some((each) => each.name === server.accountsOf && each.accountsOf === each.name),
  );
  if (typeof misplaced === "object") {
    refuse(
      misplaced.name,
      `\`accounts_of\` must name a server listed before it that holds its own accounts, not ${JSON.stringify(misplaced.accountsOf)}`,
    );
  }
};

const serverOf = (value: unknown, index: number): Server => {
  const where = `server ${index + FIRST_NUMBER}`;
  if (!isRecord(value)) {
    return refuse(where, "must be a table");
  }
  const { endpoints, protocols } = value;
  if (!Array.isArray(protocols) || !isRecord(endpoints)) {
    return refuse(where, "`protocols` must be a list and `endpoints` a table");
  }
  const name = textAt(value, "name", where);
  const listed = protocols.map((protocol) => oneOf(protocol, PROTOCOLS, name));
  const reached = endpointsOf(endpoints, name, listed);
  return {
    accountsOf: accountsOfField(value, name),
    endpoints: reached,
    name,
    profile: textAt(value, "profile", name),
    protocols: listed,
    releaseFrom: textAt(value, "release_from", name),
    service: textAt(value, "service", name),
    sink: oneOf(value["sink"], SINKS, name),
  };
};

const parsed = (text: string): Record<string, unknown> => {
  const document: unknown = TOML.parse(text);
  if (!isRecord(document)) {
    return refuse("document", "must be a table");
  }
  return document;
};

const tableText = async (): Promise<string> => {
  const text = await file(inRepository(TABLE)).text();
  return text;
};

const rangeOf = (value: unknown, where: string): readonly [number, number] => {
  if (!Array.isArray(value) || value.length !== RANGE_LENGTH) {
    return refuse(where, "must be a list of two indices");
  }
  const items: readonly unknown[] = value;
  const [start, end] = items;
  if (typeof start !== "number" || typeof end !== "number" || start < NONE || end <= start) {
    return refuse(where, "must be [start, end] with start < end");
  }
  return [start, end];
};

/** Every server of a table given as text, in its order; a table that breaks a rule is refused. */
export const serversOf = (text: string): Server[] => {
  const { server: servers } = parsed(text);
  if (!Array.isArray(servers)) {
    return refuse("server", "there is no [[server]] list");
  }
  const read = servers.map((server, index) => serverOf(server, index));
  checkAccountsOf(read);
  return read;
};

/** Every server of the table, in its order. */
export const readTable = async (): Promise<Server[]> => serversOf(await tableText());

/**
 * The given servers and every server that uses the accounts of one of them, in the table's order:
 * those that a start, a stop or a reset of the given servers must reach as well.
 */
export const withAccountUsers = async (chosen: readonly Server[]): Promise<Server[]> => {
  const names = new Set(chosen.map((server) => server.name));
  const servers = await readTable();
  return servers.filter((server) => names.has(server.name) || names.has(server.accountsOf));
};

/** The server of the table with this name; any other name is a refusal that lists the names. */
export const serverNamed = async (name: string): Promise<Server> => {
  const servers = await readTable();
  const found = servers.find((server) => server.name === name);
  if (typeof found !== "object") {
    throw new RefusalError(
      `${name}: no such server; the table names ${servers.map((server) => server.name).join(", ")}`,
    );
  }
  return found;
};

/** The `[mail]` table: which generated messages each account is seeded with. */
export const readMailPlan = async (): Promise<MailPlan> => {
  const { mail } = parsed(await tableText());
  if (!isRecord(mail)) {
    return refuse("mail", "there is no [mail] table");
  }
  const { alice, bob, seed } = mail;
  if (typeof seed !== "number") {
    return refuse("mail", "`seed` must be a number");
  }
  return { alice: rangeOf(alice, "mail.alice"), bob: rangeOf(bob, "mail.bob"), seed };
};
