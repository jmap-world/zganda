-- SPDX-License-Identifier: GPL-3.0-only
-- SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

-- The layout at schema number 3, made directly. A database migrated from number 1 must have
-- the same tables, columns, indexes and foreign keys.

CREATE TABLE folder (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL CHECK (name != ''),
    sort_order INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE INDEX folder_by_name ON folder (name);

CREATE TABLE note (
    id INTEGER PRIMARY KEY,
    folder INTEGER NOT NULL REFERENCES folder (id),
    title TEXT NOT NULL,
    pinned INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE INDEX note_by_folder ON note (folder);

CREATE TABLE tag (
    id INTEGER PRIMARY KEY,
    label TEXT NOT NULL UNIQUE
) STRICT;

PRAGMA user_version = 3;
