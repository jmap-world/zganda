# zganda

[![Coverage Status](https://coveralls.io/repos/github/jmap-world/zganda/badge.svg?branch=main)](https://coveralls.io/github/jmap-world/zganda?branch=main)

> [!WARNING]
> **This project is a very early stage prototype.** It is not alpha quality software and is not usable in any shape or form. It does not read or send mail. **Do not use this for anything.**

A cross-platform desktop email client: a Rust core and services, and a QML interface on KDE's
Kirigami, joined by [CXX-Qt](https://github.com/KDAB/cxx-qt). The design is in
[`ARCHITECTURE.md`](ARCHITECTURE.md).

## Status

Stage 0, the build and the gate. The repository holds every crate of the design but the protocol
crates, each a placeholder; together they carry one press from a Kirigami window in the Breeze
style through the core, a service and the HTML helper process, and back to the window. The
command line, `zganda-cli`, drives the same path with no Qt linked. There is no mail behaviour.

Proven so far:

| Platform | What has passed |
| --- | --- |
| macOS 26 (the developer's Mac) | Every recipe of the gate, and the slow group |
| Ubuntu 26.04 (an OrbStack machine, `zganda-linux`) | Every recipe of the gate, and the slow group, under Qt's `offscreen` platform |
| Linux on amd64 (the developer's desktop) | Every recipe of the gate, and the slow group; the window opens on GNOME's Wayland |
| GitHub's `macos-26` and `ubuntu-26.04-arm` runners | The workflows are written; CI first runs on stage 0's pull request |

Linux on x64 joins CI at a later stage, then Windows. macOS on x64 is not supported.

## Prerequisites

[mise](https://mise.jdx.dev/) installs every tool the repository pins in [`mise.toml`](mise.toml):
Rust, cargo-nextest, cargo-deny, Bun, CMake, Ninja, clang-format, just and the checks.
`just platform` fetches Qt and the KDE libraries, prebuilt, at the versions
[`platform.toml`](platform.toml) pins. What neither installs:

| Platform | How |
| --- | --- |
| macOS (arm64) | The Command Line Tools, for the macOS SDK and the linker. `brew bundle` in the checkout installs `libmagic` and OpenSSL from the [`Brewfile`](Brewfile), and, for editors alone, `qmlls` and clangd. `just platform` downloads from GitHub's registry and verifies the provenance with `gh`, which needs a GitHub login or a token. |
| Linux (arm64 and amd64) | Flatpak. `just platform` installs KDE's Flatpak SDK, which holds Qt, the KDE libraries and GCC, and the recipes run inside it. See [`docs/PLATFORMS.md`](docs/PLATFORMS.md). |
| Windows | Not yet supported. CI only builds, links and starts the program there. |

`just doctor` says what on the host differs from what the repository pins.

## Building

```bash
mise install        # the tools, at the versions in mise.toml
just setup          # the scripts' packages, from the frozen lock
just platform       # Qt and the KDE libraries, prebuilt
just platform release   # macOS: the variant release builds link, which `just ci` needs
just build          # the workspace
just ci             # every check of the gate
```

On Linux, run a recipe that compiles, lints, formats or tests inside the SDK, as
`just in-platform build`.

| Recipe | Does |
| --- | --- |
| `doctor` | Compares the host with what the repository pins |
| `setup` | Installs the scripts' packages from the frozen lock |
| `platform [debug\|release]` | Fetches Qt and the KDE libraries `platform.toml` pins; does nothing when current |
| `in-platform <recipe…>` | Runs recipes inside KDE's SDK on Linux, and as they are elsewhere |
| `fmt` | Rewrites every file a formatter owns |
| `build`, `build-release` | The development and the release build |
| `test` | The fast group of tests, and the documentation examples |
| `test-slow` | The slow group: the window, the helper process, the start-up check, the abort tests |
| `lint`, `doc`, `fmt-check` | Clippy and `qmllint`; the documentation; the formatters, checking only |
| `reuse`, `workflows`, `secrets`, `suppressions`, `versions`, `mirror`, `no-cpp`, `deny`, `scripts` | The repository checks |
| `ci` | Every check above but `test-slow`, then fails if any changed the worktree |

Run `just` with no arguments for the list. `workflows` needs a read-only `GITHUB_TOKEN`.
What each check holds, and why, is in [`docs/ANALYZER-CONFIG.md`](docs/ANALYZER-CONFIG.md).

## AI/LLM Disclosure

This project is developed with significant LLM involvement. I design the application, make the technical decisions and direct development, but AI/LLM tools generate most of the code. Each commit records the model involved in its `Assisted-by:` trailer.

## Licence

Copyright 2026 Aryan Ameri.

| Content | Licence |
|---------|---------|
| Source code, configuration, and tooling | [MPL-2.0](LICENSES/MPL-2.0.txt) |
| Documentation | [CC-BY-4.0](LICENSES/CC-BY-4.0.txt) |
| Files copied from other projects | Their own licence, kept in their header: [MIT](LICENSES/MIT.txt) for `.clang-format`, [BSD-2-Clause](LICENSES/BSD-2-Clause.txt) for `.github/renovate/check-managers.js` |

This project is [REUSE](https://reuse.software/) compliant. See [REUSE.toml](REUSE.toml) for details.
