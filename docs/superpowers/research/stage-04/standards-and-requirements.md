# Standards and requirements: input to zganda's security requirements

Research for stage 4, 2026-12-10. Area: the standards the security requirements are drawn from,
and the candidate requirements themselves. Each claim is marked **V** (verified: the file, URL or
command named was read or run today, by me or by a fact-gathering helper whose notes are in the
scratch directory) or **R** (recalled, or seen only as a search snippet; not to be cited as fact).
RFCs are cited from `references/ref-standards/rfc/<area>/` by number and section; every RFC
section number below was checked in the held file (V) unless marked R. Stage numbers are those of
the umbrella's §5.

## 1. What I would propose

**Sources, in order of weight.** The protocols' own RFCs first: they are specific to what the
program does, and the held set covers almost every protocol zganda speaks. RFC 8314 §5 (in
`smtp/`) is the single most useful text: it is a mail client's TLS policy, written for mail
clients. Then OWASP ASVS 5.0.0 for the general software controls (parsing, cryptographic
inventory, logging, dependencies), turned round for a client. Then the OWASP Thick Client ASVS
(TCASVS) 5.0.2, which is the only maintained standard written for desktop programs (its scope names
Qt applications) and fills what ASVS leaves out: local storage, IPC, temporary files, crash dumps,
updates. MASVS 2.1.0 is a cross-check only; its levels have moved out of it and its resilience
controls are anti-tamper, which an open-source program does not want. The Desktop App Security
Top 10 (2021) is an awareness list, not a source of requirements.

**The bar.** ASVS Level 2 for the chapters that apply (V1, V2, V5, V10 client sections, V11, V12,
V13, V14, V15, V16), plus TCASVS Level 1 with chosen Level 2 rows (sandboxing of parsers, IPC
authentication, crash-dump hygiene). Level 2 is the level ASVS says "most applications" should aim
for, and mail is personal data. Level 3 rows are taken one by one where they are cheap and fit
(one parser per format, linear-time regular expressions, link confirmation). Three departures
should be recorded openly rather than met: TCASVS V5.6.3 and V2.3.4 (certificate pinning), V3.2.5
and V3.3.2 (database encryption at rest), and ASVS V16.5.4 (a last-resort handler that keeps the
program running, against P11).

**The requirements.** Section 2.3 lists 133 candidate rows in ten areas, each with an identifier,
one sentence, its source, the stage that must meet it and how to check it. 27 rows are marked for
the end-of-stage review checklist, reducible to about 24 by merging two pairs: the ones any stage can break (a new connection, a new parser,
a new log line, a new file, a new secret, a new string shown to the user).

**The decisions.** Every "Decided already" item is consistent with the held standards, and most
are stricter than they require. No held text requires a certificate exception or pinning; several
permit one (RFC 9525 §6.6, RFC 9110 §4.3.4, RFC 5804 §2.2.1, RFC 3501 §11.1), and RFC 8314 §5.4,
the most specific, allows pinning only at account setup. No-cleartext is stricter than RFC 8314
§5.2 (which permits a warned opt-out) and is allowed by everything. The STARTTLS rule matches RFC
8314 §5.2's own words. Remote content on request only is what RFC 8621 §9.2, RFC 9073 §9.1 and RFC
8984 §7.3 ask. Where sources argue against or ask for more, section 3 says so plainly. The ones
that matter:

