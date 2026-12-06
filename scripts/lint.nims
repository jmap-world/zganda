# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri
#
# `just lint`: hold project code to the switches the global build cannot
# carry (config.nims, srcOnly). Each source and test file is checked as
# its own entry point with -d:zgandaStrict, which turns the srcOnly
# warnings and the style check back on. The lint fails on a non-zero
# `nim check`, or on any warning or style hint located in the project's
# src/ or tests/; the same diagnostics inside dependencies are expected
# and ignored.

import std/[os, strutils]

let projectDir = parentDir(thisDir())

proc nimFiles(dir: string, prefix: string): seq[string] =
  ## Every `.nim` file under `dir` whose name starts with `prefix`.
  for f in listFiles(dir):
    if f.endsWith(".nim") and extractFilename(f).startsWith(prefix):
      result.add f
  for d in listDirs(dir):
    result.add nimFiles(d, prefix)

proc inProject(line: string): bool =
  ## True when a diagnostic line is located in src/ or tests/.
  line.startsWith(projectDir / "src" & DirSep) or
    line.startsWith(projectDir / "tests" & DirSep)

proc offending(line: string): bool =
  ## A warning, or a style (`Name`) hint, located in project code.
  inProject(line) and (" Warning: " in line or
    (" Hint: " in line and line.endsWith("[Name]")))

var failed = false
withDir projectDir:
  let files = nimFiles(projectDir / "src", "") &
    nimFiles(projectDir / "tests", "t")
  for f in files:
    let (output, code) = gorgeEx("nim check -d:zgandaStrict --hints:on " &
      quoteShell(f))
    var bad: seq[string]
    for line in output.splitLines:
      if offending(line) or (code != 0 and " Error: " in line):
        bad.add line
    if code != 0 or bad.len > 0:
      failed = true
      echo "FAIL ", f.relativePath(projectDir)
      for line in bad:
        echo "  ", line
      if code != 0 and bad.len == 0:
        echo output
    else:
      echo "ok   ", f.relativePath(projectDir)

if failed:
  quit("lint failed", 1)
