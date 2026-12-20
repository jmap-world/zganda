// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * An exchange with Stalwart run step by step through a proxy made for one break. The client is
 * our own line, so that a refusal, a reset and a close each reach it as what they are, and the
 * bytes of the answer it was reading when the connection ended are counted.
 */

import { CONNECT, END, type Fault, NOT_TIMED, type Observation } from "./breaks";
import { type Framing, openLine } from "./wire";
import { type ServerInfo, endpointOf } from "./info";
import { Buffer } from "node:buffer";
import { RefusalError } from "../lib";
import { endingOf } from "./verdicts";
import { inRepository } from "./command";
import { performance } from "node:perf_hooks";
import { withProxy } from "./toxiproxy";

const NONE = 0;
/** The host name the test certificate names, which the TLS of a proxied connection checks. */
const SERVER_NAME = "localhost";

/** One step of an exchange: a command and the answer it is read to, or the TLS handshake. */
export interface Step {
  readonly name: string;
  /** What the client sends first; empty for an answer the server gives unasked. */
  readonly send: string;
  readonly framing: Framing;
  readonly tag: string;
  /** What the answer starts with when the server accepts; empty for any answer. */
  readonly accepts: string;
  readonly handshake: boolean;
  /** The time this step takes is how long the server took to close the connection. */
  readonly timed: boolean;
}

/** A step with the fields given, and the defaults of a step that only reads to the close. */
export const step = (name: string, fields: Readonly<Partial<Step>>): Step => ({
  accepts: fields.accepts ?? "",
  framing: fields.framing ?? "close",
  handshake: fields.handshake ?? false,
  name,
  send: fields.send ?? "",
  tag: fields.tag ?? "",
  timed: fields.timed ?? false,
});

/** What a run of an exchange gives: what the client saw, and the length of each answer read. */
export interface Run {
  readonly observation: Observation;
  readonly answers: readonly number[];
}

/** An open connection, behind functions that hold it. */
interface Talk {
  /** Runs a step; false when the server answered with a refusal of its own. */
  readonly run: (each: Step) => Promise<boolean>;
  /** The bytes of the answer being read that had arrived when the connection ended. */
  readonly unread: () => number;
}

const ended = (seen: Readonly<Omit<Observation, "closeMilliseconds">>): Observation => ({
  closeMilliseconds: NOT_TIMED,
  ending: seen.ending,
  received: seen.received,
  step: seen.step,
});

/** Runs one step, and says how the exchange ended if it ended there. */
const tryStep = async (talk: Talk, each: Step): Promise<Observation | string> => {
  try {
    if (!(await talk.run(each))) {
      return ended({ ending: "rejected", received: NONE, step: each.name });
    }
    return "";
  } catch (error) {
    if (!(error instanceof RefusalError)) {
      throw error;
    }
    return ended({ ending: endingOf(error.message), received: talk.unread(), step: each.name });
  }
};

/** How long a step took, where it is the timed one, or the time carried from an earlier step. */
const timeOf = (each: Step, started: number, carried: number): number => {
  if (each.timed) {
    return Math.round(performance.now() - started);
  }
  return carried;
};

/**
 * The steps run one after another; the first that fails says how the exchange ended, and an
 * exchange that ends whole carries how long its timed step took.
 */
const runSteps = async (
  talk: Talk,
  steps: readonly Step[],
  closeMilliseconds: number,
): Promise<Observation> => {
  const [first, ...rest] = steps;
  if (typeof first !== "object") {
    return { closeMilliseconds, ending: "whole", received: NONE, step: END };
  }
  const started = performance.now();
  const failed = await tryStep(talk, first);
  if (typeof failed === "object") {
    return failed;
  }
  const later = await runSteps(talk, rest, timeOf(first, started, closeMilliseconds));
  return later;
};

/** An open connection: its steps, and how it is closed, giving the length of each answer. */
interface Opened {
  readonly talk: Talk;
  readonly finish: () => Promise<number[]>;
}

/** The connection, behind functions that hold it, or the refusal that stopped it opening. */
const connectTo = async (
  info: ServerInfo,
  address: Readonly<{ host: string; port: number }>,
): Promise<Opened | RefusalError> => {
  const line = await openLine(
    { host: address.host, port: address.port, security: "plain" },
    inRepository(info.ca),
  ).catch((error: unknown) => {
    if (error instanceof RefusalError) {
      return error;
    }
    throw error;
  });
  if (line instanceof RefusalError) {
    return line;
  }
  const run = async (each: Step): Promise<boolean> => {
    if (each.handshake) {
      await line.startTls(SERVER_NAME);
      return true;
    }
    if (each.send !== "") {
      await line.send(Buffer.from(each.send, "latin1"));
    }
    const answer = await line.answer(each.framing, each.tag);
    return Buffer.from(answer).toString("latin1").startsWith(each.accepts);
  };
  const finish = async (): Promise<number[]> => {
    await line.close();
    const answers: number[] = [];
    for (const turn of line.turns) {
      if (turn.direction === "server") {
        answers.push(turn.bytes.length);
      }
    }
    return answers;
  };
  return { finish, talk: { run, unread: () => line.unread } };
};

/** Runs an exchange through a proxy at the address, from the connection to its last step. */
const runExchange = async (
  info: ServerInfo,
  address: Readonly<{ host: string; port: number }>,
  steps: readonly Step[],
): Promise<Run> => {
  const opened = await connectTo(info, address);
  if (opened instanceof RefusalError) {
    const observation = ended({ ending: endingOf(opened.message), received: NONE, step: CONNECT });
    return { answers: [], observation };
  }
  const observation = await runSteps(opened.talk, steps, NOT_TIMED);
  return { answers: await opened.finish(), observation };
};

/** Where the proxy sends a break's connection: Stalwart's container port for the endpoint. */
const upstreamOf = (info: ServerInfo, key: string): string =>
  `stalwart:${endpointOf(info, key).containerPort}`;

/** Runs an exchange through a proxy to the endpoint, made for this run with the fault set. */
export const through = async (
  info: ServerInfo,
  proxy: Readonly<{ name: string; endpoint: string; fault: Fault }>,
  steps: readonly Step[],
): Promise<Run> => {
  const run = await withProxy(
    { fault: proxy.fault, name: proxy.name, upstream: upstreamOf(info, proxy.endpoint) },
    async (address) => {
      const done = await runExchange(info, address, steps);
      return done;
    },
  );
  return run;
};
