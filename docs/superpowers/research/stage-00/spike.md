# Stage 0 research: CXX-Qt spike (observed on a build, 2026-12-07)

Everything marked **observed** was run on this Mac (macOS 26.7.3, build 25G342, Apple
silicon) on 2026-12-07. **Verified** means read today from a primary source; the URL is in §6.
**Recalled** means from memory and not checked. The spike lives at
`/private/tmp/claude-501/s/713062087652/scratchpad/spike/` and has been left in place (6.5 GB,
almost all of it build directories; `rm -rf b-* build build-rel target expanded/target` frees
nearly all of it).

---

## 1. Recommendation table

| Decision | Recommended | Version, date | Why (one line) |
| --- | --- | --- | --- |
| Rust and Qt binding | CXX-Qt | 0.10.0, 2026-08-24 (verified, crates.io and GitHub release) | The documented CMake path built and ran here, with one hand fix and two workarounds (§4) |
| CMake integration | `cxx_qt_import_crate` from `KDAB/cxx-qt-cmake`, which wraps Corrosion | cxx-qt-cmake 0.10.0, 2026-08-24; it pins **Corrosion v0.5.2**, while Corrosion's latest is v0.6.1 (2026-01-17) (verified) | The only path the book documents. It drives `cargo rustc` and passes `QMAKE`, the export directory and the C++ compiler to the build script |
| `cxx` underneath | cxx 1.0.205 | 2026-10-11 (verified) | CXX-Qt depends on it; it turns a panic in any `extern "Rust"` function into an abort (verified in its docs, observed) |
| Rust toolchain | 1.100.1, through mise into `~/.rustup` and `~/.cargo` | rustc 1.100.1 (2026-11-25) (observed) | Latest stable. CXX-Qt's MSRV is 1.85 and cxx's is 1.88 (crates.io `rust_version`, verified) |
| CMake, Ninja | CMake 4.5.1, Ninja 1.13.2, through mise | (observed) | Latest from mise. The CXX-Qt example asks for CMake 3.24 or later |
| Panic strategy | `panic = "abort"` in `[profile.dev]` and `[profile.release]` | (observed) | Each of the three panic sites ended the process with SIGABRT. With `unwind`, a panic on a Rust-spawned thread was silently survived (§3) |
| Generated C++ headers | Mark the bridge's imported target `SYSTEM` (`set_target_properties(<crate> PROPERTIES SYSTEM ON)`) | CMake 3.25 or later (observed with 4.5.1) | Turns the include directory into `-isystem`. Under `-Weverything` that removed every finding from generated or cxx headers; under clang-tidy it cut 729 findings to 118 |
| Generated C++ sources | Compiled by the `cc` crate inside the build script, not by CMake. Flags go through `CxxQtBuilder::cc_builder` (an `unsafe fn`) | (observed) | `CXXFLAGS` reaches every crate that uses `cc`, and Qt's headers arrive there through `-I`, so a global `CXXFLAGS` broke `cxx-qt` itself |
| Qt strictness | `QT_ENABLE_STRICT_MODE_UP_TO=0x060C00` + `QT_NO_CAST_FROM_ASCII` + `QT_NO_KEYWORDS` + `QT_USE_QSTRINGBUILDER` (+ `QT_NO_CAST_FROM_BYTEARRAY`) | Qt 6.12.1 (observed) | Both the hand-written and the generated C++ compiled with all of them at once |
| Headless test | Qt Test plus CTest, `QT_QPA_PLATFORM=offscreen` | Homebrew `qtbase` 6.12.1 includes `QtTest.framework` (observed) | Passed |
| `cli` | A crate that depends on `core` only | (observed) | Built with plain `cargo build -p spike-cli`. `otool -L` shows only `libSystem` |

## 2. Alternatives

- **Plain `cxx` with hand-written `QObject`s.** This is the fallback the architecture names. The
  spike did not build it. Every C++ analyser finding in `rust/cxx.h` (489 of 729 in clang-tidy)
  would still be there, because cxx's header is the same either way. CXX-Qt's own additions
  (`cxx-qt/*.h`, the generated `*.cxxqt.h`, moc output) would become your own code, so they would
  have to meet your rules, but `extern "RustQt"` and `Threading` would then be yours to write.
- **cxx-qt-lib.** I removed it from the spike: the bridge needs no Qt value types, and its C++
  is costly (§3.1). The bridge will want it as soon as it touches `QString` or `QModelIndex`. It
  is the crate the book uses for item models (`qmodelindex.h`, `qvariant.h`).
- **Corrosion v0.6 directly instead of cxx-qt-cmake.** That would lose the export directory,
  the initializer object library and the `QMAKE` plumbing, which `cxx_qt_import_crate` provides.
  Not tried. cxx-qt-cmake 0.10.0 calls `find_package(Corrosion 0.5.2 QUIET)` before it fetches
  its own copy, so a Corrosion found on the system wins if it is at least 0.5.2. Whether 0.6.x
  works there was **not measured**.
- **Cargo-only build (no CMake).** The book documents it, but it contradicts §14 (C++ `main`,
  CMake top level). Not tried.

## 3. What was measured on a build

### 3.0 Versions, layout and commands

Installed by this task:

| Tool | Version | Where |
| --- | --- | --- |
| rustup | 1.29.3 (self-update check ran) | `~/.cargo/bin/rustup`, with proxies in `~/.cargo/bin`. `~/.cargo/env*` files were written but are not sourced anywhere |
| Rust toolchain | 1.100.1-aarch64-apple-darwin, profile `default` (rustc, cargo, clippy 0.1.100, rustfmt 1.11.0, rust-docs, rust-std) | `~/.rustup/toolchains/` (1.4 GB). `~/.rustup/settings.toml` has `default_toolchain = "1.100.1-aarch64-apple-darwin"` |
| CMake | 4.5.1 (universal) | `~/.local/share/mise/installs/cmake/4.5.1` (276 MB) |
| Ninja | 1.13.2 | `~/.local/share/mise/installs/ninja/1.13.2` |
| Crates | 62 locked packages, among them cxx 1.0.205, cxx-qt / cxx-qt-build / cxx-qt-gen / qt-build-utils / cxx-qt-macro 0.10.0, syn 2.0.119 **and** syn 3.0.10 | `~/.cargo/registry` (79 MB in `~/.cargo` overall) |

