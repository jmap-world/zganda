// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The store's bounds: every queue, batch and read has a largest size, so that no input and no
//! damaged file can make the store use memory or time without limit.

use zganda_domain::view::EAGER_ROWS_MOST;

/// The most operations one batch holds, since a batch is one transaction and the change set it
/// publishes grows with it.
pub const BATCH_OPERATIONS_MOST: usize = 4096;

/// The most sync cursors one batch writes: one for each data type a server changes together.
pub const BATCH_CURSORS_MOST: usize = 16;

/// The most identifiers one call assigns, the same bound as a batch's operations, since the
/// identifiers are assigned for the batch that follows.
pub const ASSIGN_MOST: usize = 4096;

/// The most entities one read returns: the rows a model asks for at once.
pub const READ_MOST: usize = 512;

/// The most identifiers one page of a listing returns, for the tests that compare the store
/// with a model of it.
pub const PAGE_MOST: usize = 4096;

/// The most read connections the store opens. Each holds its own page cache, so their number
/// bounds the memory that reads use; four serve the views shown at once.
pub const READERS_MOST: usize = 4;

/// The most requests waiting for the writer. Each waiting request holds up to a batch in
/// memory; when the queue is full, the caller waits.
pub const WRITER_QUEUE: usize = 8;

/// The most identifiers a published change set names. Above it, a subscriber is served more
/// cheaply by being told to read everything again.
pub const PUBLISHED_IDS_MOST: usize = 8192;

/// The most views open at once.
///
/// A count is kept for each mailbox on show, not for each of an account's 10,000, and a few
/// windows add their lists and records. Each open view costs a read for every commit that names
/// its kind, so the number bounds the work a commit makes.
pub const VIEWS_OPEN_MOST: usize = 1024;

/// The most identifiers every open list holds together: 8,388,608.
///
/// That is 64 MiB of identifiers, or eight lists of a million rows. It bounds the identifiers,
/// not all the memory of the views. A count and a record hold none, so the number of views
/// bounds no memory. After a change the total is judged list by list, in the order they were
/// opened, so a list that grows while a later one has still to shrink can be ended.
pub const VIEW_IDS_MOST: usize = 8_388_608;

/// The most requests waiting for the views thread.
///
/// Each holds up to [`READ_MOST`] identifiers. When the queue is full an open waits and a
/// request for rows comes back to its caller; a close does not use it. It is also the most
/// requests the thread does before it brings the views up to date.
pub const VIEWS_QUEUE: usize = 64;

/// The most changed rows a list places one by one.
///
/// Only the messages that are in the list or were count, since each of the others costs no
/// comparison. Each placed row costs as many comparisons as halving the rows of the list takes,
/// while running the list's query again costs the same however many rows changed, so above the
/// bound the view runs the query and compares. On a list of a million rows placing wins at 1,024
/// changed rows (201 ms against 270) and loses at 4,096 (663 ms against 375), so 256 is well on
/// the safe side of where the two meet.
pub const VIEW_PLACE_MOST: usize = 256;

/// The most diffs a view sends for one change.
///
/// A change that needs more diffs than this is sent as one reset of the list. Building the diffs
/// costs about what building a reset does on a list of a million rows (134 ms against 124), so
/// the bound is set by what a model takes to apply them. No measurement exists of a model taking
/// a reset of a million rows, so no more than 256 diffs are sent.
pub const VIEW_DIFFS_MOST: usize = 256;

/// How long the views thread sleeps before it offers again to a sink that had no room, in
/// milliseconds.
///
/// A longer sleep delays what the consumer sees; a shorter one wakes the thread for nothing.
pub const SINK_RETRY_MS: u64 = 1;

/// How long a connection waits for a lock before it reports busy, in milliseconds, so that a
/// reader that meets a checkpoint waits for it and does not fail.
pub const BUSY_TIMEOUT_MS: u64 = 5000;

/// The longest text or blob a connection reads or writes, in bytes. No row the store writes is
/// near it, and a damaged file cannot make a read allocate without bound.
pub const VALUE_LENGTH_MOST: i32 = 16 * 1024 * 1024;

/// The largest size the log file keeps after a checkpoint, in bytes: 64 MiB.
///
/// It keeps one large batch from leaving a large file behind. A load of a million messages leaves
/// a log of under 6 MiB, so the limit does not act during a load. A load of 200,000 messages took
/// the same time, within a tenth, with a limit of 16 MiB.
pub const JOURNAL_SIZE_LIMIT: i64 = 64 * 1024 * 1024;

/// The page cache of the write connection, in KiB (units of 1,024 bytes): 64 MiB.
///
/// The connection sets `cache_size` to the negative of this number, since SQLite reads a negative
/// `cache_size` as KiB and a positive one as pages. A load of 200,000 messages was not faster by a
/// tenth with 16 MiB, and with 256 MiB it was slower and less steady.
pub const WRITER_CACHE: i64 = 64 * 1024;

/// The page cache of each read connection, in KiB (units of 1,024 bytes): 16 MiB.
///
/// The connection sets `cache_size` to the negative of this number, as for [`WRITER_CACHE`]. The
/// caches of the [`READERS_MOST`] read connections together bound the memory that reads use.
pub const READER_CACHE: i64 = 16 * 1024;

// Checked when the crate is built. A bound of zero would refuse every call or make a queue that
// never holds a request.
const _: () = {
    assert!(BATCH_OPERATIONS_MOST > 0, "a batch holds an operation");
    assert!(BATCH_CURSORS_MOST > 0, "a batch writes a cursor");
    assert!(ASSIGN_MOST > 0, "a call assigns an identifier");
    assert!(READ_MOST > 0, "a read returns an entity");
    assert!(PAGE_MOST > 0, "a page holds an identifier");
    assert!(READERS_MOST > 0, "the store opens a reader");
    assert!(WRITER_QUEUE > 0, "the writer's queue holds a request");
    assert!(PUBLISHED_IDS_MOST > 0, "a change set names an identifier");
    assert!(VIEWS_OPEN_MOST > 0, "a view can be open");
    assert!(VIEW_IDS_MOST > 0, "an open list holds an identifier");
    assert!(VIEWS_QUEUE > 0, "the views thread's queue holds a request");
    assert!(VIEW_PLACE_MOST > 0, "a list places a changed row");
    assert!(VIEW_DIFFS_MOST > 0, "a view sends a diff");
    assert!(SINK_RETRY_MS > 0, "the views thread sleeps between offers");
    assert!(
        VIEW_PLACE_MOST <= PUBLISHED_IDS_MOST,
        "a change set can name as many rows as a list places"
    );
    assert!(
        EAGER_ROWS_MOST <= VIEW_IDS_MOST,
        "one eager list fits in what the open lists may hold"
    );
    assert!(
        BATCH_OPERATIONS_MOST <= 65_536_usize,
        "a refused operation's position in its batch fits the u16 that reports it"
    );
    assert!(
        ASSIGN_MOST == BATCH_OPERATIONS_MOST,
        "the identifiers one call assigns are those one batch then uses"
    );
};

#[cfg(test)]
mod tests {
    use zganda_domain::number::ROW_MAX;

    use super::*;

    // Not in the `const` block above: a `const` cannot widen a `u32` to a `usize` without `as`.
    #[test]
    fn an_eager_list_ends_within_the_rows_a_list_may_have() {
        assert!(
            u32::try_from(EAGER_ROWS_MOST).is_ok_and(|most| most <= ROW_MAX),
            "the most rows of an eager list is at most ROW_MAX"
        );
    }
}
