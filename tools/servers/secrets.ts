// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The test certificate authority, one server certificate per service, and the passwords of each
 * server's accounts. All of it is generated under build/servers/, which git ignores, and is worth
 * nothing outside the test servers: nothing else trusts the authority, and every reset makes the
 * passwords anew.
 */

import { chmod, mkdir, rm, writeFile } from "node:fs/promises";
import { inRepository, run } from "./command";
import { Buffer } from "node:buffer";
import { RefusalError } from "../lib";
import { file } from "bun";
import { getRandomValues } from "node:crypto";
import path from "node:path";

export const SERVERS_DIR = inRepository("build", "servers");
export const TLS_DIR = path.join(SERVERS_DIR, "tls");
export const CA_FILE = path.join(TLS_DIR, "ca.crt");

export type Account = "alice" | "bob" | "admin";
export type Passwords = Readonly<Record<Account, string>>;

const CA_KEY = path.join(TLS_DIR, "ca.key");
const DAYS = "3650";
const CURVE = "ec_paramgen_curve:P-256";
const PASSWORD_BYTES = 18;
const SUCCESS = 0;
const FIRST = 0;
const INDENT = 2;
const PRIVATE = 0o600;
const SHARED = 0o644;
const PRIVATE_DIRECTORY = 0o700;
const ACCOUNTS: readonly Account[] = ["alice", "bob", "admin"];

const openssl = async (args: readonly string[]): Promise<void> => {
  const ran = await run(["openssl", ...args]);
  if (ran.code !== SUCCESS) {
    throw new RefusalError(`openssl ${args[FIRST] ?? ""} failed:\n${ran.stderr.trim()}`);
  }
};

/**
 * Refuses, with one line, when the first `openssl` on the path is LibreSSL, which macOS ships:
 * it lacks options the certificate commands below use, and answers them with a usage dump.
 */
const requireOpenssl = async (): Promise<void> => {
  const ran = await run(["openssl", "version"]);
  if (ran.code !== SUCCESS || ran.stdout.startsWith("LibreSSL")) {
    throw new RefusalError(
      "openssl: LibreSSL is first on the path; put Homebrew's OpenSSL (`brew install openssl`) before it",
    );
  }
};

/**
 * Makes a directory under build/servers/ that only this user enters. The files in it that a
 * container mounts are readable by any user, since the container may run as another one, and this
 * directory is what keeps them from other users of the host.
 */
const privateDirectory = async (directory: string): Promise<void> => {
  await mkdir(directory, { recursive: true });
  await chmod(SERVERS_DIR, PRIVATE_DIRECTORY);
  await chmod(directory, PRIVATE_DIRECTORY);
};

const makeAuthority = async (): Promise<void> => {
  await rm(TLS_DIR, { force: true, recursive: true });
  await privateDirectory(TLS_DIR);
  await openssl([
    "req",
    "-x509",
    "-newkey",
    "ec",
    "-pkeyopt",
    CURVE,
    "-noenc",
    "-keyout",
    CA_KEY,
    "-out",
    CA_FILE,
    "-days",
    DAYS,
    "-subj",
    "/CN=zganda test servers authority",
    "-addext",
    "basicConstraints=critical,CA:TRUE",
    "-addext",
    "keyUsage=critical,keyCertSign,cRLSign",
  ]);
};

/**
 * Makes the authority when it is missing, or anew when `fresh` is set. A new authority removes
 * every server certificate, since each was signed by the old one.
 */
export const ensureAuthority = async (fresh: boolean): Promise<void> => {
  await requireOpenssl();
  const present = (await file(CA_FILE).exists()) && (await file(CA_KEY).exists());
  if (fresh || !present) {
    await makeAuthority();
  }
  await privateDirectory(TLS_DIR);
};

/** Where a service's certificate and private key are, in PEM. */
export const certificatePaths = (
  service: string,
): { readonly certificate: string; readonly key: string } => ({
  certificate: path.join(TLS_DIR, `${service}.crt`),
  key: path.join(TLS_DIR, `${service}.key`),
});

