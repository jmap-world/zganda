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

To be written.

## What is off, and why

To be written.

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
