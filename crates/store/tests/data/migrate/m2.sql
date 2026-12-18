-- SPDX-License-Identifier: GPL-3.0-only
-- SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

-- Schema number 2: a column added, which every existing row reads as its default.

ALTER TABLE note ADD COLUMN pinned INTEGER NOT NULL DEFAULT 0;
