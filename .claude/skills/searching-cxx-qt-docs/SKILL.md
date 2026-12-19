---
name: searching-cxx-qt-docs
description: "Use when writing or reviewing a CXX-Qt bridge (#[cxx_qt::bridge], #[qobject], #[qproperty], #[qsignal], #[qinvokable], #[qenum], extern \"RustQt\" or \"C++Qt\"), using a cxx-qt-lib type (QString, QList, QVariant, QJsonObject), changing a build.rs that uses cxx-qt-build, or when generated C++ or Rust from a bridge fails to build"
---

# Searching CXX-Qt at the pinned revision

## Overview

The crates pin CXX-Qt to one git revision (`rev` in `crates/*/Cargo.toml`), not to a release.
`references/ref-docs/cxx-qt/` is a copy of the repository at that revision: its book, its
examples and the source of every CXX-Qt crate. Memory and the web describe other releases, and
the bridge syntax changes between them. Check here before writing a bridge from memory.

## First

- `bun tools/reference.ts check` says whether the copy is current; if it is missing or stale, run
  `just reference`.
- `references/` is git-ignored, so a search from the repository root skips it. Always give the
  search a path inside `references/ref-docs/cxx-qt/`.
- Paths in the tables are relative to `references/ref-docs/cxx-qt/`; patterns are ripgrep's.

## Layout

| Path | Holds |
| --- | --- |
| `book/src/bridge/` | Every bridge attribute: `extern_rustqt.md` (`#[qobject]`, properties, signals, invokables), `extern_cppqt.md`, `shared_types.md` (`#[qenum]`), `attributes.md`, `traits.md` |
| `book/src/concepts/` | Types, generated QObjects, inheritance, nested objects, casting, build systems |
| `book/src/common-issues.md` | Known build and runtime problems |
| `examples/qml_features/rust/src/` | One working file per feature: `properties.rs`, `signals.rs`, `invokables.rs`, `threading.rs`, `singleton.rs`, `uncreatable.rs`, `custom_base_class.rs` (a `#[qenum]` used as a property, with its `Default`) |
| `crates/cxx-qt-gen/test_inputs/` and `test_outputs/` | A bridge and the exact C++ and Rust it generates, per feature, paired by file name |
| `crates/cxx-qt-lib/src/{core,gui,qml,quickcontrols}/` | The Qt types cxx-qt-lib binds, one file each (`core/qjsonobject.rs`) |
| `crates/cxx-qt-build/src/` | `CxxQtBuilder`, `QmlModule`, the build script API |
| `CHANGELOG.md` | Changes by release |

## Which version applies

The pinned revision is newer than the last release, so the changelog's `[Unreleased]` section
applies to us, as well as every release below it. Read the copy, not a release's documentation.

## Searching

| To find | Search for |
| --- | --- |
| How an attribute is written | its name in `book/src/bridge/`, then in `examples/qml_features/rust/src/` |
| What a bridge generates | the attribute in `crates/cxx-qt-gen/test_inputs/`, then the same file name in `test_outputs/` |
| Whether a Qt type is bound | `pub struct QJsonObject\b` in `crates/cxx-qt-lib/src/` |
| Whether a change is in our revision | the feature's name in `CHANGELOG.md` |

Example, from the repository root:
`rg -n 'qsignal' references/ref-docs/cxx-qt/book/src/bridge`

## What our own bridge generated

The test outputs show what a bridge generates in general; for one of ours, read what it did
generate:

- The Rust half: `just expand <crate> <module>`, as `just expand zganda-shell
  model::message_list_model`. It prints every macro's expansion in the module, CXX's included.
- The C++ half, for a bridge in `src/<file>.rs`, after any build of the crate:
  `target/<profile>/build/<crate>/<hash>/out/cxxqtgen/src/<file>.cxxqt.cpp` and `<file>.cxx.cpp`,
  and their headers under `out/cxxqtbuild/include/<crate>/src/`. Several hashes may exist; take
  the newest.

## Common mistakes

- Writing bridge syntax from memory: check every attribute against the book and an example
  before building.
- Reading docs.rs or the book online: those describe a release, not our revision.
- Looking for Qt's own API here: Qt's types are in `searching-qt-docs`; this copy only binds them.
