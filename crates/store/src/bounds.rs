// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The store's bounds: every queue, batch and read has a largest size, so that no input and no
//! damaged file can make the store use memory or time without limit.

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

/// How long a connection waits for a lock before it reports busy, in milliseconds, so that a
/// reader that meets a checkpoint waits for it and does not fail.
pub const BUSY_TIMEOUT_MS: u64 = 5000;

/// The longest text or blob a connection reads or writes, in bytes. No row the store writes is
/// near it, and a damaged file cannot make a read allocate without bound.
pub const VALUE_LENGTH_MOST: i32 = 16 * 1024 * 1024;

/// The largest size the log file keeps after a checkpoint, in bytes, so that one large batch
/// does not leave a large file behind. A first value, to be revised from measurements.
pub const JOURNAL_SIZE_LIMIT: i64 = 64 * 1024 * 1024;

/// The page cache of the write connection, in KiB, the unit SQLite reads a negative
/// `cache_size` in: 64 MiB. A first value, to be revised from measurements.
pub const WRITER_CACHE: i64 = 64 * 1024;

/// The page cache of each read connection, in KiB: 16 MiB. A first value, to be revised from
/// measurements.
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
    assert!(
        BATCH_OPERATIONS_MOST <= 65_536_usize,
        "a refused operation's position in its batch fits the u16 that reports it"
    );
    assert!(
        ASSIGN_MOST == BATCH_OPERATIONS_MOST,
        "the identifiers one call assigns are those one batch then uses"
    );
};
