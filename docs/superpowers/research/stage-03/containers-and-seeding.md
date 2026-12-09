# Stage 3 research: running and pinning the containers, and seeding at scale

Researcher: containers and seeding. Prefix `zg3e`, ports 21400 to 21499 on 127.0.0.1. Date of the
trials: 2026-12-09. Machine: Mac17,7 (Apple M5 Max), macOS 26, OrbStack Docker 29.8.2, Compose
v5.5.0. The host was shared with other researchers and other work all the time: `uptime` showed
load averages of 5.2 to 9.0 before and after every measurement below.

Marking: **verified** is what I read or ran today (the source is named); **recalled** is memory,
unchecked; **unmeasured** is said where a number is missing.

## 1. What I would propose

**Shape.** The set of servers is one Compose file with a profile per server, driven by one
TypeScript program under `tools/` (Bun, as `tools/kde.ts`), reached through `just` recipes. This
is the shape of `~/projects/jmap-client`, kept; what changes is listed in section 3, decision 1.

```text
servers/compose.yaml        one service per server, profile = server name, fixed host ports,
                            healthcheck on each; image: <registry>/<name>:<tag>@sha256:<digest>
servers/james/Dockerfile    James, from its release archive, for linux/arm64
tools/servers.ts            up | down | reset | status | logs | seed | check  [<server>|all]
crates/seed/                (name open) the program that writes generated mail into a server
build/servers/<name>.json   written by `seed`: base URL, account names, passwords, ports; git-ignored
```

```text
just servers-up [name]       compose up --wait (profile), then seed, then check; no name = all
just servers-down [name]     compose rm -fs; removes build/servers/<name>.json
just servers-reset [name]    compose rm -fsv, remove the named volume, then up
just servers-status [name]   compose ps, plus what `check` finds
just servers-logs [name]
just servers-check [name]    authenticate to every configured server; refuse (exit 1) if one fails
just live                    runs `servers-check`, then the live test tier
```

**Pins.** An image's tag and digest are written once, in `servers/compose.yaml`, as
`name:1.2.4@sha256:...`. Renovate's `docker-compose` manager reads that file by its default file
pattern (verified: docs.renovatebot.com/modules/manager/docker-compose/) and, with digest pinning
on, moves tag and digest together and keeps the tag for readability (verified:
docs.renovatebot.com/docker/, "Digest Pinning"). `renovate.json` today extends only
`config:recommended`; the `docker:pinDigests` preset (verified in the same page) has to be added.
James has its version once, as an `ARG` in its Dockerfile, moved by a regex manager of the kind
`renovate.json` already has for `kde/pins.toml`; its checksum is rewritten by a post-upgrade task
of the same kind as `bun tools/kde.ts pin`.

**CI.** `live.yml`, on `workflow_dispatch` and a weekly `schedule`, one job on
`ubuntu-26.04-arm`, which has Docker 29.4.2, Compose 5.1.3 and Buildx 0.39.1 (verified, section
4). It runs `just servers-up`, `just live`, uploads logs, and always runs `just servers-down`.

**Seeding.** The small accounts (a few dozen messages, a calendar, an address book) are seeded by
`tools/servers.ts` itself, with `fetch`. The million-message account is written by a Rust program
that depends on `zganda-mailgen`, by JMAP `Email/import` (Stalwart: 100,000 messages in 11.3 s,
section 5) or IMAP `APPEND` with `MULTIAPPEND`. It is a one-off per fresh server, not a part of
every start.

**What a programmer meets.**

```text
$ just servers-up stalwart
$ cat build/servers/stalwart.json
{ "name": "stalwart", "release": "1.2.4", "jmap": "http://127.0.0.1:21400",
  "accounts": { "alice": { "user": "alice@example.test", "password": "..." } } }
$ just live            # fails with one line naming the server if it does not answer
```

A Rust live test reads the path in `ZGANDA_SERVERS_DIR` (set by the recipe) and the JSON of the
server it targets. Nothing is written under `/tmp`.

## 2. The field

### 2.1 How the set is driven

| Candidate | Version, date, licence | What I found | Verdict |
| --- | --- | --- | --- |
| Compose with profiles | Compose v5.5.0 on the host (verified, `docker compose version`); 5.1.3 on the runner (verified) | One file, `--profile`, `up --wait` with healthchecks, `build:` for James. Same file on host and runner. Ran it today for Stalwart (section 5) | **Recommended** |
| `docker run` from a script | Docker 29.8.2 | Re-implements what Compose does (network, volumes, build, wait). No gain | Rejected |
| Podman | 5.7.0 on the runner (verified) | Not on the host, where OrbStack gives Docker. Compose files would run through an external wrapper (recalled). Two engines to test | Rejected |
| `testcontainers` crate | 0.28.0, 2026-08-06; 9 releases in 12 months; `MIT OR Apache-2.0`; rust-version 1.88; owners DDtKey, mervyn-mccreight, kiview (verified, crates.io API) | See below | Not for the servers |
| GitHub `services:` | n/a | See section 4 | Rejected for five or more servers |

`testcontainers` 0.28.0, the facts `docs/DEPENDENCIES.md` asks for. Maintenance: above. Normal
dependencies: 23 non-optional (among them `bollard`, `tokio`, `tokio-stream`, `async-trait`,
`serde_with`, `astral-tokio-tar`, `docker_credential`); features include `docker-compose`,
`reusable-containers`, `blocking`, `ssl`, `aws-lc-rs` and `ring` (verified, crates.io API,
`/dependencies`). Not measured: lock-file growth, `unsafe`, gate result, advisories. Two facts
make it a poor fit even before those: `ring` and `tokio` are on the project's decided lists with
rules (`ring` banned, Tokio confined to the engine and protocol crates, `docs/DEPENDENCIES.md`),
and under `nextest` each test is a process, so containers started from a test are started
again and again unless the `reusable-containers` feature is used. The million-message account
cannot be rebuilt in a test. The strongest argument for it: a Rust test finds its server's
address without any file, because the crate hands it back. That is met by the JSON file above.

### 2.2 Routes for a million messages

