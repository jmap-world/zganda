# Stage 3 research: readers for WARC and TOML, and three Renovate facts

Researched 2026-12-09 on a Mac (macOS, arm64). Toolchain: cargo 1.100.1 and clippy 0.1.100 (the `mise.toml` pin); cargo-deny 0.22.3, the pin.

"verified" means I ran it or read it today. "recalled" means memory only. Everything is in `/private/tmp/claude-501/s/037488178697/scratchpad/stage3/readers/`:

- **Scratch packages**
  - `a_warc/` (crate `warc`)
  - `b_rustwarc/` (`rust_warc`)
  - `d_fastwarc/` (`fastwarc`)
  - `c_toml/` (`toml`)
- **Test files:** `data/`, built by `mkdata.py`.
- **Lock-file experiments:** `lockcopy/`, `fullcopy/` and `variants*/`.

The repository was not touched; `git status` shows only the untracked research directory.

## What I would propose

**WARC: `rust_warc` 1.2.0 behind a thin wrapper of our own in `zganda-testkit`, if the developer accepts it. Otherwise a reader of our own on `winnow`.** Of the five WARC readers I tried, only `rust_warc` passes `deny.toml`, builds from `&[u8]` and refuses every malformed file I wrote.

- **What it is.** MIT, 389 lines, zero dependencies, no `unsafe`, no I/O or threads. It adds one crate to `Cargo.lock`.
- **How it reads.** `WarcReader::new(&[u8])` works because `&[u8]` is `BufRead`. Each record yields a `HashMap` of headers (names compared in lower case) and the block as `Vec<u8>`, byte for byte.
- **Fault 1: unbounded allocation.** It allocates `vec![0; Content-Length]` before reading the block. A crafted length of 2^62 aborts the process with "memory allocation failed", and `u64::MAX` panics with "capacity overflow" (verified). In the fast group (`panic = "abort"`) that kills the whole test binary, not one trial.
- **Fault 2: no hostile-input guarantee.** The crate cannot be made safe against hostile input from the outside, so a fuzz target on the wrapper would find this at once.
- **Mitigation 1: pre-scan.** Before calling the crate, the wrapper could scan every `Content-Length` line in the file and refuse any value larger than the file. That is a few lines, but it is code of our own beside the crate.
- **Mitigation 2: files we wrote.** Since the corpus holds files we wrote, the fault can only fire on a corrupted or planted file, not on a recording.
- **Other gaps.**
  - It keeps the first value of a repeated header.
  - It needs UTF-8 headers.
  - It has no MIT licence file in the package, although `Cargo.toml` says MIT.

**The alternative is a reader of our own on `winnow`, about 120 to 150 lines plus tests.** Rule 3 says to use an established tool first, and `rust_warc` is one. But the fault above and the abandoned state of the field (below) make a reader of our own a fair choice. `docs/Parsing.md` and the `winnow` row of `DEPENDENCIES.md` already require a fuzz target for the first grammar, which either route needs.

**TOML: `toml` 1.2.3, already in `Cargo.lock`, with `default-features = false, features = ["parse", "serde"]`.** Adding it to `zganda-testkit` adds zero packages to the lock (verified on a copy of the full workspace). It is clean under the root lint tables, `cargo deny` and `unsafe_code` forbid. `#[serde(deny_unknown_fields)]` refuses unknown fields with a located message.

A caller meets them like this:

```rust
// in a files::Directory { check: |bytes| { ... } }
let archive = zganda_testkit::warc::read(bytes).expect("recording parses");
let register = zganda_testkit::register::read(bytes).expect("register parses");
```

## The field

### WARC readers

All crates.io facts below were read from the crates.io API today (verified).

