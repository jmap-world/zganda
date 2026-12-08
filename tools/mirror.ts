// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Fails unless every recipe `ci` runs appears in .github/workflows/ci.yml as a `run: just` step
 * of the right job: the repository checks in `checks`, the platform gate in `gate`.
 */

import * as lib from "./lib";
import { $, YAML, file, stderr, write } from "bun";
import { child, isRecord, list, text } from "./workflows";
import process from "node:process";

const NONE = 0;
const CI_YML = ".github/workflows/ci.yml";
const CHECKS = "reuse workflows secrets suppressions versions mirror no-cpp deny scripts".split(
  " ",
);
const GATE = "fmt-check doc build build-release lint test".split(" ");

/** The job a recipe belongs to, or the empty string when it belongs to none. */
const jobOf = (recipe: string): string => {
  if (CHECKS.includes(recipe)) {
    return "checks";
  }
  if (GATE.includes(recipe)) {
    return "gate";
  }
  return "";
};

/** The recipes `ci` depends on, from just's own dump. */
const ciRecipes = async (): Promise<string[]> => {
  const dump: unknown = JSON.parse(await $`just --dump --dump-format json`.quiet().text());
  const ci = child(child(dump, "recipes", {}), "ci", {});
  return list(child(ci, "dependencies", [])).map((dependency) =>
    text(child(dependency, "recipe", "")),
  );
};

/** The recipes a job runs, as `just <recipe>...` lines of its steps' `run` scripts. */
const recipesIn = (job: unknown): string[] =>
  list(child(job, "steps", []))
    .flatMap((step) => text(child(step, "run", "")).split("\n"))
    .flatMap((line) => {
      const [just = "", ...names] = line.trim().split(/\s+/u);
      if (just !== "just") {
        return [];
      }
      return names;
    });

/** The recipes each job of ci.yml runs. */
const stepsOf = async (): Promise<Map<string, string[]>> => {
  if (!(await file(CI_YML).exists())) {
    throw new lib.RefusalError(`${CI_YML}: there is no such workflow`);
  }
  const jobs = child(YAML.parse(await file(CI_YML).text()), "jobs", {});
  const steps = new Map<string, string[]>();
  if (isRecord(jobs)) {
    for (const job of Object.keys(jobs)) {
      steps.set(job, recipesIn(jobs[job]));
    }
  }
  return steps;
};

const check = async (): Promise<string[]> => {
  const [recipes, steps] = await Promise.all([ciRecipes(), stepsOf()]);
  return recipes.flatMap((recipe) => {
    const job = jobOf(recipe);
    if (job === "") {
      return [lib.fileFinding(CI_YML, `ci runs \`${recipe}\`, which belongs to no job here`)];
    }
    if ((steps.get(job) ?? []).includes(recipe)) {
      return [];
    }
    const other = [...steps.keys()].find((name) => (steps.get(name) ?? []).includes(recipe));
    if (typeof other === "string") {
      return [lib.fileFinding(CI_YML, `\`just ${recipe}\` is a step of ${other}, not ${job}`)];
    }
    return [lib.fileFinding(CI_YML, `ci runs \`${recipe}\`, but no step of ${job} does`)];
  });
};

await lib.runMain(async () => {
  const lines = await check();
  if (lines.length > NONE) {
    await write(stderr, `${lines.join("\n")}\n`);
    process.exitCode = 1;
  }
});
