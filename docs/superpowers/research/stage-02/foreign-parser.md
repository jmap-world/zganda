# Stage 2 research: an independent check of generated mail by a parser from outside Rust

Researched on 2026-12-09 on an Apple M5 Max, macOS 26.7.3, arm64 (the same machine as the
generator report). Every claim is marked **verified** (a page or file I read, or a command I ran
today) or **recalled** (memory, unchecked). The scratch work is under
`/private/tmp/claude-501/s/911785713562/scratchpad/stage2/foreign-parser/`; the repository holds
nothing of it. The test messages are 10,000 made by the prototype generator on mail-builder
(`mail-generator/pkg2`, seed 11, `force` mode, 64 MB, seven scripts, all shapes of the mix), with
their records, and 24 hand-made messages with planted defects (`plant/`, made by `mkplant.py`).

## 1. What I would propose

**Run MimeKit 5.0.0 as a separate program in the slow group, on Linux; keep FFI out.** Everything
in this section was run, except the Rust side and the CI wiring.

The mechanism, as a programmer meets it:

- The generator test (a slow test, so a `slow` test binary) writes N messages to a temporary
  directory as `NNNNNNN.eml` and the records as `records.jsonl`, the layout of `eml/` and
  `records.jsonl` in the scratch directory.
- It runs one child process, `dotnet run view.cs -- <dir>`, where `view.cs` is a single C# file
  (about 120 lines, `cs/view.cs`) that needs no project file:

  ```csharp
  #:package MimeKit@5.0.0
  #:property PublishAot=false
  #:property RestorePackagesWithLockFile=true
  ```

- The child prints one JSON line per message: decoded subject, `from`/`to`/`cc` (name, address),
  date as Unix seconds, `messageId`, `inReplyTo`, `references`, the tree of parts (type; for a
  leaf, charset, transfer encoding, filename, decoded length, SHA-256 of the decoded bytes), and
  `issues`: the list of **compliance violations MimeKit's own parser reports**, each with a name
  and a severity. Nothing is printed that the Rust side could not compare.
- The Rust test reads the lines with `serde_json` (decided) and compares them with the record. The
  rule of what "equal" means stays in Rust, and a mismatch fails the test with the message index.
  A non-empty `issues` list at severity Major or Critical fails it too, with the violation's name.
- The record would need one more field to use the SHA-256: the generator already holds each
  part's decoded bytes when it encodes them, so it is one line there. Without it the decoded
  length is compared, which found every planted length error (section 4).
- Pinned: the SDK by `mise.toml` (one `dotnet` entry, section 3.3), the package by the exact
  `#:package` version and a `packages.lock.json` beside the file (written by the property above;
  seen). Renovate's NuGet manager reads `#:package` in `.cs` files (a blog post and Renovate's
  change announced in February 2026; not tried here).

On this machine the check took, for 10,000 messages (64 MB): **0.98 s** with the build cached;
first run after a change, 4 s; a message at a time, 0.12 s a process. Result: **0 differences and
0 compliance issues** over the 10,000 messages. With the three planted record errors of section 4
it reports each.

The same mechanism serves the two later stages unchanged: stage 21's parser is compared the other
way round (feed our parser and the foreign one the same malformed file; compare the two JSON
lines, and list what MimeKit calls a defect), and stage 3x's generator closes on "passes an
independent validator" with this run plus a real server (section 3.5).

## 2. The field

Versions and dates were read today from the NuGet, npm, crates.io, Maven Central, MetaCPAN, Docker
Hub and GitHub APIs. "12 m" is releases since 2025-12-09. All figures of speed are for the same
10,000 messages, one process, this machine, build or restore already done.

