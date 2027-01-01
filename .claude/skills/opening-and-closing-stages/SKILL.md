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
| The stage's §17 rows pass; each new gate fails on a planted violation | rule 5 |
| Each thing the stage's entry names under **Removes** is gone, shown by a search of the tree, and the stage leaves nothing that no code calls | §6, §6.N |
| `just ci` passes on the host, once | rule 1 |
| The whole slow group passes in one run on the Linux amd64 desktop, and only there; after a failure, fix and rerun it all | rules 12, 17 |
| Every fuzz target runs 60 s on the Linux amd64 desktop, where `just test-slow` ends with it | `AGENTS.md` rule 17, `docs/TESTING.md`, `docs/PLATFORMS.md` |
| `just live` passes on the Linux amd64 desktop, its servers set up as on the host (`just servers-up`, `just servers-million`); after a failure, fix and rerun it all | `AGENTS.md` rule 17, `docs/TESTING.md`, The live tier |
| `just snapshots` passes: no snapshot changed, none that no test reads | `docs/TESTING.md`, A snapshot |
| `just mutation main` run, and each missed mutant read: killed by a new test, or named in the pull request with why it stands | `docs/TESTING.md`, Coverage and mutation |
| A stage that owes a measurement commits its `just bench` record in `benchmarks/`: wall time from the host on mains power, instruction counts from `zganda-linux` | rule 7, `docs/TESTING.md`, Benchmark records |
| The checklists of `THREAT-MODEL.md` and, for an interface, `INTERFACE-PRINCIPLES.md`, once written | §6.4, §6.11 |
| Desktop evidence taken on one, for the pull request | rule 16 |
| The records the SPEC promised; `ARCHITECTURE.md` changed only as agreed | §8, rule 4 |
| Register entries retested for a moved pin | rule 23 |

The host is the machine the developer works on, macOS or Linux; it runs the planted violations
and `just ci`. The Linux amd64 desktop runs the slow group with the fuzzer, `just live`,
`just snapshots` and `just mutation main`, through its own Claude session, at the pushed commit
(the branch is pushed without a pull request for it). `zganda-linux` shares the host's processors,
so it runs none of these; it gives only the instruction counts.
Run the series one step at a time, in this order: the planted violations, `just ci`, the slow
group, the fuzzer, `just live`, `just snapshots`, `just mutation main`, then one commit that logs
the runs. A change of code or tests after a step starts the series again. Then ask the developer
one question: whether to push (rule 12).

The pull request says briefly what the change does: no stage, plan, spec, task or AI line.

## Red flags

| Thought | Reality |
| --- | --- |
| "The failed slow test passed alone" | Run the whole group again |
| "The planted violation was shown on an earlier commit" | Show it on the last one |
