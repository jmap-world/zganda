# Stage 4: Security baseline

**Status:** approved by the developer on 2026-12-10. Names of files and headings are
provisional.

This document designs stage 4 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.4 there). The stage sets the security bar before anything is built that must meet it. It
writes documents only: a threat model, the requirements later stages are held to, the decisions
they depend on, how a vulnerability is reported, and the checklist applied at each stage's end.
It adds no code and no gate.

Three documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§13 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 22" below is rule 22 of its §4.
- [`docs/Security_Primitives.md`](../../Security_Primitives.md) and
  [`docs/Diagnostics.md`](../../Diagnostics.md), which already fix the cryptography, the secret
  types and what may be logged.

The research is in [`docs/superpowers/research/stage-04/`](../research/stage-04/): two reports.
[`threats-and-past-vulnerabilities.md`](../research/stage-04/threats-and-past-vulnerabilities.md)
catalogues 36 threat classes with their evidence (rows M1 to M16, S1 to S10, L1 to L6, D1 to D4).
[`standards-and-requirements.md`](../research/stage-04/standards-and-requirements.md) lists 133
candidate requirements with their sources (rows TR, AU, ST, IN, MD, OM, LI, LG, CM, UP). Row
identifiers below are theirs. Both reports were written before the developer's decisions of §3
on the server and on calibration, so §5.4 says which requirement rows are taken and §5.5 what
becomes of each threat row.

## 1. Intent

Rule 22 says security is designed in. The stages that must meet a security requirement are far
apart: the store at 7, accounts at 18, the first connection at 19, HTML mail at 24, discovery at
43, OpenPGP at 59. If each worked out its own threats, they would not agree, and the audit at
stage 66 would have nothing to walk.

Stage 4 writes the model once, as one document, so that each later stage opens it, reads the rows
that name it, and adds its own. The umbrella puts this stage before the domain because what is
trusted decides how strictly input is read and what may be stored.

zganda is a general-purpose mail client. The bar is that of a careful mainstream desktop client,
not of a client built for a hostile environment: every requirement names a realistic attacker
and an attack that has happened, and a defence that costs more than the harm it prevents is
stated as not taken.

## 2. Goals, non-goals and anti-goals

### Goals

- One document, `docs/THREAT-MODEL.md`, that the developer approves, holding the model, the
  decisions, the requirements and the checklist.
- Every requirement names the stage that meets it and how it is shown.
- Every departure from a standard the bar is drawn from is written down with its reason.
- A later stage can find what binds it in one read, and the stage 66 audit can walk one table.

### Non-goals

- Any mitigation. No code, no test, no lint, no gate.
- Hardened builds and their check, the software bill of materials, and vulnerability checks on
  the Qt and KDE pins. A separate project, `zganda-platform`, builds the native libraries and
  owns the first two; §7 records where the three now wait.
- Choosing the libraries later stages need (an HTML sanitiser, an image decoder, an OpenPGP
  library). Each is its stage's to propose.
- The design of anything a later stage owns. Where a threat's answer is a mechanism, this stage
  names the threat and the owning stage designs the answer (§5.5).

### Anti-goals

- A threat model that defends against the user's own server, or that reads like one for a
  defence department. It would be ignored.
- A requirement with no realistic attacker behind it.
- A requirement that names no stage.
- A weaker setting the user can reach where the decision is that none exists.

## 3. Decisions

All made by the developer on 2026-12-10, unless marked.

