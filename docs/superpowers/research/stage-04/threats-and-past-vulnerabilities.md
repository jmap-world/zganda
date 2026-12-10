# Threats and past vulnerabilities: input to zganda's threat model

Research for stage 4, 2026-12-10. Area: published threat models and past vulnerabilities of mail
clients and of Qt, QML and KDE applications. Each claim is marked **V** (verified: the URL or file
named was read today, by me or by a fact-gathering helper whose notes are in the scratch directory)
or **R** (recalled, or seen only as a search snippet; not to be cited as fact). Stage numbers are
those of the umbrella's §5.

## 1. What I would propose

The threat model should be organised by the five attackers and by six trust boundaries, and it
should state one rule per boundary that the evidence below shows mail clients break most often.

1. **Message to interface.** A string derived from mail never reaches an item that interprets
   markup. Qt Quick's `Text` defaults to `Text.AutoText`, which turns any string with a tag on its
   first line into styled text that loads `<img>` sources (V, `qquicktext.cpp`). The network
   factory of §13 does not stop a local `file:` or `qrc:` source: Qt Quick's pixmap reader opens
   those directly, without the network access manager (V, `qquickpixmapcache.cpp`). So the
   bar must be "every mail-derived string is shown as plain text", not only "the QML engine has no
   network". The same holds for notifications, whose text the desktop renders as markup in
   another process (V, `knotification.h`; Plasma CVE-2018-6790). Stages 12, 23 and 32.
2. **Message to network.** "Remote content" must be defined as every URL a message can name, not
   only HTML resources: `message/external-body`, OpenPGP key URLs, calendar `ATTACH` and alarm
   sound URIs, vCard `PHOTO` and `LOGO`, CSS `@import` and `url()`, `srcset`, link previews. Each
   recent Thunderbird bypass came through a secondary path (V, MFSA 2026-121, 2026-140). One gate
   in the engine fetches, only on the user's word. Stages 25, 26, 49, 55, 59.
3. **Message to the program's life.** The program aborts on panic (§16). A panic reachable from
   message content in the main process is therefore a denial of service that recurs at every
   start until the message is deleted elsewhere: Thunderbird had exactly this bug class
   (CVE-2026-147717, V). Totality of every parser is a security requirement, with explicit
   bounds on depth, count and size, and start-up must not re-parse the offending message before
   the interface can offer to skip it. Stages 21, 23, 65.
4. **Server and network to the program.** The decided transport rules already answer the
   "NO STARTTLS" classes (V, USENIX Security 2021). What is still open: no fallback of
   authentication mechanism on a server signal; redirects that never carry credentials to another
   origin; autodiscovery that never walks up the domain and never sends a password before the
   user confirms the host; and a cap on every server-supplied length, including IMAP literals,
   which RFC 9051 leaves to the client (V). Stages 19, 37, 40, 43, 49.
