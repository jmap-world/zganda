# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri
#
# `just setup`: install the Nim dependencies into the project-local
# NIMBLE_DIR and write nimble.paths. nimble keeps its shared download
# cache in ~/.nimble/pkgcache whatever NIMBLE_DIR says; that is accepted.
# Installed packages and tools stay inside the project.

import std/[os, strutils]

let
  projectDir = parentDir(thisDir())
  nimbleDir = getEnv("NIMBLE_DIR")

proc insideProject(path: string): bool =
  ## True when `path` is the project directory or lies beneath it.
  let
    root = normalizedPath(absolutePath(projectDir))
    candidate = normalizedPath(absolutePath(path))
  candidate == root or candidate.startsWith(root & DirSep)

if nimbleDir.len == 0 or not insideProject(nimbleDir):
  quit("run through mise: NIMBLE_DIR must point inside the project", 1)

withDir projectDir:
  exec "nimble install -d --accept"
  exec "nimble setup"
