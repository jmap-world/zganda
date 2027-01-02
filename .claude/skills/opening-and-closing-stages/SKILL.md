---
name: opening-and-closing-stages
description: Use when starting, specifying, planning or closing one of zganda's numbered stages, when writing or reviewing a stage SPEC or PLAN, or when a stage's tasks are done and the question is what remains before asking whether to push
---

# Opening and closing a zganda stage

## Overview

The umbrella, `docs/superpowers/specs/2026-12-07-umbrella-v2-design.md`, holds every stage and
rule. Work from its sections named here, not from the short form in `AGENTS.md`.

## Opening

| Read | For |
| --- | --- |
| §5, its row | **Needs**: each closed (rule 14). **Owns**: the `ARCHITECTURE.md` §17 rows or §2 area it delivers |
| §6.N | Its contract: For, Delivers, Assesses, Stops at, **Closes when** |
| §8 | The SPEC and PLAN file names, and every item a SPEC states |
| The last run of `all-tests.yml`, the weekly run (`gh run list --workflow all-tests.yml --limit 1`) | Failures, and missed mutants that show a real gap: each is work of this stage |
| §10, §11 | The developer's actions it waits on; what its SPEC decides |

A stage is closed once its PLAN is on `main`: after `git fetch`,
`git ls-tree -r --name-only origin/main docs/superpowers/plans | grep -- '-stage-05-'`.

**REQUIRED SUB-SKILLS:** superpowers:brainstorming for the SPEC, then superpowers:writing-plans,
on a branch of the stage's own.

- One SPEC heading per §8 item; one that does not apply says "none" and why.
- Assess before designing (rule 3). Propose each dependency on its own; SPEC approval does not
  cover them.
- Cite standards from `references/ref-standards/`, not memory, with the skill `searching-standards`.
- Records in `docs/`: `STANDARDS.md`, `REGISTER.md`, `PLATFORMS.md`, `ANALYZER-CONFIG.md`, and
  once written, `TESTING.md`, `DEPENDENCIES.md`, `THREAT-MODEL.md`, `INTERFACE-PRINCIPLES.md`.

## Closing

Each row holds, shown on the branch's last commit:

| Check | Source |
| --- | --- |
| Each item of **Closes when** shown: a command and its output, or a measurement and its hardware | §6.N, rule 7 |
| The stage's §17 rows pass; each new gate was shown, once, to fail on a planted violation | rule 5 |
| Each thing the stage's entry names under **Removes** is gone, shown by a search of the tree, and the stage leaves nothing that no code calls | §6, §6.N |
| `just ci` passes on the host, once | rule 1 |
| The stage added its tests to every kind that applies: fast, the full slow version of a cut test, a property for each law, a fuzz target for each reader of untrusted bytes, a live check for each exchange; a new crate is in mutation and coverage | rules 5, 17 |
| The slow group passes, run once on the Linux amd64 desktop while the pull request's CI runs; after a failure, fix it and run only what failed | rules 12, 17 |
| A stage that owes a measurement commits its `just bench` record in `benchmarks/`: wall time from the host on mains power, instruction counts from `zganda-linux` | rule 7, `docs/TESTING.md`, Benchmark records |
| The checklists of `THREAT-MODEL.md` and, for an interface, `INTERFACE-PRINCIPLES.md`, once written | §6.4, §6.11 |
| Desktop evidence taken on one, for the pull request | rule 16 |
| The records the SPEC promised; `ARCHITECTURE.md` changed only as agreed | §8, rule 4 |
| Register entries retested for a moved pin | rule 23 |

The host is the machine the developer works on, macOS or Linux; it runs
`just ci`, once. `zganda-linux` shares its processors and gives only the instruction counts. The
Linux amd64 desktop runs `just in-platform test-slow`, once, through its own Claude session, while
the pull request's CI runs. Fuzzing, mutation, the live tier, coverage and the snapshot check run
only in CI, weekly and on request, and the stage does not wait for them. A new gate's planted
violation is shown once, in the task that adds the gate. Nothing is run twice for a clean record, and
a commit of documents runs nothing again.

The pull request says briefly what the change does: no stage, plan, spec, task or AI line.

## Red flags

| Thought | Reality |
| --- | --- |
| "Run it all again to be sure" | Run only what failed; the weekly workflows run the rest |
| "Fuzz or mutate before the pull request, to be safe" | They run in CI, weekly |
