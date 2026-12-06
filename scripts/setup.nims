# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri

## `just setup`: install the Nim dependencies into the project-local
## NIMBLE_DIR, write nimble.paths, and build nph and nimalyzer at the
## versions in mise.toml [env]. nimble keeps its shared cache in ~/.nimble
## whatever NIMBLE_DIR says (downloads, package lists, and the Nim release
## nph pins for its parser); that is accepted. Installed packages and
## tools stay inside the project.
##
## `just lock` runs this with `lock`: the same guard, then `nimble lock`
## only.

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

proc pinned(name: string): string =
  ## The version mise.toml [env] pins for a tool.
  result = getEnv(name)
  if result.len == 0:
    quit("run through mise: " & name & " is not set (mise.toml [env])", 1)

if paramStr(paramCount()) == "lock":
  withDir projectDir:
    exec "nimble lock"
  quit(0)

withDir projectDir:
  exec "nimble install -d --accept"
  exec "nimble setup"

# The tools install from an empty directory: inside the checkout nimble
# would also resolve the project's own requirements.
let toolDir = getTempDir() / "zganda-tools"
if dirExists(toolDir):
  rmDir toolDir
mkDir toolDir
withDir toolDir:
  exec "nimble install nph@" & pinned("NPH_VERSION") & " --accept"
  exec "nimble install nimalyzer@" & pinned("NIMALYZER_VERSION") & " --accept"
rmDir toolDir
