# Standards

The published standards zganda follows, the stage that implements each, and how far (rule 18 of
the umbrella specification). Nothing of our own is invented where a standard exists; a departure
from one is put to the developer and entered in `docs/REGISTER.md` with its reason.

Stage 0 begins the list. It invents no format, and it implements none of these standards in code
of its own: each is met through the language or the tool that reads it, at the version that tool
implements. A stage that implements a standard in our own code adds it here, and keeps its text in
the repository where the text's licence allows.

| Standard | Stage | How far |
| --- | --- | --- |
| The REUSE specification, and SPDX licence expressions and identifiers, at the versions `reuse lint` 6.3.0 implements | 0 | In full: every file's licence and copyright are known, from its two-line header or from `REUSE.toml`, and `reuse lint` passes |
| The Rust 2024 edition | 0 | The language every crate is written in (edition 2024, resolver 3) |
| C++20, ISO/IEC 14882:2020 | 0 | The language of the shim and of the C++ CXX-Qt generates, compiled with `-std=c++20`; the standard KDE Frameworks 6 build with |
| ECMAScript and TypeScript, as Bun 1.4.5 and the type checker of `tsrs` implement them | 0 | The language of the scripts under `tools/` |
| TOML, YAML and JSON (RFC 8259), at the versions the tools that read them implement | 0 | The configuration files: Cargo's, mise's, the pin table and the linters' (TOML); the workflows (YAML); the scripts' packages and Renovate's (JSON) |
| EditorConfig | 0 | The repository's `.editorconfig`, kept: UTF-8, LF line endings, a final newline |
| Semantic Versioning 2.0.0 | 0 | How every version the stage pins is read, by Cargo, Bun and Renovate |
| SHA-256, FIPS 180-4 | 0 | The checksum of every KDE tarball, written in `kde/pins.toml` and checked before unpacking |
