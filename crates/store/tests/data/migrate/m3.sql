-- SPDX-License-Identifier: MPL-2.0
-- SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
-- This Source Code Form is subject to the terms of the Mozilla Public
-- License, v. 2.0. If a copy of the MPL was not distributed with this
-- file, You can obtain one at https://mozilla.org/MPL/2.0/.

-- Schema number 3: the folder table rebuilt, since ALTER TABLE cannot add a CHECK or a NOT NULL
-- to an existing column. These are the steps SQLite documents for any change to a table
-- (https://sqlite.org/lang_altertable.html, "Making Other Kinds Of Table Schema Changes"): a new
-- table under another name, the rows copied, the old table dropped, the new one renamed, and the
-- old table's indexes made again. The loop that runs this script turns foreign keys off around
-- it, runs it in one transaction, and checks the foreign keys before it commits; with foreign
-- keys on, dropping the folder table would delete or refuse the notes in it.

CREATE TABLE new_folder (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL CHECK (name != ''),
    sort_order INTEGER NOT NULL DEFAULT 0
) STRICT;

INSERT INTO new_folder (id, name, sort_order)
SELECT
    id,
    name,
    coalesce(sort_order, 0) AS sort_order
FROM folder;

DROP TABLE folder;

ALTER TABLE new_folder RENAME TO folder;

CREATE INDEX folder_by_name ON folder (name);
