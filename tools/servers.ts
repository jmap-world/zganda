// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Starts, seeds, checks, stops and resets the test servers of servers/servers.toml, which run
 * under Compose as the project `zganda-servers`. Commands, each for one server or, with no name,
 * for every server of the table and the proxy:
 *
 *   up [name]      start, seed where needed, and check every listed protocol
 *   down [name]    stop and remove the containers, keeping the volumes and the seed's record
 *   reset [name]   remove the volumes as well, then `up`; with no name, a new test authority too
 *   status         what runs, at which release, and what answers
 *   logs [name]    the servers' logs
 *   seed <name>    seed a started server
 *   check [name]   check every listed protocol, the submission check included
 *   faults         break exchanges with Stalwart through the proxy, and report each break
 *   live [--part p] the whole live tier (servers/live.ts), or one part of it
 *   million        start the million-message server and load it, or finish loading it
 *
 * `up`, `down` and `reset` of a server also reach the servers that use its accounts
 * (`accounts_of` in the table).
 * A check fails the command with exit status 1; a refusal prints one line and does the same.
 */

import * as lib from "./lib";
import { type Outcome, checkAll, report } from "./servers/checks";
import { PROXY_PROFILE, PROXY_SERVICE } from "./servers/toxiproxy";
import {
  PortTakenError,
  compose,
  requireEngine,
  requireFreePorts,
  servicesIn,
} from "./servers/engine";
import { type Server, readTable, serverNamed, withAccountUsers } from "./servers/table";
import { livePart, runLive } from "./servers/live";
import { seedOrRead, start } from "./servers/start";
import { ensureAuthority } from "./servers/secrets";
import { faults } from "./servers/proxy";
import { loadMillion } from "./servers/million";
import process from "node:process";
import { readingChecks } from "./servers/reading";
import { removeInfo } from "./servers/info";
import { seed } from "./servers/seed";

const COMMAND_ARGUMENT = 2;
const NAME_ARGUMENT = 3;
const NONE = 0;

/** The named server, or every server of the table when no name is given. */
const chosen = async (name: string): Promise<Server[]> => {
  if (name === "") {
    const servers = await readTable();
    return servers;
  }
  const server = await serverNamed(name);
  return [server];
};

/** Runs a step for one server; a refusal it throws is given the server's name. */
const forServer = async <Value>(server: Server, step: () => Promise<Value>): Promise<Value> => {
  try {
    const result = await step();
    return result;
  } catch (error) {
    if (error instanceof PortTakenError) {
      throw new lib.RefusalError(`${server.name}: ${error.message}`);
    }
    if (error instanceof lib.RefusalError && !error.message.startsWith(`${server.name}:`)) {
      throw new lib.RefusalError(`${server.name}: ${error.message}`);
    }
    throw error;
  }
};

const failUnlessOk = (outcomes: readonly Outcome[]): void => {
  if (!outcomes.every((outcome) => outcome.ok)) {
    process.exitCode = 1;
  }
};

/** A server and what its checks found. */
interface Result {
  readonly server: Server;
  readonly outcomes: readonly Outcome[];
}

/** Starts the proxy, which `faults` drives; it holds nothing, so it is never seeded. */
const startProxy = async (name: string): Promise<void> => {
  if (name === "") {
    await requireFreePorts(PROXY_SERVICE);
    await compose(["up", "--wait", PROXY_SERVICE]);
  }
};

/**
 * Starts every server, and those that use their accounts, before any is seeded or checked, since
 * the submission of one may relay through another; then seeds and checks each in turn.
 */
const up = async (chosenServers: readonly Server[], name: string): Promise<void> => {
  await requireEngine();
  await ensureAuthority(false);
  await startProxy(name);
  const servers = await withAccountUsers(chosenServers);
  await lib.inOrder(servers, async (server) => {
    await forServer(server, async () => {
      await start(server);
    });
  });
  const results: Result[] = [];
  await lib.inOrder(servers, async (server) => {
    const outcomes = await forServer(server, async () => {
      const found = await seedOrRead(server);
      return found;
    });
    results.push({ outcomes, server });
  });
  await lib.inOrder(results, async (result: Result) => {
    await report(result.server, result.outcomes);
  });
  failUnlessOk(results.flatMap((result: Result) => result.outcomes));
};

