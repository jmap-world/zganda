# Stage 10 trials

Trial builds that could have changed the design, each with what was built, where, the command and
what it showed.

## `dirs` under the whole gate

**Built:** `dirs` 7.0.0 in `zganda-runtime`; `data_directory()`, which is `zganda` under
`dirs::data_local_dir()` or `StartError::NoDataDirectory`; the edge in `deny.toml` that lets only
the runtime depend on the crate.

**Machine and toolchain:** Mac17,7, macOS 26.7.3, Apple M5 Max; rustc 1.100.1. It was not built on
Linux or Windows.

**The lock.** Five packages are new: `dirs`, `dirs-sys`, `option-ext`, and `libredox` and
`redox_users`, which are for Redox targets only. `Cargo.lock` holds two versions of
`windows-sys`, 0.59.0 and 0.61.2, as it did before: 0.59.0 comes from `corosensei`, which
`shuttle` uses, and `dirs-sys` takes 0.61.2. `dirs` adds none.

**A lint.** `data_directory` has no caller inside the library, so in its test build the function is
reported as never used (`dead-code-pub-in-binary`), which the gate denies. A test that calls it,
and checks that the path is absolute and ends in `zganda`, meets the lint; it creates and opens
nothing.

**The plant.** With `dirs` in `zganda-cli`'s dependencies, `mise exec -- just deny` fails, naming
`dirs` ([`ANALYZER-CONFIG.md`](../../../ANALYZER-CONFIG.md), verification log).

**The gate.** `fish -c 'just ci'` on the commit that adds the crate passed, exit 0, every recipe
of it, `workflows` included. `dirs` meets the gate, and the code by hand is not needed.
