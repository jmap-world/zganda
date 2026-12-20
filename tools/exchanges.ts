// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Records the exchanges of servers/exchanges.toml with the running test servers, and compares a
 * fresh run with the recordings under servers/exchanges/. Commands:
 *
 *   record [--server <name>]   reset the servers, take every exchange into target/exchanges/, and
 *                              copy into servers/exchanges/ only the files that are new or that
 *                              differ once the volatile values are masked and the unordered
 *                              lists sorted
 *   compare [--server <name>]  take every exchange again, in memory, and report each recording
 *                              that differs from the fresh run or was taken at another release;
 *                              the fresh run of each such recording is written to
 *                              target/exchanges/
 *
 * A file with a release in its name, `<exchange>.<server>-<release>.warc`, is the frozen evidence
 * of a fixed deviation: neither command reads or writes it, since its name is never made here.
 */

import * as lib from "./lib";
import { type Exchange, readExchanges } from "./exchanges/definition";
import { TOML, file, write } from "bun";
import { difference, fromBytes, releaseOf, toBytes } from "./exchanges/warc";
import { fileOf, take } from "./exchanges/take";
import { inRepository, run } from "./servers/command";
import { imageOf } from "./servers/engine";
import path from "node:path";
import process from "node:process";
import { readInfo } from "./servers/info";
import { serverNamed } from "./servers/table";

export const CORPUS = "servers/exchanges";
const SCRATCH = "target/exchanges";
const REGISTER = "servers/deviations.toml";
const COMMAND_ARGUMENT = 2;
const OPTION_ARGUMENT = 3;
const VALUE_ARGUMENT = 4;
const NONE = 0;
const USAGE = "usage: bun tools/exchanges.ts <record|compare> [--server <name>]";

/** One exchange taken from one server. */
interface Pair {
  readonly exchange: Exchange;
  readonly server: string;
}

const pairsOf = (exchanges: readonly Exchange[], only: string): Pair[] =>
  exchanges.flatMap((exchange) =>
    exchange.servers
      .filter((server) => only === "" || server === only)
      .map((server) => ({ exchange, server })),
  );

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

/** The id of a register entry when its `exchanges` name the file, or no id. */
const idNaming = (entry: unknown, name: string): string[] => {
  if (!isRecord(entry) || typeof entry["id"] !== "string") {
    return [];
  }
  const { exchanges } = entry;
  if (Array.isArray(exchanges) && exchanges.includes(name)) {
    return [entry["id"]];
  }
  return [];
};

/** The ids of the register entries whose `exchanges` name the file. */
const entriesNaming = async (name: string): Promise<string[]> => {
  const document: unknown = TOML.parse(await file(inRepository(REGISTER)).text());
  if (!isRecord(document) || !Array.isArray(document["entry"])) {
    return [];
  }
  const entries: readonly unknown[] = document["entry"];
  return entries.flatMap((entry) => idNaming(entry, name));
};

/** The pair taken now, with the release the server reports; a server not up is a refusal. */
const takeNow = async (pair: Pair): Promise<string> => {
  const info = await readInfo(pair.server);
  if (typeof info !== "object") {
    throw new lib.RefusalError(`${pair.server} is not up: run \`just servers-up ${pair.server}\``);
  }
  const server = await serverNamed(pair.server);
  const taken = await take(pair.exchange, info, {
    entries: await entriesNaming(fileOf(pair.exchange, pair.server)),
    image: await imageOf(server.service),
    release: info.release,
  });
  return taken;
};

/** The tracked file as Latin-1 text, or the empty string when there is none. */
const tracked = async (name: string): Promise<string> => {
  const stored = file(inRepository(CORPUS, name));
  if (!(await stored.exists())) {
    return "";
  }
  return fromBytes(await stored.bytes());
};

/** What differs between a fresh recording and the tracked one, after masking and ordering. */
const findingsFor = (pair: Pair, fresh: string, kept: string): string[] => {
  const name = path.join(CORPUS, fileOf(pair.exchange, pair.server));
  const findings: string[] = [];
  const found = difference(fresh, kept, pair.exchange);
  if (found !== "") {
    findings.push(lib.fileFinding(name, found));
  }
  const now = releaseOf(fresh);
  const then = releaseOf(kept);
  if (now !== then) {
    findings.push(
      lib.fileFinding(name, `recorded at release ${then}, but the server reports ${now}`),
    );
  }
  return findings;
};