| Candidate | Version, date; 12 m | Licence | Maintenance, advisories | Reports defects? | Part tree and per-part facts | 10,000 messages | Needs | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **MimeKit** (.NET) | 5.0.0, 2026-11-10; 8 | MIT | Pushed 2026-12-08; one author; 3 advisories (2024-07, 2026-03, 2026-10), none about parsing mail we make | **Yes**: `MimeParser.ComplianceLogger`, 102 violation kinds, severity and category each (new in 5.0, section 3.1) | Full tree; type, charset, CTE, filename (RFC 2231 decoded), decoded content stream | 0.98 s | .NET SDK: 201 MB download, 326 MB SDK and 500 MB runtimes on disk; packages 99 MB | **First choice** |
| Go standard library (`net/mail`, `mime`, `mime/multipart`, `mime/quotedprintable`) | Go 1.27.4 | BSD-3 | Go team | No; errors on some malformed input only | Parts through `multipart`; we write the walk (200 lines, `go/view.go`) | 0.37 s | Go toolchain: 67 MB download, 312 MB on disk; no module file for a stdlib-only program | **Strongest alternative** |
| `jhillyerd/enmime/v2` (Go) | v2.5.0, 2026-09-05 | MIT | Pushed 2026-12-07; no advisories listed | Yes, an `Errors` list (7 kinds seen) | Flattened: text, HTML, inlines, attachments; no tree | 1.65 s | Go plus 20 modules (73 MB of module cache), a `go.mod` and `go.sum` | Reject: no tree, heavy; one useful check (charset detection) |
| `emersion/go-message` (Go) | v0.18.2, 2024-09-28; 0 | MIT | Last push 2025-02 | Not examined | Tree | not run | modules | Reject: no release in 15 months |
| Python `email`, `policy.SMTP` with `raise_on_defect` | 3.15.2 (Homebrew here) | PSF | CPython | A short list of defect classes, raised | Tree | 6.97 s | A Python: the machine has one; `uv` 0.13.13 is pinned | Weak oracle, cheap; the other report used it |
| Dovecot 2.4.5 `doveadm fetch imap.envelope imap.bodystructure` | 2.4.5, 2026-11-30 (image) | MIT and LGPL-2.1 (recalled) | Image rebuilt monthly | No | Tree; **encoded** sizes, not decoded; subject left RFC 2047 encoded | about 1.1 s, container | Image `dovecot/dovecot:2.4.5-root`, 65 MB (arm64) | Belongs to the server stage; section 3.5 |
| GMime 3.2.16 (C) through `notmuch show --format=json` or `mu` | 3.2.16, 2026-12-02 | LGPL-2.1+ | Pushed 2026-12-07 | No | Tree (notmuch: per part content type and charset; recalled) | not run | Homebrew `notmuch` 0.40 or `mu` 1.14.4 (bottled; not installed) and a Xapian database | Reject: needs a mail database; no decoded SHA; HTML dropped by default (page read) |
| `gmime`, `gmime-sys` crates (FFI) | 0.8.1, 2021-11-21; 0 | MIT | One owner, 15,000 downloads, `gtk-rs` 0.14 | n/a | n/a | not built | glib, GObject, libgmime-3.0 | Reject: section 3.6 |
| `postal-mime` (Bun) | 4.2.1, 2026-11-10; 28 | MIT-0 | Pushed 2026-11-30; 3 advisories, 2 dated 2026-11-10 (address parsing, boundary matching) | **No**: "malformed message content is not an error" (README read) | **Flat**: text, html, attachments; no tree, no CTE, no charset of a text part | 0.75 s | Nothing new: Bun 1.4.5 is pinned; no dependencies | Reject as oracle: too tolerant and no tree |
| `mailparser` (Bun or Node) | 3.15.2, 2026-12-02; 64 | MIT | same author | No | Flat | not run | 9 dependencies, `nodemailer` among them | Reject: same as `postal-mime`, heavier |
| Perl `Email::MIME` | 1.954, 2024-05-02 | Perl 5 | no release in 19 months | Not examined | Tree | not run | Not installed here (`Can't locate Email/MIME.pm`) | Reject: stale, no tool pinned |
| Java `apache-mime4j` | 0.8.14, 2026-04-22 | Apache-2.0 | Pushed 2026-12-02 | SAX-style events; strict mode exists (recalled) | Tree | not run | No JDK here (`/usr/bin/java` is the stub) | Reject: a JDK to add for one check |
| `reformime` (Courier maildrop) | n/a | GPL (recalled) | n/a | n/a | Prints structure as text | not run | not installed | Reject: text output; not looked at further |

## 3. Reasoning per decision

### 3.1 Why MimeKit

The reason is one feature, not completeness in general: MimeKit 5.0.0 (2026-11-10) can report what
its parser found wrong. `MimeParser.ComplianceLogger` takes an `IMimeComplianceLogger`; with none
set, "no compliance checks are performed at all" (XML documentation of `MimeKit.Core.xml` inside
the package, read). `MimeComplianceOptions` has `Context` (`Transport` by default, or `Storage` for
mail read from disk: it changes the severity of bare line feeds and oversized lines, not which are
reported), `EnabledValidators` and `MaxIssuesPerViolation`. `MimeComplianceViolation` has 102
kinds (listed from the XML file): bare CR or LF in header or body, oversized line, 8-bit bytes in
header or body, null bytes, invalid or repeated headers, missing `Date`, `From`, `Message-ID` and
`MIME-Version`, repeated `Content-Type` and other single-use headers, invalid
`Content-Transfer-Encoding`, an illegal encoding on a multipart or `message/rfc822`, a missing or
invalid boundary, invalid or repeated parameters, RFC 2231 errors, invalid RFC 2047 encoded words
and their placement, about forty address syntax errors, base64 character and padding errors,
quoted-printable errors, a missing closing boundary, and uuencode errors. Each issue has a
severity (`Minor`, `Major`, `Critical`), categories (interoperability, data loss, security), line
and column, and a description. The older knobs are still there: `ParserOptions` has
`AddressParserComplianceMode`, `ParameterComplianceMode` and `Rfc2047ComplianceMode`, each Loose
(the default) or Strict; its documentation says that even Strict is "fairly liberal". The
compliance logger is the way to learn what was tolerated; the Strict modes change what is
accepted, not what is reported.

