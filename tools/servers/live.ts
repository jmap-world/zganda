// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The live tier: what runs against the real servers and is too slow or too stateful for the fast
 * group. Every small server is reset first, so that a run starts from the seeded counts whatever
 * an earlier run did: the submission check leaves a message in bob's inbox and in the sink.
 * Stalwart is reset once more before the breaks, which need a server the submission check has not
 * changed. The million-message server is counted but never reset or started. A refusal inside a
 * part is that part's finding, so that the parts that ran before it keep theirs.
 */

import * as lib from "../lib";
import { MILLION, TOTAL, checkMillion } from "./million";
import { type Server, serverNamed } from "./table";
import { isRunning, requireEngine } from "./engine";
import { check } from "./checks";
import { compareAll } from "../exchanges";
import process from "node:process";
import { readInfo } from "./info";
import { showBreaks } from "./proxy";

const NONE = 0;
const FAILED = 1;
const MILLION_PART = "million";

/** Resets one server: its volumes go, then it is started, seeded and checked again. */
type Reset = (server: Readonly<Server>) => Promise<void>;

/** How a run is made: the way a server is reset, and the one part to run, or "" for all. */
export interface LiveOptions {
  readonly reset: Reset;
  readonly part: string;
}

/** One part of the tier: its name, and what it runs, which returns the findings. */
interface Part {
  readonly name: string;
  readonly run: () => Promise<readonly string[]>;
  /** Why the part is left out of this run, or the empty string when it runs. */
  readonly skip?: () => Promise<string>;
}

/** The small servers that have no record or no running container, each with the reason. */
const notReady = async (servers: readonly Server[]): Promise<string[]> => {
  const missing: string[] = [];
  await lib.inOrder(servers, async (server) => {
    if (typeof (await readInfo(server.name)) !== "object") {
      missing.push(`${server.name} (no record)`);
    } else if (!(await isRunning(server.service))) {
      missing.push(`${server.name} (not running)`);
    }
  });
  return missing;
};

/** Refuses, naming each server, unless every one has a record and a running container. */
const requireReady = async (servers: readonly Server[]): Promise<void> => {
  const missing = await notReady(servers);
  if (missing.length > NONE) {
    throw new lib.RefusalError(
      `the live tier needs every server up and seeded: ${missing.join(", ")}`,
    );
  }
};

/** Runs the checks of every listed protocol that sends mail, or of those that do not. */
const checkEach = async (servers: readonly Server[], sending: boolean): Promise<string[]> => {
  const failed: string[] = [];
  await lib.inOrder(servers, async (server) => {
    const info = await readInfo(server.name);
    if (typeof info !== "object") {
      return;
    }
    const protocols = server.protocols
      .filter((protocol) => (protocol === "submission") === sending)
      .map((protocol): { readonly protocol: typeof protocol } => ({ protocol }));
    await lib.inOrder(protocols, async (listed) => {
      const outcome = await check(info, listed.protocol);
      if (!outcome.ok) {
        failed.push(`${server.name} ${listed.protocol}: ${outcome.seen}`);
      }
    });
  });
  return failed;
};

/** The findings of a run of resets: a reset reports a failed check as the exit status. */
const resetFindings = (): string[] => {
  if (process.exitCode === NONE) {
    return [];
  }
  return ["a server failed its checks"];
};

/** Resets the servers one by one. */
const resetAll = async (servers: readonly Server[], reset: Reset): Promise<string[]> => {
  await lib.inOrder(servers, async (server) => {
    await reset(server);
  });
  return resetFindings();
};

/**
 * Resets Stalwart, then shows the breaks on it. The findings are the failed checks of the reset,
 * which a reset reports as the exit status, and the breaks that went unexpectedly.
 */
const brokenLines = async (reset: Reset): Promise<string[]> => {
  await reset(await serverNamed("stalwart"));
  const resetFound = resetFindings().map((line) => `stalwart reset: ${line}`);
  process.exitCode = NONE;
  const breaks = await showBreaks();
  return [
    ...resetFound,
    ...breaks
      .filter((result) => !result.ok)
      .map((result) => `${result.exchange}: ${result.point} [${result.fault}]: ${result.seen}`),
  ];
};

/**
 * What the million-message server holds against what it should: no finding when it holds them
 * all. A server never loaded is a finding here; a whole run skips the part before this runs.
 */
const millionFindings = async (): Promise<string[]> => {
  const million = await checkMillion();
  if (million === "absent") {
    return ["not loaded; run `just servers-million`"];
  }
  if (million === "stopped") {
    return [`${MILLION}: not running; run \`just servers-million\``];
  }
  if (million !== TOTAL) {
    return [`holds ${million} messages, expected ${TOTAL}`];
  }
  return [];
};