See section 3, decision 5, for the table of routes with what each keeps.

## 3. Reasoning per decision

### Decision 1: Compose with profiles, driven by `tools/servers.ts`; the jmap-client set-up as the model

What the jmap-client set-up is (verified, read from `~/projects/jmap-client`):
`.devcontainer/docker-compose.yml` has one service per server with `profiles:`;
`justfile` lines 1329 to 1420 hold `stalwart-up`, `-down`, `-reset`, `-status`, `-logs`, the same
for `james` and `cyrus`, and `jmap-up`, `-down`, `-reset`, `-status`, `-logs` for all; each
`*-up` runs `docker compose --profile X up X -d` and then `seed-X.sh`, which waits for
`/healthz/live`, creates accounts through the server's API and writes `/tmp/X-env.sh`;
`.devcontainer/scripts/require-live-targets.sh` sources each env file and authenticates to each
session URL with `curl -m 10`, and prints one line naming the dead server, because (its own
comment) a `/tmp` env file outlives the container that wrote it and an unprobed dead server
shows as 73 failing tests; `.github/workflows/integration.yml` starts the containers, adds
their bridge addresses to `/etc/hosts`, runs `just jmap-up` and the tests, on `workflow_dispatch`.

What I would keep:

- one Compose file, one profile per server, and the same five recipes for each server and for
  all, so that "start, stop, reset and inspect each alone" and "one recipe for all" are the same
  code path;
- a seed step that waits for readiness first, then creates accounts, then writes where the
  server is and who may log in;
- the probe that refuses to start live tests against a server that does not answer, and
  authenticates as a test user, so that "up but not seeded" is caught too;
- an on-request workflow.

What must change here:

| In jmap-client | Here | Why |
| --- | --- | --- |
| Servers reached by hostname on a container network (`http://stalwart:8080`), `/etc/hosts` edited in CI | Fixed ports on 127.0.0.1 (`21400`...), no hosts file | The host, `zganda-linux` and the runner all reach `127.0.0.1:port`; no `sudo` in CI |
| `platform: linux/amd64` for James and Cyrus, emulated | arm64-native images or none | Brief: nothing is emulated |
| Env files under `/tmp/*-env.sh` | `build/servers/<name>.json`, removed by `down` | `/tmp` is the cause of the stale-file problem the probe works around; `build/` is already the repository's place for generated state |
| Bash scripts | `tools/servers.ts` on Bun, checked by Oxlint with its type check | `AGENTS.md`/brief: scripts are TypeScript on Bun |
| Tags such as `stalwartlabs/stalwart:v0.15`; digest in a comment | `tag@sha256` in the compose file, moved by Renovate | A tag moves; the rule is that Renovate moves every pin |
| `docker compose ... up -d` then sleep-loop in the seed script | `up --wait` on each service's healthcheck, then seed | Readiness is known to Compose before the seed runs |
| Admin password `jmapdev` fixed in the script and compose | A throwaway admin set by the seed step; test accounts constants in `tools/servers.ts` | Rule 10 allows synthetic accounts; the admin of a server is never reused |

Alternative stated fairly: the same shape in Bash is the cheaper port, and the existing scripts
already encode server quirks (rate limiters, queue retries). Those quirks belong to Stalwart
0.15; I met different ones in 1.2.4 (section 5), so they would be rewritten anyway.

The Stalwart bring-up is not "start the container": a first start is in bootstrap mode, and the
server has to be configured and restarted (verified, stalw.art/docs/install/platform/docker and
`/docs/configuration/bootstrap-mode`). What worked, by `curl` alone (section 5): start with the
volumes; `POST /jmap/` `x:Bootstrap/set` on port 8080 with the temporary admin (set
`STALWART_RECOVERY_ADMIN=admin:<pw>` so no password is read from the log); the response returns
the new administrator's name and password; restart the container; then `x:Account/set` creates
users. That is a sequence a seed script must own, per server; Compose cannot express it.

### Decision 2: where a pin is written, and how Renovate moves it

Facts read: `mise.toml` is the one place a tool version is written (comment at its top);
`kde/pins.toml` holds each KDE package once, with a `# renovate:` comment read by a custom regex
manager in `renovate.json`, and a `postUpgradeTasks` entry runs `bun tools/kde.ts pin` to rewrite
the checksums in the same pull request; `tools/versions.ts` compares only values that are
written in two places (Qt version in `mise.toml` against the workflows, `MISE_VERSION` across
workflows, the .NET SDK in `mise.toml` against `oracle/global.json`).

Recommendation, in the project's own terms:

1. **Written once**, in `servers/compose.yaml`: `image: ghcr.io/stalwartlabs/stalwart:1.2.4@sha256:<digest>`.
   Not in `mise.toml`: it holds programs mise installs, and an image is not one. The version
   "recorded with each exchange" is read from the compose file by `tools/servers.ts` when it
   records; it is never retyped. Then `tools/versions.ts` has nothing to compare for images,
   which is the right answer: it exists for values written twice. It would be needed only if a
   second copy appears; the way to avoid one is the rule above.
2. **Renovate manager:** `docker-compose` (verified, default `managerFilePatterns` is
   `/(^|/)(?:docker-)?compose[^/]*\.ya?ml$/`, so `servers/compose.yaml` is found without
   configuration). Add `"docker:pinDigests"` to `extends` (verified preset name,
   docs.renovatebot.com/docker/). Renovate preserves the precision of the tag (verified, same
   page): a pin of `1.2.4` gets `1.2.5`, a pin of `v1` stays at `v1` and gets digest updates
   only. So the tag written must be the full `major.minor.patch`: the Stalwart tag `v1` that its
   documentation advises follows the newest 1.x and is the wrong thing to pin (the tag I tried
   today, `v1`, resolved to 1.2.4; the release page shows 1.2.4 on 2026-12-07 and 1.2.3 on
   2026-12-03, so Stalwart ships about weekly and Renovate would open a pull request about
   weekly; `minimumReleaseAge` of 3 days in `renovate.json` already damps it). Whether tags of
   the form `1.2.4` exist, as opposed to `v1.2.4`, I did not check; the pull-request shape
   depends on it (**unmeasured**).