mise also left links in `~/.local/share/mise/installs/rust/` (`1.100`, `1.100.1`, `latest`).
Already present: mise 2026.12.3, Apple clang 21.0.0 (`/usr/bin`), Homebrew qtbase 6.12.1, and,
from the middle of the task, Homebrew LLVM 23.1.7 and clazy 1.17.1 (installed by the owner).

**Profile and config check.** mise's Rust installer runs `rustup-init --no-modify-path
--default-toolchain none -y`. I verified that in mise's source,
`src/plugins/core/rust.rs` on the main branch, not in the 2026.12.3 tag. The documentation page
does not say it. I ran `mise install rust@1.100.1 cmake@4.5.1 ninja@1.13.2` with no
configuration file (it warned "installed but not activated") and used a wrapper
`spike/x` = `mise exec rust@1.100.1 cmake@4.5.1 ninja@1.13.2 -- "$@"`.

Modification times of the shell profiles before and after the install (02:12:47–02:12:55) were
identical, and so was the sha1 of `~/.config/mise/config.toml`. At the final check,
**`~/.zprofile` had changed at 02:17:54**, five minutes after the install finished. It now holds
`/opt/homebrew/opt/llvm/bin` PATH lines (lines 7–8) and no cargo or rustup line. That matches
the owner's LLVM install and is not rustup. `.zshrc`, `.profile`, `.bash_profile`, `config.fish`
and `~/.config/mise/config.toml` were unchanged throughout.

**Layout** (crate directories `core`, `bridge`, `cli`):

```
spike/CMakeLists.txt  Cargo.toml  Cargo.lock  x (mise exec wrapper)
spike/core/{Cargo.toml,src/lib.rs}           package spike-core, pure
spike/bridge/{Cargo.toml,build.rs,src/lib.rs,src/counter.rs}   package spike_bridge, staticlib + lib
spike/cli/{Cargo.toml,src/main.rs}           package spike-cli, depends on spike-core only
spike/cpp/main.cpp                           QApplication, QMainWindow, QPushButton, Counter
spike/tests/tst_counter.cpp                  Qt Test + CTest
spike/tools/                                 scripts used for the observations
```

`Counter` has the property `total: i32`, the invokable `add(amount)` (which calls
`spike_core::add`), `panicNow`, `panicInThread` and `panicInQueue`, and
`impl cxx_qt::Threading`.

Commands: `./x cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Debug
-DCMAKE_OSX_DEPLOYMENT_TARGET=14.4 [-DCMAKE_CXX_COMPILER=...]`, then `./x cmake --build build`.

**Compilers.** `build/` and `build-rel/` used Apple clang 21.0.0 through `/usr/bin/c++`
(CMakeCache `CMAKE_CXX_COMPILER:FILEPATH=/usr/bin/c++`; LLVM was not yet installed). Every
`b-*-usr*` and `b-apple-*` directory used `/usr/bin/clang++` (Apple clang 21). Every `b-*-llvm*`
and `b-brew-*` directory used `/opt/homebrew/opt/llvm/bin/clang++` (Homebrew clang 23.1.7).

**Which C++ compiler Rust's build scripts used.** Under CMake, Corrosion passes
`CXX_aarch64_apple_darwin=${CMAKE_CXX_COMPILER}`, so the `cc` crate followed CMake's choice (seen
in the logs for both compilers). Under plain `cargo build`, `cc` looked up `CXX`,
`CXX_aarch64_apple_darwin` and the other variants, found none, and used `c++`, which is
`/usr/bin/c++` (Apple clang) even with Homebrew LLVM first on PATH.

**Timings** (Apple clang, debug, crates already downloaded):

| Build | Time |
| --- | --- |
| Configure (includes the FetchContent clone of cxx-qt-cmake and Corrosion over the network) | 3.4–3.9 s |
| Clean build | 6.0 s wall, 22 s CPU |
| Clean release build | 5.6 s |
| Incremental, touch `bridge/src/counter.rs` | 1.4 s |
| Incremental, touch `core/src/lib.rs` | 1.1 s |
| Incremental, touch `cpp/main.cpp` | 0.9 s |
| Incremental, real edit to core | 0.35 s |
| No-op | 0.15 s |

The very first build, with `cxx-qt-lib` still a dependency (default features off), took
**18.4 s wall and 152 s CPU**. Most of that is cxx-qt-lib's C++.

### 3.1 Q1: Does it build and run?

**Yes**, offscreen, with both compilers (observed). Output: `total=1`, then
`event loop still alive at quit, total=1`, exit 0. The executable links the QtWidgets, QtGui and
QtCore frameworks from `/opt/homebrew/opt/qtbase` and `/usr/lib/libc++.1.dylib`. That holds for
the Homebrew-clang build too: it links the system libc++, and it linked against Homebrew Qt and
the Rust static library without trouble.

What the documented path needed that the documentation does not say:

1. **A hyphen in the package name silently breaks the CMake export.**
   - Corrosion names the target `spike_bridge` and sets `CXX_QT_EXPORT_CRATE_spike_bridge=1`.
   - cxx-qt-build checks `CXX_QT_EXPORT_CRATE_${CARGO_PKG_NAME}`, which is `..._spike-bridge`.
   - So nothing was exported: `build/cxxqt/crates/spike_bridge/include` stayed empty and the C++
     failed with `'spike-bridge/src/counter.cxxqt.h' file not found`. Before that,
     `target_link_libraries(... spike-bridge)` had been taken as a plain library name.
   - Fix: a package name with underscores. I found no issue about it in KDAB/cxx-qt.
2. **An unused `cxx-qt-lib` dependency fails the link**:
   `Undefined symbols: _cxx_qt_init_crate_cxx_qt_lib`. The book's "Common issues" describes this
   for Cargo builds. It happened here with CMake. The fix is to use the crate or drop it.
3. **Deployment target mismatch.**
   - With no `MACOSX_DEPLOYMENT_TARGET`, `cc` compiled the generated C++ for macOS 27.0 (the
     SDK's version) while CMake linked for 26.0. Result: 25 `ld: warning: object file ... was
     built for newer 'macOS' version (27.0) than being linked`.
   - Corrosion does not pass `CMAKE_OSX_DEPLOYMENT_TARGET` on to Cargo. I added
     `corrosion_set_env_vars(spike_bridge "MACOSX_DEPLOYMENT_TARGET=${CMAKE_OSX_DEPLOYMENT_TARGET}")`.
   - Homebrew's Qt is built for 14.4 (`ld: warning: ... built for newer version 14.4` at 14.0),
     so 14.4 is the floor on this machine.
4. **`ld: warning: ignoring duplicate libraries: '-lSystem'`** on every link. It comes from
   Corrosion's required libraries plus `-Cdefault-linker-libraries=yes`. Harmless, but it would
   fail a "no warnings" or `-Wl,-fatal_warnings` gate.
5. **Release only: `warning: stripping debug info with rust-objcopy failed: signal: 6
   (SIGABRT)`**, `dyld: Library not loaded: @rpath/libLLVM.dylib`.
   - Corrosion calls `~/.rustup/toolchains/<tc>/bin/cargo` directly, bypassing the rustup proxy.
   - `rust-objcopy`'s rpath (`@loader_path/../lib`) does not find `libLLVM.dylib`, which sits in
     `<tc>/lib`.
   - Reproduced outside CMake by running the toolchain's cargo directly. Through the proxy there
     is no warning.
6. The book's `Cargo.toml` snippet adds the `link_qt_object_files` feature "for statically
   linking Qt 6". It is not needed with Homebrew's dynamic Qt, and the unreleased changelog
   removes the feature.
7. Qt was found through the `Qt::qmake` target: `QMAKE=/opt/homebrew/bin/qmake` was passed to
   Cargo. A plain `cargo build` needs `qmake` or `qmake6` on PATH; without it the build script
   panics with `Could not find Qt installation`.
8. The GUI thread shows up in panic messages as `thread '<unnamed>'`, because `main` is C++.

### 3.2 Q2: Rust lints, everything on

Configuration: `[workspace.lints.rust]` sets every rustc group (`warnings`, `deprecated-safe`,
`future-incompatible`, `keyword-idents`, `let-underscore`, `nonstandard-style`,
`refining-impl-trait`, `rust-2018-compatibility`, `rust-2018-idioms`, `rust-2021-compatibility`,
`rust-2024-compatibility`, `unknown-or-malformed-diagnostic-attributes`, `unused`) at
priority -1. `[workspace.lints.clippy]` sets `all`, `pedantic`, `nursery`, `cargo` and
`restriction` at priority -1.

With `deny`, the first crate to fail (`core`) stopped its dependents, so I counted at `warn`
(the same lints fire either way). The command was
`cargo clippy --workspace --all-targets --message-format=json`, classified by
`tools/classify.py`.

**Groups only:**

| Where | Findings | Lints |
| --- | --- | --- |
| (a) `core` (hand-written) | 4 | `blanket_clippy_restriction_lints`, `default_numeric_fallback`, `implicit_return`, `missing_inline_in_public_items` |
| (b) `bridge`, hand-written | 20 | `missing_inline_in_public_items` 4, `missing_panics_doc` 3, `panic` 3 (deliberate), `absolute_paths` 2, `arbitrary_source_item_ordering` 2, `blanket_clippy_restriction_lints` 1 (plus 1 in `build.rs`), `let_underscore_must_use` 1, `let_underscore_untyped` 1, `missing_docs_in_private_items` 1, `module_name_repetitions` 1, `multiple_crate_versions` 1 |
| (c) generated by the macros | 3 | `exhaustive_structs`, `unnecessary_box_returns` (span is `#[cxx_qt::bridge]`), `inline_trait_bounds` (span is the user's own `type Counter = super::CounterRust;` line, not an expansion) |
| `cli` | 2 | `blanket_clippy_restriction_lints`, `print_stdout` |

