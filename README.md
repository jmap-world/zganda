# zganda

> [!WARNING]
> **This project is a very early stage prototype.** It is not alpha quality software and is not usable in any shape or form. It does not read or send mail. **Do not use this for anything.**

A cross-platform (macOS, Windows, Linux) desktop email client implemented in Nim, with a native Qt Widgets interface through the [nim-seaqt](https://github.com/seaqt/nim-seaqt) bindings.

## Status

Skeleton. The application is one window with one button that counts its presses; it exists to prove the toolchain (Nim 2.4, Qt 6.12, nim-seaqt) and the project conventions end to end. Only macOS on Apple silicon has been exercised.

## Prerequisites

System packages, installed by you rather than by any recipe:

- Qt 6.12 or later (Qt Base: Core, Gui, Widgets), with its `pkg-config` files. The build finds Qt only through `pkg-config`.
- `pkg-config` (or `pkgconf`).
- PCRE1, which nimalyzer loads at run time.
- A C++ compiler (Xcode Command Line Tools on macOS).
- [mise](https://mise.jdx.dev/), which installs everything else (Nim, just, reuse, nimlangserver) into its own directories.

Per platform:

| Platform | How |
|----------|-----|
| macOS | `brew bundle` in the checkout installs Qt, pkgconf and PCRE from the [`Brewfile`](Brewfile). Homebrew's `pkg-config` finds Homebrew's Qt with no further setup. |
| Linux | Not yet exercised. |
| Windows | Not yet exercised. |

If your `pkg-config` cannot find `Qt6Widgets` on its own, set `PKG_CONFIG_PATH` in an untracked `mise.local.toml` in the checkout rather than in `mise.toml`:

```toml
[env]
PKG_CONFIG_PATH = "/path/to/qt/lib/pkgconfig"
```

`just doctor` checks all of the above and says what is missing.

## Building

```bash
mise install        # Nim and the project tools, at the versions in mise.toml
just setup          # Nim packages into .nimble/, then build nph and nimalyzer
just run            # build bin/zganda and start it
just test           # headless tests (Qt's offscreen platform)
just ci             # licensing, format, lint, analysis, both builds, tests
```

Run `just` with no arguments for every recipe. Nim packages and the nimble-built tools stay in the project's `.nimble/`; nimble keeps only its shared download cache in `~/.nimble`.

## AI/LLM Disclosure

This project is developed with significant LLM involvement. I design the application, make the technical decisions and direct development, but AI/LLM tools generate most of the code. Each commit records the model involved in its `Assisted-by:` trailer.

## Licence

Copyright 2026 Aryan Ameri.

| Content | Licence |
|---------|---------|
| Source code, configuration, and tooling | [GPL-3.0-only](LICENSES/GPL-3.0-only.txt) |
| Documentation | [CC-BY-4.0](LICENSES/CC-BY-4.0.txt) |

This project is [REUSE](https://reuse.software/) compliant. See [REUSE.toml](REUSE.toml) for details.
