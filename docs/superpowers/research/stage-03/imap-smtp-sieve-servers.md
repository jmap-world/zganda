# Test servers for IMAP, SMTP submission and ManageSieve

Researched 2026-12-09 on the macOS host (Darwin 25.6.0, arm64) with OrbStack Docker. Compose project `zg3b`, ports 127.0.0.1:21100-21199. Scratch: `/private/tmp/claude-501/s/037488178697/scratchpad/stage3/imap/`. It holds every transcript named below and may be cleared.

Marks: **V** verified (command run today, file or page read). **R** recalled, unchecked. An unmarked claim is V from section 4.

## 1. What I would propose

| Protocol | Beside Stalwart | Why |
| --- | --- | --- |
| IMAP | **Dovecot 2.4.5** | Most deployed, independent of Stalwart, native arm64, ready in 0.7 s, `imaptest` 0 of 74 groups failing |
| IMAP | **Cyrus** (test-server image) | Second independent C codebase; the only candidate with OBJECTID, EMAILID and THREADID |
| IMAP, SMTP, ManageSieve | **James 3.9.1** (arm64 image of the JMAP researcher) | Already wanted; third codebase (Java); weakest on RFC 7162 |
| IMAP, SMTP | **mox** `localserve` (optional) | Strict, IMAP4rev2, ready in 0.5 s, loops all mail back to itself |
| SMTP submission | **Dovecot submission** into a **Mailpit** sink | One image for IMAP, submission and ManageSieve; the sink makes "nothing leaves" checkable |
| ManageSieve | **Dovecot Pigeonhole**, then **Cyrus `timsieved`** | Two real RFC 5804 servers with different Sieve extension sets. James is a weak third |

How a programmer meets them, shaped on the `jmap-client` set-up:

```text
just servers-up dovecot     # profile "dovecot": dovecot + sink, seed, probe
just servers-up             # every profile, seed, probe
just servers-reset cyrus    # down -v, up, seed
just servers-status | servers-logs dovecot
cat build/servers/dovecot.json   # addresses, ports, users
```

- **Structure:** one Compose file with a service and profile per server, driven by one Bun script. Each image is pinned by digest, with the tag in a comment.
- **Readiness:** the seed step waits for the protocol greeting, not the port. A probe refuses to start live tests if the greeting or login fails.
- **Compose check:** `merged/compose.yaml` parses under `docker compose config`. I only ever started the servers as separate files.

Pins (V, read from the registries today):

```yaml
dovecot: dovecot/dovecot@sha256:6b9904b24238f93539a54e409a0b93afe19fe03775844102a17b45a79e2d4ff5   # 2.4.5
sink:    axllent/mailpit@sha256:1c0beb8db617aa61841cfcbb166529a6c246f606059038e3b0bf08d609fbfb3d    # v1.34.1
cyrus:   ghcr.io/cyrusimap/cyrus-docker-test-server@sha256:41454bbd1501a1400f318b03d80cd49269ebf706b607182817d1677c1a923325
mox:     r.xmox.nl/mox@sha256:8889e7b48fdd5b0b07b51dd11a6d06536334ec442652f2ffb1e1df3a9d45074e     # v0.0.17
```

Beyond the `jmap-client` model, the set-up needs:
- a self-made certificate (one `openssl` call);
- a sink on an `internal: true` network per server;
- four different seed protocols (section 3, decision 7);
- an answer for reaching the servers from `zganda-linux`, which they cannot be as published (4.8).

## 2. The field

"12 m" means stable releases in the 12 months to 2026-12-09.

| Server | Latest (date) | 12 m | Licence | Image, arm64, size | IMAP | Submission | ManageSieve | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Dovecot CE | 2.4.5 (2026-08-28; image rebuilt 2026-11-30) | 3 | MIT and LGPL-2.1 (R; GitHub says NOASSERTION) | `dovecot/dovecot`, project, amd64+arm64, 62.5 MB compressed, 289 MB on disk | yes | yes, needs an SMTP relay | yes (Pigeonhole 2.4.5) | **Propose** |
| Cyrus IMAP | 3.12.5 stable (2026-11-17); 3.14.0-beta1 (2026-12-01) | 9 | BSD-style | `ghcr.io/cyrusimap/cyrus-docker-test-server`, project, amd64+arm64, 577 MB; tags `latest`, `master`, `bookworm`, `trixie` only | yes | bundled Postfix 3.10.13 | yes (`timsieved`) | **Propose** for IMAP and Sieve; SMTP did not authenticate |
| Apache James | 3.9.1 (Docker Hub 2026-10-05) | 0 GitHub releases | Apache-2.0 | `apache/james:memory-3.9.1` is **amd64 only**; arm64 build by the JMAP researcher, 750 MB | yes (rev1) | yes | yes, off by default | **Propose**; weakest conformance |
| mox | v0.0.17 (2026-08-19) | 2 | MIT | `r.xmox.nl/mox`, six platforms, 65 MB | yes (rev2) | yes | no | **Optional** |
| Postfix | 3.11.8 (2026-11-22) | many | IPL/EPL (R) | no official image | no | yes | no | Reject alone: needs SASL from Dovecot or Cyrus |
| Exim | 4.100.3 (about 2026-11-25) | several | GPL (R) | none (R) | no (R) | yes | no | Reject, same reason; GitHub mirror archived |
| Courier-IMAP | 6.0.8 (errata 2026-10-01) | few | GPL (R) | none (R) | yes | no | not checked | Reject: no image, little extra over Dovecot and Cyrus |
| maddy | v0.9.8 (2026-11-19) | 10 | GPL-3.0 | `foxcpp/maddy`, amd64+arm64 | yes, "beta" in its README | yes | no | Reject; not trialled |
| docker-mailserver | v17.0.0 (2026-11-05) | 3 | MIT | ghcr, amd64+arm64 | its Dovecot | its Postfix | its Dovecot | Not trialled; heavy, Dovecot not independent |
| OpenSMTPD | 7.9.0p0 (2026-09-13) | 2 | ISC (R) | none checked | no (R) | yes | no | Reject |
| Stalwart | v1.2.4 (2026-12-07) | 45 | AGPL or commercial (R) | project, arm64 | yes | yes | yes | The reference; not my area |

