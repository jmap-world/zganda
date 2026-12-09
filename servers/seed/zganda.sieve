# SPDX-License-Identifier: GPL-3.0-only
# SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

# Files a message whose subject names zganda into Archive, so a test can see the script run.
require "fileinto";
if header :contains "subject" "zganda" {
  fileinto "Archive";
}