| Topic | Decision |
| --- | --- |
| Scope | Documents only. Hardened builds, the bill of materials and the Qt and KDE vulnerability checks leave the stage (§7) |
| The bar | OWASP ASVS 5.0.0 Level 2 for the chapters that apply to a client that is never a server; OWASP Thick Client ASVS 5.0.2 Level 1 with chosen Level 2 rows; single Level 3 rows where cheap. The protocols' own security considerations apply throughout. Departures are written down (§5.6) |
| Calibration | A general-purpose mail client. Security is within reason: each rule names a realistic attack |
| The server | The user's own server (mail, calendar, contacts) is trusted and is not an attacker. zganda believes what it says. A malformed or oversized reply is an error value, as robustness (P11, P12), not as a defence. Content a third party wrote stays untrusted, whoever carries it |
| At rest | Credentials, tokens and private keys live in the operating system's keychain, through the secrets port, and nowhere else. The database, bodies, attachments and search index are plain files readable by the user's account only. Disk encryption is the operating system's |
| Another program | One running as another user is defended against, by file permissions and the keychain. One running as the same user is not defended against |
| Certificates | A certificate the operating system does not trust is refused. No exception dialog, no pinning, no stored exception. A private authority is installed in the operating system's trust store |
| Transport | The shipped program never connects without TLS and has no setting for it. TLS from the first byte is preferred. STARTTLS is accepted only where it must succeed. No fallback. No setting lowers the protocol version |
| Tests and TLS | A test builds its own transport, with the test authority and cleartext to loopback, from test-support code that `deny.shipped.toml` bars from the shipped graph |
| Revocation | The platform's on macOS and Windows. Not checked on Linux, where `rustls-platform-verifier` does none: stated under "Not defended" and in `docs/PLATFORMS.md`, and examined again at stage 66 |
| Crash dumps | Left to the platform. The threat model states that a crash may leave a dump wherever the user's system keeps one |
| Images from mail | The threat is named. Stages 24 to 26 decide who decodes |
| Attachments | PDFs, video and images are passed to QML's own components so that they display properly |
| Text labels | A string the program did not write (a subject, a sender name, a file name) is shown as plain text |
| Notifications | Text from a message is escaped before it is given to a notification (stage 32) |
| Remote content | Anything a message, an invitation or a mailed contact card asks the client to fetch. None of it is fetched until the user asks |
| Discovery | When discovery leads to a host outside the domain the user typed, set-up shows the host and the user confirms it before any password is sent. The certificate is checked against the confirmed name |
| Crash loop | No single message can keep the program from starting (stages 21 and 23) |
| Requirements | A candidate row is taken when it has a realistic attacker or records a decision (§5.4) |
| Other named threats | Each is left to the stage that owns it (§5.5) |
| Checklist | Six questions (§5.7) |
| Reporting | `SECURITY.md` points to GitHub's private vulnerability reporting, and promises no fixed times |
| Standards | All nine the research found missing are added to the pin table (§8) |
| Governing documents | Every edit of §7 is made |
| Documents | One document, `docs/THREAT-MODEL.md`, with one short link to it from the umbrella |
| Moved items | A note in the umbrella now; the stage that adopts the platform artifact is written when that project is ready. Nothing is renumbered |

## 4. Approaches considered

How the stage's documents are organised.

| Approach | For | Against | Outcome |
| --- | --- | --- | --- |
| A. One document: model, decisions, requirements by stage, checklist | One file to read when opening or closing a stage; "every requirement names a stage" is seen in one table; the audit walks the same table | A long file | **Chosen** by the developer, with one short link from the umbrella |
| B. The model and the requirements in two files | Each file has one job | A stage reads both; the tie between a threat and its requirement crosses files | Not chosen |
| C. Each requirement written into its stage's contract in the umbrella | A stage cannot miss its requirements | About thirty edits to the umbrella; the set the audit needs is scattered | Not chosen |

How the scope is cut, once `zganda-platform` existed.

| Approach | For | Against | Outcome |
| --- | --- | --- | --- |
| Narrow the stage to what the platform does not touch | Stages 5 and 11 need the threat model and nothing from the build | The umbrella briefly names a stage with no number | **Chosen** |
| Defer the whole stage until the platform is done | The stage stays whole | Every later stage waits on three platform milestones not yet started | Not chosen |

## 5. What the stage delivers

### 5.1 `docs/THREAT-MODEL.md`

One document, in this order. Its register is that of `docs/Security_Primitives.md`: short rules
in plain technical English, each with its reason.

1. **What is protected.** The data classes and the protection each gets (ST-09): credentials,
   tokens and private keys; message content; addresses and other metadata; settings. Beside
   them, what the repository itself holds: the developer's machine and the CI's tokens (D1).
2. **Who attacks.** Four attackers, each with one concrete attack in plain words and how bad it
   is:
   - a hostile message: anything a stranger can send, and so every subject, name, file name,
     invitation and contact card a third party wrote, whoever carries it;
   - the network: someone on the path, or able to forge an unprotected lookup;
   - another program on the machine, running as another user;
   - a compromised dependency.
3. **Who is trusted.** The user; the user's own servers, as §3 states; the operating system, its
   trust store and its keychain; Qt and the KDE libraries.
