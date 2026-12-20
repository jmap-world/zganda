// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Reads servers/exchanges.toml, where each recorded exchange is defined as data, and fills the
 * templates of its turns. A template's fields come from the seed's record of the server alone, so
 * an exchange is taken the same way on every machine. Each turn is filled twice: once with the
 * credentials, for the bytes sent, and once with the placeholder in their place, for the bytes
 * written to the recording. No credential ever reaches the second.
 */

import type { EndpointInfo, ServerInfo } from "../servers/info";
import { TOML, file } from "bun";
import { Buffer } from "node:buffer";
import type { Framing } from "../servers/framing";
import { RefusalError } from "../lib";
import { inRepository } from "../servers/command";

export const DEFINITIONS = "servers/exchanges.toml";

/** What stands in a recording in place of every credential. */
export const PLACEHOLDER = "zganda-credential-removed";

/** The fields that hold a credential, which the recording never holds. */
export const CREDENTIALS: readonly string[] = ["basic", "password", "sasl_plain"];

export interface TurnDefinition {
  /** The template of the bytes sent; empty for a turn that only reads, such as a greeting. */
  readonly send: string;
  /** Whether the line becomes TLS after this turn's answer. */
  readonly starttls: boolean;
  /** Whether the answer runs to the end of the stream. */
  readonly expectClose: boolean;
}

export interface Exchange {
  /** `<protocol>/<exchange>`; the recording is `<id>.<server>.warc`. */
  readonly id: string;
  readonly protocol: string;
  readonly servers: readonly string[];
  /** A key of the seed record's endpoints. */
  readonly endpoint: string;
  readonly framing: ExchangeFraming;
  /** Patterns masked in both recordings before they are compared. */
  readonly volatile: readonly string[];
  /** Patterns whose adjacent matches are sorted, in both recordings, before they are compared. */
  readonly unordered: readonly string[];
  readonly turns: readonly TurnDefinition[];
}

/** The framing of an exchange: its protocol's; "close" is only for a turn that asks for it. */
export type ExchangeFraming = Exclude<Framing, "close">;

const FRAMINGS: readonly ExchangeFraming[] = ["http", "imap", "smtp", "sieve"];
const ID = /^(?<protocol>[a-z]+)\/[a-z0-9-]+$/u;
const FIELD = /\{(?<name>[a-z_]+)\}/gu;
const LENGTH_FIELD = "{content_length}";
const HEAD_END = "\r\n\r\n";
const NOT_FOUND = -1;
const FIRST_NUMBER = 1;
const NONE = 0;

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const refuse = (where: string, what: string): never => {
  throw new RefusalError(`${DEFINITIONS}: ${where}: ${what}`);
};

const textList = (
  table: Readonly<Record<string, unknown>>,
  key: string,
  where: string,
): string[] => {
  if (!(key in table)) {
    return [];
  }
  const value = table[key];
  if (!Array.isArray(value) || !value.every((item) => typeof item === "string")) {
    return refuse(where, "must be a list of strings");
  }
  return value.filter((item) => typeof item === "string");
};

const flag = (table: Readonly<Record<string, unknown>>, key: string, where: string): boolean => {
  const value = table[key] ?? false;
  if (typeof value !== "boolean") {
    return refuse(where, `\`${key}\` must be true or false`);
  }
  return value;
};

const turnOf = (value: unknown, where: string): TurnDefinition => {
  if (!isRecord(value) || typeof value["send"] !== "string") {
    return refuse(where, "a turn must be a table with a `send` string");
  }
  return {
    expectClose: flag(value, "expect_close", where),
    send: value["send"],
    starttls: flag(value, "starttls", where),
  };
};

/** The protocol named by an exchange's id, which must be `<protocol>/<exchange>`. */
const protocolOf = (id: unknown, where: string): string => {
  const match = typeof id === "string" && ID.exec(id);
  if (typeof match !== "object" || match === null || typeof match.groups !== "object") {
    return refuse(where, "`id` must be <protocol>/<exchange>, in lower case");
  }
  return match.groups["protocol"] ?? "";
};

const framingOf = (framing: unknown, id: string): ExchangeFraming => {
  const allowed = FRAMINGS.find((item) => item === framing);
  if (typeof allowed !== "string") {
    return refuse(id, `\`framing\` must be one of ${FRAMINGS.join(", ")}`);
  }
  return allowed;
};

const turnsOf = (turn: unknown, id: string): TurnDefinition[] => {
  if (!Array.isArray(turn) || turn.length === NONE) {
    return refuse(id, "there must be at least one [[exchange.turn]]");
  }
  return turn.map((item, at) => turnOf(item, `${id}: turn ${at + FIRST_NUMBER}`));
};

/** The servers an exchange is taken from: at least one, since one with none is never taken. */
const serversOf = (table: Readonly<Record<string, unknown>>, id: string): string[] => {
  const servers = textList(table, "servers", id);
  if (servers.length === NONE) {
    return refuse(id, "`servers` must name at least one server");
  }
  return servers;
};