**Fakes, not real servers.**
- GreenMail (release-2.1.17, Apache-2.0, `greenmail/standalone` on amd64 and arm64) is a Java test double. I do not propose it.
- Mailpit (v1.34.1, MIT) is an SMTP sink. I use it only as the sink. The Cyrus image already runs it inside.
- mox `localserve` is a real server in test mode.

**Tools.**

| Tool | Version | Maintained | Packaging | Licence | Result |
| --- | --- | --- | --- | --- | --- |
| `curl` | 8.23.0 | yes | macOS, Linux | curl | Authenticated submission with `--cacert` worked |
| `openssl s_client` | 4.1.1 | yes | macOS, Linux | Apache-2.0 | Greetings, `-starttls imap/smtp/sieve`, raw sessions |
| `swaks` | 20240103.0 | Debian package | Homebrew and Debian | GPL-2.0+ | One verified-TLS submission worked |
| `sieve-connect` | 0.90 | Debian package | **no Homebrew formula** | BSD-style (R) | `--list` and `--upload` worked on Dovecot; stalled on James after STARTTLS |
| `imaptest` | 2.4.5 tag, pushed 2026-12-01 | Dovecot project | `dovecot/imaptest` image (amd64+arm64, 189 MB), no formula | MIT (read) | 74 scripted groups against three servers |
| `doveadm` | in the Dovecot image | yes | image only | MIT and LGPL (R) | `mailbox status`, `expunge`, `sieve list` via `docker exec` |

## 3. Reasoning per decision

1. **Dovecot first.**
   - The project publishes the image itself, it starts in 0.7 s, and it passed all 74 `imaptest` groups. IMAP, submission and ManageSieve share one container.
   - The strongest alternative is Cyrus alone, because it has OBJECTID. But its image has no TLS, a broken submission side and a master snapshot as its version. Dovecot lacks OBJECTID, so the client cannot use `EMAILID` on it, which is a reason to keep Cyrus beside it.
2. **mox as an optional third.**
   - `localserve` writes its own config, certificate and one account, and delivers every submission back to itself (its help says "always connecting to itself"). It is strict: the generated config has `Pedantic: true`.
   - Recipient local parts `temperror`, `permerror`, `4xx`, `5xx` and `timeout` inject SMTP failures.
   - Against it: 2 releases in 12 months, no OBJECTID, no ManageSieve, one fixed account `mox@localhost` (more accounts need config edits I did not try), and password-printing logs.
3. **Cyrus is a snapshot, not a release.**
   - `ID` answers `3.13.8-650-g373ea661b`, and the Dockerfile runs `cyd clone` and `cyd build` at the branch head.
   - The registry has only moving tags. A digest pins a snapshot, and Renovate would move the development head.
   - The alternative is a self-built release image via `ghcr.io/cyrusimap/cyrus-docker:trixie`. I did not try it, so its cost is unmeasured.
   - Each recorded exchange should name the `ID` string.
4. **A sink is required, and Mailpit does the job.**
   - Dovecot's documentation says submission "REQUIRES proxying to an external relay SMTP submission server". It relays by SMTP only, not LMTP.
   - The alternative is Postfix delivering to Dovecot LMTP, so a test can read its own sent mail from the recipient's INBOX. It is more realistic, one more image, and unmeasured.
   - Mailpit needs the developer's approval under rule 3.
