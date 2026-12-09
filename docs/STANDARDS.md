# Standards

The published standards zganda follows, the stage that implements each, and how far (rule 18 of
the umbrella specification). Nothing of our own is invented where a standard exists; a departure
from one is put to the developer and entered in `docs/REGISTER.md` with its reason.

Stage 0 begins the list. It invents no format, and it implements none of these standards in code
of its own: each is met through the language or the tool that reads it, at the version that tool
implements. A stage that implements a standard in our own code adds it here, and keeps its text in
the repository where the text's licence allows.

Stage 2's generator of synthetic mail, `zganda-mailgen`, writes messages that obey the RFCs below
marked "written, never read". Nothing in the program reads mail yet: a later stage that parses
these formats adds its own row and says how far it reads them. The texts are under
`references/ref-standards/`, as `references/standards.toml` lists them.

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
| RFC 5322, Internet Message Format | 2 | Written, never read: the generator's output only. Header syntax, dates, message identifiers, CRLF line ends, and lines within 78 octets (998 at most), which the generator's own checks hold in the fast group |
| RFC 2045, 2046 and 2049, MIME | 2 | Written, never read: the generator's output only. MIME headers, the 7bit, quoted-printable and base64 transfer encodings, `multipart/alternative` and `multipart/mixed`, and their boundaries |
| RFC 2047, MIME encoded words | 2 | Written, never read: the generator's output only. Subjects and display names outside ASCII, with no encoded word cut inside a character |
| RFC 2183 and RFC 2231, `Content-Disposition` and parameter values outside ASCII | 2 | Written, never read: the generator's output only. Attachments and their file names |
| RFC 4648, base64 | 2 | Written, never read: the generator's output only. The base64 transfer encoding, through `encodify` |
| RFC 6657, the `charset` parameter of text parts | 2 | Written, never read: the generator's output only. `us-ascii` for ASCII text, `utf-8` for the rest |
| RFC 2606 and RFC 6761, reserved domain names | 2 | Written, never read: the generator's output only. Every address the generator writes is at a reserved domain, so nothing it makes routes |
| RFC 5788 and RFC 8621, IMAP keywords and the JMAP mail data model | 2 | Written, never read: the generator's output only. The keywords a message carries, and the names its record gives a message's fields |
| JSON, RFC 8259 | 2 | The lines the oracle under `oracle/` prints, one object per message, which `zganda-testkit` reads into typed values and refuses when a field is unknown |
| C# 15, as the .NET SDK 11.0.100's compiler implements it | 2 | The language of the oracle program, `LangVersion` pinned |
| The WARC format 1.1 (ISO 28500 revised by the IIPC) | 3 | Read and written by `zganda-testkit` for recorded exchanges. The text is not kept in the repository: its page, `https://iipc.github.io/warc-specifications/specifications/warc-format/warc-1.1/`, states no licence, nor does the repository behind it, so it is read there |
