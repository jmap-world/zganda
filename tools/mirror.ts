// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

/*
 * Fails unless every recipe `ci` runs appears in .github/workflows/ci.yml as a `run: just` step
 * of the right job: the repository checks in `checks`, the platform gate in `gate`. The gate is
 * written twice, as zizmor refuses the `./` form of a local reusable workflow and actionlint
 * the `$/` form it asks for, so probe.yml's `gate` must run the gate's recipes too. And ci.yml's
 * `required` must need every other job of it and run always, as the branch rule names that job
 * alone and passes a skipped one. Each workflow of `OTHER_WORKFLOWS` must run its recipes.
 */

import * as lib from "./lib";
import { $, YAML, file, stderr, write } from "bun";
import { child, isRecord, list, text } from "./workflows";
import process from "node:process";

const NONE = 0;
const CI_YML = ".github/workflows/ci.yml";
const PROBE_YML = ".github/workflows/probe.yml";
const CHECKS =
  "reuse workflows secrets suppressions versions mirror no-cpp deny scripts oracle".split(" ");
const GATE = "fmt-check doc build build-release lint test".split(" ");
/** The workflows outside ci.yml, each with the recipes some step of it must run. */
const OTHER_WORKFLOWS: readonly (readonly [string, readonly string[]])[] = [
  [".github/workflows/slow.yml", ["test-slow"]],
  [".github/workflows/fuzz.yml", ["fuzz"]],
  [".github/workflows/measure.yml", ["coverage", "mutation"]],
  [".github/workflows/live.yml", ["servers-up", "live"]],
];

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

/** The jobs of a workflow, parsed; a missing workflow is a refusal. */
const jobsOf = async (name: string): Promise<Record<string, unknown>> => {
  if (!(await file(name).exists())) {
    throw new lib.RefusalError(`${name}: there is no such workflow`);
  }
  const jobs = child(YAML.parse(await file(name).text()), "jobs", {});
  if (isRecord(jobs)) {
    return jobs;
  }
  return {};
};

/** The recipes each job of a workflow runs. */
const stepsOf = (jobs: Readonly<Record<string, unknown>>): Map<string, string[]> =>
  new Map(Object.keys(jobs).map((job) => [job, recipesIn(jobs[job])]));

/** The jobs of ci.yml that `required` does not need, or a finding when it is missing. */
const requiredFindings = (jobs: Readonly<Record<string, unknown>>): string[] => {
  if (!("required" in jobs)) {
    return [lib.fileFinding(CI_YML, "there is no `required` job")];
  }
  const required = child(jobs, "required", {});
  const needs = new Set(list(child(required, "needs", [])).map((need) => text(need)));
  const findings = Object.keys(jobs)
    .filter((job) => job !== "required" && !needs.has(job))
    .map((job) => lib.fileFinding(CI_YML, `\`required\` does not need ${job}`));
  if (text(child(required, "if", "")).trim() !== "always()") {
    findings.push(lib.fileFinding(CI_YML, "`required` does not run `if: always()`"));
  }
  return findings;
};

/** The recipes of `OTHER_WORKFLOWS` that no step of their workflow runs. */
const otherWorkflowFindings = async (): Promise<string[]> => {
  const findings = await Promise.all(
    OTHER_WORKFLOWS.map(async ([workflow, wanted]) => {
      const run = new Set([...stepsOf(await jobsOf(workflow)).values()].flat());
      return wanted
        .filter((recipe) => !run.has(recipe))
        .map((recipe) => lib.fileFinding(workflow, `no step runs \`just ${recipe}\``));
    }),
  );
  return findings.flat();
};

/** The gate's recipes that probe.yml's `gate` job does not run. */
const probeFindings = (recipes: readonly string[], probeGate: readonly string[]): string[] =>
  recipes
    .filter((recipe) => jobOf(recipe) === "gate" && !probeGate.includes(recipe))
    .map((recipe) => lib.fileFinding(PROBE_YML, `ci runs \`${recipe}\`, but no step of gate does`));

const check = async (): Promise<string[]> => {
  const [recipes, ciJobs, probeJobs, otherFindings] = await Promise.all([
    ciRecipes(),
    jobsOf(CI_YML),
    jobsOf(PROBE_YML),
    otherWorkflowFindings(),
  ]);
  const steps = stepsOf(ciJobs);
  const ciFindings = recipes.flatMap((recipe) => {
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
  return [
    ...ciFindings,
    ...requiredFindings(ciJobs),
    ...probeFindings(recipes, stepsOf(probeJobs).get("gate") ?? []),
    ...otherFindings,
  ];
};

await lib.runMain(async () => {
  const lines = await check();
  if (lines.length > NONE) {
    await write(stderr, `${lines.join("\n")}\n`);
    process.exitCode = 1;
  }
});
