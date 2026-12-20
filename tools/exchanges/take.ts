// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Takes one exchange with one server: opens the connection, sends each turn and reads its answer
 * to the protocol's own end, and writes every byte that crossed as a WARC file. The client's bytes
 * in the file are the template filled with the placeholder, never the bytes sent, so no credential
 * is written; everything else is as it crossed, after TLS.
 */

import { type EndpointInfo, type ServerInfo, endpointOf } from "../servers/info";
import { type Entry, fromBytes, toBytes, writeWarc } from "./warc";
import {
  type Exchange,
  type ExchangeFraming,
  type TurnDefinition,
  fieldsOf,
  render,
  withTag,
} from "./definition";
import { openLine, startsIn } from "../servers/wire";
import type { Framing } from "../servers/framing";
import { inOrder } from "../lib";
import { inRepository } from "../servers/command";

/** What the recording says of the server besides the exchange. */
export interface Context {
  readonly release: string;
  readonly image: { readonly reference: string; readonly digest: string };
  readonly entries: readonly string[];
}

/** A turn that crossed, with its bytes as Latin-1 text. */
interface Crossed {
  readonly direction: "client" | "server";
  readonly security: "plain" | "tls";
  readonly text: string;
}

/** What playing an exchange needs of a connection. */
interface Talk {
  readonly send: (text: string) => Promise<void>;
  readonly answer: (framing: Framing, tag: string) => Promise<void>;
  readonly startTls: () => Promise<void>;
}

/** The name STARTTLS asks for: one of the names every test certificate holds. */
const SERVER_NAME = "localhost";
const TAG_PREFIX = "a";
const NO_TURN = 0;
const NEXT = 1;
const TARGET_WORD = 1;

const SCHEMES: Readonly<Record<ExchangeFraming, Readonly<Record<"plain" | "tls", string>>>> = {
  http: { plain: "http", tls: "https" },
  imap: { plain: "imap", tls: "imaps" },
  sieve: { plain: "sieve", tls: "sieve" },
  smtp: { plain: "smtp", tls: "smtps" },
};

/** The file of an exchange taken from a server, relative to the corpus directory. */
export const fileOf = (exchange: Exchange, server: string): string =>
  `${exchange.id}.${server}.warc`;

const contentType = (framing: ExchangeFraming, type: Entry["type"]): string => {
  if (framing === "http") {
    return `application/http;msgtype=${type}`;
  }
  return `application/x.zganda.${framing}-turn`;
};

/** The path a turn reaches: that of its HTTP request, or the endpoint's. */
const requestedPath = (exchange: Exchange, endpoint: EndpointInfo, request: string): string => {
  if (exchange.framing === "http" && request !== "") {
    return request.split(" ")[TARGET_WORD] ?? "";
  }
  return endpoint.path ?? "";
};

/**
 * The target URI of a record: the endpoint at 127.0.0.1 and the container's own port, so that it
 * does not depend on the host port.
 */
const targetOf = (exchange: Exchange, endpoint: EndpointInfo, request: string): string => {
  const scheme = SCHEMES[exchange.framing][startsIn(endpoint.security)];
  const requested = requestedPath(exchange, endpoint, request);
  return `${scheme}://127.0.0.1:${endpoint.containerPort}${requested}`;
};

/**
 * The target of each client turn, in order; an exchange that sends nothing has the endpoint's
 * alone. A server's turn takes the target of the client turn before it.
 */
const targetsOf = (
  exchange: Exchange,
  endpoint: EndpointInfo,
  recorded: readonly string[],
): string[] => {
  if (recorded.length === NO_TURN) {
    return [targetOf(exchange, endpoint, "")];
  }
  return recorded.map((request) => targetOf(exchange, endpoint, request));
};

/** The IMAP tag of the turn the answer belongs to: a new one for each turn that uses `{tag}`. */
interface Tags {
  readonly count: number;
  readonly tag: string;
}

const nextTags = (send: string, tags: Tags): Tags => {
  if (!send.includes("{tag}")) {
    return tags;
  }
  const count = tags.count + NEXT;
  return { count, tag: `${TAG_PREFIX}${count}` };
};

/** Fills and sends a turn's bytes, and returns those to record. */
const sendTurn = async (
  send: string,
  talk: Talk,
  fields: Readonly<Record<string, string>>,
): Promise<string> => {
  const rendered = render(send, fields);
  await talk.send(rendered.sent);
  return rendered.recorded;
};