4. **Trust boundaries.** Message to interface; message to network; message to the program's
   life (a parser that stops); network to program; another program to program; dependency to
   program. One paragraph each, pointing at the requirements that guard it.
5. **The decisions** of §3 that later stages depend on, each as a rule with its reason:
   transport and certificates; what is at rest and where a secret may exist; what may be logged
   (by reference to `docs/Diagnostics.md`); what the QML engine and the HTML helper are denied
   (§5.2).
6. **Not defended** (§5.3).
7. **Requirements,** one table per stage group, in the umbrella's order (§5.4).
8. **Threats named, left to their stage** (§5.5).
9. **Departures** from the standards of the bar (§5.6).
10. **The end-of-stage checklist** (§5.7).
11. **How a stage adds to this document:** its SPEC lists the threats it adds (the umbrella's
    §8); when it closes, its rows are marked met with the test or review that shows it.

### 5.2 What the QML engine and the HTML helper are denied

Stated in the threat model as the bar; the mechanisms are stage 0's (done), 12's and 24's.

- **The QML engine** has no network (§13 of the architecture, shown at stage 0). It opens no link
  and no file by itself. A string the program did not write reaches only an item whose text
  format is plain. The research read in Qt's source that a local `file:` or `qrc:` image source
  in styled text does not pass through the network factory; plain text closes that path, and
  stage 12's test shows it. Media attachments the user opens are shown by QML's own components.
- **The HTML helper** has no network and no files (§14). It receives a document and the resources
  the parent chose, and returns pixels, link positions and text. What it returns is validated by
  the parent (LI-03), because the helper has just read a stranger's message. How it is confined
  on each platform is stage 24's design.

### 5.3 Not defended

Each with its reason, so that a reviewer does not read it as a gap:

- A program running as the same user: it can read the profile directory and ask the keychain.
- A program able to set zganda's environment or plugin paths (already §17 of the architecture
  and `docs/REGISTER.md`, to which the list points).
- The user's own server acting in bad faith, and a breach of it.
- A copied profile directory, an unencrypted backup or a synced home folder: the store is plain.
- A revoked certificate on Linux, until it expires.
- A memory dump or crash report the user's system keeps after a crash.

### 5.4 Requirements

The candidate rows are those of the standards report, by its identifiers. The PLAN writes each
taken row into the threat model as: identifier, one sentence, the attacker, the source, the
stage, how it is shown. A row keeps its identifier so that the research stays its evidence.

**The rule for taking a row:** it has a realistic attacker among the four of §5.1, or it records
a decision of §3. A row whose only attacker is the user's server acting in bad faith is dropped.
A row that is ordinary correctness, already owned by a principle of the architecture, is
dropped unless a standard of the bar asks for it by name.

