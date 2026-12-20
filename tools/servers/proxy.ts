// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * The breaks shown on Stalwart through Toxiproxy: every break point of a JMAP call over plain
 * HTTP, the plain-text points of IMAP and of submission before STARTTLS, and cuts by byte count
 * across the encrypted part of a submission. Each exchange first runs whole through the proxy,
 * which gives the lengths of the server's answers as they cross it; the client's bytes are known,
 * since the script writes them. Whether a request took effect is asked of the server directly.
 */

import { PROXY_SERVICE, resetProxy, version } from "./toxiproxy";
import { RefusalError, inOrder, say } from "../lib";
import { compose, requireFreePorts } from "./engine";
import type { BreakResult } from "./breaks";
import { imapResults } from "./break-imap";
import { jmapResults } from "./break-jmap";
import { readInfo } from "./info";
import { submissionResults } from "./break-submission";

export { addToxic, createProxy, deleteProxy, resetProxy, setEnabled, version } from "./toxiproxy";
export type { BreakResult } from "./breaks";

/** Starts the proxy where it is not running, and clears whatever an earlier run left set. */
const proxyReady = async (): Promise<void> => {
  await requireFreePorts(PROXY_SERVICE);
  await compose(["up", "--wait", PROXY_SERVICE]);
  await version();
  await resetProxy();
};

/**
 * Shows every break on Stalwart, which must be up and seeded, and should be freshly reset. The
 * proxy is started here when it is not running, since it holds nothing to seed.
 */
export const showBreaks = async (): Promise<BreakResult[]> => {
  const info = await readInfo("stalwart");
  if (typeof info !== "object") {
    throw new RefusalError("stalwart: not seeded; run `just servers-reset stalwart`");
  }
  await proxyReady();
  const jmap = await jmapResults(info);
  const imap = await imapResults(info);
  const submission = await submissionResults(info);
  return [...jmap, ...imap, ...submission];
};

const verdict = (ok: boolean): string => {
  if (ok) {
    return "ok";
  }
  return "UNEXPECTED";
};

const lineOf = (result: BreakResult): string => {
  const head = `${verdict(result.ok)} ${result.exchange}: ${result.point} [${result.fault}]`;
  if (result.acted === "") {
    return `${head}: ${result.seen}`;
  }
  return `${head}: ${result.seen}; ${result.acted}`;
};

/** Prints a line per break, and returns whether every break behaved as expected. */
export const faults = async (): Promise<boolean> => {
  const results = await showBreaks();
  await inOrder(results, async (result: BreakResult) => {
    await say(lineOf(result));
  });
  return results.every((result) => result.ok);
};
