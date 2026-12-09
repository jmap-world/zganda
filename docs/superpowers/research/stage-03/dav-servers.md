# CalDAV and CardDAV servers beside Stalwart (stage 3 research)

Researched on 2026-12-09 on the macOS host (OrbStack, Docker 29.8.2, arm64). Claims are marked
**verified** (read or run today; the source or command is named) or **recalled** (memory,
unchecked). Everything run is kept under
`/private/tmp/claude-501/s/037488178697/scratchpad/stage3/dav/` (called `$S` below):
`compose.yml`, `tools/` (the scripts), `out/<server>/` (every request and answer, headers
included), `out-<server>.txt` (the console summary of each trial), `bulk-results.txt`,
`out/tester/` (the compatibility checker's reports) and `web/` (pages read).

## 1. What you would propose

**Stand up four servers for calendars and contacts, and keep three more behind an on-request
profile.** The four always-run servers are four different implementations, so that four opinions
are four, not two:

| Server | Why it is in | Pin (verified) |
| --- | --- | --- |
| Stalwart v1.2.4 | The reference; its DAV code is its own (Rust) | `docker.io/stalwartlabs/stalwart:v1.2.4@sha256:df7bab39...4518` |
| Cyrus (Fastmail's test image) | Second independent code base (C), richest feature set (scheduling, managed attachments, sharing); the image is already needed for IMAP and JMAP, so its DAV costs nothing more | `ghcr.io/cyrusimap/cyrus-docker-test-server@sha256:41454bbd...3325` |
| Radicale 3.9.3 | The most-installed self-hosted server that is not sabre/dav; small (174 MB), 2 s to answer; reads quite differently (home set is the principal, no scheduling) | `ghcr.io/kozea/radicale:3.9.3@sha256:93f3677e...2797` |
| Baikal on sabre/dav | The sabre/dav family (Baikal, Nextcloud, ownCloud, Davis, fruux) is the largest group of real servers; Baikal is its lightest member | image is the developer's decision, see section 6 |

On request only (`--profile`): **Nextcloud 35.0.3** (the same sabre/dav under a large plugin
layer; it shows collections a client must cope with and is 2.1 GB), **Xandikos 0.4.11** (git
store, single user, no password on plain HTTP, WebDAV-Push), **RustiCal 0.11.17** (young Rust
server; fails more checks than the others, which makes it a useful hostile case for a client).
Not proposed: SOGo, DAViCal, Davis, Zimbra and the rest (section 2).

**How a programmer meets them.** The jmap-client model fits with six changes (section 3, D6):
one `compose.yml` with a service and a profile per server; `just dav-up <name>`,
`dav-down`, `dav-reset`, `dav-status`, `dav-logs` and `dav-up-all`; a TypeScript seed step per
server that waits for readiness, creates `alice` and `bob`, and writes one JSON file naming the
origin, the principal path, the home sets and the credentials; a probe, run before any live
test, that sends an authenticated `PROPFIND` for `current-user-principal` and refuses to go on
if it does not answer 207. Example, with a made-up recipe name:

```text
$ just dav-up radicale          # compose up radicale, seed.ts radicale
radicale: ready in 2.1 s, alice and bob made
wrote build/servers/radicale.json   {"origin":"http://127.0.0.1:21204","principal":"/alice/",...}
$ just dav-reset stalwart       # rm -fsv, remove volume, up again, seed again
```

Seeding by the protocol alone (`MKCALENDAR`, `MKCOL`, `PUT`) works on all seven and is enough
for the stage; 400 `PUT`s took 1.2 s (Stalwart) to 12.4 s (Cyrus) (section 4, T9). Only the
creation of an account needs a tool of the server's own (section 3, D5).

**Tools that already exist and would save writing** (section 3, D7): `caldav-server-tester` (run
today against five of the servers; it found most of what the hand trials found), `vdirsyncer`
(packaged for macOS; an independent client for round trips), `litmus` (WebDAV only; source
build). CalDAVTester is archived; do not start there.

## 2. The field

Release dates are the GitHub release or tag (**verified**, `gh api`, 2026-12-09). "12 mo" is the
number of releases in the twelve months to today. Sizes are `docker images` disk use on arm64.
Platforms are from `docker buildx imagetools inspect` (**verified**).

### 2.1 Servers

| Server | Latest release | 12 mo | Maintainer, licence | Image and publisher | arm64 and size | Verdict |
| --- | --- | --- | --- | --- | --- | --- |
| Stalwart | v1.2.4, 2026-12-07 | 45 | Stalwart Labs; AGPL-3.0-only with a separate enterprise licence file (`LICENSES/` holds `AGPL-3.0-only`, `LicenseRef-SEL`) | `stalwartlabs/stalwart` on Docker Hub and ghcr, by the project | arm64, arm/v7, amd64; 531 MB | In: the reference. Its DAV is full-featured and moves fast (v0.16 to v1.2 in eight months), so pin hard |
| Cyrus IMAP | 3.12.5, 2026-11-17 (the test image runs `Cyrus-HTTP/3.13.8-650-g373ea661b`, a development build) | 9 | Cyrus project, Fastmail staff; BSD-style (`COPYING`; the API reports no SPDX id) | `ghcr.io/cyrusimap/cyrus-docker-test-server`, by the project; tags `latest`, `master`, `bookworm`, `trixie` only, so the digest is the only pin | arm64 and amd64; 577 MB | In: independent, full, and needed anyway for IMAP and JMAP. The image tracks master, not a release |
| Radicale | v3.9.3, 2026-12-05 | 20 | Kozea community; GPL-3.0 | `ghcr.io/kozea/radicale:3.9.3` by the project (seen: arm64, amd64, arm/v7; also nightly tags); community image `tomsquest/docker-radicale` (3.9.3.1) | arm64; 174 MB | In: most-used non-sabre server; very fast to start |
| Baikal | 0.13.1, 2026-12-07 (ships sabre/dav 4.7.1; fixes CSRF and XSS in the admin pages) | 4 | sabre-io, Evert Pot's group; GPL-3.0 | None from the project that I found. `ckulka/baikal` (community) is **Baikal 0.10.1 with sabre/dav 4.7.0 and PHP 8.1.34**, tags `latest` and `experimental` both | arm64, amd64, arm/v7, 386; 825 MB | In as the sabre/dav stand-in, but the available image is two years behind (section 6) |
| sabre/dav | 4.7.1, 2026-07-07 | 1 | sabre-io; BSD-3-Clause | A library, no server image. Baikal, Nextcloud, ownCloud and Davis embed it | n/a | Not separate: it is what Baikal is |
| Nextcloud | 35.0.3 (docker tag `35.0.3-apache`; 34.0.6 is the `stable` tag) | 100 | Nextcloud GmbH; AGPL-3.0 | Docker official image `nextcloud`, built by the docker-library team | arm64 (also amd64, 386, arm/v5, arm/v7, ppc64le, riscv64, s390x); 2.13 GB | Optional: same DAV code as Baikal, 5 times the size, but lists collections no other server does, and reaches most real users |
| Xandikos | v0.4.11, 2026-11-18 | 16 | Jelmer Vernooij; GPL-3.0 | `ghcr.io/jelmer/xandikos` by the maintainer; `latest`, `master-<sha>` and old `v0.3.0` tags, no tag for 0.4.x | arm64, amd64, arm/v7; 355 MB | Optional: one user, no auth on HTTP; the log said `xandikos not installed` (image is built from the tree), so the release is not proved by the tag |
| RustiCal | 0.11.17 (tag list; the project calls itself under active development) | 51 | Lennart K; AGPL-3.0 | `ghcr.io/lennart-k/rustical`, by the maintainer; numbered tags | arm64, amd64; 43.4 MB | Optional: tiny, quick, and non-compliant in places that matter (section 5) |
| Davis | v5.6.4, 2026-12-04 | 12 | tchapi; MIT | `ghcr.io/tchapi/davis` (arm64, amd64) | arm64 | Reject: a Symfony admin on top of sabre/dav, so a second Baikal |
| SOGo | SOGo-5.12.14, 2026-11-24 | 10 | Alinto; GPL-2.0 | No project image. Docker Hub has only community images (`mailcow/sogo`, `jenserat/sogo`...) | unknown | Reject: needs an SQL, LDAP and web stack; the nearest rival image is another project's component |
| DAViCal | r1.1.13, 2026-05-11 (GitLab tag; the last commit is 2026-05-27) | n/a | Andrew McMillan and Debian maintainers; GPL-2+ (recalled) | None from the project; community images only | unknown | Reject: PHP and PostgreSQL, no project image, little that the other servers do not already show |
| Apple CalendarServer | archived (`apple/ccs-calendarserver`, last push 2020-02-12) | 0 | Apple; Apache-2.0 | none | n/a | Reject: dead |
| Others (Zimbra, Open-Xchange, Kopano, Bedework, Synology, iCloud, Fastmail) | not checked | | | | | Hosted or heavy products; python-caldav keeps profiles for several (section 5 sources). Not candidates for a container |

### 2.2 Libraries several servers share (so that two servers are not two opinions)

| Library | Servers on it | Evidence |
| --- | --- | --- |
| sabre/dav (PHP) | Baikal, Nextcloud, ownCloud, Davis, fruux | Baikal and Nextcloud returned the **same ETag** for the same bytes (`"0e0a029ae0fe7ee02a8ade6d80d83b86"` for the event, `"3afe5589d65de2b6ef61811689667a03"` for the to-do), the same `Sabre\DAV\Exception\InvalidSyncToken` and the same `http://sabre.io/ns/sync/N` tokens. `out/baikal/`, `out/nextcloud/` |
| vobject (Python) | Radicale, Xandikos | Xandikos log: `dulwich 1.2.21, vobject 0.9.9, icalendar 7.3.0` (**verified**, container log); Radicale's dependency is recalled |
| Own code | Stalwart, Cyrus (C and libical, own DAV), RustiCal | Cyrus `Server:` header lists `LibiCal/4.0 LibXML Jansson` (**verified**) |

Counting by this, the proposed four are four opinions (Stalwart, Cyrus, Radicale, sabre/dav).
Adding Nextcloud adds a plugin layer, not a fifth parser.

### 2.3 Tools that test or exercise DAV servers

| Tool | State today | Licence | Packaging | Verdict |
| --- | --- | --- | --- | --- |
| `caldav-server-tester` | 1.8.0 on PyPI, 2026-10-30; repo pushed 2026-12-01; probes feature by feature and prints support levels | AGPL-3.0-or-later on PyPI, GPL-3.0 on GitHub (they differ) | `pip`; I ran it in a throwaway `python:3-slim` container in 32 s of set-up | Use. CalDAV only (no CardDAV). Its results feed python-caldav's quirks file |
| python-caldav `compatibility_hints.py` | 3.7.0, 2026-10-29; profiles for Stalwart (0.16 and 1.1), Cyrus, Radicale, Baikal, Xandikos, Nextcloud, SOGo, DAViCal and more | GPL-3.0-or-later or Apache-2.0 | `pip` | The client authors' quirk list. Cite, do not copy wholesale |
| `vdirsyncer` | 0.21.0 (PyPI 2026-09-04; Homebrew 0.21.0 bottled; docs say it is tested continuously against Radicale, Baikal, Nextcloud and Xandikos) | BSD-3-Clause | Homebrew bottle; `pip` | Use as an independent client, CalDAV and CardDAV, for round trips and for filling one server from another. Not run by me |
| `litmus` | GitHub `notroj/litmus`, last push 2026-10-04, tag 0.18 | GPL-2.0 | no Homebrew formula (checked `brew info litmus`); build from source | Tests WebDAV class 1 and 2 (locks, props, copy and move), not CalDAV. Optional; source build on both platforms |
| CalDAVTester | `apple/ccs-caldavtester` archived 2024-02-24, last release 5.1 in 2016; `CalConnect/caldavtester` fork, last push 2019-02-06 | Apache-2.0 | Python 2 era | Do not adopt: no maintenance. CalConnect's TC TESTER set out to renew it, with no sign of a result |
| `khal`, DAVx5, Thunderbird | maintained clients | MIT, GPL-3.0, MPL | brew (khal) | Real clients; useful for stage 49, not for stage 3 |
| Stalwart `vandelay` | Stalwart's own migrator (docs) | AGPL | with Stalwart | Copies calendars and contacts **from** any CalDAV or CardDAV server **into** Stalwart; a way to fill Stalwart from a seeded Radicale |

## 3. Reasoning per decision

**D1. Which servers.** Stalwart is fixed. The proposal asks of each further server: is it a
separate implementation, is it widely deployed, can it run natively on arm64 from a pinned image,
and what does it show that the others do not?

- *Cyrus* shows scheduling (`calendar-auto-schedule`), managed attachments
  (`calendar-managed-attachments`, RFC 8607), sharing, a sha-1 ETag and a `data:,` sync token. It
  is the only one that rejects a second event with an existing UID across calendars
  (`UidConflictAuthorizationError`, tester output). Cost: nothing more, because other stage 3
  work already runs this image.
- *Radicale* shows the opposite style: the principal is also the calendar home and the address
  book home (`/alice/`), no default collections, no scheduling, no ACL. It is what a self-hoster
  with a Raspberry Pi runs. Cost: 174 MB, 2 s.
- *A sabre/dav server* is what a large share of self-hosted and managed accounts really are
  (Nextcloud, ownCloud, Baikal, fruux). Baikal is the cheap way to get it.
- *Strongest alternative: stop at Stalwart, Cyrus and Radicale.* Defensible: three independent
  code bases for the cost of one extra 174 MB container. What it loses is sabre/dav, the family
  that most clients meet first; that is why Baikal stays in. If Baikal's image problem is
  judged too costly, Nextcloud is the fallback, with the SQLite concurrency caveat (section 5,
  Q15).
- *Nextcloud as a fourth always-run server* is not proposed: at 2.13 GB and a plugin layer it
  costs five Baikals. What it adds is real, though: its listing of the calendar home returned
  `personal`, `contact_birthdays`, `inbox`, `outbox` and `trashbin`, and its address book home
  returned `contacts`, `z-server-generated--system` and
  `z-app-generated--contactsinteraction--recent`. A client must not show or sync those blindly.
  Keep it on request, run it when stage 49 reaches collection discovery.
- *Xandikos and RustiCal* are cheap (0.5 s to start) and each shows something no other does
  (WebDAV-Push in the `DAV:` header; single-user paths `/user/`; an `If-Match` that is
  ignored). They multiply the work of keeping pins and seeds. On request.

**D2. Pinning.** By tag and digest together, as `name:tag@sha256:...`, for every image with a
version tag. Cyrus has no version tag, so the digest alone pins it, and the image is a
development build; Renovate can move a digest pin but cannot say which release it holds. Say so
in the register: "Cyrus test image, master build of 2026-12, `3.13.8-650-g373ea661b`".

**D3. Stalwart's two-phase start.** Stalwart 1.x starts in *bootstrap mode* with no
configuration (**verified**, `stalw.art/docs/configuration/bootstrap-mode/`). The
documented route without a person is declarative: write `config.json` with the data store, start
once with `STALWART_RECOVERY_MODE=1` and `STALWART_RECOVERY_ADMIN=admin:<pw>`, apply an NDJSON
plan with `stalwart-cli apply`, restart without the two variables
(`stalw.art/docs/configuration/declarative-deployments/`). I ran exactly that (T1). It takes
14.4 s end to end from an empty volume. This differs from the jmap-client script, which posted to
`/api/principal` on a v0.15 server; that API is gone from the path the docs now describe
(unverified whether the old endpoints still answer; I did not try them).

**D4. Reset.** Compose `rm -fsv <service>` plus removal of the named volume gives an empty
server on all seven. Cyrus and Radicale/Baikal/Xandikos/RustiCal come back in 0.5 to 2.8 s;
Stalwart takes 14.4 s; Nextcloud about 8 s (T11).

**D5. Seeding in bulk.** The protocol alone is enough for calendars, events, to-dos, address
books and contacts on every server. The per-server tool is needed only for accounts (table in Q5).

**D6. What to keep from the jmap-client model and what must change.**

Keep:

- one Compose file with a profile per server, and `up`, `down`, `reset`, `status`, `logs` recipes
  per server and for all;
- a seed step that waits for readiness, then creates the accounts and **writes down where the
  server is and who may log in**;
- a probe that refuses to run live tests against a server that does not answer, and that logs in
  as `alice` (so it also rejects a server whose containers are up but not seeded);
- exchanges captured per server.

Change:

- **Network.** jmap-client ran servers beside a development container and used container names
  (`http://stalwart:8080`). zganda runs on the host: publish `127.0.0.1:<port>` and have the
  tools use that. From `zganda-linux` the same ports answer at `host.internal` (**verified**:
  `orb -m zganda-linux curl http://host.internal:21204/alice/` gave 207 with credentials;
  `127.0.0.1` gave 000). `zganda-linux` has no `docker` or `podman` (**verified**: `which`
  found only `curl`), so the servers run on the host and the Linux machine is a client. In CI on
  `ubuntu-26.04-arm` the servers run on the runner and tools use `127.0.0.1`.
- **No emulation.** All seven images are native arm64. jmap-client pinned `linux/amd64` for
  Cyrus and James; the Cyrus image now has an arm64 manifest, so drop that.
- **State.** Not `/tmp/*-env.sh` (stale files named dead hosts, the very failure the probe was
  written against) but one JSON file per server in a git-ignored directory, removed by `down`
  and by `reset`. Passwords are test values at reserved domains (`example.test`).
- **Language.** TypeScript under `tools/`, run by Bun, not Bash. The seed steps are `fetch` calls
  plus `docker compose` calls; there is nothing in them that needs a shell.
- **Account creation differs per server** and must be written per server (Q5). There is no
  common HTTP call, as there was for JMAP.
- **Ports** come from the stage's range, not the other project's, and are written in
  `compose.yml` once.

What such a server needs beyond that model:

- Stalwart: the second start with different environment (Compose cannot express "run twice with
  different `environment`" in one service, so the seed step recreates the service), the CLI
  (`ghcr.io/stalwartlabs/cli`, 20.6 MB, run as a throwaway container on the Compose network),
  and **outbound HTTPS at the first start** (it downloaded `webui.zip` from GitHub, log line
  `Application resource updated ... webui.zip`; the 11.6 s of the first start is mostly that).
- Cyrus: nothing to wait for but the admin port; no volume, so every recreate is a reset.
  The image has no `curl` or `wget`; use `perl` for a health check, as jmap-client did.
- Baikal: a form-driven install and a schema step (T6), the most fragile seed of the seven.
- RustiCal: an app token, made by logging in to the web front end (T7).
- Nextcloud: `docker exec -u www-data ... php occ`, so the seed needs the container name.
- Xandikos: none; no accounts.

**D7. Test tools.** Adopt none in stage 3 except as recipes the developer may want:
`caldav-server-tester` run in a throwaway container is the cheapest way to turn a server's
behaviour into a table, and is what the deviations register wants. It does CalDAV only; for
CardDAV there is nothing equivalent that I found. `vdirsyncer` is the independent client.

## 4. What the trials said

Machine: macOS host, Apple Silicon, Darwin 25.6.0, OrbStack Docker 29.8.2 (arm64). All times
are wall times. The runs were made between 17:48 and 18:20 AEDT on 2026-12-09. Every request
used `curl` through `$S/tools/trial.sh <name> <origin> <user> <pass>`, which writes each request
and answer to `$S/out/<name>/`. The script walks, in order: `/.well-known/caldav` and
`/.well-known/carddav` (no redirect followed, then `PROPFIND` with redirects followed),
`OPTIONS`, `PROPFIND` for `current-user-principal`, the principal for `calendar-home-set` and
`addressbook-home-set`, both homes at Depth 1, `MKCALENDAR` (VEVENT and VTODO allowed) and an
extended `MKCOL` for an address book, `PUT` of one event, one to-do, one vCard 3.0 and one vCard
4.0, `GET` of each (and with `Accept: text/vcard; version=...`), `calendar-query` (time range
and VTODO), `addressbook-query` (`FN` contains), `sync-collection` (empty token, a second `PUT`,
the issued token, an invented token), then a wrong, a right and a stale `If-Match`,
`If-None-Match: *` on an existing resource, `DELETE` with a wrong `If-Match` and with none, a
sync after the delete, and `OPTIONS` and `PROPFIND` on the collection.

All seven servers completed the whole walk (answers below). Every server answered each of:
discovery to the home sets, collection creation, `PUT` and `GET` of VEVENT, VTODO, vCard 3.0 and
vCard 4.0, both queries, and both syncs.

| # | Run | Seen | Time |
| --- | --- | --- | --- |
| T1 | Stalwart v1.2.4: `config.json` `{"@type":"RocksDb","path":"/var/lib/stalwart/"}`; compose up with `STALWART_RECOVERY_MODE=1`, `STALWART_RECOVERY_ADMIN=admin:recovery-pass`; `stalwart-cli apply --file plan.ndjson` (Domain `example.test`, SystemSettings, Account `alice` and `bob`, credentials `{"0":{"@type":"Password","secret":...}}`); recreate without the variables. `tools/stalwart-reset.sh` | `Done: 1 updated, 3 created`; ready (`/healthz/ready` 200) 2.1 s after the normal start | recovery listener 11.6 s, apply 0.5 s, ready 2.1 s, first DAV answer +0.1 s, total 14.4 s |
| T1a | Same, first try with `credentials` as a list or as a map keyed `c1` | `Invalid key for object property: credentials`, then `Invalid value`; the key must be numeric (`"0"`) | n/a |
| T2 | Stalwart trial walk (`out/stalwart/`, `out-stalwart.txt`) | below | 3 s |
| T3 | Cyrus: `PUT http://127.0.0.1:21203/api/alice` with `{"mailboxes":[{"name":"INBOX","subscribed":true}]}` | `204`, `204` for bob; password is any string | admin port ready 5 s after up; 0.2 s per user |
| T4 | Cyrus trial walk | below | 3 s |
| T5 | Radicale 3.9.3 with `htpasswd` (plain), config under `$S/radicale/` | below | first answer 2.1 s after up |
| T6 | Baikal (`ckulka/baikal:latest`, Baikal 0.10.1): `tools/seed-baikal.sh` (wizard form posts, schema by PHP, users by the admin form) | `wizard step1 200`, `step2 200`, no database file followed; `schema applied` by `php` loading `Core/Resources/Db/SQLite/db.sql`; `create alice 200` | about 4 s; first answer 0.6 s after up |
| T7 | RustiCal 0.11.17: `rustical principals create alice --password` needs a terminal; with a pty the password was accepted but **Basic with the password gave 401**. `POST /frontend/login` with the password gave `303`; `POST /frontend/user/alice/app_token name=zg3c` returned a token once; Basic with that token gave 207 | see below | first answer 0.5 s |
| T8 | Xandikos (`DEFAULTS=true`) | `Creating /data/user`, calendar, addressbook, inbox and outbox made at start; no accounts | first answer 0.6 s |
| T9 | Bulk: 200 events and 200 vCards by 8 parallel `curl` `PUT`s, `tools/bulk.sh` | see table below | |
| T10 | Nextcloud 35.0.3 with `SQLITE_DATABASE=nextcloud`, `NEXTCLOUD_ADMIN_USER`, `NEXTCLOUD_ADMIN_PASSWORD`; `docker exec -e OC_PASS=... -u www-data php occ user:add --password-from-env` | `/status.php` `"installed":true` 8 s after up; `The account "alice" was created successfully` | 8 s |
| T11 | Per-server restart (`rm -fsv` then `up`, existing volume) to first HTTP answer | Radicale 2.1 s, Xandikos 0.6 s, RustiCal 0.5 s, Baikal 0.6 s, Cyrus 2.8 s | |
| T12 | `caldav-server-tester` 1.8.0 in `python:3-slim` (`pip install` 32 s) against Radicale, RustiCal, Stalwart, Cyrus, Baikal, Xandikos; reports in `out/tester/*.txt` and `*-summary.txt` | see section 5 | each run under 2.5 minutes, four at once |
| T13 | Images removed afterwards | `docker rmi` of the seven images I pulled; containers, volumes and the network `zg3c_default` removed; no container or image of another project touched | |

### The telling answers, server by server

All quotes are from `$S/out-<server>.txt` and `$S/out/<server>/`.

**Stalwart v1.2.4**

```text
wk caldav: HTTP/1.1 307 Temporary Redirect location: /dav/cal
OPTIONS: dav: 1, 2, 3, access-control, extended-mkcol, calendar-access, calendar-auto-schedule,
         calendar-no-timezone, calendar-availability, inbox-availability, addressbook
principal: /dav/pal/alice%40example.test/
calhome=/dav/cal/alice%40example.test/ cardhome=/dav/card/alice%40example.test/
calhome list: /dav/cal/alice%40example.test/default/       (one default collection each)
MKCALENDAR .../zg-test/: 201    MKCOL book .../zg-book/: 201
PUT event: 201 etag: "4175849752"     PUT vcard3: 201 etag: "3092716265"
GET ct-1.vcf (stored as 3.0): VERSION:4.0        GET ct-2.vcf: VERSION:4.0
sync initial: token=urn:stalwart:davsync:4  hrefs: .../zg-test/ (the collection itself) ev-1 td-1
sync delta:   token=urn:stalwart:davsync:5  hrefs: ev-2.ics
sync bad token (http://example.test/not-a-token): 207 with the full collection
PUT If-Match wrong: 412   right: 204 etag "3807604255"   stale: 412   If-None-Match * : 412
DELETE If-Match wrong: 412   DELETE: 204
```

Login works as `alice` or `alice@example.test`; the path must carry the address, `/dav/cal/alice/`
gives 404, `/dav/cal/alice@example.test/` and `/dav/cal/alice%40example.test/` give 207.
`bob` on alice's collection gives 403. An unauthenticated request gets two challenges:
`Bearer realm="Stalwart Server", resource_metadata=...` and `Basic realm="Stalwart Server"`.

**Cyrus (test image, `Cyrus-HTTP/3.13.8-650-g373ea661b`)**

```text
wk caldav: HTTP/1.1 301 Moved Permanently Location: http://127.0.0.1:21202/dav/calendars
OPTIONS collection DAV: 1, 2, 3, access-control, extended-mkcol, resource-sharing,
   calendar-access, calendar-auto-schedule, calendar-query-extended, calendar-availability,
   calendar-managed-attachments, calendarserver-sharing, inbox-availability     (several header lines)
principal: /dav/principals/user/alice/    calhome=/dav/calendars/user/alice/
calhome list: Default/ Inbox/ Outbox/    cardhome list: Default/
PUT event: 201 ETag: "156276cc032cf784d5e0b64f7ef8f7cb5c6cadf5" (sha-1)
GET ct-1.vcf (sent as 3.0): VERSION:3.0   GET ct-2.vcf (sent as 4.0): VERSION:3.0
sync initial: token=data:,1796799224-36
sync bad token: HTTP/1.1 403 Forbidden  <D:valid-sync-token/> Invalid sync-token
If-Match wrong 412, right 204, stale 412, If-None-Match * 412
```

Note: the card sent as vCard 4.0 came back as `VERSION:3.0`. Cyrus answers in 3.0 unless the
request says `Accept: text/vcard; version=4.0` (which gave 4.0 for `ct-1`). So Cyrus rewrites
cards it was given.

**Radicale 3.9.3**

```text
wk caldav: HTTP/1.0 301 Moved Permanently Location: /
OPTIONS: DAV: 1, 2, 3, calendar-access, addressbook, extended-mkcol, calendarserver-subscribed
principal: /alice/    calhome=/alice/ cardhome=/alice/     list: only /alice/ (no collections)
PUT event: 201 ETag: "ee40cdd0...72291" (sha-256)
GET ct-1: VERSION:3.0   GET ct-2: VERSION:4.0   Accept: version=4.0 on ct-1: still 3.0
sync token: http://radicale.org/ns/sync/e45776ee...   bad token: 403 <valid-sync-token />
If-Match wrong 412, right 204, stale 412, If-None-Match * 412   DELETE: 200 (with a body)
sync after delete: lists ev-2.ics (404) and ev-1.ics (200)
```

**Baikal 0.10.1 (sabre/dav 4.7.0)** and **Nextcloud 35.0.3**: identical protocol answers except
paths. Baikal: `wk` 302 to `/dav.php`; principal `/dav.php/principals/alice/`; homes
`/dav.php/calendars/alice/` and `/dav.php/addressbooks/alice/`; ETag `"0e0a029ae0fe7ee02a8ade6d80d83b86"` (md5);
vCard 3.0 and 4.0 both stored as given; `Accept` converts; `Content-Type: text/calendar;
charset=utf-8; component=vevent`; token `http://sabre.io/ns/sync/3`; bad token `403` with
`<d:valid-sync-token/>` **and** `<s:sabredav-version>4.7.0</s:sabredav-version>` in the body (a
version leak; Nextcloud leaves it out); `If-Match` wrong 412 (reason phrase `Precondition
failed`), right 204, stale 412; `DELETE` 204. Nextcloud: `wk` 301 to `/remote.php/dav/`;
principal `/remote.php/dav/principals/users/alice/`; calendar home
`/remote.php/dav/calendars/alice/`, address book home `/remote.php/dav/addressbooks/users/alice/`
(the two homes do not share a pattern).

**Xandikos 0.4.11 (image `latest`)**

```text
wk caldav: HTTP/1.1 302 Found Location: /
OPTIONS: DAV: 1, 2, 3, calendar-access, calendar-auto-schedule, addressbook, extended-mkcol,
         add-member, sync-collection, quota, webdav-push
principal: /user/    calhome=/user/calendars/   cardhome=/user/contacts/
Content-Type: text/calendar   (no charset)   Accept: version=... ignored
sync bad token: HTTP/1.1 412 Precondition Failed  <valid-sync-token/> ... is invalid
sync after delete: only ev-1.ics; the member created and deleted after the token is not mentioned
```

**RustiCal 0.11.17**

```text
wk caldav: HTTP/1.1 308 Permanent Redirect location: /caldav     (wk carddav: /carddav)
OPTIONS: dav: 1, 3, access-control      collection: ... calendar-access, webdav-push
principal: /caldav/principal/alice/   (the CardDAV tree has its own: /carddav/principal/alice/)
PUT If-Match wrong ("bogus"): HTTP/1.1 201 Created          <- no 412
PUT If-Match stale: HTTP/1.1 201 Created                    <- no 412
PUT If-None-Match * on existing: HTTP/1.1 409 Conflict      <- RFC 7232 says 412
sync bad token: 207 (full list)     sync after delete: ev-1.ics three times, ev-2.ics 404 twice
```

**Time zone by reference** (`out/<server>/tz-put.txt`): `PUT` of an event with
`DTSTART;TZID=Europe/Zurich` and no `VTIMEZONE` gave 201 on all seven; reading it back, only
Radicale returned a `VTIMEZONE` (it adds one); the other six returned the object without.

**Time range outside the data** (`out/<server>/timerange-out-of-range.txt`): `calendar-query`
for January 2020 returned nothing on six servers; RustiCal returned the one event with a TZID
and no `VTIMEZONE` (`tz-1.ics`, dated December 2026). Radicale answers time ranges correctly
(vdirsyncer's tutorial says it does not: its page is out of date for 3.9.3).

### Bulk seeding (T9): 200 events and 200 cards, 8 `PUT`s at a time, same machine

| Server | Result | Wall time |
| --- | --- | --- |
| Stalwart | 198 x 201 and **2 x 400** events; 200 x 201 cards | 1.2 s |
| Cyrus | all 201 | 12.4 s |
| Radicale | all 201 | 5.8 s |
| Baikal | all 201 | 8.8 s |
| Xandikos | all 201 | 2.9 s |
| RustiCal | all 201 | 1.3 s |
| Nextcloud (SQLite) | 162 + 147 x 201, **38 + 53 x 500** | 8.7 s |

The two Stalwart 400s did not recur: the same 200 files sequentially (as an update) all
succeeded, and a second parallel run into a new calendar gave 200 x 201. I did not catch the
body of the 400s; cause unknown, possibly the new claim-key uniqueness code of 1.2.4 (its
changelog: "folder names, UIDs and DAV resource names are kept unique with database claim keys
instead of in-memory locks"). Nextcloud's 500s are `SQLSTATE[HY000]: General error: 5 database
is locked` (182 log lines): SQLite cannot take parallel writers. Seed Nextcloud serially, or use
MariaDB or PostgreSQL if it is run for scale.

## 5. What each server does differently from its standards

These are the first entries of the deviations register. "Seen" means my own trial output in
`$S/out/`; "tester" means `caldav-server-tester` 1.8.0 on 2026-12-09 (`$S/out/tester/`); "hints"
means python-caldav's `compatibility_hints.py` at its current main
(`github.com/python-caldav/caldav/blob/main/caldav/compatibility_hints.py`, **verified**, read
today, saved as `$S/web/compat_hints.py`).

Standards cited by number and section are held in `references/ref-standards/rfc/dav/`
(rfc4791, rfc6352, rfc6578, rfc6638, rfc3744, rfc4918, rfc5397, rfc6764 are all present
**verified** by `ls`). **RFC 7809 (time zones by reference) and RFC 8607 (managed attachments)
are not in that directory** (it holds `rfc7529`, `rfc7953`, `rfc7986`, `rfc9073` and others).
RFC 7232 (conditional requests) is not in `dav/` either; I searched only that directory.

| # | Server | Departure | Standard | Evidence |
| --- | --- | --- | --- | --- |
| Q1 | Stalwart | `sync-collection` with a token it never issued answers 207 with the whole collection and a new token, not an error | RFC 6578 section 3.2 (precondition `DAV:valid-sync-token`) | Seen (`out/stalwart/01-sync-bad.txt`); tester `sync-token.invalid-token broken`; hints agree |
| Q2 | Stalwart | An initial `sync-collection` lists the collection itself as the first member | RFC 6578 section 3.5 (members only) | Seen (hrefs begin `.../zg-test/`); tester `sync-token.initial-sync quirk`; hints |
| Q3 | Stalwart | A member deleted and created again between two syncs is reported twice (removed, then changed) | RFC 6578 section 3.5 (once per URL) | Tester `sync-token.recreated quirk`; hints |
| Q4 | Stalwart | A member created and deleted after the token is not reported unless another member changed in the same interval | RFC 6578 section 3.5.2 | Seen indirectly (ev-2 was reported because ev-1 changed); hints `sync-token.delete.created-and-deleted` (also Xandikos) |
| Q5 | Stalwart | A vCard sent as 3.0 is stored and answered as 4.0 by default (`vCardVersion` default v4); the card is not returned as sent. With `Accept: text/vcard; version=3.0` it answers 3.0 | RFC 6352 section 6.2.3 and 8.6 (server converts only on request); server docs `stalw.art/docs/collaboration/contact/` | Seen: `GET ct-1.vcf` after a 3.0 `PUT` gave `VERSION:4.0` (`out/stalwart/01-get-ct-1.vcf.txt`) |
| Q6 | Stalwart | Paths take the account's address (`%40`), never the bare name | RFC 6764 (not violated), but a client must not guess | Seen: `/dav/cal/alice/` gives 404; docs say the same |
| Q7 | Stalwart | At most `WebDav.maxResults` (default 2000, **verified** in `stalw.art/docs/ref/object/web-dav/`) members in a `PROPFIND` or `REPORT`; over that, 507 for the collection. Hints: a multiget and a query stop at the limit with 507; a client must batch | RFC 4918 section 9.1 and 11.5 (507 is allowed) | hints (`propfind.limit`, `multiget.limit`, `search.limit`); not tried by me, I seeded 200 |
| Q8 | Stalwart | v1.1 and earlier: a time-range query skips a to-do without `DTSTART`; v1.1 fixed the old-date case. A VEVENT was storable in a calendar advertised as VTODO-only until v1.1. A text search reads an index updated asynchronously, so a just-written object may not be found at once | RFC 4791 section 9.9; 5.3.2.1; 9.7 | hints `stalwart_0_16` and `stalwart_1_1` (probed 2026-11-12 on v1.1; **not re-probed on v1.2.4**) |
| Q9 | Stalwart | `DAV:` header offers `access-control`, but `PROPFIND` of `DAV:acl` on the principal answered 404 | RFC 3744 section 5.5 | Seen: `out/stalwart/principal-props.txt` (status 404 for `acl`) |
| Q10 | Stalwart | A parallel `PUT` run of 200 events gave two 400 answers once | RFC 4918 section 9.7 | Seen once, not reproduced, body not kept |
| Q11 | Stalwart | Basic and Bearer are both offered on 401 | RFC 7235 | Seen (`www-authenticate` twice) |
| C1 | Cyrus | The vCard 4.0 card was returned as 3.0 (conversion by default; 4.0 only on `Accept`) | RFC 6352 section 6.2.3 | Seen (`out-cyrus.txt`: `GET ct-2.vcf: VERSION:3.0`; with `Accept version=3.0` also 3.0) |
| C2 | Cyrus | A second event with an existing UID in another calendar of the same user is refused (`UidConflictAuthorizationError`, 403 `unique-scheduling-object-resource`) | RFC 4791 section 5.3.2.1 (`no-uid-conflict` is per collection) | Tester `save.duplicate-uid.cross-calendar ungraceful`; hints |
| C3 | Cyrus | Deleting a calendar and recreating it on the same name inside a second answers 500 for about a second | RFC 4918 section 9.6 | Tester `delete-calendar fragile`; hints, with an upstream issue number given there (not read by me) |
| C4 | Cyrus | `Schedule-Tag` changes on a PARTSTAT-only update; a to-do is found by a time range only if it starts inside the range | RFC 6638 section 3.2; RFC 4791 section 9.9 | hints `cyrus` (not re-run) |
| C5 | Cyrus | The `latest` image is a development build, not 3.12.5 | n/a | Seen: `Server: Cyrus-HTTP/3.13.8-650-g373ea661b` |
| C6 | Cyrus | `/.well-known/` answers 301, the others 307 or 302 | RFC 6764 section 5 allows any redirect | Seen; a client that follows only 307 or 308 for `PROPFIND` fails |
| R1 | Radicale | Calendar home, address book home and principal are one collection (`/alice/`); a new account has no default collection | RFC 4791 section 6.2.1 and RFC 6352 section 7.1.1 permit it, clients often assume otherwise | Seen (`out/radicale/01-calhome-list.txt`); hints (`get-current-user-principal.has-calendar False`) |
| R2 | Radicale | `/.well-known/caldav` redirects to `/`, 301 | RFC 6764 section 5 | Seen |
| R3 | Radicale | An initial sync lists deleted members with 404; `DAV:limit` ignored; vCard `Accept` version ignored | RFC 6578 section 3.4 and 3.7; RFC 6352 | Tester `sync-token.initial-sync quirk`, `sync-token.limit unsupported`; seen for `Accept` |
| R4 | Radicale | A calendar advertised as VTODO-only takes a VEVENT or VJOURNAL | RFC 4791 section 5.3.2.1 | Tester `supported-components.honoured broken`; hints |
| R5 | Radicale | Adds a `VTIMEZONE` to an object that had a `TZID` and none | RFC 7809 (by reference) lets a server keep it as sent | Seen (`GET tz-1.ics` held `BEGIN:VTIMEZONE`); hints say so |
| R6 | Radicale | `DELETE` answers 200 with a body, not 204; no scheduling, no ACL, no `schedule-inbox-URL` | RFC 4918 section 9.6.1 allows 200; RFC 6638 | Seen |
| R7 | Radicale | Principal and collection search not supported; a `MOVE` with a stale `If-Match` answered 201 | RFC 3744 section 9.4; RFC 4918 section 10.1 | Tester; hints (`move.if-match`) |
| B1 | Baikal (sabre/dav) | An error body carries `<s:sabredav-version>4.7.0` | none; information leak | Seen (`out/baikal/01-sync-bad.txt`) |
| B2 | Baikal | Two objects with one UID are both stored (201) | RFC 4791 section 5.3.2.1 `no-uid-conflict` | hints `baikal` (probed 2026-10-19); not re-run |
| B3 | Baikal | A missing href in a multiget is left out; a `DELETE` with `If-Match` on a missing object answers 412; `DAV:limit` ignored on an initial sync; the install wizard did not create the database by itself | RFC 4791 section 7.9; RFC 4918 | hints; seen for the wizard (T6) |
| B4 | Baikal | Sets of pre-0.11 releases (the only image) | n/a | Seen: Baikal 0.10.1 |
| N1 | Nextcloud | Extra collections in the homes: `contact_birthdays`, `trashbin`, `z-server-generated--system`, `z-app-generated--contactsinteraction--recent` | RFC 4791 does not forbid; a client must filter | Seen (`out-nextcloud.txt`) |
| N2 | Nextcloud | Calendar home `/calendars/alice/` but address book home `/addressbooks/users/alice/`; a deleted calendar stays in a trashbin, so its name is not free until the trashbin is emptied | RFC 4791 section 6.2.1 | Seen; hints (`delete-calendar.free-namespace fragile`) |
| N3 | Nextcloud | `DAV:limit` in a sync cuts the answer without 507 and the token skips the rest; a member removed and recreated is reported as removed only | RFC 6578 section 3.7, 3.5 | hints `nextcloud` (probed 2026-10-13 and 2026-10-24) |
| N4 | Nextcloud | SQLite refuses parallel writers: 91 of 400 `PUT` answered 500 | RFC 4918 | Seen (T9; log `database is locked`) |
| X1 | Xandikos | Single user, `/user/`; any password accepted when none is configured; with `--htpasswd` it demands `--autocert` (HTTPS) | n/a | Seen; `--help` text |
| X2 | Xandikos | A bad sync token gets 412, not 403 | RFC 6578 section 3.2 (the status is a "may") | Seen |
| X3 | Xandikos | A reply to a sync with `DAV:limit` is cut with no 507 and the token skips the rest (1 of 3 changes lost; 23 of 26 on an initial sync) | RFC 6578 section 3.7 | Tester `sync-token.limit broken`, `...initial-sync broken` |
| X4 | Xandikos | A strong ETag is returned though the stored object has its properties reordered; `Content-Type: text/calendar` without charset; vCard `Accept` version ignored; time zones read as floating on 0.4.10 and earlier | RFC 7232 section 2.1; RFC 4791 section 5.2 | Tester `save.etag.matches-stored broken`; seen for the type; hints (fixed on master) |
| X5 | Xandikos | `calendar-user-address-set` is empty though scheduling is advertised | RFC 6638 section 2.4.1 | hints (measured on 0.4.7) |
| S1 | RustiCal | `If-Match` on a `PUT` is not honoured: a wrong tag and a stale tag both give 201 and overwrite the resource. `If-Match: *` on a missing resource creates it | RFC 7232 section 3.1 | Seen (`out/rustical/01-put-ifmatch-wrong.txt`, `-stale`); tester `save-load.mutable.if-match-wildcard broken` |
| S2 | RustiCal | `If-None-Match: *` on an existing resource gives 409, not 412 | RFC 7232 section 3.2 | Seen; tester `save.if-none-match ungraceful` |
| S3 | RustiCal | A sync report repeats a member as many times as it changed (`ev-1.ics` three times, `ev-2.ics` 404 twice); a bad token gives 207 and the full list | RFC 6578 section 3.5 and 3.2 | Seen (`out/rustical/01-sync-after-delete.txt`); tester `sync-token broken` |
| S4 | RustiCal | A time-range query returned an event outside the range when it had a `TZID` and no `VTIMEZONE`; tasks outside the range returned | RFC 4791 section 9.9 | Seen (`timerange-out-of-range.txt`); tester `search.time-range.todo.strict broken` |
| S5 | RustiCal | Passwords work only in the front end; the DAV endpoints want an app token (made through the web UI); no `schedule-inbox-URL`, no `principal-collection-set`, no free-busy (400), two separate principal trees for CalDAV and CardDAV, `/.well-known/caldav` leads to a root that does not advertise `calendar-access` | RFC 5397; RFC 6764 section 6; RFC 6638 | Seen; tester `well-known unsupported`, `freebusy-query ungraceful`; docs `lennart-k.github.io/rustical` (`docs/setup/client.md`) |
| S6 | RustiCal | An event with a `PARTICIPANT` component is refused with 412 | RFC 9073 | Tester `save-load.icalendar.participant ungraceful` |

One result I do not attribute to any server: **every** server, including those with a full
record, got `save-load.event.timezone broken` ("saved but could not be loaded") from
`caldav-server-tester` 1.8.0. It is probably an artefact of the tester or of the container's
Python; I did not look into it.

### Standards support, as advertised and as answered (Q4 of the task)

"DAV" means the token appeared in the `DAV:` header of `OPTIONS` (**verified**, `out/*`).
"Answered" means my trial got a working reply.

| Standard | Stalwart | Cyrus | Radicale | Baikal / Nextcloud | Xandikos | RustiCal |
| --- | --- | --- | --- | --- | --- | --- |
| RFC 4791 CalDAV | DAV, answered | DAV, answered | DAV, answered | DAV, answered | DAV, answered | answered (token only on collections) |
| RFC 6352 CardDAV | DAV `addressbook`, answered | answered (token not seen in the `OPTIONS` I printed) | DAV, answered | DAV, answered | DAV, answered | answered |
| RFC 6578 sync | `sync-collection` report, answered (Q1 to Q4) | answered, correct 403 on a bad token | answered, 403 | answered, 403 | answered, 412 | answered, repeats (T3) |
| RFC 6638 scheduling | DAV `calendar-auto-schedule`; `schedule-inbox-URL` returned | same | none; property 404 | DAV, properties returned | DAV; address set empty (X5) | none |
| RFC 7809 time zones by reference | DAV `calendar-no-timezone`; stores without `VTIMEZONE` | stores without | stores, **adds** one | stores without | stores without | stores without; README: partial |
| RFC 5397 current principal | answered | answered | answered | answered | answered | answered |
| RFC 3744 access control | DAV `access-control`; `acl` property 404 | DAV; `acl` 404 | none | DAV; `acl` returned | none | DAV; `acl` 404 |
| VTODO | stored, queried by `comp-filter VTODO` | same | same | same | same | same |
| vCard 3 and 4 | both stored; answers 4.0 by default (Q5) | both stored; answers 3.0 by default (C1) | stored as sent; no conversion | stored as sent; `Accept` converts | stored as sent; no conversion | stored as sent; no conversion |
| RFC 8607 managed attachments | not in `DAV:`; docs: attachments up to 5 MiB per event (`maxAttachmentsSize`) | DAV `calendar-managed-attachments` | none | none | none | none |
| Push | not in `DAV:`; JMAP push (docs, recalled) | JMAP push (recalled); `Link: rel="subscribe-*"` headers seen, not exercised | none | none (Nextcloud has a separate `notify_push` app, not installed) | DAV `webdav-push` (draft-bitfire, with VAPID keys) | DAV `webdav-push` (collections) |

### Seeding (Q5 of the task)

| Server | Account | Calendars, events, to-dos, address books, contacts in bulk |
| --- | --- | --- |
| Stalwart | `stalwart-cli apply` of an NDJSON plan in recovery mode (upsert, idempotent) | Protocol (400 `PUT`s in 1.2 s). Also JMAP for Calendars and Contacts, and `vandelay` to copy from another CalDAV or CardDAV server |
| Cyrus | `PUT /api/<user>` on the image's admin port 8001 (JSON of mailboxes; also `GET` and `DELETE`); the image has `/api/<user>/pdpa` export and import (zip) in `webserver.pl`, and JMAP calendars (read in the source, not run) | Protocol (400 in 12.4 s, the slowest) |
| Radicale | A file: `htpasswd` (any encryption; plain used) | Protocol; or write `.ics` and `.vcf` files into the storage folder (recalled, not tried) |
| Baikal | Admin form (CSRF token, multipart post) after a form-driven install; or rows in SQLite | Protocol |
| Nextcloud | `occ user:add --password-from-env`; also `occ dav:create-calendar`, `dav:create-addressbook`, `calendar:import` (all seen in `occ list`) | Protocol, **serially**; `occ calendar:import` takes a file |
| Xandikos | None (single user) | Protocol; files in a git directory (recalled); `--defaults` makes the first calendar and address book |
| RustiCal | `rustical principals create` (needs a terminal for the password), or front end login then an app token | Protocol (1.3 s); the front end also imports files (README) |

## 6. Conflicts with the rules, pitfalls, what is unmeasured, the developer's choices, sources

### Conflicts with the rules

- **Rule 3 (adopt, only with approval).** The Compose file, the `stalwart-cli` image, any tester
  (`caldav-server-tester`, `vdirsyncer`, `litmus`) and any Baikal image are dependencies. None is
  adopted here; each needs the developer's approval and an entry in `docs/DEPENDENCIES.md`. In
  particular the licence of `caldav-server-tester` is AGPL-3.0-or-later on PyPI and GPL-3.0 on
  GitHub; used as a separate tool in a container it does not touch our code, but that is for the
  developer to judge (I was told not to ask about licences, so this is only a note for the
  register).
- **Rule 2.** Nothing here needs an `allow` or a rule relaxed. A TypeScript seed tool must pass
  Oxlint with its type check; the Baikal seed does multipart posts and `docker exec`, which are
  ordinary code.
- **Rule 6, rule 8.** Everything above was run on a build today; the Stalwart entries from the
  python-caldav hints were not re-probed on v1.2.4 (marked).
- **Rule 18 and `docs/STANDARDS.md`.** RFC 7809, RFC 8607 and RFC 7232 are missing from
  `references/ref-standards/rfc/dav/`. A stage that cites them needs them added.
- **Rule 10.** Every address in the trials is at the reserved domain `example.test`; nothing private was used. Test passwords (`alice-pass-1`, `any`) are in `$S` only.

### Pitfalls

- Stalwart moves quickly (v0.16 to v1.2.4 in eight months; v1.0 changed the database layout so
  v0.16 data needs migration, per python-caldav's note). A Renovate move of the pin can change the
  seed (the account `credentials` shape was strict) and the answers. The deviations register
  must name the release.
- Stalwart needs the Internet at its first start (WebUI download). CI on `ubuntu-26.04-arm` has
  it; an air-gapped run does not.
- The Cyrus image is a development build with no release tag; Renovate sees only a digest.
- `ckulka/baikal` is community-made, lags the project by two years (0.10.1 against 0.13.1), and
  runs PHP 8.1.34, whose security support ended at the end of 2025 (recalled).
- Docker Compose cannot run one service twice with different environment; Stalwart's seed must
  recreate the service.
- `zsh` expands `$user:name` as a modifier, so a `curl -u "$u:pw"` in an agent shell turned into
  a password prompt (seen once, here); in Bun there is no such risk.
- Nextcloud's rate limits and trashbin make delete-and-recreate unreliable (hints note the same).
- The compatibility checker reads CalDAV only; there is no CardDAV tester.

### Unmeasured

- Stalwart and Cyrus behaviour at the size of the million-message fixture for calendars and
  contacts (rule 7): not tried; only 200 and 400 objects. Stalwart's 2000-member limit (Q7) is
  from the docs and from python-caldav, not from my trial.
- iTIP delivery between `alice` and `bob` (scheduling, RFC 6638) was not exercised on any
  server; only the advertised tokens and properties were read.
- Managed attachments (RFC 8607) were not exercised, only advertised.
- WebDAV-Push (Xandikos, RustiCal) was not exercised.
- Baikal 0.13.1 and sabre/dav 4.7.1 were not run, because no image of them was available.
- `litmus` and `vdirsyncer` were not run. `caldav-server-tester` was not run against
  Nextcloud.
- Radicale on-disk seeding and Xandikos file seeding are recalled only.
- Whether Stalwart v1.2.4 still answers the v0.15-era `/api/principal` calls: not tried.
- Whether the developer's own Baikal image (`ghcr.io/aryonoco/baikal`, labelled "Hardened Baikal
  CalDAV/CardDAV server on FrankenPHP and distroless", seen in the host's image list, tags
  `latest`, `0.12.1`) can be pulled anonymously: a token request for its tag list was refused
  (`DENIED invalid token`), which suggests it is private, but I did not test a pull. I did not
  run it.

### The developer's choices

1. Which Baikal image: (a) `ckulka/baikal` by digest (works today, Baikal 0.10.1, community);
   (b) the developer's own Baikal image if it is to be published; (c) a thin image of our own
   from the Baikal 0.13.1 release zip (`baikal-0.13.1.zip` is a release asset, **verified**),
   which needs a PHP base image and is unmeasured. Weighs: currency (0.13.1 and sabre/dav 4.7.1)
   against one more thing to build and pin.
2. Whether the on-request set (Nextcloud, Xandikos, RustiCal) is wanted, and which of them.
3. Whether Cyrus's development-build image is acceptable as "the Cyrus", given no release image
   exists; the alternative is to build Cyrus 3.12.5 ourselves.
4. Whether `caldav-server-tester` becomes a recipe, and how its AGPL licence is to be recorded.
5. Whether the seed for Stalwart may depend on `stalwart-cli` and its image (a dependency), or
   should speak the management API directly.
6. How accounts are named: Stalwart takes `alice` or the address; the proposal uses `alice` and
   `bob` everywhere, with `example.test` for Stalwart.

### Sources

Pages and files read (all **verified**, 2026-12-09):

- Stalwart: `stalw.art/docs/collaboration/{webdav,calendar,contact,scheduling}/`,
  `.../webdav/settings/`, `.../ref/object/web-dav/`, `.../configuration/bootstrap-mode/`,
  `.../configuration/declarative-deployments/`, `.../install/platform/docker/`,
  `.../migration/import-export/` (saved under `$S/web/sw-*.txt`); GitHub releases of
  `stalwartlabs/stalwart` (v1.2.4 notes).
- GitHub APIs for releases, licences and last push of: Kozea/Radicale, sabre-io/Baikal,
  sabre-io/dav, jelmer/xandikos, lennart-k/rustical, cyrusimap/cyrus-imapd, nextcloud/server,
  tchapi/davis, Alinto/sogo, apple/ccs-calendarserver, apple/ccs-caldavtester,
  CalConnect/caldavtester, pimutils/vdirsyncer, notroj/litmus, python-caldav/caldav,
  python-caldav/caldav-server-tester.
- Registries: `docker buildx imagetools inspect` (Docker Hub, ghcr.io), ghcr and Docker Hub tag
  lists, PyPI JSON for `vdirsyncer`, `caldav`, `caldav-server-tester`; GitLab API for DAViCal.
- `github.com/lennart-k/rustical` README and `docs/setup/client.md`,
  `docs/installation/configuration.md`.
- `vdirsyncer.pimutils.org/en/stable/tutorials/{radicale,baikal,nextcloud,xandikos}.html`.
- `calconnect.org/about/technical-committees/tc-tester/` and
  `calconnect.org/publications/ioptestevent40rpt.pdf` (search snippets only).
- `github.com/python-caldav/caldav/blob/main/caldav/compatibility_hints.py` (read in full for
  the profiles of Stalwart, Cyrus, Radicale, Baikal, Xandikos and Nextcloud).
- `~/projects/jmap-client/.devcontainer/docker-compose.yml`, `scripts/seed-stalwart.sh`,
  `scripts/seed-cyrus.sh`, `scripts/require-live-targets.sh`, `justfile` (the model).

### Housekeeping

Containers, volumes (`zg3c_*`) and the network were removed. Images I pulled and removed:
`ghcr.io/kozea/radicale:3.9.3`, `ghcr.io/jelmer/xandikos:latest`,
`ghcr.io/lennart-k/rustical:0.11.17`, `ckulka/baikal:latest` and `:experimental`,
`nextcloud:35.0.3-apache`, `python:3-slim`. I left alone the Stalwart `v1`/`v1.2.4`, Cyrus
`latest` and `ghcr.io/stalwartlabs/cli` images: they were not in my `docker images` snapshot
(`$S/images-before.txt`) but were already present when I pulled (`Image is up to date`), so
another researcher or project holds them. About 3.7 GB was pulled for my own use, inside the
6 GB budget. `$S/images-after.txt` lists what remains.
