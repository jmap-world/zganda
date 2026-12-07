# SPDX-License-Identifier: GPL-3.0-only
# SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

set shell := ["mise", "exec", "--", "bash", "-euo", "pipefail", "-c"]

# What Oxfmt formats: TypeScript, JSON, TOML and YAML; Markdown is left to review.
oxfmt_paths := "'**/*.ts' '**/*.json' '**/*.toml' '**/*.yml' '**/*.yaml'"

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

# Builds the KDE libraries of kde/pins.toml into build/kde/prefix; does nothing when current.
kde:
    bun tools/kde.ts build

# Fails, naming `just kde`, when the KDE prefix is missing or its stamp does not match.
_kde-current:
    bun tools/kde.ts check

# Checks REUSE compliance.
reuse:
    reuse lint

# Installs the scripts' packages from the frozen lock.
setup:
    bun install --frozen-lockfile

# Lints and type-checks the scripts under tools/.
scripts:
    bunx oxlint --type-aware --type-check --deny-warnings tools/

# Rewrites every file Oxfmt formats.
fmt:
    bunx oxfmt {{oxfmt_paths}}

# Checks the formatting of every file Oxfmt formats.
fmt-check:
    bunx oxfmt --check {{oxfmt_paths}}