5. **Pin by digest, tag in a comment.** Whether Renovate moves such pins is R.
6. **Readiness is the protocol greeting.** Warm timings: Dovecot 0.7 s, mox 0.5 s, James 2.7 s, Cyrus 8.9 s.
7. **Against the `jmap-client` model** (read: `docker-compose.yml`, `seed-cyrus.sh`, `require-live-targets.sh`, `justfile`).

   Keep:
   - one Compose file with a profile per server;
   - up, down, reset, status and logs recipes, and the same for all servers;
   - a seed script per server that polls until ready and writes the address and credentials;
   - a probe that refuses to run against a silent server (its reason is sound: stale files give one DNS failure per test);
   - exchanges captured per server, naming the release.

   Change:
   - Drop the development container: addresses are `127.0.0.1:<port>` in our range, not Compose hostnames.
   - Drop emulation: remove `platform: linux/amd64`. The old Cyrus 3.12.2 amd64 pin becomes a different Cyrus (3.13 snapshot), so every old Cyrus fact was rechecked.
   - Write addresses as JSON in `build/`, not `/tmp/*.sh`.
   - Use TypeScript on Bun: `Bun.connect` for greetings, `fetch` for Cyrus `PUT /api/<user>` and James WebAdmin, `docker exec` for `doveadm`. No dependency is needed.
   - Add four seed protocols: Dovecot a passwd file with lazy mailboxes; Cyrus an HTTP PUT; James WebAdmin with a pinned password; mox a fixed account.
   - Reset is not uniform. Use `down -v` for all, plus a cheap per-account reset: Cyrus `DELETE`+`PUT` 0.5 s, James `DELETE /users/<u>/mailboxes` 17 ms, Dovecot `doveadm expunge`.
   - Add a sink and a certificate per set-up.

## 4. What the trials said

Times are wall time on this machine. Images were pre-pulled unless stated.

### 4.1 Images

`images-before.txt` was saved before pulling (311 lines); 65 GB was free. `docker manifest inspect` answered `denied` for Docker Hub here, but `docker buildx imagetools inspect` worked.

| Image | Platforms | Pull | On disk |
| --- | --- | --- | --- |
| `dovecot/dovecot:2.4.5` | amd64, arm64 | 11.6 s | 289 MB |
| `ghcr.io/cyrusimap/cyrus-docker-test-server:latest` | amd64, arm64 | 1 min 48 s | 577 MB |
| `axllent/mailpit` | 386, amd64, arm64 | under 30 s | 61.6 MB |
| `r.xmox.nl/mox` | 386, amd64, arm/v7, arm64, ppc64le, s390x | under 30 s | 65 MB |
| `dovecot/imaptest` | amd64, arm64 | under 30 s | 189 MB |
| `apache/james` 3.9.1 | amd64 only (tag list) | not pulled | |
| `zg3a-james:3.9.1-arm64` | arm64, the JMAP researcher's | used, not pulled | 750 MB |

I removed everything I pulled or built except the James image, which is not mine. My images came to about 1.2 GB, under the 6 GB budget.

### 4.2 Dovecot 2.4.5

Set-up, in `dovecot/`:

```text
# auth.conf: replaces the image's, keeping its import_environment block
passdb passwd-file { passwd_file_path = /etc/dovecot/users  default_password_scheme = plain }
userdb static { fields { home = /srv/vmail/%{user} } }
# users: alice@example.test:{PLAIN}secret   bob@example.test:{PLAIN}secret
# zg.conf
auth_allow_cleartext = yes
auth_mechanisms = plain login
hostname = dovecot.test
submission_relay_host = sink      # 2.4.5 name; renamed in 2.4.6 (pre-release docs)
submission_relay_port = 1025
sieve_script personal { driver = file  path = ~/sieve  active_path = ~/.dovecot.sieve }
```

- **Certificate:** `openssl req -x509 -newkey rsa:2048 -nodes -days 30 -subj /CN=localhost -addext subjectAltName=DNS:localhost,DNS:dovecot,IP:127.0.0.1`, mounted at `/etc/dovecot/ssl/tls.{crt,key}`.
- **Pitfall:** mounting a directory over `conf.d` hid the image's `mail.conf`, and the separator became `~` (`* LIST (\HasNoChildren) "~" INBOX`). Mount single files instead.
- **Failures on the way:** `auth: Fatal: No passdbs specified` and `User ... is missing userdb info`. Neither survives the final set-up.
- **Ports** in the rootless image: IMAP 31143, IMAPS 31993, submission 31587, submissions 31465, ManageSieve 34190.
- **Start and reset:** `down -v` 0.7 s; `up -d` to IMAP greeting 0.7 s. `doveadm expunge -u alice@example.test mailbox INBOX all` emptied the box. `doveadm sieve list` gave `trial ACTIVE`.

IMAP session over implicit TLS: `CAPABILITY`, `LOGIN`, `ENABLE CONDSTORE QRESYNC`, `LIST ... RETURN (SPECIAL-USE STATUS ...)`, `APPEND`, `SELECT INBOX (CONDSTORE)`, `UID FETCH`.
- `a2 OK Logged in`.
- LIST returned Drafts, Junk, Sent, Trash and INBOX with the special-use flags, and no Archive.
- `a6 OK [APPENDUID 1796799082 1]`.
- `[HIGHESTMODSEQ 2]`, then `* 1 FETCH (UID 1 FLAGS () MODSEQ (2) RFC822.SIZE 143 ...`.
- `UID FETCH ... EMAILID` gave `BAD ... Unknown parameter: EMAILID`.
- `ENABLE IMAP4rev2 CONDSTORE` gave `* ENABLED IMAP4REV2 CONDSTORE`. `UID MOVE` worked: `* OK [COPYUID 1796799209 1 1] Moved UIDs.`

Pre-login capabilities (verbatim):

```text
IMAP4rev1 IMAP4rev2 LOGIN-REFERRALS ID ENABLE IDLE SASL-IR LITERAL+ AUTH=PLAIN AUTH=LOGIN
```