5. **Another program to the program.** Most of this is decided (keychain, file permissions,
   same-user not defended). Open: what happens when no keychain is available (KMail falls back to
   an obfuscated file, V bug 441214; the decision should be "refuse and ask each time"); the
   second-instance channel accepts only the same user and treats every argument as hostile input
   (`mailto:` with `attach=` exfiltrated GnuPG secret keys from Thunderbird, Evolution and KMail,
   V); attachments opened through KIO with executables off (KIO's default, V) and, on macOS, saved
   with the quarantine attribute (V, `LSFileQuarantineEnabled`); crash dumps. Stages 12, 17, 18,
   26, 61, 62.
6. **Dependency to the program.** The incidents that bear on this repository steal developer and
   CI secrets at build or test time (rustdecimal, Shai-Hulud, tj-actions; V). State the developer's
   machine and CI as protected assets, and keep the existing pinning. Stages 0 (exists), 4, 66.

Against the decisions already made, the sources raise two points for the developer (§4): every
comparable desktop client but Delta Chat and Proton Bridge offers a certificate exception, and a
per-sender permission for remote content is keyed on a `From` that the message itself can forge.

## 2. The field

### 2.1 Sources

| Source | Covers | How far it applies here |
| --- | --- | --- |
| Qt documentation: "Qt Shared Security Model", "Handling Untrusted Data", `Text.textFormat` warning (`references/ref-docs/qt/qtdoc/doc/src/security/`, `qtdeclarative/src/quick/items/qquicktext.cpp`) V | What Qt defends and what it leaves to the application; environment and plugin paths out of Qt's scope; untrusted QML unsupported; rich text loads images | Directly: the QML shell |
| Qt security advisories (wiki.qt.io/List_of_known_vulnerabilities_in_Qt_products, edited 2026-12-09) V | Every Qt CVE since 2023 | Directly for Qt Core, GUI, Quick, image and text code the shell loads; not for Qt Network, which zganda does not use |
| KDE security advisories (kde.org/info/security) V | KMail, messagelib, KIO, Plasma, NeoChat, Ark, KShell, Konsole | Directly: KDE libraries are linked, and KMail is the closest relative |
| Mozilla advisories MFSA 2022-12, 2023-28, 2025-63, 2026-08, 2026-121, 2026-140 V | Thunderbird's recent message-borne bugs | High: same protocols and formats |
| Poddebniak et al., EFAIL, USENIX Security 2018 (efail.de) V | Decryption exfiltration in OpenPGP and S/MIME clients | Stages 25, 59, 60 |
| Müller et al., "Johnny, you are fired!", USENIX Security 2019 V (abstract) | Signature spoofing in 14 of 20 OpenPGP and 15 of 22 S/MIME clients | Stages 23, 59, 60 |
| Müller et al., "Re: What's Up Johnny?", ACNS 2019 (arXiv 1904.07550) V | Reply as decryption oracle; CSS hiding | Stages 28, 30, 59 |
| Müller et al., "Mailto: Me Your Secrets", IEEE CNS 2020 (paper PDF, nds.ruhr-uni-bochum.de) V | `mailto:` `attach=`; draft auto-save oracle on a hostile IMAP server | Stages 17, 28, 39, 61 |
| Haddouche, Mailsploit, 2017 (Wayback capture of mailsploit.com) V | Sender spoofing by RFC 2047 encoded control characters, 33 products | Stages 21, 23 |
| Chen, Paxson, Jiang, "Composition Kills", USENIX Security 2020 V (abstract and ;login: summary) | 18 sender-spoofing attacks from parser differences, 19 clients | Stages 21, 23, 25 |
| Englehardt, Han, Narayanan, PoPETs 2018 V | Tracking in mail: about 30% of mails leak the address on open | Stage 25 |
| Weddige, "Kobold letters", 2024 (lutrasecurity.com) V | CSS that changes content when forwarded | Stages 25, 28, 30 |
| Poddebniak, Ising, Böck, Schinzel, "Why TLS is better without STARTTLS", USENIX Security 2021 (nostarttls.secvuln.info) V (site, not PDF) | STARTTLS stripping, response injection, PREAUTH, UI; 40+ CVEs | Stages 37, 40 |
| Tang et al., "A Multifaceted Study on the Use of TLS and Auto-detect in Email Ecosystems", NDSS 2025 V | 49 clients: downgrades in auto-detect, 19 accept bad chains | Stages 37, 40, 43 |
| Wen et al., "Automatic Insecurity: Exploring Email Auto-configuration in the Wild", NDSS 2025 V (abstract only) | Auto-configuration attacks, 22 of 29 clients | Stage 43 |
| Serper, "Autodiscovering the Great Leak", Akamai/Guardicore 2021 V | Exchange Autodiscover walk-up leaked 96,671 unique credentials | Stage 43 |
| draft-ietf-mailmaint-autoconfig-07, §7 (datatracker) V | Security of mail auto-configuration | Stage 43; not in `references/` |
| RFC 8620 §8, RFC 9051 §11, RFC 3207 §4.2, RFC 8252, RFC 9700, RFC 9110 §15.4, RFC 8601 §7.1, UTS #39 §3.3 and §5, UAX #9 §2.4 (`references/ref-standards/`) V | Protocols' own security considerations | Every protocol stage |
| Microsoft, CVE-2023-23397 guidance (microsoft.com security blog, MSRC blog) V | A calendar reminder's sound path to a UNC share leaked NTLM hashes, no interaction | Stages 55, 56, 62 |
| Comparable clients' own pages (Thunderbird, KMail handbook, Evolution, Apple Mail, Proton, Tuta, Delta Chat, mutt) and audits (Cure53, 7ASecurity) V/R as in §2.4 | Defaults for remote content, certificates, credentials | Comparison only |
| Rust blog, npm blog, CISA, NVD on crates.io, npm, xz and GitHub Actions incidents V | Supply chain | Stage 4 and the repository's own tooling |

Not found, so not cited: a published threat model for any of the desktop clients (Proton's is
for its service and Bridge); a client-side CalDAV or CardDAV XXE CVE; a RustSec advisory for
`mail-parser` or `mailparse` (their package pages return 404, R); a KDE advisory for KMail storing
passwords in plain configuration.

### 2.2 Findings

Each row is a threat class or candidate requirement. "Arch" says what `ARCHITECTURE.md` already
answers; "Open" what the threat model or a requirement must still state.

**A hostile message**

| # | Class and evidence | What it asks of zganda | Arch / Open | Stage |
| --- | --- | --- | --- | --- |
| M1 | Remote content and tracking. PoPETs 2018 (V). Secondary paths bypass blocking: Thunderbird CVE-2026-118174 (OpenPGP key attachment URL loaded on display), CVE-2026-147705 (mbox "From " split makes a feed article that loads), V; KMail CVE-2018-19516 (HTML opened a browser window despite blocking), V | One fetch gate in the engine; "remote" means every URL a message names, in any part or header; nothing pre-fetched, including DNS | Arch: helper has no network, parent fetches on request (§14). Open: the full list of URL-bearing fields; `message/external-body` never followed | 25, 26, 49, 55, 59 |
| M2 | Per-sender permission keyed on a forged sender. Composition Kills, Mailsploit (V) show the displayed `From` is attacker-chosen | A per-sender allowance applies only when the sender is authenticated by the user's own server (`Authentication-Results` with the account's own authserv-id, RFC 8601 §1.2, §7.1, V), otherwise per message only | Open; §6.25 says "per message and per sender" | 25 |
| M3 | Content that changes by context. Kobold letters (V): hidden text shows only after forwarding; "Re: What's Up Johnny?" (V): hidden decrypted text quoted back in a reply | Reply and forward quote what the user was shown: from the plain-text form or the sanitised document with author CSS removed, never the raw HTML | Open; §6.30 raises quoting HTML | 25, 28, 30 |
| M4 | EFAIL (V): decrypted part stitched into one document with attacker parts, exfiltrated by a URL. CSS-only variant: Thunderbird CVE-2026-0818 (V) | A decrypted part is never in one document with any other part; no remote content in a message that holds a decrypted part, whatever the sender's permission; tampered or unprotected ciphertext (no MDC or AEAD) not shown | Arch partly: no remote fetch without the user. Open: the override for encrypted mail | 25, 59, 60 |
| M5 | Signature spoofing. "Johnny, you are fired!" (V): MIME wrapping, ID mismatch, UI redressing | Signature and encryption state drawn only in chrome a message cannot draw into; only the signed part marked; signer bound to the shown sender | Arch: helper returns pixels inside the message area (§14). Open: the chrome rule | 23, 25, 59, 60 |
| M6 | Sender spoofing by parsing. Mailsploit (V): NUL and newline in encoded words; Composition Kills (V): several `From`, folding, route syntax; Thunderbird CVE-2026-147703 (V): bare CR hides a second `From` | After decoding, control characters (C0, DEL, bidi controls) in an address or display name are an error or are shown escaped; several `From` or an unparseable `From` is shown as suspicious, never resolved silently; the address is shown, not only the name | Arch: P4, P10, deviations register. Open: these are refusals, not tolerances | 21, 23 |
| M7 | Homographs and bidirectional overrides. Thunderbird CVE-2023-3417 (V): U+202E in an attachment name; UTS #39 §3.3 (email profile), §5.1, §5.2; UAX #9 §2.4 (isolates), local, V | Every mail-derived string in the interface wrapped as an isolate; mixed-script and restriction-level checks on address domains and link hosts; IDN shown in A-label form when the check fails | Arch: `unicode-security` already accepted for the domain (DEPENDENCIES). Open: where checks run and what is shown | 11, 21, 23, 25, 26 |
| M8 | Link text differs from target; dangerous schemes. Konsole CVE-2025-49091 (`telnet:` ran bash, V); Discover CVE-2021-28117 (any scheme made clickable, V); KMail CVE-2016-7966 (linkifier injected HTML into the plain-text view, V) | Target shown before opening; `https`, `http` and `mailto` only, and `mailto` handled internally; every other scheme refused or confirmed; the plain-text linkifier is a parser with its own fuzz target | Arch: a click is an event, the core decides (§13). Open: the scheme list | 23, 25 |
| M9 | Attachment names and paths. CVE-2023-3417 (V); SySS 2022 (V): truncation and U+00A0 runs hide the extension; ktnef directory traversal 2017 (V); Ark CVE-2026-131961 (V): entry name read as a tool's option; Thunderbird CVE-2026-126132 (R): link attachment replaced by the file it names | Stored under a generated name; display name separate, control and bidi characters escaped, length capped with the extension kept visible; no attachment content ever interpreted as a path, URL or option; `.desktop`, `.url`, `.lnk` and `message/external-body` never followed | Arch: §6.26 closes on "cannot write outside the folder". Open: the rest | 26 |
| M10 | Opening with other programs. KIO `OpenUrlJob::setRunExecutables` is off by default and its documentation says mail clients should not turn it on (V, `kio/src/gui/openurljob.h`); macOS quarantine via `LSFileQuarantineEnabled` (V, Apple); Windows Mark-of-the-Web missing on drag (SySS, V) | Open through the platform with executables refused; files written from mail carry the platform's download mark | Open | 26, 62 |
| M11 | Parser resource exhaustion and crashes. Thunderbird CVE-2026-147717 (persistent crash), CVE-2026-147702 (stack exhaustion), V; lettre RUSTSEC-2026-0563 (V) and CR/LF injection advisories (R) | Totality plus stated bounds: MIME depth, parts, header count and length, decoded size, decompression ratio; no recursion on attacker depth; a message that ended the program once is skipped at the next start | Arch: "Parsers are total", fuzzing (§17). Open: bounds and the skip | 21, 23, 65 |
| M12 | Calendar and contact carriers. Thunderbird CVE-2026-147707 (iCalendar line injection through a quoted parameter) and CVE-2026-118177 (calendar locations accepted local files and shares), V; Outlook CVE-2023-23397 (reminder sound path to a UNC share, no interaction), V | No URI from iCalendar or vCard is fetched or opened automatically (alarm sounds, `ATTACH`, `PHOTO`); generation escapes parameters; an invitation is never added without the user | Open | 49, 51, 54, 55, 56 |
| M13 | `mailto:` abuse. "Mailto: Me Your Secrets" (V): `attach=` attached `~/.gnupg/secring.gpg` in Thunderbird, Evolution, KMail; directories zipped | Only RFC 6068 fields honoured; no file attached and nothing sent without the user; same parser for links in messages and from the system | Arch: §6.61 closes on exactly this. Open: links inside messages and the second-instance path | 17, 25, 61 |
| M14 | Mail reaches a rich-text interpreter in the interface. `Text.AutoText` default (V); `StyledText` supports `<img>` (V); local `file:` images bypass the network factory (V, `qquickpixmapcache.cpp`); Qt CVE-2025-12385 (`<img>` size hangs `Text`), CVE-2025-5683 (ICNS crash through `QTextDocument`), V; NeoChat CVE-2024-52868, a Kirigami application, leaked the user's address "due to a lack of escaping" (V, reporter's page); KMail CVE-2016-7966 (V) | Every `Text`, `Label` and Kirigami text item showing a mail-derived string sets `textFormat: Text.PlainText`; shown by a Qt Quick Test that feeds markup to every delegate and view; the stage-0 test extended to a local `file:` source | Arch: §13 network factory; §6.23 "never given to an item that interprets rich text". Open: every other surface (list delegates, titles, tooltips, dialogs, notifications), and local files | 0 (test), 12, 20, 23 |
| M15 | Notifications interpret markup in another process. `KNotification::setText` is markup, rendered by Plasma as `StyledText` (V, `knotification.h`); Plasma CVE-2018-6790 (V): remote image in a notification leaked the address | Subject and sender escaped before `setText`; no image from mail in a notification | Open; §6.32 covers privacy of content only | 32 |
| M16 | Images from mail decoded by C++ plugins. Qt CVEs in ICNS, KTX, SVG (CVE-2025-5683, CVE-2024-25580, CVE-2025-10729, CVE-2026-8168), V; Krita TGA advisory 2025 (V); Qt's own advice to ship only needed image plugins (V, shared security model) | An image from a message is decoded in the confined helper or in Rust, not by Qt's plugins in the main process; SVG from mail never decoded in the main process | Open; §6.26 asks how images reach QML | 24, 25, 26 |