| Area | Taken | Changed | Dropped, and why |
| --- | --- | --- | --- |
| Transport | TR-01 to TR-10, TR-12, TR-13, TR-18, TR-19, TR-23 | TR-11 is kept for what arrives before TLS, which the network can forge: only capability and status responses are acted on, and ALERT text is ignored; its clause on mailbox data is dropped. TR-14: stage 19 records what each platform's verifier does with a revoked certificate, from a test where one can be made and from the verifier's documentation otherwise; the Linux half is an entry of "Not defended". TR-15: a redirect is never followed from `https` to `http`, and the count is bounded; the rest of the row is dropped | TR-16: the server in bad faith. TR-17, TR-21, TR-22: details for stages 19, 37 and 40 to decide. TR-20: stage 11 decides whether any indicator is shown (§5.5) |
| Authentication | AU-01, AU-02, AU-03, AU-05, AU-06, AU-07, AU-10 to AU-15 | AU-13 takes the wording of §3: confirmation when discovery leaves the typed domain. AU-08 and AU-09 become one row: stage 43 follows RFC 8252 and RFC 9700, and says in its SPEC how each of their requirements is met. AU-17 keeps its message half: nothing a message says makes the program offer an account's credential to another host | AU-04: the server in bad faith. AU-16: no client certificates are planned |
| Stored data | ST-01, ST-02, ST-04 to ST-09, ST-13 | ST-03 becomes a departure (§5.6). ST-11 becomes a named threat (§5.5). ST-12 becomes an entry of "Not defended" | ST-10: correctness |
| Input parsing | IN-01, IN-02, IN-03, IN-05 to IN-10, IN-12 to IN-18 | IN-02's bounds are stated as robustness, which also answers a hostile message. A new row, IN-19: no single message can keep the program from starting (M11; stages 21 and 23), with the means left to them | IN-04: correctness. IN-11: the server in bad faith |
| Message display | MD-01 to MD-10, MD-12 to MD-15, MD-17, MD-18 | MD-03 is widened to every URL a message names (M1). MD-10 takes the wording of §3 and absorbs MD-19. MD-15's bounds apply wherever the image is decoded. A new row, MD-20: message text is escaped before it reaches a notification (M15, stage 32) | MD-11: stage 25 decides. MD-16: after TLS the server is trusted, and before TLS the text is ignored (TR-11) |
| Outgoing mail | OM-01 to OM-08 | None | OM-09: correctness |
| Local interfaces | LI-01 to LI-07 | LI-06 is worded as §5.2 | None |
| Logging | LG-01, LG-02, LG-04 to LG-10 | None | LG-03: an inventory of every log event; `docs/Diagnostics.md`, rule 4, already limits what a field may be |
| Cryptographic mail | CM-01 to CM-10 | Marked as input to stages 59 and 60, which read the standards again when they open | None |
| Distribution | UP-01, UP-02, UP-04 to UP-07 | UP-03: the gate refuses a crate with a known advisory, which `cargo deny` does today and was seen to do at stage 0 (`docs/ANALYZER-CONFIG.md`, the verification log of 2026-12-08: two advisories on `serde_json` failed `just deny`); no remediation times are promised | None |

That is about 113 rows. Most are one line that a stage far away will read once.

### 5.5 Threats named, left to their stage

Each gets a line in the threat model with its evidence and the stage that decides. By the
developer's decision none is a requirement: the owning stage's SPEC answers it, as the umbrella's
§8 already asks of every SPEC.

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
| A push relay run by a third party sees or forges what is pushed | S9 | 31 |
| Whether any indication of a secure connection is shown, given that only one level exists | TR-20; RFC 8314 §5 | 11 |
| Bun runs install scripts for a built-in list of packages | D2 | This stage: the PLAN reads Bun's documentation and puts the choice to the developer |

**What becomes of each threat row.** The threat model's sections on attackers and boundaries
cite the threats report's rows as evidence. Each row lands in one place:

| Rows | Where |
| --- | --- |
| M1, M4 to M10, M12 to M15 | Requirements of §5.4: MD-03 (M1, M12), CM-01 and MD-05 (M4), CM-02 (M5), MD-07 and IN-06 (M6), MD-08 and MD-09 (M7), MD-06 (M8), MD-14 and ST-06 (M9), MD-13 (M10), LI-04 (M13), MD-10 (M14), MD-20 (M15) |
| M11 | IN-02, IN-05, IN-15 and the new IN-19 |
| M2, M3, M16, S8, S9, L1, L5, D2 | Named threats, above |
| S1, S2, S3 | The network attacker: TR-04, TR-09 to TR-13 (S1, S3), AU-02 and AU-03 (S2). S2's rule that a server signal never weakens the mechanism is kept, because the network can forge the signal before TLS |
| S4 | The network attacker: AU-13 and TR-05 |
| S5 | AU-06, AU-07 and the row for RFC 8252 and RFC 9700 |
| S6 | TR-15 as changed; the rest assumes a server in bad faith and is dropped |
| S7 | Robustness: IN-02 and TR-18 |
| S10, L2 | ST-06, ST-07 |
| L3 | LI-02, LI-04 |
| L4, L6 | "Not defended" (§5.3) |
| D1 | What is protected (§5.1), and UP-03 |
| D3 | Met at stage 0 by `pinact` |
| D4 | Out of scope: the native libraries' build |

### 5.6 Departures

Written into the threat model so that a reviewer using a standard of the bar does not read them
as gaps.