1. **Revocation.** RFC 9325 §7.5 says a client "MUST implement a strategy to distrust revoked
   certificates"; RFC 6750 §5.2 and RFC 8550 §4.1 (S/MIME) say MUST check. `rustls-platform-
   verifier` checks revocation on macOS and Windows but not on Linux, and on Linux it loads the
   trust store once, at start-up (V, its README). Trust from the OS is decided; on Linux the OS
   gives no revocation through this path. This needs a stated position.
2. **Encryption at rest and crash dumps.** TCASVS asks for database-level encryption where
   supported (V3.2.5, L1) and for crash dumps without sensitive data (V3.4.4, L2). The plain-store
   decision answers the first with a stated departure. The second is not answered by anything
   decided: P11 aborts on a violated invariant, and an abort can leave a core dump holding mail and
   secrets (R, platform behaviour).
3. **Indicators.** RFC 8314 §5 says a client SHOULD show a prominent indication of the
   confidentiality level. With one level only, the honest form is to show nothing on success and a
   clear refusal on failure; the requirement should say so, so a reviewer does not read the absence
   as a gap.
4. **Names from discovery.** SRV, CNAME, MX and `.well-known` redirect targets are never identities
   to check a certificate against, and credentials go only to a host the user typed or confirmed
   (RFC 9525 §6.1.1, RFC 9325 §7.1, RFC 8314 §5.1, RFC 6764 §8, RFC 8620 §8.3). Stage 43's
   autodiscovery and stage 19's JMAP Session URLs must both meet this.
5. **OAuth mix-up.** RFC 9700 §2.1 makes a mix-up defence REQUIRED for a client of several
   authorisation servers, which zganda is; RFC 9207 (the `iss` response parameter), which the
   defence normally uses, is not held. The client must also bind each issuer to the mail host it
   may send that token to (RFC 9700 §4.9.1).

**`SECURITY.md`.** Five short parts: supported versions; how to report (GitHub private
vulnerability reporting, a project e-mail alias, or both, with trade-offs in §2.4); what happens
next (acknowledgement time, fix, GitHub advisory and RustSec, credit, a disclosure deadline the
project can keep); scope (upstream Qt and KDE go upstream; the user's servers are out); a
good-faith paragraph. `security.txt` (RFC 9116, not held) has no place until the project has a web
site.

## 2. The field

### 2.1 The sources

| Source | What it covers | Latest release, date | Releases in 12 months | Maintainer | Licence | How far it applies | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| OWASP ASVS | Verification requirements for web applications and services; 17 chapters, about 350 requirements, levels L1 to L3 | 5.0.0, 2025-05-30 (tag `v5.0.0_release`); the `latest` branch moved on 2026-12-08 (V, github.com/OWASP/ASVS) | 0 | OWASP flagship project | CC-BY-SA-4.0 (V) | Chapter by chapter, §2.2: about half the chapters apply in part, most server-side controls turned round or dropped | Adopt as the general base, L2 for the applicable chapters |
| OWASP Thick Client ASVS (TCASVS) | Verification requirements for desktop ("thick") clients, aligned to ASVS 5.0; chapters V1 to V6, 132 requirements; scope names Qt among the frameworks | 5.0.2, 2026-10-07; 5.0.0 on 2026-06-17; 1.8 on 2024-10-18 (V, repository tags and changelog) | at least 2 | OWASP incubator project | CC-BY-SA-4.0 (V) | High: storage, IPC, temporary files, crash dumps, URL handlers, parsers, updates. Tamper resistance (V4.4) does not fit an open-source program | Adopt as the desktop supplement, L1 plus chosen L2 rows; record the departures |
| OWASP Desktop App Security Top 10 | Awareness list DA1 to DA10 | 2021; last commit 2026-01-11 (V) | 0 | OWASP incubator project | MIT (V) | A list of risk classes, nothing verifiable | Use only as a cross-check that no class is missing |
| OWASP Thick Client Security Testing Guide | Testing guide | Repository archived, last pushed 2023-05-22 (V) | 0 | none | (not checked) | Superseded in practice by TCASVS | Reject |
| OWASP MASVS (and MASTG) | Mobile verification standard: STORAGE, CRYPTO, AUTH, NETWORK, PLATFORM, CODE, RESILIENCE, PRIVACY | 2.1.0, 2024-01-18; levels moved to MASTG "testing profiles" (V) | 0 | OWASP flagship project | CC-BY-SA-4.0 (V) | Low to medium: NETWORK-2 scopes pinning to "remote endpoints under the developer's control" (supports no pinning); PLATFORM-1 and -3, PRIVACY-1 to -4 have desktop analogues; RESILIENCE is anti-tamper | Cross-check only; do not adopt |
| Held RFCs, `smtp/` | RFC 8314 (mail client TLS policy), 3207, 4954, 5321, 6409, 8689, 6531, 3461 | as held | n/a | IETF | IETF Trust (BSD for code) | Direct | Primary source |
| Held RFCs, `imap/`, `sieve/` | RFC 9051, 3501, extensions; RFC 5804, Sieve and its extensions | as held | n/a | IETF | IETF Trust | Direct | Primary source |
| Held RFCs, `jmap/`, `web/` | RFC 8620, 8621, 8887, 9007, 9219, 8984, 9553, 9610, 9661, 9670, 9979; RFC 9110, 9112, 9113, 3986, 6455, 7493, 8259, 7617, 6585, 9562 | as held | n/a | IETF | IETF Trust | Direct | Primary source |
| Held RFCs, `message/` | RFC 5322, 2045 to 2049, 2183, 2231, 2369, 2392, 2919, 3464, 3676, 3834, 6376, 6532, 6533, 6657, 6838, 8058, 8098, 8601 | as held | n/a | IETF | IETF Trust | Direct | Primary source |
| Held RFCs, `security/`, `auth/` | TLS: RFC 9846 (obsoletes 8446 and 5246), 9325, 8996, 9525, 7817, 5280, 6066. Message crypto: RFC 3156, 9580, 9980, 8550, 8551, 5652, 9788. Auth: RFC 4422, 4616, 5802, 7677, 6186, 6749, 6750, 7009, 7628, 7636, 8252, 8414, 8615, 9700 | as held | n/a | IETF | IETF Trust | Direct | Primary source. The held RFC 9525 shows its reference labels as `[VERIFY]` (9 places, V): a conversion artefact; the normative text is intact |
| Held RFCs, `dav/` | RFC 4918, 4791, 6352, 6638, 6764, 5545, 5546, 6047, 7986, 9073, 9074, 9253, 6350, 7809, 8607 | as held | n/a | IETF | IETF Trust | Direct, from stage 47 | Primary source |
| Held text and Unicode | RFC 3492, 5890 to 5893, 5198, 8264, 2606, 6761; UTS #39 (18.0.0, rev. 34, 2026-08-27), UTS #46 (18.0.0, rev. 36, 2026-08-31), UAX #9, UAX #15 | as held (V) | n/a | IETF; Unicode Consortium | IETF Trust; Unicode licence | Direct for display of names and addresses | Primary source. UTR #36, which UTS #39 and #46 tell readers to read first, is not held |
| `rustls-platform-verifier` README | What each platform's verifier does | read today at the locked version's repository (V) | n/a | rustls project | MIT or Apache-2.0 | Decides what "trust from the OS" means per platform | Source of the revocation finding |
| OpenSSF Guide to coordinated vulnerability disclosure for open-source projects | Policy templates, intake, timelines | updated 2026-08-19 (V, github.com/ossf/oss-vulnerability-guide) | active | OpenSSF Vulnerability Disclosures WG | CC-BY-4.0 (V) | `SECURITY.md` | Base the outline on it |
| disclose.io `dioterms` | Safe-harbour policy language | (V, repository read) | n/a | disclose.io | CC0-1.0 (V) | Written for organisations running services | One paragraph's worth only |
| RFC 9116 (`security.txt`) | Contact file on a web site | 2022 (R) | n/a | IETF | IETF Trust | None until the project has a site | Not held; not needed now |
| GitHub documentation | `SECURITY.md`, private vulnerability reporting, advisories | read today (V) | n/a | GitHub | CC-BY-4.0 (R) | `SECURITY.md` | Use |
| KDE security policy and advisories | KDE's reporting address and advisory list | read today (V, kde.org/info/security) | n/a | KDE | (not checked) | Past mail-related advisories inform the rows; KDE is where upstream issues go | Use as evidence |
| Poddebniak et al., "Why TLS is better without STARTTLS", USENIX Security 2021 | STARTTLS flaws found in mail clients and servers | 2021 | n/a | academic | (paper) | Direct: backs the STARTTLS rules | Cite (R: read as search snippet only) |
| EFAIL, Poddebniak et al., USENIX Security 2018 | Exfiltration through HTML around decrypted parts | 2018 | n/a | academic | (paper) | Direct for stage 59 and 60; cited by RFC 8621 §9.3 and RFC 9580 §13.7 | Cite through the RFCs (R: paper not read) |

**How each OWASP requirement may be cited.** ASVS asks for the form `v<version>-<chapter>.<section>.
<requirement>`, for example `v5.0.0-12.3.2`, and encourages forks that keep traceability (V, ASVS
5.0.0 "Using the ASVS"). TCASVS identifiers have the form `V5.6.3`; I found no prescribed citation
form, so write `TCASVS 5.0.2 V5.6.3` (V for the identifiers, R that no form is prescribed). Both
documents are CC-BY-SA-4.0. The project's Markdown is CC-BY-4.0 through `REUSE.toml`, so the
requirements document should cite by identifier and paraphrase; if a requirement's text is copied
word for word, that file needs a `REUSE.toml` annotation for CC-BY-SA-4.0 and the licence text in
`LICENSES/`. Paraphrase is simpler.

### 2.2 ASVS 5.0.0 chapter by chapter, for a client that is never a server

Verified against the chapter files at the release tag.

| Chapter | Applies? | What is taken | What is not, and why |
| --- | --- | --- | --- |
| V1 Encoding and Sanitization | In part | 1.1.1 decode once, before validation (L2); 1.2.2 only safe URL schemes (L1); 1.2.4 parameterised SQL (L1); 1.2.5 no OS command injection (L1); 1.3.1 HTML sanitised by a well-known library (L1); 1.3.2 no eval (L1); 1.3.4 SVG without script or `foreignObject` (L2); 1.3.5 active content disabled (L2); 1.3.11 nothing from a message or the user reaches an IMAP, SMTP or Sieve command unescaped (L2); 1.3.12 no regular expression with runaway backtracking on untrusted input (L3); 1.4.x memory safety (L2); 1.5.1 XML with no external entities (L1, for DAV); 1.5.2 no deserialisation into arbitrary types (L1); 1.5.3 one parser per format (L3) | 1.2.1 and 1.2.3 HTTP response encoding (zganda serves none); 1.2.6 to 1.2.9 LDAP, XPath, LaTeX, regex escaping (no such interpreter); 1.2.10 CSV injection only if stage 61 exports CSV; 1.3.6 to 1.3.10 SSRF, templates, JNDI, memcache, format strings (server side) |
| V2 Validation and Business Logic | In part | 2.2.1 positive validation against an expected structure (L1): P4; 2.3.3 an operation succeeds whole or not at all (L2); 2.4.1 bounded calls (L2) | 2.1.x, 2.3.1, 2.3.4, 2.3.5, 2.4.2: shop and booking logic |
| V3 Web Frontend Security | Barely | 3.2.2 text is never interpreted as markup (L1); 3.7.3 tell the user before leaving for an outside URL (L3) | Cookies, HSTS, CSP headers, CORS, SRI: response headers a server sends a browser. Their intent is met by no script engine and a helper with no network |
| V4 API and Web Service | Little | 4.4.1 WebSocket only over TLS (L1); 4.2.5 no request too long for the server (L3) | Server headers, smuggling defences, GraphQL, server-side WebSocket sessions |
| V5 File Handling | Yes, turned round | 5.2.1 sizes the program can process (L1); 5.2.3 decompression bombs (L2); 5.2.6 pixel floods (L3); 5.3.2 paths from generated names, never a raw name from a message (L1); 5.3.3 ignore paths in archives (L3, if archives are ever expanded); 5.4.2 file names written out are encoded (L2) | Upload quotas, execution by a web server, server-side antivirus |
| V6 Authentication | Mostly not | 6.2.7 paste and password managers allowed (L1); 6.2.8 the password used exactly as typed (L1) | Password policy, lockout, MFA, recovery: the server's. The client's duties come from SASL and OAuth RFCs |
| V7 Session Management | Little | 7.4.1 a session ended is not used again (L1): removal forgets and revokes tokens | Server session handling |
| V8 Authorization | No | none | Single user; the server authorises. Separation between accounts is written as an own requirement (ST-10) |
| V9 Self-contained Tokens | Only with OIDC | 9.1.1, 9.1.2, 9.2.1 to 9.2.3 if an ID token is ever validated | Access tokens are opaque to the client |
| V10 OAuth and OIDC | Client sections | 10.1.1 tokens only to the components that need them (L2); 10.1.2 values accepted only from a flow this client started (L2); 10.2.1 PKCE or state (L2); 10.2.2 mix-up defence (L2); 10.2.3 least scope (L3); 10.5.x if OIDC, notably 10.5.3 issuer matched exactly (L2) | Resource server, authorisation server, OpenID provider, consent screens |
| V11 Cryptography | In part | 11.1.2 cryptographic inventory (L2): `Security_Primitives.md`; 11.2.1 industry-validated implementations (L2); 11.3.x, 11.4.1, 11.6.x approved algorithms (L1, L2); 11.5.1 CSPRNG for every unguessable value (L2) | 11.1.1 key lifecycle, 11.1.3 discovery tooling, 11.4.2 password hashing (no password hash is stored), 11.7 memory encryption (L3, needs hardware support) |
| V12 Secure Communication | Client half | 12.1.1 TLS 1.2 and 1.3 only, 1.3 preferred (L1); 12.1.2 recommended suites, forward secrecy (L2); 12.2.1 TLS for all HTTP, no fallback (L1); 12.3.1 TLS for every outbound connection (L2); 12.3.2 clients validate certificates (L2) | 12.1.3 server-side mTLS, 12.1.4 OCSP stapling (server), 12.1.5 ECH (L3; depends on servers and rustls), 12.2.2, 12.3.4, 12.3.5 own services and meshes |
| V13 Configuration | In part | 13.1.1 every outbound connection documented, user-supplied hosts included (L2); 13.1.2, 13.1.3 resource limits (L2, L3): P12; 13.4.2 debug features off in release (L2) | Back-end accounts, key vaults (the keychain is decided), web server leaks |
| V14 Data Protection | Yes | 14.1.1 data classified (L2); 14.1.2 protection per class (L2); 14.2.3 nothing sent to trackers (L2); 14.2.4 class controls implemented (L2); 14.2.6 minimum data shown (L3); 14.2.7 data deleted when no longer needed (L3); 14.3.1 data cleared when the session ends (L2) | URLs, server caches, browser storage |
| V15 Secure Coding and Architecture | Yes | 15.1.1 remediation time frames (L1); 15.1.5 and 15.2.5 dangerous parts documented and confined (L3); 15.2.1 no component past its time frame (L1); 15.2.3 no test code shipped (L2); 15.3.2 redirects followed only when intended (L2); 15.4.1 to 15.4.3 safe concurrency, file TOCTOU (L2, L3) | 15.1.2 component inventory (the bill of materials is out of this research's scope); mass assignment, proxies, prototype and parameter pollution |
| V16 Security Logging and Error Handling | Turned round | 16.1.1 inventory of what is logged (L2); 16.2.5 sensitive data never logged (L2); 16.3.4 TLS failures logged (L2); 16.4.1 log injection prevented (L2); 16.5.1 no internals shown to the user (L2); 16.5.3 fail closed (L2) | 16.2.2 time sources, 16.3.1 to 16.3.3 audit logs, 16.4.2, 16.4.3 remote log shipping. **16.5.4 "last resort" handler that does not take down the application contradicts P11 and should be recorded as a departure** |
| V17 WebRTC | No | none | No real-time media |

### 2.3 The candidate requirements

Columns: **ID** (stable, mine); **Requirement** (one sentence); **Source**; **Stage** (first stage
that must meet it; "checklist" means every stage from 5 on); **Verify** (how it could be shown);
**CL** ("yes" for the end-of-stage review checklist). "Decided" means a decision in the brief;
"own" means no external text asks for it and the row comes from the architecture. TC is TCASVS
5.0.2, A is ASVS 5.0.0, M is MASVS 2.1.0.

#### Transport

| ID | Requirement | Source | Stage | Verify | CL |
| --- | --- | --- | --- | --- | --- |
| TR-01 | Every connection the shipped program opens uses TLS, with no setting that turns it off, including discovery, OAuth endpoints, remote content, push and DAV. | Decided; RFC 8314 §5.2 (stricter: it permits a warned opt-out); RFC 9325 §3.2; A 12.2.1, 12.3.1 | 19 (first network), each protocol stage | Review of every connector type; test that a cleartext URL or port is refused before any byte is sent | yes |
| TR-02 | TLS 1.2 is the floor and 1.3 is preferred; no setting changes the version. | RFC 9325 §3.1.1; RFC 8996; A 12.1.1. RFC 8314 §5 still tolerates 1.1 and is overruled by RFC 8996 | 19 | Config review of the rustls builder; live test against a 1.1-only test server fails | |
| TR-03 | Only AEAD, forward-secret cipher suites are offered; no TLS compression; no 0-RTT data. | RFC 9325 §3.3, §3.10, §4; RFC 9846 App. F.5; A 12.1.2. RFC 9051 §11.1 recommends DHE suites: overruled by RFC 9325 §4.1 | 19 | Config review; recorded handshake shows the offered suites | |
| TR-04 | A certificate the operating system does not trust is refused, with no exception dialog, no stored exception and no pinning. | Decided; RFC 8314 §5.2 to §5.4; RFC 4954 §14; RFC 6638 §11. Permitted, not required, by RFC 9525 §6.6, RFC 9110 §4.3.4, RFC 5804 §2.2.1 | 19, 37, 40, 45, 49 | Test with an untrusted test authority: refused, no prompt; code review finds no override path | yes |
| TR-05 | The name a certificate is checked against is the host the user typed or confirmed, never one learned from SRV, CNAME, MX or a redirect, unless the user confirmed it. | RFC 9525 §6.1.1; RFC 9325 §7.1; RFC 8314 §5.1; RFC 6764 §8; RFC 7817 §3 | 19, 43, 49 | Unit tests of reference-identity construction; live test with an SRV target in another domain | |
| TR-06 | Names are matched against DNS-ID subject alternative names only, never the subject CN; a wildcard matches only a whole left-most label. | RFC 9525 §2, §6.3; RFC 9110 §4.3.4. RFC 7817 §3 still allows CN-ID: overruled by RFC 9525, which obsoletes RFC 6125 | 19 | Delegated to rustls (R: rustls does not use CN); one test with a CN-only certificate | |
| TR-07 | SNI is sent on every connection to a host name. | RFC 9325 §3.7 | 19 | Recorded handshake | |
| TR-08 | TLS from the first byte is used wherever the service offers it. | RFC 8314 §3; RFC 9325 §3.2 (MUST prefer); decided | 37, 40 | Account set-up tests choose 993 and 465 when both are offered | |
| TR-09 | Where only STARTTLS exists, nothing but the greeting, capability discovery and STARTTLS is sent before TLS, and its absence or failure ends the connection. | RFC 8314 §5.2; RFC 9325 §3.2; RFC 5804 §2.2; RFC 4954 §9; decided | 37, 40, 45 | State-machine tests: no STARTTLS capability, STARTTLS refused, both abort | yes |
| TR-10 | After STARTTLS, every byte received before the handshake and every capability learned before it are discarded, and capabilities are asked again. | RFC 9051 §6.2.1; RFC 3207 §4.2; RFC 5804 §2.2; RFC 4422 §6.1.2; RFC 8314 App. A; Poddebniak 2021 (R) | 37, 40, 45 | Test that pipelines a response after the STARTTLS reply: it is not read as a TLS-protected response | yes |
| TR-11 | Before authentication, only capability and status responses are acted on; ALERT text before TLS and mailbox data with no mailbox selected are ignored. | RFC 9051 §11.3, §7.1 | 37 | Parser tests with injected untagged responses | |
| TR-12 | A PREAUTH greeting on a connection that is not yet TLS closes it. | RFC 9051 §7.1.4 | 37 | Test against a fake server | |
| TR-13 | Trying ports 993 and 143 in parallel never lets the cleartext one win. | RFC 9051 §11.2 | 37 | Code review: only 143-with-STARTTLS is ever a candidate | |
| TR-14 | The program has a stated strategy for revoked certificates on each platform, and the threat model states what it is on Linux. | RFC 9325 §7.5; RFC 6750 §5.2; TC V5.6.2; rustls-platform-verifier README (Linux: no revocation) | 4 (decision), 19 | Document review; test with a revoked test certificate on each platform | |
| TR-15 | Redirects are followed only where the protocol needs them, a bounded number of times, never from https to http, and credentials are dropped when the origin changes. | RFC 9110 §15.4; RFC 6764 §5 (no limit stated); A 15.3.2 | 19, 43, 49 | Tests with redirect chains, a cross-origin redirect and a downgrade | |
| TR-16 | JMAP Session URLs (`apiUrl`, `downloadUrl`, `uploadUrl`, `eventSourceUrl`) must be https, and credentials go to them only if they share the Session resource's origin or the user approved the host. | RFC 8620 §2 (URLs are server-supplied); derived | 19 | Tests with a Session object pointing elsewhere | |
| TR-17 | HTTP/2 server push is disabled and h2c is never used. | RFC 9113 §8.4, §3 (R for the section numbers of push and h2c) | 19 | Config review | |
| TR-18 | Each connection's limits (header size, frame size, stream count, idle time) are bounded. | RFC 9113 §10.5; RFC 9110 §17.5; RFC 6455 §10.4; RFC 5321 §4.5.3.2 | 19, 37, 40 | Tests with oversized frames and slow servers | |
| TR-19 | A TLS failure is shown to the user as a typed code, with the certificate chain viewable. | RFC 9846 App. C.2; RFC 9525 §6.6; A 16.3.4 | 11 (design), 19 | Interface review | |
| TR-20 | The program does not show a "secure" indicator; it states once why: there is only one level, and a connection below it does not exist. | RFC 8314 §5 (SHOULD show an indicator; MUST NOT show it when unverified) | 11 | Document review of the interface principles | |
| TR-21 | IMAP COMPRESS, if supported, is negotiated only after authentication and its use is a recorded decision. | RFC 4978 §6 (points to RFC 3749, not held); RFC 9325 §3.3; RFC 9110 §17.6 (compression side channels) | 37 | Decision recorded; test of ordering | |
| TR-22 | Mail submission refuses to fall back when the user asked for REQUIRETLS, and sends `TLS-Required: No` only on the user's request. | RFC 8689 §4, §5 | 40 | Tests of the submission state machine | |
| TR-23 | A trust-store change on Linux takes effect only after restart, and the documentation says so. | rustls-platform-verifier README (loaded once) | 19 | Document review | |

#### Authentication and credentials

| ID | Requirement | Source | Stage | Verify | CL |
| --- | --- | --- | --- | --- | --- |
| AU-01 | No credential is sent, and no "test" login is tried, before TLS is up and the certificate verified. | RFC 8314 §5.1, §5.2; RFC 6186 §6; RFC 4954 §9; RFC 4616 §5; RFC 7628 §3 | 18, 19, 37, 40, 45 | State-machine tests; recorded exchanges show no AUTH before the handshake | yes |
| AU-02 | The mechanism list is read again after TLS, the strongest supported mechanism is chosen, and a weaker one is never chosen silently. | RFC 4422 §6.1.2; RFC 9051 §6.2.1 | 37, 40, 45 | Test with a server that offers fewer mechanisms after TLS | |
| AU-03 | LOGIN is not sent when LOGINDISABLED is advertised, and PLAIN is not used when the certificate or name failed. | RFC 9051 §6.2.3; RFC 4954 §14; RFC 5804 §2.1.1 | 37, 40, 45 | Unit tests | |
| AU-04 | A ManageSieve REFERRAL or TRANSITION-NEEDED never sends credentials to a new host or in a weaker mechanism without full verification and the user's consent. | RFC 5804 §5, §1.3 (referrals) | 45 | Tests with a fake server | |
| AU-05 | SCRAM verifies the server signature, bounds the iteration count, and never claims channel binding it does not do (tls-unique is undefined on TLS 1.3; RFC 9266 is not held). | RFC 5802 §5.1, §6, §9; RFC 7677 §4; RFC 9846 App. C.5 | 37, 40 | Unit tests against vectors; test with a huge iteration count | |
| AU-06 | OAuth uses the system browser, PKCE with S256 only, a `state` value checked on return, and an exact redirect URI. | RFC 8252 §6, §8.1, §8.12; RFC 7636 §4.2, §7.2; RFC 9700 §2.1.1; A 10.2.1 | 43 | Flow tests; code review finds no embedded browser and no `plain` method | |
| AU-07 | The loopback redirect listens on a loopback IP literal, on an ephemeral port, only during one authorisation, and accepts one request. | RFC 8252 §7.3, §8.3; RFC 9700 §2.6 (R for 2.6); TC V6.2.2 | 43 | Test: no socket before or after the flow; `lsof` evidence | |
| AU-08 | The client defends against mix-up: one redirect URI per authorisation server, the issuer stored with each request and checked on return, and metadata `issuer` matched exactly. | RFC 9700 §2.1, §4.4; RFC 8414 §3.3, §6.2; RFC 8252 §8.10; A 10.2.2, 10.5.3; RFC 9207 not held | 43 | Tests with two authorisation servers and a swapped response | |
| AU-09 | A token is sent only to the mail hosts bound to the issuer that granted it; a server-suggested discovery URL is not followed without that binding. | RFC 9700 §4.9.1; RFC 7628 §3.2.2; A 10.1.1 | 43 | Tests where a mail server suggests a foreign issuer | |
| AU-10 | No password grant; an embedded client secret is not treated as a secret; scopes are the least that work. | RFC 9700 §2.4; RFC 8252 §8.5; A 10.2.3 | 43 | Code review | |
| AU-11 | Refresh-token rotation is handled, and removing an account revokes its tokens where the server supports it. | RFC 9700 §2.2.2; RFC 7009 §2; A 7.4.1 | 43 | Test with rotating refresh tokens; revocation request recorded | |
| AU-12 | Tokens and passwords never appear in URLs, logs, error text or crash reports. | RFC 6750 §5.3; RFC 9110 §17.9; RFC 6749 §10.3, §10.4; rule 10 | 18, checklist | Log and error review; tests that `Debug` of every secret type prints a placeholder | yes |
| AU-13 | Discovered servers are shown to the user and confirmed before any credential is sent to them. | RFC 8620 §8.3; RFC 8314 §5.1; RFC 6186 §6; RFC 6764 §8 | 43 | Interface test of the set-up flow | |
| AU-14 | A password is used exactly as typed (no trimming or case folding beyond the mechanism's own rule), and pasting and password managers work. | A 6.2.7, 6.2.8; RFC 8264 §12.6 | 18 | Unit test; manual test of paste | |
| AU-15 | Basic authentication is used only inside verified TLS, and OAuth or app passwords are preferred where offered. | RFC 8620 §8.2; RFC 7617 §4; RFC 4918 §20.1 | 19, 49 | Code review | |
| AU-16 | A client certificate is sent only for the account it was configured for. | RFC 8314 §5.5 | 44 (if supported) | Code review | |
| AU-17 | Credentials are tied to one account's host and never offered to another host, whatever a server or message says. | Own; RFC 9110 §15.4 | 18 | Code review of the secrets port's lookup key | |

#### Stored data

| ID | Requirement | Source | Stage | Verify | CL |
| --- | --- | --- | --- | --- | --- |
| ST-01 | Credentials, tokens and private keys exist at rest only in the operating system's keychain, through the secrets port. | Decided; RFC 6749 §10.3, §10.4; TC V3.3.1, V3.3.3, V5.5.3; M STORAGE-1 | 14, 18 | Search of the data directory after a live run; code review | yes |
| ST-02 | Every file and directory the program creates is readable by the user's account only from the moment it is created. | Decided; TC V3.2 (R for exact row) | 7, 16, 26 | Test of modes after creation; review of every file-creating call | yes |
| ST-03 | The database, bodies, attachments and index are stored plain, and the threat model records this as a departure from TC V3.2.5 and V3.3.2 with the reason. | Decided; TC V3.2.5, V3.3.2 argue against | 4 | Document review | |
| ST-04 | A secret in memory is held in a type that wipes it on drop and prints nothing, and is not copied into other buffers. | Security_Primitives.md; TC V3.4.1. TC V3.4.2 (mlock, L2) is not met: record it | 14 | Code review; `Debug` tests | yes |
| ST-05 | SQL is built only with bound parameters. | A 1.2.4 | 7 | Code review; a lint if the store crate offers one (R) | |
| ST-06 | File names on disk come from internal identifiers, never from a message or a server's object id. | A 5.3.2; RFC 8474 §8 (object ids are not file names, R for section); RFC 2183 §5 | 16, 26 | Code review; fuzz with hostile names | yes |
| ST-07 | Temporary files go to a private directory, are created exclusively, and are removed when done and at the next start. | TC V3.5 (R for exact rows) | 16, 26 | Test after a crash simulation | |
| ST-08 | Removing an account deletes its data, its keychain entries and its cached files, and revokes its tokens. | A 14.2.7, 14.3.1; RFC 7009 §2; TC V3.5 | 18 | Test: directory and keychain empty after removal | |
| ST-09 | Data is classified (credentials, message content, addresses, metadata, settings) with the protection each gets. | A 14.1.1, 14.1.2, 14.2.4 | 4 | Document review | |
| ST-10 | One account's data is never shown, sent or stored as another's. | Own (replaces A V8) | 14, 18 | Tests with two accounts | |
| ST-11 | Decrypted plaintext of encrypted mail is not written to the plain store or index unless the threat model says so. | RFC 9580 §13.7, RFC 8551 §6 (protection intent); TC V3.3.2; the stage 59 plan of indexing decrypted text conflicts with its own closing rule | 4 (decision), 59, 60 | Search of the store after reading an encrypted message | |
| ST-12 | Core dumps and crash reports do not contain message content or secrets, or are disabled. | TC V3.4.4 (L2); rule 10; P11 interaction | 4 (decision), 12 | Planted crash; inspect what the platform keeps | |
| ST-13 | A secret leaves the keychain only into memory, never into the clipboard, a file or a command line. | TC V3.4.3; M PLATFORM-3 | 18, 17 | Code review | |

#### Input parsing

| ID | Requirement | Source | Stage | Verify | CL |
| --- | --- | --- | --- | --- | --- |
| IN-01 | Every wire format is parsed once, at the edge, by one parser, into typed values; nothing downstream re-parses raw bytes. | P4; A 1.5.3, 2.2.1, 1.1.1 | 5, checklist | Review: each format has one parser module | yes |
| IN-02 | Every size, count, depth and duration taken from input is bounded, and the bound is a named constant with its reason. | P12; A 5.2.1, 13.1.2; RFC 8620 §2 (limits); RFC 9110 §17.5; RFC 6455 §10.4; RFC 7888 | 5, checklist | Tests at bound and bound plus one; fuzzing | yes |
| IN-03 | JSON is parsed as I-JSON: duplicate names, lone surrogates and integers beyond 2^53-1 are rejected, and depth is bounded. | RFC 7493 §2; RFC 8620 §1.3, §1.5; RFC 8259 §4, §9 | 19 | Parser tests | |
| IN-04 | JMAP ids are validated against their grammar before use. | RFC 8620 §1.2 | 19 | Domain-type tests | |
| IN-05 | MIME nesting depth and part counts are bounded; an unknown type, encoding or disposition makes the part an opaque attachment. | RFC 2046 §5.1.2; RFC 2045 §6.4; RFC 2049 §2; RFC 2183 §2.8 | 21 | Fuzzing; tests with deep nesting | |
| IN-06 | Encoded words are decoded only where RFC 2047 permits, never in an addr-spec or parameter; RFC 2231 continuations are bounded; a malformed word does not stop display. | RFC 2047 §5, §6.3; RFC 2231 | 21 | Parser tests | |
| IN-07 | The declared charset is used; there is no charset guessing. | RFC 6657 §5 | 21, 23 | Tests | |
| IN-08 | Every decompression (HTTP content coding, IMAP COMPRESS, archives, images) has a ratio and size limit. | A 5.2.3; RFC 9110 §17.6 | 19, 26, 37 | Tests with bombs | |
| IN-09 | Invalid UTF-8 is rejected or replaced at the edge, and comparisons use NFC; NFKC is not applied to stored text. | RFC 5198 §6; RFC 6532 §3.1, §4 | 5 | Tests | |
| IN-10 | Domain names are processed by UTS #46 non-transitional rules; an `xn--` label that does not round-trip is rejected. | RFC 5891 §5.3, §5.4; UTS #46 §2, §4; RFC 3492 §8 | 5 | Tests against the UTS #46 test file | |
| IN-11 | Server-supplied data is untrusted even from the user's own server: METADATA values, Sieve scripts, INPROGRESS counters, quota and limit values. | RFC 5464 §7; RFC 9661 §5; RFC 9585 §6; RFC 9422 (R for section) | 37, 45 | Fuzzing of response parsers | |
| IN-12 | Recurrence expansion is bounded, VALARMs in third-party data are dropped, and PROCEDURE alarms are ignored. | RFC 8984 §7.1; RFC 9074 §9; RFC 5545 App. A.3; RFC 4791 §11 | 51, 55, 56 | Tests with hostile recurrences | |
| IN-13 | XML is parsed with no external entities, no DTD fetch and a bounded size and depth. | A 1.5.1; RFC 4918 §20.6 | 49 | Parser config review; billion-laughs test | |
| IN-14 | No regular expression that can backtrack without bound runs on untrusted input. | A 1.3.12 | checklist | Review; the regex engine chosen is linear-time (R for any crate) | |
| IN-15 | Every parser of untrusted input has a fuzz target from the stage that writes it. | Rule 22; TC V4.6.6, V4.6.7 | 5, checklist | Fuzz target exists and runs | yes |
| IN-16 | Delivery and disposition reports drive no automatic action unless matched to a message this account sent. | RFC 3464 §4.1 (R for section); RFC 6533 §7; RFC 8098 §6.1 | 21, 61 | Tests with forged reports | |
| IN-17 | URI templates from the server are expanded with every variable percent-encoded, so a name cannot add path, query or fragment. | RFC 8620 §2 (templates); RFC 6570 not held | 16, 19 | Tests with `/`, `?`, `#`, `..` in names | |
| IN-18 | Values the user or a message supplies never reach an IMAP, SMTP, Sieve or shell command except through the protocol's own quoting or literal form. | A 1.2.5, 1.3.11; RFC 9051 §4.3 | 37, 40, 45 | Fuzz the command encoder; review | |