**A hostile or compromised server, and the network**

| # | Class and evidence | What it asks of zganda | Arch / Open | Stage |
| --- | --- | --- | --- | --- |
| S1 | STARTTLS stripping and response injection. USENIX 2021 (V): Apple Mail CVE-2020-9941, Thunderbird CVE-2020-15685, Evolution CVE-2020-14928, Mutt CVE-2020-14954; KMail CVE-2020-15954 (V): SMTP went cleartext when authentication was unticked | Already decided in full (brief: TLS always, buffer discarded, no fallback); RFC 3207 §4.2 and RFC 9051 §6.2.1 require discarding pre-TLS knowledge (V). Add: PREAUTH on a connection without TLS closes it (RFC 9051 §7.1.4, V) | Decided. Open: PREAUTH; tests with the EAST toolkit or the stage-3 proxy | 37, 40, 41 |
| S2 | Authentication downgrade. Akamai 2021 (V): a 401 downgraded clients from OAuth or NTLM to Basic; Tang et al. NDSS 2025 (V): 8 clients leak credentials to a passive attacker in auto-detect | The mechanism is fixed per account at set-up; a server that stops offering it puts the account in "needs credentials", never a weaker mechanism; no SASL PLAIN or HTTP Basic before TLS (never possible here) | Open | 18, 19, 37, 40, 43 |
| S3 | Certificate validation done wrong. KMail 2021 (V): Cancel looped until the user accepted; KIO POP3 CVE-2014-3494 (V); messagelib CVE-2025-69412 ignored TLS errors (V); Geary CVE-2020-24661 (R detail): one exception trusted every certificate; Qt CVE-2023-34410, CVE-2024-39936 (V) | Already decided: refusal, no exception. Add: every connection of every protocol, including side channels (link checkers, image fetches, OAuth endpoints, autodiscovery) goes through the one verifier; a refusal is a terminal fault, never retried in a loop | Decided. Open: "every connection" | 19, 25, 43 |
| S4 | Autodiscovery hijack. Akamai 2021 (V); Thunderbird bug 971347 (R): plain-HTTP lookup first; draft-ietf-mailmaint-autoconfig-07 §7 (V): configuration from DNS or HTTP must be confirmed by the user, showing the domain; RFC 8620 §8.3 (V): SRV is poisonable | HTTPS only; no walk-up to parent domains; no credential sent to a discovered host before the user confirms it; a later change of host is a new confirmation | Open | 19, 43, 58 |
| S5 | OAuth in a native program. RFC 8252 §8.12, §7.3; RFC 9700 §2.1, §2.1.1, §4.8 (V); Qt CVE-2024-36048 predictable OAuth nonces (V) | System browser only; PKCE with S256; loopback redirect on an IP literal, port open only during the request; `state` checked; mix-up defence when several authorisation servers | Arch: §6.43 says system browser. Open: the rest | 43 |
| S6 | Redirects carrying credentials. curl CVE-2018-1000007 and CVE-2022-27776 (V); RFC 9110 §15.4 (V); reqwest strips authorisation headers across origins but not credentials in a body or URL (V, source on master, not a pinned tag) | A redirect to another origin never carries a credential; JMAP and DAV redirects accepted only same-origin or to the host the validated session names; never to `http` | Open; the HTTP client is stage 19's choice | 19, 49 |
| S7 | Unbounded or malformed server data. Qt CVE-2026-116337 (HTTP response exhausts memory) and CVE-2026-76151 (V); Mutt 1.10.1, 2018, many IMAP CVEs (V announcement); pre-authentication crashes in Evolution, Balsa, Alpine (V, USENIX 2021 tables); RFC 9051 sets no bound on literals (V); RFC 8620 §8.4 (V) | Every length the server states is capped before allocation; IMAP literals streamed to disk; JSON depth and size bounded; responses that make no sense in the current state ignored (RFC 9051 §11.3, V); DAV XML with no DTD or entity expansion and bounded depth | Arch: P12 "everything is bounded", fuzzing. Open: the numbers, XML | 19, 37, 38, 49 |
| S8 | A server that lies or keeps what it should not. KMail CVE-2021-31855 (V): deleting an attachment uploaded the decrypted message to the server; draft auto-save as a decryption oracle on a hostile IMAP server (Mailto paper, V); KMail CVE-2017-9604 (V): delayed send skipped encryption | Decrypted plaintext never written back to a server; drafts of encrypted replies saved encrypted; every send path passes through one encryption decision | Arch: §6.59 closes on "never reaches a server". Open: drafts and delayed send | 28, 29, 59, 60 |
| S9 | Push channels. RFC 8620 §8.6 to §8.8 (V) | EventSource and IDLE bounded and rate-limited; if a third-party push relay is ever used, payloads encrypted with the client's keys and others dropped | Open | 31, 41 |
| S10 | Server-supplied names used as paths. Mutt 2018 path traversal (R detail); mailbox names | A mailbox, blob or attachment name from a server never becomes part of a file path | Arch: blobs named by the store (§6.16). Open: state it | 16, 26 |