| Crate | Latest, date | Releases in 12 months | Owner | Licence | Fit |
| --- | --- | --- | --- | --- | --- |
| `warc` 0.4.0 | 2024-11-27 | 0 (12 in all) | one person (`jedireza`) | MIT | **Rejected.** Pulls `chrono`, which fails `deny.toml` (below). |
| `rust_warc` 1.2.0 | 2026-02-06 | 1 (3 in all) | one person (`orottier`) | MIT | **Best.** See the proposal. |
| `warc-rs` 0.3.5 (fork of `warc`) | 2026-11-17 | 8 | one person (`dentiny`) | MIT | **Rejected.** Async-only (`AsyncBufRead`) and still uses `chrono`. |
| `fastwarc` 2.1.0 | 2026-11-27 | 15 | one person (`phoerious`) | Apache-2.0 | **Rejected.** See the rejections below. |
| `warcat` 0.3.4 | 2025-06-02 | 0 | one person (`chfoo`) | MPL-2.0 | **Rejected.** A command-line tool with a library; 118 crates added and a licence not in `deny.toml`. |
| `warc_parser` 2.0.0 | 2019-09-18 | 0 | one person | MIT | **Rejected.** Uses `nom` 4; unmaintained for seven years. |
| `another_rust_warc` 0.0.1 | 2025-03-21 | 0 | one person | MIT | **Rejected.** One release; code is a copy of `rust_warc`'s, minus its tests. |
| `use-warc`, `wacksy`, `c2pa-warc`, `fetchling-formats`, `warc-parquet` | various | n/a | n/a | n/a | Not readers of a block, or tied to other tools (labels only, a WACZ writer, C2PA embedding, a web fetcher, a Parquet converter). Not tried. |

#### Per-crate facts

| Crate | Features, gzip | Adds to our lock | `unsafe` in its source | MSRV | `deny.toml` result |
| --- | --- | --- | --- | --- | --- |
| `warc` | `default = ["gzip"]`; `default-features = false` avoids it | 43 without gzip, 48 with: `chrono`, `nom` 7, `url` with the whole ICU stack, `uuid` 0.8 and `windows-*` | 0; no `forbid` | none declared | **Fails** (below) |
| `rust_warc` | none, no gzip at all | **1** (itself) | 0; no `forbid` | none declared | **Passes** all four checks |
| `warc-rs` | `default = ["gzip","storage"]`; `storage` is `opendal` | 15 without defaults, 187 with | 0 | none | Not run; same `chrono` |
| `fastwarc` | no features; Gzip, Zstd, LZ4 and Brotli are always built | 35, including `zstd-sys` (C) | 0 | none | **Fails** (below) |
| `warcat` | `default = ["zstd"]` | 118 without zstd | 0 | 1.85 | Not run |

- **`warc`: why it fails `deny`.** Both `cargo deny check` and the lock experiment (verified) show:
  - `cargo deny` reports `error[unmaintained]: chrono is unmaintained`, advisory RUSTSEC-2026-0543, "all versions are affected, no safe upgrade". `deny.toml` sets `unmaintained = "all"`, so this fails.
  - Beside that, `getrandom` 0.2.17 would appear next to the 0.4.3 already there. `clippy::cargo` (`multiple_crate_versions`) would then fire on `zganda-testkit`.
- **`fastwarc`: why it fails `deny`.** `cargo deny` fails on `encoding` 0.2.33 (RUSTSEC-2021-0153, unmaintained) and on CC0-1.0, which is not in the allow list, in four `encoding-index-*` crates.
- **`warc` MSRV, `unsafe` and I/O.** `warc` itself starts no threads. Its `from_path` helpers open files, but we do not call them. No crate forbids `unsafe` itself, but I counted zero `unsafe` tokens in the source of `warc`, `rust_warc`, `warc-rs`, `warcat`, `fastwarc` and `another_rust_warc`.
- **Windows.** No crate's README says anything about Windows, except `warcat`'s source, which handles paths. No claim for the others.
- **Where `fastwarc` has to copy.** `fastwarc` boxes its reader as `'static`, so it cannot borrow a `&[u8]`. The scratch reader had to copy the file (`bytes.to_vec()`).

### TOML readers

| Crate | Latest, date | Releases in 12 months | Owners | Licence | In lock? |
| --- | --- | --- | --- | --- | --- |
| `toml` 1.2.3 | 2026-11-25 | 25 | `epage` and the `toml-rs` team | MIT OR Apache-2.0 | yes, 1.2.3 |
| `toml_edit` 0.25.21 | 2026-11-25 | 25 | `epage`, `ordian` and the team | MIT OR Apache-2.0 | yes, 0.25.21, **not built** |
| `toml_parser` 1.1.7 | 2026-11-25 | 14 | same team | same | yes |
| `toml_datetime` 1.1.3 | 2026-11-06 | 8 | same team | same | yes |
| `toml_writer` 1.2.0 | 2026-11-04 | 8 | same team | same | yes |
| `serde_spanned` 1.1.3 | 2026-11-06 | 5 | same team | same | yes |
| `basic-toml` 0.1.10 | 2025-03-03 | 0 | `dtolnay` | MIT OR Apache-2.0 | no; adds 1 crate |