Post-login capabilities (verbatim; line breaks are mine):

```text
IMAP4rev1 IMAP4rev2 SASL-IR LOGIN-REFERRALS ID ENABLE IDLE SORT SORT=DISPLAY THREAD=REFERENCES
  THREAD=REFS THREAD=ORDEREDSUBJECT MULTIAPPEND URL-PARTIAL CATENATE UNSELECT CHILDREN NAMESPACE
  UIDPLUS LIST-EXTENDED I18NLEVEL=1 CONDSTORE QRESYNC ESEARCH ESORT SEARCHRES WITHIN
  CONTEXT=SEARCH LIST-STATUS BINARY MOVE REPLACE SNIPPET=FUZZY PREVIEW=FUZZY PREVIEW SPECIAL-USE
  STATUS=SIZE SAVEDATE COMPRESS=DEFLATE INPROGRESS NOTIFY LITERAL+ UTF8=ACCEPT FILTER=SIEVE
```

SMTP EHLO on 31587 (the same after STARTTLS minus `STARTTLS`, and the same on implicit-TLS 31465):

```text
220 dovecot.test Dovecot ready.
250-dovecot.test
250-8BITMIME
250-AUTH PLAIN LOGIN
250-SMTPUTF8
250-BURL imap
250-CHUNKING
250-ENHANCEDSTATUSCODES
250-SIZE
250-STARTTLS
250 PIPELINING
```

Authenticated submission:
- Command: `curl -sv --cacert certs/tls.crt --ssl-reqd smtp://localhost:21103/client.test --mail-from alice@example.test --mail-rcpt bob@example.test --mail-rcpt someone@outside.invalid -T msg1.eml -u alice@example.test:secret`.
- Seen: `235 2.7.0 Logged in.`, two `250 2.1.5 Ok`, `354 OK`, `250 2.0.0 Ok: queued as 4jaZn2SKBroOwOBNs21CDV`.
- curl tried `::1` first (refused, ports are IPv4-only) and fell back.
- `swaks --tls --auth PLAIN --tls-ca-path ...` from a Debian 13 container: "passed CA verification, passed host verification", then `250 2.0.0 Ok: queued as ...`.

ManageSieve on 34190 is STARTTLS only. Greeting:

```text
"IMPLEMENTATION" "Dovecot Pigeonhole"
"SIEVE" "fileinto reject envelope encoded-character vacation subaddress comparator-i;ascii-numeric relational regex imap4flags copy include body variables enotify environment mailbox date index ihave duplicate mime foreverypart extracttext"
"NOTIFY" "mailto"
"SASL" "PLAIN LOGIN"
"STARTTLS"
"VERSION" "1.0"
OK "Dovecot ready."
```

- After `AUTHENTICATE "PLAIN"`: `HAVESPACE` ok, `PUTSCRIPT "trial" {140+}` with `vacation :days 1`, `LISTSCRIPTS` gave `"trial"`, `SETACTIVE` ok, `GETSCRIPT` returned 140 bytes, then `"trial" ACTIVE`.
- `sieve-connect --list` and `--upload` worked.
- Plain, default image: `... STARTTLS LOGINDISABLED`, and `LOGIN` gave `NO [PRIVACYREQUIRED] Cleartext authentication disallowed ...`.

`imaptest test=<114 files of src/tests>`: **74 groups, 0 failed, 6 skipped; base protocol 0/460; extensions 0/329**. It is the Dovecot project's own tester, so it proves less than it would for a rival.

### 4.3 Cyrus 3.13.8-650-g373ea661b

- Run with `SKIP_CREATE_USERS=1`. IMAP greeting 8.9 s after `up`.
- **Seeding:** `PUT /api/alice` with a JSON mailbox list gave 204 in 0.5 s. Any password works, because `fakesaslauthd` accepts any except `bad`. Users must be seeded again after every recreate.
- **IMAP session** (plain, `cyrus-imap-plain.txt`):
  - LIST: INBOX, Archive `\Archive`, Drafts, Sent, Spam `\Junk`, Trash, with separator `/`.
  - `[APPENDUID 1796799238 1]`, `[HIGHESTMODSEQ 17]`, `[MAILBOXID (4EF6B4EA-...)]`.
  - `UID FETCH 1:* (UID EMAILID THREADID PREVIEW)` returned `PREVIEW "hello" EMAILID (Mcd5049200b639b256e5f09ef) THREADID (T5ca390c1000a9037)`.
  - `STATUS INBOX (MAILBOXID UIDNEXT HIGHESTMODSEQ)` worked.

Pre-login capabilities (verbatim):

