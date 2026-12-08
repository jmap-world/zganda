---
name: searching-rust-docs
description: "Use when writing or reviewing Rust in zganda and unsure whether a standard library item exists or is stable on the pinned toolchain (rust in mise.toml), when looking for a std API that does the job before writing a helper, or when using an API of a crate in Cargo.lock (serde, serde_json, thiserror, anyhow and the rest)"
---

# Searching Rust's standard library and the locked crates

## Overview

`references/ref-docs/rust/library/` is a copy of the standard library's source for the toolchain
`rust` in `mise.toml` pins, and `references/ref-docs/crates/<name>-<version>/` a copy of every
crate in `Cargo.lock`. Their doc comments are what docs.rs renders, and the
`#[stable(..., since = ...)]` attributes say what our toolchain allows. Memory often misses recent
stabilisations; check here before writing a helper or an `unsafe` workaround for something std
may already do.

## First

- `bun tools/reference.ts check` says whether the copy is current; if it is missing or stale, run
  `just reference`.
- `references/` is git-ignored, so a search from the repository root skips it. Always give the
  search a path inside `references/ref-docs/`.
- Paths in the tables are relative to `references/ref-docs/`; patterns are ripgrep's.

## Layout

| Path | Holds |
| --- | --- |
| `rust/library/core/src/` | `core`: `Option`, `Result`, iterators, `mem`, `ptr`, `num`, `fmt` |
| `rust/library/alloc/src/` | `Box` (`boxed.rs`), `Vec`, `String`, `Rc`, `Arc`, collections |
| `rust/library/std/src/` | `io`, `fs`, `thread`, `sync`, `process`, `time`, `path`, `net` |
| `crates/<name>-<version>/` | Each locked crate: `README.md`, crate docs at the top of `src/lib.rs`, `examples/` where it ships them |

`Cargo.lock` names the locked version of each crate, as does its directory here. Two versions of
a crate can both be locked; `cargo tree -i <name>@<version>` shows what depends on each.

## Searching

| To find | Search for |
| --- | --- |
| A definition | `pub (fn\|struct\|enum\|trait) take\b` in the module's file |
| Whether it is stable, and since when | the `#[stable(` or `#[unstable(` line above it |
| What our toolchain newly stabilised | `since = "1\.NN\.0"`, with the minor version of `rust` in `mise.toml` |
| A crate's API | its name in `crates/<name>-<version>/src/` |

Example, from the repository root:
`rg -n -B2 'pub fn take\b' references/ref-docs/rust/library/alloc/src/boxed.rs`

## Common mistakes

- Writing a helper, a clone or `unsafe` code for what a recently stabilised std API does: search
  the area's file for `since = "1\.` first.
- Taking an item's stability from memory: `#[unstable]` items do not build on a stable toolchain.
- Reading docs.rs for a crate: it shows the newest version, not the locked one.
- Looking here for the language itself, Cargo, or Clippy's lints: the copy holds the library only.
