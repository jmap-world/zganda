# Research report: crates for an effect enum and for comparing a view model

Read on 2027-01-01 for stage 9. Downloads are total / last 90 days, from the crates.io API
(`https://crates.io/api/v1/crates/<name>`); reverse dependencies from
`.../reverse_dependencies` (`meta.total`); stars, last commit and the commits and authors of 2026
from the GitHub API. "-" means no MSRV is declared. Advisories were looked for at
`https://rustsec.org/packages/<name>.html`: the one found is `paste`, RUSTSEC-2024-0436
(unmaintained). Serde status is from each published `Cargo.toml`; what a crate can do is from its
README or documentation unless noted. Nothing was compiled.

**Project facts (verified).**

- The toolchain is Rust 1.100.1 (`mise.toml`; `rust-version` in `Cargo.toml`), above every MSRV
  below.
- `Cargo.lock` holds `strum` 0.28.0 (direct in `zganda-domain` and `zganda-store`), `enumset`
  1.1.15 (direct in `zganda-domain`), `derive_more` 2.1.1 (only through `gungraun`), `bitflags`
  2.13.2 (transitive) and `similar` 2.7.0 (through `insta`). It holds none of the other crates
  below.
- `strum` and `enumset` are in `docs/DEPENDENCIES.md`, Domain modelling, for any crate.
- `assert_matches!` of the standard library is stable since 1.96.0
  (`references/ref-docs/rust/library/core/src/lib.rs`).

## Need A: the effect enum and its test helpers

| Crate | Version (date) | Downloads | Reverse deps | Stars; last commit; authors / commits of 2026 | Licence; MSRV |
| --- | --- | --- | --- | --- | --- |
| `crux_macros` | 0.10.1 (2026-08-07) | 404K / 73K | 1 | 2,944; 2026-12-31; 23 / 635 (whole repository) | Apache-2.0; 1.90 |
| `derive_more` | 2.1.1 (2025-12-22) | 714M / 204M | 3,900 | 2,165; 2026-05-09; 4 / 6 | MIT; 1.81 |
| `strum` | 0.28.0 (2026-02-22) | 915M / 251M | 5,498 | 2,498; 2026-10-25; 13 / 23 | MIT; 1.71 |
| `enum-as-inner` | 1.0.0 (2026-12-23) | 176M / 30M | 128 | 107; 2026-12-28; 3 / 10 | MIT or Apache-2.0; - |
| `enum_dispatch` | 0.3.13 (2024-03-28) | 115M / 31M | 369 | 184 (GitLab); 2024-03-28; not counted | MIT or Apache-2.0; - |
| `variantly` | 0.4.0 (2023-11-27) | 1.05M / 236K | 10 | 44; 2023-11-27; 0 | MIT; - |
| `macro_rules_attribute` | 0.2.3 (2026-07-29) | 89M / 34M | 149 | 160; 2026-07-29; 2 / 2 | Apache-2.0, MIT or Zlib; - |
| `paste` (archived) | 1.0.15 (2024-05-07) | 707M / 165M | 3,288 | 1,090; 2024-10-06; 0 | MIT or Apache-2.0; 1.31 |
| `pastey` | 0.2.4 (2026-12-25) | 204M / 116M | 404 | 96; 2026-12-25; 3 / 22 | MIT or Apache-2.0; 1.54 |

- **`crux_macros`** cannot be used without `crux_core`: the published 0.10.1
  `src/effect/macro_impl.rs` names `::crux_core` 27 times, among them `Request<Op>`, `Command`,
  `Effect` and the gate of its test helpers. Its one reverse dependency is `crux_core`.
- **`derive_more`:** `From`, `TryInto`, `IsVariant`, `Unwrap` and `TryUnwrap` give conversions
  and the test or extraction of a variant. Used by `crossterm` and `sea-orm`.
- **`strum`:** `EnumDiscriminants` (an enum of the variants without their payloads), `EnumIs`
  (`is_x`), `EnumTryAs` (`try_as_x`). Used by `ratatui`.
- **`enum-as-inner`:** `is_x`, `as_x`, `into_x`. Used by `hickory`.
- **`enum_dispatch`:** `From` and `TryInto`, and static dispatch of a trait over the variants.
  Used by `polars`.
- **`variantly`:** `is_`, `unwrap_` and `expect_` for each variant. On `syn` 1.
- **`macro_rules_attribute`:** applies a local `macro_rules!` as an attribute or a derive. Used
  by `smol`.
- **`paste`, `pastey`:** join identifiers (`expect_<variant>`) inside `macro_rules!`.
- **Crates for the Elm architecture:** the searches found whole frameworks (`rust-elm`: 206 / 12
  downloads, no reverse dependency; `egui-cha`; `gpui_tea`), judged from their descriptions. No
  crate that only generates an effect enum was seen.

## Need B: which fields of two values differ

