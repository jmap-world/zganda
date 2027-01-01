# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.
#
# What Homebrew provides on a macOS development machine, installed by hand with `brew bundle`.
# No recipe installs from it; `just doctor` checks the result.

# The scripts that make the test servers' certificates need flags (`-noenc`, `req -CA`) that
# macOS's own LibreSSL lacks, so this OpenSSL must come first on `PATH`.
brew "openssl"
# The library reuse's python-magic loads to read files' encodings (`just reuse`).
brew "libmagic"
