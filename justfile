# SPDX-License-Identifier: GPL-3.0-only
# SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

set shell := ["mise", "exec", "--", "bash", "-euo", "pipefail", "-c"]

# The gate's Cargo flags: the lock file is used as it stands, and every lint warning is an error.
# Everyday builds outside the recipes warn and do not fail.
cargo_gate := "--locked --config 'build.warnings=\"deny\"'"

# The gate's C++ flag: the shim's build script adds `-Werror` when it is set (crates/shim/build.rs).
gate_env := "ZGANDA_GATE=1"

# What Oxfmt formats: TypeScript, JSON, TOML and YAML; Markdown is left to review.
oxfmt_paths := "'**/*.ts' '**/*.json' '**/*.toml' '**/*.yml' '**/*.yaml'"

# Our QML: the window's and its Qt Quick tests.
qml_paths := "crates/shell/qml/*.qml crates/shell/tests/qml/*.qml"

# Lists the recipes.
default:
    @just --list

# Compares what the repository pins with what this host has; fails on any difference.
doctor:
    #!/usr/bin/env -S mise exec -- bash
    set -uo pipefail
    status=0
    qt="$(qmake -query QT_VERSION 2>/dev/null || true)"
    if [ "$qt" = "$ZGANDA_QT_VERSION" ]; then
        echo "Qt: ${qt} = ${ZGANDA_QT_VERSION}"
    else
        echo "Qt: host has '${qt:-none}', repository pins ${ZGANDA_QT_VERSION}"
        status=1
    fi
    if [ "$(uname -s)" = "Darwin" ]; then
        if [ -x /opt/homebrew/opt/llvm/bin/clang++ ] && [ "${CXX:-}" = /opt/homebrew/opt/llvm/bin/clang++ ]; then
            echo "clang: Homebrew's, ${CXX}"
        else
            echo "clang: Homebrew's llvm is missing or CXX does not point at it"
            status=1
        fi
    fi
    if kde="$(bun tools/kde.ts check 2>&1)"; then
        echo "KDE prefix: stamp current in ${ZGANDA_KDE_PREFIX}"
    else
        echo "${kde}"
        status=1
    fi
    exit "$status"

# Builds the KDE libraries of kde/pins.toml into the prefix ZGANDA_KDE_PREFIX names; does nothing
# when current.
kde:
    bun tools/kde.ts build

# Fails, naming `just kde`, when the KDE prefix is missing or its stamp does not match.
_kde-current:
    bun tools/kde.ts check

# Builds references/: the documentation and source of Qt, the KDE libraries, CXX-Qt, Rust's
# standard library and the locked crates at the pinned versions, and the standards zganda
# implements; does nothing when current. Downloads stay in build/.
reference:
    bun tools/reference.ts build

# Checks REUSE compliance.
reuse:
    reuse lint

# Fails unless GITHUB_TOKEN is a fine-grained token (`github_pat_`) or a job token (`ghs_`), and
# says which kind it is, never the value. The recipes that ask GitHub's API depend on it.
_github-token:
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    case "${GITHUB_TOKEN:-}" in
        github_pat_?*) echo "GITHUB_TOKEN: a fine-grained personal access token" ;;
        ghs_?*) echo "GITHUB_TOKEN: a GitHub Actions job token" ;;
        "") echo "GITHUB_TOKEN is empty; pass a fine-grained, read-only, public-repositories token" >&2; exit 1 ;;
        gho_*) echo "GITHUB_TOKEN is an OAuth token; only github_pat_ and ghs_ are accepted" >&2; exit 1 ;;
        ghp_*) echo "GITHUB_TOKEN is a classic personal access token; only github_pat_ and ghs_ are accepted" >&2; exit 1 ;;
        ghu_*) echo "GITHUB_TOKEN is a user-to-server token; only github_pat_ and ghs_ are accepted" >&2; exit 1 ;;
        ghr_*) echo "GITHUB_TOKEN is a refresh token; only github_pat_ and ghs_ are accepted" >&2; exit 1 ;;
        *) echo "GITHUB_TOKEN is of no kind this recipe accepts; only github_pat_ and ghs_ are" >&2; exit 1 ;;
    esac

# Checks the workflows with actionlint, zizmor (no configuration, no inline ignores) and pinact.
workflows: _github-token
    actionlint
    zizmor --persona=auditor --no-config --no-ignores --strict-collection .github/workflows
    pinact run --check --verify-comment

# Scans every commit of every ref for secrets, ignoring inline allow comments and redacting.
secrets:
    betterleaks git --ignore-gitleaks-allow --redact --verbose --no-color --no-banner .