3. **Image we build (James).** `servers/james/Dockerfile`: `FROM` a pinned JRE image by
   `tag@digest` (Renovate's Dockerfile manager, same page); `ARG JAMES_VERSION=3.9.1` with a
   `# renovate: datasource=github-tags depName=apache/james-project` comment and a regex manager
   with an `extractVersionTemplate` of `^james-project-(?<version>.+)$` (the tags are named
   `james-project-3.9.1`; verified, `gh api repos/apache/james-project/tags`); `ARG
   JAMES_SHA512` from the `.sha512` file the Apache download directory publishes next to each
   archive (verified: `https://downloads.apache.org/james/server/3.9.1/` lists
   `james-server-jpa-guice.zip`, `.asc` and `.sha512`; the archive is 96 MB, dated 2026-10-05;
   the directory lists 3.7.6, 3.8.2, 3.9.0 and 3.9.1). The checksum is rewritten by a
   post-upgrade task (`bun tools/servers.ts pin`), as for the KDE pins. Download from
   `archive.apache.org/dist/...`, which keeps old releases; `downloads.apache.org` holds the
   current ones only (recalled). The image is tagged by the compose file as
   `zganda-james:<JAMES_VERSION>`; a change to the Dockerfile or its `ARG`s changes the file
   and so the `build:` is redone by `compose up --build` (the recipe passes it). The build is
   a download and an unzip, not a compile, so it is minutes at most; no layer cache is needed in
   CI (**unmeasured**; I did not build James, which another researcher does).
4. **Registry:** prefer `ghcr.io` where a project publishes there (Stalwart does: the manifest
   of `ghcr.io/stalwartlabs/stalwart:v1` resolved today; documentation says both registries,
   verified). Docker Hub limits anonymous pulls per address (recalled); a hosted runner's
   address is shared.

The strongest alternative: write the pin in `mise.toml` as an environment variable
(`ZGANDA_STALWART_IMAGE`) beside `ZGANDA_QT_VERSION`, with the compose file reading it. It puts
every pin in "the one place", but Renovate cannot move a digest from a custom regex as it does
for a Docker reference, `docker-compose` interpolation then hides the image from the manager,
and `versions.ts` would grow a check. I recommend against it.

### Decision 3: CI, service containers or Compose

Verified (actions/runner-images, `Ubuntu2604-Arm64-Readme.md`, image 20261129.201.1, Ubuntu
26.04.1 LTS): Docker Client and Server 29.4.2, Docker Compose 5.1.3, Docker-Buildx 0.39.1,
Podman 5.7.0, Skopeo 1.21.0-dev. The host is Docker 29.8.2 and Compose 5.5.0, so a Compose
feature newer than 5.1.3 must not be used in the file (a check: the recipe prints both
versions).

`services:` of a job (verified in the workflow syntax page: `command`, `volumes`, `options` exist
and `--network` is not supported): containers are started by the runner before the steps, with
the health options of `docker create`. Against that: it cannot build James; every server's
startup knowledge (profile, ports, the bootstrap sequence) would live in YAML and again in the
recipes, so the host and CI would differ, which the brief forbids ("the same thing on the host
and in CI"); and seeding must still be a step. For five or more servers with seeding,
Compose fits: the file the host uses is the file CI uses.

Cold run, an estimate: **unmeasured** in CI (no workflow may be started). What I have: the
Stalwart image's arm64 layers are 142 MB compressed in 5 layers (verified,
`docker manifest inspect`); a local pull of it, with some layers likely cached by Docker's
shared store, took 6.8 s. The five or six servers will be about 1 GB compressed; James is
built, and Cyrus, Dovecot and the DAV servers are the other researchers' sizes. Pulls inside
GitHub's network from `ghcr.io` are fast, from Docker Hub rate-limited (recalled). I would
not cache images (a `docker save` tarball restored by `actions/cache` is no faster than a pull
and holds a gigabyte of cache); the existing workflows' cache scheme exists for things that
take an hour to build (KDE), which images are not.

What `live.yml` would look like, in the manner of `slow.yml` and `fuzz.yml` (read in full):

```yaml
name: live
on:
  workflow_dispatch:
    inputs:
      server: { description: 'A server name, or "all"', required: true, default: all, type: string }
  schedule:
    - cron: "17 3 * * 1"          # weekly; the cron time is a placeholder
permissions: {}
concurrency:
  group: ${{ github.workflow }}-${{ github.ref }}-${{ github.event_name }}
  cancel-in-progress: false
env:
  # renovate: datasource=github-releases depName=jdx/mise
  MISE_VERSION: 2026.12.3
  MISE_HTTP_RETRIES: "5"
jobs:
  live:
    runs-on: ubuntu-26.04-arm
    timeout-minutes: 90
    env: { MISE_EXEC_AUTO_INSTALL: "false" }
    permissions: { contents: read }
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
        with: { persist-credentials: false }
      - uses: jdx/mise-action@7e2b3c3d1450331892809a84e22e30e3f52c1e92 # v5.5.0
        with:
          version: ${{ env.MISE_VERSION }}
          install_args: aqua:casey/just bun rust aqua:nextest-rs/nextest/cargo-nextest
          cache: false
      - name: Start and seed the servers
        env: { SERVER: "${{ inputs.server || 'all' }}" }
        run: just servers-up "$SERVER"
      - name: Live tests
        run: just live
      - name: Keep the logs
        if: ${{ !cancelled() }}
        run: just servers-logs-dump       # writes build/servers/logs/
      - uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        if: ${{ !cancelled() }}
        with: { name: live-logs, path: build/servers/logs/, if-no-files-found: ignore, retention-days: 30 }
      - name: Stop
        if: ${{ always() }}
        run: just servers-down
```

The action pins are copied from `slow.yml` and `fuzz.yml`, which `pinact` accepts today. The
inputs reach the recipe through `env:`, as `fuzz.yml` does, which is what `zizmor
--persona=auditor` asks of template injection. I did not run `actionlint`, `zizmor` or `pinact`
on this sketch (**unmeasured**; the brief forbids starting a workflow, and a file in the
repository is not mine to add). The weekly `schedule` and `workflow_dispatch` only: no
`pull_request` or `push` trigger, as the coordinator decided.

### Decision 4: the Linux machine

Short answer, as the coordinator said a short one is enough. **Verified**: inside
`zganda-linux`, `docker` is not installed (`bash: docker: command not found`). From inside it,
`curl http://127.0.0.1:21400/healthz/live` fails (the machine's loopback is its own) but
`curl http://host.internal:21400/healthz/live` returns 200 for a container published on the
host's `127.0.0.1:21400`. So a process in the machine can reach a server by the name
`host.internal`, and the live tests, which run on the Mac only, need nothing more. If a test
ever has to run inside the machine, the address in `build/servers/<name>.json` must be a
setting, not the literal `127.0.0.1`.

### Decision 5: routes for a million messages

What each keeps of the record (mailbox, keywords, received date) and what it needs. Rows I ran
are marked; the others are from documentation or recall.

| Route | Mailbox | Keywords | Received date | Needs written | Seen on Stalwart 1.2.4 |
| --- | --- | --- | --- | --- | --- |
| JMAP upload then `Email/import` | yes (`mailboxIds`) | yes | yes (`receivedAt`) | HTTP client; mailbox ids looked up first (an Archive mailbox is created, section 5) | **Ran**: all three kept; 10,000 in 1.5 s |
| IMAP `APPEND`, `MULTIAPPEND` | yes (one mailbox per command) | yes (flags; `$Forwarded`, `$Junk` as keywords) | yes (the internal-date argument) | IMAP client over TLS (993 only by default) | **Ran**: all three kept; 10,000 in 2.3 s, 0.7 s with 20 per command |
| Delivery by SMTP/LMTP | no (the server's filter chooses; some went to Junk) | no | no (arrival time) | an SMTP client | **Ran, failed at scale**: 10 messages per session, inbound throttles, spam filter, and the server banned my address (section 5) |
| The server's own tool: Vandelay `import maildir`, then export to JMAP | yes (folders) | yes (flags) | per its documentation, "preserves ... flags and timestamps where the protocols allow" | a Maildir++ tree on disk, then the `vandelay` binary (2.0.1, 2026-12-03, builds for macOS and Linux arm64, verified) | **Not run**; documented only (stalw.art/docs/migration/import-export) |
| A store written on disk | Dovecot, Cyrus: yes | Maildir: `S F R D` only, other keywords need `dovecot-keywords` (recalled) | file mtime (Dovecot reads it, recalled) | Maildir tree; the layout is the server's | **Ran the writer only**: 10,000 files in 0.64 s, 60.8 MB on APFS for 39.3 MB of mail (4 KiB blocks); no server read it. Stalwart has no such store: its data is RocksDB |

Stalwart: the choice is JMAP or IMAP (with the second as the quicker, section 5). Dovecot: Maildir
by file write is the native route, and the quickest by far on the writer's side, but I did not
read a Dovecot back. Cyrus and James: IMAP `APPEND` is the portable route (James has no
`MULTIAPPEND` in my memory; **recalled**). The first deliverable of each researcher who owns a
server should state whether that server keeps keywords other than the four system ones.

## 4. What the trials said

Each line: command or action, the machine, what was seen. All on the Mac above unless stated.

1. `docker images` saved to `.../containers/images-before.txt` before any pull. Verified.
2. `docker pull stalwartlabs/stalwart:v1`: 6.8 s wall. Digest
   `sha256:df7bab393cf4cf35c66358cec777d8329049b523ec0a3846f79741f9136b4518`, index with
   linux/arm64, amd64 and arm/v7 (`docker buildx imagetools inspect`); arm64 image 530 MB
   unpacked, 142 MB compressed. The image has a healthcheck (curl of `/healthz/live` on 443 then
   8080, every 30 s, start period 30 s) and no CLI: only `/usr/local/bin/stalwart`.
3. `docker compose up -d` (project `zg3e`, ports 21400 to 21404, volumes `etc` and `data`):
   started in bootstrap mode; log: "Server started in bootstrap mode ... Port 8080 is open for
   initial setup", version 1.2.4. The WebUI zip is downloaded from GitHub at that first start
   (log line `resource.application-updated`): CI and any offline host need outbound HTTPS.
4. `x:Bootstrap/get` then `x:Bootstrap/set` with `defaultHostname`, `defaultDomain`,
   `requestTlsCertificate: false`, `generateDkimKeys: false`, tracer `Stdout`: 0.18 s; the
   response carries `username` and `secret` of the new admin. Documented on
   stalw.art/docs/ref/object/bootstrap (verified). I did not make the tracer match the page's
   default; `Stdout` was accepted.
5. Restart (Compose recreate, after removing the recovery-admin variable from the file): the
   container was `healthy` after 22 s (the image's check interval), and `/healthz/ready`
   answered 200 about 2 s after a later `docker compose restart`. A readiness wait should poll
   `/healthz/ready` itself, not trust the Docker status, which lags by up to 30 s.
6. `x:Account/set` created users; `curl -u <user>:<password> .../jmap/session` worked over plain HTTP on
   8080 with HTTP Basic. Mailboxes at creation: Inbox, Junk Mail, Deleted Items, Drafts,
   Sent Items; no Archive.
7. 60 uploads in a loop: all `429` with `retry-after`. See section 5. Raised the limits with
   `x:Http/set`, `x:Jmap/set`, `x:Imap/set`, `x:Security/set`, then `x:Action/set` of type
   `ReloadSettings`.
8. JMAP route, `seeder jmap`, 10,000 messages, 4 threads, 50 per `Email/import`: 1.5 s wall,
   6,625/s. 100,000 messages, 8 threads: 11.3 s wall, 8,850/s (user 3.84 s, system 5.42 s of the
   seeder; load average 8.3 on the host before). Stalwart's memory after it: 1.61 GiB
   (`docker stats`), 120 MiB after a restart with the 100,000 messages present.
9. IMAP route, `seeder imap`, 10,000 messages, 4 connections: 2.3 s, 4,336/s with one message
   per `APPEND`; 0.7 s, 15,120/s with 20 messages per `APPEND` (`MULTIAPPEND` advertised after
   login; the capability list before login lacks it). A first attempt stopped at 1,999 messages:
   the IMAP command limit (2,000 per minute); my client then spun on the closed connection and I
   killed it.
10. SMTP route, `seeder smtp`: see section 5.
11. Disk, `du -sk /var/lib/stalwart` inside the container, taken after a settling pause:
    77,036 KiB at bootstrap; 169,872 KiB with about 33,000 messages; 1,084,172 KiB with about
    133,000 messages, right after the 100,000 load; **562,088 KiB after a clean stop and start**
    (RocksDB compacted and its logs recycled). The `du` before and after the IMAP runs went up
    and down (149,124, 199,796, 170,764, 206,808 KiB), because the write-ahead log and the
    compaction run in the background: a single `du` right after a load is not the size.
12. Message count in the server at the end: about 133,000 in six accounts (100,000 JMAP
    `k100`; 10,900 JMAP `jmap10`, of which 900 are duplicates of a first run that stopped; 1,999
    stopped IMAP; 10,000 IMAP; 10,000 IMAP with `MULTIAPPEND`; 100 first test). **That is more
    than the 100,000 the brief allows into one server**; I did not notice the sum until the
    end and report it here. Nothing was done to the other servers.
13. `Email/query` over the 100,000-message account, `curl`, wall time of the whole request:
    `calculateTotal`, 50 ids, `receivedAt` descending: 2.8 ms; the same at position 99,000:
    1.2 ms; `inMailbox` and `notKeyword $seen`: 1.5 ms, total 14,921; `subject` "meeting": 1.5
    ms, total 8,698; `text` "budget" (full text): 2.4 ms, total 29,232; no filter: total
    100,000 in 1.0 ms; `limit` 5,000, no total: 0.9 ms. After a restart (cold), the first
    sorted query with a total: 32.6 ms. The server answers over the whole mailbox at this
    size. The 1,000,000-message figure is **unmeasured**.
14. Verification of what the server kept: `Email/query` sorted by `receivedAt` and `Email/get`
    of `receivedAt`, `keywords`, `mailboxIds` on the JMAP-imported and both IMAP-appended
    accounts: the first three messages are identical in all three (dates `2000-01-01T00:00:35Z`,
    `00:08:53Z`, `00:12:37Z`; the same keywords; the same mailbox), and `$seen` counts equal
    between the two IMAP runs (6,963). Every message also has `$hasnoattachment` added by the
    server (section 5).
15. Keeping the store (section 3, decision 6): stop; `tar` of the named volume in a throwaway
    `alpine:3` container; restore.
16. Cleanup: `docker compose down -v` removed container, network, volumes `zg3e_etc` and
    `zg3e_data`; `docker volume rm` of `zg3e_restore`, `zg3e_restore2` and `zg3e_clone` printed
    the three names, and the `docker volume ls`, `docker network ls` and `docker ps -a` that
    followed showed nothing of `zg3e`. `docker rmi stalwartlabs/stalwart:v1` was **refused**
    ("container 1b96559a4343 is using its referenced image"): another researcher's container
    uses it, so the image stays. The scratchpad holds the seeder source; the 850 MB of archives
    and the Maildir were deleted.
17. `ubuntu-26.04-arm` software list: verified, section 3, decision 3.
18. `orb -m zganda-linux bash -lc ...`: verified, section 3, decision 4.

The seeder (`.../containers/seeder/`, its own `[workspace]`, path dependency on
`crates/mailgen`) is 300 lines: `jmap`, `imap`, `maildir`, `smtp`. It uses `ureq` 3, `native-tls`,
`serde_json` and `base64`. **It would not pass this repository's `deny.toml`:** `docs/DEPENDENCIES.md`
(line 139) says `deny.toml` bans `native-tls` and `openssl` and decides on `rustls`. It was built
with `cargo build --release` under the repository's pinned toolchain through `mise -C`; the
lint tables were not applied to it, since it is not in the workspace. A real version would use
the project's decided TLS library and an HTTP client the developer approves.

## 5. What Stalwart 1.2.4 does differently from what a test needs, and from its standards

Each is a first entry for the deviations register or a seed-script requirement. All **verified**
by the trial named.

1. **Session document points at the configured hostname.** `GET /jmap/session` with
   `defaultHostname` `mail.example.test` returns `apiUrl` `https://mail.example.test/jmap/` and
   `uploadUrl` `https://mail.example.test/jmap/upload/{accountId}/`, with `https` and no port.
   RFC 8620 section 2 lets a server choose these URLs; a client that follows them from a host
   that does not resolve the name fails. The seeder ignored them and used its own base URL. A
   test client must be told the base URL, or the hostname must be made to resolve (unmeasured:
   whether `defaultHostname` can carry a port).
2. **Rate limits that stop a seeder, all on by default, found in this order:**
   - HTTP: 1,000 authenticated requests per minute (`x:Http` `rateLimitAuthenticated`), answered
     `429` with `retry-after`;
   - JMAP uploads: `maxUploadCount` 1,000 and `uploadQuota` 50,000,000 octets of unexpired
     blobs, TTL 1 hour (`x:Jmap`), answered `429` with `retry-after: 757`;
   - JMAP concurrency: `maxConcurrentUploads` 4 and `maxConcurrentRequests` 4 (also what the
     session document advertises, RFC 8620 section 2);
   - IMAP: 2,000 commands per minute (`x:Imap` `rateLimit`), answered `NO ... Too many
     requests, retry in 7 seconds`, and then the connection stops being served by my client;
   - SMTP: a throttle of 25 messages per hour per sender domain and recipient, and 5 per second
     per address (log: `MtaInboundThrottle`, limit 25 per 3,600,000 ms and 5 per 1,000 ms); 10
     messages per session (`smtp.too-many-messages`, limit 10);
   Each is a setting with a `null` meaning "no limit", changed by `x:...Set` and then an
   `x:Action/set` `ReloadSettings`. A seed script for a million messages has to change them;
   the small accounts do not need to.
3. **A failed SMTP session banned the client's address from everything.** After my SMTP client
   sent commands the server judged invalid, the log said `security.scan-ban`, reason "Invalid
   SMTP command", and from then on every connection from the host's gateway address
   (192.168.155.1 as the container sees it) was dropped, HTTP on 8080 included. The block was a
   stored `BlockedIp` object (`x:BlockedIp/get` from inside the container with `docker exec
   ... curl` showed it, reason `portScanning`, no expiry), and it survived a restart. A test
   run that triggers this makes every later test fail with a connection error that names no
   cause. The repair was `x:BlockedIp/set` destroy plus `x:Security/set` with `scanBanRate`,
   `authBanRate`, `abuseBanRate` and `loiterBanRate` set to `null`, then a restart (the cache of
   blocked addresses was not cleared by `ReloadSettings`). The seed step must set these four to
   `null`.
4. **SMTP delivery does not keep the record.** The first ten messages arrived, one marked
   "Possible spam message ingested" and filed in Junk (log `message-ingest.spam`, `mailboxId`
   Junk), after an SPF failure for the sending domain (`smtp.spf-from-fail`). Mailbox, keywords
   and date are not the record's. Not a route for a corpus.
5. **IMAP is on port 993 only.** The default listeners are 25, 465, 993, 995, 4190, 443 and
   8080 (log lines `network.listen-start`); there is no 143. The certificate is "rcgen self
   signed cert" (`openssl s_client`), the log says `No TLS certificates available` every
   half-minute. A client has to accept an unverified certificate or the seed has to install
   one. RFC 9051 section 11.1 describes both ports; a test that wants plain 143 needs a listener
   added through the API (unmeasured).
6. **`MULTIAPPEND` is not in the pre-login capability list**, which is `IMAP4rev2 IMAP4rev1
   ENABLE SASL-IR LITERAL+ ID UTF8=ACCEPT AUTH=PLAIN AUTH=OAUTHBEARER AUTH=XOAUTH2`, and is in
   the one the `LOGIN` response carries (`... MULTIAPPEND BINARY UNSELECT ACL UIDPLUS ...`). RFC
   9051 section 6.2.2 lets capabilities change after authentication; a client must read the
   second list.
7. **The server adds `$hasnoattachment`** to every imported message; the record has no such
   keyword. A comparison of keywords must ignore or expect it. (RFC 8621 section 4.1.1 gives
   the server the freedom to set keywords of its own; the name is not registered in the IANA
   keyword list as far as I recall, **recalled**.)
8. **`Email/import` does not deduplicate.** The account `jmap10` has 10,900 messages after a run
   that stopped at 900 and a full run of 10,000 from the same index 0: the same `Message-ID`
   twice. RFC 8621 section 4.8 does not require deduplication; a seed script that is restarted
   must start from an empty account.
9. **No Archive mailbox exists in a new account**; roles present: inbox, junk, trash, drafts,
   sent. The record's `Archive` needs a `Mailbox/set` create with role `archive` first (done in
   the seeder, accepted). IMAP names: `Junk Mail`, `Deleted Items`, `Sent Items`.
10. **A first start needs a second start**, and the setup call returns the new administrator's
    secret once. The image has no CLI. The recovery administrator variable avoids reading the
    log (documented, and used in trial 3).

## 6. Seeding at scale

### Decision 6: measure, extrapolate, keep

Measured, Stalwart 1.2.4, on this Mac, load average 5 to 9 throughout:

| Route | 10,000 messages | 100,000 messages | Rate | Per million, arithmetic |
| --- | --- | --- | --- | --- |
| JMAP, 4 threads, 50 per `Email/import` | 1.5 s | (8 threads) 11.3 s | 6,625/s, then 8,850/s | 100,000 in 11.3 s gives 1,000,000 in 113 s if the rate holds; I would say two to five minutes |
| IMAP `APPEND`, one per command, 4 connections | 2.3 s | not run | 4,336/s | 1,000,000 / 4,336 = 231 s |
| IMAP `MULTIAPPEND`, 20 per command, 4 connections | 0.7 s | not run | 15,120/s | 1,000,000 / 15,120 = 66 s |
| Maildir files (writer only) | 0.64 s | not run | 15,600/s | 64 s; 1,000,000 files, about 6 GB on APFS |

Generating the messages is not the cost: `zganda-mailgen` made all of them inside these figures,
and its own 1,000,000 test takes 11 to 14 s in release (TESTING.md log, 2026-12-09).

Disk: after a clean stop, 562,088 KiB for about 133,000 messages with 77,036 KiB for an empty
bootstrapped server, so (562,088 - 77,036) / 133,000 = 3.65 KiB per message, against a mean message
of 3.93 KB: Stalwart's store is no larger than the mail. For 1,000,000: 3.65 GiB, plus the
bootstrap's 75 MiB, so **about 3.7 GiB settled**. Right after the load, before the store settled,
1,084,172 KiB / 133,000 = 8.1 KiB per message, so **about 8 GiB at the peak**. Confidence:
moderate for the settled figure (one measurement, a 100,000-message account, the rest small
ones, and RocksDB's size is not linear in the long run), low for the peak. The budget forbade
loading a million, so the extrapolation is a factor of 7.5 beyond the largest run in the server
(133,000), and a factor of 10 beyond the largest account. A server that indexes (Stalwart's search
store is in the same RocksDB here) may slow as it grows; **unmeasured**.

Memory: 1.61 GiB while loading, 120 MiB resting with 133,000 messages stored. Five to eight
servers at once: Stalwart alone takes about 120 MiB idle and 1.6 GiB busy; James and Cyrus are
the JVM and the C daemon measured by their researchers. I would plan on 4 to 8 GiB of memory
for the eight servers loaded and 1 to 2 GiB idle (an estimate, not a measurement), and disk: the
images (Stalwart 0.53 GB unpacked, 0.14 GB compressed; the other images are the other
researchers') plus 3.7 GiB for the million messages of one server and, if every server held it,
five to eight times that. The host has 60 GB free on a disk at 97 % use; **a million messages in
each of eight servers would take 30 GB and does not fit comfortably**. The million-message
account is for one server at a time, or for Stalwart alone.

### Keeping the seeded store

Measured on the 133,000-message volume, 497,484,288 octets, `docker run alpine:3 tar` against the
named volume of a stopped container:

| What | Time | Size |
| --- | --- | --- |
| `tar -cf` of the volume | 1.33 s | 497 MB |
| `tar -czf` | 14.3 s | 354 MB (71 %) |
| restore from the tar into a new volume | 1.12 s | |
| restore from the `.tgz` | 4.16 s | |
| `cp -a` volume to volume | 1.26 s | |
| start a second Stalwart on the restored volume to `/healthz/ready` 200, including container creation | 8.1 s | |
| `Email/query` on it | 29 ms, total 100,000 | |

So a seeded store can be kept and restored in about 9 s, against 11.3 s to seed 100,000 messages
again by JMAP. For a million messages: seeding 2 to 5 minutes (extrapolated), restoring a
3.7 GiB tar, 7.5 times larger than the one I made, about 10 s plus the start (extrapolated from
the same disk, which is an SSD in OrbStack's VM: linear scaling of the copy is likely, **unmeasured**
beyond 497 MB). The saving is about two to five minutes, at a price: a 3.7 GiB archive held
somewhere; it is valid only for the image digest that wrote it (the setup wizard documentation
says a store of another version is refused, and the store format moves with the server), for
one `(seed, mix, mailgen version)`, and for one `config.json`, which lives in the second volume,
`etc`, and must be archived with it. An archive therefore has a key that is the image digest, the seed
and the mix; Renovate moving the digest invalidates it every week or so. **My recommendation:**
do not keep an archive for Stalwart; a seed of a few minutes, run when the digest or the
generator changes, is cheaper than the keeping. For a server whose seeding is slow (James, in
memory, loses all at a restart; others unmeasured) the answer may differ: that is for the
researchers of those servers. An image layer (`docker commit` of a container with the data
baked in) is the same bytes in a registry; it needs a registry we do not have and nothing
shipped by CI could push to it without a token (rule 12 and the `permissions: {}` default). A
named volume kept on the host between runs is the cheapest and is what the recipe `servers-up`
leaves in place until `servers-reset`.

What "reset" means. For the small accounts: destroy the volume and re-seed, seconds. For the
million-message account: **reset must not run by default**, since it costs minutes. The tests
against that account are read-only (queries, fetches, sync from empty), and a test that changes
state uses another account, created by the seed for that purpose. The recipe `servers-reset
stalwart` resets everything and so re-seeds the million; a separate `servers-reset
stalwart --small` (or `servers-reset-small`) wipes and re-creates only the small accounts through
the API (`x:Account/set` destroy and create, which I did not time) and keeps the large one. A
recipe `servers-verify-large` runs the `Email/query` total and fails if it is not the
count in `build/servers/stalwart.json`. If a test did write to it, that recipe tells.

### Decision 7: the plain tool for the small accounts, and where the Rust program lives

The small accounts: a Bun script, `tools/servers.ts`, with `fetch`. Reasons: it already owns
the bootstrap sequence (section 3); the data are a few dozen messages, a calendar and an address
book, each one JSON or one iCalendar/vCard document, so no throughput matter; `curl` in a
recipe would have to parse JSON for ids (`jq` is pinned, but a recipe that reads a mailbox id
from the output of one call to build the next is a program); and the Rust seeder needs an HTTP
client the developer has not approved, which a Bun script does not. The small mail can still
be taken from `zganda-mailgen` with fixed seed and count: the Rust program writes `.eml` files
and a JSON list of records into `build/servers/seed/`, and the Bun script uploads them. The
alternative, the same Rust program for everything, makes one tool where there are two, and
needs the Rust program to speak CalDAV and CardDAV: against rule 3 where no crate is
decided yet.

The program that writes generated mail: a new binary crate, `crates/seed` (a name for the
developer), depending on `zganda-mailgen` and the HTTP and TLS crates the developer approves.
`deny.shipped.toml` bans `zganda-mailgen` from every crate except those in `wrappers`, today
`["zganda-testkit"]`, so the new crate has to be added to that list, and given its own ban entry
with `wrappers = ["zganda-no-dependents"]` as `zganda-testkit` has. That is the narrowest
edit; nothing shipped may depend on it. The alternative of putting a `src/bin` in
`zganda-testkit` needs no `deny` edit, but gives the crate that every test depends on an HTTP
client and a TLS stack, which is the wrong direction. `docs/DEPENDENCIES.md` names `rustls`
for protocol crates only; a `crates/seed` using it would need its row to say so (the first
user's job). A route needing no network crate at all, the Maildir, would let this crate depend on
`zganda-mailgen` alone, and the loading be left to the server's own tool (Vandelay) or to
Dovecot's own file reading; I did not try Vandelay.

### Decision 8: is the million-message account affordable in CI

Per server, the arithmetic above: generating and loading takes two to five minutes on this Mac
(Stalwart, JMAP), 3.7 GiB of disk, 1.6 GiB of memory while loading. A hosted `ubuntu-26.04-arm`
runner's disk and CPU are not in what I read: I did not find the runner's disk figure in the
software list and did not start a workflow (**unmeasured**). If the machine matches the
host's order of magnitude, one server's million is possible in a job, and the weekly run, with
`timeout-minutes` of 90, would hold it for Stalwart alone. Eight servers each with a million:
no, nor is it useful, since the point of the account is to test the client's read path, which
one server serves as well as eight (rule 7 asks for the read path "measured on the
million-message fixture", not on every server). I would put the million-message account on
the host only, for Stalwart (and for a second server only if a client bug in a server-specific
path needs it), and let CI's live tier run on the small accounts. If the developer wants it
in CI, the first step is one measured run of `live.yml` with the seed on a runner, which
needs a person to start the workflow.

## 7. Conflicts with the rules, pitfalls, what is unmeasured, the developer's choices, sources

### Conflicts with the rules

- The seeder I wrote uses `native-tls`, `ureq` and `base64`; `deny.toml` bans `native-tls`
  (`docs/DEPENDENCIES.md`, `rustls` row). It is a trial program outside the workspace and is not
  proposed.
- Rule 3: `testcontainers`, Vandelay, `ureq` or any HTTP and TLS crate for the seeder, and `jq`
  use: none is adopted; the developer approves each.
- Rule 2: every limit I lifted (section 5) is a setting of the server under test, not of our
  tools; none is a lint grant. The seed script must set them and say why in a comment.
- The 100,000-message budget was exceeded (section 4, item 12).
- A pin by `tag@digest` in a compose file is the one place for a server image, but
  `tools/versions.ts` then checks nothing about it; that is not a rule broken.

### Pitfalls

- A new Stalwart is not ready when its container is: it needs bootstrap, restart and
  account creation, and Docker's `healthy` lags by up to 30 s. Poll `/healthz/ready`.
- The WebUI is downloaded from GitHub at the first start; an offline start gives a server
  with no `/admin`.
- The automatic ban (section 5, item 3) can lock the whole host out of the server. Set the four
  ban rates to `null`, and have `servers-check` print the `BlockedIp` list when it fails.
- `du` of a RocksDB directory right after a load is about twice the settled size.
- `docker compose up --wait` needs a healthcheck on every service of the profile; a server
  whose image has none needs one written in the compose file.
- A Compose file feature newer than 5.1.3 passes on the host and fails on the runner.
- `sed -i ''` is not portable here; the repository's scripts are TypeScript, so it does not
  arise, but I met it.
- My `read_line` loop on a closed connection spun at 400 % CPU; any IMAP client of ours needs
  to treat end of stream as a failure.

### Unmeasured

- A million messages in any server; the settled or peak size beyond 133,000 messages.
- CI timings of any kind (cold pull, `up --wait`, seeding on a runner); the runner's disk.
- `actionlint`, `zizmor --persona=auditor` and `pinact` on the `live.yml` sketch.
- The `1.2.4` tag form on Docker Hub and `ghcr.io`; whether Renovate proposes it as a pull
  request as I describe.
- James built for arm64 from the archive, and the other servers' memory and disk.
- Vandelay run; a Dovecot or Cyrus reading a Maildir written by the program.
- `servers-reset --small` as a timed operation.
- `testcontainers`' effect on the lock file and the gate.

### The developer's choices

1. Compose with profiles driven from `tools/servers.ts`, or another shape.
2. Whether the image pin sits only in `servers/compose.yaml` (my recommendation) or also in
   `mise.toml`; adding `docker:pinDigests` to `renovate.json`.
3. Which HTTP and TLS crates the seed program may use, and whether it is `crates/seed` with an
   edit of `deny.shipped.toml`, or something else.
4. Whether the million-message account is Stalwart alone, host only.
5. Whether to keep an archive of a seeded store (I recommend not, for Stalwart).
6. Lifting a server's rate limits and ban rules in the seed script, and recording each under
   the deviations register.
7. Whether a server's admin credential may be a constant in `tools/servers.ts` (synthetic,
   reserved domain `example.test`) or is generated by the setup call and written to
   `build/servers/<name>.json`.

### Sources

Read today: `zganda`: `BRIEF.md`, `mise.toml`, `renovate.json`, `kde/pins.toml`,
`tools/versions.ts`, `Brewfile`, `justfile` (`doctor`), `.github/workflows/slow.yml`,
`fuzz.yml`, `docs/TESTING.md` (generator section and verification log), `docs/DEPENDENCIES.md`,
`deny.shipped.toml`, `crates/mailgen/src/*.rs`. `jmap-client`: `.devcontainer/docker-compose.yml`,
`scripts/seed-stalwart.sh`, `scripts/require-live-targets.sh`, `justfile` lines 1329 to 1420,
`.github/workflows/integration.yml`, `.devcontainer/james-conf/Dockerfile`. Web:
stalw.art/docs/install/platform/docker; stalw.art/docs/configuration/bootstrap-mode;
stalw.art/docs/configuration/declarative-deployments; stalw.art/docs/ref/object/bootstrap;
stalw.art/docs/auth/accounts/manage (search snippet for `x:Account/set`);
stalw.art/docs/migration/import-export (search snippets for Vandelay);
docs.renovatebot.com/modules/manager/docker-compose/; docs.renovatebot.com/docker/;
docs.github.com workflow syntax (search snippet for `services` keys); crates.io API for
`testcontainers`; `gh api` for the Stalwart, Vandelay and James releases and tags;
`github.com/actions/runner-images` `Ubuntu2604-Arm64-Readme.md`;
`https://downloads.apache.org/james/server/3.9.1/`.

**Not verified, left out of the proposal:** that `docker:pinDigests` is in `config:recommended`
already (I only know it is a preset, and `renovate.json` does not list it); I did not run
Renovate on the file.

## 8. Items the brief asked for that I have not covered in depth

- **Question 5 (what the host does not declare).** `Brewfile` lists Qt, llvm, gettext and
  libmagic; it names neither Docker nor OrbStack, and `just doctor` checks Qt, clang on macOS and
  the KDE prefix only (read from the `justfile`). Checks I would add to `doctor` (a recipe's
  shell, not a new script of enforcement): `docker version --format '{{.Server.Version}}'`
  answers (OrbStack running); `docker compose version` at or above the runner's 5.1.3;
  `docker info --format '{{.Architecture}}'` is `aarch64`; the ports 21400 and up are free. OrbStack
  is a cask (`cask "orbstack"` in the `Brewfile`; **recalled**), and the Brewfile's own comment
  says no recipe installs from it.
- **Question 6 (resources).** Section 6: Stalwart 120 MiB idle with 133,000 messages stored, 1.6 GiB
  while loading, 530 MB image unpacked, 3.7 GiB for a million messages settled. Eight servers at
  once: not measured; an estimate of 4 to 8 GiB loaded.
