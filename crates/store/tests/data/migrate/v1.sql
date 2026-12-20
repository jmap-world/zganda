-- SPDX-License-Identifier: MPL-2.0
-- SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- A small layout at schema number 1, with rows, that the tests of the migration loop start from.
-- A note belongs to a folder by a foreign key; a tag stands alone.

CREATE TABLE folder (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    sort_order INTEGER
) STRICT;

CREATE INDEX folder_by_name ON folder (name);

CREATE TABLE note (
    id INTEGER PRIMARY KEY,
    folder INTEGER NOT NULL REFERENCES folder (id),
    title TEXT NOT NULL
) STRICT;

CREATE INDEX note_by_folder ON note (folder);

CREATE TABLE tag (
    id INTEGER PRIMARY KEY,
    label TEXT NOT NULL UNIQUE
) STRICT;

INSERT INTO folder (id, name, sort_order) VALUES
    (1, 'Inbox', 1),
    (2, 'نامه‌ها', 2);

INSERT INTO note (id, folder, title) VALUES
    (1, 1, 'first'),
    (2, 1, 'second'),
    (3, 2, 'third');

INSERT INTO tag (id, label) VALUES
    (1, 'work'),
    (2, 'home');

PRAGMA user_version = 1;