- **What brings each in the lock (verified with `cargo tree -i` on the repository).**
  - `toml`, `toml_datetime`, `toml_parser`, `toml_writer`, `serde_spanned` and `winnow` 1.0.5 come from `trybuild` 1.0.126, a dev-dependency of `zganda-app`.
  - `trybuild` uses `toml` with its default features, which is why `toml_writer` is there.
  - `toml_edit` is in the lock only under `proc-macro-crate` 3.5.0, under `borsh-derive`, under `borsh`, under an optional feature of `bit-vec`.
  - `cargo tree -i toml_edit --workspace --all-features --target all` prints "nothing to print", so it is in the lock but not built.
  - **Lock effect of adding it.** `toml_edit` and `toml` each add 0 packages (verified). The only new thing for `toml_edit` is that it would start to be built.
- **MSRV.** 1.85 for the `toml` family, against 1.100.1.
- **`unsafe`.** `toml` 1.2.3, `toml_datetime` and `serde_spanned` hold one `unsafe` token each, which is their `forbid(unsafe_code)` line. `toml_parser` has `#![cfg_attr(not(feature = "unsafe"), forbid(unsafe_code))]`, so it forbids `unsafe` by default; its 130 other tokens sit behind the `unsafe` feature. `winnow` 1.0.5 has 44 `unsafe` tokens and no `forbid`. This is the project's decided parser, so that is a standing fact, not a new one.
- **Threads and I/O.** None: `toml::from_str` takes a `&str`.
- **Windows.** No statement found.
- **Verdict on the others.** `basic-toml` has no release in a year and implements no TOML 1.1, so I reject it. `toml_edit` is for editing and would add nothing for reading. `toml` with `serde` is the fit.

## What the builds said

### Setup

- Each scratch package has its own `[workspace]` table.
- The root `[workspace.lints.*]` tables were copied as `[lints.*]`.
- `clippy.toml` sits beside it. `#![forbid(unsafe_code)]` is in the crate.
- Commands ran as `RUSTUP_TOOLCHAIN=1.100.1 ~/.cargo/bin/cargo clippy --config 'build.warnings="deny"'`. `mise exec` refuses an untrusted `mise.toml` copied elsewhere, so I called the toolchain directly. The result is the same toolchain, 1.100.1.

### Test files

I wrote them with CRLF line ends and recomputed `Content-Length` values. They are in `data/`.

- **`http.warc`:** a `warcinfo` record, a request and a response with `application/http` types. I used the same record shapes as section 8's example, but a shorter JSON body.
- **`imap.warc`:** a `warcinfo` with `protocol: imap`, then four turns with type `application/x-imap-turn`.
- **Trap block.** The last IMAP turn's block holds `\x00 \xff \n \r \x80 \r\n\r\n` inside the block.
- **Bad files.**
  - `bad_long.warc`: declared length 3 too long.
  - `bad_short.warc`: declared length 3 too short.
  - `trunc.warc`: cut short.
  - `edge_*.warc`: LF-only, huge lengths, non-UTF-8 URI, missing length, junk between and after records, an empty file, WARC/1.1 and lower-case header names.

### WARC reader: what `rust_warc` did (`b_rustwarc`)

- **Clippy.** 67 lines read all of it. It was clean under the root tables with `build.warnings="deny"`; no warning.
- **Exactness and the custom type.** CRLF and arbitrary bytes in a block came out exactly, including the trap `\r\n\r\n` inside the block. A block of type `application/x-imap-turn` was accepted. All four IMAP turns, the HTTP records and the `warcinfo` fields (`server`, `release`) were returned.
- **Wrong lengths.**
  - Too long: `IO(UnexpectedEof)`.
  - Too short: `Malformed("No double linefeed after record content")`.
