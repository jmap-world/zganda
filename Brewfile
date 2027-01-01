# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
#
# What Homebrew provides on a macOS development machine, installed by hand with `brew bundle`.
# No recipe installs from it; `just doctor` checks the result.

# For editors only: qmlls, Qt's QML language server, and clangd, which the variant of
# zganda-platform that the build links does not carry. No build, lint or test uses either
# formula: the build takes Qt, the KDE libraries and clang from build/platform/.
brew "qtdeclarative"
brew "llvm"
# The scripts that make the test servers' certificates need flags (`-noenc`, `req -CA`) that
# macOS's own LibreSSL lacks, so this OpenSSL must come first on `PATH`.
brew "openssl"
# The library reuse's python-magic loads to read files' encodings (`just reuse`).
brew "libmagic"
