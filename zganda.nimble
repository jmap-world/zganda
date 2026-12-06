# SPDX-License-Identifier: GPL-3.0-only
# Copyright (c) 2026 Aryan Ameri

# Package

version = "0.1.0"
author = "Aryan Ameri"
description = "Cross-platform desktop email client"
license = "GPL-3.0-only"
srcDir = "src"
bin = @["zganda"]
binDir = "bin"

# Dependencies

requires "nim >= 2.4.2"
# nim-seaqt is a preview that may be rebased: pinned by full commit on the
# qt-6.12 branch, and nimble.lock records the checksum.
requires "https://github.com/seaqt/nim-seaqt#03780b0b9624bdf94cab23a30edad239365ca4ba"