- **Truncated file:** `IO(UnexpectedEof)`.
- **Other bad files.**
  - LF-only: `Malformed("Invalid header field")`.
  - Junk between records: `Malformed("Unknown WARC version")`.
  - Junk after the last record: the same error.
  - Missing length: `Malformed("Content-Length is missing")`.
  - Non-UTF-8 URI: `IO(InvalidData)`.
  - Length 2^44: `UnexpectedEof`.
  - Length 2^62: the process aborted with "memory allocation failed".
  - Length `u64::MAX`: panic, "capacity overflow".
  - Empty file: `Ok` with no records.
  - WARC/1.1 and lower-case header names: accepted.

### WARC reader: what `warc` did (`a_warc`)

- **Clippy.** First run: two `redundant_closure_for_method_calls` warnings (pedantic) on `.map(|v| v.into_owned())`. After changing to `Cow::into_owned`, clean.
- **Exactness, custom type, wrong lengths.** The same bytes and custom type came through exactly. Too long gave `UnexpectedEOB`; too short gave `ReadOverflow`.
- **Where it differs from `rust_warc`.**
  - **LF-only file:** `Ok` with zero records, silently. A checkout that converts line ends on Windows would make every recording vanish without a failing test.
  - **Junk after the last record:** ignored, no error.
  - **Non-UTF-8 byte in a header value:** a panic inside the crate, at `record.rs:360`, `String::from_utf8(..).unwrap()`.
  - **Length `u64::MAX`:** a panic, "attempt to add with overflow". The 2^44 length gave an error.
  - **Missing `Content-Length`:** the source treats it as 0, but my test removed the value of the first record and that gave `ReadOverflow`.

### WARC reader: what `fastwarc` did (`d_fastwarc`)

Clippy gave two warnings, `unused_trait_names` and `map_unwrap_or`, fixed to clean. It is the most lenient reader.

- Too long: accepted, the block comes back wrong (`"* OK hello\r\n\r\n\r"`).
- Truncated: accepted, the last block cut.
- Length 2^44, 2^62, `u64::MAX`: the block swallows the next records, no error.
- Junk between records: accepted.
- LF-only: a record whose `WARC-Type` is the rest of the file.
- Too short, missing length and trailing junk: error.
- It also copies the whole file because it needs a `'static` reader.

### `cargo deny check` with the repository's `deny.toml`

| Package | Result |
| --- | --- |
| `a_warc` (`warc`, no gzip) | advisories **failed** (`chrono`), bans ok, licences ok, sources ok |
| `b_rustwarc` | advisories, bans, licences and sources **all ok** |
| `d_fastwarc` | advisories **failed** (`encoding`), licences **failed** (CC0-1.0) |
| `c_toml` (`toml`) | advisories, bans, licences and sources **all ok** |

The `unused-wrapper` and `unmatched-source` warnings come only from the repository's own `deny.toml` edges, which name crates not in the scratch package.

### TOML reader (`c_toml`, 39 lines)

Typed `Register { deviation: Vec<Deviation> }` with `id`, `server`, multi-line `summary`, `evidence: Vec<String>` and `deny_unknown_fields` on both structs.

- **Clippy.** Clean, no warnings, under the root tables with `build.warnings="deny"`.
- **Good input.** A two-entry array of tables with a multi-line string and a path array read back exactly (`"newState is omitted\nfrom /set responses.\n"`).
- **Rejections.**
  - Unknown field: `unknown field 'extra', expected one of 'id', 'server', 'summary', 'evidence'` with line and column.
  - Wrong type: `invalid type: integer '1', expected a string`.
  - Duplicate key: `duplicate key`.
  - Empty file: `missing field 'deviation'`.
  - Non-UTF-8 bytes: `invalid utf-8 sequence`.
- **`cargo deny check`.** Clean: advisories, bans, licences and sources ok. `MIT OR Apache-2.0` is already allowed.
- **Lock effect.** Added to `zganda-testkit` on a copy of the whole workspace, 0 packages were added for `toml` (default or minimal features) and for `toml_edit`. `basic-toml` added 1.

### Sketch of a reader of our own on `winnow`

Not written, only sized; this is not compiled.

- **Grammar** (`&[u8]` input):
  - version line `WARC/1.x CRLF`;
  - header fields `token ":" OWS value CRLF`, repeated;
  - a blank CRLF;
  - the block, as `take(content_length)`, where the length is first checked against the bytes left;
  - then `CRLF CRLF`.