const exchangeOf = (value: unknown, index: number): Exchange => {
  const where = `exchange ${index + FIRST_NUMBER}`;
  if (!isRecord(value)) {
    return refuse(where, "must be a table");
  }
  const { endpoint, id } = value;
  const protocol = protocolOf(id, where);
  if (typeof id !== "string" || typeof endpoint !== "string" || endpoint === "") {
    return refuse(where, "`endpoint` must be a key of the seed record's endpoints");
  }
  return {
    endpoint,
    framing: framingOf(value["framing"], id),
    id,
    protocol,
    servers: serversOf(value, id),
    turns: turnsOf(value["turn"], id),
    unordered: textList(value, "unordered", id),
    volatile: textList(value, "volatile", id),
  };
};

/**
 * Reads every exchange of the definitions file, refusing any field it does not allow. One id may
 * be defined more than once, for different servers, where what is sent differs by server.
 */
export const parseExchanges = (text: string): Exchange[] => {
  const document: unknown = TOML.parse(text);
  if (!isRecord(document) || !Array.isArray(document["exchange"])) {
    return refuse("document", "there is no [[exchange]] list");
  }
  const exchanges = document["exchange"].map((item, index) => exchangeOf(item, index));
  const pairs = exchanges.flatMap((exchange) =>
    exchange.servers.map((server) => `${exchange.id}.${server}`),
  );
  if (new Set(pairs).size !== pairs.length) {
    return refuse("document", "an exchange is defined twice for one server");
  }
  return exchanges;
};

export const readExchanges = async (): Promise<Exchange[]> =>
  parseExchanges(await file(inRepository(DEFINITIONS)).text());

/**
 * The template fields of a server: where the endpoint is, alice's names, and her credential in
 * each form a protocol sends it.
 */
export const fieldsOf = (info: ServerInfo, endpoint: EndpointInfo): Record<string, string> => {
  const { jmapAccountId, login, password } = info.accounts.alice;
  const fields: Record<string, string> = {
    basic: Buffer.from(`${login}:${password}`).toString("base64"),
    host: `${endpoint.host}:${endpoint.port}`,
    login,
    password,
    path: endpoint.path ?? "",
    sasl_plain: Buffer.from(`\0${login}\0${password}`).toString("base64"),
  };
  if (typeof jmapAccountId === "string") {
    fields["account_id"] = jmapAccountId;
  }
  return fields;
};

/** The same fields with the placeholder in place of every credential. */
export const redacted = (fields: Readonly<Record<string, string>>): Record<string, string> =>
  Object.fromEntries(
    Object.entries(fields).map(([name, value]: readonly [string, string]) => {
      if (CREDENTIALS.includes(name)) {
        return [name, PLACEHOLDER];
      }
      return [name, value];
    }),
  );

/** The fields with the IMAP tag of the turn added as `{tag}`. */
export const withTag = (
  fields: Readonly<Record<string, string>>,
  tag: string,
): Record<string, string> => Object.fromEntries([...Object.entries(fields), ["tag", tag]]);

/** Fills every `{name}` of a template but `{content_length}`; a field without a value refuses. */
export const fill = (template: string, fields: Readonly<Record<string, string>>): string =>
  template.replaceAll(FIELD, (whole: string, name: string) => {
    if (whole === LENGTH_FIELD) {
      return whole;
    }
    const value = fields[name];
    if (typeof value !== "string") {
      throw new RefusalError(`the template field ${whole} has no value`);
    }
    return value;
  });

/** The number of bytes after the end of an HTTP message's head. */
const bodyLength = (text: string): number => {
  const at = text.indexOf(HEAD_END);
  if (at === NOT_FOUND) {
    throw new RefusalError(`${LENGTH_FIELD} is used in a turn with no end of head`);
  }
  return Buffer.byteLength(text.slice(at + HEAD_END.length));
};

/**
 * The bytes of one turn, as Latin-1 text of their UTF-8 encoding: those sent, with the
 * credentials, and those recorded, without.
 */
export interface Rendered {
  readonly sent: string;
  readonly recorded: string;
}

const asLatin1 = (text: string): string => Buffer.from(text).toString("latin1");

/**
 * Fills a turn's template both ways. `{content_length}` is the length of the body sent, written
 * the same in both, so that the recording shows the request as it crossed but for the credential.
 */
export const render = (template: string, fields: Readonly<Record<string, string>>): Rendered => {
  const sent = fill(template, fields);
  const recorded = fill(template, redacted(fields));
  if (!template.includes(LENGTH_FIELD)) {
    return { recorded: asLatin1(recorded), sent: asLatin1(sent) };
  }
  const length = String(bodyLength(sent));
  return {
    recorded: asLatin1(recorded.replaceAll(LENGTH_FIELD, length)),
    sent: asLatin1(sent.replaceAll(LENGTH_FIELD, length)),
  };
};
