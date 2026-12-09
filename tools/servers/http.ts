// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * HTTP to a test server, for JMAP and DAV: the base address of an endpoint as the host reaches
 * it, and requests signed in as an account, trusting the test authority alone. A server may name
 * itself by a host name the host cannot resolve in the addresses it gives out, so an address the
 * server returns is kept only for its path and moved onto the endpoint's own base.
 */

import type { Person, ServerInfo } from "./info";
import { fetch, file } from "bun";
import { Buffer } from "node:buffer";
import { RefusalError } from "../lib";
import { URL } from "node:url";
import { messageOf } from "./sockets";

/** The scheme, host and port of an endpoint, as the host reaches it. */
export const baseOf = (info: ServerInfo, key: string): string => {
  const endpoint = info.endpoints[key];
  if (typeof endpoint !== "object") {
    throw new RefusalError(`${info.name}: no endpoint ${key}`);
  }
  if (endpoint.security === "tls") {
    return `https://${endpoint.host}:${endpoint.port}`;
  }
  return `http://${endpoint.host}:${endpoint.port}`;
};

/** The entry point of an endpoint: its base and its path. */
export const entryOf = (info: ServerInfo, key: string): string => {
  const { [key]: endpoint = { path: "/" } } = info.endpoints;
  return `${baseOf(info, key)}${endpoint.path ?? "/"}`;
};

/** An address the server gave out, moved onto the endpoint's base. */
export const onBase = (info: ServerInfo, key: string, address: string): string => {
  const given = new URL(address, baseOf(info, key));
  return `${baseOf(info, key)}${given.pathname}${given.search}`;
};

const START = 0;
/** How much of a refused answer's body a refusal quotes. */
const REQUEST_MILLISECONDS = 30_000;
const SHOWN = 300;

const basic = (info: ServerInfo, account: Person): string => {
  const { login, password } = info.accounts[account];
  return `Basic ${Buffer.from(`${login}:${password}`).toString("base64")}`;
};

export interface Request {
  readonly method: string;
  readonly url: string;
  readonly body?: string | ArrayLike<number>;
  readonly headers?: Readonly<Record<string, string>>;
}

/** The request's body as fetch takes it; a request without one sends none. */
const bodyOf = (request: Request): { readonly body?: string | Uint8Array } => {
  const { body } = request;
  if (typeof body === "string") {
    return { body };
  }
  if (typeof body === "object") {
    return { body: Uint8Array.from(body) };
  }
  return {};
};

/** Sends a request as the account and returns the answer, whatever its status. */
export const send = async (
  info: ServerInfo,
  account: Person,
  request: Request,
): Promise<Response> => {
  const ca = await file(info.ca).text();
  const headers = Object.fromEntries([
    ["Authorization", basic(info, account)],
    ...Object.entries(request.headers ?? {}),
  ]);
  const init = {
    headers,
    method: request.method,
    signal: globalThis.AbortSignal.timeout(REQUEST_MILLISECONDS),
    tls: { ca },
  };
  try {
    const answer = await fetch(request.url, Object.assign(init, bodyOf(request)));
    return answer;
  } catch (error) {
    // A refused connection, a failed handshake or the bound passing: one line, not a crash.
    throw new RefusalError(`${request.method} ${request.url}: ${messageOf(error)}`);
  }
};

/** Sends a request as the account; any status outside 2xx is a refusal naming the request. */
export const sendOk = async (
  info: ServerInfo,
  account: Person,
  request: Request,
): Promise<Response> => {
  const answer = await send(info, account, request);
  if (!answer.ok) {
    const body = await answer.text();
    throw new RefusalError(
      `${info.name}: ${request.method} ${request.url} as ${account}: HTTP ${answer.status} ${body.slice(START, SHOWN)}`,
    );
  }
  return answer;
};
