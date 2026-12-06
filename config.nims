# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri
#
# begin Nimble config (version 2)
--noNimblePath
when withDir(thisDir(), system.fileExists("nimble.paths")):
  include "nimble.paths"
# end Nimble config

system.switch("path", system.thisDir() & "/src")
system.switch("nimcache", system.thisDir() & "/nimcache/$projectName")

# Memory management — ORC (the default): button handlers are closures kept
# alive by Qt, which can form reference cycles that ARC would leak.
system.switch("mm", "orc")

# Threading
system.switch("threads", "on")
