// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Every call to the container engine. Each command names the Compose project and file, so that
 * nothing outside this project's containers, networks and volumes is ever touched, and host ports
 * are asked of the engine rather than written a second time outside servers/compose.yaml.
 */

import { inRepository, run } from "./command";
import { RefusalError } from "../lib";
import { listen } from "bun";

export const PROJECT = "zganda-servers";

const COMPOSE_FILE = inRepository("servers", "compose.yaml");
const NETWORK = `${PROJECT}_default`;
const ENGINE_MISSING =
  "no container engine with Compose answers: install or start one, such as OrbStack on macOS";
const PORT_TAKEN = /address already in use|port is already allocated|ports are not available/u;
const LOOPBACK_PORT = /127\.0\.0\.1:(?<port>\d+)/u;
const HOST_PORT = /:(?<port>\d+)\s*$/u;
const SUCCESS = 0;
/** How long the engine has to answer before it counts as not running. */
const ENGINE_SECONDS = 15;

/** A refusal from `compose up` when a host port of the service is taken by another program. */
export class PortTakenError extends RefusalError {
  public override name = "PortTakenError";
}

/** Refuses, with one line saying what to install or start, unless an engine with Compose answers. */
export const requireEngine = async (): Promise<void> => {
  const compose = await run(["docker", "compose", "version"], { seconds: ENGINE_SECONDS });
  if (compose.code !== SUCCESS) {
    throw new RefusalError(ENGINE_MISSING);
  }
  const daemon = await run(["docker", "info", "--format", "{{.ServerVersion}}"], {
    seconds: ENGINE_SECONDS,
  });
  if (daemon.code !== SUCCESS || daemon.stdout.trim() === "") {
    throw new RefusalError(ENGINE_MISSING);
  }
};

const profileArguments = (profiles: readonly string[]): string[] =>
  profiles.flatMap((profile) => ["--profile", profile]);

const base = (profiles: readonly string[]): string[] => [
  "docker",
  "compose",
  "--project-name",
  PROJECT,
  "--file",
  COMPOSE_FILE,
  ...profileArguments(profiles),
];

/** Every profile of the Compose file, so that a command can name a service of any of them. */
const allProfiles = async (): Promise<string[]> => {
  const listed = await run([...base([]), "config", "--profiles"]);
  if (listed.code !== SUCCESS) {
    throw new RefusalError(`${COMPOSE_FILE}: ${listed.stderr.trim()}`);
  }
  return listed.stdout.split("\n").filter((line) => line.trim() !== "");
};

/** The named group `port` of a match, or the empty string. */
const portIn = (pattern: Readonly<RegExp>, text: string): string => {
  const match = pattern.exec(text);
  if (match === null || typeof match.groups !== "object") {
    return "";
  }
  return match.groups["port"] ?? "";
};

const failure = (args: readonly string[], stderr: string): RefusalError => {
  const port = portIn(LOOPBACK_PORT, stderr);
  if (PORT_TAKEN.test(stderr) && port !== "") {
    return new PortTakenError(`host port ${port} is already in use by another program`);
  }
  return new RefusalError(`docker compose ${args.join(" ")} failed:\n${stderr.trim()}`);
};

/**
 * Runs `docker compose <args>` for this project and returns what it printed. Every profile is
 * enabled unless `profiles` names some, so a command must name its services; a failure is a
 * refusal carrying the engine's own message.
 */
export const compose = async (
  args: readonly string[],
  options: { readonly profiles?: readonly string[]; readonly input?: string } = {},
): Promise<string> => {
  const profiles = options.profiles ?? (await allProfiles());
  const ran = await run([...base(profiles), ...args], { input: options.input ?? "" });
  if (ran.code !== SUCCESS) {
    throw failure(args, ran.stderr);
  }
  return ran.stdout;
};

/** The host port the engine publishes for a container port of a service. */
export const hostPort = async (service: string, port: number): Promise<number> => {
  const printed = await compose(["port", service, String(port)]);
  const found = portIn(HOST_PORT, printed);
  if (found === "") {
    throw new RefusalError(`${service}: container port ${port} is not published`);
  }
  return Number(found);
};

const containerOf = async (service: string): Promise<string> => {
  const listed = await compose(["ps", "--quiet", service]);
  const [id = ""] = listed.split("\n");
  if (id.trim() === "") {
    throw new RefusalError(`${service}: no container is running`);
  }
  return id.trim();
};

