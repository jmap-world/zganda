// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The seed's record of a server, build/servers/<name>.json: where each protocol listens on the
 * host, who may sign in, and what the accounts hold. The seed writes it last, so a file that
 * exists names a server that was seeded. `down` keeps it with the server's volume, so the next
 * start reuses its passwords and a check tells whether the server still holds its seed; `reset`
 * removes it with the volume. Live tests of the client read it.
 */

import { type Passwords, writePrivate } from "./secrets";
import { RefusalError } from "../lib";
import type { Security } from "./table";
import { file } from "bun";
import { inRepository } from "./command";
import path from "node:path";
import { rm } from "node:fs/promises";

export type Person = "alice" | "bob";

/** The version of the record's layout; a reader refuses any other. */
export const FORMAT = 1;

export interface AccountInfo {
  readonly login: string;
  readonly password: string;
  readonly address: string;
  readonly jmapAccountId?: string;
}

export interface EndpointInfo {
  readonly host: "127.0.0.1";
  readonly port: number;
  readonly containerPort: number;
  readonly security: Security;
  readonly path?: string;
}

export interface ServerInfo {
  readonly format: typeof FORMAT;
  /** The server table's name. */
  readonly name: string;
  /** As the server reports it; the table's `release_from` says how. */
  readonly release: string;
  readonly image: { readonly reference: string; readonly digest: string };
  /** The container's own address on the project's network. */
  readonly address: string;
  /** The path of the certificate authority's PEM file, relative to the repository. */
  readonly ca: string;
  readonly endpoints: Readonly<Record<string, EndpointInfo>>;
  readonly accounts: Readonly<Record<Person, AccountInfo>>;
  /** What alice's account holds after the seed; bob's holds the same kinds of content. */
  readonly seeded: {
    readonly messages: number;
    readonly inbox: number;
    readonly calendarObjects: number;
    readonly cards: number;
    readonly script: string;
  };
}

/** What differs by server: how its files are made, how it is set up, and how it says its release. */
export interface Driver {
  /** Writes what the server needs under build/servers/<name>/, before a start on a new volume. */
  readonly prepare: (passwords: Passwords) => Promise<void>;
  /** Runs once the container is up, before anything signs in. */
  readonly afterStart: (info: ServerInfo) => Promise<void>;
  /** Makes alice and bob exist, where the server does not make them itself. */
  readonly createAccounts: (info: ServerInfo) => Promise<void>;
  /** The release, as the server reports it. */
  readonly release: (info: ServerInfo) => Promise<string>;
}

const INFO_DIR = inRepository("build", "servers");
const INDENT = 2;

export const infoPath = (name: string): string => path.join(INFO_DIR, `${name}.json`);

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const hasText = (record: Readonly<Record<string, unknown>>, keys: readonly string[]): boolean =>
  keys.every((key) => typeof record[key] === "string");

const isAccount = (value: unknown): boolean =>
  isRecord(value) && hasText(value, ["login", "password", "address"]);

const isEndpoint = (value: unknown): boolean =>
  isRecord(value) &&
  value["host"] === "127.0.0.1" &&
  typeof value["port"] === "number" &&
  typeof value["containerPort"] === "number" &&
  typeof value["security"] === "string";

/** Whether a parsed file has every field of a seed record that its readers rely on. */
const isServerInfo = (value: unknown): value is ServerInfo => {
  if (!isRecord(value) || value["format"] !== FORMAT) {
    return false;
  }
  const { accounts, endpoints, image, seeded } = value;
  return (
    hasText(value, ["name", "release", "address", "ca"]) &&
    isRecord(image) &&
    isRecord(seeded) &&
    isRecord(endpoints) &&
    Object.values(endpoints).every((endpoint) => isEndpoint(endpoint)) &&
    isRecord(accounts) &&
    isAccount(accounts["alice"]) &&
    isAccount(accounts["bob"])
  );
};

/** The seed's record of the server, or undefined when the server has not been seeded. */
export const readInfo = async (name: string): Promise<ServerInfo | undefined> => {
  const stored = file(infoPath(name));
  const records = new Map<string, ServerInfo>();
  if (await stored.exists()) {
    const parsed: unknown = await stored.json();
    if (!isServerInfo(parsed) || parsed.name !== name) {
      throw new RefusalError(
        `${infoPath(name)}: not a seed record of ${name}; run \`just servers-reset ${name}\``,
      );
    }
    records.set(name, parsed);
  }
  return records.get(name);
};

export const writeInfo = async (info: ServerInfo): Promise<void> => {
  await writePrivate(
    infoPath(info.name),
    `${JSON.stringify(info, (_key, value: unknown) => value, INDENT)}\n`,
  );
};

export const removeInfo = async (name: string): Promise<void> => {
  await rm(infoPath(name), { force: true });
};

/** The endpoint of a protocol on the host; a server without one is a refusal. */
export const endpointOf = (info: ServerInfo, key: string): EndpointInfo => {
  const endpoint = info.endpoints[key];
  if (typeof endpoint !== "object") {
    throw new RefusalError(`${info.name}: no endpoint ${key}`);
  }
  return endpoint;
};
