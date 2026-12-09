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
| The WARC format 1.1 (ISO 28500 revised by the IIPC) | 3 | Written by the recorder in `tools/exchanges.ts` and read by `zganda-testkit`. The recorder writes uncompressed files of CRLF line ends: one `warcinfo` record (`application/warc-fields`; the server, the release it reported, the image's tag and digest, the protocol, the endpoint, the security and the register entries the file is evidence for), then one `request` or `response` record for each turn, with `WARC-Target-URI`, `Content-Type` and a header of our own, `Zganda-Security`. Record identifiers are numbered and every date is one fixed date, so that a file taken again is the same bytes; no digest is written, nor any record of another type, segment or compression. The reader takes `WARC/1.1` and `WARC/1.0` version lines, header lines with their continuation lines, and a block of exactly `Content-Length` bytes, which it compares with the bytes that remain before it takes them; it keeps header values as bytes, and refuses a file with LF line ends, one with no length, and one that ends short of a record's end. The text is not kept in the repository: its page, `https://iipc.github.io/warc-specifications/specifications/warc-format/warc-1.1/`, states no licence, nor does the repository behind it, so it is read there |
| Media types, RFC 6838 | 3 | The block of a line protocol's turn in a recording is `application/x.zganda.imap-turn`, `application/x.zganda.smtp-turn` or `application/x.zganda.sieve-turn`, in the unregistered tree (the `x.` prefix) that RFC 6838 §3.4 gives to types no one has registered; a client's bytes are a `request` record and a server's bytes a `response` record. An HTTP exchange uses `application/http;msgtype=request` and `application/http;msgtype=response`, which RFC 9112 §10.2 defines. WARC leaves the type of such a block open |
| RFC 2606 and RFC 6761, reserved domain names | 3 | Every address in a recording, a seed file or a server's configuration is at a reserved domain: `example.test` for accounts and for each container's host name (`<service>.example.test`), `example.org` for the one outside address of the check that nothing leaves the machine. The fast tests of the corpus read every recording and fail on an address outside them |