#### Message display

| ID | Requirement | Source | Stage | Verify | CL |
| --- | --- | --- | --- | --- | --- |
| MD-01 | No script interpreter ever meets message content, in the helper, in QML or anywhere else. | Decided; A 1.3.2; RFC 8621 §9.2 | 21, 24, 25 | Dependency review; test messages with script | yes |
| MD-02 | HTML is cleaned by an allow-list sanitiser and drawn only in the confined helper, which has no network and no files. | Decided; RFC 8621 §9.2; A 1.3.1, 1.3.4, 1.3.5, 15.2.5; TC V2.4.2, V2.4.6 | 24, 25 | Stage 24's confinement tests; sanitiser corpus | |
| MD-03 | Remote content is fetched by the parent only when the user asks, without cookies, credentials or Referer, and with no redirect to a non-https URL. | Decided; RFC 8621 §9.2; RFC 9110 §10.1.3; RFC 8058 §3.1 (same idea); A 14.2.3 | 25 | Recorded fetch shows no headers beyond the minimum | |
| MD-04 | `cid:` resolves only within the same message; `mid:`, `message/external-body` and `message/partial` are never resolved or reassembled. | RFC 2392; RFC 2046 §5.2.2, §5.2.3.6 | 25 | Tests | |
| MD-05 | Each MIME part is rendered in isolation; parts are never joined into one document. | RFC 8621 §9.3; RFC 9580 §13.7 (EFAIL) | 23, 25 | Test with a split HTML message | |
| MD-06 | A link shows its real target before it is followed; only `http`, `https` and `mailto` are followed by default; userinfo in an http(s) URL is flagged; `file:` is never offered. | RFC 9110 §4.2.4; RFC 3986 §7.2, §7.4, §7.6; RFC 2369 §5; A 1.2.2, 3.7.3 | 23, 25 | Tests with hostile links | yes |
| MD-07 | The sender's addr-spec is always visible, a Reply-To differing from From is marked, and a duplicate From or Sender is flagged. | RFC 5322 §3.6.2; RFC 6376 §8.15; RFC 8621 §4.1.2.3 | 20, 23 | Interface tests | |
| MD-08 | Addresses and domains failing the UTS #39 e-mail profile or mixing scripts are flagged and shown in a form that reveals the difference. | UTS #39 §3.3, §4, §5; UTS #46 §2.1; RFC 9525 §7.3; RFC 8264 §12.5 | 5 (rules), 20, 23 | Tests with known confusables | |
| MD-09 | Every string from a message is shown with bidirectional isolation, so it cannot reorder the text around it. | UTS #39 §3.3; UAX #9; rule 21 | 11, 20 | Tests with RLO and isolates | yes |
| MD-10 | Text meant as text is never interpreted as markup by a QML item. | A 3.2.2; rule 22 | 11, checklist | qmllint and review of `textFormat` (R for exact property) | yes |
| MD-11 | The `$phishing` keyword shows a warning and disables links and attachments. | RFC 8621 §4.1.1 | 25 | Test | |
| MD-12 | Authentication-Results is ignored unless its authserv-id is the account's own provider; it is never shown as trust, and never read inside an attachment. | RFC 8601 §1.2, §4.1, §7.1, §7.2; RFC 6376 §8.2, §8.6; RFC 9979 §10 | 23 | Tests with forged headers | |
| MD-13 | An attachment is never opened or run automatically; opening one asks first and warns for types the platform would execute. | RFC 2183 §5; RFC 2046 §4.5.1; TC V4.5.3 | 26 | Interface test | |
| MD-14 | A saved attachment's name is the last path component, stripped of controls, bidi controls and reserved device names, and never overwrites an existing file. | RFC 2183 §2.3, §5; RFC 9110 §17.3; A 5.4.2; TC V4.1.5 | 26 | Fuzzing with hostile names; tests on each platform | |
| MD-15 | Image decoding bounds pixel dimensions and memory. | A 5.2.6 | 25 | Test with a pixel flood | |
| MD-16 | Server ALERT text is shown as the server's words, never as the program's, and never before TLS. | RFC 9051 §7.1 | 37 | Interface review | |
| MD-17 | New shares, invitations and organiser claims are shown as untrusted, plainly, and nothing is subscribed to automatically. | RFC 9670 §6; RFC 9610; RFC 5546 §6; RFC 6047 §3 | 47, 54, 55 | Tests | |
| MD-18 | Notifications show the least content by default. | A 14.2.6; M PRIVACY | 32 | Interface review | |
| MD-19 | Search snippets and server-supplied HTML fragments are treated as untrusted markup. | RFC 8621 §5 (SearchSnippet), §6 (htmlSignature) (R for section numbers) | 33 | Tests | |

