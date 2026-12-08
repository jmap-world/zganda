// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Fails unless the Qt version each workflow installs equals ZGANDA_QT_VERSION in mise.toml, and
 * the mise version (MISE_VERSION) the workflows write is the same in all of them.
 */

import * as lib from "./lib";
import { TOML, file, stderr, write } from "bun";
import { child, hasKey, objectsIn, readWorkflows, text } from "./workflows";
import process from "node:process";

const NONE = 0;
const QT_ACTION = "jurplel/install-qt-action@";

/** The Qt version of each step that uses the Qt action, as the text the workflow writes. */
const qtVersionsOf = (document: unknown): string[] =>
  objectsIn(document).flatMap((step) => {
    if (!text(child(step, "uses", "")).startsWith(QT_ACTION)) {
      return [];
    }
    return [text(child(child(step, "with", {}), "version", ""))];
  });

/** The value of each `MISE_VERSION` a workflow writes, at any level. */
const miseVersionsOf = (document: unknown): string[] =>
  objectsIn(document).flatMap((block) => {
    if (!hasKey(block, "MISE_VERSION")) {
      return [];
    }
    return [text(child(block, "MISE_VERSION", ""))];
  });

const check = async (): Promise<string[]> => {
  const toml: unknown = TOML.parse(await file("mise.toml").text());
  const qt = text(child(child(toml, "env", {}), "ZGANDA_QT_VERSION", ""));
  const workflows = await readWorkflows();
  const names = [...workflows.keys()];
  const qtFindings = names.flatMap((name) =>
    qtVersionsOf(workflows.get(name))
      .filter((version) => version !== qt)
      .map((version) => lib.fileFinding(name, `Qt ${version}, but mise.toml pins ${qt}`)),
  );
  const mise = names.flatMap((name) =>
    miseVersionsOf(workflows.get(name)).map((version) => `${name}=${version}`),
  );
  const [first = "="] = mise;
  const [firstName = "", firstVersion = ""] = first.split("=");
  const miseFindings = mise
    .filter((entry) => !entry.endsWith(`=${firstVersion}`))
    .map((entry) => {
      const [name = "", version = ""] = entry.split("=");
      return lib.fileFinding(name, `MISE_VERSION ${version}, but ${firstName} has ${firstVersion}`);
    });
  return [...qtFindings, ...miseFindings];
};

await lib.runMain(async () => {
  const lines = await check();
  if (lines.length > NONE) {
    await write(stderr, `${lines.join("\n")}\n`);
    process.exitCode = 1;
  }
});