- **Parts.** One `record` function, one `fields` function and a typed `Error` with offsets, as `docs/Error_Handling.md` asks.
- **Size.** About 120 to 150 lines, plus tests: both example files, each bad file above, a `proptest` round trip and the fuzz target that `docs/DEPENDENCIES.md` already requires of `winnow`'s first user.
- **Gain.** It never allocates the declared length. Header values stay bytes, and duplicates and order are kept. All wrong-length and LF-only cases are errors.

## Renovate

All three came from Renovate's own documentation and source. The latest release I saw is 45.24.3 (2026-12-09).

**6. Does the `dockerfile` manager match a `Containerfile` in a subdirectory? Yes.**
- The docs list two default patterns: `/(^|/|\.)([Dd]ocker|[Cc]ontainer)file$/` and `/(^|/)([Dd]ocker|[Cc]ontainer)file[^/]*$/`. Source: https://docs.renovatebot.com/modules/manager/dockerfile/ ("File Matching" and "Default config"). The same patterns are in `lib/modules/manager/dockerfile/index.ts` on GitHub.
- I tested `servers/Containerfile` and `servers/stalwart/Containerfile` with those patterns (Python `re`, not Renovate itself). Both match.
- `servers/james/Containerfile.arm64` matches only the second pattern, and `servers/james/james.Containerfile` only the first.
- The manager's page says it extracts "image references in a `Dockerfile` and/or `Containerfile`".

**7. Does the `docker-compose` manager match `servers/compose.yaml`? Yes.**
- The default is `/(^|/)(?:docker-)?compose[^/]*\.ya?ml$/`. Source: https://docs.renovatebot.com/modules/manager/docker-compose/. I tested it: `servers/compose.yaml`, `servers/docker-compose.yml` and `servers/compose.override.yaml` match; `servers/stack.yaml` does not.
- **`name:tag@sha256:digest`: yes, both move.** That manager uses the same `getDep` as the Dockerfile manager. Its replace template is `'{{depName}}{{#if newValue}}:{{newValue}}{{/if}}{{#if newDigest}}@{{newDigest}}{{/if}}'`. Source: `lib/modules/manager/dockerfile/extract.ts`. The docs say "When pinning a digest, Renovate retains the Docker tag in the `FROM` line" and that updating a pinned tag gives a pull request when the digest changes. Source: https://docs.renovatebot.com/docker/ ("Digest Pinning", "Digest Updating").
- **`name@sha256:digest` with no tag: no, it is not updated.** The extractor sets a digest but no tag (`currentValue` undefined), and the lookup in `lib/workers/repository/process/lookup/index.ts` then falls to `else { res.skipReason = 'invalid-value'; }`. A maintainer says: "In this case, Renovate won't be able to update these digests, as it won't know where to look. Without a tag to follow, Renovate can't determine what the correct new digest should be" and recommends tagging the images, "likely with `latest`". Source: https://github.com/renovatebot/renovate/discussions/38886. The user there got "Could not determine new digest for update". So every image in Compose and Containerfiles needs a tag beside its digest.

**8. Is digest pinning part of `config:recommended`? No.**
- `config:recommended` extends `:dependencyDashboard`, `group:*`, `replacements:all`, `workarounds:all`, the `helpers:*` presets and a few others, and it does not include `docker:pinDigests`. Source: https://docs.renovatebot.com/presets-config/.
- `config:best-practices` is `config:recommended` plus `docker:pinDigests`, `helpers:pinGitHubActionDigests` and others. `pinDigests` defaults to `false`.
- `docker:pinDigests` is a package rule setting `pinDigests: true` for datasource `docker`, and `false` for `argocd`, `devcontainer`, `helmv3` and `pyenv`. Source: https://docs.renovatebot.com/presets-docker/.
- The repository's `renovate.json` extends only `["config:recommended"]`. So it must add `docker:pinDigests`, or switch to `config:best-practices`, to pin images by digest.
- **What `best-practices` adds.** It would also add `:configMigration`, `:pinDevDependencies`, `abandonments:recommended`, `security:minimumReleaseAgeNpm`, `:maintainLockFilesWeekly` and `helpers:pinGitHubActionDigests`. The last matters because the project already pins actions by hash.

## Conflicts with the rules, unmeasured, the developer's choices, sources

### Conflicts with the rules