#### Outgoing mail

| ID | Requirement | Source | Stage | Verify | CL |
| --- | --- | --- | --- | --- | --- |
| OM-01 | A read receipt is never sent without the user's action; when sent, it follows RFC 8098 §2.1 and is sent once per message. | RFC 8098 §2.1, §3.2.6.1, §6.2; RFC 9007 | 28, 29 | Tests of each refusal case | |
| OM-02 | One-click unsubscribe needs the user's consent, posts only to https with no cookies, credentials or redirect, and is offered only when DKIM covers the headers or the provider vouches for it. | RFC 8058 §3.1, §3.2, §4; RFC 9979 §6 | 27 | Recorded POST; tests | |
| OM-03 | A `mailto:` unsubscribe or list action opens a draft the user reviews. | RFC 2369 §5 | 27 | Interface test | |
| OM-04 | Bcc recipients are never revealed to other recipients. | RFC 5322 §3.6.3; RFC 5321 §7.2; RFC 8621 §7.5 | 29, 40 | Recorded submission | |
| OM-05 | A send is never retried automatically unless the program can tell the first attempt failed. | P9; RFC 9110 §9.2.2; RFC 8620 §5.3 | 29, 40 | Tests with a lost response | |
| OM-06 | Outgoing headers carry no local host name, user name or fine-grained version detail; the IMAP ID command sends nothing identifying and can be turned off. | RFC 5322 §3.6.4; RFC 8098 §3.2.1; RFC 2971 §7 | 22, 37 | Recorded message and exchange | |
| OM-07 | A message the user chose to encrypt or sign is never sent without it, including drafts sent later and replies. | Own; RFC 9788 §4; KDE advisory on KMail "send later" bypassing OpenPGP (V, kde.org advisory list) | 59, 60 | Tests | |
| OM-08 | Client rules never auto-reply to automatic mail, lists or a null return path, and at most once per sender per period. | RFC 3834 §2, §5; RFC 8621 §8 | 46 | Tests | |
| OM-09 | Only identities the server allows are used as From. | RFC 8621 §9.6 | 29 | Tests | |