| Standard | Asks | zganda | Reason |
| --- | --- | --- | --- |
| Thick Client ASVS V3.2.5, V3.3.2 | Database encryption at rest | Plain store | The developer's decision: disk encryption is the operating system's; the same-user attacker is conceded in any case |
| Thick Client ASVS V5.6.3, V2.3.4 | Pinning to known back ends | None | zganda has no back end of its own; the servers are the user's |
| Thick Client ASVS V3.4.4 | Crash dumps without sensitive data | Left to the platform | The developer's decision |
| Thick Client ASVS V5.6.2; RFC 9325 §7.5; RFC 6750 §5.2 | Revocation checks | The platform's; none on Linux | The developer's decision; examined again at stage 66 |
| ASVS 16.5.4 | A last-resort handler that keeps the program running | The program stops | P11: a violated invariant is a bug |
| RFC 8314 §5.2; RFC 9525 §6.6 | Permit a warned opt-out, or proceeding with the path shown | Neither | Stricter than required, by decision |

### 5.7 The end-of-stage checklist

Six questions an agent asks of a stage's changes before it closes, each pointing at its rows.
The skill `opening-and-closing-stages` already sends a closing stage to "the checklists of
`THREAT-MODEL.md`". What one stage owns (a listening socket at 43, a fetch at 25) is in that
stage's own requirements, not here.

1. **Connect.** Does anything new open a connection? Then it is TLS with the operating system's
   trust, no path turns either off, and no credential is sent before the certificate is verified
   (TR-01, TR-04, TR-09, TR-10, AU-01).
2. **Secret.** Does anything new hold or store a secret? It is a `SecretString`, it rests only
   in the keychain, and it reaches no URL, log, error text, clipboard or command line (ST-01,
   ST-04, ST-13, AU-12).
3. **File.** Does anything new create a file? It is readable by the user only, and its name
   does not come from a message (ST-02, ST-06).
4. **Parse.** Does anything new parse input? Once, at the edge, with named bounds and a fuzz
   target (IN-01, IN-02, IN-15).
5. **Show.** Does anything new show text the program did not write? As plain text, with
   bidirectional isolation; a link shows its real target (MD-10, MD-09, MD-06).
6. **Log.** Does anything new log or record? No private value, fields are identifiers and
   closed sets, and recordings hold nothing real (LG-01, LG-02, LG-09).

### 5.8 `SECURITY.md`

At the repository's root, about one screen, in five parts:

1. **Supported versions.** Before 1.0: the newest commit on `main` and the newest pre-release.
2. **Reporting.** GitHub's private vulnerability reporting ("Report a vulnerability" on the
   Security tab); what to include; a request not to open a public issue.
3. **What happens next.** A report is read and answered as soon as the maintainer can; a fix
   and a published advisory follow; the reporter is credited if they wish. No number of days is
   promised.
4. **Scope.** In: the program, the HTML helper, the command line, the repository's workflows.
   Out, with where to go: Qt, the KDE libraries and other upstream code; the user's servers; and
   what the threat model states as not defended.
5. **Good faith.** Research on one's own installation and accounts is welcome.

### 5.9 Other documents

- `AGENTS.md`: `docs/THREAT-MODEL.md` joins the list of documents to read before writing code in
  an area.
- `docs/PLATFORMS.md`: revocation, and what a crash leaves, as what differs by platform (§13).
- `docs/STANDARDS.md` and `references/standards.toml`: the standards of §8.
- `docs/Security_Primitives.md`: unchanged. It is the cryptographic inventory UP-06 asks for,
  and the threat model points to it.
- `ARCHITECTURE.md` and the umbrella: §7.

## 6. Survey, and what is adopted or written

### Adopted in this stage

Nothing: no tool, crate or image. Two standards documents become the bar (§3); both are
CC-BY-SA-4.0 and are cited by identifier and paraphrased, never quoted at length.

### Decided in stage 1, first used here

None. `rustls`, `aws-lc-rs`, `rustls-platform-verifier` and `secrecy` are first used by the
stages that open a connection or hold a credential; `docs/DEPENDENCIES.md` lists what each owes
then.

### Written here, and why no existing document serves

The threat model. Published threat models of comparable clients were looked for: Proton Bridge
publishes one; Thunderbird, KMail, Evolution and Tuta publish none that was found (§2.4 of the
threats report). None fits a client with this architecture, and a threat model is a statement
about one program.

### Not adopted

| What | Why not |
| --- | --- |
| Thick Client ASVS Level 2 in full | It adds pinning to back ends, locked memory and tamper resistance, which do not fit an open-source client with no back end |
| OWASP MASVS | A mobile standard; used as a cross-check only |
| OWASP Desktop App Security Top 10 (2021) | An awareness list, not a source of requirements |
| `security.txt` (RFC 9116) | For a web site; the project has none |
| An e-mail address for reports | The developer chose GitHub's private reporting alone |

