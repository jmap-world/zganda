# Analyzer configuration

This document records how the repository's checks are configured and why. It is written as the
stage's tasks land; a section that says "to be written" is owned by the task named beside it.

## Decisions

To be written.

## Versions

To be written.

## The files

To be written.

## What is on, and why

Oxlint (`.oxlintrc.json`): every category Oxlint offers is on as an error (`correctness`,
`suspicious`, `pedantic`, `perf`, `style`, `restriction`, `nursery`), `typescript/ban-ts-comment`
is on, and `options.reportUnusedDisableDirectives` is on. Oxlint runs with `--type-aware
--type-check --deny-warnings`; its type information comes from `tsrs`, which it takes by itself
when installed, and `oxlint-tsgolint` is not installed. Oxfmt (`.oxfmtrc.json`) keeps its
defaults except that `printWidth` is written out as 100.

## What is off, and why

Oxlint rules, each off because it contradicts another rule that stays on or fires on the code the
language needs. The rest of every category is on.

- `eslint/one-var` (`style`): in its default form it demands one `const` statement for every
  declaration of a scope, which merges unrelated exports of a module into one statement.
- `oxc/no-async-await` (`restriction`): it contradicts `typescript/promise-function-async`
  (`style`), which stays on. Bun Shell and `fetch` return promises, and `async`/`await` is the
  readable way to sequence them in the scripts.

## Generated code

To be written.

## The gate

To be written.

## What is not enforced

To be written.

## Pitfalls

To be written.

## Verification log

One row per measurement and per planted violation.