`multiple_crate_versions` reports `syn` 2.0.119 (cxx-qt-gen, cxx-qt-macro, thiserror-impl)
alongside 3.0.10 (cxx-gen, cxxbridge-macro, serde_derive). CXX-Qt's stack alone breaks
`clippy::cargo`.

**Adding every allow-by-default rustc lint** (62 of them, from `rustc -W help`):

- 8 are unknown on stable and each produces `unknown_lints` in every crate:
  `unqualified_local_imports`, `shadowing_supertrait_items`,
  `resolving_to_items_shadowing_supertrait_items`, `non_exhaustive_omitted_patterns`,
  `must_not_suspend`, `multiple_supertrait_upcastable`, `implicit_provenance_casts`,
  `deprecated_llvm_intrinsic`. They are listed by `rustc -W help` but feature-gated.
- New findings in generated code: `unsafe_code` ×10, all inside the bridge module. Spans:
  `#[qproperty(i32, total)]` (an unsafe block), each `#[qinvokable]` (unsafe fn plus
  `#[unsafe(export_name)]`), and `type Counter` (`export_name`).
- New findings in hand-written code: `missing_docs` on the bridge module (it went away when I
  added a `///` to the module, so it is hand-written), `missing_copy_implementations`,
  `missing_debug_implementations` (the Rust struct), and `unused_results` ×3 (two
  `thread::spawn` calls, and `CxxQtBuilder::build()`, which returns an `Interface`).

**Lints that fire only on generated code** (seen): `exhaustive_structs`,
`unnecessary_box_returns`, `inline_trait_bounds`, `unsafe_code`.

**Span attribution is unreliable.** CXX-Qt re-spans generated items onto the user's tokens, so
classifying by span alone puts `inline_trait_bounds` and `unsafe_code` on hand-written lines.