## 7. Changes to `ARCHITECTURE.md` and the umbrella

Proposed here for the developer (rule 4), and made in place by the PLAN once this SPEC is
approved.

**`ARCHITECTURE.md`**

| Where | Change |
| --- | --- |
| §2 Goals | "Secure against a hostile message, server, network or neighbouring program" becomes "Secure against a hostile message, the network and another user's program, within reason for a general-purpose client; the user's own server is trusted" with a pointer to `docs/THREAT-MODEL.md` |
| §13 "What QML may not do" | A line is added: a string the program did not write is shown only by an item whose text format is plain |
| §17 "Security" under "The invariants in a QML interface" | "Not defended" gains a pointer to the threat model's list. The environment entry stays in `docs/REGISTER.md`, where it is a gap of the toolkit; the threat model's list points to it and does not repeat it (P6) |
| §21 Decisions | The developer's decisions of §3 on the server, at rest, certificates and cleartext are added |
| §22 Deferred | "Credential storage: the secrets port" gains "the operating system's keychain, and nowhere else" |

**The umbrella**

| Where | Change |
| --- | --- |
| §4 rule 22 | "No string that came from a message, a server or an address book" becomes "No string the program did not write itself". Its sentence "Every default is the safe one; a weaker setting is the user's explicit choice" stays: it governs where a weaker setting exists, such as loading remote content, and §3 decides that for transport and certificates none exists |
| §5, row 4 | Unchanged: "Security (the bar)" |
| §6.4 | Rewritten as Appendix A, with one link to `docs/THREAT-MODEL.md` |
| §6.4, a new entry after it | "Owed by the stage that adopts the platform artifact": hardened builds measured into `docs/ANALYZER-CONFIG.md` and a check that hardening took effect; a software bill of materials; known-vulnerability checks on the Qt and KDE pins; and the two planted failures (a dependency with a known vulnerability, a build with hardening removed). That stage is written when `zganda-platform` is ready |
| §6.66 | "each trust boundary attacked (a hostile corpus of messages, a hostile server, a hostile network, a hostile local program)" loses "a hostile server"; "every requirement of stage 4" stays |
| §10 | The action "Approve the threat model" stays; "Switch on private vulnerability reporting" is added, before stage 4 closes |
| §11 | "What is encrypted at rest, and the transport-security policy (stage 4)" is removed: both are decided |

## 8. Standards

Those the requirements cite are already held under `references/ref-standards/rfc/`, but for the
following, which the research found missing. By the developer's decision the PLAN adds all of
them to
`references/standards.toml` and records them in `docs/STANDARDS.md`:

| Standard | Needed by |
| --- | --- |
| RFC 9207 (issuer in OAuth responses) | Stage 43 |
| RFC 6068 (`mailto:`) | LI-04; stages 17 and 61 |
| RFC 6570 (URI templates) | IN-17; stages 16 and 19 |
| RFC 9266 (TLS 1.3 channel binding) | AU-05; stages 37 and 40 |
| RFC 8030, RFC 8291, RFC 8188 (Web Push) | The named threat S9; stage 31 |
| RFC 7489 (DMARC) | Stage 23, with MD-12 |
| RFC 8398 (internationalised addresses in certificates) | CM-04; stage 60 |
| RFC 2557 (MHTML) | Stage 25, with MD-03: `Content-Location` is one more way a message names a URL |
| Unicode TR36 (security considerations) | Stage 5, with MD-08 |

How the stage itself meets a standard: `docs/STANDARDS.md` gains OWASP ASVS 5.0.0 and Thick
Client ASVS 5.0.2 as the bar, with the levels of §3.

Two pitfalls from the research, for whoever cites: the held RFC 9525 has its reference labels
replaced, so it is cited by section number; RFC 8314, the mail client's TLS policy, is under
`smtp/`, not `security/`.

## 9. Interface

None. The stage builds no window. What it asks of the interface (errors shown as codes with a
viewable certificate chain, no "secure" indicator, the confirmation step in discovery, plain
text and bidirectional isolation) goes to stage 11 as rows TR-19, AU-13, MD-09 and MD-10,
which that stage's principles and wireframes must show, and as the open question of an indicator
(§5.5).

