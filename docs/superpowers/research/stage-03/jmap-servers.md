# Stage 3 research: the JMAP servers

Area: Stalwart (reference), Cyrus IMAP, Apache James, and other JMAP servers. Researched on
2026-12-09 on the macOS arm64 host (OrbStack, Docker 29.8.2, linux/arm64 engine), Compose project
`zg3a`, host ports 21000 to 21043 on 127.0.0.1. Nothing was emulated. Every claim is **verified**
(command run or page read today) unless marked **recalled**.

The trial scripts, raw answers and logs are under
`/private/tmp/claude-501/s/037488178697/scratchpad/stage3/jmap/` (`common/trial.sh`,
`common/probe.sh`, `<server>/trial1/`, `<server>/probe/`, `<server>/extra/`,
`<server>/compose.yml`, `james/ctx/Dockerfile`).

## 1. What I would propose

Three JMAP servers, one Compose file with a profile per server, one recipe family per server:

| Server | Role | Pinned as | Why |
| --- | --- | --- | --- |
| Stalwart 1.2.4 | reference; mail, contacts, calendars, sieve, blob, quota | `stalwartlabs/stalwart:v1.2.4@sha256:df7bab39...4518` (index digest, arm64 included) | the only server with RFC 9610 contacts, calendars, Sieve and blob over JMAP in one container |
| Cyrus (master snapshot) | second implementation of mail, contacts, calendars, sieve, blob, quota | `ghcr.io/cyrusimap/cyrus-docker-test-server@sha256:41454bbd...3325` | native arm64 image now exists; only image upstream publishes; not a release |
| Apache James 3.9.1 | third implementation of mail and submission; strict-ish, different code base | our own image, built from the Java bytecode of `apache/james:memory-3.9.1` on `eclipse-temurin:21-jre` | works natively on arm64, starts in under 3 s |

How a programmer meets them (names are suggestions):

```text
just jmap-up [server|all]      # compose up, wait, seed, write tmp/servers/<server>.json
just jmap-reset [server|all]   # remove container and volumes, then jmap-up
just jmap-down | -status | -logs
just jmap-probe                # refuses to go on if a configured server does not answer
```

- One `compose.yaml` with a service and a profile per server, ports bound to 127.0.0.1 only,
  every image by tag and digest (Renovate moves both). The James service builds from a short
  `Dockerfile` kept in the repository (section 4.2).
