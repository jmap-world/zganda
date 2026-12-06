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

# The executable's file extension on this platform.
exe := if os() == "windows" { ".exe" } else { "" }

# =============================================================================
# DEFAULT & HELP
# =============================================================================

# Show available commands
default:
    @just --list

# Show the versions of the tools and of the Qt pkg-config finds
versions:
    nim e --hints:off scripts/doctor.nims --versions

# Check the development environment; failures point at README.md
doctor:
    nim e --hints:off scripts/doctor.nims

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
    nim e scripts/setup.nims lock

# =============================================================================
# BUILD & RUN
# =============================================================================

# Build the debug executable in bin/
build:
    nim c -o:bin/zganda{{exe}} src/zganda.nim

# Build the optimised executable in bin/
build-release:
    nim c -d:release -o:bin/zganda{{exe}} src/zganda.nim

# Build and start the application
run: build
    bin/zganda{{exe}}

# =============================================================================
# TEST
# =============================================================================

# Run every test under tests/ with testament
test:
    testament --backendLogging:off all

# Remove build and test output
clean:
    nim e --hints:off scripts/clean.nims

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

# Run the static checks: formatting, lint, analysis
check: fmt-check lint analyse

# =============================================================================
# CI
# =============================================================================

# Full pipeline: licensing, static checks, both builds, tests
ci: reuse fmt-check lint analyse build build-release test
