// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * What is particular to Stalwart. Its configuration lives in its data store, not in files, so a
 * new store is started in recovery mode, where only the management listener runs, and Stalwart's
 * command-line image applies the set-up plan (servers/stalwart/plan.ndjson) to it; the server is
 * then started again without recovery. The plan also makes the accounts, so there is nothing for
 * the seed to create. Stalwart names its release in the first line it logs.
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

const SERVICE = "stalwart";
const DIR = inRepository("build", "servers", SERVICE);
const TEMPLATE = inRepository("servers", SERVICE, "plan.ndjson");
const PLAN = path.join(DIR, "plan.ndjson");
/** Present only while the next start is to be in recovery mode; Compose reads it if it exists. */
const RECOVERY = path.join(DIR, "recovery.env");
/** The command-line image's sign-in; Compose reads it for the `stalwart-apply` service. */
const APPLY = path.join(DIR, "apply.env");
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

const prepare = async (passwords: Passwords): Promise<void> => {
  await ensureCertificate(SERVICE);
  const paths = certificatePaths(SERVICE);
  const plan = filled(await file(TEMPLATE).text(), {
    "admin-password": passwords.admin,
    "alice-password": passwords.alice,
    "bob-password": passwords.bob,
    certificate: await file(paths.certificate).text(),
    "private-key": await file(paths.key).text(),
  });
  if (plan.includes('"{{')) {
    throw new RefusalError(`${TEMPLATE}: a placeholder has no value`);
  }
  await writePrivate(PLAN, plan);
  await writePrivate(
    RECOVERY,
    `STALWART_RECOVERY_MODE=1\nSTALWART_RECOVERY_ADMIN=admin:${passwords.admin}\n`,
  );
  await writePrivate(APPLY, `STALWART_USER=admin\nSTALWART_PASSWORD=${passwords.admin}\n`);
};

/**
 * Applies a plan with the command-line image. The plan goes in on standard input, so the
 * container needs no mount and no access to files of this user.
 */
const apply = async (plan: string): Promise<void> => {
  await compose(
    [
      "run",
      "--rm",
      "--no-TTY",
      "stalwart-apply",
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
const restart = async (): Promise<void> => {
  await compose(["up", "--wait", "--force-recreate", "--no-deps", SERVICE]);
};

/**
 * Applies the plan when the server was started in recovery mode, then starts it again without.
 * Some settings exist only once the server has started normally: the default inbound throttles,
 * which would slow the checks, and the default tracer, which logs to a file in the container
 * where `compose logs` cannot see it. A second plan changes those, and a last start applies it.
 */
const afterStart = async (): Promise<void> => {
  if (!(await file(RECOVERY).exists())) {
    return;
  }
  await apply(PLAN);
  await rm(RECOVERY, { force: true });
  const { admin } = await readPasswords(SERVICE);
  await writePrivate(APPLY, `STALWART_USER=admin@example.test\nSTALWART_PASSWORD=${admin}\n`);
  await restart();
  await apply(inRepository("servers", SERVICE, "after-start.ndjson"));
  await restart();
};

const versionIn = (line: string): string => {
  const match = STARTUP.exec(line);
  if (match === null || typeof match.groups !== "object") {
    return "";
  }
  return match.groups["version"] ?? "";
};

/** The release in the last start-up line Stalwart logged. */
const release = async (): Promise<string> => {
  const logs = await compose(["logs", "--no-color", "--no-log-prefix", SERVICE]);
  const versions = logs
    .split("\n")
    .map((line) => versionIn(line))
    .filter((found) => found !== "");
  const version = versions.at(LAST) ?? "";
  if (version === "") {
    throw new RefusalError(`${SERVICE}: no start-up line with a version in its log`);
  }
  return version;
};

export const stalwart: Driver = {
  afterStart,
  /** The plan made the accounts; each must now sign in and have a mail account. */
  createAccounts: async (info: ServerInfo): Promise<void> => {
    await accountId(info, "alice");
    await accountId(info, "bob");
  },
  prepare,
  release,
};