/**
 * Writes a fresh recording into target/exchanges/, so that a difference can be read byte for byte
 * where it was found, on a machine other than the one that recorded the tracked file.
 */
const keepFresh = async (pair: Pair, fresh: string): Promise<void> => {
  await write(inRepository(SCRATCH, fileOf(pair.exchange, pair.server)), toBytes(fresh), {
    createPath: true,
  });
};

/** What differs, as `findingsFor` says; when anything does, the fresh recording is kept. */
const findingsKeepingFresh = async (pair: Pair, fresh: string, kept: string): Promise<string[]> => {
  const findings = findingsFor(pair, fresh, kept);
  if (findings.length > NONE) {
    await keepFresh(pair, fresh);
  }
  return findings;
};

const compareOne = async (pair: Pair): Promise<string[]> => {
  const name = path.join(CORPUS, fileOf(pair.exchange, pair.server));
  try {
    const fresh = await takeNow(pair);
    const kept = await tracked(fileOf(pair.exchange, pair.server));
    if (kept === "") {
      return [lib.fileFinding(name, "not recorded: run `just exchanges-record`")];
    }
    return await findingsKeepingFresh(pair, fresh, kept);
  } catch (error) {
    if (error instanceof lib.RefusalError) {
      return [lib.fileFinding(name, error.message)];
    }
    throw error;
  }
};

/** Every disagreement between a fresh run and the recordings of the named server, or of all. */
export const compareAll = async (only = ""): Promise<string[]> => {
  const findings: string[] = [];
  await lib.inOrder(pairsOf(await readExchanges(), only), async (pair) => {
    findings.push(...(await compareOne(pair)));
  });
  return findings;
};

/** Whether a fresh recording should replace the tracked one: it is new, or it differs. */
const replaces = async (pair: Pair, fresh: string): Promise<boolean> => {
  const kept = await tracked(fileOf(pair.exchange, pair.server));
  return kept === "" || findingsFor(pair, fresh, kept).length > NONE;
};

const resetServer = async (server: string): Promise<void> => {
  await lib.say(`${server}: resetting`);
  const ran = await run(["bun", "tools/servers.ts", "reset", server]);
  if (ran.code !== NONE) {
    throw new lib.RefusalError(`${server}: reset failed: ${ran.stderr.trim()}`);
  }
};

const recordAll = async (only: string): Promise<void> => {
  const pairs = pairsOf(await readExchanges(), only);
  const servers = [...new Set(pairs.map((pair) => pair.server))].map(
    (name): { readonly name: string } => ({ name }),
  );
  await lib.inOrder(servers, async (server) => {
    await resetServer(server.name);
  });
  await lib.inOrder(pairs, async (pair) => {
    const name = fileOf(pair.exchange, pair.server);
    const fresh = await takeNow(pair);
    await keepFresh(pair, fresh);
    if (await replaces(pair, fresh)) {
      await write(inRepository(CORPUS, name), toBytes(fresh), { createPath: true });
    }
  });
  const status = await run(["git", "status", "--short", CORPUS]);
  await lib.say(status.stdout.trimEnd());
};

/** The value of `--server`, or the empty string for every server. */
const serverOption = (): string => {
  const option = process.argv[OPTION_ARGUMENT] ?? "";
  if (option === "") {
    return "";
  }
  const value = process.argv[VALUE_ARGUMENT] ?? "";
  if (option !== "--server" || value === "") {
    throw new lib.RefusalError(USAGE);
  }
  return value;
};

/** Prints the findings of a comparison and fails the command when there is one. */
const compareCommand = async (only: string): Promise<void> => {
  const findings = await compareAll(only);
  await lib.inOrder(
    findings.map((text): { readonly text: string } => ({ text })),
    async (finding) => {
      await lib.say(finding.text);
    },
  );
  if (findings.length > NONE) {
    process.exitCode = 1;
  }
};

if (import.meta.main) {
  await lib.runMain(async () => {
    const command = process.argv[COMMAND_ARGUMENT] ?? "";
    const only = serverOption();
    if (command === "record") {
      await recordAll(only);
    } else if (command === "compare") {
      await compareCommand(only);
    } else {
      throw new lib.RefusalError(USAGE);
    }
  });
}