/**
 * Runs a part and returns what it found. A refusal is a finding of the part, so the parts after
 * it still run and the ones before it keep theirs.
 */
const found = async (part: Readonly<Part>): Promise<string[]> => {
  try {
    const findings = await part.run();
    return [...findings];
  } catch (error) {
    if (error instanceof lib.RefusalError) {
      return [error.message];
    }
    throw error;
  }
};

/** Why a part is left out of this run, or the empty string when it runs. */
const skipReason = async (part: Readonly<Part>): Promise<string> => {
  if (typeof part.skip !== "function") {
    return "";
  }
  const reason = await part.skip();
  return reason;
};

/** Runs a part, says what it found as soon as it ends, and returns its findings named by it. */
const runWhole = async (part: Readonly<Part>): Promise<string[]> => {
  process.exitCode = NONE;
  const raw = await found(part);
  const findings = raw.map((line) => `${part.name}: ${line}`);
  let verdict = "ok";
  if (findings.length > NONE) {
    verdict = `${findings.length} finding(s)`;
  }
  await lib.say(`${part.name}: ${verdict}`);
  await lib.inOrder(
    findings.map((text): { readonly text: string } => ({ text })),
    async (finding) => {
      await lib.say(`  ${finding.text}`);
    },
  );
  return findings;
};

/** Runs a part, or says why it is skipped; returns its findings named by it. */
const runPart = async (part: Readonly<Part>): Promise<string[]> => {
  const reason = await skipReason(part);
  if (reason !== "") {
    await lib.say(`${part.name}: skipped, ${reason}`);
    return [];
  }
  const findings = await runWhole(part);
  return findings;
};

/** The parts of the tier, in the order they run. */
const partsOf = (servers: readonly Server[], options: Readonly<LiveOptions>): Part[] => [
  {
    name: "resets",
    run: async (): Promise<string[]> => {
      const findings = await resetAll(servers, options.reset);
      return findings;
    },
  },
  { name: "exchanges", run: compareAll },
  {
    name: "checks",
    run: async (): Promise<string[]> => {
      const findings = await checkEach(servers, false);
      return findings;
    },
  },
  {
    name: "submission",
    run: async (): Promise<string[]> => {
      const findings = await checkEach(servers, true);
      return findings;
    },
  },
  {
    name: "breaks",
    run: async (): Promise<string[]> => {
      const findings = await brokenLines(options.reset);
      return findings;
    },
  },
  {
    name: MILLION_PART,
    run: async (): Promise<string[]> => {
      const findings = await millionFindings();
      return findings;
    },
    skip: async (): Promise<string> => {
      const recorded = typeof (await readInfo(MILLION)) === "object";
      if (recorded || options.part === MILLION_PART) {
        return "";
      }
      return "not loaded";
    },
  },
];

/** The parts to run: the named one, or all; an unknown name is a refusal listing the names. */
const selected = (parts: readonly Part[], name: string): Part[] => {
  if (name === "") {
    return [...parts];
  }
  const chosen = parts.filter((part) => part.name === name);
  if (chosen.length === NONE) {
    throw new lib.RefusalError(
      `no live part ${name}: the parts are ${parts.map((part) => part.name).join(", ")}`,
    );
  }
  return chosen;
};

/**
 * The part named by `--part <part>` among the arguments after `live`, or the empty string for
 * the whole tier; any other argument is a refusal.
 */
export const livePart = (args: readonly string[]): string => {
  const [option = "", part = ""] = args;
  if (option === "") {
    return "";
  }
  if (option !== "--part" || part === "") {
    throw new lib.RefusalError("usage: bun tools/servers.ts live [--part <part>]");
  }
  return part;
};

/**
 * Runs the tier, or one part of it, and prints each part's findings as the part ends. The exit
 * status is 1 when any part found anything. The small servers must be up and seeded before
 * anything is reset, unless only the million-message count is asked for.
 */
export const runLive = async (
  servers: readonly Server[],
  options: Readonly<LiveOptions>,
): Promise<void> => {
  await requireEngine();
  const parts = selected(partsOf(servers, options), options.part);
  if (parts.some((part) => part.name !== MILLION_PART)) {
    await requireReady(servers);
  }
  const findings: string[] = [];
  await lib.inOrder(parts, async (part) => {
    findings.push(...(await runPart(part)));
  });
  process.exitCode = NONE;
  if (findings.length > NONE) {
    process.exitCode = FAILED;
    await lib.say(`live: ${findings.length} finding(s)`);
  }
};