#### Local interfaces

| ID | Requirement | Source | Stage | Verify | CL |
| --- | --- | --- | --- | --- | --- |
| LI-01 | The program listens on no network socket, except the OAuth loopback listener during one flow. | TC V6.2.1, V6.2.2; RFC 8252 §7.3 | checklist, 43 | `lsof` evidence at stage end | yes |
| LI-02 | The second-instance channel accepts only the same user and validates every message as untrusted input. | TC V4.1.7, V6.4.1; M PLATFORM-1 | 17 | Tests from another user; fuzzing | |
| LI-03 | The helper is treated as hostile: everything it returns is validated by the parent, and it cannot ask the parent to open a URL or file. | TC V2.4.2; A 15.2.5 | 24 | Fuzz the parent's side of the channel | |
| LI-04 | A `mailto:` URL or command-line request opens a draft and never sends; attachments named in it need the user's confirmation. | TC V4.5.3; RFC 6068 not held | 17, 61 | Tests | |
| LI-05 | Command-line output of message data strips terminal control sequences. | RFC 5322 §5 | 17 | Tests with escape sequences | yes |
| LI-06 | The QML engine has no network and no file access beyond what the core gives it. | Decided | 10, 11, checklist | Configuration review; test that a remote URL in QML fails | yes |
| LI-07 | Secrets are never passed in a command line or environment variable that other processes can read. | TC V3.4 (R for exact row) | 17 | Review | |