**Clippy hides most of the generated code.** The expansion (808 lines, from
`RUSTC_BOOTSTRAP=1 cargo rustc -- -Zunpretty=expanded`) contains:

- 9 `#[allow(dead_code)]` and 2 `#[allow(unused_unsafe)]`;
- `#[allow(clippy::unnecessary_box_returns)]`, `clippy::needless_maybe_sized`,
  `clippy::boxed_local`, `clippy::unknown_lints` and `unused_attributes`;
- 51 `#[doc(hidden)]` and 91 occurrences of `unsafe`.

Clippy skips spans from macro expansion. Linting the expanded text as ordinary source (partial:
it does not compile cleanly, E0133/E0658/E0433) showed in the passes that did run:

- 77 `unsafe_code`, 21 `unused_qualifications`;
- 18 `allow_attributes`, 18 `allow_attributes_without_reason`;
- 4 `inline_trait_bounds`, 3 `single_char_lifetime_names`, and so on.

**Can generated code be excluded without touching hand-written code?**

- **Attributes on the bridge module**: refused by CXX-Qt 0.10.0 itself.
  `#[allow(unsafe_code)]` above `#[cxx_qt::bridge]` gives *"Unsupported attribute! The only
  attributes allowed on this item are doc, cxx_qt::bridge"*. On the `#[qobject]` type the
  allowed list is `cxx_name, rust_name, namespace, cfg, doc, qobject, base, qml_element,
  qml_uncreatable, qml_singleton, qproperty`.
  The **unreleased** changelog adds `#[allow(...)]` pass-through on `#[qobject]`, `#[qsignal]`,
  `#[qenum]`, methods and `#[inherit]`, but not on the module. That is suppression in source,
  which the project forbids anyway.
- **Generated files outside the crate's lint scope**: not available for Rust. The generated Rust
  is proc-macro output inside the crate, not a file. Only the C++ goes to files (in `OUT_DIR`).
- **Per-crate lint table**: the narrowest exclusion that works. Cargo refuses to mix the two
  forms: *"cannot override `workspace.lints` in `lints`, either remove the overrides or
  `lints.workspace = true` and manually specify the lints"*. So `bridge` needs its own complete
  copy of the table. Inherent `impl qobject::Counter` blocks must be in the same crate as the
  bridge, so an exclusion granted to `bridge` also covers its hand-written methods. They can be
  kept to one-line delegations into another crate.
- **`forbid` is incompatible with the generated code.** With the groups at `forbid` in a
  bridge-only table, each generated `#[allow]` produced "allow(X) incompatible with previous
  forbid" (`forbidden_lint_groups`, a future-incompatibility warning). That came to 9 warnings:
  `dead_code` ×2, `unused_unsafe`, `unused_attributes`, `clippy::unnecessary_box_returns`,
  `items_after_statements`, `no_effect_underscore_binding`, `unsafe_derive_deserialize`,
  `use_self`. The last few come from the inner `#[cxx::bridge]` expansion. Under
  `warnings = "deny"` they would be errors. `deny` works; `forbid` does not.

**`unsafe_code = "forbid"`:**

