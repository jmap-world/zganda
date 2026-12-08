# Reference docs for agents: plan

**Goal:** `just reference` builds version-exact copies of the official docs and source of Qt,
the KDE libraries, CXX-Qt and Rust under `build/reference/`, and four project skills point agents
at them.

**Spec:** [`../specs/2026-12-08-reference-docs-design.md`](../specs/2026-12-08-reference-docs-design.md)

## Global constraints

- No new dependency or tool; TypeScript passes `just scripts` (Oxlint, type-aware) and `just
  fmt-check`; no lint is relaxed.
- Every file but Markdown starts with the two SPDX lines; comments stand alone (AGENTS.md).
- Nothing is added to `just ci`; `just ci` still passes.
- Downloads are checked against pinned SHA-256 sums before they are unpacked.

## Task 1: the pins, the script and the recipe

- Create `reference/pins.toml`: `[qt]` with `version` and one `sha256` per module (`qtbase`,
  `qtdeclarative`, `qtdoc`), and `[develop-kde-org]` with `repository` and `commit`, the commit
  under a Renovate comment.
- Create `tools/reference.ts` with `build` (default), `check` and `pin`, in the style of
  `tools/kde.ts`, reusing `tools/kde-pins.ts` and `tools/lib.ts`.
  - `pin` writes Qt's version from `ZGANDA_QT_VERSION` and each module's sum from Qt's `.sha256`.
  - `build` refuses a Qt version in the pins that differs from `ZGANDA_QT_VERSION` (naming
    `pin`), fetches and verifies every tarball first, then rebuilds `build/reference/` whole and
    writes `STAMP` last.
  - `check` fails, naming `just reference`, when `STAMP` differs from now.
- Add the `reference` recipe to the `justfile`.
- Verify: `just reference` builds; a second run says current; editing `Cargo.lock`'s hash input
  (a scratch copy of the stamp) makes `check` fail; `just scripts` and `just fmt-check` pass.

## Task 2: Renovate

- The Qt version rule runs `bun tools/reference.ts pin` after an upgrade, with `reference/pins.toml`
  in its file filters; a regex manager moves the develop-kde-org commit (`git-refs`).
- Verify: `renovate.json` parses, and the regex matches `reference/pins.toml`.

## Task 3: the skills

For each of `qt-docs`, `kde-docs`, `cxx-qt-docs`, `rust-docs`, in turn:

- RED: a fresh Sonnet agent, without the skill, answers three version-specific questions about
  the library; record where it looked and what it got wrong.
- GREEN: write `.claude/skills/<name>/SKILL.md` addressing what the baseline missed.
- Verify: the same questions, a fresh agent, with the skill: it finds the answers in the copy.

## Task 4: the documents

- `AGENTS.md` "Where things are" names `just reference` and the skills.
- Verify: `just ci` passes.
