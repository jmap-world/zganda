# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri

## `just doctor`: check the development environment, one `ok`/`FAIL` line
## per check, and exit non-zero if any fails. Qt is found only through
## pkg-config, so the checks are the same on every platform.
##
## `just versions` runs this with `--versions`: print the tool versions
## and check nothing.

import std/[os, strutils]

let projectDir = parentDir(thisDir())

proc firstLine(cmd: string): tuple[line: string, ok: bool] =
  ## Runs `cmd`; its first output line, and whether it exited 0.
  let (output, code) = gorgeEx(cmd)
  (output.strip.splitLines()[0], code == 0)

proc pinnedNim(): string =
  ## The Nim version mise.toml pins, or "" when it cannot be read.
  for line in readFile(projectDir / "mise.toml").splitLines:
    let parts = line.split('=', maxsplit = 1)
    if parts.len == 2 and parts[0].strip == "nim":
      return parts[1].strip.strip(chars = {'"'})

proc nimalyzerVersion(): string =
  ## nimalyzer has no version flag; it names its version on start-up.
  const marker = "Starting nimalyzer ver "
  let (output, _) = gorgeEx("nimalyzer")
  let at = output.find(marker)
  if at >= 0:
    result = output[at + marker.len .. ^1].splitWhitespace()[0]

proc atLeast(version, minimum: string): bool =
  ## True when dotted `version` >= `minimum`, compared as integers
  ## component by component, so 6.9 is older than 6.12.
  let
    have = version.split('.')
    want = minimum.split('.')
  for i in 0 ..< want.len:
    let
      h =
        if i < have.len:
          parseInt(have[i])
        else:
          0
      w = parseInt(want[i])
    if h != w:
      return h > w
  true

proc versionAtLeast(version, minimum: string): bool =
  ## `atLeast`, but false instead of an error on a malformed version.
  try:
    atLeast(version, minimum)
  except ValueError:
    false

proc printVersions() =
  ## The `--versions` mode.
  echo "nim        ", NimVersion
  echo "Qt         ", firstLine("pkg-config --modversion Qt6Widgets").line
  echo "pkg-config ", firstLine("pkg-config --version").line
  echo "nph        ", firstLine("nph --version").line
  echo "nimalyzer  ", nimalyzerVersion()
  echo "reuse      ", firstLine("reuse --version").line
  echo "just       ", firstLine("just --version").line

var failures = 0

proc report(ok: bool, what: string) =
  ## Prints one check's result line and counts failures.
  if ok:
    echo "ok   ", what
  else:
    echo "FAIL ", what
    inc failures

proc runChecks() =
  ## Every environment check.
  let pin = pinnedNim()
  report(NimVersion == pin, "nim " & NimVersion & " (mise.toml pins " & pin & ")")
  let pkgConfig = firstLine("pkg-config --version")
  report(pkgConfig.ok, "pkg-config runs")
  let qt = firstLine("pkg-config --modversion Qt6Widgets")
  report(qt.ok, "pkg-config finds Qt6Widgets")
  let minimum = getEnv("QT_MIN_VERSION")
  report(
    qt.ok and minimum.len > 0 and versionAtLeast(qt.line, minimum),
    "Qt " & (if qt.ok: qt.line else: "(not found)") & " is at least " & minimum,
  )
  report(firstLine("nph --version").ok, "nph runs")
  report(nimalyzerVersion().len > 0, "nimalyzer runs")
  report(firstLine("reuse --version").ok, "reuse runs")
  let nimbleDir = getEnv("NIMBLE_DIR")
  report(
    nimbleDir.len > 0 and
      normalizedPath(nimbleDir).startsWith(normalizedPath(projectDir) & DirSep),
    "NIMBLE_DIR is inside the project",
  )

if paramStr(paramCount()) == "--versions":
  printVersions()
else:
  runChecks()
  if failures > 0:
    quit($failures & " check(s) failed: see README.md, Prerequisites", 1)
