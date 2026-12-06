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