| Date | Machine | Run | Seen |
| --- | --- | --- | --- |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just reuse` with `tools/planted.ts` (`export {};`, no header) | Failed, exit 1: `tools/planted.ts` listed as having no copyright and licensing information (42 of 43 files) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just reuse` after deleting `tools/planted.ts` | Passed, exit 0: every file compliant with REUSE 3.3 |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `orb create ubuntu:26.04 zganda-linux`, then `uname -m` | Created (the form `ubuntu:26.04` is accepted; `resolute` is the same release); `aarch64` |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | mise 2026.12.3 `linux-arm64` from its GitHub release, `minisign -Vm SHASUMS256.txt` with the key mise documents, then `sha256sum -c --strict` | Signature and comment signature verified; binary `OK`; `mise --version` 2026.12.3 |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `mise trust && mise install` in the worktree, with `MISE_CEILING_PATHS` and an empty global config | All 15 tools of `mise.toml` installed for linux-arm64 (aqua, pipx and rust alike, 10 s); no finding for spec §22 on aqua packages. Without the ceiling, mise also read the Mac's `~/.config/mise/config.toml` and `~/mise.toml` through the home mount and installed those tools (Node among them) in the VM; removed again |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `gh api repos/miurahr/aqtinstall/commits/4c759852…` (the pinned commit) | Committed 2026-11-22T01:02:38Z, 16 days old on 2026-12-08 |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `uv tool run --from git+…aqtinstall@4c759852… aqt list-qt linux_arm64 desktop --arch 6.12.1` | `linux_gcc_arm64`; host `linux_arm64`, target `desktop`, module `qtshadertools` listed |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `aqt install-qt linux_arm64 desktop 6.12.1 linux_gcc_arm64 -m qtshadertools --outputdir ~/Qt` at the pinned commit; then `~/Qt/6.12.1/gcc_arm64/bin/qmake -query QT_VERSION` | Installed in 17 s (1.8 GB); `6.12.1`; `Qt6ShaderTools` present |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | The same install with the release `aqtinstall==3.3.0` (spec §22: release or only a commit?) | Also worked for Linux arm64 desktop 6.12.1: `6.12.1` in 36 s. The commit pin is therefore not needed for this platform and target; whether macOS needs it is the host's question |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `bun add -d --exact` of the four packages; then `PATH` with only Bun's directory and `/usr/bin:/bin` (`command -v node` empty), `bunx oxlint --type-aware --type-check --deny-warnings tools/` and `bunx oxfmt --version` | Both ran with no Node on the path; `bunx` ran the copies in `node_modules` (no fetch). Oxlint 1.96.0, Oxfmt 0.81.0, `tsrs` 7.1.0-beta.tsrs9 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just scripts` with `const n: number = "x";` and an unused `const unused = 1;` in `tools/lib.ts` | Failed, exit 1: `TS2322 Type 'string' is not assignable to type 'number'`, `TS6133` for `n` and `unused`, and `eslint(no-unused-vars)` for both |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just scripts` on `tools/lib.ts` with every category on | Failed on `no-ternary`, `no-undefined`, `func-style`, `no-magic-numbers`, `no-console`, `no-process-exit`, `no-async-await` and, after rewriting, `one-var` and `promise-function-async`. The script was rewritten to need none of the first six; the last two are the off-rules above |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just scripts` after removing the planted lines | Passed, exit 0, no output |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just fmt-check` with a badly laid-out `package.json` | Failed, exit 1: `package.json` listed (and `.oxlintrc.json`, `REUSE.toml`, which were not yet formatted) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just fmt`, then `just fmt-check` | Passed, exit 0: all matched files use the correct format; `package.json` back in Oxfmt's key order |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `"left-pad": "1.3.0"` added to `package.json` without updating the lock; `just setup` | Failed, exit 1: `lockfile had changes, but lockfile is frozen` (`left-pad was added`) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | The planted package removed; `just setup` | Passed: 11 installs checked, no changes |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `bun tools/kde.ts pin` on `kde/pins.toml` with every `sha256` zeroed | Exit 0, 17 checksums written; a diff against the zeroed table changes only `sha256` lines; the 16 shared with the KDE spike equal the spike's, and Extra CMake Modules 6.32.0 is `305f4e2b…9312` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just kde` with `kconfig`'s `sha256` planted as 64 zeros, no `build/kde` | Failed, exit 1, after fetching ECM and kconfig only: `kconfig-6.32.0.tar.xz: expected 0000…0000, found 5ec91eeb…3fcf`; nothing unpacked (`build/kde` held only `downloads/`) |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Pin restored; `build/kde/downloads/extra-cmake-modules-6.32.0.tar.xz` truncated to half (347516 to 173758 bytes); `just kde` | `checksum does not match the pin; fetching it again`, fetched again, the kept kconfig tarball reused, the other 15 fetched, all 17 built; exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | First build: KDE's `KDECMakeSettings.cmake` runs `git rev-parse @{u}` and `git remote get-url` from the unpacked source | Inside the repository it found zganda's Git (`no upstream configured for branch 'stage-00-build-and-gate'`). The driver now runs CMake with `GIT_CEILING_DIRECTORIES=build/kde/src`; after that the same calls print `not a git repository` and read nothing of ours |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Cold `just kde` (spec §22): `build/kde` deleted, all 17 tarballs fetched, Homebrew clang 23.1.7, Qt 6.12.1 | Exit 0 in 177 s wall, downloads included; prefix 111 MB; `build/kde/prefix/lib/qml/org/kde/kirigami` present; stamp `qt-version=6.12.1`, `qt-prefix=/opt/homebrew`, `compiler=Homebrew clang version 23.1.7`, `platform=Darwin arm64` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just kde` again, then `just doctor` and `just _kde-current` | `KDE prefix is current`, exit 0 in 0.18 s, nothing built; doctor: `KDE prefix: stamp current`, exit 0; `_kde-current` exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | breeze-icons' `-DWITH_ICON_GENERATION=OFF` changed to `ON` in the table; `bun tools/kde.ts check`; reverted; then `CXX=/usr/bin/clang++` | Exit 1: ``KDE prefix is stale: kde/pins.toml differs from the stamp's copy; run `just kde` ``; after the revert exit 0; with Apple's clang exit 1: `stale: the host now has compiler=Apple clang version 21.0.0 (clang-2100.3.34.2)` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Spec §22, Qt's private interfaces: `otool -L` on all 84 `.dylib`/`.so` of the prefix, grep `Private`; then each build tree's `build.ninja` for Qt's versioned private include directories | No library links a `Private` module: in Qt 6 they are headers inside the public frameworks, so `otool` cannot show them. Compiled against Qt's private headers on macOS (QtCore and QtGui `6.12.1/…/private`): KColorScheme, KIconThemes and Kirigami. KConfig, KCoreAddons, KGuiAddons and KWindowSystem name `Qt6::CorePrivate`/`GuiPrivate` only on other platforms' paths; qqc2-desktop-style uses none here |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Spec §22, C++ library with Homebrew's clang: `otool -L` on every library of the prefix | Every library links the system's `/usr/lib/libc++.1.dylib`; none links Homebrew's libc++. Kirigami's 28 libraries and QML plugins also link `/opt/homebrew/opt/llvm/lib/libomp.dylib`: Kirigami's optional `find_package(OpenMP)` finds Homebrew clang's OpenMP (`-fopenmp=libomp`), which Apple's clang on the spike did not |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Common options moved into `kde/pins.toml` (`common`), stamp given `c-compiler=`, `cmake=`, `ninja=`; `bun tools/kde.ts check` on the prefix of the old format | Exit 1: `stale: kde/pins.toml differs from the stamp's copy; the host now has c-compiler=Homebrew clang version 23.1.7; … cmake=cmake version 4.5.1; … ninja=1.13.2` |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `ZGANDA_KDE_PREFIX=/tmp/x bun tools/kde.ts build` (`/tmp/x` existing); also `build/../../x` and empty | Refused before anything ran, exit 1: `ZGANDA_KDE_PREFIX is /tmp/x, outside …/zganda/build/; refused`; `/tmp/x` still present afterwards. `build/../../x` resolves to `/Users/admin/projects/jmap-world/x`, refused; empty resolves to `/`, refused |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just kde` after the stamp change | Rebuilt all 17, exit 0 in 180 s wall (tarballs already downloaded); stamp has seven lines |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just kde` again, then `just doctor` | `KDE prefix is current`, exit 0; doctor `KDE prefix: stamp current`, exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | Common option `-DBUILD_QCH=OFF` planted as `ON` in `kde/pins.toml`; `bun tools/kde.ts check`; reverted (byte-identical) | Exit 1: `stale: kde/pins.toml differs from the stamp's copy`; after the revert exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `CC=/usr/bin/clang bun tools/kde.ts check` | Exit 1: `stale: the host now has c-compiler=Apple clang version 21.0.0 (clang-2100.3.34.2)` |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | First `just kde` with `ZGANDA_KDE_DIR=kde-linux` and Qt on `PATH`, repeated after each fix (logs `build/kde-linux-try*.log`) | Failed in turn on: LibMount (KCoreAddons); Python3 Development (Python bindings on by default on Linux); WaylandProtocols, then no pkg-config, then Wayland for Qt6WaylandClient (KGuiAddons); `libEGL`, `libfontconfig`, `libfreetype` missing for Qt's `libQt6Gui` at link; Gettext (KI18n); zstd, zlib, bzip2, lzma, OpenSSL (KArchive); no Sonnet backend; KF6KCMUtils required by Breeze; KF6GlobalAccel required by Kirigami Addons. Each met by a package of `kde/linux-packages.txt` or an option in `cmake_linux`; the two libraries added on the developer's word |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | KIO with `-DKIOGUI_ONLY=ON`, then KCMUtils | KIO built; KCMUtils failed at generate: `The link interface of target "KF6::KIOGui" contains: KF6::Service but the target was not found` (KF6KIOConfig.cmake finds KService only when not `KIOGUI_ONLY`). KIO built whole instead |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | Cold `just kde`: `build/kde-linux` deleted, 31 tarballs fetched | Exit 0 in 6 min 16 s wall, 43 min user; nproc 17; prefix 153 MB, 120 shared objects; stamp `qt-prefix=/home/admin/Qt/6.12.1/gcc_arm64`, `compiler=c++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0`, `platform=Linux aarch64` |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `readelf -d` on every shared object of `build/kde-linux/prefix`, NEEDED entries matching x11, xcb, ICE, SM | None |
| 2026-12-08 | OrbStack 2.2.5 on Mac17,7 (Apple M5 Max), VM zganda-linux: Ubuntu 26.04.1 LTS, aarch64, 18 CPUs (Apple), GCC 15.2.0 | `just kde` again, `just doctor`, `mise env` | `KDE prefix is current`; doctor exit 0 (Qt 6.12.1, stamp current in `build/kde-linux/prefix`); `mise env` has no `CC` or `CXX` line |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `just kde` after the pin table gained the Linux-only packages and the Plasma Wayland protocols; then `bun tools/kde.ts check` and `just doctor` | Rebuilt 18 libraries (the 17 before and the Plasma Wayland protocols, the only one fetched); the 13 marked `platforms = ["linux"]` skipped; exit 0; check exit 0; doctor exit 0 |
| 2026-12-08 | Mac17,7, macOS 26.7.3, Apple M5 Max | `platforms = ["lunix"]` planted on one package; `bun tools/kde.ts build`; restored byte for byte | Refused before anything was deleted, exit 1: `kde/pins.toml: unknown platform "lunix"`; after the restore `check` exit 0 |