What it exposes, as my 120-line program uses it (all verified by running): `MimeMessage.Subject`
(RFC 2047 decoded), `From`/`To`/`Cc` lists with `Name` and `Address`, `Date` as a `DateTimeOffset`,
`MessageId` (without brackets), `InReplyTo`, `References`, the body as `Multipart`, `MessagePart`
(`message/rfc822`) or `MimePart`, `ContentType.Charset`, `ContentTransferEncoding`, `FileName`
(RFC 2231 `filename*` decoded: the 4,000 or so messages with one agreed with the record), and
`Content.DecodeTo(stream)` for the decoded bytes. Raw headers stay in `Headers`.

Maintenance: MIT; the repository was pushed to on 2026-12-08; eight releases in twelve months; one
author (the same as GMime, as the brief says). Three published security advisories, none in the
parts we use (a TNEF allocation, an SMTP injection through a quoted local part, a .NET library
denial of service). 5.0.0 splits the package into `MimeKit`, `MimeKit.Core` and
`MimeKit.Cryptography`; the last needs BouncyCastle, which we never load.

It is not an independent check of everything. It does not flag: a `To` line over 78 octets (the
advisory limit; MimeKit's `OversizedLine` is the SMTP limit, 1,000), an encoded word cut inside a
character (its documentation says decoded text is not checked), a charset label that does not
match the bytes, an unknown charset, a base64 or quoted-printable line over 76 octets, or a
trailing space on a 7bit line (all in section 4).

### 3.2 The strongest alternative: Go's standard library

A 200-line program (`go/view.go`) using only `net/mail`, `mime`, `mime/multipart`,
`mime/quotedprintable`, `encoding/base64`: 0 differences over the 10,000 messages in 0.37 s, and
no module file, since it imports nothing outside the standard library. The toolchain is smaller
than .NET's (67 MB download against 201 MB) and one `go vet` and `gofmt` are in the box. Its
strictness is real but is of another kind: it returns an error for a base64 character outside the
alphabet, a missing `Date`, an unclosed angle address, a multipart with no boundary parameter and
an unclosed multipart; it keeps going on everything else, and **it has no defect list**: a bad
`=ZZ` in quoted-printable is passed through, a bare line feed, an 8-bit byte in a 7bit body and
an unfolded 1,500-octet header all pass (section 4). It also needs us to write the part walk, the
transfer-decoding switch and the filename rule (about 70 of the 200 lines), where MimeKit gives
them. Choose Go if the developer wants the lighter toolchain and is content that the check is
"two parsers agree" and not "a parser audited the bytes".

`enmime` v2.5.0 does give an error list and caught two things the others did not (a text part
whose bytes do not fit its charset label, and an unsupported charset), but it flattens the message
(no part tree), pulls twenty modules, and took 1.65 s. `go-message` has had no release since
September 2024.

### 3.3 What running MimeKit needs

- **The SDK.** `dotnet` is already on this machine (`~/.local/share/mise/dotnet-root`, installed by
  mise's core `dotnet` backend; six SDKs, 10.0.301 to 11.0.100, 3.6 GB in all, not from this
  repository's `mise.toml`). `mise registry` lists `dotnet` (and the alias `dotnet-core`) as
  `core:dotnet`; `mise ls-remote dotnet` shows 11.0.100 as the newest, and 3 newer releases hidden
  by `minimum_release_age`. One SDK is 201 MB to download (arm64, macOS and Linux alike, from
  `builds.dotnet.microsoft.com`; `Content-Length` read) and 326 MB plus 500 MB of shared runtime
  on disk. I did not add it to `mise.toml`.
- **A pitfall of mise's backend.** All installed versions share one `dotnet-root`, and the muxer
  chooses the highest SDK: `mise exec dotnet@10.0.401 -- dotnet --version` printed `11.0.100`.
  With one SDK installed, as on a CI runner, this does not matter. Where several are, a
  `global.json` beside the program (`{"sdk":{"version":"10.0.401","rollForward":"disable"}}`)
  selects one; I ran the program under both SDKs that way.
- **File-based programs.** The SDK 10 and 11 run `dotnet run file.cs` with `#:package`,
  `#:property`, `#:sdk`, `#:project` and `#:include` directives (the Microsoft Learn page "File-based
  apps", 2026-11-23, search snippet; and by running it). No project file is needed.
- **A trap in them:** SDK 11 builds a file-based program for native AOT by default. With the
  cold NuGet cache of an empty directory, the first run downloaded **444 MB** (the ILCompiler and
  the runtime packs) and took 4.6 s; with `#:property PublishAot=false` it downloaded 99 MB (the
  five MimeKit packages) and ran at once, 0.75 s with NuGet's HTTP cache warm. Both measured with
  `NUGET_PACKAGES` pointing into the scratch directory.
- **Lock.** `#:property RestorePackagesWithLockFile=true` made NuGet write `packages.lock.json`
  next to the file, with a `contentHash` for each of the five packages (MimeKit, MimeKit.Core,
  MimeKit.Cryptography, BouncyCastle.Cryptography, System.Security.Cryptography.Pkcs). The CI
  switch to refuse a changed lock is `RestoreLockedMode` (recalled; not run). The existing
  `REUSE.toml` already covers `**/*.json`.
- **Time:** first run after any edit, 4 s (build, with the packages already restored); cached, 0.12
  s a process and 0.98 s for 10,000 messages. A cold runner pays the SDK download first; I could
  not measure it (section 5).
- **Warnings as errors work without a project.** With `TreatWarningsAsErrors=true`,
  `AnalysisLevel=latest-all` and `EnforceCodeStyleInBuild=true` as `#:property` lines,
  `dotnet build strict.cs` failed on my program: CA1308 twice, CA1031 once. `dotnet format` does
  **not** accept a `.cs` file (`FileNotFoundException: … does not appear to be a valid project or
  solution file`), so the formatter would need a project file or another tool.

### 3.4 Python's `email`

The other report's section 3.5 stands; I reran it with a 60-line script (`pyview.py`) under
`uv run --offline --no-project --python 3.15` (uv 0.13.13 as pinned in `mise.toml`; it found the
Homebrew 3.15.2 here, and the script's inline `# /// script` block names `requires-python`). 0
differences over 10,000 in 6.97 s. Strictness: it raised on four of my 24 planted defects (a bad
base64 character, a multipart without a boundary parameter, an unclosed multipart, an illegal
encoding on a multipart) and on nothing else. **A pitfall I met:** `email.message_from_binary_file`
gave decoded lengths shorter than the record for 9,168 of the 10,000 messages (511 against 507 for
the first), and `message_from_bytes(path.read_bytes())` gave none. The cause is recalled, not
read: the binary-file reader wraps the file in a text layer that translates CRLF. A pinned Python
on a runner is the open part: `uv` would download a managed CPython (from GitHub) where the
runner's own is another version; I did not test that.

### 3.5 A server's own parser

`dovecot/dovecot:2.4.5-root` (65 MB on arm64; Docker Hub API, today) with `doveadm fetch -u
dovecot 'uid imap.envelope imap.bodystructure' all` over a Maildir mounted at `/mail` printed both
for all 10,000 messages in about 1.1 s, with no error. It took more setting up than I expected:
Dovecot 2.4 needs a configuration file with `dovecot_config_version = 2.4.0`,
`dovecot_storage_version = 2.4.0`, `mail_driver = maildir`, `mail_path = /mail`,
`mail_uid`/`mail_gid` of a non-root user, `mail_index_path = /tmp/idx`, a `userdb passwd` section
and **a `passdb` section even though no one logs in** (without it the auth process dies at start;
the log says "No passdbs specified"), and the master process running in the background
(`dovecot -F`) so that `docker exec … doveadm` has an auth socket. `doveadm` alone, one-shot,
failed ("auth-userdb: No such file"). What it gives: the IMAP envelope (the subject still RFC 2047
encoded, so the Rust side decodes it, which makes it a weaker check of decoding) and the body
structure with type, charset, encoding, `name`/`filename`, and the **encoded** size and line
count, not the decoded length: it cannot find a two-octet error in the record's decoded length.
It reports no defects. I pulled the image for the trial and removed it after.

So this check belongs to the next stage, where servers run in containers anyway: there, "the
server accepts the message and its BODYSTRUCTURE matches the record's tree and charsets" is a real
end-to-end test of the bytes. It is not a substitute for a parser that reports decoded content
and defects.

### 3.6 FFI

I do not think FFI is the better road here, for four reasons: (1) the project allows `unsafe` in
two crates only, and a foreign library would be a third or would widen the shim; (2) the only
GMime binding on crates.io is `gmime` 0.8.1 / `gmime-sys` 0.8.1 (MIT, one owner, last release
2021-11-21, built on `glib` 0.14 and `gio` 0.14 of the gtk-rs family, which would be a second
version of crates the build may later contain; it needs `libgmime-3.0`, `glib` and `gobject`
installed, on three platforms, one of them Windows); (3) MimeKit and Go cannot be linked into Rust
without hosting a runtime; (4) a crash in a C parser given malformed bytes would take the test
process with it, which a child process contains. The one place where FFI would win is **differential
fuzzing** of the project's own parser against a C reference: libFuzzer calls the target millions of
times a second and a child process costs about 0.12 s to start. A long-lived child that reads
length-prefixed messages on stdin and answers one JSON line each would be the middle road
(unmeasured); the `fuzz/` crate is a workspace of its own, outside the gate, so its `unsafe` is
a smaller question than elsewhere, but it is the developer's.

### 3.7 JavaScript on Bun

It is the cheapest in tooling (Bun 1.4.5 is pinned; `bun add --exact postal-mime@4.2.1` took 1 s
and 9 MB; zero dependencies; the file would be one more `tools/*.ts` with every gate already on it)
and the trial ran in 0.75 s with **0 differences** on the 10,000 messages, comparing subject,
addresses, date, ids and, for the leaves that are not text, type, filename and decoded length. It
fails as an oracle for three reasons: it returns **no part tree** (text, HTML and attachments in
flat lists), so the record's tree cannot be compared; it decodes text parts to JavaScript strings
with no charset label and no transfer encoding, so the record's fields for them have nothing to
meet; and it **reports no defects** (its README: malformed content "is not an error"; none of my
24 planted messages raised or was marked; it even joined the two halves of an encoded word cut in
a character into `пр`). Two of its three advisories are dated 2026-11-10, in address parsing and
boundary matching. `mailparser` has the same flat shape with nine dependencies. If the developer
wants no new toolchain at any cost, `postal-mime` checks metadata and attachments only.

## 4. What the builds said

Hardware as above. SDK 11.0.100 unless said; MimeKit 5.0.0 with `.NET` 11; Go 1.27.4; uv 0.13.13;
Python 3.15.2; Bun 1.4.5; `postal-mime` 4.2.1; `enmime` v2.5.0; Dovecot 2.4.5. Commands run from
the scratch directory; times are wall clock.

| Command | Seen |
| --- | --- |
| `mailgen-mb 11 10000 maildir md force`, then the `cur/` files copied to `eml/NNNNNNN.eml` | 10,000 messages, 64 MB, 0.55 s |
| `dotnet run probe.cs -- eml/0000005.eml` with `#:package MimeKit@5.0.0` (the first ever) | Printed the subject; 3.98 s; `~/.nuget/packages` gained `mimekit`, `mimekit.core` (48 MB), `mimekit.cryptography` (18 MB), `bouncycastle.cryptography` |
| `dotnet run view.cs -- eml > mimekit.out` (SDK 10.0.401 by `global.json`, and 11.0.100) | 10,000 lines; **0.98 s** with the build cached; 1 message 0.12 s; after `touch` 0.24 s |
| `cmp.py records.jsonl mimekit.out` | 0 differences in subject, from, to, cc, date, message id, in-reply-to, references, part types, charsets, encodings, filenames, decoded lengths; **0 compliance issues** in 10,000 messages |
| Same with `NUGET_PACKAGES=<empty dir>`, as the file stands | 444 MB downloaded (ILCompiler, runtime packs), 4.55 s |
| Same with `#:property PublishAot=false` and `RestorePackagesWithLockFile=true` | 99 MB, 0.75 s; `packages.lock.json` written beside the file |
| `mise exec dotnet@10.0.401 -- dotnet --version`, then `which dotnet` | `11.0.100`, `~/.local/share/mise/dotnet-root/dotnet` |
| `dotnet build strict.cs` with `TreatWarningsAsErrors`, `AnalysisLevel=latest-all` | 3 errors (CA1308 x2, CA1031); `dotnet format … view.cs` fails: not a project or solution |
| `go run view.go eml` (stdlib only, no `go.mod`, `GOTOOLCHAIN=local`) | 0.37 s; 0 differences |
| `go build` then `goview eml` | 0.13 s; 0.30 s; binary 4.6 MB |
| `go get github.com/jhillyerd/enmime/v2@v2.5.0`, `enview eml` | 20 indirect modules, 73 MB module cache (in the scratch directory); 1.65 s; no error list entry on the 10,000 messages |
| `uv run --offline --no-project --python 3.15 pyview.py eml` | 6.97 s; 0 differences with `message_from_bytes`; 9,168 `decodedLength` differences with `message_from_binary_file` |
| `bun add --exact postal-mime@4.2.1 mailparser@3.15.2` (cache in scratch), `bun view.ts eml` | 29 packages, 1.1 s, 9.2 MB; 0.75 s; 0 differences (subject, addresses, date, ids, non-text parts) |
| `docker run -d … dovecot/dovecot:2.4.5-root dovecot -F`, `docker exec … doveadm fetch -u dovecot 'uid imap.envelope imap.bodystructure' all` | After four configuration fixes (section 3.5) 10,000 messages in 1.0 and 1.2 s, 0 errors; image removed after |
| Planted record errors: index 3 `decodedLength` + 2, index 4 `charset` changed; `cmp.py records-planted.jsonl` on each output | MimeKit, Go and Python: each reports exactly `decodedLength (3, ('b', 49, 47))` and `charset (4, ('b.0', 'iso-8859-1', 'utf-8'))`, nothing else |
| `mkplant.py`: 24 messages, then each program | The matrix below |

### The planted defects

`+` the program reported it (as a violation, an error or an exception), `-` it did not; `n/a` not
applicable. Dovecot and `postal-mime` reported none of the 24. MimeKit's names are its violation
kinds. Its severities were not tabulated; read from its API, `MissingMimeVersion` and
`Unexpected8BitBytesInHeader` are Minor, `OversizedLine` and `InvalidEncodedWord` Major.

| Planted message | MimeKit | Go stdlib | enmime | Python strict |
| --- | --- | --- | --- | --- |
| 01 one unfolded 1,500-octet `Subject` token (a 1,509-octet line) | + `OversizedLine` | - | - | - |
| 02 `To` of 109 octets (advisory 78) | - | - | - | - |
| 03 8-bit bytes in a `7bit` body | + `Unexpected8BitBytesInBody` | - | - | - |
| 04 charset label `utf-8`, bytes Latin-1 | - | - | + (charset mismatch) | - |
| 05 bare LF in a body | + `BareLinefeedInBody` | - | - | - |
| 06 bad quoted-printable (`=ZZ`, lone `=`) | + `InvalidQuotedPrintableEncoding` | - | - | - |
| 07 bad base64 (`!`, padding in the middle) | + two kinds | + error | + | + |
| 08 encoded words each cut inside a character (`=?utf-8?Q?=D0?=` and `=?utf-8?Q?=BF=D1=80?=`) | - | - | - | - |
| 09 encoded word of more than 75 characters | + `InvalidEncodedWord` | - | - | - |
| 10 no `Date`, `Message-ID`, `MIME-Version` | + three `Missing…` | + (`Date`) | - | - |
| 11 multipart without a boundary parameter | + | + | + | + |
| 12 multipart with no closing boundary | + | + | + | + |
| 13 header line over 998 octets | + `OversizedLine` | - | - | - |
| 14 quoted-printable line of 100 octets | - | - | - | - |
| 15 base64 line of 400 octets | - | - | - | - |
| 16 base64 label on a multipart | + `IllegalMultipartContentTransferEncoding` | - | - | + |
| 17 `name*=utf-8''%ZZ%D0%BF` | + `InvalidRfc2231Parameter` | - | - | - |
| 18 unknown charset `x-nonesuch` | - | - | + | - |
| 19 LF only line ends | + two kinds | - | - | - |
| 20 trailing space on a `7bit` line | - | - | - | - |
| 21 raw UTF-8 in a header | - (Minor kind exists; not raised in `Transport` context here) | - | - | - |
| 22 two `Subject` headers | + `RepeatedSubject` | - | - | - |
| 23 `From: A <a@example.org` (no `>`) | + `UnbalancedAngleBracketsInAddress` | + error | - | - |

Reading it against the other report's list:

- **Wrong charset label (generator bug 1).** Caught by comparing the label with the record in
  MimeKit, Go and Python (they all expose it); caught by none as a *defect*. `postal-mime` does not
  show the label of a text part; Dovecot shows it (body structure).
- **Two-octet decoded-length difference (bug 2).** Caught by comparing in MimeKit, Go, Python
  (shown above with the planted record). Not by Dovecot (encoded size only) and not by
  `postal-mime` for a text part.
- **Refused `7bit` line (bug 3).** A failure of the builder, before any bytes: no parser is
  involved.
- **Unfolded 1,500-octet token, 1,509-octet line.** Caught only by MimeKit (`OversizedLine`,
  limit 1,000). The same for any header line over 998 octets.
- **`To` lines of 109 octets.** Caught by no one; nor is the 78-octet advice checked by any
  parser. The check stays with the generator's own test (the other report counted lines).
- **An encoded word cut in a character.** Caught by no one: every parser joins adjacent encoded
  words before decoding and shows the correct text. A check that each encoded word decodes to
  whole characters stays a test in Rust.

## 5. Conflicts with the rules, pitfalls, what is unmeasured, the developer's choices, sources

### What adding a language costs this repository

A TypeScript file under `tools/` has: Oxfmt (`fmt`, `fmt-check`), Oxlint type-aware with
`--deny-warnings` (`scripts`), the licence header (REUSE), the scan of `tools/suppressions.ts`
(its `FORMS` list has the TypeScript forms: `oxlint-disable`, `@ts-ignore`…), Bun's frozen
`bun.lock` (REUSE covers it), `bunfig.toml`'s three-day minimum age, Renovate's `npm` manager, and
no extra set-up in CI (Bun is installed by mise). Beside it, a file in another language would
oblige (read in `docs/ANALYZER-CONFIG.md` (the scripts, the gate, What is not enforced), the
`justfile` (`scripts`, `fmt`, `fmt-check`), `REUSE.toml`, `renovate.json`, `tools/suppressions.ts`):

| Obligation | C# (MimeKit) | Go | Python (`uv run`) |
| --- | --- | --- | --- |
| Tool in `mise.toml`, version written once | `dotnet = "11.0.100"` (core backend; whether `lazy` works for it: not tried); `global.json` if more than one SDK may be present | `go` (core backend; tried only as the user's global) | `uv` is pinned; the Python itself is not (`requires-python`) |
| Formatter in `fmt` and `fmt-check` | `dotnet format` refuses a file-based program (seen): a project file, or a third-party tool (CSharpier; recalled) | `gofmt -l` is in the toolchain | `ruff format --check` (`aqua:astral-sh/ruff` is in mise's registry; recalled) |
| Linter, warnings as errors, in the gate | `#:property TreatWarningsAsErrors=true` and `AnalysisLevel=latest-all` work with `dotnet build file.cs` (seen: 3 errors on my first draft); needs a line in `scripts` or a new recipe and a `mirror` entry | `go vet`; `golangci-lint` is a separate tool (aqua) | `ruff check`, plus a type checker (`ty`) |
| Header lines | `//` two lines, as in TypeScript | `//` | `#`, above the `# /// script` block |
| Suppression scan | `FORMS` has no C# form: `#pragma warning disable`, `SuppressMessage`, `.editorconfig` severities would have to be added | `//nolint`, `//go:build ignore` | `# noqa`, `# type: ignore`, `# pyright: ignore`, `# fmt: off` |
| Lock | `packages.lock.json` (seen, REUSE covers `*.json`); direct pin exact | `go.mod` and `go.sum` (not needed for stdlib only) | none for a script with no dependencies |
| Renovate manager | `nuget` reads `#:package` (Renovate announcement, February 2026; not tried here); the SDK through `mise` | `gomod`; `mise` for the toolchain | `mise` for `uv`; a `requires-python` bound is not moved |
| CI set-up | 201 MB download, 826 MB on disk, on each of `ubuntu-26.04-arm` and `macos-26` (cached by the mise entry of `slow.yml`); **time not measured** | 67 MB download, 312 MB | none beyond `uv` already there; a managed Python downloads |
| The `no-cpp` style guard of principle P13 | A new row in `docs/PLATFORMS.md` and `docs/DEPENDENCIES.md`; the project says a language is used "the way its community uses it" | the same | the same |

None of the `mirror`, `versions` or `no-cpp` scripts needs a change for a new language, but
`suppressions.ts` does, and rule 2 forbids "custom lint machinery" only for enforcement we write:
adding a pattern to an existing scan is the developer's call.

### Conflicts and pitfalls

1. **Rule 3** (adopt only with approval): a C# or Go program would be a new language and a new
   dependency (MimeKit, or none for Go's standard library); the developer approves each.
2. **P13** (each language is used the way its own community uses it): a single-file C# program
   with `#:package` is current .NET practice (SDK 10 onwards); a Go program with one file and no
   module is not how Go projects are laid out, but runs.
3. **MimeKit's AOT default** costs 345 MB more downloaded if `PublishAot=false` is forgotten
   (4.55 s against 0.75 s measured).
4. **mise's `dotnet` backend picks the highest installed SDK**, so a pin in `mise.toml` is only
   half a pin on a machine with more than one.
5. **Python's `message_from_binary_file`** turned CRLF into LF in my run: a foreign check must read
   bytes and call `message_from_bytes`.
6. **`7bit` and the three limits.** MimeKit calls a line over 1,000 octets oversized; the
   documented RFC 5322 limit is 998 (excluding CRLF) and its advice 78. A generator that
   writes 999 or 1,000 octets passes MimeKit.
7. **Nothing private** (rule 10): all inputs are synthetic; the Dovecot trial read only the
   scratch Maildir. MimeKit's `issues` carry offsets and names, not content.
8. **A pulled container image** (Dovecot, 65 MB) was removed; the other trial downloads went to
   scratch (`NUGET_PACKAGES`, `GOMODCACHE`, Bun's cache), except the first MimeKit run, which wrote
   to the user's `~/.nuget/packages` (66 MB). `mise exec dotnet@11.0.100 -- …` printed "installing
   1 tool" and "already installed": it registered the SDK that was already in `dotnet-root` in
   mise's list and downloaded nothing.

### What is unmeasured

- CI set-up times on `ubuntu-26.04-arm` and `macos-26` (no workflow run), and MimeKit on Linux or
  Windows (a .NET program is portable, but I ran macOS arm64 only). Cold-runner SDK download time.
- The Rust side: no test was written; the cost of `std::process::Command` and `serde_json` under
  the lint table is not measured.
- A million messages (10,000 took 0.98 s, so about 100 s at the same rate if linear; memory not
  measured: the program writes lines as it goes but reads one file at a time).
- Whether `lazy = true` works for mise's `dotnet`; `RestoreLockedMode`; Renovate's handling of
  `#:package`; `dotnet format` with an `.editorconfig` through a project file.
- MimeKit on real malformed mail (stage 21): the planted set is 24 hand-made messages only.
- `notmuch`, `mu`, `reformime`, `Email::MIME`, `mime4j`: not installed or run; their lines in the
  table are from registries and metadata.
- `enmime` and Python's strictness on real-world mail; Windows for any candidate.

### The developer's choices

1. Whether a third language (C#, or Go) enters the repository for this one check, or the fast
   group's `mailparse` plus the stage-3 server is enough. This is the largest choice.
2. If yes: MimeKit (defect list, tree, speed) against Go's standard library (lighter, two parsers
   agreeing, no defect list).
3. Where it runs: I propose the slow group on Linux only (macOS runners are scarce, and the
   program is deterministic); local runs on the Mac through `just test-slow`.
4. Whether the record gets the SHA-256 of each part's decoded bytes (one line in the generator).
5. Whether `suppressions.ts` gets the new language's forms, and whether the C# file has a project
   file so that `dotnet format` can run.
6. Whether the longer-term differential fuzzing wants FFI or a long-lived child process.
7. Whether the postalsys corpus (see the generator report) is fed to MimeKit as well, for its
   real-world shapes: it is where defects would show.

### Sources

- Verified by reading: `~/.nuget/packages/mimekit.core/5.0.0/lib/net10.0/MimeKit.Core.xml`
  (the compliance API, the 102 violations, `ParserOptions`); the NuGet registration for `mimekit`
  (versions, dates, MIT); the GitHub API for `jstedfast/MimeKit`, `jstedfast/gmime`,
  `jhillyerd/enmime`, `emersion/go-message`, `postalsys/postal-mime`, `apache/james-mime4j`
  (pushes, advisories, licences); crates.io API for `gmime` and `gmime-sys`; npm registry for
  `postal-mime`, `mailparser`, `libmime`, `mailsplit`; MetaCPAN (`Email-MIME` 1.954); Maven Central
  (`apache-mime4j-core` 0.8.14); Docker Hub tags of `dovecot/dovecot`; Homebrew formula data for
  `gmime` 3.2.16, `notmuch` 0.40, `mu` 1.14.4, `dovecot` 2.4.5; the notmuch `show` manual
  (<https://notmuchmail.org/manpages/notmuch-show-1/>); `postal-mime`'s README in `node_modules`;
  `mise.toml`, `justfile`, `renovate.json`, `REUSE.toml`, `tools/suppressions.ts`,
  `docs/ANALYZER-CONFIG.md`; `.github/workflows/slow.yml`.
- Search snippets only (not read in full): Microsoft Learn, "File-based apps"
  (<https://learn.microsoft.com/en-us/dotnet/core/sdk/file-based-apps>), 2026-11-23;
  <https://www.devlead.se/posts/2026/2026-02-26-renovate-csharp-file-based-apps> on Renovate.
- Recalled: the licences of Dovecot; `RestoreLockedMode`; CSharpier; that notmuch's JSON has
  per-part `content-type`, `content-charset` and `content-length`; the cause of Python's CRLF
  difference; the strict mode of `mime4j`; `reformime`'s licence.
- Scratch programs: `cs/view.cs`, `go/view.go`, `goen/view.go`, `pyview.py`, `bunp/view.ts`,
  `cmp.py`, `mkplant.py`; outputs `mimekit.out`, `go.out`, `py.out`, `postal.out`, `dv.out`,
  `plant-mimekit.out`; all in
  `/private/tmp/claude-501/s/911785713562/scratchpad/stage2/foreign-parser/`.
