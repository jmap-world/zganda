# Repository conventions and CI for a Rust plus C++/Qt repository (stage 6.0 Foundation)

Written 2026-12-07. "Verified" means read today from the file or URL named. "Recalled" means from
memory and not re-checked. Nothing was installed. Downloads were read-only listings and API calls
(`gh api`, `curl`) into the scratchpad.

Contents: Part A is what the owner's other projects do (the conventions to copy). Part B is the
research. The brief's six-part structure is then followed: B.1 table, B.2 alternatives, B.3 what must
be measured, B.4 conflicts and pitfalls, B.5 owner's choices, B.6 sources.

---

# PART A. The owner's conventions, extracted

Projects read, newest practice first (dates from git log and file mtimes):

| Project | Newest relevant commit | Character |
|---|---|---|
| `jmap-world/dotNet-jmap-client-library` | 2026-12-05 | The newest and strictest single-repository CI. Stage 1 design §8 to §13 is its specification. |
| `divbast/ci` (shared reusable workflows) and `divbast/pisati` | 2026-12-06 | Newest for Renovate and stall; CI logic lives in a shared repository pinned by SHA. Not directly reusable by zganda (different organisation), but its Renovate and stall designs are the model. |
| `jmap-client` (Nim) | 2026-12-04 | Older style: no hardening, no `required` job, no mirror. Best model for slow tests, fuzz and integration being dispatch-only. |
| `deerlab` | 2026-11-19 | Older still (workflows from Oct and Nov). Source of the `cache-mode: none` idiom and the in-repo Renovate and stall workflows that `divbast/ci` later absorbed. |
| `jmap-world/zganda` (being converted) | 2026-12-06 | No `.github` directory yet. `justfile` has `ci: reuse fmt-check lint analyse build build-release test`, with no `workflows`, `secrets`, `versions` or `mirror` recipe. |

## A.1 Tool pins in `mise.toml`, and how other pins are checked against it

dotNet (`/Users/admin/projects/jmap-world/dotNet-jmap-client-library/mise.toml`), exact versions
only, grouped by comment banners:

```toml
[tools]
dotnet = "11.0.100"
uv = "0.13.7"
"pipx:reuse" = "6.3.0"
"aqua:casey/just" = "1.59.0"
"aqua:jqlang/jq" = "1.8.2"
"aqua:rhysd/actionlint" = "1.7.12"
"aqua:zizmorcore/zizmor" = "1.33.1"
"aqua:suzuki-shunsuke/pinact" = "5.0.2"
"aqua:betterleaks/betterleaks" = "1.10.1"
```

- `uv` is listed before `pipx:reuse` because mise's pipx backend shells out to uv. uv is held at
  0.13.7 because later uv releases failed mise 2026.12.1's aqua attestation check (signed by
  `dotcom.releases.github.com`); the comment says "do not disable verification".
- pisati and divbast/ci pin the same tool set with the same versions (actionlint 1.7.12, zizmor
  1.33.1, pinact 5.0.2, betterleaks 1.10.1, reuse 6.3.0, just 1.59.0) plus language tools
  (`core:go`, `aqua:golangci/golangci-lint`, `core:node`, `pnpm`, hadolint, shellcheck, trivy, cosign).
- zganda's own `mise.toml`: `nim = "2.4.2"`, `just = "1.59.0"`, `uv = "0.13.13"`, `pipx:reuse = "6.3.0"`.
  Its uv is newer than dotNet's held 0.13.7, so the aqua-attestation problem may or may not apply;
  measure.
- mise.lock is **gitignored** in dotNet and zganda ("Generated lockfiles (regenerate with `mise
  lock`)"), and `**/.mise/locks/**` is in Renovate's `ignorePaths` in divbast. So the pin is the
  version string in `mise.toml`, not a lock file. The mise-action adds `--locked` itself only when a
  lock file is present (verified in action.yml), which never happens in these repositories.

**The version registry in `[env]`** (jmap-client and zganda). Versions that mise cannot install
itself are written once in `[env]` and read by consumers. Quoted from
`/Users/admin/projects/jmap-client/mise.toml`:

```toml
[env]
# The version registry: versions mise cannot install itself. Consumers
# read these rather than holding copies.
NIM_VERSION = "2.2.14"
NIMALYZER_VERSION = "0.12.2"
NPH_VERSION = "0.7.0"
```

and in zganda: `QT_MIN_VERSION = "6.12"`, `NPH_VERSION = "0.7.0"`, `NIMALYZER_VERSION = "0.12.2"`.
Consumers: `scripts/setup.nims`, `scripts/doctor.nims`, and in jmap-client `just lint-nim-version`
(checks the nimble floor against the registry) and `.devcontainer/initialize.sh`.

**Cross-pin checks** (a recipe that fails when two files disagree):

- dotNet `just versions`: reads `dotnet = "..."` from `mise.toml` with `sed -n 's/^dotnet = "\(.*\)"$/\1/p'`,
  reads `global.json` with `jq -r '.sdk.version'`, exits 1 with
  `versions: mise.toml pins dotnet 'X' and global.json names 'Y'`. Run in the `checks` job only.
- jmap-client: `lint-nim-version`, `lint-version` (library version agreement).
- pisati: `renovate.json` rules group `mise` and `npm` managers for the same tool (`pnpm`, `core:go`,
  `core:node`) so that mise.toml, `package.json`'s `packageManager` and the Containerfile move in
  one PR; `minimumGroupSize: 2` holds Go and Node until the containerbase pin has also moved.
- Renovate `constraints` in pisati repeat the Go and Node versions because "a task's tools take
  their versions from these constraints and never from mise.toml". The Renovate-side pin is a
  third copy and is only kept equal by being in the same group PR.
- For Rust and C++ the equivalent pairs are: `mise.toml` `rust` against `rust-toolchain.toml`
  `channel` (Renovate has a `rust-toolchain` manager, so it can move both in one group), `mise.toml`
  `QT_*` against the CI Qt install step, and `cmake_minimum_required` against the mise `cmake` pin.

## A.2 Shape of `just ci`, the `mirror` check, the `required` job

dotNet `justfile` (read in full). Key lines:

```just
set shell := ["mise", "exec", "--", "bash", "-euo", "pipefail", "-c"]

just := quote(just_executable()) + " --justfile " + quote(justfile())
workflow := ".github/workflows/ci.yml"

ci:      # [script("mise","exec","--","bash","-euo","pipefail")]
    state() { git status --porcelain=v1 --untracked-files=all; git diff;
              git ls-files --others --exclude-standard -z | while IFS= read -r -d '' path; do
                [[ -f "${path}" && ! -L "${path}" ]] && git hash-object -- "${path}"; done; }
    before="$(state | git hash-object --stdin)"
    {{ just }} _checks _gate
    after="$(state | git hash-object --stdin)"
    [[ "${before}" == "${after}" ]] || { echo "ci: a check changed the worktree:" >&2; git status --short >&2; exit 1; }

[private]
_checks: reuse workflows secrets versions mirror
[private]
_gate: restore build test aot-smoke aot-test
```

- Every recipe runs under `mise exec`, so a developer's PATH cannot substitute another tool.
- `ci` is two private lists. `_checks` are repository-wide checks run once on Linux. `_gate` is the
  language gate run on every platform. The worktree comparison (not "must be clean", because the
  tree may be dirty beforehand) fails if any recipe rewrote a tracked or untracked file.
- **`mirror`**: for each list (`_checks` to job `checks`, `_gate` to job `dotnet`), it runs
  `just --dump --dump-format json | jq -r --arg list "$list" '.recipes[$list].dependencies[].recipe'`
  and for each recipe uses `awk` to require the exact line `        run: just <recipe>` inside the
  named top-level job of `ci.yml` (job detected by `/^  [A-Za-z0-9_-]+:$/`). Failure text:
  `mirror: .github/workflows/ci.yml: the job <job> has no step 'run: just <recipe>'`.
  Consequences: every step is `run: just <recipe>` with no extra arguments, one recipe per step, and
  the workflow's `name:` is free text. The check is one-directional (recipe to workflow); a workflow
  step that runs something not in `ci` is not caught, except that `ci.yml` is also checked by
  actionlint, zizmor and pinact.
- **`required` job** (identical in dotNet and pisati):

```yaml
  required:
    name: required
    needs: [checks, dotnet]
    if: always()
    runs-on: ubuntu-26.04
    timeout-minutes: 5
    permissions: {}
    steps:
      - name: Fail unless every needed job succeeded
        env:
          RESULTS: ${{ join(needs.*.result, ' ') }}
        run: |
          for result in ${RESULTS}; do
            if [[ "${result}" != success ]]; then echo "a required job ended ${result}" >&2; exit 1; fi
          done
```

  The comment gives the reason: "GitHub counts a skipped required check as passing, so this always
  runs and treats a skipped or cancelled job as a failure." The branch ruleset names only `required`.
- Each job ends with `git diff --exit-code && test -z "$(git status --porcelain --untracked-files=all)"`.
- Platform job in dotNet: `strategy.fail-fast: false`, `matrix.include` of six
  `{platform, runner, mise-sha256}`, `env: MISE_AUTO_INSTALL: "false"`, `defaults.run.shell: bash`
  (so Windows runs the recipes under Git Bash), and
  `install_args: dotnet aqua:casey/just` so a platform job installs only what its gate needs.
  `checks` installs everything.
- Variation: pisati's `just ci` is `lint test archive scan`, `lint` is a long list called with
  `{{ just_executable() }} ci-fresh actions-check workflow-audit actionlint ...` from the recipe body
  and **never as dependencies**, because shared recipes arrive from the `.ci` checkout after `just
  setup`. Its workflow is a reusable-workflow call and has no mirror; the shared workflow runs
  `just lint`. This is the "single `run: just ci`" alternative (see B.2, decision 8).

## A.3 Workflow hardening (dotNet `ci.yml` is the reference)

- `permissions: {}` at workflow level; each job lists what it needs with a trailing comment
  (`contents: read # check out the repository`). `required` has `permissions: {}`.
- `actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1` with
  `persist-credentials: false`; `fetch-depth: 0` only in `checks` (the secrets scan needs history).
- `jdx/mise-action@7e2b3c3d1450331892809a84e22e30e3f52c1e92 # v5.5.0` with `version: 2026.12.1` and
  `sha256: <hash of the mise binary for that platform>`, one sha per matrix entry. In pisati and
  divbast/ci the version is instead `MISE_VERSION` in a workflow `env:` block under a
  `# renovate: datasource=github-releases depName=jdx/mise` marker (custom regex manager in
  `renovate-config`), and `MISE_HTTP_RETRIES: "5"`.
  The dotNet form needs a per-platform hash in the matrix and is not updated by Renovate unless a
  custom manager is written; pisati's form has no hash (the mise action verifies its own download;
  verify whether it does without `sha256`: recalled, not checked).
- Concurrency: dotNet
  `group: ci-${{ github.event_name == 'pull_request' && github.ref || github.sha }}`,
  `cancel-in-progress: ${{ github.event_name == 'pull_request' }}` ("each commit on main keeps its
  own"). pisati adds the event name to the group so a frequent push run cannot replace a pending
  daily slot: `${{ github.workflow }}-${{ github.ref }}-${{ github.event_name }}`.
- `timeout-minutes` on every job (15 for checks, 30 for platform jobs, 5 for required).
- No path filters on `on: pull_request / push: branches: [main]`, "so `required` reports on every
  change".
- deerlab (older) uses `permissions: contents: read` at workflow level, `ubuntu-latest` in one job,
  and `cache-mode: none` on jobs that must not touch caches (see A.6).
- `defaults: run: shell: bash` at workflow level (dotNet) so Windows behaves like the others.
- The checks job's secrets scan and `workflows` recipe take `GH_TOKEN: ${{ github.token }}` through
  `env:` on that step only.

## A.4 actionlint, zizmor, pinact, betterleaks: exact invocations

dotNet `workflows` recipe (the newest and strictest):

```bash
token="${GH_TOKEN:-${GITHUB_TOKEN:-}}"      # else: gh auth token ; else fail "set GH_TOKEN"
export GH_TOKEN="${token}" GITHUB_TOKEN="${token}"
actionlint
zizmor --persona=auditor --no-config --no-ignores --strict-collection .
pinact run --check --verify-comment
```

pisati and divbast/ci (`just/common.just`):

```just
actions-check: _github-token
    PINACT_GLOBAL_CONFIG='.ci/.github/pinact.yaml' pinact -c '.ci/.github/pinact.yaml' run --verify --check
workflow-audit: _github-token
    zizmor --persona=auditor .github/workflows
actionlint:
    actionlint -config-file .ci/.github/actionlint.yaml
```

Differences: dotNet adds `--no-config --no-ignores --strict-collection` to zizmor and scans `.`
(whole repository, so `action.yml` files too), and uses `--verify-comment` (pinact checks the
`# vX.Y.Z` comment names the commit pinned). pisati uses `--verify` and passes its own pinact
config so "neither a repository's own nor a user's can loosen" it. Both audit with the `auditor`
persona (most sensitive). zizmor and pinact need a GitHub token because their online audits and
verification read GitHub.

Verified today: zizmor 1.33.1 is current (2026-11-22); `--no-ignores` exists from v1.25.0;
`--strict-collection` from v1.7.0 (docs.zizmor.sh/usage). `--no-config` is in the zizmor repository
(docs/configuration.md, docs/snippets/help.txt) though not on the usage page. pinact 5.0.2 is
current (2026-10-25); its docs list `--check`, `--verify-comment`, `--update`, and a cooldown
`--min-age` (docs/update.md).

**actionlint configuration**: `.github/actionlint.yaml` in dotNet (SPDX header, then):

```yaml
# actionlint 1.7.12's built-in runner list predates ubuntu-26.04 ... The developer granted this one
# case on 2026-12-05.
self-hosted-runner:
  labels:
    - ubuntu-26.04
    - ubuntu-26.04-arm
```

divbast/ci's copy additionally has `paths: .github/workflows/**/*.{yml,yaml}: ignore:` with two
anchored regexes for `job.workflow_ref/_sha/_repository/_file_path` (rhysd/actionlint#705) and
concurrency `queue` (rhysd/actionlint#657). pisati has no local file; it passes `ci`'s.

**betterleaks**: `betterleaks git --ignore-gitleaks-allow --redact --verbose --no-color --no-banner
--log-opts="--full-history --all -- . :(exclude)docs/rfcs" .`, after refusing a shallow clone
(`git rev-parse --is-shallow-repository`). pisati's `secrets` recipe is the same without the exclusion
and, in its own justfile, first greps for suppression comments (`#nosec`, `gitleaks:allow`,
`betterleaks:allow`) and refuses any `.betterleaksignore`, `.gitleaksignore`, `.betterleaks.toml`
or `.gitleaks.toml`. deerlab (older) still has `.gitleaks.toml` and `gitleaks` (superseded).