/** The address of a service's container on the project's network. */
export const containerAddress = async (service: string): Promise<string> => {
  const id = await containerOf(service);
  const inspected = await run([
    "docker",
    "inspect",
    "--format",
    `{{with index .NetworkSettings.Networks "${NETWORK}"}}{{.IPAddress}}{{end}}`,
    id,
  ]);
  const address = inspected.stdout.trim();
  if (inspected.code !== SUCCESS || address === "") {
    throw new RefusalError(`${service}: the container has no address on ${NETWORK}`);
  }
  return address;
};

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

/** A field of a value that may be an object, or an empty object when it is not one or lacks it. */
const field = (value: unknown, key: string): unknown => {
  if (!isRecord(value)) {
    return {};
  }
  return value[key] ?? {};
};

/**
 * A service's image built here: Compose names it after the project and the service. A built image
 * has no digest in a registry, so the identifier of the image the running container was made from
 * stands for it; a later build gives the name a new identifier without changing the container.
 * The pins it was built from are in its Containerfile.
 */
const builtImage = async (
  service: string,
): Promise<{ readonly reference: string; readonly digest: string }> => {
  const inspected = await run([
    "docker",
    "inspect",
    "--format",
    "{{.Image}}",
    await containerOf(service),
  ]);
  const digest = inspected.stdout.trim();
  if (inspected.code !== SUCCESS || digest === "") {
    throw new RefusalError(`${service}: the container's image cannot be inspected`);
  }
  return { digest, reference: `${PROJECT}-${service}` };
};

/**
 * The image a service runs, as Compose resolves it, and the digest its reference pins; for a
 * service built from a Containerfile, the image built here.
 */
export const imageOf = async (
  service: string,
): Promise<{ readonly reference: string; readonly digest: string }> => {
  const config: unknown = JSON.parse(await compose(["config", "--format", "json"]));
  const described = field(field(config, "services"), service);
  const reference = field(described, "image");
  if (typeof reference === "string") {
    const [, digest = ""] = reference.split("@");
    return { digest, reference };
  }
  if (isRecord(described) && isRecord(described["build"])) {
    const built = await builtImage(service);
    return built;
  }
  throw new RefusalError(`${service}: no image in ${COMPOSE_FILE}`);
};

/** Whether a service of the project has a container running. */
export const isRunning = async (service: string): Promise<boolean> => {
  const listed = await compose(["ps", "--quiet", service]);
  return listed.trim() !== "";
};

/** The host ports Compose publishes for a service, with the address each binds. */
const publishedPorts = (config: unknown, service: string): { host: string; port: number }[] => {
  const ports = field(field(field(config, "services"), service), "ports");
  if (!Array.isArray(ports)) {
    return [];
  }
  return ports.map((entry: unknown) => ({
    host: String(field(entry, "host_ip")),
    port: Number(field(entry, "published")),
  }));
};

const noop = (): void => {
  // A test listener is closed at once and is never sent anything.
};

/** Whether this user can listen on the address and port, which no other program then holds. */
const isFree = (where: Readonly<{ host: string; port: number }>): boolean => {
  try {
    const listener = listen({ hostname: where.host, port: where.port, socket: { data: noop } });
    listener.stop(true);
    return true;
  } catch {
    return false;
  }
};

/** The service and the services it depends on, which `compose up` starts with it. */
const withDependencies = (config: unknown, service: string): string[] => {
  const dependsOn = field(field(field(config, "services"), service), "depends_on");
  if (!isRecord(dependsOn)) {
    return [service];
  }
  return [service, ...Object.keys(dependsOn)];
};

/**
 * Refuses, naming the port, when a host port that `compose up` of the service is to publish is
 * held by another program. Some engines publish the port anyway and leave it unreachable, saying
 * nothing, so the ports are tried here first. The services it depends on are started with it, so
 * their ports are tried too. A service that runs already holds its own ports and is not tried.
 */
export const requireFreePorts = async (service: string): Promise<void> => {
  const config: unknown = JSON.parse(await compose(["config", "--format", "json"]));
  const services = withDependencies(config, service);
  const running = await Promise.all(
    services.map(async (each) => {
      const runs = await isRunning(each);
      return runs;
    }),
  );
  const stopped = services.filter((_each, index) => running[index] !== true);
  const taken = stopped
    .flatMap((each) => publishedPorts(config, each))
    .find((where: Readonly<{ host: string; port: number }>) => !isFree(where));
  if (typeof taken === "object") {
    throw new PortTakenError(`host port ${taken.port} is already in use by another program`);
  }
};

/** The services that the given profiles enable, those without a profile among them. */
export const servicesIn = async (profiles: readonly string[]): Promise<string[]> => {
  const listed = await compose(["config", "--services"], { profiles });
  return listed.split("\n").filter((line) => line.trim() !== "");
};
