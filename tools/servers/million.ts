// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * The million-message Stalwart: its record is build/servers/stalwart-million.json, which exists
 * only once the large server has been loaded. The live tier counts what it holds and skips it
 * when nothing is loaded, since loading takes far longer than the rest of the tier.
 */

import { countEmails } from "./jmap";
import { readInfo } from "./info";

export const MILLION = "stalwart-million";

/** What the loaded server holds in alice's account, or "absent" when it was never loaded. */
export const checkMillion = async (): Promise<"absent" | number> => {
  const info = await readInfo(MILLION);
  if (typeof info !== "object") {
    return "absent";
  }
  const total = await countEmails(info, "alice");
  return total;
};