```text
IMAP4rev1 IMAP4rev2 ACL ANNOTATE-EXPERIMENT-1 APPENDLIMIT=209715200 AUTH=PLAIN AUTH=LOGIN BINARY
  CATENATE CHILDREN COMPRESS=DEFLATE CONDSTORE CREATE-SPECIAL-USE ENABLE ESEARCH ESORT ID IDLE
  INPROGRESS JMAPACCESS LIST-EXTENDED LIST-METADATA LIST-MYRIGHTS LIST-STATUS LITERAL+
  MAILBOX-REFERRALS METADATA MOVE MULTIAPPEND MULTISEARCH NAMESPACE OBJECTID OBJECTID+ PARTIAL
  PREVIEW QRESYNC QUOTA QUOTA=RES-STORAGE QUOTA=RES-MESSAGE QUOTA=RES-ANNOTATION-STORAGE
  QUOTA=RES-MAILBOX QUOTASET REPLACE RIGHTS=kxten SASL-IR SAVEDATE SEARCH=FUZZY SEARCHRES SORT
  SORT=DISPLAY SPECIAL-USE STATUS=SIZE THREAD=ORDEREDSUBJECT THREAD=REFERENCES UIDBATCHES UIDONLY
  UIDPLUS UNSELECT URL-PARTIAL UTF8=ACCEPT WITHIN DIGEST=SHA1 NO_ATOMIC_RENAME SORT=MODSEQ SORT=UID
  THREAD=REFS X-CREATEDMODSEQ X-REPLICATION X-REPLICATION-ARCHIVE X-SIEVE-MAILBOX X-UNMAILBOX-ID
  XLIST
```

Post-login capabilities: the same list minus `AUTH=PLAIN AUTH=LOGIN` and `SASL-IR`, **plus `LOGINDISABLED`**.

Submission (Postfix 3.10.13, port 8587), EHLO:

```text
220 cyrus-docker-test-server.example.com ESMTP Postfix (Debian/GNU)
250-cyrus-docker-test-server.example.com
250-PIPELINING
250-SIZE 10240000
250-VRFY
250-ETRN
250-STARTTLS
250-AUTH SCRAM-SHA-512 SCRAM-SHA-384 SCRAM-SHA-256 SCRAM-SHA-224 SCRAM-SHA-1 DIGEST-MD5 CRAM-MD5 NTLM LOGIN PLAIN
250-ENHANCEDSTATUSCODES
250-8BITMIME
250-DSN
250-SMTPUTF8
250 CHUNKING
```

**I did not get one authenticated submission through Cyrus.**
- curl chose DIGEST-MD5 and got `535 5.7.8`. With `AUTH=PLAIN`, users `alice` and `alice@example.com`, with and without TLS, every attempt got `535`.
- Postfix logged `SASL authentication failure: Password verification failed`.
- `fakesaslauthd` logged no connection from Postfix, though a `postfix`-user process could open the socket.
- Copying `smtpd.conf` next to the SASL plug-ins and running `postfix reload` changed nothing. The cause is unknown.

ManageSieve on 4190:
- Greeting `"IMPLEMENTATION" "Cyrus timsieved 3.13.8-650-g373ea661b"`, `"VERSION" "1.0"`, `"SASL" "PLAIN LOGIN"`.
- `"SIEVE"`: `encoded-character comparator-i;ascii-numeric comparator-i;unicode-casemap fileinto reject ereject vacation vacation-seconds notify enotify include editheader vnd.cyrus.snooze processcalendar vnd.cyrus.implicit_keep_target vnd.cyrus.redirect-multiple envelope environment body imap4flags date ihave mailbox mboxmetadata servermetadata duplicate vnd.cyrus.jmapquery relational regex extlists subaddress copy index variables redirect-deliverby redirect-dsn special-use fcc mailboxid`.
- Also `"NOTIFY" "mailto"`, `"EXTLISTS" "urn:ietf:params:sieve:addrbook"`, `"UNAUTHENTICATE"`. **No `STARTTLS`.**
- Authenticate, `PUTSCRIPT`, `LISTSCRIPTS`, `SETACTIVE`, `GETSCRIPT` and `"trial" ACTIVE` all worked. Replies are bare `OK`.

TLS: the image configures none.
- IMAP offers no STARTTLS (`BAD Unrecognized command`).
- Postfix advertises STARTTLS and then answers `454 4.7.0 TLS not available due to local problem`, because its snakeoil files are absent.
- I mounted modified `/srv/testserver/imapd.conf` and `cyrus.conf` (adding `tls_server_cert`, `tls_server_key` and `imaps listen=8993 cmd="imapd -s"`) and my certificate over the snakeoil paths.
- Implicit-TLS IMAP then worked, and Postfix STARTTLS worked.
- **Cyrus IMAP still did not offer STARTTLS on 8143**, and I did not find out why.

Reset: `DELETE /api/alice` 0.47 s, then `PUT` 0.19 s.

`imaptest`: **74 groups, 55 failed**, 9 skipped. Most failures are `CREATE "imaptest" ... NO Mailbox already exists`, because the config sets `delete_mode: delayed` and `expunge_mode: delayed`. I did not separate the remainder.

### 4.4 James 3.9.1 (arm64 image of another researcher)

- **Changes:** ManageSieve enabled; `RemoteDelivery` given `<gateway>sink</gateway><gatewayPort>1025</gatewayPort>`; WebAdmin `password=zgadmin` (otherwise random per run).
- **Seeding:** `PUT /domains/example.test`, then `PUT /users/alice@example.test` with `{"password":"<password>"}` and header `Password: <admin password>`, gave 204. **The store is in memory, and a restart lost the users.**
- **Start:** IMAP greeting 2.7 s, WebAdmin 3 s.
- **IMAP:**
  - Plain `LOGIN` is refused: `NO LOGIN failed. Plain login / authentication are disabled.` It works after STARTTLS.
  - Separator `.`. LIST gave INBOX, Archive, Drafts, **Outbox**, Sent, Spam `\Junk`, Trash.
  - `APPENDUID 4273248682 1`, `ID NIL`.
  - `ENABLE CONDSTORE QRESYNC` answered `* ENABLED QRESYNC` only.

