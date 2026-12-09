// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Every call to the container engine. Each command names the Compose project and file, so that
 * nothing outside this project's containers, networks and volumes is ever touched, and host ports
 * are asked of the engine rather than written a second time outside servers/compose.yaml.
 */

import { RefusalError } from "../lib";
import { listen } from "bun";
import path from "node:path";
import { run } from "./command";

export const PROJECT = "zganda-servers";

const REPOSITORY = path.resolve(import.meta.dir, "..", "..");
const COMPOSE_FILE = path.join(REPOSITORY, "servers", "compose.yaml");
const NETWORK = `${PROJECT}_default`;
const ENGINE_MISSING =
  "no container engine with Compose answers: install or start one, such as OrbStack on macOS";
const PORT_TAKEN = /address already in use|port is already allocated|ports are not available/u;
const LOOPBACK_PORT = /127\.0\.0\.1:(?<port>\d+)/u;
const HOST_PORT = /:(?<port>\d+)\s*$/u;
const SUCCESS = 0;

/** A refusal from `compose up` when a host port of the service is taken by another program. */
export class PortTakenError extends RefusalError {
  public override name = "PortTakenError";
}

/** Refuses, with one line saying what to install or start, unless an engine with Compose answers. */
export const requireEngine = async (): Promise<void> => {
  const compose = await run(["docker", "compose", "version"]);
  if (compose.code !== SUCCESS) {
    throw new RefusalError(ENGINE_MISSING);
  }
  const daemon = await run(["docker", "info", "--format", "{{.ServerVersion}}"]);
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

/** The image a service runs, as Compose resolves it, and the digest its reference pins. */
export const imageOf = async (
  service: string,
): Promise<{ readonly reference: string; readonly digest: string }> => {
  const config: unknown = JSON.parse(await compose(["config", "--format", "json"]));
  const reference = field(field(field(config, "services"), service), "image");
  if (typeof reference !== "string") {
    throw new RefusalError(`${service}: no image in ${COMPOSE_FILE}`);
  }
  const [, digest = ""] = reference.split("@");
  return { digest, reference };
};

/** Whether a service of the project has a container running. */
const isRunning = async (service: string): Promise<boolean> => {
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

/**
 * Refuses, naming the port, when a host port the service is to publish is held by another
 * program. Some engines publish the port anyway and leave it unreachable, saying nothing, so the
 * ports are tried here before `compose up`. A service that runs already holds its own ports and
 * is not tried.
 */
export const requireFreePorts = async (service: string): Promise<void> => {
  if (await isRunning(service)) {
    return;
  }
  const config: unknown = JSON.parse(await compose(["config", "--format", "json"]));
  const taken = publishedPorts(config, service).find(
    (where: Readonly<{ host: string; port: number }>) => !isFree(where),
  );
  if (typeof taken === "object") {
    throw new PortTakenError(`host port ${taken.port} is already in use by another program`);
  }
};
