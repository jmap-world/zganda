// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * What is particular to Stalwart. Its configuration lives in its data store, not in files, so a
 * new store is started in recovery mode, where only the management listener runs, and Stalwart's
 * command-line image applies the set-up plan (servers/stalwart/plan.ndjson) to it; the server is
 * then started again without recovery. The plan also makes the accounts, so there is nothing for
 * the seed to create. Stalwart names its release in the first line it logs. The same code sets up
 * the second instance that holds the million messages: each instance has its own service, its
 * own directory under build/servers/ and a command-line service named after it.
 */

import type { Driver, ServerInfo } from "./info";
import {
  type Passwords,
  certificatePaths,
  ensureCertificate,
  readPasswords,
  writePrivate,
} from "./secrets";
import { RefusalError } from "../lib";
import { accountId } from "./jmap";
import { compose } from "./engine";
import { file } from "bun";
import { inRepository } from "./command";
import path from "node:path";
import { rm } from "node:fs/promises";

/** The directory of the plans every Stalwart instance applies, under servers/. */
const TEMPLATE_DIR = "stalwart";
const TEMPLATE_HOST = "stalwart.example.test";
const LAST = -1;
const STARTUP = /server\.startup\).*version = "(?<version>[^"]+)"/u;

/** The plan with each placeholder replaced by its value as a JSON string. */
const filled = (template: string, values: Readonly<Record<string, string>>): string => {
  let plan = template;
  for (const [name, value] of Object.entries(values)) {
    plan = plan.replaceAll(`"{{${name}}}"`, JSON.stringify(value));
  }
  return plan;
};

/** Where one instance keeps the files its start-up reads, and the services it is made of. */
interface Instance {
  /** The Compose service of the server; its command-line service is `<service>-apply`. */
  readonly service: string;
  readonly plan: string;
  /** Present only while the next start is to be in recovery mode; Compose reads it if it exists. */
  readonly recovery: string;
  /** The command-line image's sign-in; Compose reads it for the apply service. */
  readonly apply: string;
}

const instanceOf = (service: string): Instance => {
  const dir = inRepository("build", "servers", service);
  return {
    apply: path.join(dir, "apply.env"),
    plan: path.join(dir, "plan.ndjson"),
    recovery: path.join(dir, "recovery.env"),
    service,
  };
};

const prepare = async (instance: Instance, passwords: Passwords): Promise<void> => {
  const template = inRepository("servers", TEMPLATE_DIR, "plan.ndjson");
  await ensureCertificate(instance.service);
  const paths = certificatePaths(instance.service);
  const text = await file(template).text();
  const plan = filled(text.replaceAll(TEMPLATE_HOST, `${instance.service}.example.test`), {
    "admin-password": passwords.admin,
    "alice-password": passwords.alice,
    "bob-password": passwords.bob,
    certificate: await file(paths.certificate).text(),
    "private-key": await file(paths.key).text(),
  });
  if (plan.includes('"{{')) {
    throw new RefusalError(`${template}: a placeholder has no value`);
  }
  await writePrivate(instance.plan, plan);
  await writePrivate(
    instance.recovery,
    `STALWART_RECOVERY_MODE=1\nSTALWART_RECOVERY_ADMIN=admin:${passwords.admin}\n`,
  );
  await writePrivate(instance.apply, `STALWART_USER=admin\nSTALWART_PASSWORD=${passwords.admin}\n`);
};

/**
 * Applies a plan with the command-line image. The plan goes in on standard input, so the
 * container needs no mount and no access to files of this user.
 */
const apply = async (instance: Instance, plan: string): Promise<void> => {
  await compose(
    [
      "run",
      "--rm",
      "--no-TTY",
      `${instance.service}-apply`,
      "apply",
      "--no-color",
      "--quiet",
      "--auth",
      "basic",
      "--stdin",
    ],
    { input: await file(plan).text() },
  );
};

/** Starts the server again, so that it reads what a plan changed. */
const restart = async (instance: Instance): Promise<void> => {
  await compose(["up", "--wait", "--force-recreate", "--no-deps", instance.service]);
};

/**
 * Applies the plan when the server was started in recovery mode, then starts it again without.
 * Some settings exist only once the server has started normally: the default inbound throttles,
 * which would slow the checks, and the default tracer, which logs to a file in the container
 * where `compose logs` cannot see it. A second plan changes those, and a last start applies it.
 */
const afterStart = async (instance: Instance): Promise<void> => {
  if (!(await file(instance.recovery).exists())) {
    return;
  }
  await apply(instance, instance.plan);
  await rm(instance.recovery, { force: true });
  const { admin } = await readPasswords(instance.service);
  await writePrivate(
    instance.apply,
    `STALWART_USER=admin@example.test\nSTALWART_PASSWORD=${admin}\n`,
  );
  await restart(instance);
  await apply(instance, inRepository("servers", TEMPLATE_DIR, "after-start.ndjson"));
  await restart(instance);
};

const versionIn = (line: string): string => {
  const match = STARTUP.exec(line);
  if (match === null || typeof match.groups !== "object") {
    return "";
  }
  return match.groups["version"] ?? "";
};

/** The release in the last start-up line Stalwart logged. */
const release = async (instance: Instance): Promise<string> => {
  const logs = await compose(["logs", "--no-color", "--no-log-prefix", instance.service]);
  const versions = logs
    .split("\n")
    .map((line) => versionIn(line))
    .filter((found) => found !== "");
  const version = versions.at(LAST) ?? "";
  if (version === "") {
    throw new RefusalError(`${instance.service}: no start-up line with a version in its log`);
  }
  return version;
};

/** The driver of a Stalwart that runs as the given service. */
export const stalwartDriver = (service: string): Driver => {
  const instance = instanceOf(service);
  return {
    afterStart: async (): Promise<void> => {
      await afterStart(instance);
    },
    /** The plan made the accounts; each must now sign in and have a mail account. */
    createAccounts: async (info: ServerInfo): Promise<void> => {
      await accountId(info, "alice");
      await accountId(info, "bob");
    },
    prepare: async (passwords: Passwords): Promise<void> => {
      await prepare(instance, passwords);
    },
    release: async (): Promise<string> => {
      const found = await release(instance);
      return found;
    },
  };
};

export const stalwart: Driver = stalwartDriver("stalwart");
