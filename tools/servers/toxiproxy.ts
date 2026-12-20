// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Toxiproxy, through the six calls of its HTTP interface that the breaks need. Each break gets a
 * proxy of its own: the proxy is made, its faults are set before the first connection, and it is
 * deleted afterwards, since a fault added to a connection in use has crashed the daemon. The
 * client reaches a proxy at the proxy container's own address, where a reset and a refusal stay
 * what they are; the published port of the API is used only to drive it.
 */

import type { Fault, Toxic } from "./breaks";
import { RefusalError, inOrder } from "../lib";
import { child, text } from "../workflows";
import { containerAddress, hostPort } from "./engine";
import { fetch } from "bun";
import { messageOf } from "./sockets";

/** The proxy's Compose service, and the profile that starts it. */
export const PROXY_SERVICE = "proxy";
export const PROXY_PROFILE = "proxy";

const API_PORT = 8474;
const REQUEST_MILLISECONDS = 10_000;
const NOT_FOUND = 404;
const LISTEN_PORT = /:(?<port>\d+)$/u;

/** Where the proxy listens on its container's own address. */
export interface ProxyAddress {
  readonly host: string;
  readonly port: number;
}

/** What fetch is given for a call: the method, a bound, and a JSON body where there is one. */
const initOf = (method: string, body: string): RequestInit => {
  const init: RequestInit = {
    method,
    signal: globalThis.AbortSignal.timeout(REQUEST_MILLISECONDS),
  };
  if (body !== "") {
    Object.assign(init, { body, headers: { "Content-Type": "application/json" } });
  }
  return init;
};

/** Calls the API and returns the answer's text; a failure to reach it is a refusal. */
const answerOf = async (
  method: string,
  path: string,
  body: string,
): Promise<{ readonly status: number; readonly ok: boolean; readonly raw: string }> => {
  const port = await hostPort(PROXY_SERVICE, API_PORT);
  try {
    const answer = await fetch(`http://127.0.0.1:${port}${path}`, initOf(method, body));
    return { ok: answer.ok, raw: await answer.text(), status: answer.status };
  } catch (error) {
    throw new RefusalError(`proxy: ${method} ${path}: ${messageOf(error)}`);
  }
};

/**
 * Calls the API with a body, or none when `body` is empty, and returns the parsed answer; a
 * status outside 2xx is a refusal.
 */
const api = async (method: string, path: string, body = ""): Promise<unknown> => {
  const answer = await answerOf(method, path, body);
  if (!answer.ok) {
    throw new RefusalError(`proxy: ${method} ${path}: HTTP ${answer.status} ${answer.raw.trim()}`);
  }
  if (answer.raw.trim() === "") {
    return {};
  }
  try {
    const parsed: unknown = JSON.parse(answer.raw);
    return parsed;
  } catch {
    throw new RefusalError(`proxy: ${method} ${path}: not JSON: ${answer.raw.trim()}`);
  }
};

const proxyPath = (name: string): string => `/proxies/${encodeURIComponent(name)}`;

/** `GET /version`: the release the daemon reports. */
export const version = async (): Promise<string> => {
  const answer = await api("GET", "/version");
  const named = text(child(answer, "version", ""));
  if (named !== "") {
    return named;
  }
  throw new RefusalError("proxy: GET /version gave no version");
};

/** `POST /reset`: every proxy enabled again and every toxic removed. */
export const resetProxy = async (): Promise<void> => {
  await api("POST", "/reset");
};

/** The port at the end of a listen address such as `[::]:41235`, or the empty string. */
const portOf = (listen: string): string => {
  const match = LISTEN_PORT.exec(listen);
  if (match === null || typeof match.groups !== "object") {
    return "";
  }
  return match.groups["port"] ?? "";
};

/**
 * `POST /proxies`: a proxy to `upstream`, on a port the daemon picks, which it returns. The
 * address is the container's own, since only the API port is published.
 */
export const createProxy = async (name: string, upstream: string): Promise<ProxyAddress> => {
  const answer = await api(
    "POST",
    "/proxies",
    JSON.stringify({
      enabled: true,
      listen: "0.0.0.0:0",
      name,
      upstream,
    }),
  );
  const listen = text(child(answer, "listen", ""));
  const port = portOf(listen);
  if (port === "") {
    throw new RefusalError(`proxy: ${name} listens on no port it names: ${listen}`);
  }
  return { host: await containerAddress(PROXY_SERVICE), port: Number(port) };
};

/** `POST /proxies/{name}/toxics`: one toxic, after those already set on its stream. */
export const addToxic = async (name: string, toxic: Toxic): Promise<void> => {
  await api(
    "POST",
    `${proxyPath(name)}/toxics`,
    JSON.stringify({
      attributes: toxic.attributes,
      stream: toxic.stream,
      toxicity: 1,
      type: toxic.type,
    }),
  );
};

/** `POST /proxies/{name}`: the proxy taken down, so that it refuses connections, or up again. */
export const setEnabled = async (name: string, enabled: boolean): Promise<void> => {
  await api("POST", proxyPath(name), JSON.stringify({ enabled }));
};

/** `DELETE /proxies/{name}`: the proxy and every connection it carries; an absent one is fine. */
export const deleteProxy = async (name: string): Promise<void> => {
  try {
    await api("DELETE", proxyPath(name));
  } catch (error) {
    if (!(error instanceof RefusalError) || !error.message.includes(`HTTP ${NOT_FOUND}`)) {
      throw error;
    }
  }
};

/** Makes the proxy, sets its fault before any connection, and runs `use` against it. */
const setUp = async <Value>(
  proxy: Readonly<{ name: string; upstream: string; fault: Fault }>,
  use: (address: ProxyAddress) => Promise<Value>,
): Promise<Value> => {
  const address = await createProxy(proxy.name, proxy.upstream);
  // The order of toxics on a stream matters, so they are added one after another.
  await inOrder(proxy.fault.toxics, async (toxic: Toxic) => {
    await addToxic(proxy.name, toxic);
  });
  if (!proxy.fault.enabled) {
    await setEnabled(proxy.name, false);
  }
  const value = await use(address);
  return value;
};

/**
 * Deletes the proxy after `failure`, and throws `failure`. When the deletion fails too, one error
 * names both failures, so neither hides the other; it is a refusal when both were refusals.
 */
const deleteAfter = async (name: string, failure: unknown): Promise<never> => {
  try {
    await deleteProxy(name);
  } catch (error) {
    const both = `${messageOf(failure)}; deleting the proxy ${name} then failed too: ${messageOf(error)}`;
    if (failure instanceof RefusalError && error instanceof RefusalError) {
      throw new RefusalError(both, { cause: error });
    }
    throw new Error(both, { cause: error });
  }
  throw failure;
};

/**
 * Makes a proxy for one break, sets its fault, runs `use` against it and deletes it, whatever
 * `use` did. A proxy left by a run that stopped part-way is deleted first.
 */
export const withProxy = async <Value>(
  proxy: Readonly<{ name: string; upstream: string; fault: Fault }>,
  use: (address: ProxyAddress) => Promise<Value>,
): Promise<Value> => {
  await deleteProxy(proxy.name);
  const value = await setUp(proxy, use).catch(async (error: unknown) => {
    const never = await deleteAfter(proxy.name, error);
    return never;
  });
  await deleteProxy(proxy.name);
  return value;
};