/**
 * The services a command reaches: those of the named server, or with no name every service the
 * table's profiles and the proxy's profile enable, the sink among them. A service of a profile
 * outside these, such as a large server started on its own, is never reached by a command
 * without a name.
 */
const servicesOf = async (servers: readonly Server[], name: string): Promise<string[]> => {
  if (name !== "") {
    return servers.map((server) => server.service);
  }
  const services = await servicesIn([...servers.map((server) => server.profile), PROXY_PROFILE]);
  return services;
};

/** Stops the servers, and those that use their accounts. */
const down = async (chosenServers: readonly Server[], name: string): Promise<void> => {
  await requireEngine();
  const servers = await withAccountUsers(chosenServers);
  await compose(["down", ...(await servicesOf(servers, name))]);
};

/**
 * Resets the servers, and those that use their accounts, whose record holds the passwords the
 * reset replaces.
 */
const reset = async (chosenServers: readonly Server[], name: string): Promise<void> => {
  await requireEngine();
  const servers = await withAccountUsers(chosenServers);
  if (name === "") {
    await ensureAuthority(true);
  }
  await compose(["down", "--volumes", ...(await servicesOf(servers, name))]);
  await lib.inOrder(servers, async (server) => {
    await removeInfo(server.name);
  });
  await up(servers, name);
};

const status = async (servers: readonly Server[]): Promise<void> => {
  await requireEngine();
  const running = await compose(["ps"]);
  await lib.say(running.trimEnd());
  const outcomes: Outcome[] = [];
  await lib.inOrder(servers, async (server) => {
    const found = await readingChecks(server);
    await report(server, found);
    outcomes.push(...found);
    if (found.length > NONE && server.protocols.includes("submission")) {
      await lib.say("  submission: not checked here, as the check sends mail");
    }
  });
  failUnlessOk(outcomes);
};

const logs = async (servers: readonly Server[], name: string): Promise<void> => {
  await requireEngine();
  const printed = await compose(["logs", "--no-color", ...(await servicesOf(servers, name))]);
  await lib.say(printed.trimEnd());
};

const seedOne = async (servers: readonly Server[]): Promise<void> => {
  await requireEngine();
  await lib.inOrder(servers, async (server) => {
    await forServer(server, async () => {
      await seed(server);
    });
    await lib.say(`${server.name}: seeded`);
  });
};

const checkNamed = async (servers: readonly Server[]): Promise<void> => {
  await requireEngine();
  const outcomes = await checkAll(servers.map((server) => server.name));
  await lib.inOrder(servers, async (server) => {
    await report(
      server,
      outcomes.filter((outcome) => outcome.server === server.name),
    );
  });
  failUnlessOk(outcomes);
};

/**
 * The server a command names. `live` takes options, not a name; for every other command the
 * argument is a name, so that a mistyped option is refused as an unknown server.
 */
const nameOf = (command: string, argument: string): string => {
  if (command === "live") {
    return "";
  }
  return argument;
};

const runFaults = async (): Promise<void> => {
  await requireEngine();
  if (!(await faults())) {
    process.exitCode = 1;
  }
};

await lib.runMain(async () => {
  const command = process.argv[COMMAND_ARGUMENT] ?? "";
  const name = nameOf(command, process.argv[NAME_ARGUMENT] ?? "");
  const servers = await chosen(name);
  const commands: Readonly<Record<string, () => Promise<void>>> = {
    check: async () => {
      await checkNamed(servers);
    },
    down: async () => {
      await down(servers, name);
    },
    faults: runFaults,
    live: async () => {
      await runLive(servers, {
        part: livePart(process.argv.slice(NAME_ARGUMENT)),
        reset: async (server) => {
          await reset([server], server.name);
        },
      });
    },
    logs: async () => {
      await logs(servers, name);
    },
    million: async () => {
      await loadMillion();
    },
    reset: async () => {
      await reset(servers, name);
    },
    seed: async () => {
      await seedOne(servers);
    },
    status: async () => {
      await status(servers);
    },
    up: async () => {
      await up(servers, name);
    },
  };
  const run = commands[command];
  if (typeof run !== "function") {
    throw new lib.RefusalError(
      `usage: bun tools/servers.ts <${Object.keys(commands).join("|")}> [name]`,
    );
  }
  await run();
});
