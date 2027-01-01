// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */

/*
 * Fails unless the mise version (MISE_VERSION) the workflows write is the same in all of them,
 * and the .NET SDK that oracle/global.json pins is the one mise.toml installs.
 */

import * as lib from "./lib";
import { TOML, file, stderr, write } from "bun";
import { child, hasKey, isRecord, objectsIn, readWorkflows, text } from "./workflows";
import process from "node:process";

const NONE = 0;
const GLOBAL_JSON = "oracle/global.json";

/** The value of each `MISE_VERSION` a workflow writes, at any level. */
const miseVersionsOf = (document: unknown): string[] =>
  objectsIn(document).flatMap((block) => {
    if (!hasKey(block, "MISE_VERSION")) {
      return [];
    }
    return [text(child(block, "MISE_VERSION", ""))];
  });

/** A version a workflow writes, with the path of the workflow. */
type Found = readonly [name: string, version: string];

/** The MISE_VERSION every workflow writes, as pairs; none at all is a refusal, never a pass. */
const gather = (workflows: readonly (readonly [string, unknown])[]): Found[] => {
  const found = workflows.flatMap(([name, document]): Found[] =>
    miseVersionsOf(document).map((version): Found => [name, version]),
  );
  if (found.length === NONE) {
    throw new lib.RefusalError(".github/workflows: no workflow writes MISE_VERSION");
  }
  return found;
};

/** The workflows whose MISE_VERSION differs from the first workflow's. */
const miseFindingsOf = (workflows: readonly (readonly [string, unknown])[]): string[] => {
  const mise = gather(workflows);
  const [firstName = "", firstVersion = ""] = mise.flat();
  return mise
    .filter(([, version]) => version !== firstVersion)
    .map(([name, version]) =>
      lib.fileFinding(name, `MISE_VERSION ${version}, but ${firstName} has ${firstVersion}`),
    );
};

/** The version of a tool in mise.toml's `[tools]`, written as a string or as a table. */
const toolVersion = (toml: unknown, tool: string): string => {
  const entry = child(child(toml, "tools", {}), tool, "");
  if (isRecord(entry)) {
    return text(child(entry, "version", ""));
  }
  return text(entry);
};

/** A finding when oracle/global.json pins another SDK than mise.toml installs. */
const sdkFindings = async (toml: unknown): Promise<string[]> => {
  const pinned = toolVersion(toml, "dotnet");
  if (pinned === "") {
    throw new lib.RefusalError("mise.toml: there is no dotnet in [tools]");
  }
  if (!(await file(GLOBAL_JSON).exists())) {
    throw new lib.RefusalError(`${GLOBAL_JSON}: there is no such file`);
  }
  const json: unknown = JSON.parse(await file(GLOBAL_JSON).text());
  const sdk = text(child(child(json, "sdk", {}), "version", ""));
  if (sdk === pinned) {
    return [];
  }
  return [
    lib.fileFinding(GLOBAL_JSON, `the SDK ${sdk || "(none)"}, but mise.toml pins dotnet ${pinned}`),
  ];
};

const check = async (): Promise<string[]> => {
  const toml: unknown = TOML.parse(await file("mise.toml").text());
  const workflows = [...(await readWorkflows())];
  return [...miseFindingsOf(workflows), ...(await sdkFindings(toml))];
};

await lib.runMain(async () => {
  const lines = await check();
  if (lines.length > NONE) {
    await write(stderr, `${lines.join("\n")}\n`);
    process.exitCode = 1;
  }
});