/** Where the answer of a turn ends: at the end of the stream, or where the protocol says. */
const framingOf = (exchange: Exchange, turn: TurnDefinition): Framing => {
  if (turn.expectClose) {
    return "close";
  }
  return exchange.framing;
};

/** Sends every turn of the exchange in order and reads each answer; returns the text recorded. */
const play = async (
  exchange: Exchange,
  talk: Talk,
  fields: Readonly<Record<string, string>>,
): Promise<string[]> => {
  const recorded: string[] = [];
  const state = { tags: { count: NO_TURN, tag: "" } };
  await inOrder(exchange.turns, async (turn) => {
    state.tags = nextTags(turn.send, state.tags);
    if (turn.send !== "") {
      recorded.push(await sendTurn(turn.send, talk, withTag(fields, state.tags.tag)));
    }
    await talk.answer(framingOf(exchange, turn), state.tags.tag);
    if (turn.starttls) {
      await talk.startTls();
    }
  });
  return recorded;
};

/**
 * The recorded text of a client turn. Every client turn that crossed was sent by `play`, which
 * recorded it, so a missing one is a bug; the bytes sent are never the fallback, since they hold
 * the credential.
 */
const recordedAt = (recorded: readonly string[], index: number): string => {
  const block = recorded[index];
  if (typeof block !== "string") {
    throw new TypeError(`client turn ${index + NEXT} crossed but was not recorded`);
  }
  return block;
};

/** The records of the turns, with the recorded client text in place of the text sent. */
const entriesOf = (
  crossed: readonly Crossed[],
  recorded: readonly string[],
  describe: Readonly<{ framing: ExchangeFraming; targets: readonly string[] }>,
): Entry[] => {
  const sent = crossed.filter((turn) => turn.direction === "client").length;
  if (sent !== recorded.length) {
    throw new Error(`${sent} client turns crossed, but ${recorded.length} were recorded`);
  }
  const clients = { seen: NO_TURN };
  return crossed.map((turn): Entry => {
    let block = turn.text;
    let type: Entry["type"] = "response";
    if (turn.direction === "client") {
      block = recordedAt(recorded, clients.seen);
      clients.seen += NEXT;
      type = "request";
    }
    const contentTypeOf = contentType(describe.framing, type);
    const [first = ""] = describe.targets;
    return {
      block,
      contentType: contentTypeOf,
      security: turn.security,
      target: describe.targets[clients.seen - NEXT] ?? first,
      type,
    };
  });
};

/** Plays the exchange on a new connection and returns what crossed and what was recorded. */
const session = async (
  exchange: Exchange,
  info: ServerInfo,
  endpoint: EndpointInfo,
): Promise<{ crossed: Crossed[]; recorded: string[] }> => {
  const line = await openLine(
    { host: endpoint.host, port: endpoint.port, security: startsIn(endpoint.security) },
    inRepository(info.ca),
  );
  const talk: Talk = {
    answer: async (framing, tag) => {
      await line.answer(framing, tag);
    },
    send: async (text) => {
      await line.send(toBytes(text));
    },
    startTls: async () => {
      await line.startTls(SERVER_NAME);
    },
  };
  try {
    const recorded = await play(exchange, talk, fieldsOf(info, endpoint));
    const crossed: Crossed[] = [];
    for (const turn of line.turns) {
      crossed.push({
        direction: turn.direction,
        security: turn.security,
        text: fromBytes(turn.bytes),
      });
    }
    return { crossed, recorded };
  } finally {
    await line.close();
  }
};

/** Takes the exchange with the server and returns the WARC file, as Latin-1 text. */
export const take = async (
  exchange: Exchange,
  info: ServerInfo,
  context: Context,
): Promise<string> => {
  const endpoint = endpointOf(info, exchange.endpoint);
  const { crossed, recorded } = await session(exchange, info, endpoint);
  const [reference = ""] = context.image.reference.split("@");
  const targets = targetsOf(exchange, endpoint, recorded);
  return writeWarc(
    {
      digest: context.image.digest,
      endpoint: exchange.endpoint,
      entries: context.entries,
      image: reference,
      protocol: exchange.protocol,
      release: context.release,
      security: endpoint.security,
      server: info.name,
    },
    entriesOf(crossed, recorded, { framing: exchange.framing, targets }),
  );
};
