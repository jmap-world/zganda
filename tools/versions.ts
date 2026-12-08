// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Fails unless the Qt version each workflow installs equals ZGANDA_QT_VERSION in mise.toml, and
 * the mise version (MISE_VERSION) the workflows write is the same in all of them. A workflow may
 * write Qt's version as the expression that reads mise.toml's own, which the mise action exports:
 * then a mise action step must come earlier in the same job, and no workflow may write a
 * ZGANDA_QT_VERSION of its own, which would beat the export.
 */

import * as lib from "./lib";
import { TOML, file, stderr, write } from "bun";
import { child, hasKey, isRecord, list, objectsIn, readWorkflows, text } from "./workflows";
import process from "node:process";

const NONE = 0;
const NOT_FOUND = -1;
const QT_ACTION = "jurplel/install-qt-action@";
const QT_FROM_MISE = `\${{ env.ZGANDA_QT_VERSION }}`;
const MISE_ACTION = "jdx/mise-action@";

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

/** Each `ZGANDA_QT_VERSION` key a workflow writes, at any level: each beats mise's export. */
const qtOverridesOf = (name: string, document: unknown): string[] =>
  objectsIn(document)
    .filter((block) => hasKey(block, "ZGANDA_QT_VERSION"))
    .map(() => lib.fileFinding(name, "writes ZGANDA_QT_VERSION, which beats mise.toml's"));

/** Whether a step uses the action whose reference begins with the prefix. */
const usesAction = (step: unknown, prefix: string): boolean =>
  text(child(step, "uses", "")).startsWith(prefix);

/** The jobs with a Qt step reading mise's export and no mise action step before it. */
const unorderedJobsOf = (name: string, document: unknown): string[] => {
  const jobs = child(document, "jobs", {});
  if (!isRecord(jobs)) {
    return [];
  }
  return Object.keys(jobs).flatMap((job) => {
    const steps = list(child(jobs[job], "steps", []));
    const mise = steps.findIndex((step) => usesAction(step, MISE_ACTION));
    const late = steps.some(
      (step, index) =>
        usesAction(step, QT_ACTION) &&
        text(child(child(step, "with", {}), "version", "")) === QT_FROM_MISE &&
        (mise === NOT_FOUND || mise > index),
    );
    if (late) {
      return [lib.fileFinding(name, `job ${job} reads Qt's version before mise exports it`)];
    }
    return [];
  });
};

/** What a workflow does that would let a Qt step install a version other than mise.toml's. */
const orderFindingsOf = (workflows: readonly (readonly [string, unknown])[]): string[] =>
  workflows.flatMap(([name, document]) => [
    ...qtOverridesOf(name, document),
    ...unorderedJobsOf(name, document),
  ]);

/** A version a workflow writes, with the path of the workflow. */
type Found = readonly [name: string, version: string];

/** What every workflow writes, as pairs; none at all is a refusal, never a pass. */
const versionsIn = (document: unknown, what: string): string[] => {
  if (what === "MISE_VERSION") {
    return miseVersionsOf(document);
  }
  return qtVersionsOf(document);
};

const gather = (
  workflows: readonly (readonly [string, unknown])[],
  what: "a Qt version" | "MISE_VERSION",
): Found[] => {
  const found = workflows.flatMap(([name, document]): Found[] =>
    versionsIn(document, what).map((version): Found => [name, version]),
  );
  if (found.length === NONE) {
    throw new lib.RefusalError(`.github/workflows: no workflow writes ${what}`);
  }
  return found;
};

/** The workflows whose MISE_VERSION differs from the first workflow's. */
const miseFindingsOf = (workflows: readonly (readonly [string, unknown])[]): string[] => {
  const mise = gather(workflows, "MISE_VERSION");
  const [firstName = "", firstVersion = ""] = mise.flat();
  return mise
    .filter(([, version]) => version !== firstVersion)
    .map(([name, version]) =>
      lib.fileFinding(name, `MISE_VERSION ${version}, but ${firstName} has ${firstVersion}`),
    );
};

const check = async (): Promise<string[]> => {
  const toml: unknown = TOML.parse(await file("mise.toml").text());
  const qt = text(child(child(toml, "env", {}), "ZGANDA_QT_VERSION", ""));
  if (qt === "") {
    throw new lib.RefusalError("mise.toml: ZGANDA_QT_VERSION is not set");
  }
  const workflows = [...(await readWorkflows())];
  const qtFindings = gather(workflows, "a Qt version")
    .filter(([, version]) => version !== qt && version !== QT_FROM_MISE)
    .map(([name, version]) => lib.fileFinding(name, `Qt ${version}, but mise.toml pins ${qt}`));
  return [...qtFindings, ...orderFindingsOf(workflows), ...miseFindingsOf(workflows)];
};

await lib.runMain(async () => {
  const lines = await check();
  if (lines.length > NONE) {
    await write(stderr, `${lines.join("\n")}\n`);
    process.exitCode = 1;
  }
});