Rule from AGENTS.md (dotNet): "Linters and scanners are held to the same rule: no ignore file, no
allowlist, no inline suppression"; when a rule cannot be satisfied stop and report. The single
actionlint label exception was a recorded owner grant. This matches the project brief's rule that
each exclusion is granted one at a time.

## A.5 Renovate: how it runs, configuration, stall check

**Run mode: self-hosted, as a GitHub Actions workflow, authenticating as an organisation GitHub App.**
No Mend-hosted app. Three generations:

1. deerlab `renovate.yml` (oldest): steps `actions/create-github-app-token` (client-id and private
   key from repository secrets, narrowed to `permission-contents/pull-requests/issues/statuses/workflows`)
   then `renovatebot/github-action` (pinned to a commit, `v46.3.13`) with env
   `RENOVATE_REPOSITORIES`, `RENOVATE_ONBOARDING: "false"`, `RENOVATE_REQUIRE_CONFIG: required`,
   `RENOVATE_PLATFORM_COMMIT: enabled`, and the kill switch
   `RENOVATE_FORCE: ${{ case(vars.DEERLAB_AUTOMERGE == 'enabled', '', '{"automerge":false}') }}`.
   Triggers: `schedule` every 3 h (with `timezone: "Australia/Sydney"`, a feature of GitHub cron
   verified present in the owner's files), `workflow_dispatch`, `push` to main, and `workflow_run`
   of `CI` completing on `renovate/**` (so a green PR merges now). `cache-mode: none` on the job.
2. pisati `renovate.yml`: the same, as a thin caller of
   `divbast/ci/.github/workflows/renovate.yml@<sha> # v5.24.0`, with `permissions: {}`,
   `automerge: ${{ vars.PISATI_AUTOMERGE == 'enabled' }}`, the App key passed by name from a
   `renovate` environment. Daily cron `50 17 * * *`, `issues: [edited]` (dashboard ticks),
   `push: branches: [main]`, `workflow_run` on build completing on `renovate/**` with an explicit
   `# zizmor: ignore[dangerous-triggers] justified in the comment above`.
3. In the shared workflow: `renovate-image: ghcr.io/renovatebot/renovate:45.6.2@sha256:...` (the
   bot's own version is a Renovate-managed digest pin), `RENOVATE_ALLOWED_COMMANDS` as an anchored
   whitelist of exact `postUpgradeTasks` commands, job-level `concurrency: group: renovate`
   (so a skipped run never takes the pending slot), `environment: {name: renovate, deployment: false}`,
   job `if:` ignoring the App's own dashboard edits. Merges are API squashes because main requires
   signed commits and GitHub signs squash commits (it cannot sign a rebase; deerlab, older,
   used rebase).

**Configuration** (`divbast/renovate-config/default.json`, extended as `github>divbast/renovate-config`):
`config:recommended`; `prHourlyLimit: 0`; `semanticCommits: disabled`; `rebaseWhen:
behind-base-branch`; `automerge: true`, `automergeType: pr`, `automergeStrategy: squash`,
`platformAutomerge: false`, `ignoreTests: false`; **`minimumReleaseAge: "3 days"`** with
`minimumReleaseAgeBehaviour: "timestamp-optional"`; a `logLevelRemap` for the resulting warning;
`ignorePaths` restated (it replaces, not merges, the recommended list) including
`**/.mise/locks/**`; `commitMessageAction: update`; `commitBody` ending with the owner's trailers

```
Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
Assisted-by: <Renovate:renovate-{{{renovateVersion}}}>
```

(the older deerlab uses `commitTrailers`, with a different email, and `commitMessagePrefix: "deps:"`;
the newer files use `packageRules` per manager: `tools:` for `mise`/`gomod`/`npm`/`composer`, `ci:`
for `github-actions`, `build:` for `dockerfile`: kernel-style subjects). Rules: the owner's own
orgs' releases are exempt from the 3-day wait (`minimumReleaseAge: null`, last rule); security
updates are never held; `dependencyDashboardApproval: true` for majors that need a person; groups
for tools that must move together (`pnpm`, `go`, `node`); `aqua:jqlang/jq` needs
`extractVersion: "^jq-(?<version>.+)"`; `aqua:aquasecurity/trivy` has `overrideDatasource: docker`
because an org IP allow-list makes GitHub lookups return 403 for an App. Custom regex managers read
`MISE_VERSION` in workflow `env` blocks (above). deerlab, older, uses cooldowns by datasource:
3 days for Docker Hub, 7 days for PyPI/Galaxy, 7 days for `github-releases`/`github-tags` ("every
mise tool") and 7 days for `github-actions`, because "their tags carry dates".
`postUpgradeTasks` with `installTools` and `fileFilters` regenerate committed code in the bump PR.

**Stall-check workflow** (`stall.yml`, daily cron, `workflow_dispatch`): "fails, so GitHub emails
someone, when updates have stopped flowing without anything failing loudly". pisati calls
`divbast/ci/.github/workflows/stall.yml@<sha>` with `checks: '["open","stuck","renovate","lookups","starved","flaky"]'`
(`slots` omitted because the repository publishes nothing); each check is its own matrix job so one
run names every stall; all permissions read-only (`contents, pull-requests, actions, checks,
statuses, packages, issues`). Meaning of the checks (shared workflow inputs): `open`: a Renovate PR
open more than 14 days; `stuck`: red for 24 h since opening or pending for 24 h since last push;
`renovate`: no successful Renovate run for 48 h; `lookups`: a dependency Renovate failed to look up
(read from the Dependency Dashboard); `starved`: an update waiting 7 days on the dashboard under
Pending Status Checks or Awaiting Schedule; `flaky`: a job that both failed and passed on one commit;
`slots`: daily publish runs lost. deerlab's older in-repo `stall.yml` implements the first four with
`gh pr list --author app/<app>` and `jq`. "A scheduled run's failure goes to whoever last edited the
cron line", which is why the cron line carries a comment and why the minute is chosen to avoid the
other repositories' slots (GitHub starts scheduled runs hours late; the comments say so).

zganda needs the deerlab-style in-repo variant, or a copy of the shared one, because it is in a
different organisation and `divbast/ci` is pinned by SHA from the divbast organisation (reachability
of that repository from another organisation was not checked; it would need to be public or the
organisation to allow it).

## A.6 Caches and `cache-mode`

deerlab sets `cache-mode: none` at job level on its Renovate job ("a job holding `contents: write`
must not be able to seed a cache that CI on main later restores"), its stall job and its lab job.
**Verified today that `cache-mode` is a real GitHub key**: workflow- and job-level, values `read`,
`write`, `write-only`, `none`; low-trust triggers (`pull_request_target`, `issue_comment`,
`workflow_run`) default to read-only on the default branch scope; zizmor 1.31.0 and later
understands it and suppresses `cache-poisoning` findings where `none` is effective. dotNet's CI keeps
no cache ("No restore comes near three minutes, so CI keeps no package cache"); `jdx/mise-action`
caching is left at its default in dotNet and set `cache: true` in deerlab.

## A.7 SPDX header forms and a minimal `REUSE.toml`

Two header forms are in use, both accepted by `reuse lint` (stage 1 design §8: "measured"):

<!-- REUSE-IgnoreStart -->
- Code and configuration files, new form (dotNet, zganda, jmap-client, deerlab): two comment lines

  ```
  # SPDX-License-Identifier: GPL-3.0-only
  # Copyright (c) 2026 Aryan Ameri
  ```

  (zganda `justfile`, `mise.toml`, `.gitattributes`). AGENTS.md of dotNet: "Every file that can hold
  a comment starts with these two lines, in the file's own comment syntax". In C# the build enforces
  it (`file_header_template` in `.editorconfig`, IDE0073).
- Older form (`mise.toml` and `.gitignore` in dotNet, everything in pisati and divbast):
  `SPDX-License-Identifier: ...` plus `SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>`.
  dotNet's design says files already carrying this form keep it.
- Markdown in pisati uses `<!-- SPDX-License-Identifier: AGPL-3.0-only -->` HTML comments. In dotNet
  Markdown carries **no header** and is licensed by `REUSE.toml` annotation.
- Files that cannot hold a comment get `<name>.license` sidecars (pisati: `package.json.license`,
  `go.sum.license`, `renovate.json.license`) or a `REUSE.toml` annotation.

<!-- REUSE-IgnoreEnd -->
**Keeping `REUSE.toml` minimal.** dotNet (newest) "stops covering code by glob": its first annotation
lists only files that cannot hold a comment (`global.json`, `**/packages.lock.json`,
`.claude/settings.json`, the PublicAPI text files), with `SPDX-FileCopyrightText` and
`SPDX-License-Identifier` keys. Then `**/*.md` as CC-BY-4.0 with `precedence = "override"` (documents
quote the code header), `docs/superpowers/**` as CC0-1.0 with `override` placed after it
("AI-generated documents ... carry no inline headers"), and `docs/rfcs/**` as
`LicenseRef-IETF-Trust` with the licence text copied to `LICENSES/`. zganda's current `REUSE.toml`
and jmap-client's are the older glob-heavy style (`"**/*.toml"`, `"**/*.json"`, `src/**`,
`precedence = "closest"`); the dotNet form is newer and is the one to copy. pisati adds precise
annotations for generated code (sqlc, templ output), test fixtures without comment syntax, and
third-party files with their own licences (`LicenseRef-...`, `OFL-1.1-RFN`, `MIT AND Apache-2.0`).

For Rust and C++ (verified in `fsfe/reuse-tool` `src/reuse/comment.py`, v6.3.0, today):
`.rs` -> C++ style (`//`), `.cpp` -> `//`, `.hpp` -> `//`, `.h` -> C style (`/* ... */`, so the two
header lines would be written inside a block comment unless the tool is asked for a different
style; `reuse lint` accepts either), `.cmake` -> `#`, `CMakeLists.txt` -> `#`, `.toml` -> `#`,
`.yml/.yaml` -> `#`, `.qrc` and `.ui` -> HTML comment, `.qml` and `.ts` -> `//`, `.pro` -> `#`,
`.md` -> HTML comment, `.json` -> **uncommentable**, `.svg` -> uncommentable, and **`Cargo.lock` ->
uncommentable** (a named entry in `FILENAME_COMMENT_STYLE_MAP`). So `Cargo.lock`, `*.json`, and any
generated file (CXX-Qt output, moc output, `build.rs` output under `target/` is not tracked) need an
annotation, or a `.license` sidecar. Cargo rewrites `Cargo.lock` whole, so a hand-added header would
not survive. REUSE spec 3.3 is the current one (reuse-tool prints "compliant with version 3.3");
`reuse` 6.3.0 was released 2026-10-30, and its 6.3.0 changelog includes `.slnx` and `tsconfig.json`
and a fix to `reuse download` (a URL change that breaks `reuse download` on older releases).
`fsfe/reuse-action` is at v6.0.0 (2025-10-06, a Docker action, so slower and not a mise-pinned tool;
the owner's newer repositories use `reuse lint` through mise instead).

## A.8 Fast and slow tests, fuzzing, integration: triggers

- **jmap-client** (cleanest model). `ci.yml` runs on every push and pull request and runs only the
  fast tests (the commit "ci: run only fast tests on push and PR, the rest on request", 2026-12-04).
  Three further workflows are `on: workflow_dispatch` only, each `permissions: contents: read`:
  `slow-tests.yml` (`just test-slow-decode`), `integration.yml` (starts Stalwart, James and Cyrus with
  `docker compose` profiles, `just jmap-up`, `just test-integration`, dumps container logs `if:
  failure()`), `fuzz.yml` (inputs `target` and `seconds`; empty target runs the fixed short
  `just fuzz-ci`; inputs go through `env:` and are validated by regex before reaching `just`:
  `[[ $TARGET =~ ^[a-z0-9_]+$ ]]`, because "the recipe splices both values into its own script").
- **pisati**: `fuzz.yml` and `browser.yml` are dispatch-only. `fuzz.yml` shards 83 targets into 5
  jobs, `timeout-minutes: 240`, `concurrency: cancel-in-progress: false`, uploads failing inputs as
  `fuzz-failures-<i>` with `if: ${{ failure() }}`, `retention-days: 7`, `overwrite: true`. CLAUDE.md:
  "Run `just fast` and `just static` before every commit. Run `just ci` and `just slow` before every
  push"; the slow group is `testtier.Slow(t)` tests, fuzzing, acceptance and browser suites; recipe
  `slow TIME="30s"` runs them in order. `just fast` pipes test JSON to `go run ./cmd/testtimes` (a
  timing report, the model for the "time budget for the fast group" check).
- **dotNet**: no slow group yet; the AOT publish and run is in the gate on all six platforms.
- None of these runs slow tests on a schedule. pisati's `build.yml` has a daily cron slot for the
  full check "because something outside this repository can change".

## A.9 Platforms and runner labels in the owner's workflows

dotNet matrix (all measured green on 2026-12-05): `ubuntu-26.04`, `ubuntu-26.04-arm`, `windows-2025`,
`windows-11-arm`, `macos-26-intel`, `macos-26`. `docs/ANALYZER-CONFIG.md` reports `jdx/mise-action`
installing the pinned SDK and `just` on all six including `windows-11-arm` ("no fallback was
needed") and that recipes run under Git Bash on both Windows runners. Install times: 13 to 14 s
Linux, 29 s macOS arm64, 40 s macOS Intel, 32 s Windows x64, **110 s Windows arm64**. Per-platform
mise sha256 values sit in the matrix. This is the evidence that mise itself works on all six; mise's
Rust backend on those runners has not been tried by the owner.

## A.10 Agent instruction files, as the owner does them

- dotNet: `AGENTS.md` is canonical; `CLAUDE.md` is a **symlink** to it (`CLAUDE.md -> AGENTS.md`).
- zganda (current): `CLAUDE.md` is canonical (1.2 KB); `AGENTS.md -> CLAUDE.md` symlink. The direction
  is the reverse of dotNet's.
- jmap-client: `AGENTS.md -> CLAUDE.md`, 25 KB. pisati: only `CLAUDE.md`, 31 KB (no AGENTS.md).
  deerlab: `AGENTS.md` canonical (17.7 KB), `CLAUDE.md` a 426-byte **stub** whose last line is
  `@AGENTS.md`.
- The commit-message and no-PR-attribution blocks are identical in zganda and pisati CLAUDE.md
  (`## CRITICAL: Git Commit Message Format`, two trailers, `git commit -S`). dotNet's AGENTS.md is the
  newer, fuller form (standing rules, "SPEC before PLAN", licences and headers, branch and PR
  workflow, commit rules with an example).
- dotNet AGENTS.md "Standing rules" to carry over: no rule is relaxed; no package adopted without
  approval; follow ARCHITECTURE.md; public API locked; "Run `just ci` before any claim that work is
  done, and read its output"; SPEC before PLAN, PLAN before code; one stage is one pull request,
  pushed once when complete.

## A.11 Other conventions seen

- `.gitattributes`: `* text=auto eol=lf` (dotNet and zganda, with a comment on why: Windows checkout
  builds the same bytes). zganda adds `*.png binary`.
- `.editorconfig`: `root = true`, utf-8, lf, 2-space indent, final newline, trim trailing whitespace
  (except `*.md`); a section per language. For this stack add `[*.{rs}]` indent 4, `[*.{cpp,h,hpp}]`
  per `.clang-format`, `[CMakeLists.txt]`, `[Makefile] tab`.
- `.gitignore`: first lines are the SPDX header; ignores `mise.lock`, `.claude/settings.local.json`,
  `.claude/worktrees/`, `.scratch/`, `.superpowers/`; zganda keeps `docs/superpowers/plans/` and
  `docs/superpowers/specs/` tracked and ignores the rest of `docs/superpowers/*`.
- `Brewfile`: SPDX header, then a comment "a record for developers: no recipe reads it" (zganda). It is
  **not** read by CI. Renovate has no Brewfile manager (B.1 decision 9), and Homebrew has no Intel
  Qt bottle (B.4).
- CODEOWNERS exists in pisati (`.github/CODEOWNERS`).
- `docs/ANALYZER-CONFIG.md` has a verification log with one row per measurement and a "planted
  violation" table, one of which is pushed once to the PR to show that CI fails; then the commit is
  dropped. The stage 6.0 design copies this standard.

---

# PART B. Research

## B.1 Recommendation table

| # | Decision | Recommendation | Version, date | Why (one line) |
|---|---|---|---|---|
| 1 | Runner labels | Linux x64 `ubuntu-26.04`, Linux arm64 `ubuntu-26.04-arm`, macOS x64 `macos-26-intel`, macOS arm64 `macos-26`, Windows x64 `windows-2025`, Windows arm64 `windows-11-arm` | Images: Ubuntu 26.04.1 (2026-11-22/29), macOS 26.7.2 (2026-11-30), Windows `windows-2025` is currently the VS 2026 image (2026-11-23) | The owner's six already work; all are free and unlimited for public repositories; never use the `*-vs2026` labels (deprecation began 1 Dec). |
| 2 | Qt 6.12 onto runners | `jurplel/install-qt-action` v4.5.0 with `aqtsource` pinned to an aqtinstall master commit that has Qt 6.12 support (`8e4ea786f8` merge of #1048, or later; HEAD today `4c759852b1`), `version: 6.12.1`, per-platform `arch` | action 2026-10-25; aqtinstall master 2026-11-22; Qt 6.12.1 2026-11-22 | Only route giving the same prebuilt Qt 6.12.1 on all six, anonymous, from `download.qt.io`; the released aqtinstall (3.3.0, 2025-06-02) cannot install Qt 6.11+ on Windows and lacks 6.12 extension handling. |
| 3 | Pin of the Qt version | One entry `QT_VERSION = "6.12.1"` in `mise.toml [env]`, next to `QT_MIN_VERSION`; the workflow reads it (`mise env`/`mise exec -- printenv`), a `just versions` check compares with CMake's `find_package(Qt6 6.12 REQUIRED)` floor, Renovate custom regex keeps it current from `qt/qtbase` tags | qt/qtbase `v6.12.1` | The owner's `[env]` version-registry pattern; Qt is not installable by mise. |
| 4 | Rust toolchain | Use the owner's registry: `rust = "1.100.1"` in `mise.toml` plus `rust-toolchain.toml` with the same channel (Renovate `rust-toolchain` manager keeps them in one group PR); in CI install with mise on Linux and macOS, and **measure** mise's Rust on both Windows runners before relying on it; fallback is the preinstalled rustup (`rustup toolchain install` from `rust-toolchain.toml`) | Rust 1.100.1 (2026-11-27); runners have 1.100.0 or 1.100.1 and rustup 1.29.3 | mise's `core:rust` is a rustup wrapper; every runner image already has rustup. |
| 5 | CMake, Ninja, just, reuse, linters | mise (`aqua:Kitware/CMake`, `aqua:ninja-build/ninja`, `aqua:casey/just`, `pipx:reuse`) with `install_args` listing only what each job needs | CMake 4.5.1 (runner 4.5.1; Windows x64 has 4.5.0), Ninja 1.13.2, just 1.59.0 | Same mechanism the owner measured on six runners; the runner images already carry CMake and Ninja, so the mise pin is for version agreement, not necessity. |
| 6 | clang-tidy | `pipx:clang-tidy` (PyPI wheels) on Linux x64/arm64 and macOS x64/arm64; on Windows use the runner's LLVM; one major version pinned and checked against the clang used for compilation | PyPI `clang-tidy` 23.1.6 (2026-11-30); runners: Ubuntu clang-tidy 20.1.8/21.1.8/22.1.2, Windows LLVM 20.1.8 (x64) and 22.1.8 (arm64) | No Windows arm64 wheel; Windows runners differ in LLVM major. |
| 7 | clazy | Linux (apt `clazy` 1.17 on Ubuntu 26.04 or a pinned build from `invent.kde.org/sdk/clazy` tag `v1.17.1`) and macOS (Homebrew `clazy` 1.17.1 with its `llvm`); **no prebuilt Windows arm64**; Windows is source-only | clazy 1.17.1 | Released as source only; depends on one matching LLVM. Which LLVM versions 1.17.x accepts was not verified. |
| 8 | Cargo caching | `Swatinem/rust-cache` v2.9.3 with `save-if: ${{ github.ref == 'refs/heads/main' }}` on `push` only; `cache-mode: read` on pull-request jobs is not needed (PR caches are scoped to the merge ref) but `cache-mode: none` on any job that holds secrets or `contents: write` | v2.9.3 (2026-10-20) | Still the standard; no successor found; zizmor models it as cache-aware. |
| 9 | C++ compile cache | Start with none; if the C++ build exceeds the budget use `hendrikmuhs/ccache-action` v1.2.27 (ccache from mise or the action) or sccache for both Rust and C++ | ccache-action 1.2.27 (2026-12-04); sccache 0.21.0 (2026-12-04) per tags; sccache-action v0.0.11 (2026-07-29) | The owner's own measurement was "no cache below three minutes"; measure the first build first. |
| 10 | mise in CI | `jdx/mise-action` v5.5.0 pinned by SHA, `version` pinned to a mise release, `sha256` per platform as dotNet does, or `MISE_VERSION` with a Renovate regex as pisati does | mise-action v5.5.0 (2026-12-01); mise 2026.12.4 (2026-12-06); the owner pins 2026.12.1 or .2 | Already measured on six platforms; mise-action also has a `min_version`, `minimum_release_age: 24h` default and a cache-retry budget. |
| 11 | Renovate | Self-hosted workflow with an organisation GitHub App, exactly as `divbast/ci` or deerlab (A.5); shared preset copied from `renovate-config/default.json` into the repository; `minimumReleaseAge: "3 days"` for outside code, 7 days for GitHub Actions if the deerlab policy is wanted | Renovate 45.16.2 (2026-12-06) in the owner's workflow 45.6.2 | Same behaviour as the owner's other repositories, one kill switch variable. |
| 12 | REUSE | `reuse` 6.3.0 via `pipx:reuse`; spec 3.3; two-line header form in every commentable file; `REUSE.toml` lists only `Cargo.lock`, `**/*.json` where uncommentable, generated files and documents | reuse 6.3.0 (2026-10-30) | Matches dotNet's newest form. |
| 13 | Probe workflow | `probe.yml` with `on: workflow_dispatch:` only, no `ref` input (run it with `gh workflow run probe.yml --ref <branch>`), `permissions: {}` plus `contents: read`, `persist-credentials: false`, `cache-mode: none`, no secrets, no environment, not named in the ruleset, same matrix as `ci.yml` | n/a | The branch's own copy of the workflow runs, so no checkout of an arbitrary ref and no injection surface. Details B.2. |
| 14 | Mirror for two languages | Keep the owner's recipe-level mirror (A.2) unchanged: it is language-blind because recipes hide the language; add two extensions (B.2 decision 8) | n/a | No published pattern improves on it; the closest alternative is "workflow only calls `just <gate>`". |
| 15 | Agent files | `AGENTS.md` canonical, `CLAUDE.md` a symlink to it (dotNet's form), kept short (target under 200 lines) | Claude Code 2.1.277 or later reads AGENTS.md directly when there is no CLAUDE.md | The owner's newest repository does this; Claude's documentation now supports it natively. |

## B.2 Alternatives (and when each wins)

### 1. Runners (verified today from the runner-images README and the GitHub docs)

Labels table (README main, 2026-12-07): Ubuntu 26.04 x64 `ubuntu-latest` or `ubuntu-26.04`; Ubuntu
26.04 arm64 `ubuntu-26.04-arm`; macOS 26 x64 `macos-26-intel` (also `macos-latest-large`,
`macos-26-large`); macOS 26 arm64 `macos-latest`, `macos-26`, `macos-26-xlarge`; Windows Server 2025
x64 `windows-latest`, `windows-2025`, `windows-2025-vs2026`; Windows 11 arm64 `windows-11-arm`,
`windows-11-vs2026-arm`; also `ubuntu-24.04(-arm)`, `ubuntu-22.04(-arm)`, `ubuntu-slim`, `macos-15`,
`macos-15-intel`, `xcode-27`.

- **Free for public repositories** (docs table "Standard runners for public repositories"): Linux x64
  4 CPU/16 GB, Linux arm64 4/16, Windows x64 4/16, Windows arm64 4/16, macOS Intel 4/14, macOS arm64
  3 (M1)/7 GB; "free and unlimited on public repositories". For private repositories the same labels
  are 2 CPU/8 GB and metered (except macOS). `ubuntu-slim` is a 1-CPU container with a 15-minute
  limit, not suitable for builds. Concurrency limits for free macOS jobs were not checked.
- **OS versions** (image readmes, read today). Ubuntu 26.04.1 LTS, kernel 7.0 (azure); macOS
  26.7.2 arm64 image 20261130; macOS 26.6.1 Intel image 20260824 (**the Intel image has had no new
  deployment since August**, runner-images issue #15465 opened 2026-12-06, so toolchains there lag:
  Rust 1.98.0, CMake 4.4.2, Homebrew 6.0.18); Windows Server 2025 build 10.0.26100 with Visual
  Studio Enterprise 2026 18.12 (MSVC 14.52); Windows 11 arm64 build 10.0.26200 with the same Visual
  Studio.
- **Preinstalled** (identical on the readmes read): Ubuntu x64 and arm64: GCC 13.4/14.3/15.2, Clang,
  clang-format and **clang-tidy** 20.1.8, 21.1.8, 22.1.2, CMake 4.5.1, Ninja 1.13.2, Rust 1.100.0 (x64)
  and 1.100.1 (arm64), rustup 1.29.3, Git 2.56.1, Homebrew (Linuxbrew) 7.0.15/7.0.17, vcpkg, Python
  3.14.4. macOS arm64: Apple clang/LLVM 21.0.0, Homebrew LLVM 20.1.8 (`llvm@20`; **this includes
  clang-tidy only if the Homebrew package does; the readme does not list it, measure**), Homebrew
  GCC 13/14/15, Xcode 26.6 (default), 26.5, 26.4.1 and more, pkgconf 3.0.11, CMake 4.5.1, Ninja 1.13.2,
  Rust 1.100.1, vcpkg. Windows x64: LLVM 20.1.8, gcc 15.2.0, CMake 4.5.0, Ninja 1.13.2, Rust 1.100.0,
  Python 3.12.10, Chocolatey, vcpkg. Windows arm64: LLVM 22.1.8, gcc 14.2.0, CMake 4.5.1, Ninja
  1.13.2, Rust 1.100.0, Python 3.13.17; the arm64 readme also lists `cargo-audit` and `cargo-outdated`.
  **No Qt is preinstalled on any image** (grep of all six readmes: no hit).
- **Deprecations** (read today). (a) Issue #15373 (2026-11-20): the labels `windows-2025-vs2026` and
  `windows-11-vs2026-arm` begin deprecation on 2026-12-01; migrate to `windows-latest`,
  `windows-2025`, `windows-11-arm`. A maintainer comment of 2026-12-03 says the "Visual Studio 2027"
  naming came from a rebrand Microsoft then paused; the product stays Visual Studio 2026. A reported
  side effect: `clang-cl` on `windows-2025` fails with STL1000 because the MSVC STL 14.52 requires Clang
  22 and the x64 image carries LLVM 20.1.8 (issue #15367). Relevant if C++ is built with clang-cl.
  (b) Issue #15456 (2026-12-03): **macOS 15 images (Intel and arm64) deprecate on 2027-08-02 and are
  retired on 2027-11-29**, with brownouts in November 2027. macOS 26 labels are not affected. (c) No
  retirement date for `macos-26-intel` was found, but Apple dropped Intel in macOS 27 and Homebrew
  stopped building Intel bottles (B.4). Expect `macos-26-intel` to be the last Intel runner and the
  Intel image to be stale. (d) `ubuntu-latest` already means 26.04.
- **actionlint knows the labels?** Latest actionlint is still v1.7.12 (2026-03-30); its `main`
  `rule_runner_label.go` (read today) knows `windows-latest`, `windows-2025`, `windows-2025-vs2026`,
  `windows-2022`, `windows-11-arm`, `ubuntu-slim`, `ubuntu-24.04(-arm)`, `ubuntu-22.04(-arm)`,
  `macos-26`, `macos-26-intel`, `macos-26-xlarge`, `macos-26-large`, `macos-15*`, `macos-14*`.
  **It does not know `ubuntu-26.04`, `ubuntu-26.04-arm`, `windows-11-vs2026-arm` or `xcode-27`.**
  The upstream PR "Support ubuntu-26.04" (#743) is open, its last commit on main is April 2026. So
  the owner's `.github/actionlint.yaml` with the two `ubuntu-26.04*` labels remains required, and
  `windows-2025` and `windows-11-arm` and `macos-26-intel` need nothing.

Alternatives: `ubuntu-24.04` (Qt 6.4 in apt, nothing newer; wins only for a glibc-oldest build);
`ubuntu-latest`/`macos-latest`/`windows-latest` float and break builds (the hermes commit quoted in
#15373 shows both Windows and Linux breakage from floating labels); larger paid runners; self-hosted
arm64 (project memory says arm64 OrbStack VMs are approved for local testing only).

### 2. Qt 6.12 onto the runners

Facts verified today:

- Qt 6.12 LTS is released; **6.12.1 is out (2026-11-22)** (qt.io blog). Open-source binaries are on
  `download.qt.io/online/qtsdkrepository/<host>/desktop/qt6_6121/`: I listed it with unauthenticated
  `curl`: `linux_x64` (`linux_gcc_64`), `linux_arm64` (`linux_gcc_arm64`), `mac_x64` (`clang_64`,
  universal, serves Intel and Apple silicon), `windows_x86` (`win64_msvc2022_64`,
  `win64_mingw`, `win64_llvm_mingw`, `win64_msvc2022_arm64_cross_compiled`) and `windows_arm64`
  (`win64_msvc2022_arm64`, native). The repository answers HTTP 200 anonymously: **no Qt account or
  login is needed for these**, which is what aqtinstall uses; the official online installer does need
  an account. 6.12 is an LTS whose maintenance binaries after the open-source cycle go to commercial
  licensees only (endoflife.date/qt text); source packages and the `6.12.x` patch releases so far
  are public. Licence consequence for GPL-3.0-only code: Qt is available under GPL-3.0 (Homebrew's
  licence field lists it); there is no reason to pay.
- `jurplel/install-qt-action` v4.5.0 (2026-10-25). Its default backend is **aqtinstall 3.3.0** (code
  comment cites v3.3.0). aqtinstall's latest **release** is v3.3.0 (2025-06-02); `master` is 180
  commits ahead, with host `linux_arm64` and `windows_arm64` support in `metadata.py`, and PR #1048
  "Qt 6.12 compatibility" (independently versioned extensions like `qtpdf@6.140.0`, iOS
  architectures) merged 2026-11-22. A discussion in that PR is "is aqtinstall just dead atp?", and
  install-qt-action issue #374 (open) says Qt 6.11+ fails on Windows with the released backend; the
  maintainer's answer is to set `aqtsource: git+https://github.com/miurahr/aqtinstall.git@<sha>`.
  Qt WebEngine and Qt PDF are separate "extensions" with their own version numbers from 6.12 (not
  needed for a mail client unless HTML rendering uses WebEngine: ARCHITECTURE decisions on rendering
  were not read for this task).
- Supply chain: `aqtsource` with a full 40-character SHA is a pinned install of unreleased code (not
  a PyPI release, so pip's hash checking does not apply); Renovate cannot update that string
  automatically except by a custom regex. The `naqt` alternative (jdpurcell, C#, release
  v2026-11-26.30237db, 3 stars) is the same author's implementation of the same repository layout;
  not recommended.
- Distribution packages: Ubuntu 26.04 `qt6-base` **6.10.2+dfsg-7** (Launchpad, today); 25.10 has
  6.9.2, 25.04 6.8.3, 24.04 6.4.2. All below the 6.12 floor. Debian and Fedora were not checked. So
  apt cannot satisfy the floor.
- Homebrew `qtbase`/`qt` 6.12.1 (formulae.brew.sh): bottles exist for `arm64_golden_gate` (macOS 27),
  `arm64_tahoe`, `arm64_sequoia`, `arm64_linux`, `x86_64_linux`. **There is no x86_64 macOS bottle**:
  Homebrew moved Intel macOS to Tier 3 "as of September 2026", no new bottles, "updated formulae may
  build from source" (docs.brew.sh/Support-Tiers). So on `macos-26-intel` a `brew install qtbase`
  would compile Qt from source for hours. On arm64 macOS and on Linux (both architectures) Homebrew
  works and is current, but it floats to the newest 6.12.x unless a versioned formula or tap pin is
  used, so it cannot honour an exact pin.
- vcpkg: `qtbase` 6.12.0 port-version 1 (master, today); builds from source, ten-plus minutes to
  hours per triplet, needs binary caching; `lukka/run-vcpkg` v11.6 (2026-04-23). Conan: `qt` recipe
  includes 6.12.0 (config.yml read), also from source; Conan 2.35.0. Source builds produce the exact
  configuration the project wants (static or shared, chosen features) and are the right answer if
  prebuilt Qt cannot be used, at the price of CI time and a cache that is itself a trust object.
- Building Qt from source with an `actions/cache`: possible (about 30 to 90 minutes per platform
  for qtbase only); the cache key is the Qt tag plus configure flags plus compiler; zizmor's
  `cache-poisoning` audit applies; not recommended while a trusted binary exists.

Ranking for six platforms: (1) install-qt-action with pinned aqtsource (the same Qt 6.12.1 binaries,
same layout, on all six; needs one SHA that Renovate cannot move without a custom manager); (2) for
Linux and macOS arm64 only, Homebrew, with floating version; (3) vcpkg or Conan or a source build if the
Qt binary is later found unsuitable (for instance if `-Werror` and sanitizer builds need a Qt built
with sanitizers, which no prebuilt Qt offers). Direct download of the `.7z` archives with a checksum
pinned in the repository is a fourth option giving full control and no Python or aqt dependency, but
it re-implements aqtinstall's dependency resolution; not recommended.

What pins it: `mise.toml [env] QT_VERSION = "6.12.1"` (the registry pattern; zganda already has
`QT_MIN_VERSION = "6.12"`); the workflow passes `version: ${{ env.QT_VERSION }}` (read with
`mise env --json` or exported through a first step); CMake's `find_package(Qt6 6.12 REQUIRED ...)`
and a `just versions` recipe that fails unless the mise value is at or above the CMake floor.
Renovate custom regex (decision 5 in B.1 list, B.2 below). CXX-Qt locates Qt through `qmake` on `PATH`
or `QMAKE`, so the install step must export the Qt `bin` directory; install-qt-action sets
`QT_ROOT_DIR`, `QT_PLUGIN_PATH`, `Qt6_DIR` and prepends `bin`: its README lists them (recalled from
the README grep for `qt-host-path`; the full output list was not re-read).

### 3. Rust, CMake, Ninja, clang-tidy, clazy and mise

- **mise's Rust**: `core:rust` runs rustup, "downloads `rustup-init` from `sh.rustup.rs`
  (`win.rustup.rs` on Windows)", sets `RUSTUP_TOOLCHAIN`, reads `rust-toolchain.toml` when
  `idiomatic_version_file_enable_tools rust` is set (docs, today), supports `components`, `profile`
  and `targets`, and reuses an existing rustup under `~/.rustup` and `~/.cargo`. Windows arm64
  is not mentioned in the page; `rust.default_host` exists to force a triple. The runner images
  already have rustup on all six, so mise should find and reuse it. **Not measured on any runner.**
  `rustup-init` for `aarch64-pc-windows-msvc` exists upstream (recalled). The owner's mise on
  `windows-11-arm` ran dotnet and aqua tools, not Rust.
- `dtolnay/rust-toolchain`: last release `v1` 2022-07-15, but its repository received a merge on
  2026-11-15; it is a branch-per-toolchain action selected by ref (e.g. `@1.100.0`), which fights
  pinact's "pinned SHA with a version comment" rule because the ref is the toolchain, not an action
  version. `actions-rust-lang/setup-rust-toolchain` v2.0.1 (2026-11-02) wraps it and also caches
  (cache poisoning surface). A plain `rustup toolchain install` step from `rust-toolchain.toml`
  needs no third-party action and works on every runner; this is the lowest-supply-chain option and
  I would use it if mise's Rust misbehaves.
- CMake and Ninja: aqua packages `Kitware/CMake` (backends `aqua:Kitware/CMake`, `vfox:...`) and
  `ninja-build/ninja` are in mise's registry (read today). Both are preinstalled on every runner,
  so a pin is a policy choice, not a necessity. Note the Windows x64 image has CMake 4.5.0 and the
  Intel macOS image 4.4.2, below arm64's 4.5.1: a pinned mise CMake removes that difference.
- Other Rust tools via aqua: `cargo-nextest`, `cargo-deny`, `cargo-audit` are in the registry
  (`aqua:nextest-rs/nextest/cargo-nextest`, `aqua:EmbarkStudios/cargo-deny`,
  `aqua:rustsec/rustsec/cargo-audit`); `clang-format` has backends `conda:clang-format` and
  `asdf:mise-plugins/mise-llvm`; jmap-client got a "byte-identical binary" with `pipx:clang-format`
  23.1.5 for the reason in its mise.toml comment.
- **clang-tidy**: `pipx:clang-tidy` 23.1.6 (PyPI, 2026-11-30). Wheels: macOS x86_64 and arm64, Linux
  x86_64 and aarch64 (manylinux 2.28), Windows `win_amd64` and `win32`. **No Windows arm64 wheel**
  (sdist only). Alternatives: runner clang-tidy on Ubuntu (three majors installed), Homebrew `llvm`
  23.1.7, the Windows runner's LLVM (20.1.8 on x64, 22.1.8 on arm64). The project rule that every
  check of every analyser is on makes the **clang-tidy major version** part of the pin; analysing with
  a tidy newer than the compiler works but gives different warnings.
- **clazy**: tags up to `v1.17.1` on `invent.kde.org` (GitHub `KDE/clazy` mirror has tags only, no
  releases, last commit 2026-12-02); Ubuntu 26.04 packages 1.17-2; Homebrew formula `clazy` 1.17.1
  has bottles for arm64 macOS 26/27 and Linux but not Intel macOS, depends on Homebrew `llvm` (23.1.7
  today) and `coreutils`; Windows: README documents a build from source with MSVC and a
  `clazy-cl.bat`. **No version of clazy was verified against LLVM 22 or 23**; clazy has historically
  supported only a window of LLVM majors. Measure on a build.
- **mise-action** (v5.5.0, action.yml read today): inputs include `version`, `sha256`, `install_args`,
  `cache`, `cache_save`, `cache_key`, `working_directory`, `min_version`, `minimum_release_age`
  (default 24 h), `install`, `experimental`. With a lock file present it adds `--locked`. mise's own
  documentation (security page) lists the verification each backend performs: the `aqua:` backend
  checks checksums, cosign and minisign signatures, SLSA provenance and GitHub artifact attestations
  "as the aqua registry declares them"; `github:` checks GitHub artifact attestations when published.
  The owner's note about uv 0.13.7 shows this check can reject a tool; the answer was to hold the pin,
  not disable verification.

### 4. Caching

- `Swatinem/rust-cache` v2.9.3: key includes rustc version, hashes of `Cargo.toml`, `Cargo.lock`,
  `rust-toolchain*` and `.cargo/config.toml`; `save-if` expression; `cache-bin`, `workspaces`,
  `lookup-only`. Must run after the toolchain is selected. It caches `target/` and `~/.cargo`
  registry. With CXX-Qt the C++ objects under CMake's build directory are not covered.
- sccache (0.21.0 tag today; `mozilla-actions/sccache-action` v0.0.11): one cache for Rust and C++,
  GitHub cache backend via `SCCACHE_GHA_ENABLED` and `ACTIONS_RESULTS_URL`/`ACTIONS_RUNTIME_TOKEN`;
  wraps `rustc` (`RUSTC_WRAPPER`) and the C++ compiler launcher. Incremental compilation must be off
  for it to hit.
- ccache: `hendrikmuhs/ccache-action` v1.2.27 (2026-12-04); mise has `ccache` through
  `github:ccache/ccache`.
- GitHub cache facts verified today (docs.github.com dependency-caching reference): 10 GB per repository
  default; entries unused for 7 days are removed; 200 uploads and 1500 downloads per minute per
  repository; cache contents are unsigned. Only `push`, `workflow_dispatch`, `repository_dispatch`,
  `delete`, `registry_package`, `page_build` and `schedule` can write to the default branch's scope; other
  triggers get read-only access there. `pull_request` caches are scoped to the merge ref and cannot be
  restored by the base branch. `cache-mode` is the new least-privilege key (A.6).
- zizmor `cache-poisoning` (docs, today): flags (1) reads from caches in release workflows and (2)
  cache writes via privileged triggers with `cache-mode: write` or `write-only` (the second from
  v1.31.0). It lists `Swatinem/rust-cache`, `actions/setup-*` with cache and `astral-sh/setup-uv`
  among the cache-aware actions. Advice: `cache-mode: none` in release workflows. The owner's CI has no
  release workflow yet; when one is written it should set `cache-mode: none`.
- Owner's measured baseline: dotNet decided "no cache" because every restore took under 90 s. A
  Rust-plus-Qt-plus-sanitizer build on Windows arm64 will not be that fast; decide after the first
  clean-run timings (B.3).

### 5. Renovate coverage for this stack (verified from the Renovate source today, v45.16.2)

Managers that exist (`lib/modules/manager`): `mise`, `cargo`, `rust-toolchain`, `github-actions`,
`conan`, `homebrew`, `pre-commit`, `pep621`, `git-submodules`, `devcontainer`, `custom` (regex and JSONata).
**No manager exists for CMake `FetchContent` or `ExternalProject`, for a `Brewfile`, or for vcpkg**.

| File | Manager | Notes |
|---|---|---|
| `mise.toml` `[tools]` | `mise` | Reads `tools` and `tasks.*.tools`, remote includes with SHA comments; has built-in lookups for `rust`, `ccache`, `clang-format`, `jq`, `actionlint`, `shellcheck`, `uv`..., and for `aqua:`, `github:`, `cargo:`, `npm:`, `pipx:`, `gem:`, `spm:` backends. `aqua:` packages whose tags have a prefix need `extractVersion` (the owner's `jq` rule). Lookups on GitHub for an org with an IP allow list fail (the trivy rule). `mise.lock` is understood by the manager, but the owner ignores it. |
| `rust-toolchain.toml` | `rust-toolchain` | Handles `1.90.0 -> 1.91.0`, ranges, nightlies; `rangeStrategy: pin` turns `stable` into a version. A `rust` entry in `mise.toml` takes precedence over toolchain files when Renovate picks the `rust` constraint for `cargo`, mirroring mise. |
| `Cargo.toml`, `Cargo.lock` | `cargo` | Default `rangeStrategy` `update-lockfile`: most updates change only `Cargo.lock`; uses the Rust version pinned in the nearest `rust-toolchain(.toml)` as its constraint (only if a version, not a channel). Has its own `minimum-release-age` support for crates (`minimum-release-age.ts` in the manager). |
| `.github/workflows/*.yml` | `github-actions` | Digests: preset `helpers:pinGitHubActionDigests` (also `...ToSemver` writes the `# vX.Y.Z` comment). |
| `MISE_VERSION: ...` or `QT_VERSION` in a workflow | custom regex | Preset `customManagers:githubActionsVersions` handles `# renovate: datasource=... depName=...` followed by `NAME_VERSION: value` in workflow files. |
| `[env]` entries of `mise.toml` (for example `QT_VERSION = "6.12.1"`, `NPH_VERSION`) | custom regex | Write a `customManagers` entry with `managerFilePatterns: ["/(^|/)mise\\.toml$/"]`, a `matchStrings` that reads a `# renovate: datasource=github-tags depName=qt/qtbase extractVersion=^v(?<version>.+)$` comment on the line above `QT_VERSION = "(?<currentValue>[0-9.]+)"`. Untested here. |
| CMake `FetchContent_Declare(... GIT_TAG v1.2.3)` | custom regex | `matchStrings` over `CMakeLists.txt` and `*.cmake` reading `GIT_REPOSITORY` and `GIT_TAG`; `datasourceTemplate: github-tags` or `git-tags`. Recommend a pinned commit plus a version comment like actions. |
| `Brewfile` | none | Homebrew manager reads only `Formula/*.rb` of a tap. A Brewfile pins no versions anyway; it is a record (the owner's own comment). Do not try to manage it. |
| Qt itself | custom regex | Datasource `github-tags` on `qt/qtbase` (verified today: tags `v6.12.1`, `v6.12.0`, `v6.12.0-rc1`..., not archived); use `versioning: semver` and restrict to stable. |

Lock-file maintenance: `lockFileMaintenance: { enabled: true, schedule: [...] }` applies to `Cargo.lock`
through the `cargo` manager (recalled, not re-checked in docs). Minimum release age and supply chain
in 2026 (verified in the owner's configuration and the Renovate source): `minimumReleaseAge`,
`minimumReleaseAgeBehaviour: "timestamp-optional"` (needed for Docker registries without timestamps),
the `security` preset family contains per-ecosystem `minimumReleaseAge` presets (for npm at least; the
preset file defines `MinimumReleaseAgeDatasource` entries), cargo's own handler in the manager
directory, security updates not held, `dependencyDashboardApproval`, `postUpgradeTasks` with
`allowedCommands` set only at the self-hosted level (as the owner does) so a repository cannot widen
it. For a first-party cooldown on GitHub actions, pinact also has `--min-age`.

### 6. REUSE: see A.7. Alternatives: `.license` sidecar files per file, or `.reuse/dep5` (deprecated in
favour of `REUSE.toml`; recalled). `reuse annotate --style` can force `cpp` or `c` for `.h`.

### 7. The on-request probe workflow

Cleanest form (design, not published practice; the GitHub documentation page for manual runs was not
re-fetched, so statements about file location are recalled):

```yaml
name: probe
on:
  workflow_dispatch:        # no inputs: the branch to build is the branch you dispatch on
permissions: {}
concurrency: { group: probe-${{ github.ref }}, cancel-in-progress: true }
jobs:
  probe:
    strategy: { fail-fast: false, matrix: { include: [ ...the four or six platforms... ] } }
    runs-on: ${{ matrix.runner }}
    cache-mode: none
    permissions: { contents: read }
    steps:
      - uses: actions/checkout@<sha> # vX
        with: { persist-credentials: false }     # checks out the dispatched ref
      - uses: jdx/mise-action@<sha> # v5.5.0
        ...
      - run: just gate        # the same private list as `ci`, per platform, no mirror requirement
```

- Run it with `gh workflow run probe.yml --ref scratch/x`, or the Actions tab's branch selector. The
  workflow that runs is **the file as it is on that ref**, so a scratch branch can edit the workflow
  to probe something (a new Qt install step) without touching main. GitHub needs a file of that name
  to exist on the default branch for the dispatch to be offered (recalled); to be verified on the
  repository.
- A `ref` input plus `actions/checkout` `ref: ${{ inputs.ref }}` is the alternative the brief
  mentions. It is worse: the workflow file stays main's, the ref is user text going into a step (zizmor
  `template-injection` if it is used in `run:`), and it can check out another person's fork branch
  if the input is abused. If an input is kept, pass it through `env:` and validate with a regex, as
  jmap-client's `fuzz.yml` does (`^[a-z0-9_]+$`).
- Not a required check: dispatch runs attach to no pull request and have no check-run on the PR
  head, so a ruleset naming only `required` is never blocked by it; also leave it out of the
  `required` job's `needs` and out of the `mirror` check (`mirror` reads only the `ci` lists and
  `ci.yml`; if the probe is to be held to the same rule, a second `mirror` call can read `probe.yml`).
- Security: `permissions: {}` plus `contents: read`; no secrets and no `environment:`; the person who
  dispatches needs write access and can already push a branch; `persist-credentials: false`;
  `cache-mode: none` because a probe on a scratch branch should neither restore nor seed caches (it
  is trusted, but its caches would still be keyed to the branch); a `timeout-minutes` on each job;
  pin every action by SHA; run under actionlint and zizmor as any workflow. Do not use
  `pull_request_target` or `workflow_run` to build a branch.
- The owner's design (stage 6.0) says "an on-request probe workflow that builds a scratch branch on the
  same four": the matrix in `probe.yml` should be the same data as `ci.yml`'s, copied (YAML anchors
  do not cross files; a reusable workflow `workflow_call` holding the matrix and the steps is the way to
  have one copy, at the cost of a `job.workflow_*` indirection that actionlint 1.7.12 does not
  understand: the owner's actionlint config already carries two ignore regexes for exactly that).

### 8. A "mirror" check for a two-language gate

No published pattern for proving that a workflow runs every recipe of a local gate was found; the
search returned only the weaker patterns:

- "CI calls `just ci`" (one step), so drift is impossible by construction (commits in `tilezz`,
  `qfixed`, `nucleus-rs`: the workflow "does not re-implement the gate, it delegates to the
  justfile"). It loses per-step timing and per-recipe annotations, and cannot run `_checks` once and
  `_gate` per platform, which the owner needs. It can be recovered with a `just --summary` step and
  `$GITHUB_STEP_SUMMARY`, or by calling `just _checks` and `just _gate` as two steps.
- A nix devshell wrapper (`nix develop -c just ci`) for the same purpose; the owner uses mise instead.

The owner's `mirror` (A.2) is already language-blind: the recipes `fmt-check`, `clippy`, `cargo-deny`,
`cmake-build`, `ctest`, `clang-tidy` are all just names in `_gate`. A two-language gate adds three
situations, with my suggested extensions (not published practice):
1. Recipes that run only on some platforms (a sanitizer build on Linux only; clazy not on Windows).
   Make that a third private list (`_gate_linux`), mirrored into a job `gate-linux`, so the list
   names the job.
2. **Reverse direction**: also fail when `ci.yml` has a `run: just <name>` step in a mirrored job
   that is in no list, and when it has any `run:` that is not `just`, other than a short allow-list
   (the worktree check). This stops a step being added to CI alone. Same `just --dump --dump-format
   json` source.
3. **Matrix agreement**: compare the workflow's `matrix.include[].runner` values to a list in the
   justfile or `mise.toml` (for example `PLATFORMS`), so the six or four platforms the design names
   are the ones CI runs. `yq` (mise `aqua:mikefarah/yq`) reads YAML properly instead of the `awk`
   regex; use it in a rewrite of `mirror` if the workflow grows beyond three jobs (the awk matches
   2-space-indented job keys; a different indentation breaks it silently, though a recipe missing
   from the job is always an error rather than a false pass).

### 9. Agent instruction files (verified today: code.claude.com/docs/en/memory)

- Claude Code **reads `AGENTS.md` directly when no `CLAUDE.md`, `.claude/CLAUDE.md` or
  `CLAUDE.local.md` exists** in the working directory or above (requires v2.1.277 or later; before
  v2.1.281 some sessions, such as Bedrock or telemetry-off, read only CLAUDE.md). If both exist,
  Claude reads `CLAUDE.md` only. The documented ways to share one file: a `CLAUDE.md` containing
  `@AGENTS.md` plus any Claude-specific text below it, or "if you don't need Claude-specific content,
  a symlink also works". A `CLAUDE.local.md` (personal, uncommitted) stops AGENTS.md being read
  unless the `Project instructions` setting (`/config`) is `claude-md-and-agents-md`.
- Size: "target under 200 lines per CLAUDE.md file"; imports do not reduce context cost; use
  path-scoped `.claude/rules/` for parts relevant to some files only. The owner's files exceed
  this (jmap-client 25 KB, pisati 31 KB); dotNet's AGENTS.md is 4.7 KB and is the model.
- Other tools: AGENTS.md (agents.md) is read by Codex, Cursor, Copilot and others; per a September
  2026 third-party guide Cursor, Windsurf and Cline added native support in June 2026.
- Recommendation: dotNet's direction (AGENTS.md canonical, `CLAUDE.md` symlink) because it is the
  neutral name and now works with Claude natively; zganda currently has the reverse direction and one
  of the symlink forms must change; a symlink does not survive a Windows checkout without
  `core.symlinks` (git on Windows creates a text file containing the target path unless
  developer mode or `core.symlinks=true`, recalled). Since this project builds on Windows, the
  `@AGENTS.md` stub (deerlab's form, 426 bytes) is more portable than a symlink. This is a choice
  for the owner (B.5).

## B.3 What must be measured on a build

1. mise's `rust` on `windows-2025`, `windows-11-arm`, `macos-26-intel` and the Linux runners: that it
   reuses the preinstalled rustup, honours `rust-toolchain.toml`, installs `rustfmt`, `clippy`,
   `llvm-tools`, and the time it takes. Fallback: `rustup toolchain install`.
2. `aqtsource` pinned to a master SHA: that it installs Qt 6.12.1 on all six, in how long, and that
   CMake and `qmake` (CXX-Qt) both find it. Windows arm64 `win64_msvc2022_arm64` with MSVC 14.52 (the
   Qt binary is built with MSVC 2022: ABI-compatible with 14.5x is the documented Microsoft promise;
   recalled).
3. Whether Qt 6.12's `clang_64` binary runs on `macos-26-intel` and the minimum macOS it targets.
4. Whether `clang-tidy` from the PyPI wheel, the Ubuntu packages, Homebrew `llvm` and the Windows
   runner LLVM give the same findings on the same sources. macOS runner clang-tidy availability.
   Whether `clazy` 1.17.1 builds against the chosen LLVM.
5. The `uv` 0.13.13 against mise 2026.12.x attestation check (dotNet had to hold uv at 0.13.7).
6. Clean-run timings per runner for: mise install, Qt install, `cargo build` and `cmake --build`
   with CXX-Qt, tests, clang-tidy, clazy. A second run with `rust-cache` or sccache to show what a
   cache saves; and the size of Qt (about 1 to 2 GB unpacked, recalled) against the 14 GB disk of
   the standard runners.
7. That the owner's `mirror` still works when the job list contains jobs with a `strategy.matrix`
   and `needs`, and the reverse check proposed in B.2.8.
8. Whether `zizmor --persona=auditor --no-config --no-ignores --strict-collection .` is clean on the
   probe workflow and on any workflow using `rust-cache`.
9. Whether `workflow_dispatch` can run `probe.yml` on a branch where the file exists but main lacks
   it (recalled that it cannot be listed); how the Windows `bash` shell handles `just` with
   `set shell := ["mise","exec","--","bash",...]`: dotNet shows it works.
10. Whether `divbast/ci` can be called from another organisation.
11. Homebrew Qt on arm64 macOS: which 6.12.x it floats to, and that it agrees with `QT_VERSION`
    (it will not, if Qt releases 6.12.2 before the pin moves).
12. Intel image staleness: re-read the readme of `macos-26-intel` after the next deployment.

## B.4 Known conflicts and pitfalls

- **Released aqtinstall cannot install Qt 6.11+ on Windows and has no Qt 6.12 extension handling**;
  install-qt-action defaults to it (issue #374, aqtinstall #1047/#1048, merged to master 2026-11-22,
  not released). `aqtsource` with a SHA is required. aqtinstall's last release is 18 months old and
  contributors ask whether it is dead (PR #1048 comments).
- **No Homebrew bottle for Qt on Intel macOS**, and Homebrew declared Intel Tier 3 from September
  2026 with removal of the ability to run Homebrew on Intel "in or after September 2027". So
  `macos-26-intel` must take Qt from `download.qt.io`, not from Homebrew; the owner's Brewfile
  record is arm64-only in effect. Also the Intel runner is the last: macOS 27 has no Intel support
  (Homebrew discussion #7044) and the image has not been rebuilt since August (#15465).
- **macOS 15 retirement 2027-11-29** (#15456); not a concern while using `macos-26*`.
- **Windows labels**: `windows-2025-vs2026` and `windows-11-vs2026-arm` are in deprecation; use
  `windows-2025` and `windows-11-arm` (the owner already does). `windows-2025` now serves VS 2026
  only: a hard-coded `Visual Studio 17 2022` CMake generator fails there (hermes commit quoted in
  #15373). Use `-G Ninja` with the developer environment, or `Visual Studio 18 2026`. CMake 4.5.0 on the
  x64 image and 4.5.1 on arm64: check that 4.5.0 knows the VS 2026 generator (it reported working
  for the hermes quote's other jobs, not verified).
- **clang-cl on `windows-2025` fails with STL1000** (needs Clang 22, image has 20.1.8; #15367).
  Use MSVC for C++ on Windows x64, or install LLVM 22 through mise or Chocolatey.
- **Windows arm64 has no PyPI `clang-tidy` wheel**, no prebuilt clazy, and a 110 s mise install in
  the owner's own measurement.
- **actionlint 1.7.12 does not know `ubuntu-26.04`, `ubuntu-26.04-arm`, `windows-11-vs2026-arm`,
  `xcode-27`**; the owner's `actionlint.yaml` already handles the first two; it also does not know the
  `job.workflow_*` context fields or `concurrency.queue`.
- **Ubuntu 26.04's Qt is 6.10.2** and `ubuntu-24.04`'s is 6.4.2: the apt route is closed by the 6.12
  floor. The Ubuntu 26.04 runner has system Qt headers only if installed; none is preinstalled.
- **`aqtsource` SHAs are not tracked by Renovate**; a stale pin silently keeps old aqtinstall. Add the
  custom manager or a monthly manual check, and record it in the verification log.
- **`Cargo.lock` cannot carry a REUSE header** (uncommentable in reuse-tool; Cargo rewrites it).
  Annotate it in `REUSE.toml`. Same for generated CXX-Qt files if they are tracked.
- **Renovate has no Brewfile or CMake manager**: the `Brewfile` will never get PRs, and a
  `FetchContent` pin needs a custom regex or it silently ages.
- **The mise `rust` pin and `rust-toolchain.toml` can disagree**; mise sets `RUSTUP_TOOLCHAIN`, which
  rustup ranks above the toolchain file (mise docs, today), so a stale `rust-toolchain.toml` is
  silently ignored inside `mise exec`, while IDEs and `cargo` outside mise obey it. Add a
  `versions` recipe (A.1).
- **zizmor and caches**: `Swatinem/rust-cache` and mise-action's own cache are cache-aware actions;
  in a future release workflow set `cache-mode: none`. In pull-request workflows no finding is
  expected.
- **Concurrency and required**: GitHub counts a skipped required check as passing; keep the owner's
  `if: always()` pattern.
- **Windows bash**: the owner relies on `defaults.run.shell: bash` (Git Bash) on Windows; line endings
  are held at LF by `.gitattributes` (`* text=auto eol=lf`).
- **Mise `MISE_AUTO_INSTALL: "false"` in platform jobs** so `mise exec` inside a recipe does not
  fetch tools the job deliberately did not install (dotNet).
- Windows Server 2025 build 10.0.26100 with Visual Studio 18.12 means Qt's `msvc2022_64` kit is a
  mismatch in name only; verify with a build (B.3 item 2).
- `reuse` 6.3.0 fixed a broken `reuse download` (URL change): older reuse cannot fetch licence texts.
- One more note: the `[tools]` list of dotNet has `uv` held back. If `pipx:reuse` is kept in zganda,
  the same issue may appear with uv 0.13.13; unverified.

## B.5 Choices that are the owner's

1. **Qt binary route**: pinned aqtinstall master SHA (recommended: only route working on all six), or a
   source build with a cache (reproducible, slow, and a cache is a trust object), or vcpkg or
   Conan. Also whether to accept an unreleased aqtinstall in a security-conscious repository.
2. **macOS Intel**: keep `macos-26-intel` in the gate (the stage design says Linux and macOS, each x64
   and arm64), knowing the image is stale, Homebrew is unusable there, Apple has dropped Intel, and
   the runner label has no announced retirement but a short remaining life. The owner could cap Intel
   as a probe-only platform later.
3. **Windows in the foundation stage**: the design names four runners for 6.0; the owner's other
   project proves six. Adding Windows now costs the clang-cl and VS 2026 issues above.
4. **mise or plain rustup for Rust in CI**. Single-registry elegance against one fewer moving part.
5. **mise pin form**: per-platform `sha256` in the matrix (dotNet; verifiable, but 6 hashes to update
   on every mise bump and not Renovate-managed) or `MISE_VERSION` in `env` with a Renovate regex
   (pisati; no hash).
6. **Cooldown policy**: 3 days for outside code (divbast default), 7 days for GitHub releases and
   actions (deerlab), or the owner's mixed policy. pinact's `--min-age` can enforce a cooldown on
   action pins in the `workflows` recipe.
7. **Compile cache**: none until measured (dotNet's answer), `rust-cache` only, or sccache for both.
8. **Where to run the C++ analysers**: on every platform or Linux only (the stage design says "each
   of the six", `ci` runs `_checks` once and `_gate` on all). clazy and PyPI clang-tidy do not exist
   for Windows arm64, so a pure "every analyser on every platform" rule cannot be met there
   without a source build; that is a rule 1-to-3 conflict for the owner to settle.
9. **AGENTS.md direction and link form**: AGENTS.md canonical with a `CLAUDE.md` symlink (dotNet),
   `CLAUDE.md` canonical with an `AGENTS.md` symlink (zganda today), or a two-line `@AGENTS.md`
   stub (deerlab; survives Windows checkouts).
10. **Renovate host**: self-hosted workflow in the repository (deerlab form, no shared-organisation
    dependency) or consume `divbast/ci` and `divbast/renovate-config` (shared, but a cross-organisation
    reference). Also the GitHub App: one new App or reuse of `divbast-renovate` (the App is installed
    per organisation; its key lives in a `renovate` environment per repository).
11. **Probe workflow reuses ci.yml's jobs through `workflow_call`** (one copy of the matrix; actionlint
    ignore regexes needed) or a copied matrix (two copies, no new tooling).
12. **`reuse` header form for Rust and C++**: the two-line `//` header with `Copyright (c) 2026 Aryan
    Ameri` (dotNet's form), or the `SPDX-FileCopyrightText` form (REUSE-canonical, and accepted
    by every tool). `.h` files will be written with `//` unless the tool is forced to the C style.

## B.6 Sources (all read 2026-12-07 unless stated)

Local files (all read): `dotNet-jmap-client-library/{mise.toml, justfile, .github/workflows/ci.yml,
.github/actionlint.yaml, REUSE.toml, AGENTS.md, .gitattributes, .gitignore, .editorconfig,
docs/superpowers/specs/2026-12-05-stage-01-foundation-design.md §8-§11 and §13, docs/ANALYZER-CONFIG.md
(timings and verification-log rows)}`; `divbast/pisati/{mise.toml, justfile, .github/workflows/{build,
fuzz,renovate,stall}.yml, renovate.json, REUSE.toml, CLAUDE.md}`; `divbast/ci/{just/common.just,
.github/workflows/{renovate,stall,lint}.yml, .github/actionlint.yaml}`; `divbast/renovate-config/
{default.json, mise.toml}`; `deerlab/{mise.toml, renovate.json, CLAUDE.md, .github/workflows/
{ci,renovate,stall}.yml}`; `jmap-client/{mise.toml, REUSE.toml, .github/workflows/{ci,fuzz,
integration,slow-tests}.yml}`; `zganda/{mise.toml, justfile, REUSE.toml, .gitignore, .gitattributes,
.editorconfig, Brewfile, README.md, CLAUDE.md, docs/superpowers/specs/2026-12-07-umbrella-design.md
(#### 6.0 Foundation)}`. `ARCHITECTURE.md` and the rules 1 to 3, 5, 8, 17 were only skimmed (headings
and the 6.0 text), not read in full.

Web:
- https://raw.githubusercontent.com/actions/runner-images/main/README.md (labels, policy)
- https://docs.github.com/en/actions/reference/runners/github-hosted-runners (specs, free for public)
- Image readmes: `.../images/ubuntu/Ubuntu2604-Readme.md`, `Ubuntu2604-Arm64-Readme.md`,
  `images/macos/macos-26-arm64-Readme.md`, `macos-26-Readme.md`, `images/windows/Windows2025-VS2026-Readme.md`,
  `Windows11-VS2026-Arm64-Readme.md` (raw.githubusercontent.com/actions/runner-images/main/...)
- https://github.com/actions/runner-images/issues/15373 (VS 2026 labels), /15456 (macOS 15 retirement),
  /15465 (Intel image outdated), /15367 (clang-cl, cited in comments, not opened)
- https://github.com/rhysd/actionlint (`rule_runner_label.go` on main, issues #743 and #711; latest
  release v1.7.12, 2026-03-30)
- https://github.com/jurplel/install-qt-action (v4.5.0; README; issue #374)
- https://github.com/miurahr/aqtinstall (tags, `master` 4c759852b1, PR #1048, issue #1047, #1024);
  https://pypi.org/pypi/aqtinstall/json (3.3.0, 2025-06-02)
- https://download.qt.io/online/qtsdkrepository/{linux_x64,linux_arm64,mac_x64,windows_x86,windows_arm64}/desktop/qt6_6121/
- https://www.qt.io/blog/qt-6.12.1-released (2026-11-22); https://endoflife.date/qt
- https://api.launchpad.net/1.0/ubuntu/+archive/primary (qt6-base per series, clazy 1.17-2)
- https://formulae.brew.sh/api/formula/{qtbase,qt,clazy,llvm,cmake,pkgconf}.json; https://docs.brew.sh/Support-Tiers;
  https://github.com/orgs/Homebrew/discussions/7044
- https://raw.githubusercontent.com/microsoft/vcpkg/master/ports/qtbase/vcpkg.json;
  https://github.com/conan-io/conan-center-index (recipes/qt/config.yml)
- https://mise.jdx.dev/lang/rust.html; https://mise.jdx.dev/security.html;
  https://github.com/jdx/mise (registry `rust.toml`, `cmake.toml`, `ninja.toml`, `ccache.toml`,
  `sccache.toml`, `clang-format.toml`, releases); https://github.com/jdx/mise-action (action.yml, v5.5.0 release notes)
- https://pypi.org/pypi/clang-tidy/json (23.1.6 wheels); https://github.com/KDE/clazy (README, tags)
- https://github.com/Swatinem/rust-cache (README, v2.9.3); https://github.com/mozilla-actions/sccache-action
  and https://github.com/mozilla/sccache (docs/GHA.md); https://github.com/hendrikmuhs/ccache-action;
  https://github.com/dtolnay/rust-toolchain
- https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching (cache-mode,
  trust model, limits); https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax
- https://docs.zizmor.sh/audits/ (cache-poisoning); https://docs.zizmor.sh/usage/
- https://github.com/suzuki-shunsuke/pinact (README, docs/update.md)
- https://github.com/renovatebot/renovate (lib/modules/manager/{mise,cargo,rust-toolchain,homebrew}/readme.md,
  manager list, `config/presets/internal/{custom-managers,helpers,security}.preset.ts`, release 45.16.2)
- https://github.com/fsfe/reuse-tool (comment.py, CHANGELOG v6.3.0); https://pypi.org/pypi/reuse/json;
  https://reuse.software/spec/ (links to 3.3)
- https://code.claude.com/docs/en/memory (AGENTS.md section, size guidance); https://agents.md/;
  third-party guides from the search results (augmentcode.com, betterclaw.io, 2026-09 to 2026-11)
  were only read as snippets and are not relied upon.
- Version lookups via the GitHub API on 2026-12-07: actions/checkout v7.0.1, actions/cache v6.1.0,
  actions/upload-artifact v7.0.2, actions/create-github-app-token v3.4.0, renovatebot/github-action
  v48.0.1, rust-lang/rust 1.100.1 (2026-11-27), CMake v4.5.1, Ninja v1.13.2, just 1.59.0, KDAB/cxx-qt
  v0.10.0 (2026-08-24), lukka/run-vcpkg v11.6, conan 2.35.0, betterleaks v1.10.1, zizmor v1.33.1,
  pinact v5.0.2.

Not verified: GitHub free-plan macOS concurrency; that `workflow_dispatch` needs the file on the
default branch to be offered; mise Rust on any Windows runner; clazy against LLVM 22 and 23;
Renovate `lockFileMaintenance` for Cargo in this version's documentation; which LLVM Homebrew's
clang-tidy on macOS runners ships; the Windows Git symlink behaviour (recalled); whether
`divbast/ci` is visible from outside its organisation.