- One TypeScript seed module per server run by Bun (`tools/servers/<server>.ts`): wait until the
  server answers, create the domain and accounts, then load mail by protocol (JMAP upload plus
  `Email/import`, SMTP to port 25, or Cyrus's own API). It writes a JSON file naming the session
  URL, the credentials and the account id, which the live suite and the probe read.
- Reset is the same everywhere: remove the container and its volumes, then seed again. Measured:
  James 6.1 s, Stalwart 7.6 s, Cyrus about 7 s.
- Stalwart needs the declarative route of section 4.1: write a one-line `config.json`, start in
  recovery mode, `apply` a plan with the `ghcr.io/stalwartlabs/cli` image (or the same JMAP calls
  with `curl`), restart normally. That is a first-start dance of three steps and about 8 s.
- Set `STALWART_PUBLIC_URL` so the session object names a URL the client can reach (it must be
  `https://`; section 5).

Example of the Stalwart plan that created the whole test world (`stalwart/plan.ndjson`):

```text
{"@type":"upsert","object":"Domain","matchOn":["name"],"value":{"dom":{"name":"example.com",
 "certificateManagement":{"@type":"Manual"},"dkimManagement":{"@type":"Manual"},
 "dnsManagement":{"@type":"Manual"}}}}
{"@type":"update","object":"SystemSettings","value":{"defaultHostname":"mail.example.com",
 "defaultDomainId":"#dom"}}
{"@type":"upsert","object":"Account","matchOn":["name"],"value":{"alice":{"@type":"User",
 "name":"alice","domainId":"#dom","credentials":{"0":{"@type":"Password","secret":"..."}}}}}
```

(Each real line is one line; they are wrapped here.)

## 2. The field

Releases "in twelve months" count 2025-12-09 to 2026-12-09.

| Candidate | Latest release (date) | Releases, 12 months | Maintainer, licence | Image and platforms | Size | JMAP provided | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Stalwart | v1.2.4 (2026-12-07) | at least 40 (v0.15.5, v0.16.0 to .27, v1.0.0 to v1.2.4) | Stalwart Labs; AGPL-3.0-only, with a commercial SEL edition in `LICENSES/` | `stalwartlabs/stalwart` and `ghcr.io/stalwartlabs/stalwart`: amd64, arm64, arm/v7, arm/v6; also `-alpine`; `v1.2.4` and `v1` tags; index digest `sha256:df7bab393cf4cf35c66358cec777d8329049b523ec0a3846f79741f9136b4518`, arm64 manifest `sha256:2185d830...7a6c` | 531 MB on disk | core, mail, submission, MDN, vacation, blob, quota, sieve, contacts, calendars, principals, file nodes, sharing, metadata, EventSource, WebSocket, web push | reference |
| Cyrus IMAP | stable 3.12.5 (2026-11-17); 3.14.0-beta1 (2026-12-01) | 9 (3.8.7, 3.8.8, 3.10.3, 3.10.4, 3.12.2 to .5, 3.14.0-beta1) | Cyrus IMAP project (Fastmail); BSD-style (GitHub reports "NOASSERTION") | `ghcr.io/cyrusimap/cyrus-docker-test-server`: tags `latest`, `master`, `bookworm`, `trixie`; amd64 and arm64; index digest `sha256:41454bbd1501a1400f318b03d80cd49269ebf706b607182817d1677c1a923325`; built 2026-11-13 from test-server commit 74acd20 | 577 MB | mail, submission, MDN, blob, quota, sieve, contacts, calendars, principals, sharing, WebSocket; no vacation in this image | alongside |
| Apache James | 3.9.1 (2026-10-05) | 1 (3.9.0 was 2025-10-03) | Apache James PMC; Apache-2.0 | `apache/james:*-3.9.1`: amd64 only (Docker Hub tag list, every tag); `memory-3.9.1` digest `sha256:093b35e8e11ab63b379799d42cf4a1b095ba43f49da28de5c729c9e848b52e8e` | 679 MB (amd64); ours 750 MB | core, mail, submission, MDN, vacation, quota, WebSocket, EventSource, sharing and delegation (vendor) | alongside, from our image |
| Linagora tmail-backend | 1.0.23 (2026-11-12) | at least 3 in the last 3 months | Linagora; AGPL-3.0 | not checked | not checked | James plus extras (**recalled** from the project description) | not tried; James-derived, adds no new protocol surface we know of |
| inbuxa | not checked | not checked | AGPL (fork of Stalwart's AGPL code, per jmap.io) | not checked | not checked | claims Stalwart's surface | rejected for now: a fork of the reference, young |
| YariloMail | not checked | not checked | AGPL, Go | not checked | not checked | mail, submission, quota, vacation, sieve; no push (jmap.io) | rejected: no push, unproven |
| jmap-perl proxy | not checked | not checked | MIT | not checked | not checked | JMAP over IMAP and DAV | rejected: not a server of its own, and a proxy hides the wire we want to see |
| Fastmail (hosted) | n/a | n/a | proprietary | n/a | n/a | the reference for Cyrus behaviour | rejected: not a container; secrets and private data |

Sources: <https://jmap.io/software.html> (read today), GitHub releases API, Docker Hub tags API,
`docker buildx imagetools inspect`.

## 3. Reasoning per decision

**Stalwart stays the reference, and 1.x changes how it is set up.** The setup the earlier
project used (Stalwart 0.15.5, REST `/api/principal` calls, `/api/settings`) is gone. 1.0.0
(2026-10-26) has a new database layout and cannot be upgraded in place from 0.16; its settings
are objects reached over JMAP (`x:` types, capability `urn:stalwart:jmap`). Its own
documentation names two ways to automate setup: submit the `Bootstrap` object while in bootstrap
mode, or write `config.json` and `apply` a plan in recovery mode (<https://stalw.art/docs/configuration/declarative-deployments>).
I used the second because it also creates accounts with chosen passwords; the first leaves the
administrator's password random. Strongest alternative: follow `v1` instead of pinning `v1.2.4`.
Stalwart's own page advises `v1`; for a test corpus that names a release the exact tag with
digest is better, and Renovate moves it.

**Cyrus: the upstream test image, with the drawback that it is not a release.** It is the only
Cyrus container with JMAP, CalDAV, CardDAV, Sieve and a seeding API. It is built from Cyrus
master (`cyrus-imapd 3.13.8-650-g373ea661b` inside, **verified** by `imapd` banner), not from
3.12.5. The brief asks for a release pinned by tag and digest; only the digest is possible. The
previous project pinned an amd64-only digest; the same tag now has an arm64 manifest (verified),
so the emulation there is no longer needed. Strongest alternative: build Cyrus 3.12.5 from its
tarball using the `cyrus-docker` builder image (`cyd`). I did not try it (Cyrus's build needs
cyruslibs, a long build); it would give a real release at the cost of owning an image and its
build time. The image's `latest` was built on 2026-11-13, so it is not rebuilt nightly as the
`cyrus-docker` README says of its own images; a digest pin is stable.

**James: our own image, from bytecode, not from an archive.** The published James image is
amd64 only (every tag in the Docker Hub listing; verified). The release archives are not a way
round that for the memory application: the 3.9.1 download directory holds `james-server-jpa-guice.zip`
(96 MB), `james-server-distributed-guice.zip` (190 MB), `james-server-postgres-app.zip`
(157 MB), `james-server-spring-app-3.9.1-app.zip` and the source release, and **no memory
application**. The JPA zip has no JMAP at all (no `jmap` jar in `unzip -l`, verified; its
`conf/` has no `jmap.properties`). The distributed zip needs Cassandra, OpenSearch and RabbitMQ.
I did not open the Postgres archive. So the working route is: take `/root` (classes, libs,
conf; pure Java, no native library) out of `apache/james:memory-3.9.1` with `docker create` and
`docker cp`, never running it, and put it on an arm64 `eclipse-temurin:21-jre` base. Strongest
alternatives: (a) build the memory application from the source release with Maven (the
memory-app README says `mvn clean install -DskipTests` produces a ZIP and a jib image; not
tried, long) which would not depend on an amd64 image existing; (b) `james-server-postgres-app.zip`
plus a Postgres container, which uses a released archive and has JMAP (**recalled**), but costs
a second container and a slower reset.

**Which servers stand beside Stalwart.** Cyrus and James. Together they are the only
maintained open-source servers I found with a JMAP mail implementation independent of
Stalwart's. Cyrus is the only other one with contacts, calendars and Sieve over JMAP; James adds
a strict and different mail path. Neither of the other candidates shown by jmap.io has been
tried.

## 4. What the trials said

All times are wall clock on this host. `curl` and `jq` only for JMAP.

### 4.1 Stalwart 1.2.4

```text
docker pull --platform linux/arm64 stalwartlabs/stalwart:v1.2.4        18.4 s, 531 MB on disk
docker run --rm stalwartlabs/stalwart:v1.2.4 --help                     binary only; no CLI in the image
```

The management CLI is a separate image `ghcr.io/stalwartlabs/cli` (v2.0.1, 20.6 MB, amd64 and
arm64; verified). First start:

```text
# 1. config.json holds only the data store (named volume zg3a_etc)
echo '{"@type":"RocksDb","path":"/var/lib/stalwart/"}' > /etc/stalwart/config.json
# 2. recovery mode, one fixed administrator, plain HTTP on 8080 -> host 21000
STALWART_RECOVERY_MODE=1 STALWART_RECOVERY_ADMIN=admin:recovery-pass-1
   -> /healthz/live answered after 3 s
# 3. apply the plan with the CLI on the compose network
docker run --rm --network zg3a_default -v $PWD:/work -w /work -e STALWART_URL=http://stalwart-setup:8080 \
  -e STALWART_USER=admin -e STALWART_PASSWORD=recovery-pass-1 ghcr.io/stalwartlabs/cli:latest apply --file plan.ndjson
   -> Plan: 1 update, 2 upserts (4 objects) ... Done: 1 updated, 4 created
# 4. restart without recovery variables -> /healthz/ready after 2.9 s
```

Whole reset (remove container and both volumes, steps 1 to 4, first session answered): 7.6 s.
Memory: 131 MiB resting. The container logs an error at first start because it downloads the
WebUI from GitHub (`webui.zip`); this does not affect JMAP and the earlier "network
unreachable" blips on this host explain it.

Session (`stalwart/trial1/session.json`, Basic `alice@example.com`):

- core limits: `maxSizeUpload 50000000`, `maxConcurrentUpload 4`, `maxSizeRequest 10000000`,
  `maxConcurrentRequests 4`, `maxCallsInRequest 16`, `maxObjectsInGet 500`, `maxObjectsInSet 500`,
  `collationAlgorithms ["i;ascii-numeric","i;ascii-casemap","i;unicode-casemap"]`.
- capabilities: `core`, `mail`, `mail:share`, `calendars`, `calendars:parse`, `contacts`,
  `contacts:parse`, `filenode`, `principals`, `principals:availability`, `submission`, `mdn`,
  `vacationresponse`, `sieve` (`"implementation":"Stalwart v1.0.0"`), `blob`, `quota`,
  `emailpush`, `metadata`, `webpush-vapid`, `websocket` (`wss://.../jmap/ws`, `supportsPush true`),
  and `urn:stalwart:jmap`. No tasks capability.
- mail account capability: `maxMailboxesPerEmail 100`, `maxMailboxDepth 10`,
  `maxSizeMailboxName 255`, `maxSizeAttachmentsPerEmail 50000000`, nine sort options.
- `apiUrl` was `https://mail.example.com/jmap/`, from `defaultHostname`. With
  `STALWART_PUBLIC_URL=https://localhost:21001` it became `https://localhost:21001/jmap/` and
  `https://localhost:21001/jmap/session` answered (`-k`).

The trial (`common/trial.sh`, output in `stalwart/trial1/`): `Mailbox/get` gave Drafts, Sent
Items, Junk Mail, Inbox (ids `d`, `e`, `c`, `a`). Upload to `/jmap/upload/c/` returned
`{"accountId":"c","blobId":"eaoj2j...","type":"message/rfc822","size":249}`. `Email/import`:
`"created":{"m1":{"id":"eaaaaab","threadId":"b","blobId":"caoj2j...","size":249}}`, `newState "sai"`.
`Email/query` gave `ids ["eaaaaab"]`, `Email/get` gave subject, from, to, `messageId`,
`preview "Hello Bob, this is a synthetic test message.\n"`, `keywords {"$hasnoattachment":true,"$seen":true}`,
`receivedAt 2026-12-09T06:45:06Z` (the time of import).

Other trials: Email/set, Mailbox/set, `Identity/get`, `EmailSubmission/set` with and without
`onSuccessUpdateEmail`, `VacationResponse/get`, `Quota/get` (empty list), `SieveScript/get`,
`AddressBook/get`, `Calendar/get`, `ContactCard/set` and `CalendarEvent/set` with `get` (both
created and read back; `calendars` events must carry `@type Event`, `uid`, `start`, `duration`),
`Blob/get` with `digest:sha-256`, `Blob/lookup`. SMTP delivery of a message to `bob` through
host port 21005 returned 250 and the message appeared in bob's mailbox. Push: EventSource
`?types=*&ping=0` delivered `event: state data: {"@type":"StateChange","changed":{"c":{"Mailbox":"sba"}}}`
after a `Mailbox/set`; WebSocket upgrade with `Sec-WebSocket-Protocol: jmap` returned 101.

Authentication: Basic with the full address (`alice@example.com`) works on plain HTTP 8080. An
API key made by the user (`stalwart-cli create ApiKey --field description=x` as alice, secret
`API_...`) worked as `Authorization: Bearer` on `/jmap/session`. OAuth metadata at
`/.well-known/oauth-authorization-server` offers authorization code, refresh and device code,
dynamic registration; I did not run a flow. A wrong password gets 401 with both Bearer and
Basic challenges. **No `Authorization` header gets 200 and an empty anonymous session**
(`"accounts":{}`, `"username":""`).

Transport: plain HTTP on 8080 (kept in normal mode), and TLS on 443 with a certificate the
server makes itself (`CN=rcgen self signed cert`, validity 1975 to 4096; not for the host name)
-> host port 21001. IMAP over TLS 993 (`AUTH=PLAIN AUTH=OAUTHBEARER AUTH=XOAUTH2`, IMAP4rev2),
SMTP 25 (`220 mail.example.com Stalwart ESMTP`), ManageSieve 4190, CalDAV and CardDAV on the
HTTP listener (`PROPFIND` 207 on `/dav/cal/alice@example.com/`). Submission 465 is mapped but
not exercised. IMAP on 143 is not a default listener (documentation, **verified** by the
Docker page).

### 4.2 Apache James 3.9.1 on arm64

Facts first: the Docker Hub tag list (`hub.docker.com/v2/repositories/apache/james/tags`) shows
`amd64` and nothing else for all 40 newest tags, including `memory-3.9.1`, `jpa-3.9.1`,
`postgres-3.9.1`, `distributed-3.9.1`, `demo-3.9.1` (pushed 2026-10-05). The release directory
is described in section 3.

Build (`james/ctx/Dockerfile`; the `root/` directory beside it came from
`docker create --platform linux/amd64` + `docker cp zg3a-james-src:/root/.`, 138 MB, no `.so`
file in it):

```dockerfile
FROM eclipse-temurin:21-jre@sha256:deee19a121792ea973a52def16ed7c845f981a594df0d6a2720023b0d1ea256b
COPY root /root
WORKDIR /root
RUN keytool -genkeypair -alias james -keyalg RSA -keysize 2048 -validity 3650 \
    -storetype PKCS12 -keystore /root/conf/keystore -storepass james72laBalle \
    -dname "CN=localhost" -ext "san=dns:localhost,ip:127.0.0.1"
EXPOSE 25 80 143 465 587 993 8000
ENTRYPOINT ["java", "-Dlogback.configurationFile=/root/conf/logback.xml",
  "-Dworking.directory=/root/", "-Djdk.tls.ephemeralDHKeySize=2048",
  "-Dextra.props=/root/conf/jvm.properties", "-cp", "@/root/jib-classpath-file",
  "org.apache.james.MemoryJamesServerMain"]
```

(The entry point is the one of the published image's config, **verified** with
`imagetools inspect`; the real file has it on separate lines.)

- Base: the Temurin 21 JRE index lists `linux/arm64/v8` (verified); the amd64 image's Java is
  21.0.12 on Ubuntu 22.04.
- `docker build --platform linux/arm64`: 28 s the first time (pulling the base), 0.2 s cached.
  Size 750 MB on disk (published amd64 image 679 MB).
- First start without a keystore fails: `NoSuchFileException: /root/conf/keystore` from the IMAP
  server (same fault the earlier project found). The `keytool` line above fixes it, natively,
  with no amd64 container. JVM option `-Xmx512m`; resting memory 516 MiB.
- Ready: WebAdmin `/healthcheck` answered 2.5 to 2.9 s after `compose up`.
- Two configuration overlays, mounted read-only (`james/overlay/`): `jmap.properties` with
  `url.prefix=http://127.0.0.1:21040` and `websocket.url.prefix=ws://127.0.0.1:21040` (without
  them the session names `http://localhost`, **recalled** from the earlier project and from
  the file's comments), and `webadmin.properties` with `password.generate=false` and
  `password=...`. In 3.9.1 WebAdmin refuses requests without a `Password` header and the
  password is random at each start unless pinned (log line: "No WebAdmin password had been
  configured"). The earlier project's seed script, written against 3.9.0, did not need it.
- Users: `PUT /domains/example.com` (204), `PUT /users/alice@example.com` with
  `{"password":"..."}` (204), both with the `Password:` header. Users are listed with
  `GET /users`.
- Reset: `compose rm -fsv james` then up, seeding included: 6.1 s. The memory application keeps
  nothing across restarts (**verified** by the reset; **recalled** from its README).

Session (`james/trial1/session.json`): core limits `maxSizeUpload 31457280`,
`maxConcurrentUpload 4`, `maxSizeRequest 10000000`, `maxCallsInRequest 16`, `maxObjectsInGet 500`,
`maxObjectsInSet 500`, `collationAlgorithms ["i;unicode-casemap"]`. Capabilities: `core`, `mail`,
`mdn`, `quota`, `submission`, `vacationresponse`, `websocket` (`ws://127.0.0.1:21040/jmap/ws`,
`supportsPush true`), and vendor `urn:apache:james:params:jmap:{delegation,
mail:identity:sortorder, mail:quota, mail:shares}`. No blob, sieve, contacts, calendars. The
account id is a 64-hex hash; `apiUrl` is `http://127.0.0.1:21040/jmap` (no trailing slash);
upload `/upload/{accountId}`; download `/download/{accountId}/{blobId}?type=&name=`; event
source `/eventSource?types=&closeAfter=&ping=`. Mail capability: `maxMailboxesPerEmail 10000000`,
`maxMailboxDepth null`, `maxSizeMailboxName 200`, `maxSizeAttachmentsPerEmail 20000000`, six sort
options.

Trial: mailboxes `INBOX`(1), `Outbox`(2), `Sent`(3), `Trash`(4), `Drafts`(5), `Archive`(6),
`Spam`(7). Upload returned `blobId "uploads-1d5205d5-..."`. `Email/import` returned
`"created":{"m1":{"id":"1","blobId":"1","threadId":"1","size":258}}`. `Email/get` returned the
expected properties, `receivedAt 2026-12-09T06:57:59Z`, `preview` set, `keywords {"$seen":true}`.
`Email/set`, `Mailbox/set`, `Identity/get` (`mayDelete false`), `EmailSubmission/set` (plain and
with `onSuccessUpdateEmail`), `VacationResponse/get`, `Quota/get` (empty list) work.
`SieveScript/get`, `AddressBook/get` and `Calendar/get` get
`urn:ietf:params:jmap:error:unknownCapability` (HTTP 400). SMTP to port 21042 delivered to bob
(250). Push: EventSource delivered `event: state` after a `Mailbox/set`; WebSocket upgrade
returned 101. Other protocols in the same container (read from `conf/`, banner tested for
two): SMTP 25 (`220 Apache JAMES awesome SMTP Server`), IMAP 143 with STARTTLS
(`LOGINDISABLED` until TLS) and 993, POP3 110, SMTP 465 and 587, ManageSieve 4190 (listed in
the configuration; **not tested**). No CalDAV or CardDAV.

Authentication: Basic with the full address; 401 offers `WWW-Authenticate: Basic realm="simple",
Bearer realm="JWT"`; Bearer needs `jwt.publickeypem.url` in `jmap.properties` (comment in the
shipped file; not tried). JMAP is plain HTTP on port 80; WebAdmin plain on 8000
(`https.enabled=false`). JMAP over TLS was not tried.

What this costs: image 750 MB, build 28 s cold, start under 3 s, 516 MiB resident.
**Verdict on question 2: a native arm64 James works.** It cannot be made purely from a
released archive, because the release has no memory application; it needs the amd64 image's
bytecode copied out (never run) or a source build.

### 4.3 Cyrus (test-server image)

```text
docker pull --platform linux/arm64 ghcr.io/cyrusimap/cyrus-docker-test-server:latest   10.8 s
docker compose up -d   -> management page :8001 answered after 6.7 s
```

Container ports (host ports 21020 to 21026): HTTP 8080 (JMAP, CalDAV, CardDAV), IMAP 8143,
management API 8001, ManageSieve 4190, SMTP submission 8587, LMTP 8024, Mailpit 8025. I set
`JMAPBASEURL=http://127.0.0.1:21020` so the session names a reachable URL. Five users
`user1` to `user5` exist; any password is accepted (`fakesaslauthd`); Basic with
`user1@example.com` or `user1` both gave a session. The session is at `/jmap` (also
`/.well-known/jmap` with a 301); `/jmap/session` is 404 (verified).

Session: `maxSizeUpload 209715200`, `maxConcurrentUpload 5`, `maxSizeRequest 52428800`,
`maxConcurrentRequests 5`, `maxCallsInRequest 256`, `maxObjectsInGet 4096`, `maxObjectsInSet 4096`,
**`collationAlgorithms []`**. Standard capabilities: `core`, `mail`, `mail:share`, `mdn`,
`submission`, `blob` (`supportedTypeNames Mailbox, Thread, Email`, digests md5, sha, sha-256),
`quota`, `sieve`, `contacts`, `calendars`, `calendars:preferences`, `principals`, `websocket`,
plus `core:backendInfo` and vendor capabilities under `https://cyrusimap.org/ns/jmap/`. No
`vacationresponse` capability, because the image sets `jmap_vacation: no`, yet
`primaryAccounts` still lists it. Mail: `maxMailboxesPerEmail 20`, `maxMailboxDepth null`,
`maxSizeMailboxName 255`, fifteen sort options. Contacts: `maxAddressBooksPerCard 1`; calendars:
`minDateTime 1970-01-01T00:00:01Z`, `maxDateTime 2038-01-19T03:14:06Z`, `maxCalendarsPerEvent 1`.
The account id is the user name, `user1`.

Trial: `Mailbox/get` gave Inbox, Archive, Drafts, Sent, Spam, Trash with UUID ids. The first
import of my message failed:
`"notCreated":{"m1":{"type":"invalidEmail","description":"Message contains bare newlines"}}`;
with CRLF line ends it worked: `"created":{"m1":{"id":"M4a061df0e9130ee495b0f302","blobId":"G4a06...",
"threadId":"Tdbf5c411e27a05f6","size":258}}`, `"notCreated":null`, `newState "41"`. `Email/query`
`total 1`; `Email/get` returned the expected properties and `receivedAt 2026-12-08T10:00:00Z`,
the message's `Date` header (section 5). Upload: `{"accountId":"user1","blobId":"Ged86d9...","size":249,"expires":"2026-12-10T06:48:30Z","type":"message/rfc822"}`.

Other trials: `Email/set` (`newState 42`), `Mailbox/set`, `Identity/get` (one identity with
`email ""`, `mayDelete false`), `EmailSubmission/set` (`undoStatus "final"` at once), `Quota/get`
(empty), `SieveScript/get` (empty), `AddressBook/get` (`Default`, "Personal"), `Calendar/get`
(`Default`, "personal"). `ContactCard/set` created a card for `alice` once her mailboxes
existed (seeded through the management API); before that `addressBookIds` was refused with
`accountNoAddressbooks` on CardDAV. `CalendarEvent/set` was refused with
`invalidProperties ["version"]` for every payload I tried, with and without `version`. I did
not find the shape it wants (**unresolved**). CardDAV and CalDAV `PROPFIND` gave 207.
WebSocket at `/jmap/ws/` (trailing slash) returned 101, `/jmap/ws` 404, the session names the
slash form. EventSource answered 200 with `event: ping` lines every 2 s, but **no `state`
event arrived** in two 8 s windows after a `Mailbox/set`. The image runs `idled` per
`cyrus.conf`; I did not find why. Bearer `abc` got 401.

Seeding and reset by the image's own API on port 8001 (container) -> 21022:
`PUT /api/<user>` with a JSON account dump creates the user; `DELETE /api/<user>` removes it
(204, then the session gives 503). `empty.json` and `userdata.json` (three messages) from
`/srv/testserver/examples/` loaded with 204; `welcome.json` failed with 500 (`dlwrite failed
APPLY MAILBOX ... Protocol error`), so the dump route is fragile. Other protocols: IMAP
(`IMAP4rev1 IMAP4rev2 ... JMAPACCESS ... QRESYNC`, banner "Cyrus IMAP 3.13.8-650-g373ea661b"),
ManageSieve (`Cyrus timsieved`), SMTP submission and Postfix with a Mailpit sink, CalDAV,
CardDAV. Transport: **plain HTTP only** on 8080 (no TLS listener seen). Reset: `compose rm -fsv`
plus up, about 7 s, or per-user `DELETE`/`PUT`.

### 4.4 Reaching the servers from `zganda-linux`

`orb -m zganda-linux` (aarch64): `curl` is present, Docker is not. From inside it
`http://host.orb.internal:21000/jmap/session` answered 200 while the port is bound to the
host's 127.0.0.1 only; `127.0.0.1:21000` inside the machine answered nothing. So the servers
can be reached from it by `host.orb.internal`, and the seed files should hold a host name that
works from both sides, or the suite should set one. Running the servers inside it needs Docker
installed there; not tried.

## 5. What each server does differently from its standards

The six entries of the earlier register, tested on today's releases:

| # | Entry | Stalwart 1.2.4 | Cyrus (3.13.8-650) | James 3.9.1 |
| --- | --- | --- | --- | --- |
| 1 | `newState` missing on `/set` | **not reproduced**: present on Email, Mailbox, ContactCard, CalendarEvent `/set` | present | present (Email/set, Mailbox/set, EmailSubmission/set) |
| 2 | ids outside base64url | ids like `eaaaaab`, `d`: inside | UUIDs with capital letters and hyphens: inside; **but a `ContactCard` id is `urn:uuid:1111...`** (colons), outside RFC 8620 §1.2 | numeric `1`, hex account id, UUIDs: inside |
| 3 | mail capability fields absent | **not reproduced**: `maxMailboxesPerEmail`, `maxSizeMailboxName`, `emailQuerySortOptions` present | present, `maxMailboxDepth null` | present, `maxMailboxDepth null` |
| 4 | `mayDelete` absent on Identity | **not reproduced** (`true`) | present (`false`) | present (`false`) |
| 5 | one `SubmissionParams` for both | not reachable with the trials | not reachable | not reachable |
| 6 | implicit `Email/set` only with `onSuccess*` | **reproduced**: baseline returns only `EmailSubmission/set`, with `onSuccessUpdateEmail` a second `Email/set` | reproduced | reproduced |

New departures seen (RFC section numbers are checked against `references/ref-standards/rfc/jmap/`):

1. **James ignores `calculateTotal`.** `Email/query {"calculateTotal":true,"position":1,"limit":1}`
   answered `{"queryState":"5370e2ed","canCalculateChanges":false,"ids":["2"],"position":1}` with no
   `total`. RFC 8620 §5.5 says `total` is returned when requested. Stalwart and Cyrus return it
   (`"total":1`). Evidence: `james/extra/total.json`.
2. **James omits `oldState` from `EmailSubmission/set`.** The response is
   `{"accountId":...,"newState":"2c9f1b12-...","created":{"s1":{"id":...,"sendAt":...}}}`. RFC 8620
   §5.3 lists `oldState: String|null` among the response properties. Also `undoStatus` is not in
   `created` (Stalwart gives `pending`, Cyrus `final`). `james/probe/submit-baseline.json`.
3. **Cyrus uses the `Date` header as `receivedAt` on import.** The message has no `Received`
   header; RFC 8621 §4.8 says the default is the time of the most recent `Received` header, "or
   time of import on server if none". Cyrus gave `2026-12-08T10:00:00Z` (the `Date` header);
   Stalwart and James gave the import time. `cyrus/trial1/email-query-get.json`.
4. **Cyrus rejects a message with bare LF** (`invalidEmail`, "Message contains bare newlines");
   Stalwart stores it unchanged (`Blob/get` shows `\n`) and James accepts it. A seed message
   must be CRLF. This is stricter than the others, not a violation (RFC 5322 requires CRLF).
5. **Cyrus advertises `collationAlgorithms []`**, while RFC 8620 §2 has the server list the
   algorithms it supports for sort and filter; Stalwart and James list theirs.
6. **Cyrus `ContactCard` ids** are the card's `uid` (`urn:uuid:...`), see the table.
7. **Cyrus lists `urn:ietf:params:jmap:vacationresponse` in `primaryAccounts` but not in
   `capabilities`**, and a request using it gets `unknownCapability`. Configuration of this
   image (`jmap_vacation: no`), not the server's default.
8. **Cyrus Identity has `email ""`** for a user with no mailbox address configured; Stalwart
   and James give the user's address.
9. **Cyrus serves the session at `/jmap`, not `/jmap/session`** (404), and WebSocket at `/jmap/ws/`.
   RFC 8620 §2 leaves the session URL to discovery, so this is allowed; clients must use
   the discovered URL.
10. **Stalwart answers the session request without credentials with 200 and an empty
    anonymous session** instead of 401 (`accounts {}`, `username ""`, `state "0"`). A wrong
    password does give 401. A client that treats "200" as "logged in" is misled.
11. **Stalwart's session URLs are always `https://`** and name `defaultHostname` unless
    `STALWART_PUBLIC_URL` is set; the plain HTTP listener cannot advertise `http://`.
    A client that follows `apiUrl` needs the self-made certificate trusted, or must rewrite it.
12. **Stalwart adds `$hasnoattachment` to imported mail** though only `$seen` was asked for;
    I did not check which section of RFC 8621 allows server-set keywords (so this may not be a
    departure at all), but a client model must not assume the keyword set equals what it sent.
13. **Stalwart's `sieve` capability says `"implementation":"Stalwart v1.0.0"`** on a 1.2.4 server;
    stale string, harmless.
14. **James does not return `replyTo`, `bcc` on `Identity/get`** (RFC 8621 §6 lists them as
    properties with null defaults); a client must treat missing as null. Observed in
    `james/probe/identity-get.json`.

Not tested: the RFC 8621 submission `parameters` (entry 5), JMAP over a lost connection, large
mailboxes, ordering of `Email/query` on equal keys, `Email/changes`.

## 6. Conflicts, pitfalls, unmeasured, choices, sources

### What I would keep from `~/projects/jmap-client` and what must change

Keep:

- One Compose file, a profile per server, and recipes `up`, `down`, `reset`, `status`, `logs`
  per server plus `jmap-up`, `jmap-down`, `jmap-reset` for all. They worked as a model here.
- A seed script per server that waits for readiness, then seeds idempotently, then writes down
  where the server is and who may log in.
- A probe that authenticates against the session endpoint before any live test, so a dead
  server gives one clear line (its `require-live-targets.sh` reason: stale files outlive
  containers).
- The WebAdmin calls for James, the Cyrus `PUT /api/<user>` route, and `known-server-deviations.md`
  as the first content of the register (with the re-testing in section 5).
- Reset by removing the volume too (Cyrus's anonymous volumes, Stalwart's data volume).

Change:

- **Arm64 native.** Drop `platform: linux/amd64` everywhere. Cyrus now has an arm64 image; James
  needs our own image (section 4.2); `ensure-james-keystore.sh`, which ran `keytool` in an amd64
  container, is replaced by one `RUN keytool` in the Dockerfile.
- **Today's releases.** Stalwart 0.15.5 to 1.2.4 breaks the whole seed script: no
  `/api/principal`, `/api/settings`, `/api/reload`; setup is `config.json` plus recovery mode plus
  an `apply` plan, and Basic users are the full address (`alice@example.com`), not `alice`. James
  3.9.1 needs a WebAdmin password header (random each run) and the session prefix overlay;
  its `jmap.properties` needs `url.prefix` with a host the suite can use. Cyrus's image tag
  moved with its digest; the user is the short or full name, any password.
- **Host, not container network.** No `http://stalwart:8080` addresses and no dev container.
  Publish on `127.0.0.1:<own range>`; the seed writes the URL as the host sees it. Where the
  server names itself (session URLs), pin the public address (`STALWART_PUBLIC_URL`, `url.prefix`,
  `JMAPBASEURL`). The CLI image is the one thing that still runs on the compose network, unless
  the plan is applied with `curl` and JMAP over the published port (it can: it is the same JMAP
  API; I did not do it).
- **Addresses in files under `/tmp`.** Replace with a generated file in a git-ignored directory
  of the repository, one JSON file per server, read by the suite and the probe (not sourced
  shell variables).
- **TypeScript, not Bash.** The seed steps are HTTP calls, so they port directly: `fetch` and
  `Bun.spawn` for `docker compose`. `curl` stays for the research commands only. The Stalwart
  step is the only one that needs a second container run (recovery mode), which `docker compose
  --profile setup` expresses.

### Conflicts with the rules and pitfalls

- **Rule 3 (adopt only with approval).** The recommendation adds the Stalwart CLI image
  (`ghcr.io/stalwartlabs/cli`), the Temurin base image and the James bytecode from the
  published amd64 image. Each needs the developer's approval.
- **Rule 8 / pinning.** Cyrus has only a digest pin, not a release pin. The James image takes
  its bytecode from a published image by tag; pin that tag and its digest `sha256:093b35e8...2e8e`
  in the Dockerfile's build step.
- **Rule 10.** Every address in the trials is `@example.com`; the SMTP trial used
  `sender@example.net`. Passwords above are throw-away test values.
- **A shared Compose project name across directories.** I ran three Compose files under one
  project name `zg3a`; `compose ps` in one directory lists the others' containers. In the
  repository use one file with profiles.
- **Unrelated containers use my images.** Another researcher's containers (`zg3b-james-1`,
  `zg3b-cyrus-1`) use `zg3a-james:3.9.1-arm64` and the Cyrus digest, so `docker rmi` refused to
  remove them (as the brief says) and I left both. All my containers, volumes and the network
  are gone.
- **Stalwart downloads the WebUI from GitHub** at first start (`webui.zip`); offline, `/admin`
  returns 404 but JMAP works.
- **Stalwart may ban an address after failed sign-ins** (100 a day by default, per its
  Docker page); a test that tries bad passwords repeatedly must account for it.
- **Stalwart 1.x test suites are private** (release notes of 1.0.0): the project no longer
  publishes the tests that would show a regression.
- **Stalwart rate limits** of the earlier project (queue limiters) were not met in these
  short trials; not measured on 1.2.4.

### Unmeasured

- The million-message fixture on any server; read-path timing.
- Cyrus: a real release image; `CalendarEvent/set` payload; push `state` events; submission
  delivery to a recipient on another server.
- James: the Postgres application; a source build; Bearer (JWT) login; JMAP over TLS;
  ManageSieve.
- Stalwart: OAuth flow; submission on 465 and delivery; `Email/changes`; the CLI over the
  published port from the host (I used it on the compose network).
- Linux x64 images (Stalwart and Temurin have them; Cyrus has an amd64 manifest; James's
  published image is amd64).
- Whether the Cyrus image's `latest` moves: tags `master`, `bookworm`, `trixie` exist; I did
  not look at what each tracks beyond the repository's README.

### Choices that are the developer's

1. A Cyrus master snapshot by digest, or a Cyrus 3.12.5 image we build.
2. For James: bytecode copied from the amd64 image, or a Maven build of the memory application
   from the source release, or the Postgres archive with a Postgres container.
3. Pin Stalwart by exact tag and digest, or follow `v1`.
4. Whether to run the setup by CLI image or by JMAP from TypeScript.
5. Whether tmail-backend, inbuxa or YariloMail deserve a trial later.

### Sources

- Stalwart: <https://github.com/stalwartlabs/stalwart/releases> (via `gh api`), release notes of
  v1.0.0 and v1.2.4, <https://stalw.art/docs/install/platform/docker>,
  <https://stalw.art/docs/configuration/declarative-deployments>,
  <https://stalw.art/docs/configuration/bootstrap-mode>, <https://stalw.art/docs/management/cli/>,
  <https://stalw.art/docs/management/cli/plan-format>, <https://stalw.art/docs/server/reverse-proxy/>,
  <https://stalw.art/docs/ref/object/bootstrap>.
- Cyrus: <https://github.com/cyrusimap/cyrus-docker-test-server> (README, DEVELOPER.md,
  Dockerfile), <https://github.com/cyrusimap/cyrus-docker>, GHCR manifests, GitHub releases of
  `cyrusimap/cyrus-imapd`.
- James: <https://downloads.apache.org/james/server/3.9.1/> (listing and the SHA-512 of the JPA
  zip, which matched), Docker Hub tag API for `apache/james`, GitHub memory-app README via
  search result, `docker buildx imagetools inspect apache/james:memory-3.9.1`.
- <https://jmap.io/software.html>.
- Standards: `references/ref-standards/rfc/jmap/rfc8620.txt` §1.2, §2, §5.3, §5.5;
  `rfc8621.txt` §4.8 (Email/import), §6, §7.5.
- Earlier project: `~/projects/jmap-client/.devcontainer/docker-compose.yml`,
  `scripts/seed-*.sh`, `scripts/require-live-targets.sh`, `james-conf/`, `justfile` (server
  recipes near line 1324), `docs/design/known-server-deviations.md`.

### Verification log (form of `docs/TESTING.md`)

- Machine: macOS 26 arm64 host, OrbStack Docker 29.8.2 (linux/arm64), 2026-12-09, about 06:43
  to 07:05 UTC.
- Stalwart pull 18.4 s; recovery-mode ready 3 s; apply and restart to ready 2.9 s; reset
  7.6 s.
- Cyrus pull 10.8 s; ready 6.7 s.
- James build 28 s cold; ready 2.5 to 2.9 s; reset and seed 6.1 s.
- Commands and answers are in the scratch directory named above, with container logs saved as
  `<server>/container.log`. `docker images` before and after: `images-before.txt`,
  `images-after.txt`.