Capabilities (verbatim):

```text
SPECIAL-USE QRESYNC PARTIAL UNSELECT ACL ENABLE CHILDREN UIDPLUS IDLE LITERAL+ MOVE LIST-EXTENDED
  IMAP4REV1 ESEARCH LIST-MYRIGHTS METADATA NAMESPACE LIST-STATUS SEARCHRES SAVEDATE QUOTA WITHIN
  SASL-IR AUTH=PLAIN OBJECTID STATUS=SIZE I18NLEVEL=1 QUOTA=RES-STORAGE APPENDLIMIT ID
  QUOTA=RES-MESSAGE
```

SMTP EHLO:
- Port 587 plain: `250-<id> Hello client.test [192.168.165.1])`, `PIPELINING`, `ENHANCEDSTATUSCODES`, `8BITMIME`, `250 STARTTLS`.
- After STARTTLS, and on 465 (implicit TLS): `250-AUTH LOGIN PLAIN`, `250-AUTH=LOGIN PLAIN`, plus the same three extensions.
- No `SIZE`, `SMTPUTF8`, `CHUNKING` or `DSN`.
- One submission with `curl -k --ssl-reqd` to bob and `someone@outside.invalid` gave `250 2.6.0 Message received`.
- Bob's INBOX gained the message, and the sink got one message with both recipients.

ManageSieve greeting: `"IMPLEMENTATION" "Apache ManageSieve v1.0"`, `"STARTTLS"`, `"VERSION" "1.0"`, `"SIEVE" "log fileinto reject vacation i;ascii-numeric envelope body"`, `"SASL" "PLAIN"`.
- **After STARTTLS the server rejects the next command.** Both `openssl s_client -starttls sieve` and `sieve-connect --debug` hit it. The log says `CommandInjectionDetectedException: Client input: noop "starttls-resync-capa"`, and the connection closes.
- With `startTLS="false"` the full script exchange worked, including `"OWNER" "alice@example.test"`.

`imaptest` (implicit TLS on 993): **74 groups, 12 failed**, 37 skipped. Failing groups: atoms, fetch-body-message-rfc822 (+`-mime`, `-x2`), fetch-envelope, listext, move, search-addresses, search-body, search-date, search-header, subscribe. In `atoms`, `select` of `!#$$&'+,-.0123456789:;<=>?@^_`|[}` made the server disconnect.

### 4.5 mox v0.0.17

- `mox localserve -ip 0.0.0.0 -dir /mox/data/ls`. The directory must not exist, so mount its parent. IMAP greeting 0.5 s.
- Account `mox@localhost` / `moxmoxmox`, from `localserve -h`. A self-signed `localhost.crt` is made on first start.
- `mox quickstart` wants a uid and configures ACME against Let's Encrypt, so it is unfit here. I stopped using it.
- **IMAP:** LIST gave Archive, Drafts, **`Inbox`**, Junk, Sent, Trash. `APPENDUID 898400242 1`, and `HIGHESTMODSEQ 3` matched `MODSEQ (3)`.

Capabilities (verbatim):

```text
IMAP4rev2 IMAP4rev1 ENABLE LITERAL+ IDLE SASL-IR BINARY UNSELECT UIDPLUS ESEARCH SEARCHRES MOVE
  UTF8=ACCEPT LIST-EXTENDED SPECIAL-USE CREATE-SPECIAL-USE LIST-STATUS ID
  APPENDLIMIT=9223372036854775807 CONDSTORE QRESYNC STATUS=SIZE QUOTA QUOTA=RES-STORAGE METADATA
  SAVEDATE WITHIN NAMESPACE LIST-METADATA MULTIAPPEND REPLACE PREVIEW INPROGRESS MULTISEARCH NOTIFY
  UIDONLY STARTTLS AUTH=PLAIN
```

The line also listed these SASL mechanisms, each as an `AUTH=` capability: SCRAM-SHA-256-PLUS, SCRAM-SHA-256, SCRAM-SHA-1-PLUS, SCRAM-SHA-1, CRAM-MD5 and PLAIN.

SMTP EHLO on port 1587, before STARTTLS:

```text
250-localhost
250-PIPELINING
250-SIZE 104857600
250-STARTTLS
250-AUTH SCRAM-SHA-256-PLUS SCRAM-SHA-256 SCRAM-SHA-1-PLUS SCRAM-SHA-1 CRAM-MD5 PLAIN LOGIN
250-FUTURERELEASE 5184000 2027-02-07T07:15:04Z
250-ENHANCEDSTATUSCODES
250-8BITMIME
250-LIMITS RCPTMAX=1000
250 SMTPUTF8
```

- After STARTTLS, `REQUIRETLS` (RFC 8689) replaces `STARTTLS`. The MX port 1025 offers no AUTH.
- One submission gave `250 2.2.0 it is done`. The log shows `delivered from queue` to itself, and the INBOX count rose to 2.

### 4.6 Nothing may leave

- **Dovecot and James:**
  - The relay target is the sink on an `internal: true` network.
  - `someone@outside.invalid`, submitted through Dovecot, arrived at Mailpit. The API showed `alice@example.test -> [bob@example.test, someone@outside.invalid]`.
  - A busybox container on the internal network failed to fetch `http://1.1.1.1/` (rc 1), and `example.com` gave `SERVFAIL`. On the ordinary network it succeeded (rc 0).
