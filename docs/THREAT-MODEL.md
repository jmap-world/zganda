# Threat model

What zganda protects, from whom, and the security requirements every stage is held to. A stage
reads this document when it opens, finds the rows that name it, and adds the threats its own
changes bring. When it closes, its rows are marked met, with the test or review that shows it.
The audit at stage 66 walks the tables of [Requirements](#7-requirements).

zganda is a general-purpose mail client. Its bar is that of a careful mainstream desktop client,
not of a client built for a hostile environment. Every requirement names a realistic attacker and
an attack that has happened; a defence that costs more than the harm it prevents is stated as not
taken.

The bar is drawn from three sources:

- OWASP Application Security Verification Standard 5.0.0, Level 2, for the chapters that apply to
  a client that is never a server.
- OWASP Thick Client ASVS 5.0.2, Level 1, with chosen Level 2 rows.
- The security considerations of the protocols' own standards, held under
  `references/ref-standards/`.

Where zganda departs from one of them, [Departures](#9-departures) says so, with the reason.

The evidence for each threat is in the stage 4 research,
[`threats-and-past-vulnerabilities.md`](superpowers/research/stage-04/threats-and-past-vulnerabilities.md)
(rows M, S, L and D), and each requirement's sources in
[`standards-and-requirements.md`](superpowers/research/stage-04/standards-and-requirements.md)
(rows TR, AU, ST, IN, MD, OM, LI, LG, CM and UP). A row here keeps the research's identifier, so
that the research stays its evidence.

Related documents, not repeated here: [`Security_Primitives.md`](Security_Primitives.md) (secret
types, randomness, the cryptography inventory), [`Diagnostics.md`](Diagnostics.md) (what may be
logged), [`REGISTER.md`](REGISTER.md) (gaps of the toolkit) and
[`PLATFORMS.md`](PLATFORMS.md) (what differs by platform).

## 1. What is protected

| Class | What it holds | Protection |
| --- | --- | --- |
| Credentials | Passwords, OAuth tokens, private keys of OpenPGP and S/MIME | The operating system's keychain, and nowhere else at rest. In memory, a type that wipes itself and prints nothing. Sent only over verified TLS, only to the host of the account it belongs to |
| Message content | Bodies, attachments, subjects, the search index, drafts | Files readable by the user's account only. Never logged, never in a recording or fixture. Shown only through the paths of §5.4 |
| Addresses and other metadata | Addresses, display names, mailbox names, dates, flags | As message content |
| Settings | Accounts, server names, preferences | Files readable by the user's account only. No secret among them |

The repository holds assets of its own: the developer's machine and the CI's tokens (and later,
signing keys). A compromised dependency that runs at build or test time reaches them (D1), so the
dependency attacker of §2 is defended against in the gate, not only in the shipped program.

## 2. Who attacks

| Attacker | A concrete attack | How bad |
| --- | --- | --- |
| **A hostile message.** Anything a stranger can send: every subject, name, file name, body, invitation and contact card a third party wrote, whoever carries it | A message loads a remote image that tells the sender the mail was read and from where (M1); a display name with a bidirectional override makes `exe.pdf` look like `fdp.exe` (M7); a crafted MIME tree makes the program crash at every start (M11) | The most common attack, and the cheapest: anyone with the user's address can try it |
| **The network.** Someone on the path, or able to forge an unprotected lookup | Strips STARTTLS so the password goes in clear (S1); poisons an SRV or autoconfig answer so set-up sends the password to their host (S4) | Needs a position on the path (public Wi-Fi, a hostile resolver), but then reaches every account |
| **Another program on the machine, running as another user** | Reads a cached attachment left in a shared temporary directory (L2); sends the running program a forged `mailto:` request (L3) | Needs an account on the same machine |
| **A compromised dependency** | A crate or package that steals tokens when it is built or tested (D1, D2) | Rare, but reaches the developer, the CI and every user |

## 3. Who is trusted

- **The user.** What the user chooses, the program does.
- **The user's own servers** (mail, submission, calendar, contacts, after TLS). They hold the
  user's data and the user chose them. zganda believes what they say. A malformed or oversized
  reply is an error value, as robustness (P11, P12), not as a defence. Content a third party wrote
  stays untrusted, whichever server carries it.
- **The operating system,** its trust store and its keychain.
- **Qt and the KDE libraries,** at the pinned versions, and the two that build them:
  `zganda-platform`, whose build provenance is verified when a variant is fetched, and KDE's Flatpak
  SDK.

## 4. Trust boundaries

**Message to interface.** A string from a message reaches the user only as plain text, isolated
for direction, with links showing their real target. HTML is drawn only by the confined helper.
Guarded by MD-01, MD-02, MD-06 to MD-10, MD-13, MD-14, LI-03, LI-06.

**Message to network.** Nothing a message names is fetched until the user asks, and a fetch
carries no cookie, credential or referrer. Nothing in a message can send mail, open a file or
offer a credential to another host. Guarded by MD-03, MD-04, OM-01 to OM-03, LI-04, AU-17.

**Message to the program's life.** A parser that stops or runs out of memory takes the program
with it. Every parser is total and bounded, fuzzed from the stage that writes it, and no single
message can keep the program from starting. Guarded by IN-01, IN-02, IN-05, IN-15, IN-19.

**Network to program.** Every connection is TLS with the operating system's trust; nothing learned
before TLS is believed; no credential is sent before the certificate is verified. Guarded by
TR-01 to TR-15, AU-01 to AU-03, AU-13.

**Another program to program.** Files are the user's only; secrets are in the keychain; the
second-instance channel accepts the same user only and reads every request as hostile. Guarded by
ST-01, ST-02, ST-06, ST-07, LI-02, LI-07.

**Dependency to program.** Every dependency is locked and approved; the gate refuses one with a
known advisory; no install script runs; no test-support code ships. Guarded by UP-03, UP-04 and
the named threat of Bun's install scripts (§8).

## 5. Decisions

Made by the developer on 2026-12-10. Each is a rule later stages build on.

### 5.1 Transport and certificates

1. **The shipped program never connects without TLS,** and has no setting that would. TLS from the
   first byte is preferred; STARTTLS is accepted only where it must succeed; there is no fallback,
   and no setting lowers the protocol version.
2. **A certificate the operating system does not trust is refused.** No exception dialog, no
   stored exception, no pinning. An organisation's private authority is installed in the
   operating system's trust store, where `rustls-platform-verifier` finds it.
3. **Revocation is the platform's.** macOS and Windows check it; on Linux the verifier does not
   (`rustls-platform-verifier` 0.7.1's README), which is stated under "Not defended" and
   examined again at stage 66.
4. **When discovery leads to a host outside the domain the user typed,** set-up shows the host and
   the user confirms it before any password is sent. The certificate is checked against the
   confirmed name.
5. **A test builds its own transport,** with the test authority and cleartext to loopback, from
   test-support code that `deny.shipped.toml` bars from the shipped graph. The test servers of
   stage 3 have listeners without TLS and an authority the operating system does not trust, which
   is why.
6. **No sign of a secure connection is shown,** only a failure (decided on 2027-01-02). Every
   connection uses TLS, so a sign would say nothing, and nobody would notice its absence.
   [`INTERFACE-PRINCIPLES.md`](INTERFACE-PRINCIPLES.md) gives each failure its place and words.

### 5.2 What rests where

1. **Credentials, tokens and private keys** live in the operating system's keychain, through the
   secrets port, and nowhere else.
2. **The database, bodies, attachments and search index** are plain files, readable by the user's
   account only. Disk encryption is the operating system's.
3. **A secret in memory** is a `secrecy::SecretString` ([`Security_Primitives.md`](Security_Primitives.md),
   rule 1). It leaves the keychain only into memory: never into a file, the clipboard, a command
   line, an environment variable, a URL, a log or an error text.

### 5.3 What may be logged

[`Diagnostics.md`](Diagnostics.md) decides it: no message content, address, subject or
credential; fields are identifiers and closed sets.

### 5.4 What the QML engine and the HTML helper are denied

- **The QML engine** has no network (`ARCHITECTURE.md` §13, shown at stage 0). It opens no link and
  no file by itself. A string the program did not write (a subject, a sender's name, a file name)
  reaches only an item whose text format is plain. Qt's source shows that a local `file:` or
  `qrc:` image in styled text does not pass through the network factory (M14); plain text closes
  that path, and stage 12's test shows it. Attachments the user opens (PDFs, video, images) are
  shown by QML's own components.
- **The HTML helper** has no network and no files (`ARCHITECTURE.md` §14). It receives a document
  and the resources the parent chose, and returns pixels, link positions and text. The parent
  validates everything it returns, because the helper has just read a stranger's message. How it
  is confined on each platform is stage 24's design.

### 5.5 Remote content

Remote content is anything a message, an invitation or a mailed contact card asks the client to
fetch: every URL it names, in any part or header. None of it is fetched until the user asks.

### 5.6 The connections the program makes

LG-08 asks for every outbound connection to be listed. A stage that adds one adds it here.

| Connection | To | Stage |
| --- | --- | --- |
| The account's protocols: JMAP, IMAP, SMTP submission, ManageSieve, CalDAV, CardDAV | The hosts the user set up or confirmed | 19, 37, 40, 45, 49, 54 |
| Discovery lookups | The domain the user typed; a host outside it only after confirmation | 43 |
| OAuth authorisation and token endpoints | The provider bound to the account | 43 |
| Remote content | The URL a message names, only when the user asks | 25 |
| A push relay, if one is ever used | Stage 31 decides | 31 |

There is no telemetry and no update check: updates come through the platform's package channel
(UP-02).

## 6. Not defended

Each is a decision, not a gap.

- **A program running as the same user.** It can read the profile directory and ask the keychain.
  Apple Mail's store is protected by the operating system's privacy controls; zganda's is not,
  until it is packaged with a sandbox (L6).
- **A program able to set zganda's environment or plugin paths.** Qt and the KDE libraries trust
  them; the entry is in [`REGISTER.md`](REGISTER.md), as a gap of the toolkit (L4).
- **The user's own server acting in bad faith, and a breach of it.**
- **A copied profile directory, an unencrypted backup or a synced home folder:** the store is
  plain.
- **A revoked certificate on Linux,** until it expires.
- **A memory dump or crash report** that the user's system keeps after a crash. Where it is kept
  is the platform's.

## 7. Requirements

Columns: **ID**, the research's; **Requirement**; **Attacker**: Message, Network, Other user,
Dependency, or Decision (it records a decision of §5) or Robustness (a bound that also answers a
hostile message); **Source**, abbreviated (A is ASVS 5.0.0, TC is Thick Client ASVS 5.0.2; the
research lists every source); **Stage**, the first stage that must meet it, then the others;
**Shown by**; **Met**, the stage that showed it.

### 7.1 This stage

| ID | Requirement | Attacker | Source | Stage | Shown by | Met |
| --- | --- | --- | --- | --- | --- | --- |
| ST-09 | Data is classified, with the protection each class gets | Decision | A 14.1.1, 14.1.2 | 4 | §1 of this document | 4 |
| UP-05 | `SECURITY.md` states the supported versions and the private reporting channel | Decision | GitHub's documentation | 4 | `SECURITY.md` | 4 |
| UP-06 | Every cryptographic algorithm and library in use is listed in one inventory | Decision | A 11.1.2, 11.2.1 | 4, each stage adding one | [`Security_Primitives.md`](Security_Primitives.md) | 4 |
| LG-08 | Every outbound connection the program can make is listed, including hosts the user supplies, and there is no telemetry | Decision | A 13.1.1, 14.2.3 | 4, each stage adding one | §5.6 of this document | 4 |

### 7.2 Every stage

The rows of the checklist (§10) that bind every stage, and the gate's checks that already meet
some of them.

| ID | Requirement | Attacker | Source | Stage | Shown by | Met |
| --- | --- | --- | --- | --- | --- | --- |
| LG-01 | Nothing private is logged or recorded: no message content, addresses, subjects, credentials or tokens | Other user | Rule 10; A 16.2.5 | Every | Review of new logging against `Diagnostics.md` | |
| LG-02 | Log fields are identifiers and closed sets, so no input can inject into a log | Message | A 16.4.1 | Every | Review of new `tracing` calls | |
| LG-09 | Recorded exchanges and fixtures hold no real credentials, content or addresses | Decision | Rules 6, 10 | Every | The corpus tests of stage 3 (reserved domains only) and review | |
| LG-10 | An error in a security check refuses; it never continues | Network | A 16.5.3; P11 | Every | Review | |
| IN-14 | No regular expression that can backtrack without bound runs on untrusted input | Message | A 1.3.12 | Every | Review: the engine used is linear-time | |
| UP-03 | The gate refuses a crate with a known advisory. No remediation time is promised | Dependency | A 15.1.1, 15.2.1 | Every | `cargo deny` in `just ci`: it failed on two `serde_json` advisories at stage 0 (`ANALYZER-CONFIG.md`) | 0 |
| UP-04 | No test-support code is in the shipped dependency graph | Decision | A 15.2.3 | Every | `deny.shipped.toml` in `just ci` | 0 |
| LI-01 | The program listens on no network socket, except the OAuth loopback listener during one authorisation | Network | TC V6.2.1, V6.2.2 | Every; 43 | `lsof` at the stage's end | |

### 7.3 Domain and store (stages 5 to 9)

| ID | Requirement | Attacker | Source | Stage | Shown by | Met |
| --- | --- | --- | --- | --- | --- | --- |
| IN-01 | Every wire format is parsed once, at the edge, by one parser, into typed values; nothing downstream parses raw bytes again | Message | P4; A 1.5.3, 2.2.1 | 5, every | Review: one parser module per format. Stage 5: the address has one grammar module, `address::grammar`, and one public entry for each path, `EmailAddress::typed` and `EmailAddress::received`; the entities take values already read | |
| IN-02 | Every size, count, depth and duration taken from input is bounded by a named constant with its reason. Stated as robustness; it also answers a hostile message | Robustness | P12; A 5.2.1, 13.1.2; RFC 8620 §2; RFC 9110 §17.5 | 5, every | Tests at the bound and one past it; fuzzing. Stage 5: every bound of `zganda-domain` is a `pub const` with its reason, tested at the bound and one past it. A command names at most `MAX_MESSAGES_PER_COMMAND` (1,048,576) messages, so that "select all" in a mailbox of a million messages fits; the backend splits it into the server's batch size. `DomainName` and `EmailAddress` check `RECEIVED_INPUT_MAX_OCTETS` (1,024) before any other work, so no input is read past it. A name's `received` first cuts the raw input, at a grapheme cluster boundary, to `RECEIVED_NAME_INPUT_FACTOR` (4) times its bound, so the work of normalising is bounded; NFC shortens text by at most 3.5 times, so the cut changes no name. The address grammar has no recursion | |
| IN-09 | Invalid UTF-8 is rejected or replaced at the edge; equality uses NFC; a key under NFKC and case folding may be derived for matching and search, and is never shown, sent or used as the text | Message | RFC 5198 §6; RFC 6532 §3.1 | 5 | Tests: the address reader refuses invalid UTF-8; names are held in NFC and are equal when their NFC text is; NFKC and case folding appear only in `MatchKey`, from which no text type can be made | 5 |
| IN-10 | Domain names are processed by UTS #46 non-transitional rules; an `xn--` label that does not round-trip is rejected | Message | RFC 5891 §5.3; UTS #46 §4 | 5 | Tests against the UTS #46 test file: `DomainName` passes every one of the 6,396 test lines of `IdnaTestV2.txt` of Unicode 18.0.0, in the fast group | 5 |
| IN-15 | Every parser of untrusted input has a fuzz target from the stage that writes it | Message | Rule 22; TC V4.6.6 | 5, every | The target exists and `fuzz.yml` runs it, weekly and on request. Stage 5: `email_address`, `domain_name` and `keyword`; their seeds, corpus and regressions are replayed in the fast group. Stage 7: `stored_json`, the store's decoder of its JSON columns, replayed the same way | |
| MD-08 | Addresses and domains that fail the UTS #39 e-mail profile or mix scripts are flagged, and shown in a form that reveals the difference | Message | UTS #39 §3.3, §5; Unicode TR36 | 5 (rules), 20, 23 | Tests with known confusables. Stage 5, the rules: `Skeleton` and `SpoofWarning`, tested with known confusables, mixed scripts, mixed number systems, bidirectional controls and runs of nonspacing marks | 5 (rules) |
| ST-02 | Every file and directory the program creates is readable by the user's account only, from the moment it is created | Other user | Decision | 7, 16, 26 | Tests of modes after creation; review of each call that creates a file. Stage 7, the database: the store creates its directory with mode 0700 and the empty `zganda.sqlite3` with mode 0600, exclusively, before SQLite opens it without its create flag, and SQLite gives the `-wal` and `-shm` files the database's mode. The test `open::tests::a_new_directory_is_created_private` reads each mode back on macOS and Linux; with the file's mode planted as 0644 it fails (`ANALYZER-CONFIG.md`, verification log). Modes are set at creation and never corrected, so a user who loosens them has chosen to. On Windows it is not met until stage 62: the store sets no access list, so its privacy rests on its place under the user's profile, whose inherited list admits the user, the system and administrators ([`PLATFORMS.md`](PLATFORMS.md)) | 7 (the database, on Unix) |
| ST-05 | SQL is built only with bound parameters | Message | A 1.2.4 | 7 | The compiler. Only the store's `db` module reaches the connection, through a private field, and its methods take a `Statement`, a closed `enum` whose SQL comes from a `const fn`, which can neither format text nor read a value made at run time; every value is bound. SQL built with `format!` and passed to the connection, and a `format!` arm in `Statement::sql`, were planted and each failed to compile (`ANALYZER-CONFIG.md`, verification log) | 7 |

### 7.4 Interface and shell (stages 10 to 13)

| ID | Requirement | Attacker | Source | Stage | Shown by | Met |
| --- | --- | --- | --- | --- | --- | --- |
| LI-06 | The QML engine has no network, opens no link or file by itself, and reaches files only through the core | Message | Decision (§5.4) | 10, 11, every | Stage 0's test that a remote URL in QML fails; configuration review. Stage 10: the test, `the_engine_has_no_network`, creates an image item, a rich text with an image and the window's `MessageDelegate` with an image in its subject, each naming a remote image, and no request leaves; no file of `crates/shell/qml/` names an address, opens a link or names a file. Stage 12: QML asks for the log folder by a method without a path, and Rust opens the one folder it knows; `a_start_that_failed_gives_its_code_and_opens_the_log_folder`. Design: `INTERFACE-PRINCIPLES.md`, "Components", the file dialog | 10 (the message row; the QML of stage 10); 11 (design); 12 (the log folder) |
| LG-07 | Debug facilities (the QML debugger, a console subscriber) are absent from release builds | Other user | A 13.4.2 | 10 | Review of the build configuration. On macOS Qt itself is built without the debugger (`QT_FEATURE_qml_debug` is -1 in both variants), and a release `zganda` started with `-qmljsdebugger=port:3768` opened no port (`lsof`). On Linux the SDK's Qt has the debugger and refuses it, as nothing enables it: inside the SDK a release `zganda` answered the same argument with "Debugging has not been enabled" and opened no port (both runs in `ANALYZER-CONFIG.md`, verification log). No file of `crates/`, `build-support/` or the `justfile` defines `QT_QML_DEBUG` or `qml_debug`, Qt Quick Test, which enables the debugger, is linked into the test program alone, and no console subscriber is in the lock | 10 |
| MD-09 | Every string from a message is shown with bidirectional isolation, so it cannot reorder the text around it | Message | UAX #9; UTS #39 §3.3; rule 21 | 11, 20 | Tests with RLO and isolates. Design: `INTERFACE-PRINCIPLES.md`, principle P-21 and "Strings we did not write", checklist L2 | 11 (design) |
| MD-10 | A string the program did not write is shown only by an item whose text format is plain. This covers search snippets and server-supplied HTML fragments (formerly MD-19, stage 33) | Message | A 3.2.2; rule 22; M14 | 11, 12, every | Stage 12's Qt Quick Test feeding markup, including a local `file:` image, to every delegate and view. Design: `INTERFACE-PRINCIPLES.md`, principle P-21 and "Components", checklist C3 | 11 (design) |
| TR-19 | A TLS failure is shown as a typed code, with the certificate chain viewable | Network | RFC 9525 §6.6; A 16.3.4 | 11 (design), 19 | Interface review. Design: `INTERFACE-PRINCIPLES.md`, "Security and privacy states", checklist S1 and S4 | 11 (design) |
| LG-05 | Errors shown to the user carry codes and words, never internal detail | Message | A 16.5.1; rule 9 | 11, 12 | Interface review. Stage 12: a start-up failure shows its words and its code's name alone, `test_each_start_failure_shows_words_code_and_actions`; its detail goes to the log. Design: `INTERFACE-PRINCIPLES.md`, "Security and privacy states", checklist S3 | 11 (design); 12 (start-up) |
| LG-06 | Sharing a log shows the user exactly what will leave, and nothing leaves without the user's action | Decision | Rule 10; A 14.2.3 | 12 | Interface test | |

### 7.5 Engine, command line and accounts (stages 14 to 18)

| ID | Requirement | Attacker | Source | Stage | Shown by | Met |
| --- | --- | --- | --- | --- | --- | --- |
| ST-01 | Credentials, tokens and private keys exist at rest only in the operating system's keychain, through the secrets port | Other user | Decision; TC V3.3.1; RFC 6749 §10.3 | 14, 18 | Search of the data directory after a live run; review | |
| ST-04 | A secret in memory is held in a type that wipes it on drop and prints nothing, and is not copied into other buffers | Other user | `Security_Primitives.md`; TC V3.4.1 | 14 | Review; tests of `Debug` | |
| UP-07 | Every unguessable value (OAuth `state`, PKCE verifier, nonce, temporary name) comes from the operating system's randomness | Network | A 11.5.1; RFC 7636 §7.1 | 14, 43 | Review | |
| IN-17 | URI templates from the server are expanded with every variable percent-encoded, so a name cannot add a path, query or fragment | Message | RFC 6570; RFC 8620 §2 | 16, 19 | Tests with `/`, `?`, `#` and `..` in names | |
| ST-06 | File names on disk come from internal identifiers, never from a message or a server's object id | Message | A 5.3.2; RFC 2183 §5 | 16, 26 | Review; fuzzing with hostile names | |
| ST-07 | Temporary files go to a private directory, are created exclusively, and are removed when done and at the next start | Other user | TC V3.5 | 16, 26 | Test after a simulated crash | |
| LI-02 | The second-instance channel accepts only the same user, and reads every request as untrusted input | Other user | TC V4.1.7, V6.4.1 | 17 | Test from another user; fuzzing | |
| LI-04 | A `mailto:` URL or command-line request opens a draft and never sends; an attachment it names needs the user's confirmation; only RFC 6068's fields are honoured | Message, other user | RFC 6068; TC V4.5.3; M13 | 17, 61 | Tests, including `attach=` | |
| LI-05 | Command-line output of message data strips terminal control sequences | Message | RFC 5322 §5 | 17 | Tests with escape sequences | |
| LI-07 | No secret is passed in a command line or an environment variable another process can read | Other user | TC V3.4 | 17 | Review | |
| ST-13 | A secret leaves the keychain only into memory: never into the clipboard, a file or a command line | Other user | TC V3.4.3 | 17, 18 | Review | |
| AU-01 | No credential is sent, and no trial login is made, before TLS is up and the certificate verified | Network | RFC 8314 §5.1; RFC 4954 §9; RFC 4616 §5 | 18, 19, 37, 40, 45 | State-machine tests; recordings show no authentication before the handshake | |
| AU-12 | Tokens and passwords never appear in URLs, logs, error text or crash reports | Other user | RFC 6750 §5.3; RFC 6749 §10.3; rule 10 | 18, every | Review; tests that `Debug` of every secret type prints a placeholder | |
| AU-14 | A password is used exactly as typed (no trimming or case folding beyond the mechanism's own rule); pasting and password managers work | Decision | A 6.2.7, 6.2.8; RFC 8264 §12.6 | 18 | Unit test; manual test of pasting | |
| AU-17 | Nothing a message says makes the program offer an account's credential to another host | Message | RFC 9110 §15.4 | 18 | Review of the secrets port's lookup key | |
| ST-08 | Removing an account deletes its data, its keychain entries and its cached files, and revokes its tokens where the server supports it | Other user | A 14.2.7, 14.3.1; RFC 7009 §2 | 18 | Test: the directory and the keychain are empty after removal | |

### 7.6 JMAP, reading and writing (stages 19 to 35)

| ID | Requirement | Attacker | Source | Stage | Shown by | Met |
| --- | --- | --- | --- | --- | --- | --- |
| TR-01 | Every connection the shipped program opens uses TLS, with no setting that turns it off: the account's protocols, discovery, OAuth endpoints, remote content and push | Network | Decision; RFC 8314 §5.2; RFC 9325 §3.2; A 12.2.1, 12.3.1 | 19, each stage that connects | Test that a cleartext URL or port is refused before a byte is sent; review of each connector | |
| TR-02 | TLS 1.2 is the floor and 1.3 is preferred; no setting changes the version | Network | RFC 9325 §3.1.1; RFC 8996; A 12.1.1 | 19 | Review of the `rustls` configuration | |
| TR-03 | Only AEAD, forward-secret cipher suites are offered; no TLS compression; no 0-RTT data | Network | RFC 9325 §3.3, §4; A 12.1.2 | 19 | Review; a recorded handshake shows the suites offered | |
| TR-04 | A certificate the operating system does not trust is refused, with no exception dialog, no stored exception and no pinning | Network | Decision; RFC 8314 §5.2 to §5.4 | 19, 37, 40, 45, 49 | Test with the untrusted test authority: refused, no prompt; review finds no override | |
| TR-05 | A certificate is checked against the host the user typed or confirmed, never one learned from SRV, CNAME, MX or a redirect unless the user confirmed it | Network | RFC 9525 §6.1.1; RFC 8314 §5.1; RFC 6764 §8 | 19, 43, 49 | Unit tests of the reference identity; a live test with an SRV target in another domain | |
| TR-06 | Names are matched against DNS-ID subject alternative names only, never the subject CN; a wildcard matches only a whole left-most label | Network | RFC 9525 §2, §6.3 | 19 | One test with a certificate naming the host only in its CN | |
| TR-07 | SNI is sent on every connection to a host name | Network | RFC 9325 §3.7 | 19 | A recorded handshake | |
| TR-14 | What each platform's verifier does with a revoked certificate is recorded: from a test where one can be made, from the verifier's documentation otherwise. Linux does not check (§6) | Network | RFC 9325 §7.5; TC V5.6.2 | 19 | The record in `PLATFORMS.md` | |
| TR-15 | A redirect is never followed from `https` to `http`, and the number followed is bounded | Network | RFC 9110 §15.4; A 15.3.2 | 19, 43, 49 | Tests with a redirect chain and a downgrade | |
| TR-18 | Each connection's limits (header size, frame size, stream count, idle time) are bounded | Robustness | RFC 9113 §10.5; RFC 9110 §17.5; RFC 6455 §10.4 | 19, 37, 40 | Tests with oversized frames and slow servers | |
| TR-23 | A change to the trust store on Linux takes effect only after a restart, and the documentation says so | Decision | `rustls-platform-verifier` 0.7.1 README | 19 | `PLATFORMS.md` and the user documentation | |
| AU-15 | Basic authentication is used only inside verified TLS; OAuth or an app password is preferred where offered | Network | RFC 8620 §8.2; RFC 7617 §4 | 19, 49 | Review | |
| IN-03 | JSON is parsed as I-JSON: duplicate names, lone surrogates and integers beyond 2^53-1 are rejected, and depth is bounded | Robustness | RFC 7493 §2; RFC 8620 §1.3 | 19 | Parser tests | |
| IN-08 | Every decompression (HTTP content coding, IMAP COMPRESS, archives, images) has a ratio and size limit | Message | A 5.2.3; RFC 9110 §17.6 | 19, 26, 37 | Tests with decompression bombs | |
| LG-04 | TLS and authentication failures are logged with a code | Network | A 16.3.4; RFC 9110 §4.3.4 | 19 | Test | |
| MD-07 | The sender's address is always visible, a Reply-To that differs from From is marked, and a duplicate From or Sender is flagged | Message | RFC 5322 §3.6.2; RFC 6376 §8.15; M6 | 20, 23 | Interface tests | |
| IN-05 | MIME nesting depth and part counts are bounded; an unknown type, encoding or disposition makes the part an opaque attachment | Message | RFC 2046 §5.1.2; RFC 2049 §2 | 21 | Fuzzing; tests with deep nesting | |
| IN-06 | Encoded words are decoded only where RFC 2047 permits, never in an address or parameter; RFC 2231 continuations are bounded; a malformed word does not stop display | Message | RFC 2047 §5, §6.3; RFC 2231; M6 | 21 | Parser tests | |
| IN-07 | The declared charset is used; there is no charset guessing | Message | RFC 6657 §5 | 21, 23 | Tests | |
| IN-16 | Delivery and disposition reports drive no automatic action unless matched to a message this account sent | Message | RFC 3464; RFC 8098 §6.1 | 21, 61 | Tests with forged reports | |
| IN-19 | No single message can keep the program from starting. The means are the owning stages' | Message | M11 | 21, 23 | A test with a message that once ended the program | |
| OM-06 | Outgoing headers carry no local host name, user name or fine-grained version; the IMAP ID command sends nothing identifying and can be turned off | Decision | RFC 5322 §3.6.4; RFC 2971 §7 | 22, 37 | A recorded message and exchange | |
| MD-05 | Each MIME part is rendered alone; parts are never joined into one document | Message | RFC 8621 §9.3; RFC 9580 §13.7 (EFAIL, M4) | 23, 25 | Test with a split HTML message | |
| MD-06 | A link shows its real target before it is followed; only `http`, `https` and `mailto` are followed by default; userinfo in an `http(s)` URL is flagged; `file:` is never offered | Message | RFC 3986 §7.2, §7.6; A 1.2.2; M8 | 23, 25 | Tests with hostile links | |
| MD-12 | Authentication-Results is ignored unless its authserv-id is the account's own provider; it is never shown as trust, and never read inside an attachment | Message | RFC 8601 §1.2, §7.1; RFC 7489 | 23 | Tests with forged headers | |
| MD-01 | No script interpreter ever meets message content: not in the helper, not in QML, nowhere | Message | Decision; A 1.3.2; RFC 8621 §9.2 | 21, 24, 25 | Dependency review; test messages with script | |
| MD-02 | HTML is cleaned by an allow-list sanitiser and drawn only in the confined helper, which has no network and no files | Message | RFC 8621 §9.2; A 1.3.1; TC V2.4.2 | 24, 25 | Stage 24's confinement tests; the sanitiser's corpus | |
| LI-03 | Everything the helper returns is validated by the parent; it cannot ask the parent to open a URL or file | Message | TC V2.4.2; A 15.2.5 | 24 | Fuzzing the parent's side of the channel | |
| MD-03 | Remote content, meaning every URL a message names in any part or header (`Content-Location` included), is fetched by the parent only when the user asks, without cookies, credentials or referrer, and never through a redirect to `http` | Message | Decision; RFC 8621 §9.2; RFC 2557; A 14.2.3; M1, M12 | 25, 26, 49, 55, 59 | A recorded fetch carries no header beyond the minimum; a corpus of every URL-bearing field | |
| MD-04 | `cid:` resolves only within the same message; `mid:`, `message/external-body` and `message/partial` are never resolved or reassembled | Message | RFC 2392; RFC 2046 §5.2.2, §5.2.3 | 25 | Tests | |
| MD-15 | Image decoding bounds pixel dimensions and memory, wherever the image is decoded | Message | A 5.2.6 | 24, 25, 26 | Test with a pixel flood | |
| MD-13 | An attachment is never opened or run automatically; opening one asks first, refuses executables and warns for types the platform would run | Message | RFC 2183 §5; TC V4.5.3; M10 | 26 | Interface test | |
| MD-14 | A saved attachment's name is the last path component, stripped of controls, bidirectional controls and reserved device names, and never overwrites an existing file | Message | RFC 2183 §2.3; A 5.4.2; TC V4.1.5; M9 | 26 | Fuzzing with hostile names; tests on each platform | |
| OM-02 | One-click unsubscribe needs the user's consent, posts only to `https` with no cookies, credentials or redirect, and is offered only when DKIM covers the headers or the provider vouches for it | Message | RFC 8058 §3.1, §4 | 27 | A recorded POST; tests | |
| OM-03 | A `mailto:` unsubscribe or list action opens a draft the user reviews | Message | RFC 2369 §5 | 27 | Interface test | |
| OM-01 | A read receipt is never sent without the user's action; when sent, it follows RFC 8098 §2.1 and is sent once per message | Message | RFC 8098 §2.1, §6.2 | 28, 29 | Tests of each refusal | |
| OM-04 | Bcc recipients are never revealed to other recipients | Decision | RFC 5322 §3.6.3; RFC 5321 §7.2 | 29, 40 | A recorded submission | |
| OM-05 | A send is retried automatically only when the program can tell the first attempt failed | Decision | P9; RFC 8620 §5.3 | 29, 40 | Tests with a lost response | |
| MD-18 | Notifications show the least content by default | Other user | A 14.2.6 | 32 | Interface review | |
| MD-20 | Text from a message is escaped before it reaches a notification, and no image from mail is put in one | Message | M15 (`KNotification::setText` takes markup) | 32 | Test with markup in a subject and a sender's name | |

### 7.7 IMAP, SMTP and accounts complete (stages 36 to 46)

| ID | Requirement | Attacker | Source | Stage | Shown by | Met |
| --- | --- | --- | --- | --- | --- | --- |
| TR-08 | TLS from the first byte is used wherever the service offers it | Network | RFC 8314 §3; RFC 9325 §3.2 | 37, 40 | Set-up tests choose 993 and 465 when both are offered | |
| TR-09 | Where only STARTTLS exists, nothing but the greeting, capability discovery and STARTTLS is sent before TLS, and its absence or failure ends the connection | Network | RFC 8314 §5.2; RFC 5804 §2.2; S1 | 37, 40, 45 | State-machine tests: no STARTTLS capability, and STARTTLS refused, both end it | |
| TR-10 | After STARTTLS, every byte received before the handshake and every capability learned before it are discarded, and capabilities are asked again | Network | RFC 9051 §6.2.1; RFC 3207 §4.2; S1 | 37, 40, 45 | A test that pipelines a response after the STARTTLS reply | |
| TR-11 | Before TLS, only capability and status responses are acted on, and ALERT text is ignored | Network | RFC 9051 §11.3, §7.1 | 37 | Parser tests with injected untagged responses | |
| TR-12 | A PREAUTH greeting on a connection that is not yet TLS closes it | Network | RFC 9051 §7.1.4 | 37 | Test against a fake server | |
| TR-13 | Trying ports 993 and 143 at once never lets the cleartext one win | Network | RFC 9051 §11.2 | 37 | Review: only 143 with STARTTLS is ever a candidate | |
| AU-02 | The mechanism list is read again after TLS, the strongest supported mechanism is chosen, and a weaker one is never chosen silently. A server signal never weakens the mechanism, since before TLS the network can forge it | Network | RFC 4422 §6.1.2; RFC 9051 §6.2.1; S2 | 37, 40, 45 | Test with a server that offers fewer mechanisms after TLS | |
| AU-03 | LOGIN is not sent when LOGINDISABLED is advertised, and PLAIN is not used when the certificate or name failed | Network | RFC 9051 §6.2.3; RFC 4954 §14 | 37, 40, 45 | Unit tests | |
| AU-05 | SCRAM verifies the server's signature, bounds the iteration count, and never claims channel binding it does not do | Network | RFC 5802 §5.1, §9; RFC 7677 §4; RFC 9266 | 37, 40 | Unit tests against vectors; test with a huge iteration count | |
| IN-18 | A value the user or a message supplies reaches an IMAP, SMTP, Sieve or shell command only through the protocol's own quoting or literal form | Message | A 1.2.5, 1.3.11; RFC 9051 §4.3 | 37, 40, 45 | Fuzzing the command encoder; review | |
| AU-06 | OAuth uses the system browser, PKCE with S256 only, a `state` value checked on return, and an exact redirect URI | Network | RFC 8252 §6, §8.12; RFC 7636 §4.2; RFC 9700 §2.1.1 | 43 | Flow tests; review finds no embedded browser and no `plain` method | |
| AU-07 | The loopback redirect listens on a loopback IP literal, on an ephemeral port, only during one authorisation, and accepts one request | Other user | RFC 8252 §7.3, §8.3; TC V6.2.2 | 43 | Test: no socket before or after the flow | |
| AU-08 | Stage 43 follows RFC 8252 and RFC 9700, and says in its SPEC how each of their requirements is met, mix-up defence (RFC 9207) and binding a token to the hosts of its issuer (formerly AU-09) among them | Network | RFC 8252; RFC 9700; RFC 9207; RFC 8414 §3.3 | 43 | Stage 43's SPEC and its tests | |
| AU-10 | No password grant; an embedded client secret is not treated as a secret; scopes are the least that work | Network | RFC 9700 §2.4; RFC 8252 §8.5 | 43 | Review | |
| AU-11 | Refresh-token rotation is handled, and removing an account revokes its tokens where the server supports it | Other user | RFC 9700 §2.2.2; RFC 7009 §2 | 43 | Test with rotating refresh tokens | |
| AU-13 | When discovery leads to a host outside the domain the user typed, set-up shows the host and the user confirms it before any credential is sent | Network | Decision; RFC 8620 §8.3; RFC 6186 §6; S4 | 43 | Interface test of set-up | |
| OM-08 | Client rules never auto-reply to automatic mail, lists or a null return path, and at most once per sender per period | Message | RFC 3834 §2, §5 | 46 | Tests | |

### 7.8 Contacts and calendar (stages 47 to 58)

| ID | Requirement | Attacker | Source | Stage | Shown by | Met |
| --- | --- | --- | --- | --- | --- | --- |
| MD-17 | New shares, invitations and organiser claims are shown as untrusted, plainly, and nothing is subscribed to automatically | Message | RFC 9670 §6; RFC 5546 §6; RFC 6047 §3 | 47, 54, 55 | Tests | |
| IN-13 | XML is parsed with no external entities, no DTD fetch, and bounded size and depth | Robustness | A 1.5.1; RFC 4918 §20.6 | 49 | Review of the parser's configuration; a billion-laughs test | |
| IN-12 | Recurrence expansion is bounded, alarms in third-party data are dropped, and PROCEDURE alarms are ignored | Message | RFC 8984 §7.1; RFC 9074 §9; RFC 5545 | 51, 55, 56 | Tests with hostile recurrences | |
| CM-10 | An S/MIME-signed invitation's signer is matched to the organiser, and a sender who stops signing is flagged | Message | RFC 6047 §3 | 55, 60 | Tests | |

### 7.9 Encryption (stages 59 and 60)

These rows are input to stages 59 and 60, which read the standards again when they open.

| ID | Requirement | Attacker | Source | Stage | Shown by | Met |
| --- | --- | --- | --- | --- | --- | --- |
| CM-01 | No decrypted data is shown or acted on before its integrity check passes | Message | RFC 9580 §13.7; RFC 8551 §6; M4 | 59, 60 | An EFAIL test corpus | |
| CM-02 | Each signed or encrypted part is a separate origin, and a message with mixed protection is shown as such | Message | RFC 8551 §6; RFC 9788 §4; M5 | 59, 60 | Tests with partly signed messages | |
| CM-03 | Recent signatures made with MD5 or SHA-1 are not accepted; weak keys give a warning | Message | RFC 9580 §9.5 | 59, 60 | Tests | |
| CM-04 | A signature is shown as valid for an address only if the certificate binds that address and it matches From | Message | RFC 8550 §3; RFC 8398 | 60 | Tests | |
| CM-05 | S/MIME certificates are checked for revocation and for the e-mail protection key usage, with a policy for network fetches a message can trigger | Message | RFC 8550 §4.1, §6 | 60 | Tests; the policy recorded | |
| CM-06 | A server's claim that a signature verified is never shown as verification; the client verifies locally | Decision | RFC 9219 §6 | 60 | Tests | |
| CM-07 | Header protection follows RFC 9788: replies use the protected values, and confidentiality is never shown as higher than it is | Message | RFC 9788 §4, §10.2 | 59, 60 | Tests | |
| CM-08 | Decompression and certificate processing inside a message are bounded | Message | RFC 9580 §13; RFC 5652 §14 | 59, 60 | Fuzzing | |
| CM-09 | The interface does not rely on users comparing fingerprints by eye | Message | RFC 9580 §13.6 | 59 | Interface review | |
| OM-07 | A message the user chose to encrypt or sign is never sent without it, drafts sent later and replies included | Decision | RFC 9788 §4; S8 | 59, 60 | Tests | |

### 7.10 Platform and release (stages 61 to 67)

| ID | Requirement | Attacker | Source | Stage | Shown by | Met |
| --- | --- | --- | --- | --- | --- | --- |
| UP-01 | Releases are signed and published with checksums, and how to verify them is documented | Dependency | TC V2.3 | 67 | Release review | |
| UP-02 | The program does not download or install code itself; updates come through the platform's package channel or a signed installer | Network | TC V2.3.4 | 67 | Review | |

## 8. Threats named, left to their stage

None of these is a requirement. The owning stage's SPEC answers it, as the umbrella's §8 asks of
every SPEC, and moves the answer into §7 or §6.

| Threat or question | Evidence | Stage |
| --- | --- | --- |
| An image from a message is decoded by a C++ plugin with a record of decoder flaws | M16 | 24 to 26 |
| A per-sender permission for remote content is keyed on a sender name the message chose | M2 | 25 |
| A reply or forward quotes text the user was never shown | M3 | 28, 30 |
| Decrypted text of encrypted mail enters the plain store or index | ST-11 | 59 |
| A client fault writes decrypted text back to the server, or sends without the protection the user chose | S8; OM-07 is its requirement | 59, 60 |
| No keychain is available; the headless case is stage 17's question to the developer | L1 | 17, 18 |
| Whether memory holding a secret is locked against swapping | Thick Client ASVS V3.4.2 | 18 |
| KDE's crash handler hands a crash to another program | L5 | 12 |
| A push relay run by a third party sees or forges what is pushed | S9; RFC 8030, RFC 8291, RFC 8188 | 31 |
| Bun runs install scripts for a built-in list of packages | D2 | Met at stage 0: `package.json` sets `trustedDependencies: []`, which Bun 1.4.5's documentation says trusts no package, the built-in list included; `bun.lock` records the empty list, and `bun pm untrusted` finds no package with a script |

**Where each threat of the research lands.** M1, M4 to M10 and M12 to M15 are requirements: MD-03
(M1, M12), CM-01 and MD-05 (M4), CM-02 (M5), MD-07 and IN-06 (M6), MD-08 and MD-09 (M7), MD-06
(M8), MD-14 and ST-06 (M9), MD-13 (M10), LI-04 (M13), MD-10 (M14), MD-20 (M15). M11 is IN-02,
IN-05, IN-15 and IN-19. S1 and S3 are TR-04 and TR-09 to TR-13; S2 is AU-02 and AU-03; S4 is
AU-13 and TR-05; S5 is AU-06, AU-07 and AU-08; S6 is TR-15 (the rest of S6 assumes a server in bad
faith); S7 is IN-02 and TR-18; S10 and L2 are ST-06 and ST-07; L3 is LI-02 and LI-04. L4 and L6 are
in §6. D1 is §1 and UP-03; D3 is met at stage 0 by `pinact`; D4 belongs to the build of the native
libraries. The rest are in the table above.

## 9. Departures

From the standards of the bar, so that a reviewer using one of them does not read these as gaps.

| Standard | Asks | zganda | Reason |
| --- | --- | --- | --- |
| Thick Client ASVS V3.2.5, V3.3.2 | Encryption of the database at rest | The store is plain | Disk encryption is the operating system's, and a program running as the same user is not defended against in any case |
| Thick Client ASVS V5.6.3, V2.3.4 | Pinning to known back ends | None | zganda has no back end of its own; the servers are the user's |
| Thick Client ASVS V3.4.4 | Crash dumps without sensitive data | Left to the platform | A decision (§6) |
| Thick Client ASVS V5.6.2; RFC 9325 §7.5; RFC 6750 §5.2 | Revocation checks | The platform's; none on Linux | A decision (§5.1); examined again at stage 66 |
| ASVS 16.5.4 | A last-resort handler that keeps the program running | The program stops | P11: a violated invariant is a bug |
| RFC 8314 §5.2; RFC 9525 §6.6 | Permit a warned opt-out, or proceeding with the path shown | Neither | Stricter than required, by decision (§5.1) |

## 10. The end-of-stage checklist

Six questions an agent asks of a stage's changes before it closes. What one stage owns (a
listening socket at 43, a fetch at 25) is in that stage's own rows, not here.

1. **Connect.** Does anything new open a connection? Then it is TLS with the operating system's
   trust, no path turns either off, no credential is sent before the certificate is verified, and
   §5.6 lists it (TR-01, TR-04, TR-09, TR-10, AU-01, LG-08).
2. **Secret.** Does anything new hold or store a secret? It is a `SecretString`, it rests only in
   the keychain, and it reaches no URL, log, error text, clipboard or command line (ST-01, ST-04,
   ST-13, AU-12).
3. **File.** Does anything new create a file? It is readable by the user only, and its name does
   not come from a message (ST-02, ST-06).
4. **Parse.** Does anything new parse input? Once, at the edge, with named bounds and a fuzz
   target (IN-01, IN-02, IN-15).
5. **Show.** Does anything new show text the program did not write? As plain text, with
   bidirectional isolation; a link shows its real target (MD-10, MD-09, MD-06).
6. **Log.** Does anything new log or record? No private value; fields are identifiers and closed
   sets; recordings hold nothing real (LG-01, LG-02, LG-09).

## 11. How a stage adds to this document

- Its SPEC lists the threats its changes add (the umbrella's §8), answers each row of §8 here
  that names it, and proposes new rows for §7.
- When it closes, each of its rows in §7 gets the stage number in **Met**, and **Shown by** names
  the test or review that shows it. A row it cannot meet goes to the developer, not into §6 by
  itself.
- A new outbound connection goes into §5.6; a new decision into §5, with its date.