## 10. Threats

The stage adds every threat in the model. It adds none by its own changes: it writes Markdown.

## 11. Rule conflicts foreseen, for the developer

None against rule 2: nothing is suppressed, and the stage adds no check of its own.

One against the umbrella as written, resolved by §3 and §7: rule 22 and §6.4 name the server as
an attacker and ask for two gates this stage no longer builds. Rule 5 (a new gate fails on a
planted violation) has nothing to apply to here; it travels with the moved items. The advisory
check on crates is not new: stage 0 saw it fail (§5.4, UP-03).

## 12. Register

None. No toolkit gap, departure or shim file. The departures of §5.6 are from security
standards and live in the threat model, not in `docs/REGISTER.md`.

## 13. Platforms

| What differs | macOS | Linux | Windows (stage 62) |
| --- | --- | --- | --- |
| Certificate revocation | The system verifier checks | Not checked | The system verifier checks |
| A change to the trust store | Read per verification by the system | Read once at start; needs a restart (TR-23) | Read per verification by the system |
| What a crash leaves | To be recorded when a later stage first plants one | The same | The same |

The first two rows are from `rustls-platform-verifier`'s README as the research read it on
2026-12-10; the PLAN confirms them against the pinned version before writing them down.

## 14. Evidence that closes the stage

| Closes when | Shown by |
| --- | --- |
| The developer approves the threat model | The developer's word, recorded in the pull request |
| Every requirement names a stage | The requirement tables of `docs/THREAT-MODEL.md`: no row with an empty stage |
| `SECURITY.md` names a channel that works | The developer has switched on private vulnerability reporting; the Security tab shows "Report a vulnerability" |
| The documents agree | `ARCHITECTURE.md` and the umbrella carry the changes of §7 |
| The gate | `just ci` passes on the host and on `zganda-linux`: formatting, REUSE and links for the new Markdown |

No planted failure: the stage adds no gate. No budget and no measurement.

## 15. Slow tests

None. The stage adds no test.

## 16. Test servers

Nothing new is learned about a server. One fact from stage 3 shapes a decision: three listeners
have no TLS (Cyrus IMAP, Baikal's HTTP port, James's ManageSieve) and the rest use an authority
the operating system does not trust, which is why tests build their own transport (§3).

## 17. What the stage needs from the developer

- Approval of this SPEC, and then of `docs/THREAT-MODEL.md`.
- Private vulnerability reporting switched on in the repository's settings.
- The choice on Bun's install scripts, once the PLAN has read the documentation (§5.5).

## 18. Left to the PLAN

- The wording of each requirement row, from the research's row and §5.4's changes.
- The order of tasks: the threat model first, since the developer's approval is the long step.
- Confirming against current documentation each fact the research marked as recalled, before it
  is written into the threat model (rule 8).
- How the standards of §8 are fetched (`just reference`).
- The REUSE entry for `SECURITY.md`, if the existing Markdown rule does not cover it.

## Appendix A. The umbrella's §6.4, rewritten

#### 6.4 Security baseline

- **For:** the security bar, set before anything is built that must meet it (rule 22).
- **Delivers:**
  - [`docs/THREAT-MODEL.md`](../../THREAT-MODEL.md): what is protected, who attacks (a hostile
    message, the network, another user's program on the machine, a compromised dependency), who
    is trusted (the user's own servers among them), where the trust boundaries lie, and what is
    stated as not defended;
  - in the same document, the security requirements later stages are held to, each naming its
    stage, drawn from OWASP's verification standard and its standard for thick clients where
    they apply, and from the security considerations of the protocols' own standards;
  - the decisions later stages depend on: transport security and certificate handling, what
    rests where, where a secret may exist, what may be logged, and what the QML engine and the
    HTML helper are each denied;
  - `SECURITY.md`, saying how a vulnerability is reported;
  - the review checklist an agent applies at each stage's end.
- **Assesses:** published threat models and past vulnerabilities of mail clients and of QML
  applications, as input.
- **Stops at:** mitigations that belong to later stages; and hardened builds, the bill of
  materials and vulnerability checks on the native libraries, which wait for the stage that
  adopts the platform artifact.
- **Closes when:** the developer approves the threat model, and every requirement names a stage.