| Crate | Version (date) | Downloads | Reverse deps | Stars; last commit; authors / commits of 2026 | Licence; MSRV |
| --- | --- | --- | --- | --- | --- |
| `difficient` | 0.1.0 (2025-07-24) | 230K / 145K | 0 | 17; 2025-07-24; 0 | MIT; - |
| `structdiff` | 0.7.3 (2025-02-22) | 93K / 14K | 2 | 36; 2026-08-15; 1 / 2 | Apache-2.0 or MIT; 1.82 |
| `diff-struct` | 0.5.3 (2023-07-22) | 470K / 112K | 12 | 62; 2023-07-22; 0 | MIT; - |
| `serde-diff` | 0.4.1 (2021-01-12) | 124K / 5K | 2 | 128; 2021-01-12; 0 | Apache-2.0 or MIT; - |
| `dipa` | 0.1.1 (2021-09-05) | 6K / 33 | 0 | 272; 2022-01-24; 0 | MIT or Apache-2.0; - |
| `treediff` | 5.0.0 (2024-03-27) | 29M / 4.4M | 6 | 94; 2024-03-27; 0 | MIT or Apache-2.0; - |
| `daft` | 0.1.8 (2026-07-29) | 982K / 260K | 3 | 80; 2026-11-16; 2 / 19 | MIT or Apache-2.0; 1.85 |
| `comparable` | 0.5.7 (2026-06-19) | 3.0M / 91K | 4 | 26; 2026-09-11; 2 / 32 | MIT or Apache-2.0; - |
| `struct-patch` | 0.14.6 (2026-12-29) | 1.28M / 228K | 9 | 49; 2026-12-29; 3 / 65 | MIT; 1.61 |
| `tracker` | 0.2.3 (2026-06-27) | 321K / 38K | 9 | 14; 2026-11-02; 3 / 9 | Apache-2.0 or MIT; - |
| `delta-struct` | 0.5.0 (2026-08-27) | 30K / 2K | 0 | 0; 2026-08-27; 1 / 10 | MIT or Apache-2.0; - |
| `cache_diff` | 1.1.0 (2025-01-30) | 100K / 8K | 0 | 1; 2026-12-01; 2 / 3 | Apache-2.0; 1.82 |
| `enumset` | 1.1.15 (2026-10-23) | 68M / 20M | 225 | 129; 2026-12-13; 2 / 53 | MIT or Apache-2.0; 1.71 |
| `bitflags` | 2.13.4 (2026-12-31) | 2,729M / 780M | 5,916 | 1,266; 2026-12-31; 12 / 89 | MIT or Apache-2.0; 1.56 |
| `field_names` | 0.2.0 (2022-01-04) | 703K / 16K | 3 | 41; 2022-01-04; 0 | MIT; - |
| `struct-field-names-as-array` | 0.3.0 (2023-10-10) | 885K / 246K | 10 | 40; 2024-11-26; 0 | MIT; - |

- **`difficient`:** serde optional. A typed delta for each field; nested structs, enums,
  `Option`, `Box`, maps and `Vec`. Depends on `similar` 2 and `thiserror` 1. Photoroom uses it
  with Crux (`research/pivot/crux.md`, §5.2).
- **`structdiff`:** serde optional. A list of typed variants, one for each changed field;
  `recurse` for nesting, chosen strategies for collections, enums derivable. `Option` not checked.
- **`diff-struct`:** serde required. A typed `<Name>Diff` struct; `Option`, `Vec`, maps. The
  derive is documented for structs only.
- **`daft`:** no serde. A typed `<Name>Diff` of borrowed pairs, before and after, for every
  field; nested structs recurse; `Option`, `Vec` and enums are whole leaves. Depends on `paste`
  without a feature to turn it off. Used by `iddqd` and by Oxide.
- **`delta-struct`:** serde is a default feature and can be turned off. A typed delta; nesting,
  enums, ordered `Vec`, maps. `Option` not checked.
- **`struct-patch`:** no serde required. `into_patch_by_diff` gives a typed patch struct;
  nesting is a feature. `Vec` and enums not checked. Used by `gitui`.
- **`comparable`:** serde required, and `pretty_assertions`. Typed descriptions of a change,
  made for tests.
- **`serde-diff`, `dipa`:** serde required; made for serialised deltas.
- **`treediff`:** `serde_json` optional; untyped differences over trees of JSON-like values.
- **`cache_diff`:** no serde; returns sentences for a person.
- **`tracker`:** no serde. A flag for each field, set by generated setters; it does not compare
  two values. Used by `relm4`.
- **`enumset`, `bitflags`:** sets of flags; they compare nothing.
- **`field_names`, `struct-field-names-as-array`:** the names of fields as strings.

## Crux since the pivot's research

- `crux_core`'s latest release is still 0.20.0 (2026-08-07), so §7.1 of
  `research/pivot/crux.md` still describes how its tests are written.
- Pull request 629, "one trait per operation kind", is open and not merged (updated
  2026-12-25).
- The unreleased main branch refers to 0.21 (`#[effect(typegen)]` removed).
