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

Stage 4 sets the security bar: two OWASP standards, and the security considerations of every
protocol's own standard, as [`THREAT-MODEL.md`](THREAT-MODEL.md) applies them, with its departures.
Both OWASP texts are CC-BY-SA-4.0 and are read at their own sites; they are cited by row and never
quoted at length. The same stage added to the pin table the standards its requirements cite that
were not yet held: they are rows below marked "held for", until the stage named implements them.
Two pitfalls for whoever cites: the held RFC 9525 has its reference labels replaced, so cite it by
section number; RFC 8314, the mail client's TLS policy, is under `smtp/`, not `security/`.

Stage 5's domain, `zganda-domain`, is the first code to read input: what the user types, on the
strict path of each value, and what a server sends, on the liberal one. The rows marked 5 are met
there, through the library each names, and none departs from its standard. The repairs of the
liberal path (white space around an address, a dot at the end of a domain name, a local part longer
than RFC 5321 allows or with stray dots kept as sent, a keyword lowered, a name cut to its bound)
are tolerances of what servers send, each returned as data with its offset; an address so read is
sent to as it was read.

Stage 6's item models implement Qt's item model contract, and take their keys from the WAI-ARIA
Authoring Practices where the KDE guidelines, read first (rule 19), name none. The Authoring
Practices are a W3C web page, which `tools/reference.ts` cannot hold beside the RFCs and the
Unicode reports, so they are cited by address with the date they were read.

Stage 10 places the store in each system's directory for an application's data. The four documents
that say where that is are web pages, cited by address with the date they were read.

Stage 11's document, `docs/INTERFACE-PRINCIPLES.md`, names the accessibility standard the
interface is designed to: EN 301 549 V4.1.1, which applies WCAG 2.2 at level AA to software. It
is a target met as far as Qt Quick allows, with the gaps in `docs/REGISTER.md`, and never a claim
of conformance. V3.2.1 is still the edition the European Union's Official Journal cites; V4.1.1
contains it for this program's purposes.