/**
 * Makes the service's certificate, signed by the authority, unless it is there. Its names are
 * those a client uses to reach the service: from the host by `localhost` or `127.0.0.1`, and from
 * another container by the service's host name.
 */
export const ensureCertificate = async (service: string): Promise<void> => {
  const paths = certificatePaths(service);
  if ((await file(paths.certificate).exists()) && (await file(paths.key).exists())) {
    await chmod(paths.key, SHARED);
    return;
  }
  await openssl([
    "req",
    "-x509",
    "-newkey",
    "ec",
    "-pkeyopt",
    CURVE,
    "-noenc",
    "-keyout",
    paths.key,
    "-out",
    paths.certificate,
    "-CA",
    CA_FILE,
    "-CAkey",
    CA_KEY,
    "-days",
    DAYS,
    "-subj",
    `/CN=${service}.example.test`,
    "-addext",
    `subjectAltName=DNS:localhost,IP:127.0.0.1,DNS:${service}.example.test`,
    "-addext",
    "basicConstraints=critical,CA:FALSE",
    "-addext",
    "extendedKeyUsage=serverAuth",
  ]);
  await chmod(paths.key, SHARED);
};

/**
 * Lets any user read a file that a container mounts. OpenSSL writes a key readable by its owner
 * alone, and a container that runs as another user cannot read it on a Linux engine, which
 * mounts the host's file with its host owner and mode.
 */
export const makeMountable = async (where: string): Promise<void> => {
  await chmod(where, SHARED);
};

/**
 * Writes a file that holds a secret so that only this user can read it. Bun's `write` does not
 * apply a mode, and a mode given at creation leaves an existing file as it was, so the file's
 * mode is set again after the write.
 */
export const writePrivate = async (where: string, text: string): Promise<void> => {
  await privateDirectory(path.dirname(where));
  await writeFile(where, text, { mode: PRIVATE });
  await chmod(where, PRIVATE);
};

/**
 * Writes a file that a container mounts, readable by any user for the reason `makeMountable`
 * gives. Its directory keeps other users of the host out.
 */
export const writeMounted = async (where: string, text: string): Promise<void> => {
  await privateDirectory(path.dirname(where));
  await writeFile(where, text, { mode: SHARED });
  await chmod(where, SHARED);
};

const passwordsFile = (server: string): string => path.join(SERVERS_DIR, server, "passwords.json");

/** 24 characters of base64url, from 18 random bytes. */
const newPassword = (): string =>
  Buffer.from(getRandomValues(new Uint8Array(PASSWORD_BYTES))).toString("base64url");

/** Makes new passwords for the server's accounts, and keeps them where only this user reads. */
export const newPasswords = async (server: string): Promise<Passwords> => {
  const fresh: Passwords = { admin: newPassword(), alice: newPassword(), bob: newPassword() };
  await writePrivate(passwordsFile(server), `${JSON.stringify(fresh, [...ACCOUNTS], INDENT)}\n`);
  return fresh;
};

/** The server's passwords, as `newPasswords` last made them. */
export const readPasswords = async (server: string): Promise<Passwords> => {
  const stored = file(passwordsFile(server));
  if (!(await stored.exists())) {
    throw new RefusalError(`${server}: no passwords; run \`just servers-reset ${server}\``);
  }
  const parsed: unknown = await stored.json();
  if (typeof parsed !== "object" || parsed === null) {
    throw new RefusalError(`${passwordsFile(server)}: not a JSON object`);
  }
  const found = Object.fromEntries(
    ACCOUNTS.map((account) => [account, Reflect.get(parsed, account)]),
  );
  if (!ACCOUNTS.every((account) => typeof found[account] === "string")) {
    throw new RefusalError(`${passwordsFile(server)}: a password is missing`);
  }
  return {
    admin: String(found["admin"]),
    alice: String(found["alice"]),
    bob: String(found["bob"]),
  };
};