- **Rule 3 (adopt only with approval).** Every crate above is a recommendation: `rust_warc`, and `toml` in `zganda-testkit`. `toml` is already in the lock only through `trybuild`, a dev-dependency of `zganda-app`. Giving `zganda-testkit` a normal dependency on it is a new use that needs a `DEPENDENCIES.md` row.
- **`DEPENDENCIES.md` criteria.**
  - `rust_warc` would need a row with its no-licence-file note.
  - It would also need the `deny.toml` edge: `zganda-testkit` only.
  - It needs a planted violation.
- **Rule 2 (no relaxing).**
  - `warc` cannot be used without relaxing `unmaintained = "all"`. I did not try any exclusion.
  - `fastwarc` would need a CC0-1.0 licence entry and an advisory exception for `encoding`.
- **P11 (a violated invariant stops the program).** A reader that aborts on a hostile `Content-Length` is a bug for input from outside. For files we wrote it is acceptable, but a fuzz target on such a reader would find it at once; guard it as proposed.
- **Rule 6.** The brief's `warc` example uses `WARC-Target-URI: <...>` with angle brackets. Every crate returned them verbatim. Whether ISO 28500 allows the brackets I recall as no (they belong to `WARC-Record-ID`), but I did not read the standard here. `references/ref-standards/` may not hold ISO 28500; I did not check.

### Pitfalls found

- `warc` and `fastwarc` accept a file with LF-only line ends as valid, silently. `warc` returns zero records, `fastwarc` returns one wrong record. A `-text` attribute in `.gitattributes` for `*.warc` is the guard; the one for `*.snap.*` already exists.
- With `warc`, a header value that is not UTF-8 panics inside the crate.
- `rust_warc` keeps only one value per repeated header and joins continuation lines with `\n`.

### Unmeasured

- **Speed and memory:** nothing measured, since the files are small.
- **Windows and Linux:** I ran only on macOS arm64; none on Linux or Windows. The crates are pure Rust.
- **Other crates:** I did not test `warc-rs` or `warcat` beyond lock counts, nor run `deny` on them.
- **The shape of the repository's `Error_Handling.md`:** my scratch readers return `Box<dyn Error>` or the crate's own error. A real wrapper needs a typed error.

### The developer's choices

- `rust_warc` with a guard, against a reader of our own on `winnow`.
- Whether `docker:pinDigests` is added, or `config:best-practices` is used.
- Whether to take `toml` into `zganda-testkit`, rather than hold the register in JSON with `serde_json` (already there). I did not test JSON as an alternative.

### Sources

- crates.io API: pages for each crate, read today.
- Crate sources unpacked from `static.crates.io` and read.
- https://docs.renovatebot.com/modules/manager/dockerfile/
- https://docs.renovatebot.com/modules/manager/docker-compose/
- https://docs.renovatebot.com/docker/
- https://docs.renovatebot.com/presets-docker/
- https://docs.renovatebot.com/presets-config/
- https://github.com/renovatebot/renovate/discussions/38886
- Renovate source via `gh api`: `lib/modules/manager/dockerfile/extract.ts`, `lib/modules/manager/dockerfile/index.ts`, `lib/modules/manager/docker-compose/index.ts`, `lib/workers/repository/process/lookup/index.ts` and `lib/config/options/index.ts`.
- RustSec: RUSTSEC-2026-0543 (https://rustsec.org/advisories/RUSTSEC-2026-0543) and RUSTSEC-2021-0153 (https://rustsec.org/advisories/RUSTSEC-2021-0153), as reported by `cargo deny`.

## The five findings most likely to change the design

1. `warc` 0.4.0 cannot be adopted: `chrono` is unmaintained (RUSTSEC-2026-0543) and fails `deny.toml`. `fastwarc` fails too.
2. Only `rust_warc` passes `deny`, adds one crate, and refuses every malformed file I wrote. Its flaw: it aborts on a huge `Content-Length`. Guard that, or write a reader of our own.
3. `warc` and `fastwarc` accept LF-only files silently, so mark WARC files `-text`.
4. `toml` with `serde` is already in the lock and adds no package. It is clean under the lints and `deny`.
5. Renovate does not update `name@sha256` without a tag, and `config:recommended` does not pin digests: add `docker:pinDigests` and tag every image.