| Standard | Stage | How far |
| --- | --- | --- |
| The REUSE specification, and SPDX licence expressions and identifiers, at the versions `reuse lint` 6.3.0 implements | 0 | In full: every file's licence and copyright are known, from its two-line header or from `REUSE.toml`, and `reuse lint` passes |
| The Rust 2024 edition | 0 | The language every crate is written in (edition 2024, resolver 3) |
| C++20, ISO/IEC 14882:2020 | 0 | The language of the shim and of the C++ CXX-Qt generates, compiled with `-std=c++20`; the standard KDE Frameworks 6 build with |
| ECMAScript and TypeScript, as Bun 1.4.5 and the type checker of `tsrs` implement them | 0 | The language of the scripts under `tools/` |
| TOML, YAML and JSON (RFC 8259), at the versions the tools that read them implement | 0 | The configuration files: Cargo's, mise's, the pin tables and the linters' (TOML); the workflows (YAML); the scripts' packages and Renovate's (JSON) |
| EditorConfig | 0 | The repository's `.editorconfig`, kept: UTF-8, LF line endings, a final newline |
| Semantic Versioning 2.0.0 | 0 | How every version the stage pins is read, by Cargo, Bun and Renovate |
| SHA-256, FIPS 180-4 | 0 | The digests that pin Qt's and the KDE libraries' variants in `platform.toml`, and the checksums of the sources `just reference` fetches, in `references/` |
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
| OWASP Application Security Verification Standard 5.0.0 | 4 | The bar, at Level 2, for the chapters that apply to a client that is never a server: the requirements of `THREAT-MODEL.md` cite its rows, and its departures are listed there |
| OWASP Thick Client ASVS 5.0.2 | 4 | The bar, at Level 1, with the Level 2 rows `THREAT-MODEL.md` takes; its departures are listed there |
| RFC 9207, issuer identification in OAuth authorisation responses | 4 | Held for stage 43 (the mix-up defence of AU-08) |
| RFC 6068, the `mailto:` URI scheme | 4 | Held for stages 17 and 61 (LI-04) |
| RFC 6570, URI templates | 4 | Held for stages 16 and 19 (IN-17) |
| RFC 9266, channel bindings for TLS 1.3 | 4 | Held for stages 37 and 40 (AU-05) |
| RFC 8030, RFC 8291 and RFC 8188, Web Push and its message encryption | 4 | Held for stage 31 (a push relay, a named threat of `THREAT-MODEL.md`) |
| RFC 7489, DMARC | 4 | Held for stage 23 (MD-12) |
| RFC 8398, internationalised e-mail addresses in certificates | 4 | Held for stage 60 (CM-04) |
| RFC 2557, MHTML | 4 | Held for stage 25: `Content-Location` is one more way a message names a URL (MD-03) |
| RFC 8621, JMAP Mail, §2, §3, §4.1 and §6 | 5 | The shapes of `Mailbox`, `Message`, `Thread` and `Identity`; the keyword grammar of §4.1.1, its limit of 255 octets and the known keywords `$draft`, `$seen`, `$flagged` and `$answered`; the rights of `myRights`; roles in lower case. A keyword a server sends with upper case is lowered and read, a known name as known; a role is not repaired |
| RFC 8620 §1.2, the `Id` type | 5 | The reason for `ServerRef`'s bound of 1,024 octets, room above the 255 that JMAP allows for a backend to join several of a server's values. The domain does not check a reference's characters: only the backend that issued it reads it |
| RFC 5321 §2.4, §4.1.2, §4.1.3 and §4.5.3.1 | 5 | `EmailAddress`: the grammar of `Mailbox`, one combinator per rule, with no comment and no obsolete form; address literals; a local part kept as written and compared octet for octet, its quoted and unquoted spellings one value, and printed with the least quoting; the limits of 64 octets for a typed local part, 255 for the domain and 254 for the address. A received local part is kept as sent up to 255 octets |
| RFC 6531 §3.3 | 5 | UTF-8 in the local part and U-labels in the domain, on both paths |
| RFC 6532 §3.1 and RFC 5198 §6 | 5 | The address reader refuses invalid UTF-8; names are held in NFC and are equal when their NFC text is |
| RFC 5890 and RFC 5891 §5; UTS #46 §4 | 5 | `DomainName`, through `idna`: UTS #46 processing, non-transitional, with STD3 rules, the hyphen checks and the DNS lengths, held as the lower-case ASCII form. The conformance test of UTS #46, `IdnaTestV2.txt` of Unicode 18.0.0, passes in the fast group, every one of its 6,396 test lines |
| RFC 6154 §2 and RFC 8457 | 5 | The known mailbox roles: `all`, `archive`, `drafts`, `flagged`, `junk`, `sent` and `trash` (RFC 6154), `important` (RFC 8457), and `inbox` (RFC 8621 §2). Any other role is kept by name |
| RFC 5788 | 5 | The registry `Keyword` is open over: `$forwarded`, `$phishing`, `$junk` and `$notjunk` are known from it, and any other keyword that meets the grammar is kept by name |
| UAX #15, Unicode normalisation forms | 5 | NFC for names, and NFKC followed by full case folding for `MatchKey`, through `icu_normalizer` and `icu_casemap`. NFKC is applied to no text that is shown, sent or stored as the text: no text type can be made from a `MatchKey` |
| UAX #29 §3, grapheme cluster boundaries | 5 | Through `unicode-segmentation`: a received name longer than its bound is cut at an extended grapheme cluster boundary, never inside a cluster, and one whose first cluster alone is longer is refused |
| UTS #39 §3.3, §4 and §5; Unicode Technical Report #36 | 5 | `Skeleton`, the confusable skeleton of §4, and the restriction levels of §5.2, through `unicode-security`; the rules of §3.3's e-mail security profile, written on them, for a domain name's labels, a local part and a display name, which give `SpoofWarning`s. The profile accepts up to Moderately Restrictive, the highest level TR36 finds useful for domain names, applied to each label of a domain name as §3.2 allows. Mixed numbers (§5.3) are detected through `icu_properties`: a digit's `Numeric_Type=Decimal`, with the stability policy's guarantee of complete runs of ten, finds the zero of its number system. Runs of nonspacing marks follow §5.4 |
| RFC 3339 | 5 | The text form of `ReceivedAt` and `SentAt`, through `jiff`: printed in UTC, read from any offset |
| Qt's item model contract, as `QAbstractItemModel`'s documentation states it at Qt 6.12.1 | 6 | In full for list models: every change is bracketed by its begin and end call, a move's destination is Qt's and not the domain's, `layoutChanged` is never emitted, and a reset only where nothing smaller is true. Checked by `QAbstractItemModelTester` in its `Fatal` mode under random diffs, and by the trials' own persistent-index check (`TESTING.md`) |
| WAI-ARIA Authoring Practices, the listbox pattern (<https://www.w3.org/WAI/ARIA/apg/patterns/listbox/>) and the tree view pattern (<https://www.w3.org/WAI/ARIA/apg/patterns/treeview/>), read 2026-12-18 | 6 | The keys: Up, Down, Home and End move the current row of the message list and of the mailbox tree, as both patterns give them; Left and Right collapse and expand a tree row, or move to its parent and its first child, as the tree pattern gives them, and trade places in a mirrored window. Page Up and Page Down, which neither pattern names, move by a screen of rows. The roles, levels and set positions the tree pattern asks for are not given: Qt Quick exposes no tree (`docs/REGISTER.md`) |
| WAI-ARIA Authoring Practices, the window splitter pattern (<https://www.w3.org/WAI/ARIA/apg/patterns/windowsplitter/>), read 2027-01-02 | 12 | The two dividers between panes: the role of a separator, a name that holds the pane's, the arrows of the divider's direction, and Home and End to the pane's smallest and largest size. Left and Right trade places with the panes in a right-to-left window, as the line itself moves. Enter, which the pattern gives to collapsing the pane, does nothing: a pane is hidden by an action of its own. The value cannot be given (`docs/REGISTER.md`) |
| IEEE 754 binary32 | 6 | Nothing to conform to: it is why a list row is a multiple of 16 px high, as Qt's scene graph places items on a grid of 32-bit floats (`docs/REGISTER.md`) |
| RFC 8620 §1.2, §5.1 and §5.2 | 7 | A server's `Id` fits `ServerRef`; a `state` string, which has no stated bound, is a `Cursor` of at most 4,096 octets, one per account and data type, committed with the changes it covers. A `Destroy` of what is already gone does nothing, since a server may report as destroyed what this machine never saw |
| RFC 7162 (`HIGHESTMODSEQ`) and RFC 9051 (`UIDVALIDITY`, `UIDNEXT`) | 7 | They fit a `Cursor` scoped to one mailbox; the IMAP stage chooses the octets |
| RFC 6578 §3.2 | 7 | A `DAV:sync-token` fits a `Cursor` scoped to one collection |
| RFC 8621 §4.1 | 7 | The stored columns of a message are the properties `zganda-domain`'s `Message` holds; nothing is added or interpreted |
| Unicode Technical Standard #10, at the version `icu_collator` 2.4.1 implements, with CLDR's root collation | 7 | The collation `zganda_root`, which orders mailbox names in the store's display index: the root order at tertiary strength, its stamp stored in the database, and a golden test of names in many scripts. The store reads and writes no wire format; SQLite's file format is the library's, not a standard implemented here |
| The XDG Base Directory Specification, freedesktop.org (<https://specifications.freedesktop.org/basedir/latest/>), read 2027-01-02 | 10 | The data directory on Linux, through `dirs`: an absolute `XDG_DATA_HOME`, else `~/.local/share`; a relative value is ignored, as the specification requires |
| Flatpak's conventions for an application's data (<https://docs.flatpak.org/en/latest/conventions.html>), read 2027-01-02 | 10 | The same directory in the sandbox: Flatpak sets `XDG_DATA_HOME`, and the rule above follows it |
| Apple's File System Programming Guide, the Application Support directory (<https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/FileSystemProgrammingGuide/MacOSXDirectories/MacOSXDirectories.html>), read 2027-01-02 | 10 | The data directory on macOS, through `dirs`. The directory under it is `zganda`, the program's name, as Qt names it, and not a bundle identifier, which the guide's example uses |
| Windows' Known Folders, `FOLDERID_LocalAppData` (<https://learn.microsoft.com/en-us/windows/win32/shell/knownfolderid>), read 2027-01-02 | 10 | The data directory on Windows, through `dirs`: the local folder, not the roaming one |
| KDE Human Interface Guidelines, as held in `references/ref-docs/kde/develop-kde-org/` | 11 | The authority on design: each principle of `docs/INTERFACE-PRINCIPLES.md` cites its heading; five departures are in `docs/REGISTER.md` |
| EN 301 549 V4.1.1 (2026-09), clause 11 with 11.5 to 11.7, 5.10 and 12.3 (<https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf>), read 2027-01-02 | 11 | The target. The document lists each criterion that applies and what it asks; the stages that build windows show it, as far as Qt Quick allows |
| WCAG 2.2, levels A and AA (<https://www.w3.org/TR/WCAG22/>), and W3C's note on applying it to software that is not web (<https://www.w3.org/TR/wcag2ict-22/>), read 2027-01-02 | 11 | The criteria EN 301 549 applies, each with where the document answers it |
| UAX #9, the isolates, and UTS #39 §3.3 | 11 | The rule that a string from mail is isolated wherever it is joined with other text; the tests are stages 12 and 20's |
| Unicode CLDR's plural rules and locale formats | 11 | Through KDE's `i18n` and Qt's locale, never rules of our own |