# Fails on any suppression in a tracked text file, and on any betterleaks or gitleaks file.
suppressions:
    bun tools/suppressions.ts

# Fails unless the workflows agree with mise.toml on Qt's version and with each other on mise's.
versions:
    bun tools/versions.ts

# Fails unless every recipe `ci` runs is a step of the right job in ci.yml.
mirror:
    bun tools/mirror.ts

# Fails on any C or C++ source or header outside crates/shim/.
no-cpp:
    bun tools/no-cpp.ts

# Installs the scripts' packages from the frozen lock.
setup:
    bun install --frozen-lockfile

# Lints and type-checks the scripts under tools/. `--bun` runs Oxlint on Bun: its launcher asks
# for `node`, which mise.toml hides here, and without the flag bunx would run any Node on PATH
# or fail on mise's shim.
scripts:
    bunx --bun oxlint --type-aware --type-check --deny-warnings tools/

# Rewrites every file Oxfmt formats, the Rust, the shim's C++ and our QML. Oxfmt runs on Bun
# (`--bun`) for the same reason as Oxlint in `scripts`.
fmt:
    bunx --bun oxfmt {{oxfmt_paths}}
    cargo fmt --all
    clang-format --style=file -i crates/shim/cpp/*
    qmlformat -i {{qml_paths}}

# Checks the formatting of every file Oxfmt formats, of the Rust, of the shim's C++ and of our
# QML. `qmlformat` has no check mode: each file is compared with what it would write. Oxfmt runs
# on Bun (`--bun`) for the same reason as Oxlint in `scripts`.
fmt-check:
    bunx --bun oxfmt --check {{oxfmt_paths}}
    cargo fmt --all --check
    clang-format --style=file --dry-run --Werror crates/shim/cpp/*
    for file in {{qml_paths}}; do qmlformat "$file" | diff -u "$file" -; done

# Builds every crate and target of the workspace, spelled out as in `lint`: `--all-targets` would
# also build the shell's library test harness, which its manifest turns off.
build: _kde-current
    {{gate_env}} cargo build {{cargo_gate}} --workspace --lib --bins --tests --benches --examples

# Builds the workspace with the release profile.
build-release: _kde-current
    {{gate_env}} cargo build {{cargo_gate}} --workspace --release

# Runs Clippy over every crate and target, spelled out rather than `--all-targets`, which also
# checks a library's test harness when its manifest says `test = false` (the shell's). Then
# `qmllint` over our QML with every warning an error, against the KDE prefix's modules and the
# type descriptions CXX-Qt writes for ours (target/cxxqt, written by the shell's build script,
# which Clippy runs).
lint: _kde-current
    {{gate_env}} cargo clippy {{cargo_gate}} --workspace --lib --bins --tests --benches --examples
    qmllint --max-warnings 0 -I "$ZGANDA_KDE_PREFIX/lib/qml" -I target/cxxqt/qml_modules {{qml_paths}}

# Runs the fast group, then the documentation examples, which nextest does not run.
test: _kde-current
    {{gate_env}} cargo nextest run {{cargo_gate}} --workspace
    {{gate_env}} cargo test {{cargo_gate}} --workspace --doc

# Runs the slow group. The binaries are built first: nextest builds a package's binaries only for
# that package's own tests, and the runtime's tests start `zganda-render`, which has none. The
# properties run at 10,000 cases unless the caller sets `PROPTEST_CASES`.
test-slow: _kde-current
    {{gate_env}} cargo build {{cargo_gate}} --workspace --bins
    PROPTEST_CASES="${PROPTEST_CASES:-10000}" {{gate_env}} cargo nextest run {{cargo_gate}} --workspace --profile slow

# Builds the documentation; a broken link fails.
doc: _kde-current
    {{gate_env}} cargo doc {{cargo_gate}} --workspace --no-deps

# Checks licences, advisories, sources, bans and the crate edges (deny.toml), then the edges of
# normal dependencies alone (deny.shipped.toml). cargo-deny cannot tell a development edge from a
# normal one, so the second run leaves development dependencies out to see that no shipped crate
# depends on a crate made for tests.
deny:
    cargo deny --locked check
    cargo deny --locked --exclude-dev --config deny.shipped.toml check bans

# Runs the repository checks, then the platform gate, then fails if the worktree changed.
ci: reuse workflows secrets suppressions versions mirror no-cpp deny scripts fmt-check doc build build-release lint test
    test -z "$(git status --porcelain)" || { echo "the worktree changed:" >&2; git status --porcelain >&2; exit 1; }
