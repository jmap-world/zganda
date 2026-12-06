# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri

## `just clean`: remove build and test output. Leaves .nimble/ (packages
## and tools, rebuilt by `just setup`) alone.

import std/os

let projectDir = parentDir(thisDir())

for dir in ["bin", "nimcache", "testresults", "tests/megatest"]:
  if dirExists(projectDir / dir):
    rmDir projectDir / dir
for file in ["outputGotten.txt", "tests/megatest.nim", "tests/megatest"]:
  if fileExists(projectDir / file):
    rmFile projectDir / file
