---
name: searching-rust-docs
description: "Use when writing or reviewing Rust in zganda and unsure whether a standard library item exists or is stable on the pinned toolchain (rust in mise.toml), when looking for a std API that does the job before writing a helper, when using an API of a crate in Cargo.lock (serde, serde_json, thiserror, anyhow and the rest), when a rustc or Clippy lint or a compiler error code needs explaining, or when unsure of a rule of the language, an edition change, a Cargo.toml key, a Cargo command or a rustc option"
---

# Searching Rust's library, toolchain books, lints and the locked crates

## Overview

`references/ref-docs/rust/library/` is a copy of the standard library's source for the toolchain
`rust` in `mise.toml` pins, and `references/ref-docs/crates/<name>-<version>/` a copy of every
crate in `Cargo.lock`. Their doc comments are what docs.rs renders, and the
`#[stable(..., since = ...)]` attributes say what our toolchain allows. Memory often misses recent
stabilisations; check here before writing a helper or an `unsafe` workaround for something std
may already do.

`references/ref-docs/rust/books/` holds the books of the same toolchain, and
`references/ref-docs/rust/clippy_lints/` the source of its Clippy lints, whose doc comments are the
text of Clippy's online lint list.

## First

- `bun tools/reference.ts check` says whether the copy is current; if it is missing or stale, run
  `just reference`. In a git worktree without the copies, read the main checkout's: its path is
  the first line of `git worktree list`.
- `references/` is git-ignored, so a search from the repository root skips it. Always give the
  search a path inside `references/ref-docs/`.
- Paths in the tables are relative to `references/ref-docs/`; patterns are ripgrep's.

## Layout

| Path | Holds |
| --- | --- |
| `rust/library/core/src/` | `core`: `Option`, `Result`, iterators, `mem`, `ptr`, `num`, `fmt` |
| `rust/library/alloc/src/` | `Box` (`boxed.rs`), `Vec`, `String`, `Rc`, `Arc`, collections |
| `rust/library/std/src/` | `io`, `fs`, `thread`, `sync`, `process`, `time`, `path`, `net` |
| `rust/books/cargo/` | The Cargo book: `reference/` (manifest, profiles, features, configuration), `commands/`, `CHANGELOG.html` |
| `rust/books/rustc/` | The rustc book: `lints/listing/` (every lint by default level), `codegen-options/`, `platform-support/` |
| `rust/books/clippy/` | The Clippy book: `lint_configuration.html` holds each key of `clippy.toml` |
| `rust/books/reference/`, `rust/books/edition-guide/` | The Rust Reference; what each edition changed |
| `rust/books/error_codes/` | The error index: one page a code, `E0502.html` |
| `rust/clippy_lints/` | Each Clippy lint's text, in its `declare_clippy_lint!`; a family's lints are together in its `mod.rs` |
| `crates/<name>-<version>/` | Each locked crate: `README.md`, crate docs at the top of `src/lib.rs`, `examples/` where it ships them |

`Cargo.lock` names the locked version of each crate, as does its directory here. Two versions of
a crate can both be locked; `cargo tree -i <name>@<version>` shows what depends on each.

## Searching

| To find | Search for |
| --- | --- |
| A definition | `pub (fn\|struct\|enum\|trait) take\b` in the module's file |
| Whether it is stable, and since when | the `#[stable(` or `#[unstable(` line above it |
| What our toolchain newly stabilised | `since = "1\.NN\.0"`, with the minor version of `rust` in `mise.toml` |
| A Clippy lint's text | `pub NEEDLESS_PASS_BY_VALUE,`, its name in capitals, with `-B 60` as the text stands above it, in `rust/clippy_lints/` |
| A rustc lint | `id="unused-must-use"`, its name with hyphens, in `rust/books/rustc/lints/listing/` |
| A key of `Cargo.toml` or a Cargo option | a plain word (`overflow-checks`) in `rust/books/cargo/reference/` |
| A crate's API | its name in `crates/<name>-<version>/src/` |

Example, from the repository root:
`rg -n -B2 'pub fn take\b' references/ref-docs/rust/library/alloc/src/boxed.rs`

## Common mistakes

- Writing a helper, a clone or `unsafe` code for what a recently stabilised std API does: search
  the area's file for `since = "1\.` first.
- Taking an item's stability from memory: `#[unstable]` items do not build on a stable toolchain.
- Reading docs.rs for a crate: it shows the newest version, not the locked one.
- Searching a book for code as it is written: the pages are HTML, where `<`, `>` and `&` in text
  are `&lt;`, `&gt;` and `&amp;`, and tags can split a line. Search for a word.
- Looking here for the Rust book, the Rustonomicon or rustdoc's book: they are not copied.
