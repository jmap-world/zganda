---
name: zganda-stage
description: Use when starting, specifying, planning or closing one of zganda's numbered stages, when writing or reviewing a stage SPEC or PLAN, or when a stage's tasks are done and the question is what remains before asking whether to push
---

# zganda stages

## Overview

The umbrella, `docs/superpowers/specs/2026-12-07-umbrella-v2-design.md`, holds every stage and
every rule. `AGENTS.md`, which `CLAUDE.md` is a link to, carries only a short form of the rules, which leaves out what a stage's
SPEC must state and what closes it. This skill states no rule of its own: it says which parts of
the umbrella to open at each point. Open them; do not work from the short form.

## Opening a stage

| Read | For |
| --- | --- |
| §5, the stage's row | **Needs**: each stage named must be closed (rule 14). **Owns**: the rows of `ARCHITECTURE.md` §17 it must make pass |
| §6.N | For, Delivers, Assesses, Stops at, and **Closes when**, the stage's contract |
| §8 | What the SPEC must state, item by item, and the SPEC and PLAN file names |
| §10 and §11 | What only the developer can do before this stage closes; what is left to this stage's SPEC to decide |
| `ARCHITECTURE.md` | The sections the stage realises |

A stage's PLAN reaches `main` only with that stage's own pull request, so a needed stage is closed
when its PLAN is there: after `git fetch`, `git ls-tree -r --name-only origin/main
docs/superpowers/plans | grep -- '-stage-05-'` (two digits) names it.

Then work as the superpowers skills say: `brainstorming` to the SPEC, then `writing-plans`, on a
branch of the stage's own. The stage is one pull request, pushed once, at its end (rule 12).

- Give the SPEC one heading per item of §8. An item that does not apply says "none" and why,
  rather than being left out.
- Assesses comes before design (rule 3). Propose each direct dependency to the developer on its
  own; approving the SPEC does not approve the dependencies it names.
- The records a stage adds to: `docs/STANDARDS.md`, `docs/REGISTER.md`, `docs/PLATFORMS.md`,
  `docs/ANALYZER-CONFIG.md`, and, once the stage that writes each has closed,
  `docs/TESTING.md` and `docs/DEPENDENCIES.md` (1), `docs/THREAT-MODEL.md` (4) and
  `docs/INTERFACE-PRINCIPLES.md` (11).
- The exact text of each RFC and Unicode report the stage follows is in
  `build/reference/standards/` (`just reference`); cite it from there, not from memory.

## Closing a stage

Every line holds, with evidence taken on the branch's last commit, before you ask whether to push:

| Check | Source |
| --- | --- |
| Each item of **Closes when** is shown: a command and its output, a measurement with its hardware | §6.N, rule 7 |
| The rows of `ARCHITECTURE.md` §17 the stage owns pass | §5 |
| Each new gate fails on a planted violation | rule 5 |
| The fast group passes on the macOS host (`just ci`) and on `zganda-linux` in `~/zganda` | rules 1, 17; `docs/PLATFORMS.md` |
| The slow group passes on the host, run again after any fix until every test passes | rules 12, 17 |
| The security checklist of `docs/THREAT-MODEL.md` is applied (once stage 4 has closed); for an interface, the checklist of `docs/INTERFACE-PRINCIPLES.md` (once stage 11 has) | §6.4, §6.11 |
| Evidence that needs a desktop is taken on one, and goes in the pull request | rule 16 |
| What the SPEC promised for each record is there; `ARCHITECTURE.md` changed only after the developer agreed | §8, rule 4 |
| A moved pin of Qt, KDE, Kirigami Addons, CXX-Qt or Blitz has its register entries tested again | rule 23 |

CI runs only after the push, and there is one push per stage (rule 12), so the Linux run before
it is the only check of that platform that comes in time. Then ask the developer, as one
question, whether to push.

The pull request's title and body describe the change itself: no stage number, plan, spec or
task. They read as a brief note by an engineer, with the evidence as results and no AI line.

## Common mistakes

| Mistake | Instead |
| --- | --- |
| Listing what the SPEC must hold from memory or from `AGENTS.md` | §8, one heading per item |
| Starting with a needed stage still open | Check its PLAN is on `main` (§5, rule 14) |
| Taking `just ci` on the host as the end | The whole closing table, Linux included |
| Treating SPEC approval as approval of its dependencies | Ask for each dependency |
| "Stage 7: Store" as the pull request title | Say what the change does |
