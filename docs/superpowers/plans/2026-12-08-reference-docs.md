# Reference docs for agents: plan

**Goal:** `just reference` builds version-exact copies of the official docs and source of Qt, the
KDE libraries, CXX-Qt and Rust under `references/ref-docs/`, and four project skills point agents at
them.

**Spec:** [`../specs/2026-12-08-reference-docs-design.md`](../specs/2026-12-08-reference-docs-design.md)

## Global constraints

- No new dependency or tool; TypeScript passes `just scripts` (Oxlint, type-aware) and `just
  fmt-check`; no lint is relaxed.
- Every file but Markdown starts with the two SPDX lines; comments stand alone (AGENTS.md).
- Nothing is added to `just ci`; `just ci` still passes.
- Downloads are checked against pinned SHA-256 sums before they are unpacked.

## Task 1: the pins, the script and the recipe

- Create `references/pins.toml`: `[qt]` with `version` and one `sha256` per module (`qtbase`,
  `qtdeclarative`, `qtdoc`), and `[develop-kde-org]` with `repository` and `commit`, the commit
  under a Renovate comment.
- Create `tools/reference.ts` with `build` (default), `check` and `pin`, in the style of
  `tools/kde.ts`, reusing `tools/kde-pins.ts` and `tools/lib.ts`.
  - `pin` writes Qt's version from `ZGANDA_QT_VERSION` and each module's sum from Qt's `.sha256`.
  - `build` refuses a Qt version in the pins that differs from `ZGANDA_QT_VERSION` (naming
    `pin`), fetches and verifies every tarball first, then rebuilds `references/ref-docs/` whole and
    writes `STAMP` last.
  - `check` fails, naming `just reference`, when `STAMP` differs from now.
- Add the `reference` recipe to the `justfile`.
- Verify: `just reference` builds; a second run says current; editing `Cargo.lock`'s hash input
  (a scratch copy of the stamp) makes `check` fail; `just scripts` and `just fmt-check` pass.

## Task 2: Renovate

- The Qt version rule runs `bun tools/reference.ts pin` after an upgrade, with
  `references/pins.toml` in its file filters; a regex manager moves the develop-kde-org commit
  (`git-refs`).
- Verify: `renovate.json` parses, and the regex matches `references/pins.toml`.

## Task 3: the skills

For each of `qt-docs`, `kde-docs`, `cxx-qt-docs`, `rust-docs` (renamed in task 9), in turn:

- RED: a fresh Sonnet agent, without the skill, answers three version-specific questions about
  the library; record where it looked and what it got wrong.
- GREEN: write `.claude/skills/<name>/SKILL.md` addressing what the baseline missed.
- Verify: the same questions, a fresh agent, with the skill: it finds the answers in the copy.

## Task 4: the documents

- `AGENTS.md` "Where things are" names `just reference` and the skills.
- Verify: `just ci` passes.

## Task 5: the standards copies

- Create `references/standards.toml`: one list of RFC numbers per area (`message`, `jmap`, `imap`,
  `smtp`, `sieve`, `dav`, `auth`, `security`, `web`, `text`), the Unicode reports by revision,
  and a `[sha256]` table keyed by file name.
- Create `tools/reference-standards.ts`: read the table, derive each address, and fill in missing
  sums for `pin`. `tools/reference.ts` fetches and verifies the documents with the tarballs and
  copies them under `references/ref-standards/`; the stamp includes the table's hash.
- Verify: `just reference` builds the directory; a changed sum is refused; `pin` leaves existing
  sums alone; `just scripts` and `just fmt-check` pass; the Linux machine builds it too.

## Task 6: `standards-docs`

- RED: a fresh Sonnet agent, without the skill, answers three questions that need exact RFC or
  Unicode text; record where it looked and what it got wrong.
- GREEN: write the skill against those failures; the same questions with the skill.
- Outcome: two baselines answered all six questions from the copies, so no skill was written.

## Task 7: `zganda-stage` (renamed in task 9)

- RED: fresh Sonnet agents, without the skill, say how they would open stage 5 and what remains
  before stage 7 may be pushed, with a draft pull request body.
- GREEN: write the skill against what they missed; the same scenarios with the skill.

## Task 8: the documents, again

- `AGENTS.md` names the standards copies and `zganda-stage`.
- Verify: `just ci` passes.

## Task 9: review the skills against `superpowers:writing-skills`

- RED: fresh Sonnet agents use each skill as it stands on retrieval questions, including what a
  pin move changes; the stage skill gets a closing scenario under time pressure, with a control
  without it. Found: an agent read Kirigami Addons' version off the wrong `kde/pins.toml` entry,
  and both stage agents counted a failed slow test passing alone as a pass.
- Fix: rename verb-first and update `AGENTS.md`; replace version numbers with where to read
  them; state which directory table paths start from; place `InlineMessage` in `templates/`;
  describe ki18n's marker table as it is; make the stage skill's Owns, slow-group and Linux rows
  match the umbrella, name the superpowers skills as required, add red flags, and keep every skill
  under 500 words.
- GREEN: the same questions and scenario with the fixed skills; fresh agents find the renamed
  skills unprompted.
- Verify: `just ci` passes.