- In `core` and `cli` it holds; no findings.
- In `bridge` there are 10 errors, every one generated. No hand-written line in the bridge
  needed `unsafe`.
  - Breakdown: 4 × "declaration of an `unsafe` function" (one per `#[qinvokable]`),
    5 × "usage of the unsafe `export_name` attribute" (the 4 invokables plus `type Counter`),
    1 × "usage of an `unsafe` block" (`#[qproperty]`).
  - So `bridge` cannot carry `forbid` or `deny` for `unsafe_code`. It must be `allow` in its
    own table, and then hand-written `unsafe` in the bridge is not caught by that lint.
  - Two things will add `unsafe` to hand-written bridge code: `#[inherit] unsafe fn
    begin_insert_rows` for item models (as in the book's example), and `cc_builder`, which is an
    `unsafe fn`, in `build.rs` if generated-C++ flags are set there.

**`clippy::allow_attributes`, `allow_attributes_without_reason`, `blanket_clippy_restriction_lints`:**

- The first two gave zero findings on the real build, although the expansion contains 18
  `#[allow]`s: they are in macro output, which Clippy skips.
- `blanket_clippy_restriction_lints` fires once per crate *because* `restriction` is enabled as
  a group (it sits in `clippy::suspicious`, part of `all`). With `all` at `forbid` it cannot be
  allowed back, so `restriction` cannot be enabled at all. With `all` at `deny`, allowing that
  one lint works.

**Restriction lints observed contradicting each other** (a probe module in `core`, then
removed):

- `implicit_return` against `needless_return` (style);
- `separated_literal_suffix` against `unseparated_literal_suffix`;
- `pub_with_shorthand` against `pub_without_shorthand`;
- `implicit_return` against `let_and_return`;
- `question_mark_used` fired on `?`, but a `let ... else { return None }` did not trigger
  `question_mark`, so that pair was not confirmed;
- `semicolon_inside_block` fired on `{ x += 1 };`, but `semicolon_outside_block` did not fire on
  `{ x += 1; }` (single line), so that pair was not confirmed either;
- `blanket_clippy_restriction_lints` against enabling `restriction` at all.

### 3.3 Q3: Panics (Apple clang, `build/` and `build-rel/`)

`./build/spike <mode>`, offscreen. The process exit status is shown.

| Panic site | abort, debug | abort, release | unwind, debug | unwind, release |
| --- | --- | --- | --- | --- |
| (a) invokable on the GUI thread | **134 / SIGABRT** | 134 / SIGABRT | 134 / SIGABRT | 134 / SIGABRT |
| (b) thread Rust spawned | **134 / SIGABRT** | 134 / SIGABRT | **0: thread dies, app carries on** (`event loop still alive at quit`) | **0**, same |
| (c) closure queued through `qt_thread().queue` | **134 / SIGABRT** | 134 / SIGABRT | 134 / SIGABRT | 134 / SIGABRT |

What was printed:

- With `abort`: `thread '<unnamed>' (id) panicked at bridge/src/counter.rs:47:9:` followed by
  the message and the `RUST_BACKTRACE` note.
- With `unwind`, (a) and (c) print the panic and then a second one: `panicked at
  .../cxx-1.0.205/src/unwind.rs:37:9: panic in ffi function
  spike_bridge::counter::qobject::Counter::panic_now, aborting.` For (c) the function named is
  `...::cxx_qt_ffi_Counter_cxxQtThreadQueue::func`.
- This is cxx's `prevent_unwind` guard: a panic inside the guard aborts the process before it
  can unwind into C++. The queued closure goes through a `rust::Fn` (an `extern "Rust"`
  function), which is why it is covered too.

So the project's "abort on panic" rests on `panic = "abort"` only for case (b), which is the
case that matters most for engine threads.

The same aborts happen in the ASan/UBSan builds with both compilers (exit 134, no sanitizer
report).

**`cargo test` with `panic = "abort"` in dev and release:** nothing breaks and no warning is
printed. Cargo ignores the setting for the test harness:

- a `#[should_panic(expected = "boom")]` test passed;
- a plain `panic!` failed only its own test (`3 passed; 1 failed`);
- the `spike_bridge` lib test binary linked against Qt through Cargo and ran (0 tests).

So unit tests always run with unwinding. Abort behaviour can only be tested through a built
binary, as here.

### 3.4 Q4: C++ warnings

**Hand-written C++** (`cpp/main.cpp`, `tests/tst_counter.cpp`, which include the generated
`counter.cxxqt.h`):

- `-Wall -Wextra -Wpedantic -Werror` was clean with Apple clang 21 and with Homebrew clang 23.
  Qt is included as `-isystem` and the generated include directory as `-I`.
- `-Weverything -Wno-c++98-compat -Wno-c++98-compat-pedantic -Wno-padded` (both compilers;
  counts are warnings, deduplicated):

| Source | Apple clang 21 | Homebrew clang 23 |
| --- | --- | --- |
| `cxx-qt/thread.h` | `-Wshadow-uncaptured-local` 8, `-Wshadow-field-in-constructor` 2 | same |
| `rust/cxx.h` | `-Wundefined-func-template` 2 | same |
| `spike_bridge/src/counter.cxxqt.h` | `-Wsuggest-destructor-override` 2 | same |
| `tst_counter.moc` (AUTOMOC of hand-written code) | `-Wctad-maybe-unsupported` 4 | same, plus `-Wunsafe-buffer-usage-in-libc-call` 1 |
| `main.cpp`, `tst_counter.cpp` themselves | nothing | nothing |

With `SPIKE_SYSTEM_GENERATED=ON`, that is `set_target_properties(spike_bridge PROPERTIES SYSTEM
ON)` on the Corrosion target, `build.ninja` shows `-isystem .../cxxqt/crates/spike_bridge/include`
instead of `-I`. Every generated, CXX-Qt and cxx header finding disappeared; only the moc lines
remained (both compilers). The moc output of our own `Q_OBJECT` classes stays in our targets
whatever is done.

**Generated C++ sources** (`counter.cxx.cpp`, `counter.cxxqt.cpp`, `moc_counter.cxxqt.h.cpp`,
initialisers) are compiled by `cc` inside the build script, never by CMake, so CMake target
flags do not reach them.

- Passing `CXXFLAGS` (through `corrosion_set_env_vars`) reaches every crate that uses `cc`.
  `-Wall -Wextra -Wpedantic -Werror` then failed while building **cxx-qt itself**: 152 × `error:
  #include_next is a language extension [-Wgnu-include-next]` in Homebrew's forwarding headers
  (`/opt/homebrew/include/QtCore/*.h`). qt-build-utils adds Qt's include directories with `-I`,
  not `-isystem`.
- Scoped to the bridge crate through `CxxQtBuilder::cc_builder(|cc| cc.flag(...))`, the build
  failed the same way, until I also passed `-isystem/opt/homebrew/include/QtCore
  -isystem/opt/homebrew/include -iframework/opt/homebrew/lib`. Then `-Wall -Wextra -Wpedantic
  -Werror` built cleanly.
- `-Weverything` (same `-Wno` set) on the bridge's generated C++, scoped by `cc_builder`:

| File | Both compilers | Homebrew clang 23 only |
| --- | --- | --- |
| `counter.cxx.cpp` | `-Wmissing-prototypes` 12, `-Wundefined-func-template` 1 | |
| `cxx-qt/thread.h` | `-Wshadow-uncaptured-local` 12, `-Wshadow-field-in-constructor` 3 | `-Wlifetime-safety-intra-tu-constructor-suggestions` 1 |
| moc output | `-Wctad-maybe-unsupported` 4 | `-Wunsafe-buffer-usage` 2, `-Wunsafe-buffer-usage-in-libc-call` 1 |
| `counter.cxxqt.h` | `-Wsuggest-destructor-override` 3 | |
| `rust/cxx.h` | `-Wundefined-func-template` 2 | |
| `counter.cxxqt.cpp` | `-Wshadow-uncaptured-local` 1 | |
| `public-initializer.cpp` | `-Wnewline-eof` 1, `-Wmissing-prototypes` 1 | |
| `cxx-qt/casting.h` | | `-Wlifetime-safety-intra-tu-suggestions` 1 |

There is an open issue for an option to make warnings errors in cxx-qt-build (#650).

**Qt strictness macros** (taken from `qtconfigmacros.h` in 6.12.1).
`QT_ENABLE_STRICT_MODE_UP_TO=0x060C00` defines:

- `QT_DISABLE_DEPRECATED_UP_TO`;
- for 6.0: `QT_NO_FOREACH`, `QT_NO_CAST_TO_ASCII`, `QT_NO_CAST_FROM_BYTEARRAY`,
  `QT_NO_URL_CAST_FROM_STRING`, `QT_NO_NARROWING_CONVERSIONS_IN_CONNECT`,
  `QT_NO_JAVA_STYLE_ITERATORS`;
- 6.6: `QT_NO_QEXCHANGE`; 6.7: `QT_NO_CONTEXTLESS_CONNECT`; 6.8: `QT_NO_QASCONST` and
  `QT_USE_NODISCARD_FILE_OPEN`; 6.9: `QT_NO_QSNPRINTF`;
- 6.12: `QT_LEAN_HEADERS=2`, `QT_NO_DISCONNECT_CONST_CONNECTION`, `QT_NO_QPAIR`,
  `QT_NO_SINGLE_ARGUMENT_QHASH_OVERLOAD`.

It does **not** define `QT_NO_CAST_FROM_ASCII` or `QT_NO_KEYWORDS`.

Results:

- Hand-written C++, with each macro alone and with all together (strict mode 6.12,
  `QT_NO_CAST_FROM_ASCII`, `QT_NO_KEYWORDS`, `QT_USE_QSTRINGBUILDER`,
  `QT_NO_CAST_FROM_BYTEARRAY`): builds. I confirmed that the `-D`s reach the compile line, and a
  planted `return "x";` into `QString` fails under `QT_NO_CAST_FROM_ASCII`.
- Generated C++ through `cc_builder`, with the same set each alone and together, plus
  `QT_LEAN_HEADERS=2`: builds.
- **`QT_NO_DEBUG_STREAM` breaks the generated code**: `cxx-qt/thread.h:79:9: error: no matching
  member function for call to 'warning'` (6 errors). It is not a strictness macro, but it is the
  one tried that broke.

### 3.5 Q5: Analysers (present from mid-task; checked again at the end: `brew --prefix llvm` gives `/opt/homebrew/opt/llvm`, and `clazy-standalone` is `/opt/homebrew/bin/clazy-standalone`)

**clang-tidy 23.1.7, `-checks='*'` (602 checks).** Hand-written files run against the compile
database of a Homebrew-clang build.

- In clang-tidy 23 the default header filter already shows every non-system header: the default
  run and `--header-filter=.*` gave identical output.

| Run | Total | rust/cxx.h | cxx-qt headers | generated bridge headers | moc of our test | main.cpp | tst_counter.cpp |
| --- | --- | --- | --- | --- | --- | --- | --- |
| generated dir as `-I` | 729 | 489 | 93 | 37 | 49 | 44 | 17 |
| generated dir `SYSTEM` | 112–118 | 0 | 0 | 0 | 49–54 | 45 | 18 |
| `--exclude-header-filter='.*/cxxqt/crates/.*'` | 111 | 1 left | | | 49 | 44 | 17 |

The ranges in the `SYSTEM` row come from two compile databases; the larger includes
`-Weverything`, which adds `clang-diagnostic-*` lines.

Hand-written files only, under `SYSTEM`, by check:

- `llvmlibc-callee-namespace` 14, `llvmlibc-restrict-system-libc-headers` 12,
  `misc-include-cleaner` 9, `fuchsia-default-arguments-calls` 8;
- `modernize-use-trailing-return-type` 5, `readability-redundant-lambda-parameter-list` 4;
- `llvmlibc-implementation-in-namespace` 2, `cppcoreguidelines-pro-type-vararg` 2,
  `cert-err33-c` 2;
- one each: `readability-convert-member-functions-to-static`, `misc-use-internal-linkage`,
  `misc-const-correctness`, `llvm-include-order`, `readability-magic-numbers`.

`misc-include-cleaner` gets the generated header wrong: `counter.cxxqt.h` "is not used
directly" and "no header providing "Counter" is directly included". That is a CXX-Qt
interaction.

**Generated C++ TUs** (a compile database built by hand: `-std=c++17`, export include directory,
Qt as `-isystem`): **872** findings.

- By file: `rust/cxx.h` 438, `counter.cxx.cpp` 114, moc 113, `cxx-qt/thread.h` 43,
  `counter.cxxqt.h` 33, `counter.cxxqt.cpp` 30, `counter.cxx.h` 20, the other `cxx-qt/*.h` 66,
  initialisers 15.
- Top checks: `modernize-use-trailing-return-type` 240, `llvmlibc-callee-namespace` 81,
  `fuchsia-overloaded-operator` 74, `llvmlibc-restrict-system-libc-headers` 51,
  `misc-include-cleaner` 42, `llvmlibc-inline-function-decl` 42.
- Contradicting pair seen: `portability-avoid-pragma-once` 10 against `llvm-header-guard` 10.

**clazy 1.17.1 at every check** (96: 29 manual, 29 level 0, 23 level 1, 15 level 2).

- It needs `--extra-arg=-resource-dir=$(/opt/homebrew/opt/llvm/bin/clang -print-resource-dir)`;
  without it, `fatal error: 'stdbool.h' file not found` and nothing is analysed.
- The manual check `compare-member-check` crashes clazy-standalone with SIGSEGV (exit 139),
  every run. All results below exclude it.
- Hand-written files, generated directory as `-I`: 13 findings.
  - `clazy-qproperty-type-mismatch` 4, in `counter.cxxqt.h`: a false positive, `::std::int32_t`
    against `int`.
  - `clazy-rule-of-three` 4 and `clazy-copyable-polymorphic` 2, in `rust/cxx.h`.
  - `clazy-ifndef-define-typo` 2, in Qt's own **system** header `qconstructormacros.h` (clazy
    does not filter that check by system header).
  - `clazy-ctor-missing-parent-argument` 1, in our test.
- With `SYSTEM`: 3 (the Qt false positive ×2 and our 1).
- With `--ignore-dirs='.*/(cxxqt|opt/homebrew)/.*'`: 1, ours.
- Generated TUs: 18 (`qproperty-type-mismatch` 6, `rule-of-three` 6, `copyable-polymorphic` 3,
  `ifndef-define-typo` 3).

**Narrowest ways to keep generated code out:**

- for compiler warnings, clang-tidy and clazy over hand-written TUs: `SYSTEM` on the one
  imported target;
- or, for clang-tidy, `--exclude-header-filter` on the export directory, and for clazy
  `--ignore-dirs`;
- and leave the generated TUs out of the analysed file list entirely. They are not in CMake's
  compile database anyway: `cc` builds them.

### 3.6 Q6: Headless test

Homebrew `qtbase` 6.12.1 ships `QtTest.framework` (observed in `/opt/homebrew/opt/qtbase/lib`).
`tst_counter` creates `Counter`, calls `add(2)` and `add(3)`, and checks `getTotal() == 5`,
`property("total").toInt() == 5` and two `totalChanged` emissions. Under CTest with
`ENVIRONMENT QT_QPA_PLATFORM=offscreen`: `1/1 Test #1: tst_counter ... Passed 0.02 sec`
(Apple clang). It also passed in the Homebrew-clang build.

CXX-Qt's own example skips offscreen on macOS ("due to the static linking in our CI on macOS we
can't load the offscreen plugin"). With Homebrew's dynamic Qt the offscreen plugin loaded fine.

### 3.7 Q7: Sanitizers (C++ side only)

`-fsanitize=address,undefined -fno-omit-frame-pointer -fno-sanitize-recover=all` on the
`spike` and `tst_counter` targets, compile and link. The Rust static library is not
instrumented.

- **Apple clang 21:** links (`@rpath/libclang_rt.asan_osx_dynamic.dylib`). The app runs
  (exit 0), `tst_counter` passes, panics still abort with exit 134.
- **Homebrew clang 23:** the same, linking
  `/opt/homebrew/opt/llvm/lib/clang/23/lib/darwin/libclang_rt.asan_osx_dynamic.dylib` by
  absolute path.
- Nothing else was odd. No sanitizer report appeared.

### 3.8 Q8: `cli` without Qt

`cargo build -p spike-cli` built it in 0.11 s and it prints `42`. `otool -L
target/debug/spike-cli` shows only `/usr/lib/libSystem.B.dylib`. `cargo tree -p spike-cli`:
`spike-cli -> spike-core`. Note that `cargo build --workspace` also builds `bridge`, which needs
`qmake` on PATH, so a machine without Qt must build with `-p`.

## 4. Known conflicts and pitfalls (concrete)

1. **A hyphenated package name breaks the CMake export silently** (§3.1). Name the bridge
   package with underscores. Observed; no issue found.
2. **Corrosion does not pass on `CMAKE_OSX_DEPLOYMENT_TARGET`**, and `cc` then uses the SDK
   version (27.0). Set `MACOSX_DEPLOYMENT_TARGET` for the crate yourself. Observed.
3. **The release build warns that `rust-objcopy` failed** whenever Cargo is called without the
   rustup proxy, which is what Corrosion does. It breaks a "no warnings" gate. Workarounds
   (**not tried**): `[profile.release.build-override] strip = false`, or pointing
   Corrosion at the proxy (`Rust_CARGO`).
4. **`ld: warning: ignoring duplicate libraries: '-lSystem'`** on every link. Observed.
5. **Qt headers reach `cc` through `-I`**, so any `-Wpedantic` in the build script fails on
   Homebrew's `#include_next` forwarding headers unless Qt is re-added as `-isystem`. Observed.
6. **Generated code requires `unsafe_code` to be allowed for the whole bridge crate.** It
   refuses lint attributes in 0.10.0. `forbid` at group level clashes with its `#[allow]`s.
   Observed.
7. **`clippy::cargo` cannot pass**: syn 2 and syn 3 both in the graph through CXX-Qt and cxx.
   Observed.
8. **cxx-qt-cmake 0.10.0 pins Corrosion 0.5.2**, one minor release behind (0.6.1). Verified.
9. **Testing and platform coverage (verified from the v0.10.0 workflow file).**
   - CI runs ubuntu-24.04, macos-15 (arm64), macos-15-intel and windows-2022. There is **no
     Linux arm64 or Windows arm64** runner.
   - CI's Qt versions are 5.15.2, 6.7.3 and 6.10.1, not 6.12.
   - The README says "tested on CI on Linux, Windows, macOS, and WebAssembly" and does not
     mention arm64.
10. **Windows, from the book (verified, not tried):** Rust links the release MSVC runtime, so
    the whole program must use `/MD` (`CMAKE_MSVC_RUNTIME_LIBRARY=MultiThreadedDLL`), with
    `MAP_IMPORTED_CONFIG_DEBUG RELEASE` on every Qt target in Debug builds. The README asks for
    Developer Mode and `core.symlinks` only to clone CXX-Qt's own repository.
11. **1.0 is not close (verified).**
    - Issue #555, "Stabilizing 1.0 API", has been open since 2023 and was last updated in 2024.
    - There is no milestone, and the README still says "early development and the API changes
      frequently".
    - Releases come roughly every two to six months: 0.8.0 2025-12-18, 0.8.1 2026-02-17,
      0.9.0 2026-06-23, 0.9.1 2026-07-03, 0.10.0 2026-08-24.
    - The build-system environment variables are documented as SemVer-exempt.
12. **Other open issues that matter (verified):**
    - #1495: `-Wsfinae-incomplete` from `qstring.h` with Qt 6.11 under GCC 16, through
      cxx-qt-lib;
    - #853: a Clang 17 `-Wreturn-type-c-linkage` warning;
    - #650: no option to make C++ warnings errors in cxx-qt-build;
    - #1493: cxx-qt-build panics writing `.qmlls.ini` into a read-only checkout (QML only).
13. **Unreleased changes already on main (verified, in the changelog):**
    - `QT_NO_DEBUG` is now defined in release builds (it used to be missing, so `Q_ASSERT`
      stayed active);
    - Qt modules are linked in a stable order (builds were not reproducible before);
    - lint `#[allow]` pass-through on items;
    - removal of `link_qt_object_files`.
14. **Item models (verified from the book and examples, not built).** A `QAbstractItemModel` or
    `QAbstractListModel` subclass is declared with `#[base = QAbstractListModel]`.
    - Base-class methods are bound with `#[inherit]`; `beginInsertRows` and its relatives are
      declared `unsafe fn` in the book's example.
    - Virtuals such as `data` and `rowCount` are overridden with `#[cxx_override]`.
    - `QModelIndex` and `QVariant` come from cxx-qt-lib.
    - There is no ready-made model binding in cxx-qt-lib 0.10.0 apart from the `ItemFlag` and
      `ItemDataRole` enums added in 0.10.0.
15. **Threading helper (verified from source, observed).**
    - `CxxQtThread<T>::queue(FnOnce(Pin<&mut T>) + Send + 'static) -> Result<(),
      ThreadingQueueError>` posts through `QMetaObject::invokeMethod(..., Qt::QueuedConnection)`.
    - The closure runs on the object's thread "while holding a lock on the Rust object".
    - It returns `ObjectDestroyed` after the object is gone.
    - The queue is unbounded (it is Qt's event queue), as the architecture already assumes.
16. **Panics (verified in documentation, then observed).**
    - CXX-Qt's book and source say nothing about panics.
    - cxx documents: *"If a panic occurs in any extern "Rust" function, regardless of whether it
      is declared by the CXX bridge to return Result, a message is logged and the program calls
      Rust's `std::process::abort`."*
    - In unwind builds this works by a guard whose drop panics a second time. The process
      signal is documented as "not guaranteed and not stable"; here it was SIGABRT.

## 5. Choices that are the owner's

1. **The bridge crate's lint table.** Cargo will not let the bridge inherit the workspace table
   and override parts of it, and CXX-Qt refuses lint attributes. The only exclusion short of
   source attributes is a complete separate `[lints]` table for `bridge`, with at least
   `unsafe_code = "allow"` and whatever generated-only lints you grant. Its scope is the whole
   bridge crate, hand-written impls included.
2. **`deny` against `forbid`** for the groups. `forbid` clashes with generated `#[allow]`s and
   makes `restriction` impossible to enable.
3. **How strict the generated C++ build is.** One option is to leave cc's defaults, accepting
   no gate on the generated `.cpp`. The other is to write an `unsafe` `cc_builder` call in
   `build.rs` that re-adds Qt as `-isystem` and adds `-Werror`, coupling the build to CXX-Qt's
   "no stability guarantees" `cc::Build`.
4. **Which compiler the gate uses on macOS.**
   - Both compilers built, linked (Homebrew Qt, the Rust staticlib, libc++ from `/usr/lib`),
     tested and ran under sanitizers.
   - Homebrew clang 23 adds `-Wunsafe-buffer-usage*` and `-Wlifetime-safety-*` findings in moc
     and CXX-Qt headers under `-Weverything`.
   - A plain `cargo build` uses Apple clang unless `CXX` is set. Only CMake makes the two agree.
5. **Whether to wait for the next CXX-Qt release** (attribute pass-through, `QT_NO_DEBUG` fix,
   reproducible link order) before stage 0 fixes its configuration.
6. **Corrosion as found or as fetched.** cxx-qt-cmake fetches 0.5.2 over the network at
   configure time unless a Corrosion of at least 0.5.2 is already installed. Building offline
   or reproducibly means providing one.

## 6. Sources (all read 2026-12-07)

- crates.io API: https://crates.io/api/v1/crates/cxx-qt (and `cxx-qt-build`, `cxx-qt-lib`, `cxx`, `cxx-build`)
- Releases: https://github.com/KDAB/cxx-qt/releases/tag/v0.10.0, https://github.com/KDAB/cxx-qt-cmake/releases, https://github.com/corrosion-rs/corrosion/releases
- Changelog (main, including Unreleased): https://github.com/KDAB/cxx-qt/blob/main/CHANGELOG.md
- README: https://github.com/KDAB/cxx-qt/blob/main/README.md
- Book at v0.10.0, CMake integration: https://github.com/KDAB/cxx-qt/blob/v0.10.0/book/src/getting-started/5-cmake-integration.md (published at https://kdab.github.io/cxx-qt/book/getting-started/5-cmake-integration.html)
- Book, build systems, common issues, build-system internals, traits, generated QObject: `book/src/concepts/build_systems.md`, `book/src/common-issues.md`, `book/src/internals/build-system.md`, `book/src/bridge/traits.md`, `book/src/concepts/generated_qobject.md` at tag v0.10.0
- Threading source: https://github.com/KDAB/cxx-qt/blob/v0.10.0/crates/cxx-qt/src/threading.rs and `crates/cxx-qt/include/thread.h`
- cxx-qt-build export logic: `crates/cxx-qt-build/src/dir.rs`, `lib.rs` (`crate_name()` = `CARGO_PKG_NAME`), and `cc_builder` docs, at v0.10.0
- cxx-qt-cmake: https://github.com/KDAB/cxx-qt-cmake/blob/0.10.0/cmake/CxxQt.cmake
- CI matrix: https://github.com/KDAB/cxx-qt/blob/v0.10.0/.github/workflows/github-cxx-qt-tests.yml
- Examples: `examples/qml_minimal`, `examples/qml_features/rust/src/{threading,custom_base_class}.rs` at v0.10.0
- Issues: https://github.com/KDAB/cxx-qt/issues/555, /650, /853, /1493, /1495
- cxx on panics: https://cxx.rs/binding/result.html, https://docs.rs/cxx/latest/src/cxx/unwind.rs.html
- mise Rust docs: https://mise.jdx.dev/lang/rust.html. mise source: https://github.com/jdx/mise/blob/main/src/plugins/core/rust.rs (`--no-modify-path`)
- Qt strict mode: `/opt/homebrew/lib/QtCore.framework/Headers/qtconfigmacros.h` (Qt 6.12.1), which points to https://doc.qt.io/qt-6/qtglobal.html#QT_ENABLE_STRICT_MODE_UP_TO

Spike logs and outputs referred to above: `spike/logs-*.txt`, `spike/*.build.log`,
`spike/lint-*.json`, `spike/expanded-bridge.rs`, `spike/tidy/`, `spike/gen-everything-*.log`.
