// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * The live tier: what runs against the real servers and is too slow or too stateful for the fast
 * group. Every small server is reset first, so that a run starts from the seeded counts whatever
 * an earlier run did: the submission check leaves a message in bob's inbox and in the sink.
 * Stalwart is reset once more before the breaks, which need a server the submission check has not
 * changed.
 */

import * as lib from "../lib";
import { type Server, serverNamed } from "./table";
import { isRunning, requireEngine } from "./engine";
import { check } from "./checks";
import { checkMillion } from "./million";
import { compareAll } from "../exchanges";
import process from "node:process";
import { readInfo } from "./info";
import { showBreaks } from "./proxy";

const NONE = 0;
const FAILED = 1;

/** Resets one server: its volumes go, then it is started, seeded and checked again. */
type Reset = (server: Readonly<Server>) => Promise<void>;

/** One part of the tier: its name, and what it runs, which returns the findings. */
interface Part {
  readonly name: string;
  readonly run: () => Promise<readonly string[]>;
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

/** Shows the breaks on a freshly reset Stalwart; the findings are those that went unexpectedly. */
const brokenLines = async (reset: Reset): Promise<string[]> => {
  await reset(await serverNamed("stalwart"));
  process.exitCode = NONE;
  const breaks = await showBreaks();
  return breaks
    .filter((result) => !result.ok)
    .map((result) => `${result.exchange}: ${result.point} [${result.fault}]: ${result.seen}`);
};

/** What the million-message server holds, or a line saying it was never loaded. */
const millionLine = async (): Promise<string> => {
  const million = await checkMillion();
  if (million === "absent") {
    return "million: skipped, not loaded";
  }
  return `million: ${million} messages`;
};

/** Runs a part, says whether it found nothing, and returns what it found, named by the part. */
const runPart = async (part: Readonly<Part>): Promise<string[]> => {
  process.exitCode = NONE;
  const found = await part.run();
  let verdict = "ok";
  if (found.length > NONE) {
    verdict = `${found.length} finding(s)`;
  }
  await lib.say(`${part.name}: ${verdict}`);
  return found.map((line) => `${part.name}: ${line}`);
};

/** The parts of the tier, in the order they run. */
const partsOf = (servers: readonly Server[], reset: Reset): Part[] => [
  {
    name: "resets",
    run: async (): Promise<string[]> => {
      const found = await resetAll(servers, reset);
      return found;
    },
  },
  { name: "exchanges", run: compareAll },
  {
    name: "checks",
    run: async (): Promise<string[]> => {
      const found = await checkEach(servers, false);
      return found;
    },
  },
  {
    name: "submission",
    run: async (): Promise<string[]> => {
      const found = await checkEach(servers, true);
      return found;
    },
  },
  {
    name: "breaks",
    run: async (): Promise<string[]> => {
      const found = await brokenLines(reset);
      return found;
    },
  },
];

/**
 * Runs the whole tier over the small servers and prints every finding. The exit status is 1 when
 * any part failed. A server that is not up and seeded is refused before anything is reset.
 */
export const runLive = async (servers: readonly Server[], reset: Reset): Promise<void> => {
  await requireEngine();
  await requireReady(servers);
  const findings: string[] = [];
  await lib.inOrder(partsOf(servers, reset), async (part) => {
    findings.push(...(await runPart(part)));
  });
  await lib.say(await millionLine());
  await lib.inOrder(
    findings.map((text): { readonly text: string } => ({ text })),
    async (finding) => {
      await lib.say(finding.text);
    },
  );
  process.exitCode = NONE;
  if (findings.length > NONE) {
    process.exitCode = FAILED;
  }
};