#### Logging and diagnostics

| ID | Requirement | Source | Stage | Verify | CL |
| --- | --- | --- | --- | --- | --- |
| LG-01 | Nothing private is logged or recorded: no message content, addresses, subjects, host names of the user's servers if private, credentials or tokens. | Rule 10; A 16.2.5; TC V3.4.4 | checklist | Diagnostics review; grep of test logs | yes |
| LG-02 | Log fields are identifiers and closed enums only, so no input can inject into a log. | Diagnostics.md; A 16.4.1 | checklist | Review of new `tracing` calls | yes |
| LG-03 | Every logged event is listed in an inventory with its level and fields. | A 16.1.1 | 4, checklist | Document review | |
| LG-04 | TLS and authentication failures are logged with a code. | A 16.3.4; RFC 9110 §4.3.4 (automated clients MUST log) | 19 | Test | |
| LG-05 | Errors shown to the user carry codes and words, never internal detail. | A 16.5.1; rule 9 | 11, 12 | Interface review | |
| LG-06 | Log sharing shows the user exactly what will leave, and nothing leaves without the user's action. | Rule 10; A 14.2.3 | 12 | Interface test | |
| LG-07 | Debug facilities (QML debugger, console subscriber) are absent from release builds. | A 13.4.2 | 10 | Build configuration review | |
| LG-08 | Every outbound connection the program can make is documented, including user-supplied hosts, and there is no telemetry. | A 13.1.1, 14.2.3 | 4, checklist | Document review | yes |
| LG-09 | Recorded exchanges and fixtures hold no real credentials, content or addresses. | Rule 10; rule 6 | checklist | Review of recordings; scrubbing test | yes |
| LG-10 | Failure is closed: an error in a security check refuses, never continues. | A 16.5.3; P11 | checklist | Review | yes |

#### Cryptographic mail

| ID | Requirement | Source | Stage | Verify | CL |
| --- | --- | --- | --- | --- | --- |
| CM-01 | No decrypted data is shown or acted on before its integrity check passes. | RFC 9580 §13.7; RFC 8551 §6 | 59, 60 | EFAIL test corpus (R for any public corpus) | |
| CM-02 | Each signed or encrypted part is treated as a separate origin, and a message with mixed protection is shown as such. | RFC 8551 §6; RFC 9788 §4, §10.2; RFC 8621 §9.3 | 59, 60 | Tests with partly signed messages | |
| CM-03 | Recent signatures made with MD5 or SHA-1 are not accepted; weak keys produce a warning. | RFC 9580 §9.5; RFC 8551 §6 | 59, 60 | Tests | |
| CM-04 | A signature is shown as valid for an address only if the certificate binds that address and it matches From. | RFC 8550 §3; RFC 9788 §4.4.4 (R for subsection) | 60 | Tests | |
| CM-05 | S/MIME certificates are checked for revocation and the e-mail protection key usage, with a policy for network fetches that a message can trigger. | RFC 8550 §4.1, §4.4.4, §6 | 60 | Tests; decision recorded | |
| CM-06 | A server's claim that a signature verified is never shown as verification; the client verifies locally. | RFC 9219 §6 | 60 | Tests | |
| CM-07 | Header protection follows RFC 9788: replies use the protected values, and confidentiality is never shown as higher than it is. | RFC 9788 §4, §9.1, §10.2 | 59, 60 | Tests | |
| CM-08 | Decompression and certificate processing inside a message are bounded. | RFC 9580 §13 (R for subsection); RFC 5652 §14 | 59, 60 | Fuzzing | |
| CM-09 | The interface does not rely on users comparing fingerprints by eye. | RFC 9580 §13.6 | 59 | Interface review | |
| CM-10 | An S/MIME-signed invitation's signer is matched to the organiser, and a sender who stops signing is flagged. | RFC 6047 §3 | 55, 60 | Tests | |

#### Updates and distribution

| ID | Requirement | Source | Stage | Verify | CL |
| --- | --- | --- | --- | --- | --- |
| UP-01 | Releases are signed and published with checksums, and how to verify them is documented. | TC V2.3 (R for exact rows) | 67 | Release review | |
| UP-02 | The program does not download or install code itself; updates come through the platform's package channel or a signed installer. | TC V2.3.4 (asks for pinning if the program downloads updates: avoided by not downloading) | 67 | Review | |
| UP-03 | Vulnerable dependencies have stated remediation times, and none is shipped past its time. | A 15.1.1, 15.2.1 | 4 (policy), checklist | `cargo deny` advisories in the gate (already present, R) | yes |
| UP-04 | No test-support code is in the shipped dependency graph. | A 15.2.3; decided (test transport) | checklist | `deny.shipped.toml` check (already present) | yes |
| UP-05 | `SECURITY.md` states supported versions and the private reporting channel. | GitHub docs; OpenSSF guide | 4 | File review | |
| UP-06 | Every cryptographic algorithm and library in use is listed in one inventory. | A 11.1.2, 11.2.1 | 4, checklist | `Security_Primitives.md` review | |
| UP-07 | Every unguessable value (state, PKCE verifier, nonce, temporary name) comes from the CSPRNG. | A 11.5.1; RFC 7636 §7.1 | 14, 43 | Code review | |

#### The short review checklist (rows marked "yes")

TR-01, TR-04, TR-09, TR-10, AU-01, AU-12, ST-01, ST-02, ST-04, ST-06, IN-01, IN-02, IN-15, MD-01,
MD-06, MD-09, MD-10, LI-01, LI-05, LI-06, LG-01, LG-02, LG-08, LG-09, LG-10, UP-03, UP-04. As
questions a reviewer asks at a stage's end: Does anything new connect, and is it TLS with OS trust
and no override? Does anything new authenticate, and only after TLS? Does anything new store a
secret, or create a file? Does anything new parse input, once, bounded, fuzzed? Does anything new
show message text, isolated and never as markup or script? Does anything new listen, log, record
or leave the machine? Does anything new enter the shipped graph? (The list has 27 rows; I would
merge TR-09 into TR-10 and ST-04 into ST-01 to keep it at about 24.)

### 2.4 `SECURITY.md`

What current practice says:

