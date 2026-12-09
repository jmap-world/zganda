// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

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
 *   live           the whole live tier (servers/live.ts)
 *
 * A check fails the command with exit status 1; a refusal prints one line and does the same.
 */

import * as lib from "./lib";
import { type Outcome, check, checkAll, report } from "./servers/checks";
import { PROXY_PROFILE, PROXY_SERVICE } from "./servers/toxiproxy";
import {
  PortTakenError,
  compose,
  requireEngine,
  requireFreePorts,
  servicesIn,
} from "./servers/engine";
import { type Server, readTable, serverNamed } from "./servers/table";
import { connectionInfo, seed } from "./servers/seed";
import { ensureAuthority, newPasswords } from "./servers/secrets";
import { readInfo, removeInfo, writeInfo } from "./servers/info";
import { driverOf } from "./servers/drivers";
import { faults } from "./servers/proxy";
import process from "node:process";
import { runLive } from "./servers/live";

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

/** Checks the protocols that only read, which leaves the server as it was. */
const readingChecks = async (server: Server): Promise<Outcome[]> => {
  const info = await readInfo(server.name);
  if (typeof info !== "object") {
    return [];
  }
  const protocols = server.protocols.filter((protocol) => protocol !== "submission");
  const outcomes = await Promise.all(
    protocols.map(async (protocol) => {
      const outcome = await check(info, protocol);
      return outcome;
    }),
  );
  return outcomes;
};

/** Whether the server was seeded and every protocol that only reads still answers as seeded. */
const stillSeeded = async (server: Server): Promise<boolean> => {
  const outcomes = await readingChecks(server);
  return outcomes.length > NONE && outcomes.every((outcome) => outcome.ok);
};

/** Prepares a server that has no record yet, starts it, and finishes its set-up. */
const start = async (server: Server): Promise<void> => {
  const driver = driverOf(server.name);
  await requireFreePorts(server.service);
  if (typeof (await readInfo(server.name)) !== "object") {
    await driver.prepare(await newPasswords(server.name));
  }
  await compose(["up", "--wait", "--build", server.service]);
  await driver.afterStart(await connectionInfo(server));
};

/**
 * Brings a kept record up to date with the container that now runs: a recreated container may
 * have another address on the project network, and a pulled or rebuilt image another digest.
 * The passwords and the seeded counts stay as they were.
 */
const refreshRecord = async (server: Server): Promise<void> => {
  const kept = await readInfo(server.name);
  if (typeof kept !== "object") {
    return;
  }
  const live = await connectionInfo(server);
  await writeInfo({
    accounts: kept.accounts,
    address: live.address,
    ca: kept.ca,
    endpoints: kept.endpoints,
    format: kept.format,
    image: live.image,
    name: kept.name,
    release: kept.release,
    seeded: kept.seeded,
  });
};

/** Starts one server, seeds it unless it still holds its seed, and returns its outcomes. */
const upOne = async (server: Server): Promise<Outcome[]> => {
  await start(server);
  if (await stillSeeded(server)) {
    await refreshRecord(server);
    await lib.say(`${server.name}: already seeded`);
    const outcomes = await readingChecks(server);
    return outcomes;
  }
  await seed(server);
  const outcomes = await checkAll([server.name]);
  return outcomes;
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

const up = async (servers: readonly Server[], name: string): Promise<void> => {
  await requireEngine();
  await ensureAuthority(false);
  await startProxy(name);
  const results: Result[] = [];
  await lib.inOrder(servers, async (server) => {
    const outcomes = await forServer(server, async () => {
      const found = await upOne(server);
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

const down = async (servers: readonly Server[], name: string): Promise<void> => {
  await requireEngine();
  await compose(["down", ...(await servicesOf(servers, name))]);
};

const reset = async (servers: readonly Server[], name: string): Promise<void> => {
  await requireEngine();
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

await lib.runMain(async () => {
  const command = process.argv[COMMAND_ARGUMENT] ?? "";
  const name = process.argv[NAME_ARGUMENT] ?? "";
  const servers = await chosen(name);
  const commands: Readonly<Record<string, () => Promise<void>>> = {
    check: async () => {
      await checkNamed(servers);
    },
    down: async () => {
      await down(servers, name);
    },
    faults: async () => {
      await requireEngine();
      if (!(await faults())) {
        process.exitCode = 1;
      }
    },
    live: async () => {
      await runLive(servers, async (server) => {
        await reset([server], server.name);
      });
    },
    logs: async () => {
      await logs(servers, name);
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
