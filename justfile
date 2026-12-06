# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri
#
# =============================================================================
# zganda — Cross-platform desktop email client
# Task runner
# =============================================================================
#
# Recipes are cross-platform: each body is plain tool invocations, with no
# shell syntax and no system package manager. Anything that needs logic
# lives in a NimScript file under scripts/, run with `nim e`.

# =============================================================================
# DEFAULT & HELP
# =============================================================================

# Show available commands
default:
    @just --list

# =============================================================================
# LICENSING
# =============================================================================

# Check REUSE compliance
reuse:
    reuse lint

# =============================================================================
# SETUP
# =============================================================================

# Install Nim dependencies into the project-local NIMBLE_DIR
setup:
    nim e scripts/setup.nims

# Regenerate nimble.lock from the requirements in zganda.nimble
lock:
    nimble lock

# =============================================================================
# BUILD & RUN
# =============================================================================

# Build the debug executable at bin/zganda
build:
    nim c -o:bin/zganda src/zganda.nim

# Build the optimised executable at bin/zganda
build-release:
    nim c -d:release -o:bin/zganda src/zganda.nim

# Build and start the application
run: build
    bin/zganda

# =============================================================================
# TEST
# =============================================================================

# Run every test under tests/ with testament
test:
    testament --backendLogging:off all

# =============================================================================
# QUALITY
# =============================================================================

# Check every source and test file under the full strict battery
lint:
    nim e scripts/lint.nims

# Format all Nim sources in place
fmt:
    nph src tests scripts

# Fail if any Nim source is not formatted
fmt-check:
    nph --check src tests scripts

# Run nimalyzer static analysis
analyse:
    nimalyzer nimalyzer.cfg

alias analyze := analyse