- GitHub shows a repository's `SECURITY.md` on its Security tab and suggests two contents: the
  supported versions and how to report (V, docs.github.com, "Adding a security policy to your
  repository"). It reads the file from the root, `docs/` or `.github/` (R). Private vulnerability
  reporting is a separate switch for a public repository: the reporter opens a draft advisory only
  maintainers see, and it can become the published advisory (V); requesting a CVE from that page
  is R.
- The OpenSSF guide (V, CC-BY-4.0, updated 2026-08-19) has three short policy templates (e-mail
  intake, GitHub's security policy, other intake systems). Each says where to report, what to
  include, when a reply comes (three working days in the template) and the disclosure timeline (90
  days in the template).
- disclose.io's terms (V, CC0-1.0) are safe-harbour language for organisations that run services.
  For a program that runs only on the user's machine, one good-faith paragraph says what matters.
- RFC 9116 is for a web site; not held, not needed until a site exists.
- rustls's `SECURITY.md` (V): supported versions by a date rule, reports through GitHub's private
  advisory form, then fix, backport and RustSec advisory, and a threat model saying what is not a
  security bug. KDE (V): one address, a policy page, advisories on its site.

Proposed outline, about one screen:

1. **Supported versions.** Before 1.0: the newest commit on `main` and the newest pre-release.
   From 1.0: the newest release, with a stated rule for older ones.
2. **Reporting.** The private channel, what to include, and a request not to open a public issue.
   The kinds of channel:
   - GitHub private vulnerability reporting. For: no address to publish, the report becomes the
     advisory, reporters know it. Against: needs a GitHub account; intake depends on GitHub.
   - A project e-mail alias. For: no account needed; survives a move from GitHub. Against: an
     address to keep and filter; no confidentiality unless an encryption key is published and
     kept.
   - Both, GitHub first: what the OpenSSF templates allow and what rustls-like projects do (V for
     rustls's GitHub-first form; R that "both" is common).
3. **What happens next.** Acknowledgement within a number of days a one-person project can keep;
   a fix; an advisory in GitHub's database and, for a published crate, RustSec; credit if wanted; a
   default disclosure deadline (90 days is the common default).
4. **Scope.** In: the program, the HTML helper, the command line, the build and release workflows.
   Out, with where to go: Qt, the KDE libraries and other upstream code (report upstream), the
   user's mail servers, and what the threat model states as not defended (another program running
   as the same user).
5. **Good faith.** Research on one's own installation and accounts is welcome; do not test against
   other people's accounts or servers.

## 3. Reasoning per decision

### 3.1 Trust from the operating system only, with no exceptions and no pinning

**Supporting text.** RFC 8314 §5.2: the default minimum confidentiality level "MUST require
successful validation of the server's certificate", a client "SHOULD NOT" let users "easily" click
through, and an unvalidated session MUST NOT count as meeting the level. RFC 9525 §6.6: automated
clients "MUST NOT disable this security control by default". RFC 4954 §14 and RFC 5804 §2.1.1
forbid PLAIN after a failed check; RFC 6638 §11 requires verified TLS for scheduling. TC V4.5.2
(L1): no workflow requires bypassing certificate warnings. MASVS-NETWORK-2 limits pinning to
"remote endpoints under the developer's control"; a mail client's servers are the user's.

**Text that permits more, and the strongest alternative.** RFC 9525 §6.6 lets a client "give
advanced users the option of proceeding" with the whole path shown. RFC 9110 §4.3.4 says a user
agent "MUST either obtain confirmation from the user ... or terminate". RFC 5804 §2.2.1 and RFC 3501
§11.1 (superseded by RFC 9051) allow continuing on a mismatch. RFC 7817 §4.1 and §5.1 assume manual
confirmation and pin lists exist for hosted domains. RFC 8314 §5.4 allows pinning, but only at
account set-up, per account, undoable, never after a failure on an existing account, and never
shown as secure. The strongest alternative is RFC 8314 §5.4's set-up-time pin, for self-hosters
with self-signed certificates. Its cost: a second trust path to test and explain, and the users it
helps can install their authority in the OS store, which is what the decision says.

**Text that asks for more.** TC V5.6.3 (L2) asks for pinning to "known backend services", and
V2.3.4 (L2) for pinned update downloads. Neither fits: zganda has no backend of its own, and
UP-02 avoids downloading updates. Record both as not applicable, with the reason, so a reviewer
using TCASVS does not read them as gaps.

**Revocation, which is not met.** RFC 9325 §7.5 requires a strategy to distrust revoked
certificates (and acknowledges soft-fail practice); RFC 6750 §5.2 says the client MUST check the
CRL for bearer-token endpoints; TC V5.6.2 (L1) asks for revocation checks. `rustls-platform-
verifier` on Linux: "Revocation Support: No"; trust store read once at start-up; all roots treated
equally (V, README). On macOS and Windows the OS verifier checks revocation (V, same README). The
options are: accept and state it (Linux's own TLS stacks mostly do not check either, R); add CRL
checking through rustls's own CRL support with CRLite-like data (R; no such source is installed by
the OS); or require OCSP stapling where offered (R for rustls support). This is the developer's
choice; the report recommends stating it in the threat model and revisiting at stage 66.

### 3.2 No cleartext

**Supporting.** RFC 9325 §3.2 strict policy "forbids use of plaintext in the absence of a
negotiated TLS channel"; RFC 6186 §6 and RFC 6764 §8 forbid using non-TLS service records once the
user asked for TLS; RFC 7628 §3 (OAUTHBEARER) and RFC 6749 §10.8 forbid tokens in the clear; RFC
8314 §4 and App. A call cleartext obsolete. ASVS 12.2.1 and 12.3.1.

**Asking for less.** RFC 8314 §5.2 says a client MAY let the user disable the minimum level, with
a warning. RFC 3207 §6 offers "TLS when possible". RFC 5804 has no implicit-TLS port, so
ManageSieve is STARTTLS only. None requires a cleartext setting.

**Strongest alternative and cost.** A cleartext setting limited to loopback, for local bridges
(Proton Bridge, DavMail and similar, which serve IMAP and SMTP on localhost, often with a
self-signed certificate: R). Without it, such a bridge works only if its certificate is installed
in the OS store, or if it offers TLS with a certificate the OS trusts. The cost of the alternative
is a second path through the transport and an exception to "no setting". Pitfall to document at
stage 44: name the bridges and how each is set up.

### 3.3 STARTTLS only where it must succeed

**Supporting, nearly word for word.** RFC 8314 §5.2: a client requiring TLS "MUST NOT attempt to
perform any operation other than capability discovery, or STARTTLS" first. RFC 9051 §6.2.1 and RFC
3207 §4.2: discard capabilities and everything learned before TLS. RFC 9051 §11.3: ignore all but
capability and status responses before authentication. RFC 9325 §3.2: implicit TLS MUST be
preferred. Poddebniak et al. 2021 (R) found response injection and buffering bugs in many clients
and concluded STARTTLS should be avoided.

**Asking for more.** RFC 8314 §5: a client SHOULD detect when TLS becomes available and offer an
upgrade, and RFC 3207 §6 lets a client remember a peer's TLS support. With no cleartext both are
moot; say so. RFC 8314 §5's indicator SHOULD is treated in TR-20.

### 3.4 Plain store; secrets in the keychain

**Supporting.** RFC 6749 §10.3 and §10.4: tokens MUST be kept confidential in transit and storage.
TC V3.3.1, V3.3.3 and V5.5.3 ask for the OS secure store. MASVS-STORAGE-1. No held RFC prescribes a
storage mechanism.

**Asking for more.** TC V3.2.5 (L1): local databases "where supported, use database-level
encryption". TC V3.3.2 (L1): regulated private data encrypted at rest. TC V3.4.2 (L2): lock
secret memory against swapping. TC V3.4.3 (L1): clear the clipboard. TC V3.4.4 (L2): crash dumps
without sensitive data. TC V3.5.x (L1): temporary files and clean-up on logout.

**The strongest alternative** is an encrypted database (SQLCipher-style, R) with its key in the
keychain. It defends against a copied data directory (backups, a stolen disk without OS
encryption, another user with read access through a mistake) and meets TC V3.2.5. Its costs: a
dependency, a migration story from stage 35, slower reads on the million-message fixture,
attachments and the index outside the database still plain unless each is encrypted, and no
defence against the same-user attacker the threat model already concedes. OS disk encryption gives
most of the benefit for a lost machine. I would record the departure, not change the decision, but
the developer should see TCASVS asks for it at L1.

**Not answered by anything decided.** Crash dumps (ST-12) and decrypted plaintext of encrypted
mail in the plain index (ST-11, stage 59). Both need a decision in the threat model.

### 3.5 Remote content only on request

**Supporting.** RFC 8621 §9.2 (no remote content by default; leaks IP, read time, cookies); RFC
9073 §9.1 and RFC 7986 §7 (no automatic fetch of linked resources); RFC 8984 §7.3 and RFC 9553 §4;
RFC 2046 §5.2.3.6 (external-body needs explicit permission); RFC 6350 §9 (vCard URIs not fetched
automatically); ASVS 14.2.3.

**Against.** RFC 4791 §8.5.2 says CalDAV clients MUST support downloading `http` and `https`
attachments. Downloading on the user's request satisfies both. RFC 8550 §6 notes that fetching a
certificate's CRL or AIA can tell the sender the message was read: CM-05 needs a fetch policy.

### 3.6 The bar: ASVS L2 and TCASVS L1 plus chosen L2

The alternative is TCASVS L2 in full. It adds pinning (rejected above), mlock, and more
tamper-resistance work that open source cannot use; meeting it would mean departures in any case.
ASVS L3 in full adds controls mostly about servers. Taking named L2 and L3 rows keeps the list to
what can be verified.

## 4. Conflicts, pitfalls, unmeasured, choices, sources

### 4.1 Conflicts with the project's rules

- **P11 against ASVS 16.5.4.** ASVS asks for a last-resort handler that keeps the program running;
  P11 stops it. Record as a departure. P11 also bears on ST-12 (core dumps).
- **Rule 2.** Nothing proposed needs a script of our own; checks are the tools already in the gate
  (`cargo deny`, the shipped-graph check, qmllint, fuzz targets). TR-04's "no override path" and
  LI-01's "no listening socket" are review items, not scripts.
- **Rule 3.** Several rows imply a library at a later stage (an HTML sanitiser, UTS #39 confusable
  data, an IDNA library, an XML parser, OpenPGP and S/MIME libraries). None is proposed here; each
  is that stage's choice for the developer.
- **Licences.** ASVS, TCASVS and MASVS are CC-BY-SA-4.0; cite by identifier and paraphrase (§2.1).

### 4.2 Conflicts between the held standards, and how the rows resolve them

| Topic | Says one thing | Says another | Row follows |
| --- | --- | --- | --- |
| CN matching | RFC 7817 §3 allows CN-ID | RFC 9525 §2, RFC 9110 §4.3.4 forbid it | RFC 9525 (TR-06) |
| TLS floor | RFC 8314 §5, RFC 6750 §5.2, RFC 7009 accept 1.0 or 1.1 | RFC 8996, RFC 9325 §3.1.1 forbid them | RFC 8996 (TR-02) |
| DHE suites | RFC 9051 §11.1 recommends `TLS_DHE_RSA_*` | RFC 9325 §4.1 SHOULD NOT for TLS 1.2 | RFC 9325 (TR-03) |
| Revocation | RFC 6750 §5.2, RFC 8550 §4.1 MUST check | RFC 9325 §7.5 accepts soft-fail with a strategy | A stated strategy (TR-14) |
| Channel binding | RFC 5802 uses tls-unique | RFC 9846 App. C.5: undefined on TLS 1.3; RFC 9266 not held | No channel binding claimed (AU-05) |
| OIDC discovery | RFC 7628 §3.2.2 lets the server suggest it | RFC 8414 §3.3, RFC 9700 §4.9.1 bind the issuer | Bind (AU-09) |
| Certificate override | RFC 9525 §6.6, RFC 9110 §4.3.4, RFC 5804 §2.2.1 permit | RFC 8314 §5.2 to §5.4 restrict | Neither: none at all (TR-04) |
| Compression | RFC 4978 prefers TLS compression | RFC 9325 §3.3 forbids TLS compression; RFC 9110 §17.6 | TR-21 |
| External attachments | RFC 4791 §8.5.2 MUST support download | RFC 9073 §9.1, RFC 7986 §7 no automatic fetch | Download on request (MD-03) |

### 4.3 Standards with security weight that the project does not hold

TLS and identity: RFC 9266 (tls-exporter), RFC 5929, RFC 7627 (extended master secret, which RFC
9325 §3.5 requires), RFC 5746, RFC 7301 (ALPN), RFC 7457, RFC 6960 (OCSP), RFC 6797 (HSTS), RFC
9162 (CT), RFC 6698 and RFC 7673 (DANE), RFC 8305 (Happy Eyeballs, relevant to TR-13), RFC 2595
(superseded). OAuth: RFC 9207 (`iss`, needed by AU-08), RFC 7591, RFC 8705, RFC 9449 (DPoP), RFC
8707, RFC 9068, RFC 9728, RFC 8628, RFC 6819. JMAP and web: RFC 6570 (URI templates, IN-17), RFC
9457, RFC 8030, RFC 8291 and RFC 8188 (Web Push encryption, required by RFC 8620 §8.7 for a
third-party push service), RFC 9111, RFC 6265, RFC 7578 (the one-click POST body). Mail
authentication: RFC 7489 (DMARC), RFC 7208, RFC 8301, RFC 8463, RFC 8617 (ARC), RFC 8616.
Message and text: RFC 2557 (MHTML `Content-Location`, an external-fetch trigger), RFC 6068
(`mailto:`, needed by LI-04 and stage 61), RFC 3629, RFC 6530, RFC 3987, RFC 8265 (PRECIS
profiles), RFC 4013, RFC 8398 (internationalised addresses in certificates, CM-04), RFC 3503.
Message crypto: RFC 9787 (cited by RFC 9788), RFC 5083. Unicode: UTR #36, UAX #24, UAX #31.
Server-side only, not needed: RFC 8461, RFC 8460, RFC 7672, RFC 9091. Not held but replaced by a
held document: RFC 6125 (RFC 9525), RFC 7525 (RFC 9325), RFC 5246 and RFC 8446 (RFC 9846; RFC 8446
is held), RFC 3798 (RFC 8098), RFC 7540 (RFC 9113). Non-RFC texts RFC 8621 §9.2 relies on: the HTML
iframe sandbox, CSP Level 3, Referrer Policy, Fetch, and the EventSource specification.

The ones I would add to `references/standards.toml` first: RFC 9207, RFC 6068, RFC 6570, RFC 9266,
RFC 8291 with RFC 8030 and RFC 8188, RFC 7489, RFC 8398, RFC 2557, UTR #36.

### 4.4 Pitfalls

- A fact-gathering helper listed RFC 3834 and RFC 6764 as not held; both are held (`message/` and
  `dav/`, V).
- The held RFC 9525 replaces its reference labels with `[VERIFY]` (V). Cite section numbers, not
  reference labels, from it.
- RFC 8314 is in `smtp/`, not `security/` (V); someone looking for the TLS policy in `security/`
  will miss it.
- RFC 9846 obsoletes RFC 8446 and RFC 5246 and adds requirements for TLS 1.2 implementations (V,
  held file); rows cite it rather than RFC 8446.
- `rustls-platform-verifier` reads the Linux trust store once (TR-23); a user who installs a
  private authority must restart.
- UTS #39 skeletons are not stable across Unicode versions (V, §4): never persist them.
- RFC 8601 §4.1 and §7.1 say not to interpret Authentication-Results by default and to start with an
  empty trust list; JMAP servers can supply the field, but only the account's own authserv-id
  counts (MD-12).

### 4.5 What is unmeasured

- Whether the EFAIL and STARTTLS attack corpora are public and usable as test fixtures (R).
- What each platform keeps on a crash (core dumps on Linux distributions, crash reports on macOS):
  needs a planted crash on each, which this research did not run.
- Whether rustls offers a CRL or OCSP path that could close TR-14 on Linux (R).
- How the confined helper's limits interact with MD-15 (pixel floods) and IN-08: stage 24.

### 4.6 Choices that are the developer's

1. The revocation strategy on Linux (TR-14).
2. Whether crash dumps are disabled, filtered or left to the platform (ST-12).
3. Whether decrypted plaintext of encrypted mail may enter the plain index (ST-11).
4. Whether to record TCASVS V3.2.5 and V3.3.2 as departures (my recommendation) or encrypt the
   store.
5. Whether a security indicator exists at all, given one level (TR-20).
6. Whether IMAP COMPRESS is supported (TR-21).
7. Whether a loopback-only cleartext path is offered for local bridges (§3.2; my recommendation is
   no, with documentation).
8. Which reporting channel `SECURITY.md` names (§2.4).
9. Which standards to add to `references/standards.toml` (§4.3).
10. The bar itself: ASVS L2 for applicable chapters, TCASVS L1 plus chosen L2.

### 4.7 Sources

Held standards (V, read today by me or the helpers, notes in the scratch directory):
`references/ref-standards/rfc/` folders `smtp/`, `imap/`, `sieve/`, `dav/`, `jmap/`, `web/`,
`message/`, `security/`, `auth/`, `text/`, `naming/`; `references/ref-standards/unicode/` (UTS #39
rev. 34, UTS #46 rev. 36, UAX #9, UAX #15). Helper notes:
`/private/tmp/claude-501/s/037488178697/scratchpad/s4/standards/rfc-security-auth.md`,
`rfc-imap-smtp-sieve-dav.md`, `rfc-jmap-web-message.md` in the same directory.

OWASP (V, downloaded to the scratch directory and read):

- ASVS 5.0.0: https://github.com/OWASP/ASVS, tag `v5.0.0_release`.
- Thick Client ASVS 5.0.2: the OWASP TCASVS repository on GitHub (tags and changelog).
- MASVS 2.1.0: https://github.com/OWASP/masvs, tag `v2.1.0`, `controls/*.md`.
- Desktop App Security Top 10: https://owasp.org/www-project-desktop-app-security-top-10/ and its
  repository.
- Thick Client Security Testing Guide repository (archived).

Other (V unless marked):

- rustls-platform-verifier README: https://github.com/rustls/rustls-platform-verifier
- rustls `SECURITY.md`: https://github.com/rustls/rustls/blob/main/SECURITY.md
- secrecy README: https://github.com/iqlusioninc/crates/tree/main/secrecy
- OpenSSF guide: https://github.com/ossf/oss-vulnerability-guide
- disclose.io terms: https://github.com/disclose/dioterms
- GitHub: "Adding a security policy to your repository" and "Configuring private vulnerability
  reporting for a repository", docs.github.com
- KDE: https://kde.org/info/security/ and its advisory list
- Poddebniak et al., "Why TLS is better without STARTTLS", USENIX Security 2021 (R, search snippet)
- Poddebniak et al., "Efail", USENIX Security 2018 (R, cited through RFC 8621 §9.3)

Project files read: `docs/superpowers/research/stage-04/BRIEF.md`, `ARCHITECTURE.md` (§2, §11,
§13, §14, §16, §17), the umbrella specification (§4, §5, §6), `docs/Security_Primitives.md`,
`docs/Diagnostics.md`, `docs/STANDARDS.md`, `docs/DEPENDENCIES.md` (security and diagnostics rows).