**Another program on the machine**

| # | Class and evidence | What it asks of zganda | Arch / Open | Stage |
| --- | --- | --- | --- | --- |
| L1 | Credential storage. Thunderbird `logins.json` plus `key4.db` readable by copying both files without a primary password (R, snippet); Delta Chat desktop kept passwords and tokens unencrypted in SQLite (Cure53 MER-01-003, V); KMail offers an obfuscated file when no wallet works (bug 441214, V) | Decided: keychain only. Add: no keychain available means the secret is asked for each session and never written; tokens likewise | Decided. Open: the fallback | 18, 43 |
| L2 | Temporary files. Thunderbird CVE-2022-26386 (V): downloads moved to shared `/tmp` | No shared temporary directory; files opened with other programs written to a private directory under unguessable names, removed when done | Arch: user-only permissions decided. Open: where opened attachments go | 16, 26 |
| L3 | Second instance and command line. Mailto paper (V): a PDF reader passed `mailto:?attach=` to the mail client; Dolphin 2026 advisory (V title): D-Bus arguments escaped a sandbox | The second-instance channel accepts the same user only (socket in a private directory, peer credentials checked); every argument and URL parsed as hostile input | Open; §6.17 assesses the mechanism | 17, 61 |
| L4 | Environment and plugin paths. Qt Shared Security Model (V); Qt Windows DLL search from the working directory, 2022 (V, CVE id inconsistent on Qt's page); Qt CVE-2025-14575 (certificates from the working directory, OpenSSL back end only, V) | Already "Not defended" (§17). Add: the working directory is never on any search path; `qt.conf` only beside the executable | Arch: entered. Open: Windows | 13 (build), 35, 62 |
| L5 | Logs and crash dumps. Thunderbird bug 2087304 (V): CRAM-MD5 exchange logged; `kcrash` is in the pin table (V, `kde/pins.toml`), and KCrash hands crashes to DrKonqi (R) | Decided for logs (Diagnostics). Open: whether KCrash is initialised, and that a core dump or crash report can hold message content and must never be sent without the user | 12, 67 |
| L6 | Same-user programs. Apple Mail's data is protected by TCC (CVE-2024-40801 shows the protection exists, V); Flatpak confines a Linux client to its own directory (V) | Decided: not defended. Record the cost: zganda's store has weaker protection than Apple Mail's on macOS until packaged with a sandbox | 67 |

**A compromised dependency**

| # | Class and evidence | What it asks of zganda | Arch / Open | Stage |
| --- | --- | --- | --- | --- |
| D1 | Crate that steals at run or test time. rustdecimal 2022 (checked `GITLAB_CI`, ran a download), faster_log 2025 (scanned log files for keys), V | Developer machines and CI hold the assets (tokens, signing keys later): listed as protected; the advisory check of stage 4 covers RustSec's "malicious" category | Arch: lock files, cargo-deny (§17) | 4, 66 |
| D2 | Package manager install scripts. Shai-Hulud 2025 stole tokens and republished (CISA, V); Bun runs lifecycle scripts only for a built-in list or `trustedDependencies` (V, bun.com/docs/pm/lifecycle) | Keep Bun; consider `trustedDependencies: []` so the built-in list is not trusted | Open | 4 |
| D3 | Mutable action tags. tj-actions CVE-2025-30066 (V) | Already met by `pinact` in the gate | Met | 0 |
| D4 | Tarball differs from repository. xz CVE-2024-3094 (V) | Out of scope for this stage (native libraries' build), noted only | — | — |

### 2.3 Qt and KDE in particular

- Qt states that it does not defend against a tampered process environment, `PATH` or
  `QT_PLUGIN_PATH`, that running untrusted QML is unsupported, that image decoding is
  security-critical and its own responsibility, and that applications should "ship only the
  image plugins for the formats you actually need" (V, `shared-security-model.qdoc`). It also
  says a local actor who influences the application "through data planted in a location the
  application reads" crosses a boundary and is in scope.
- Qt's `Text` documentation warns that any format other than `Text.PlainText` "includes loading
  images remotely over the network", and advises plain text for untrusted content (V). The
  default is `AutoText`, decided by `Qt::mightBeRichText` on the first line (V).
- Qt's CVEs since 2023 that a mail client's shell could reach: image decoders (ICNS, KTX, SVG,
  ICC profiles), `QTextDocument` through `data:` URLs (CVE-2025-5455) and Markdown
  (CVE-2025-3512), `Text` `<img>` sizes, XML and JSON readers, text codecs, and SVG reached
  through Qt Quick `VectorImage`, which allowed QML injection (CVE-2025-14576). All V on the Qt
  list. Qt Network CVEs do not apply: zganda's network is Rust's.
- KDE advisories that apply to a mail client: KMail's HTML and JavaScript (2016), the plain-text
  viewer injection (2016), the browser window from HTML (2018), the TLS loop and SMTP cleartext
  (2021), decrypted upload (2021), delayed send bypassing OpenPGP (2017), messagelib ignoring TLS
  errors (2026), ktnef traversal (2017), Ark extraction (2020, 2025, 2026), KShell quoting
  (2026), Konsole `telnet:` (2025), Plasma notifications (2018), NeoChat (2024). All V.

### 2.4 Comparable clients

| Client | States what it defends | Remote content | Untrusted certificate | Credentials | HTML |
| --- | --- | --- | --- | --- | --- |
| Thunderbird | No threat model found | Blocked by default; per message, sender, site (V) | "Add Security Exception", stored (V) | Own store, optional primary password (V); OAuth tokens there too (V) | Gecko, scripting off when reading (V) |
| KMail | Handbook advice only | HTML itself off by default; external references off, "strongly recommend" (V) | Dialog (R); the Cancel loop bug (V) | KWallet or QtKeychain; obfuscated file fallback (V) | QtWebEngine, JavaScript disabled since 2016 (V) |
| Evolution | None found | Setting with "only from contacts" (V); default R | Reject, accept temporarily, accept permanently (V, `e-trust-prompt.c`) | libsecret (R, forum) | WebKitGTK (R) |
| Apple Mail | Platform guide not read | Protect Mail Activity loads privately through relays at receipt; else Block All (V) | R | Keychain (R) | WebKit (R) |
| Proton Bridge | Threat model: device compromise, man in the middle and server backdoor not defended (V) | Proxy, trackers stripped (V) | Pins Proton's keys, warns (V) | OS keychain for refresh token and Bridge password (V) | Not covered |
| Tuta desktop | Security page, no threat model (V) | Blocked by default (V) | R | R | Electron; 2023 XSS to code execution (V) |
| Delta Chat | Help FAQ; audits listed (V) | HTML behind "Show full message" (V) | Strict by default; account-wide switch turns validation off; no exception list (V) | Unencrypted SQLite on desktop in 2023 (V) | Separate view (V) |
| mutt | Manual's "Secure Use of Mailcap" (V) | Depends on mailcap helper (V) | Accept once or always into `~/.mutt_certificates` (V) | Plaintext in muttrc if set (V) | External helper (V) |

## 3. Reasoning per decision

**Plain text for every mail-derived string (M14, M15).** The strongest alternative is to escape at
the shell edge (`toHtmlEscaped`) and leave `AutoText`. It costs nothing in QML and matches how KDE
code usually defends, but an escaped string shown by a `PlainText` item displays `&lt;`, so the
two cannot both be right, and a forgotten escape is a silent leak. Plain text by property is
local and visible in review; the cost is that `qmllint` cannot check it, so it needs a Qt Quick
Test (a test, which rule 2 allows) and a checklist line. Notifications are the one place escaping
is right, because the server interprets the text.

**Local files are part of "no network" (M14).** The alternative is to accept that rich text can
read local images, since nothing leaves the machine. Against it: decoding an attacker-chosen
local file runs every image plugin on it (M16), and on Windows a `file://host/share` path is an
SMB connection, the vector of CVE-2023-23397 (that `QFile` opens UNC paths is R). Extending the
stage-0 test to a `file:` source costs one case.

**Images decoded outside Qt's plugins (M16).** The alternative is Qt's own decoders, which Qt calls
security-critical and fixes promptly. That is fair; but the record shows a steady flow of decoder
CVEs, and the helper already exists to contain a hostile parser. Cost: pixels cross the process
edge, which stage 24 measures anyway.

**Per-sender remote content only for authenticated senders (M2).** The alternative is Thunderbird's
plain per-sender list, which users know. Its cost is that a spoofed `From` of a trusted sender
loads tracking pixels, and with M4 can matter for encrypted mail. Keying on the server's
`Authentication-Results` depends on the user's server adding one; where it does not, permission
falls back to per message.

**No remote content in a message with a decrypted part (M4).** The alternative is to trust the
sender's permission. EFAIL shows the user cannot tell an exfiltrating message from a normal one.
Cost: a newsletter that is both encrypted and image-heavy is shown without images.

**Skip a message that ended the program (M11).** The alternative is to rely on totality alone. With
abort on panic, a single missed case is a crash at every start; Thunderbird's CVE-2026-147717 is
that case. A marker written before opening a message and cleared after costs one write.

**No keychain means no stored secret (L1).** The alternative, KMail's obfuscated file, keeps the
program usable on a bare window manager without Secret Service. It gives false assurance and
breaks the decided rule "nowhere else". Cost: users on such systems type their password each
session.

## 4. Conflicts, pitfalls, what is unmeasured, the developer's choices, sources

**Against the decisions already made.**

- *Certificates.* Thunderbird, Evolution and mutt offer a stored exception (V), and KMail and
  Apple Mail are recalled to. The research does not argue for an exception: KMail's forced loop,
  Geary's exception that trusted every certificate and Tang et al.'s finding that 19 of 49 clients
  accept bad chains show how exception code fails. The cost of refusal falls on users of
  self-signed home servers, who must install an authority in the system store; on Linux that may
  need administrator rights (R). Delta Chat's account-wide switch is the warning: once users are
  refused, they ask for an off switch.
- *Remote content.* Apple Mail fetches all remote content at receipt through relays, so a pixel
  learns nothing per open (V). zganda's decision (fetch only when asked) is stronger for privacy
  and has no relay to run. No source argues against it.
- *Same-user programs.* Apple Mail's database is protected by TCC; zganda's will not be until it
  ships in a sandbox (L6). Consistent with the decision; recorded as a cost.

**Pitfalls.** The CVE numbers of 2026 on the Qt and Mozilla pages have six digits; they were
read as given. The KMail CVE-2020-15954 is described differently by KDE and by the STARTTLS site;
KDE's advisory is taken. The "Mailto" paper is IEEE CNS 2020, not NDSS. Qt's 2022 Windows DLL
advisory gives two CVE numbers. reqwest's redirect behaviour was read on its master branch, not
on a release.

**Unmeasured.** Whether Qt Quick's rich text follows a `file:` source to a UNC path on Windows;
what Kirigami components default to for `textFormat`; whether KCrash is initialised by anything
zganda calls; what Blitz does with `url()` in CSS when no resource is supplied (stage 24).

**Choices that are the developer's.** Whether per-sender permission needs authentication (M2);
whether images are decoded outside Qt (M16); whether the KCrash path is kept (L5); whether
`trustedDependencies: []` is set (D2); how strict the sender rules of M6 are, since refusing
ambiguous `From` headers will hide some real mail.

**Missing from `references/`.** RFC 6068 (`mailto:`), RFC 9207 (issuer in OAuth responses),
RFC 8030 and RFC 8291 (Web Push), and draft-ietf-mailmaint-autoconfig.

**Sources** (all read 2026-12-10 unless marked R in the text).

- Qt:
  - `references/ref-docs/qt/qtdoc/doc/src/security/{shared-security-model,untrusteddata}.qdoc`
  - `qtdeclarative/src/quick/items/qquicktext.cpp`
  - `qtdeclarative/src/quick/util/qquickpixmapcache.cpp`
  - https://wiki.qt.io/List_of_known_vulnerabilities_in_Qt_products
  - https://www.qt.io/blog/security-advisory-qlockfile-qauthenticator-windows-platform-plugin
- KDE:
  - https://kde.org/info/security/ and its advisories 20161006-1, 20170227-1, 20170615-1,
    20180208-1, 20181128-1, 20210310-1, 20210429-1, 20211118-1, 20211118-2, 20241120-1,
    20250609-1, 20260107-1, 20260427-1, 20261128-1
  - https://claire.sharkgirl.ing/security_trinklets.html
  - `references/ref-docs/kde/knotifications/src/knotification.h`, `notifybypopup.cpp`
  - `references/ref-docs/kde/kio/src/gui/openurljob.h`
  - https://bugs.kde.org/show_bug.cgi?id=441214
  - https://docs.kde.org/stable_kf6/en/kmail/kmail2/configure-security.html
- Mozilla:
  - https://www.mozilla.org/en-US/security/advisories/, pages mfsa2022-12, mfsa2023-28,
    mfsa2025-63, mfsa2026-08, mfsa2026-121, mfsa2026-140
  - https://bugzilla.mozilla.org/show_bug.cgi?id=2087304
  - https://support.mozilla.org/en-US/kb/remote-content-in-messages
  - https://support.mozilla.org/en-US/kb/add-security-exception
- Papers:
  - https://efail.de/
  - https://www.usenix.org/conference/usenixsecurity19/presentation/muller
  - https://arxiv.org/abs/1904.07550
  - https://www.nds.ruhr-uni-bochum.de/media/nds/veroeffentlichungen/2020/08/15/mailto-paper.pdf
  - https://web.archive.org/web/20180102033111/https://www.mailsploit.com/index
  - https://www.usenix.org/conference/usenixsecurity20/presentation/chen-jianjun
  - https://www.usenix.org/sites/default/files/composition-kills.pdf
  - https://petsymposium.org/popets/2018/popets-2018-0006.php
  - https://lutrasecurity.com/en/articles/kobold-letters/
  - https://blog.syss.com/posts/tampering-with-thunderbird-attachements/
  - https://nostarttls.secvuln.info/
  - https://www.ndss-symposium.org/wp-content/uploads/2025-532-paper.pdf
  - https://www.ndss-symposium.org/ndss-paper/automatic-insecurity-exploring-email-auto-configuration-in-the-wild/
  - https://www.akamai.com/blog/security/autodiscovering-the-great-leak
- Standards:
  - `references/ref-standards/rfc/` RFC 3207, 8252, 8601, 8620, 9051, 9110, 9700
  - `references/ref-standards/unicode/tr39-34.html`, `tr9-52.html`
  - https://datatracker.ietf.org/doc/html/draft-ietf-mailmaint-autoconfig
- Vendors:
  - https://www.microsoft.com/en-us/security/blog/2023/03/24/guidance-for-investigating-attacks-using-cve-2023-23397/
  - https://developer.apple.com/documentation/bundleresources/information-property-list/lsfilequarantineenabled
  - https://support.apple.com/guide/mail/protect-email-privacy-mlhlp1205/mac
  - https://pvieito.com/2024/09/cve-2024-40801
  - https://proton.me/blog/protonmail-threat-model
  - https://proton.me/blog/bridge-security-model
  - https://tuta.com/security
  - https://delta.chat/assets/blog/MER-01-report.pdf
  - http://mutt.org/doc/manual/
  - https://curl.se/docs/CVE-2018-1000007.html
  - https://curl.se/docs/CVE-2022-27776.html
  - https://raw.githubusercontent.com/seanmonstar/reqwest/master/src/redirect.rs
- Supply chain:
  - https://blog.rust-lang.org/2022/05/10/malicious-crate-rustdecimal.html
  - https://blog.rust-lang.org/2025/09/24/crates.io-malicious-crates-fasterlog-and-asyncprintln/
  - https://www.cisa.gov/news-events/alerts/2025/09/23/widespread-supply-chain-compromise-impacting-npm-ecosystem
  - https://bun.com/docs/pm/lifecycle
  - https://nvd.nist.gov/vuln/detail/CVE-2024-3094
  - https://nvd.nist.gov/vuln/detail/CVE-2025-30066

Fact-gathering notes, with per-item detail:
`/private/tmp/claude-501/s/037488178697/scratchpad/s4/threats/notes-*.md`.