- **mox:** delivers to itself by design.
- **Cyrus:** the relay is loopback Mailpit inside the container. I could not authenticate, so I did not see it work.
- **Limit:** an internal network gets no published ports. I tested a busybox listener with `-p 127.0.0.1:21199:9999` on `--internal`, and the host connection failed.
  - So the server container itself sits on a network with a route out.
  - The guarantee is the server's configuration plus the sink.
  - A TCP forwarder on both networks would be stricter. I did not try it.
- **Weak spot in my own test:** `.invalid` does not resolve anyway, so the test shows routing to the sink, not that a resolvable address is held back. `example.org` would show it better.

### 4.7 Transport security

| Server | Plain | STARTTLS | Implicit TLS | Certificate |
| --- | --- | --- | --- | --- |
| Dovecot IMAP | 31143, cleartext auth only with `auth_allow_cleartext = yes` | yes | 31993 | mounted; verified by curl and swaks with the CA file |
| Dovecot submission | 31587 | yes | 31465 | same |
| Dovecot ManageSieve | 34190 | only | none | same |
| Cyrus IMAP | 8143 | **not offered** | none by default; works after a template override | mount one |
| Cyrus submission | 8587 | fails until a certificate is mounted | none | snakeoil paths |
| Cyrus ManageSieve | 4190 | not offered | none | none |
| James IMAP | 143, `LOGINDISABLED` until TLS | yes | 993 | baked in, self-signed `CN=localhost` |
| James SMTP | 25 (no auth), 587 | yes | 465 | same |
| James ManageSieve | 4190 | advertised, **unusable** | none | same |
| mox | 1143, 1587 | yes | 1993, 1465 | `localhost.crt` made at start |

A client that refuses plain connections needs:
- a CA file (the certificate is its own CA);
- STARTTLS for ManageSieve everywhere, since RFC 5804 has no implicit-TLS form;
- for Cyrus, a forked configuration.

### 4.8 `zganda-linux`

- A connection from `zganda-linux` to `host.orb.internal:21131`, a port published on `127.0.0.1`, was refused.
- `docker` is not installed in that machine. So the servers, bound as required, are **not reachable** from it.
- Running them inside the machine, or publishing on an address it can see, would be the options. I tried neither.
- My attempt to reach a container's IP failed from my own error (the IP was not read), so that route is unmeasured.

## 5. Differences from the standards

Each is an observation. Evidence is in the named transcripts.

**Dovecot**
1. No OBJECTID/EMAILID: an absence, not a defect (`dovecot-imap-tls.txt`).
2. IMAP4rev2 is advertised though built with `--enable-experimental-imap4rev2` and `imap4rev2_enable = yes` (image files read).
3. A `* VANISHED 2` came in reply to `MOVE` when only IMAP4rev2 was enabled. RFC 6851 §4.4 ties VANISHED to QRESYNC-enabled clients. **Candidate, unchecked.**
4. Bare `250-SIZE` on submission. RFC 1870 allows it, so a client must not need the number.
5. AUTH is offered before STARTTLS only because of my `auth_allow_cleartext = yes`.

**Cyrus snapshot**
1. `LOGINDISABLED` appears in the post-login capability response after a successful plain `LOGIN`. The pre-login list had `AUTH=PLAIN` and no `LOGINDISABLED` (`cyrus-imap-plain.txt`).
2. Submission advertises STARTTLS and answers `454 4.7.0 TLS not available due to local problem`. This is an image fault.
3. Submission advertises SCRAM, DIGEST-MD5, CRAM-MD5 and NTLM, which cannot succeed against the fake password check. curl picked DIGEST-MD5 and got `535`.
4. Delayed delete: `CREATE` of a just-deleted name gives `NO Mailbox already exists` (`imaptest-cyrus.txt`).
5. ManageSieve replies are bare `OK` and have no `STARTTLS`.
6. I did not carry over the old project's Cyrus 3.12.2 deviations.

**James**
1. `HIGHESTMODSEQ` is lower than a message's `MODSEQ` right after `APPEND`.
   - The `SELECT` said `HIGHESTMODSEQ 1` and the next `UID FETCH` returned `MODSEQ (2)`.
   - For bob: `HIGHESTMODSEQ 1` with `MODSEQ (2)`, then `HIGHESTMODSEQ 3` with messages at `(2)` and `(4)`.
   - A fresh session later gave `HIGHESTMODSEQ 2`. Compare RFC 7162 §3.1.2.1 (`james-imap-starttls.txt`).
2. `QRESYNC` is advertised without `CONDSTORE`. RFC 7162 §3.2.2 says servers SHOULD advertise both. The combined `ENABLE` form still works (§3.2.3).
3. IMAP4rev1 only. No `CONDSTORE` token, `BINARY`, `MULTIAPPEND`, `SORT` or `THREAD`.
4. ManageSieve rejects the first command after STARTTLS (RFC 5804 §2.2).
5. 12 `imaptest` groups fail, and an atom-special mailbox name closes the connection.
6. The EHLO greeting has a stray `)`: `Hello client.test [192.168.165.1])`. This is harmless.
7. The Sieve capability list is small.
8. The memory store loses users on restart, and the WebAdmin password is random unless pinned.

**mox**
1. No OBJECTID.
2. The inbox is listed as `Inbox`. RFC 9051 §5.1 makes it case-insensitive, but a client comparing literally fails.
3. `SELECT` sent an untagged `* LIST () "/" Inbox` without IMAP4rev2 enabled. Candidate; RFC 9051 not checked.
4. `localserve` logs passwords at `traceauth`.

## 6. Rules, pitfalls, unmeasured, developer's choices

**Rules**
- **Rule 3:** Mailpit, `imaptest`, `swaks` and `sieve-connect` need the developer's approval. Nothing was adopted: the tools ran in throwaway containers and the images are removed.
- **Rule 2:** nothing proposed needs a suppression.
- **Rule 10:** credentials are test accounts at `example.test`, `example.com` and `localhost`.
- Server starts belong in the slow group.

**Pitfalls**
- A directory mount over Dovecot's `conf.d` hides the image's other drop-ins.
- Dovecot relays by SMTP only, so it needs a sink.
- Cyrus: reseed after each recreate, no TLS, delayed delete, submission auth failing.
- James: memory store, random WebAdmin password, broken ManageSieve STARTTLS, plain auth refused before TLS.
- mox: the `localserve` data directory must not exist at first start.
- `docker manifest inspect` is refused for Docker Hub here, while `buildx imagetools` works.
- Two Compose files in one project with the same service name recreate each other's container. `merged/compose.yaml` uses distinct names.
- zsh expands `$u:any` as a history modifier and ate a password letter once. This is a reason to write the harness in TypeScript.

**Unmeasured**
- `merged/compose.yaml` started as one file.
- The million-message read path on any server, and every bulk-seeding route (Cyrus JSON/PDPA import, `doveadm import`, IMAP `APPEND`, `mox import`).
- A Cyrus image built from a release tag.
- Postfix with Dovecot LMTP as the sink.
- A forwarder container that keeps the server on the internal network.
- A Cyrus submission that authenticates.
- mox with more than one account.
- maddy, Courier, Exim, OpenSMTPD, docker-mailserver and Postfix alone.
- Reaching a container IP from `zganda-linux`.
- Whether Renovate moves digest pins with a comment (R).

**The developer's choices**
1. Which of Cyrus, James and mox join Dovecot. By what each reveals per cost: Dovecot (baseline); Cyrus (OBJECTID, delayed delete, JMAP-shaped IMAP); mox (strictness, SMTP extensions, error injection); James (rev1, weak RFC 7162, but already wanted).
2. Whether a Cyrus master-snapshot pin is acceptable or a self-built release image is worth it.
3. Whether Cyrus joins SMTP tests at all.
4. The sink: Mailpit, or Postfix with LMTP for round trips.
5. Where the certificate comes from: an `openssl` recipe into `build/`, or a committed test certificate.
6. How strict "nothing leaves" must be: sink plus configuration, or a network with no route.
7. Whether the Linux machine runs its own engine for the servers.

## Sources

Read today (V):
- Dovecot Docker docs, Docker Hub page and tag API, `dovecot/docker` repo, `doc.dovecot.org/main/core/config/submission.html` (via search).
- `cyrusimap/cyrus-docker-test-server` repo and GHCR tag lists, `dovecot/imaptest` repo.
- `r.xmox.nl/v2/mox/tags/list`, `mox localserve -h`.
- GitHub releases and tags APIs for the projects in section 2.
- postfix.org announcements, exim.org and `code.exim.org`, the Courier announce list, the maddy README (via search).
- RFCs 6851, 7162 §3.1.2.1, §3.2.2, §3.2.3 and 9051 (grep only), from `references/ref-standards/rfc/imap`.
- From `~/projects/jmap-client`: `docker-compose.yml`, `seed-cyrus.sh`, `require-live-targets.sh`, the `justfile` server recipes, `james-conf/Dockerfile`.


## The five findings most likely to change the design

1. Dovecot has no OBJECTID or EMAILID. Cyrus, James and the other servers differ, so the IMAP backend needs a fallback or a Cyrus-only path.
2. The Cyrus image is a master snapshot (3.13.8-650), not a release. It has no TLS and no STARTTLS on IMAP or ManageSieve. Its submission authentication failed in my trial.
3. Dovecot submission requires an SMTP relay, so a sink is needed. An internal-only network cannot publish ports, so "nothing leaves" rests on configuration plus the sink, not on the network.
4. James: HIGHESTMODSEQ lags right after APPEND, QRESYNC is advertised without CONDSTORE, 12 `imaptest` groups fail, ManageSieve is unusable after STARTTLS, and its store is in memory.
5. The host-published servers are unreachable from `zganda-linux`.
