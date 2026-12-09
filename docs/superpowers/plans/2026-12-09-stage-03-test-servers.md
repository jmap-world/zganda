# Stage 3: Test servers — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking.

**Goal:** Stand up six real mail, calendar and contact servers in containers behind one recipe,
seeded with the same small accounts. Record a first corpus of what they send, in WARC. Keep a
register of where they depart from their standards, tied to the corpus by fast tests. Show a
proxy breaking an exchange at a chosen byte. Load a million-message account on Stalwart. Add a
live tier, with its own recipe and workflow.

**Architecture:** Each server is a service of one Compose file, `servers/compose.yaml`, under the
project name `zganda-servers`. Each server has its own profile and its own directory of
configuration in `servers/<name>/`. Two Bun scripts drive everything: `tools/servers.ts` (start,
seed, check, reset, the proxy, the million, the live tier) and `tools/exchanges.ts` (record and
compare). Both rest on modules in `tools/servers/`. The scripts open their own sockets for the
line protocols and for every recording; the checks use the host's `curl` and `openssl`. On the
Rust side, `zganda-testkit` gains:

- a WARC reader on `winnow`, with a fuzz target;
- readers of the register and of the server table, on `toml`;
- the fast tests that tie the corpus to the register;
- a small program that writes generated mail to files for the seed.

Nothing in Rust reaches a server.

**Tech Stack:**

- Docker-compatible engine with Compose: OrbStack on the Mac; Docker 29.4.2 and Compose 5.1.3 on
  the runner.
- The images: Stalwart 1.2.4 and its command-line image, Cyrus's test-server image, Apache James
  3.9.1 on Eclipse Temurin 21, Dovecot 2.4.5, Radicale 3.9.3, Baikal 0.13.0, Mailpit 1.34.1,
  Toxiproxy 2.13.0.
- Bun 1.4.5 with Oxlint and Oxfmt.
- Rust 1.100.1, with `winnow` 1.0.5, `toml` 1.2.3 (`parse` and `serde` only), `serde` and
  `serde_json`.
- cargo-fuzz with libFuzzer, on Linux.
- Renovate's `config:best-practices`.
- just and mise.

**Spec:** `docs/superpowers/specs/2026-12-09-stage-03-test-servers-design.md` (approved, committed
in `4660c60`).

Context:

- `ARCHITECTURE.md` §6 and §7, and the umbrella's §4 and §6.3 (both changed in `26700e4`).
- `docs/TESTING.md`, `docs/DEPENDENCIES.md`, `docs/Parsing.md`, `docs/Error_Handling.md`,
  `docs/ANALYZER-CONFIG.md`.
- The research in `docs/superpowers/research/stage-03/`. Each task names the sections it needs.
- The model set-up in `~/projects/jmap-client`: `.devcontainer/docker-compose.yml`, the seed
  scripts, and `justfile` lines 1329–1420. It is read, never copied as a dependency.

## How to work this plan

- **Branch.** `stage-03-test-servers`. The SPEC, the research, `ARCHITECTURE.md` and the umbrella
  are already committed. Task 1 commits this plan. Nothing is pushed until Task 18 asks.
- **Commits.** Commits are in kernel style:
  - The subject is `subsystem: imperative subject`, under 75 characters.
  - The body says why.
  - Sign each commit with `git commit -S`, and stage files by name.
  - The body ends with exactly these two lines, and with no other attribution of any kind:

    ```text
    Developed-by: Aryan Ameri <github@aryan.ameri.coffee>
    Assisted-by: Claude:<model id of the agent writing the commit>
    ```
- **Questions.** Whatever this plan sends to the developer goes through the question tool:
  - one question at a time, with its context;
  - for a choice, every option with its measured facts, the recommendation first.

  Nothing is decided on the developer's behalf.
- **Stops.** A task stops and asks the developer when any of these happens:
  - A lint, a `cargo deny` check, `multiple_crate_versions`, an analyser, `suppressions`,
    `secrets` or a formatter fails on something the task cannot reshape. Report the rule, the
    file or dependency path, why reshaping fails, and the narrowest grant (SPEC §11.5).
  - A dependency or feature outside the Global Constraints is needed.
  - A server cannot be set up as this plan says. Report what the server answered and the nearest
    working form.

  Never add an `allow`, an `expect`, a suppression attribute, an ignore file or an allowlist.
  Never weaken a lint (rule 2). The conflicts the SPEC foresees in §11 are collected with their
  evidence for the checkpoint (Task 11). One that blocks the gate earlier is a stop.
- **The other projects on the Mac.**
  - Never touch the containers `james`, `stalwart` or `cyrus`, any volume or image this work did
    not create, or host ports 8080, 8001, 8002, 2525, 9080 and 9001.
  - Every engine command names the project `zganda-servers`, or an image or volume this work
    made.
  - Never run any `prune`. Never run `docker rm -f` or `docker rmi -f` on anything this work did
    not create.
- **Where servers run.** On the Mac only, never in `zganda-linux`. An agent implementing or
  reviewing a task starts the servers its task touches (`mise exec -- just servers-up <name>`)
  and runs the checks that task changed. The whole live tier runs in Task 18.
- **The Linux machine.**
  - It runs what runs only there (the fuzzer) and `just ci`.
  - Commit on the Mac first, then run:
    `orb -m zganda-linux bash -lc 'cd ~/zganda && git fetch origin && git checkout -B
    stage-03-test-servers origin/stage-03-test-servers && mise exec -- just <recipe>'`.
- **Commands.**
  - Cargo runs as `mise exec -- cargo …` from the repository root.
  - Recipes run as `mise exec -- just <recipe>`.
  - The whole gate is `fish -c 'just ci'`, whose `workflows` recipe gets its token through the
    developer's fish wrapper while rbw is unlocked. When rbw is locked:
    1. Run every recipe of `ci` but `workflows`, in `ci`'s order.
    2. Run `test -z "$(git status --porcelain)"`.
    3. Say in the log that `workflows` was not run.

    Never print or export the token.
- **Planted violations** are made in the working tree, run, recorded and reverted before the
  task commits; no commit holds one. Each goes in `docs/TESTING.md`'s verification log, with the
  date, the machine, the command and what was seen. Task 18 shows each again on the branch's
  last commit.
- **Documents.**
  - Write British English, wrapped by hand at 100 columns (table rows excepted).
  - The living documents state current thinking, with no "changed" note.
  - The SPEC, this PLAN and the research are not edited after Task 1, except this plan's
    checkboxes.
- **Code comments** say why, in simple technical English, and never mention stages, plans,
  specs, decisions, dates, tasks, the developer or any AI agent. Every new file that can hold a
  comment starts with the two SPDX lines in its own syntax. A file that cannot hold a comment is
  covered by `REUSE.toml`. Recordings, iCalendar, vCard, Stalwart's NDJSON plan and Radicale's
  password file are such files.

## Global Constraints

- **Dependencies, and no others.** Each was approved by the developer on 2026-12-09.
  - `toml`, the locked 1.2.3, with `default-features = false, features = ["parse", "serde"]`.
  - `winnow`, the locked 1.0.5, at its defaults.
  - Both go under `zganda-testkit`'s `[dependencies]`.
  - The ten images of SPEC §5.1 (Stalwart, its command-line image, Cyrus's test-server image,
    `apache/james` memory, `eclipse-temurin` 21 JRE, Dovecot, Mailpit, Radicale, Baikal,
    Toxiproxy), each at the release current when added, subject to the three-day minimum
    publish age.

  Rejected and never brought in: `testcontainers`, any HTTP or TLS crate, `imaptest`,
  `caldav-server-tester`, `swaks`, `vdirsyncer`, `litmus`, Podman. Nothing is added to
  `zganda-mailgen`.
- **A pin is written once,** as `name:tag@sha256:digest`, in `servers/compose.yaml` or in
  `servers/james/Containerfile`. The full `major.minor.patch` tag is used wherever the image
  publishes one. Cyrus's image is `latest@sha256:…`.
- **Names.** Write `Containerfile`, `compose.yaml`, "container" and "image". Never write
  `Dockerfile` or a Docker-branded name in our files. The engine command `docker` is the one
  exception, since it is the command's name.
- **The Compose project is `zganda-servers`.** No service sets `container_name`. Every published
  port binds `127.0.0.1`. Every service has a health check, written in the Compose file where
  the image has none. Each service sets `hostname: <service>.example.test`, so that any
  host name a server writes into mail is under a reserved domain. Use no Compose feature newer
  than 5.1.3.
- **Host ports** are taken from 21000–21199 alone, as in the table below. They are written only
  in `servers/compose.yaml`. The script asks the engine for a host port (`docker compose port`)
  and never retypes one.

  | Service | Host port → container port |
  | --- | --- |
  | `stalwart` | 21000→8080 HTTP plain; 21001→443 HTTPS; 21002→993 IMAPS; 21003→143 IMAP (STARTTLS); 21004→587 submission (STARTTLS); 21005→465 submissions; 21006→4190 ManageSieve |
  | `cyrus` | 21020→8080 HTTP; 21021→8143 IMAP; 21022→8001 administration; 21023→4190 ManageSieve; 21024→8587 submission |
  | `james` | 21040→80 JMAP; 21041→8000 WebAdmin; 21042→143 IMAP (STARTTLS); 21043→993 IMAPS; 21044→587 submission (STARTTLS); 21045→465 submissions; 21046→4190 ManageSieve |
  | `dovecot` | 21060→31143 IMAP (STARTTLS); 21061→31993 IMAPS; 21062→31587 submission (STARTTLS); 21063→31465 submissions; 21064→34190 ManageSieve (STARTTLS) |
  | `radicale` | 21080→5232 DAV |
  | `baikal` | 21100→the image's HTTP or HTTPS port |
  | `sink` (Mailpit) | 21120→8025 API; its SMTP port 1025 is not published |
  | `proxy` (Toxiproxy) | 21140→8474 API; proxies are reached at the container's own address |
  | `stalwart-million` | 21160→8080 HTTP plain |

- **Accounts.** `alice@example.test` and `bob@example.test` on every server. Where a server
  cannot hold that name, it uses the nearest name it can, which its seed JSON states (Cyrus's
  image may need `alice`). Outside address for the "nothing leaves" check:
  `someone@example.org`.
- **Seeded content.**
  - Messages from `zganda_mailgen::Corpus::new(3, Mix::default())`: alice gets indices `0..40`
    and bob gets `40..80`.
  - Five calendar objects: four events and a to-do.
  - Four cards. `servers/seed/contacts/3.vcf` is the one with a name outside ASCII (`FN:Zoë
    Åström`).
  - One Sieve script, `zganda`.
- **Credentials.** None is tracked.
  - Passwords are 24 characters of base64url from `crypto.getRandomValues`. They are written
    only under `build/servers/`, which git ignores, and are made new at each reset of their
    server.
  - The test certificate authority, `build/servers/tls/ca.{crt,key}`, is made new by
    `servers-reset` with no name. Server certificates are under the same directory.
  - The placeholder written into a recording in place of any credential is
    `zganda-credential-removed`.
- **Media types** of a line protocol's turn: `application/x.zganda.<protocol>-turn`, in RFC
  6838's unregistered tree, for each of `imap`, `smtp` and `sieve`. A client's bytes are a WARC
  `request` record and a server's bytes a `response` record. HTTP uses
  `application/http;msgtype=request` and `application/http;msgtype=response`.
- **Weekly schedules.** `slow.yml` `17 5 * * 1`, `fuzz.yml` `17 6 * * 1`, `live.yml`
  `17 7 * * 1`. `ci.yml` and `measure.yml` keep theirs.
- **Gate:** `just ci` passes on the host at every commit. The fast group keeps its limits of 5 s
  a test and 2 minutes a run.
- **Test layout.**
  - A crate's test targets are at most `tests/integration.rs`, `tests/corpus.rs`
    (`harness = false`, a crate with a fuzz target) and `tests/slow.rs`.
  - Test names are sentences of behaviour.
  - No case count and no seed in source, except the seed's own generator seed `3`, which is data
    of `servers/servers.toml`.
- **Nothing private** (rule 10): every address in a recording or seed file is under a domain RFC
  2606 or 6761 reserves, and no credential reaches a tracked file.

## Review Focus

1. **A second `just live` straight after the first.** The submission check of the first run puts
   a message in bob's inbox and in the sink. Expected: the second run still sees the seeded
   counts, because `live` resets the small servers first. Pinned in Task 15, Step 6: two runs in
   a row, both pass.
2. **A credential in a form other than the `Authorization` header.** Credentials also cross as
   IMAP `LOGIN` and `AUTHENTICATE PLAIN`, SMTP `AUTH PLAIN`, and ManageSieve
   `AUTHENTICATE "PLAIN"`. Expected: the fast test finds a real value in each form, not only
   in HTTP. Pinned in Task 4, Step 1: one fixture per form.
3. **A host port already taken.** Another program listens on a port of the range. Expected:
   `servers-up` refuses with one line naming the server and the port, and touches nothing else.
   Pinned in Task 6, Step 9.
4. **No container engine, or one that does not answer.** OrbStack is stopped or `docker` is
   missing. Expected: every recipe refuses with one line saying what to install or start, with
   no stack trace. Pinned in Task 6, Step 9.
5. **A WARC record at the edges.** The edges are an empty block (`Content-Length: 0`), a block
   that holds `\r\n\r\n`, a file that ends straight after a block without its two CRLFs, and a
   header value that is not UTF-8. Expected: the first two read as records, the third is an
   error, and the fourth keeps its bytes. Pinned in Task 3, Step 1.

---

## File structure

| Path | Responsibility | Task |
| --- | --- | --- |
| `references/standards.toml` | RFC 6838, 7809, 8607; the WARC text if its licence lets a copy be kept | 1 |
| `.github/workflows/slow.yml`, `fuzz.yml`, `measure.yml`, `live.yml` | Triggers; the live workflow | 2, 15 |
| `renovate.json` | `config:best-practices`; any rule a preset fights | 2 |
| `crates/testkit/src/warc.rs` | The WARC reader and `fuzz_one` | 3 |
| `fuzz/fuzz_targets/warc_records.rs`, `fuzz/seeds/warc_records/`, `fuzz/Cargo.toml` | The reader's fuzz target and seeds | 3 |
| `crates/testkit/tests/corpus.rs` | The replay of the target's inputs; one trial per recording | 3, 12 |
| `crates/testkit/src/register.rs` | The register and the server table, read; the checks of a recording and of the two sides | 4 |
| `crates/testkit/src/seed_mail.rs`, `crates/testkit/src/bin/seed-mail.rs` | Writes generated messages and their records to files | 5 |
| `servers/servers.toml` | The server table: protocols listed, endpoints, release source | 4, 6–10 |
| `servers/deviations.toml` | The register | 4, 13 |
| `servers/compose.yaml` | Every service | 6–10, 14, 16 |
| `servers/<name>/` | Each server's configuration; `servers/james/Containerfile` | 6–10 |
| `servers/seed/` | iCalendar, vCard and Sieve files | 6 |
| `servers/exchanges.toml` | Each exchange defined as data | 12, 13 |
| `servers/exchanges/<protocol>/*.warc` | The corpus | 12, 13 |
| `tools/servers.ts`, `tools/servers/*.ts` | The server script and its modules | 6–10, 14–16 |
| `tools/exchanges.ts` | Record and compare | 12 |
| `justfile` | `servers-*`, `exchanges-record`, `live` | 6, 12, 15, 16 |
| `tools/mirror.ts` | `live.yml` must run `servers-up` and `live` | 15 |
| `.gitattributes`, `REUSE.toml`, `deny.toml`, `fuzz/deny.toml` | Exact bytes; coverage; crate edges | 3–6, 12 |
| `docs/TESTING.md`, `DEPENDENCIES.md`, `STANDARDS.md`, `PLATFORMS.md`, `ANALYZER-CONFIG.md`, `AGENTS.md`, `.claude/skills/opening-and-closing-stages/SKILL.md` | The records | log rows in every task; 2, 17 |

### The modules of `tools/servers/`

Each module is one concern. Later tasks extend them; none repeats another's work.

| Module | Holds | Exports (names later tasks rely on) |
| --- | --- | --- |
| `table.ts` | Reads `servers/servers.toml` with Bun's TOML | `type Protocol = "jmap" \| "imap" \| "submission" \| "managesieve" \| "caldav" \| "carddav"`; `type Security = "plain" \| "tls" \| "starttls"`; `interface Endpoint { port: number; security: Security; path?: string }`; `interface Server { name: string; service: string; profile: string; protocols: Protocol[]; endpoints: Record<string, Endpoint>; releaseFrom: string; sink: "shared" \| "own" }`; `readTable(): Promise<Server[]>`; `serverNamed(name: string): Promise<Server>` |
| `engine.ts` | Every call to the engine | `PROJECT = "zganda-servers"`; `requireEngine(): Promise<void>`; `compose(args: string[], options?: { profiles?: string[] }): Promise<string>`; `hostPort(service: string, port: number): Promise<number>`; `containerAddress(service: string): Promise<string>`; `imageOf(service: string): Promise<{ reference: string; digest: string }>` |
| `secrets.ts` | The authority, server certificates, passwords | `ensureAuthority(fresh: boolean): Promise<void>`; `newPasswords(server: string): Promise<Record<"alice" \| "bob" \| "admin", string>>`; `TLS_DIR`, `CA_FILE` |
| `info.ts` | The seed's JSON, `build/servers/<name>.json` | `interface ServerInfo` (fields below); `readInfo(name): Promise<ServerInfo \| undefined>`; `writeInfo(info): Promise<void>`; `removeInfo(name): Promise<void>` |
| `wire.ts` | Sockets of our own, plain or TLS, and the send-and-read loop | `type Framing = "imap" \| "smtp" \| "sieve" \| "http"`; `interface Turn { direction: "client" \| "server"; security: "plain" \| "tls"; bytes: Uint8Array }`; `openLine(host, port, security: "plain" \| "tls", ca: string): Promise<Line>`; `class Line { send(bytes: Uint8Array): Promise<void>; answer(framing: Framing, tag?: string): Promise<Uint8Array>; startTls(serverName: string): Promise<void>; close(): Promise<void>; readonly turns: Turn[] }` |
| `jmap.ts` | JMAP over `fetch`, with the CA | `session(info, account)`; `call(info, account, using, methodCalls)`; `importMessages(info, account, files: MailFile[]): Promise<void>`; `countEmails(info, account): Promise<number>` |
| `dav.ts` | Discovery, `MKCALENDAR`, extended `MKCOL`, `PUT`, `REPORT` | `homes(info, account): Promise<{ calendar: string; addressbook: string }>`; `seedCalendar(info, account)`; `seedContacts(info, account)` |
| `sieve.ts`, `imap.ts` | ManageSieve and IMAP sessions over `wire.ts` | `putScript(info, account)`; `listScripts(info, account): Promise<string[]>`; `appendMessages(info, account, files)`; `inboxCount(info, account)` |
| `mail.ts` | Runs `seed-mail`, reads its output | `interface MailFile { index: number; path: string; mailbox: string; keywords: string[]; date: number; size: number }`; `writeMail(start: number, end: number, dir: string): Promise<MailFile[]>` |
| `seed.ts` | Seeding common to all servers; refusal of an account that holds mail | `seed(server: Server): Promise<ServerInfo>` |
| `checks.ts` | The check of each listed protocol, with `curl` and `openssl` (ManageSieve through `sieve.ts`) | `interface Outcome { server: string; protocol: Protocol; ok: boolean; seen: string }`; `check(info: ServerInfo, protocol: Protocol): Promise<Outcome>`; `checkAll(names: string[]): Promise<Outcome[]>` |
| `stalwart.ts`, `cyrus.ts`, `james.ts`, `dovecot.ts`, `radicale.ts`, `baikal.ts` | What differs by server | `interface Driver { prepare(passwords): Promise<void>; afterStart(info): Promise<void>; createAccounts(info): Promise<void>; release(info): Promise<string> }`; `DRIVERS: Record<string, Driver>` is gathered in `drivers.ts` |
| `proxy.ts` | Toxiproxy's six calls and the break points | `createProxy`, `addToxic`, `setEnabled`, `deleteProxy`, `version`, `resetProxy`; `showBreaks(): Promise<BreakResult[]>` |
| `million.ts` | The million-message Stalwart | `loadMillion(): Promise<void>`; `checkMillion(): Promise<"absent" \| number>` |

`ServerInfo`, written by the seed and read by later stages' live tests:

```ts
interface ServerInfo {
  format: 1;
  name: string;                      // the server table's name
  release: string;                   // as the server reports it (`releaseFrom` says how)
  image: { reference: string; digest: string };
  address: string;                   // the container's own address
  ca: string;                        // path of the authority, relative to the repository
  endpoints: Record<string, { host: "127.0.0.1"; port: number; containerPort: number;
    security: Security; path?: string }>;
  accounts: Record<"alice" | "bob", { login: string; password: string; address: string;
    jmapAccountId?: string }>;
  seeded: { messages: number; inbox: number; calendarObjects: number; cards: number;
    script: string };
}
```

---

### Task 1: Open the stage

**Files:**
- Create: this plan (already written)
- Modify: `references/standards.toml`, `docs/TESTING.md` (verification log)

**Interfaces:**
- Produces: the fast group's baseline, and the record of other projects' containers, volumes and
  images that Task 18 compares against.

- [ ] **Step 1: Commit this plan.** Subject `docs: plan the test servers stage`.
- [ ] **Step 2: Add the missing standards.** Add RFC 6838 beside the MIME area, RFC 7809 beside
  CalDAV and RFC 8607 beside the DAV area, each in the form the file uses. Then read the IIPC's
  WARC 1.1 text's licence on its own page. If the licence allows a copy, add the text under a
  `formats` area. If it does not, add a line to `docs/STANDARDS.md` naming the address read. Run
  `mise exec -- bun tools/reference.ts pin` and `mise exec -- just reference`. Expected: the
  files exist under `references/ref-standards/`.
- [ ] **Step 3: Measure the fast group before the stage.** On the host, after `mise exec -- just
  _kde-current`, make three warm runs of `/usr/bin/time -p mise exec -- cargo nextest run
  --locked --workspace`. Record the median and the test count as a log row.
- [ ] **Step 4: Record the other projects.** Write `docker ps -a --format '{{.Names}}
  {{.Image}}'`, `docker volume ls -q` and `docker images --format '{{.Repository}}:{{.Tag}}
  {{.ID}}'` to `target/servers-before/` (git ignores `target/`). Record the counts in the log.
- [ ] **Step 5: Gate and commit.** Run `mise exec -- just reuse fmt-check`. Subject
  `references: add the media type, CalDAV and DAV standards`.

### Task 2: Heavy workflows on request and weekly; Renovate's best practices

**Files:**
- Modify: `.github/workflows/slow.yml`, `fuzz.yml`, `measure.yml`, `renovate.json`,
  `docs/ANALYZER-CONFIG.md`

- [ ] **Step 1: Triggers.**
  - `slow.yml`: add `schedule: - cron: "17 5 * * 1"`.
  - `fuzz.yml`: add `schedule: - cron: "17 6 * * 1"` and remove `pull_request`. Every input
    reaches its step as `${{ inputs.x || '<default>' }}` through `env:`, so a scheduled run takes
    each default: `all`, `600` and `address`.
  - `measure.yml`: remove `pull_request`.
  - Rewrite each header comment to say when the workflow runs.
  - Remove every sentence about a workflow running on a pull request that changes its own file.
- [ ] **Step 2: See them.** Run `fish -c 'just workflows'` and `mise exec -- just mirror
  versions`. Expected: PASS. Then `grep -n pull_request .github/workflows/*.yml` lists `ci.yml`
  alone.
- [ ] **Step 3: Read `config:best-practices`.** Read its definition in Renovate's preset source
  at the version `renovate.yml` pins, and each preset it extends. Write down what each part does
  here. Then replace `config:recommended` with `config:best-practices` in `extends`.
- [ ] **Step 4: Check the configuration.** Run Renovate's validator on Bun:
  `mise exec -- bunx --bun --package renovate renovate-config-validator renovate.json`.
  Expected: valid. Then,
  for each part that fights an existing rule of `renovate.json`, add the narrowest setting that
  removes the fight, with its `description`. Examples are the commit message, the automerge
  rules and the custom managers. Record each for the checkpoint (SPEC §11.3).
- [ ] **Step 5: Record.** In `docs/ANALYZER-CONFIG.md`, under Renovate, write one line for each
  part of `config:best-practices` and what it does here.
- [ ] **Step 6: Gate and commit.** Run `mise exec -- just fmt-check`. Make two commits:
  - `ci: run the slow, fuzz and measure workflows on request and weekly`;
  - `build: pin image digests with Renovate's best-practice presets`.

### Task 3: The WARC reader and its fuzz target

**Files:**
- Create: `crates/testkit/src/warc.rs`, `crates/testkit/tests/corpus.rs`,
  `fuzz/fuzz_targets/warc_records.rs`, `fuzz/seeds/warc_records/`
- Modify: `crates/testkit/Cargo.toml`, `crates/testkit/src/lib.rs`,
  `crates/testkit/tests/integration.rs`, `fuzz/Cargo.toml`, `fuzz/Cargo.lock`, `fuzz/deny.toml`

**Interfaces:**
- Consumes: `zganda_testkit::files::{fuzz_trials, run}`.
- Produces (`zganda_testkit::warc`), used by Tasks 4 and 12:

  ```rust
  pub struct Record<'a> { pub headers: Vec<Header<'a>>, pub block: &'a [u8] }
  pub struct Header<'a> { pub name: &'a [u8], pub value: &'a [u8] }
  impl<'a> Record<'a> {
      /// The first header of that name, compared without regard to ASCII case.
      pub fn header(&self, name: &str) -> Option<&'a [u8]>;
  }
  pub fn records(bytes: &[u8]) -> Result<Vec<Record<'_>>, WarcError>;
  pub struct WarcError { pub kind: WarcErrorKind, pub offset: usize }
  pub enum WarcErrorKind {
      Empty, Version, HeaderLine, BareLineFeed, NoContentLength, ContentLength,
      LengthPastEnd, NoRecordEnd,
  }
  pub fn fuzz_one(bytes: &[u8]);
  ```

  Grammar, from ISO 28500:2017 §5 as WARC 1.1 states it:
  - A record is `WARC/1.1` or `WARC/1.0`, CRLF, then header lines `name: value` CRLF, then
    CRLF, then exactly `Content-Length` bytes of block, then CRLF CRLF.
  - A header value keeps its bytes.
  - A continuation line (one that starts with a space or a tab) is joined to the value before
    it, CRLF included.
  - A file is one or more records.
  - The length is parsed as at most 19 decimal digits and compared with the bytes that remain
    before any slice is taken.
  - `WarcError` follows `docs/Parsing.md` rule 4: a closed enum and an offset, nothing from the
    input. It implements `Display` and `std::error::Error`.
  - There is no printer in Rust; the recorder in `tools/exchanges.ts` writes files. So
    `docs/Parsing.md` rule 9 has nothing to hold, and the module comment says so.
  - `fuzz_one` parses. On success it asserts that each block lies inside the input and that the
    records cover every byte. On failure it asserts that the offset is at most the input's
    length.

- [ ] **Step 1: Write the failing tests** in `crates/testkit/tests/integration.rs`, in
  `#[cfg(test)] mod warc`. Each builds its input with a small helper,
  `fn record(headers: &[&str], block: &[u8]) -> Vec<u8>`, which computes `Content-Length`
  unless a test overrides it.

  ```rust
  fn a_file_of_two_records_reads_as_two_records_in_order()
  fn a_header_is_found_whatever_the_case_of_its_name()       // "content-type" finds Content-Type
  fn an_empty_block_reads_as_a_record()                      // Content-Length: 0
  fn a_block_holding_a_blank_line_is_kept_whole()            // block b"a\r\n\r\nb"
  fn a_header_value_that_is_not_utf8_keeps_its_bytes()       // value b"\xff\xfe"
  fn a_declared_length_past_the_end_is_an_error()            // kind LengthPastEnd
  fn a_declared_length_too_short_is_an_error()               // kind NoRecordEnd
  fn a_length_of_two_to_the_sixty_second_is_an_error_without_allocating() // 4611686018427387904
  fn a_file_with_bare_line_feeds_is_an_error()               // kind BareLineFeed
  fn a_file_ending_straight_after_a_block_is_an_error()      // kind NoRecordEnd
  fn an_empty_file_is_an_error()                             // kind Empty
  fn a_record_without_a_length_is_an_error()                 // kind NoContentLength
  ```
- [ ] **Step 2: Run them.** Run `mise exec -- cargo nextest run --locked -p zganda-testkit`.
  Expected: FAIL to compile, since `zganda_testkit::warc` does not exist.
- [ ] **Step 3: Write `warc.rs`** to the interface, with `winnow` as `docs/Parsing.md` shows: one
  combinator per rule, with the section in its doc comment. Add `winnow.workspace = true`, or the
  locked version if `[workspace.dependencies]` lacks it, with a comment saying what it reads.
  Add `pub mod warc;` to `lib.rs`.
- [ ] **Step 4: Run them.** Run the same command. Expected: PASS.
- [ ] **Step 5: The fuzz target.**
  - Write `fuzz/fuzz_targets/warc_records.rs` in the form of `placeholder_count.rs`, calling
    `zganda_testkit::warc::fuzz_one`.
  - `fuzz/Cargo.toml` gains `zganda-testkit = { path = "../crates/testkit" }` and a `[[bin]]`
    entry.
  - Seeds are written by hand in `fuzz/seeds/warc_records/`:
    - `http-pair`: a request and a response;
    - `imap-turns`: three records of the IMAP media type;
    - `empty-block`;
    - `lf-only`;
    - `length-huge`.
  - `crates/testkit/Cargo.toml` gains `[[test]] name = "corpus"`, `path = "tests/corpus.rs"`,
    `harness = false`, with a comment. `tests/corpus.rs` runs
    `files::run(files::fuzz_trials(&fuzz_dir, "warc_records", warc::fuzz_one))`.
  - Run `cargo deny` inside `fuzz/` if `fuzz/deny.toml` asks for it, and update its lock. A new
    edge or licence is added without asking, as the licensing rule says.
- [ ] **Step 6: See the replay.** Run `mise exec -- cargo nextest list --locked -p
  zganda-testkit`. Expected: five `seeds::` trials.
- [ ] **Step 7: Planted, on `zganda-linux`.** In `fuzz_one`, add
  `assert!(!bytes.starts_with(b"WARC/1.1\r\nZ"), "planted")`. Run `just fuzz warc_records 60`.
  Expected: exit 1, `planted`, and a crash file; record the time it took to find. Copy the crash
  to `fuzz/regressions/warc_records/` and run `just test`. Expected: FAIL on
  `regressions::crash-…`. Record, then remove both.
- [ ] **Step 8: Gate and commit.** Run `mise exec -- just lint test deny reuse fmt-check`.
  Subject `testkit: read recorded exchanges in WARC`.

### Task 4: The register, the server table and the checks of a recording

**Files:**
- Create: `crates/testkit/src/register.rs`, `servers/servers.toml`, `servers/deviations.toml`
- Modify: `crates/testkit/Cargo.toml`, `crates/testkit/src/lib.rs`,
  `crates/testkit/tests/integration.rs`

**Interfaces:**
- Consumes: `warc::records` (Task 3).
- Produces (`zganda_testkit::register`), used by Tasks 12 and 13:

  ```rust
  #[serde(deny_unknown_fields)]
  pub struct Register { #[serde(default)] pub entry: Vec<Entry> }
  #[serde(deny_unknown_fields)]
  pub struct Entry {
      pub id: String, pub kind: Kind, pub server: String,
      pub seen: String, pub fixed: Option<String>,
      pub standard: String, pub section: String, pub summary: String,
      pub exchanges: Vec<String>,          // paths under servers/exchanges/
  }
  pub enum Kind { Deviation, Limitation }   // "deviation" | "limitation"
  pub struct ServerTable { pub server: Vec<ServerName> }  // other fields ignored
  pub struct ServerName { pub name: String }
  pub fn read_register(text: &str) -> Result<Register, toml::de::Error>;
  pub fn read_servers(text: &str) -> Result<ServerTable, toml::de::Error>;
  /// Every problem with one recording: its warcinfo, its credentials, its addresses.
  pub fn check_recording(bytes: &[u8]) -> Vec<String>;
  /// Every disagreement between the register, the corpus and the server table.
  pub fn check_both_sides(register: &Register, servers: &ServerTable, corpus: &Path)
      -> Vec<String>;
  pub const PLACEHOLDER: &str = "zganda-credential-removed";
  ```

  What `check_recording` refuses, each problem one line naming what and where:
  - a first record that is not `WARC-Type: warcinfo`;
  - a warcinfo without the fields `server`, `release`, `image`, `digest`, `protocol` and
    `entries`. `entries` is a comma-separated list of ids, which may be empty.
  - a credential field whose value is not `PLACEHOLDER`. The fields are an HTTP
    `Authorization:` value's credentials; the third word of an IMAP `LOGIN`; the line after an
    IMAP `AUTHENTICATE PLAIN` continuation, or its initial response; SMTP `AUTH PLAIN`'s
    argument or the line after its `334`; ManageSieve `AUTHENTICATE "PLAIN"`'s string argument.
  - any `local@domain` in any block whose domain is not one of these, or a subdomain of one:
    `test`, `example`, `invalid`, `localhost`, `example.com`, `example.net`, `example.org`.

  What `check_both_sides` refuses:
  - an entry's exchange that does not exist;
  - an entry's exchange whose warcinfo `entries` lacks that entry;
  - a recording that names an entry that does not exist;
  - an entry whose server is not in the table;
  - an id used twice;
  - an entry with `fixed` whose exchange's file name carries no release (SPEC §5.4).

  `deny_unknown_fields` makes an unknown field an error of `read_register`.

- [ ] **Step 1: Write the failing tests** in `crates/testkit/tests/integration.rs`, in
  `#[cfg(test)] mod register`. Recordings are built with Task 3's helper, and corpora in a
  `tempfile::tempdir()`.

  ```rust
  fn a_register_entry_reads_with_every_field()
  fn an_unknown_field_in_an_entry_is_refused()
  fn a_recording_without_warcinfo_first_is_refused()
  fn a_basic_credential_other_than_the_placeholder_is_refused()
  fn an_imap_login_password_other_than_the_placeholder_is_refused()
  fn an_imap_authenticate_plain_response_other_than_the_placeholder_is_refused()
  fn an_smtp_auth_plain_argument_other_than_the_placeholder_is_refused()
  fn a_managesieve_authenticate_argument_other_than_the_placeholder_is_refused()
  fn every_credential_as_the_placeholder_passes()
  fn an_address_outside_the_reserved_domains_is_refused()       // someone@gmail.com
  fn an_address_in_a_subdomain_of_a_reserved_domain_passes()    // a@mail.example.test
  fn an_entry_naming_a_missing_file_is_refused()
  fn a_recording_naming_an_unknown_entry_is_refused()
  fn an_entry_whose_recording_does_not_name_it_is_refused()
  fn an_entry_for_a_server_not_in_the_table_is_refused()
  fn an_identifier_used_twice_is_refused()
  fn a_fixed_entry_whose_recording_has_no_release_in_its_name_is_refused()
  ```
- [ ] **Step 2: Run them.** Expected: FAIL to compile.
- [ ] **Step 3: Write `register.rs`.** Add `toml = { version = "1.2.3", default-features =
  false, features = ["parse", "serde"] }` with a comment. Add `pub mod register;`. Domains and
  credential fields are matched over bytes with plain loops, since `docs/Parsing.md` rule 1
  bars regular expressions from grammars.
- [ ] **Step 4: Run them.** Expected: PASS.
- [ ] **Step 5: The two files.**
  - `servers/servers.toml` has a header comment saying what reads it: `tools/servers/table.ts`
    and `zganda_testkit::register`. It has a `[mail]` table with `seed = 3`, `alice = [0, 40]`
    and `bob = [40, 80]`. It has one `[[server]]` per server of SPEC §5.1. Each has `name`,
    `service`, `profile`, `protocols` (exactly SPEC §5.1's "yes" cells; Cyrus without
    `submission`, which Task 7 settles), `release_from` and `sink`, and one
    `[server.endpoints.<key>]` per endpoint with `port` (the container's), `security` and an
    optional `path`. Endpoint keys are the protocol names, plus `http-plain`, `admin` and
    `imap-starttls` where they exist.
  - `servers/deviations.toml` has a header comment giving each field and the two kinds as SPEC
    §5.5 defines them, and no entry yet.
- [ ] **Step 6: The test over the repository.** In `mod register`, add
  `the_repository_register_corpus_and_server_table_agree()`. It reads the two files from
  `env!("CARGO_MANIFEST_DIR")/../../servers/` and asserts that `check_both_sides` returns
  nothing. The corpus directory may not exist yet, which gives no exchanges.
- [ ] **Step 7: Gate and commit.** Run `mise exec -- just lint test deny reuse fmt-check`.
  Subject `testkit: read the deviations register and check it against the corpus`.

### Task 5: The program that writes generated mail

**Files:**
- Create: `crates/testkit/src/seed_mail.rs`, `crates/testkit/src/bin/seed-mail.rs`
- Modify: `crates/testkit/Cargo.toml`, `crates/testkit/src/lib.rs`,
  `crates/testkit/tests/integration.rs`

**Interfaces:**
- Consumes: `zganda_testkit::oracle::write(dir, &corpus, range) -> io::Result<Vec<Record>>`.
- Produces:
  - `zganda_testkit::seed_mail::write(dir: &Path, seed: u64, indices: Range<u64>) ->
    io::Result<()>`. It writes `{index:07}.eml` for each message and `records.jsonl`, one line
    per message in index order:
    `{"index":0,"file":"0000000.eml","mailbox":"<Mailbox::as_str>","keywords":["<Keyword::as_str>",…],"date":<Unix seconds>,"size":<octets>}`.
  - The program `seed-mail <dir> <seed> <start> <end>`, run by `tools/servers/mail.ts` as
    `cargo run --locked --quiet -p zganda-testkit --bin seed-mail -- …`. On a wrong argument it
    exits 2 with one line of usage.

- [ ] **Step 1: Write the failing tests** in `mod seed_mail`:

  ```rust
  fn each_message_has_a_file_and_one_record_line_in_index_order()   // 3..7 → 4 files, indices 3..=6
  fn a_record_line_names_the_mailbox_keywords_date_and_size_of_its_message()
  // equal to Corpus::new(3, Mix::default()).message(5).record, through serde_json::Value
  fn a_range_past_seven_digits_is_refused()                          // 9_999_999..10_000_001
  ```
- [ ] **Step 2: Run them.** Expected: FAIL to compile.
- [ ] **Step 3: Write the module and the program.** The record line is a private
  `#[derive(Serialize)]` struct. The program is a thin `main` over `seed_mail::write`. Its
  `[[bin]]` entry has `test = false` and `bench = false`, with the comment the library's entry
  gives for the same reason.
- [ ] **Step 4: Run them, then the program.** Run the tests: PASS. Then
  `mise exec -- cargo run --locked -q -p zganda-testkit --bin seed-mail -- target/seed-try 3 0
  40` writes 40 files and 40 lines. Delete the directory.
- [ ] **Step 5: Gate and commit.** Run `mise exec -- just lint test deny`. Subject
  `testkit: write generated mail and its records to files for a seed`.

### Task 6: The server script, the sink and Stalwart

This task builds every module of `tools/servers/` except the proxy and the million, against
Stalwart, which is listed for all six protocols.

**Files:**
- Create: `servers/compose.yaml` (services `sink`, `stalwart`, and a `stalwart-apply` service in
  profile `stalwart-apply` running `ghcr.io/stalwartlabs/cli`)
- Create: `servers/stalwart/config.json`, `servers/stalwart/plan.ndjson`
- Create: `servers/seed/calendar/{single,all-day,recurring,zoned,todo}.ics`,
  `servers/seed/contacts/{1,2,3,4}.vcf`, `servers/seed/zganda.sieve`
- Create: `tools/servers.ts`, and in `tools/servers/` the modules `table`, `engine`, `secrets`,
  `info`, `wire`, `jmap`, `dav`, `sieve`, `imap`, `mail`, `seed`, `checks`, `drivers`,
  `stalwart`
- Modify: `justfile`, `REUSE.toml`

**Interfaces:**
- Consumes: `seed-mail` (Task 5); `servers/servers.toml` (Task 4).
- Produces:
  - The module exports in the table above.
  - The recipes `servers-up [name]`, `servers-down [name]`, `servers-reset [name]`,
    `servers-status` and `servers-logs [name]`, each `bun tools/servers.ts <command> [name]`.
    No name means every small server.
  - `bun tools/servers.ts seed <name>` and `check <name>`, used by Tasks 7–10 and 15.

The behaviour of `tools/servers.ts`:

- `up`:
  1. `requireEngine`.
  2. `ensureAuthority(false)`.
  3. For each server, in table order:
     1. If it has no `build/servers/<name>.json`, run `newPasswords`, then the driver's
        `prepare`, which writes what is mounted under `build/servers/<name>/`.
     2. `compose up --wait --build` for the server's profile, then the driver's `afterStart`.
     3. If its JSON exists and every listed protocol's check passes, print `<name>: already
        seeded`.
     4. Otherwise run `seed`, then `checkAll`.
  4. Print one line per server: its name, its release, and each protocol with `ok` or what was
     seen.
  5. Exit 1 when any check failed.
- `seed`:
  1. Make the accounts.
  2. Refuse, naming the server and the account and saying to run
     `just servers-reset <name>`, if either account already holds a message: by JMAP
     `countEmails`, or by IMAP `inboxCount` and a `STATUS` of every mailbox where there is no
     JMAP.
  3. Make any of the six mailboxes that is missing.
  4. Upload the account's messages into their mailboxes, with their keywords and dates.
  5. Write the calendar and the address book.
  6. Put and activate the script.
  7. Read the release.
  8. Write the JSON.
- `down`: `compose down` for the profile (volumes kept), and `removeInfo`.
- `reset`: `compose down --volumes` for the profile, then the server's passwords anew, then
  `up`. With no name, `ensureAuthority(true)` first.
- `status`: `compose ps`, then each JSON's release and a check of each listed protocol.
- `logs`: `compose logs --no-color` for the profile.

The checks, all in `checks.ts`, against the CA wherever the endpoint has TLS:

| Protocol | Command and expectation |
| --- | --- |
| JMAP | `curl --cacert` the session; then an `Email/query` with `limit: 500`; the number of `ids` equals `seeded.messages` |
| IMAP | `curl --cacert imaps://…/INBOX -X 'STATUS INBOX (MESSAGES)'` (or `--ssl-reqd imap://` for STARTTLS); `MESSAGES` equals `seeded.inbox` |
| Submission | `curl --cacert --ssl-reqd smtp(s)://…` from alice to bob and to `someone@example.org`. Then bob's inbox count is one more, and the sink's API (`GET /api/v1/search?query=to:someone@example.org`) holds the message |
| ManageSieve | `sieve.ts` `listScripts` names `zganda` |
| CalDAV | `curl` `PROPFIND` principal → `calendar-home-set` → `REPORT calendar-query` on the seeded calendar; five objects |
| CardDAV | the same, to `addressbook-home-set` and `addressbook-query`; four cards |

The submission check changes state, so `checkAll` runs it last, and `up` runs it only right
after a seed.

- [ ] **Step 1: The seed files.**
  - Write the five iCalendar objects: a single event; an all-day event; a weekly event with
    `RRULE` and one `EXDATE` and one overridden instance; an event with `TZID=Europe/Berlin` and
    its `VTIMEZONE`; and a `VTODO`.
  - Write the four vCards (4.0): one with `FN:Zoë Åström`, and every `EMAIL` under
    `example.test`.
  - Write the Sieve script `zganda`: `require "fileinto"; if header :contains "subject"
    "zganda" { fileinto "Archive"; }`.

  Each file has CRLF line ends and is covered in `REUSE.toml` (GPL-3.0-only, with the reason:
  formats without comments). Add `servers/seed/** -text` to `.gitattributes`, with its reason.
- [ ] **Step 2: Compose, the sink and Stalwart.**
  - Read `containers-and-seeding.md` §3 Decision 1 and `jmap-servers.md` §4.1.
  - `servers/compose.yaml` has a header comment: the project name, why no service sets a
    container name, why ports bind `127.0.0.1`, and that the ports are written only here.
  - `sink` is Mailpit, with its own health check.
  - `stalwart` mounts `servers/stalwart/config.json` (the RocksDB store alone), runs in recovery
    mode (`STALWART_RECOVERY_MODE`, and `STALWART_RECOVERY_ADMIN` from an environment file under
    `build/servers/stalwart/`) only when the script starts it to apply the plan, and keeps its
    data in the volume `stalwart-data`.
  - `stalwart.ts` `prepare` fills the tracked plan template into
    `build/servers/stalwart/plan.ndjson`, with the passwords and the PEM text of the server
    certificate, JSON-escaped. `afterStart` applies the plan with the command-line service, then
    starts Stalwart again without recovery.
  - The plan:
    - the domain `example.test`;
    - alice and bob, with credentials keyed `"0"` (`dav-servers.md` T1a);
    - the certificate;
    - listeners for HTTP 8080, HTTPS 443, IMAPS 993, IMAP 143 with STARTTLS, submission 587
      with STARTTLS, submissions 465 and ManageSieve 4190;
    - outgoing mail relayed to `sink:1025` and nowhere else;
    - the request, upload and sign-in limits and the automatic ban lifted, each with a `"//"`
      reason field if the plan format allows one. If it does not, put the reasons in
      `servers/stalwart/README.md`.
  - Turn off the download of the web interface if a setting allows. If none does, note it for
    `docs/TESTING.md` (SPEC §10).
- [ ] **Step 3: The modules.** Write each to the interfaces above:
  - `engine.ts` refuses with `RefusalError` when `docker compose version` fails, saying to
    install or start a container engine with Compose (OrbStack on macOS).
  - When `compose up` fails on a port in use, the refusal names the server and the port, taken
    from the engine's message.
  - `secrets.ts` makes an EC P-256 authority (3650 days) and one server certificate per server
    with `openssl`. The certificate's subject alternative names are `localhost`, `127.0.0.1` and
    `<service>.example.test`. Confirm `-addext` against the host's `openssl version`.
  - `wire.ts` uses `Bun.connect` with `tls: { ca }`, and `upgradeTLS` (or `node:tls`'s
    `connect({ socket })`, whichever the pinned Bun documents) for STARTTLS. `answer` reads until
    the framing's end:
    - IMAP: the tagged line, or the first line for a greeting, reading `{n}` literals whole;
    - SMTP: a line whose code is followed by a space;
    - ManageSieve: a line starting `OK`, `NO` or `BYE`, reading `{n}` and `{n+}` literals whole;
    - HTTP: end of stream; requests send `Connection: close`.
  - Every module has a header comment saying what it holds and why.
- [ ] **Step 4: The recipes.** `servers-up`, `servers-down`, `servers-reset`, `servers-status`
  and `servers-logs` each get a comment whose last line `just --list` shows.
- [ ] **Step 5: Bring Stalwart up.** Run `mise exec -- just servers-up stalwart`. Expected: six
  lines of `ok`, the release, and exit 0. Record the time from nothing and with the image
  present, and `cat build/servers/stalwart.json | jq 'del(.accounts[].password)'`. Stalwart's
  ManageSieve is shown here for the first time; record its greeting.
- [ ] **Step 6: Planted: the check of a protocol.** Change alice's password on Stalwart through
  its command-line image. Run `bun tools/servers.ts check stalwart`. Expected: exit 1, naming
  `stalwart` and each protocol that signs in. Run `just servers-reset stalwart` and record.
- [ ] **Step 7: Planted: up means seeded.** Run `just servers-down stalwart` and remove its JSON,
  then start the container alone with `docker compose -p zganda-servers --profile stalwart up
  --wait`. Run `bun tools/servers.ts check stalwart`. Expected: fail, though `compose ps` says
  `healthy`. Record.
- [ ] **Step 8: Planted: a seed run twice, and nothing leaves.**
  1. On the seeded server, run `bun tools/servers.ts seed stalwart`. Expected: a refusal naming
     alice and `just servers-reset stalwart`, and the JMAP count unchanged.
  2. Stop `sink` (`docker compose -p zganda-servers stop sink`) and run the submission check.
     Expected: fail. Start `sink` again.

  Record both.
- [ ] **Step 9: Planted: the engine and a taken port.**
  1. Run `env PATH=/usr/bin:/bin bun tools/servers.ts status`. Expected: one line naming a
     container engine with Compose, exit 1, no stack.
  2. Run `just servers-down stalwart`, then `nc -l 127.0.0.1 21000 &`, then
     `just servers-up stalwart`. Expected: a refusal naming `stalwart` and `21000`. Kill `nc`.

  Record both.
- [ ] **Step 10: Gate and commit.** Run `mise exec -- just scripts fmt-check reuse secrets
  suppressions`. Subject `servers: start, seed and check Stalwart and a mail sink`.

### Task 7: Cyrus

**Files:**
- Modify: `servers/compose.yaml`, `servers/servers.toml`
- Create: `tools/servers/cyrus.ts`, and `servers/cyrus/` if anything is mounted

- [ ] **Step 1: The service.** Read `jmap-servers.md` §4.3, `imap-smtp-sieve-servers.md` §4.3
  and `dav-servers.md` T3.
  - The image is `ghcr.io/cyrusimap/cyrus-docker-test-server:latest@sha256:…`, at today's
    digest, with `SKIP_CREATE_USERS=1`.
  - `JMAPBASEURL` names the published HTTP address.
  - The seed's server certificate is mounted at the snakeoil paths Postfix reads, so that
    submission's STARTTLS works. Cyrus's IMAP and ManageSieve stay as shipped, without TLS: that
    is a register entry in Task 13 (SPEC §16).
  - Outgoing mail goes to `sink:1025` if the image has a setting for its relay host. Otherwise
    it goes to the image's own Mailpit, published on no host port and asked through the
    container's address. The server table's `sink` is set to match.
- [ ] **Step 2: The driver.** `createAccounts` sends `PUT /api/<user>` to the administration
  port with an empty mailbox list. `release` reads the IMAP greeting's version. The seed sends
  every message with CRLF ends.
- [ ] **Step 3: Up.** Run `mise exec -- just servers-up cyrus`. Expected: JMAP, IMAP,
  ManageSieve, CalDAV and CardDAV `ok`. Record the time.
- [ ] **Step 4: The open cell, submission.** Submit with SASL PLAIN forced (`curl --login-options
  AUTH=PLAIN`), over STARTTLS, as `alice` and as `alice@example.test`. If either works, add
  `submission` to Cyrus's `protocols` and its endpoint, and make `servers-up cyrus` pass it. If
  neither works, keep the server's own answer for Task 13's limitation entry. Record what was
  seen for the checkpoint.
- [ ] **Step 5: Gate and commit.** Run `mise exec -- just scripts fmt-check reuse`. Subject
  `servers: add Cyrus from its project's test image`.

### Task 8: Apache James on arm64

**Files:**
- Create: `servers/james/Containerfile`, `servers/james/jmap.properties`,
  `servers/james/webadmin.properties`, the ManageSieve and mail-delivery overrides,
  `tools/servers/james.ts`
- Modify: `servers/compose.yaml`, `servers/servers.toml`, `renovate.json` (only if Renovate's
  Dockerfile manager does not match `Containerfile` by default)

- [ ] **Step 1: The Containerfile.** It has two stages.
  - The first is `FROM apache/james:memory-3.9.1@sha256:… AS published`. It runs nothing.
  - The second is `FROM eclipse-temurin:21-jre@sha256:…`. It runs `COPY --from=published /root
    /root`, and the entry point is copied from the published image's configuration
    (`jmap-servers.md` §4.2).
  - It has no `keytool` step. The keystore is mounted instead: `prepare` makes it with
    `openssl pkcs12 -export` from the seed's certificate, under the password James's
    configuration ships with.
  - The header comment says why there are two stages and that nothing of the published image is
    run.
  - Confirm in Renovate's documentation that its Dockerfile manager's default file pattern
    matches `Containerfile`. If it does not, add the narrowest `managerFilePatterns`.
- [ ] **Step 2: Build it on arm64 and confirm.** Run `docker compose -p zganda-servers --profile
  james build`, then `docker image inspect --format '{{.Architecture}}'` on the result.
  Expected: `arm64`, and no emulation used. Record the build time cold and warm (SPEC §5.1 says
  the two-stage form is unshown).
- [ ] **Step 3: Overrides.** Mount these files singly, never a whole directory
  (`imap-smtp-sieve-servers.md` §4.2 pitfall):
  - `jmap.properties`, whose URL prefixes name the published JMAP address;
  - `webadmin.properties`, with the password from an environment file that `prepare` writes;
  - ManageSieve on, with `startTLS="false"`, listed on its plain listener (SPEC §5.1);
  - `RemoteDelivery` sending to `sink:1025` as its gateway.
- [ ] **Step 4: The driver.** `createAccounts` uses WebAdmin: `PUT /domains/example.test`, then
  `PUT /users/<address>` with the `Password` header. `release` reads it from WebAdmin, or else
  from the image tag, and the server table's `release_from` says which. The memory store forgets
  users on a restart; `up`'s "already seeded" test catches that through the check.
- [ ] **Step 5: Up.** Run `mise exec -- just servers-up james`. Expected: JMAP, IMAP (STARTTLS),
  submission and ManageSieve `ok`. Record the time and the resident memory.
- [ ] **Step 6: Gate and commit.** Run `mise exec -- just scripts fmt-check reuse`. Subject
  `servers: build Apache James for arm64 from its published files`.

### Task 9: Dovecot

**Files:**
- Create: `servers/dovecot/auth.conf`, `servers/dovecot/zganda.conf`, `tools/servers/dovecot.ts`
- Modify: `servers/compose.yaml`, `servers/servers.toml`

- [ ] **Step 1: The service.** Read `imap-smtp-sieve-servers.md` §4.2 and §4.6.
  - Mount `auth.conf`, `zganda.conf`, the password file that `prepare` writes to
    `build/servers/dovecot/users` (`{PLAIN}` scheme), and the certificate and key at
    `/etc/dovecot/ssl/tls.{crt,key}`. Each is a single file.
  - Use the 2.4.5 setting names: `submission_relay_host = sink`, port 1025, a Sieve script
    store, and `hostname = dovecot.example.test`.
- [ ] **Step 2: The driver.** `createAccounts` does nothing, since the password file is the set
  of accounts. Messages go by `imap.ts` `appendMessages` with flags and internal dates, and
  `CREATE Archive` comes first. `release` comes from `doveadm --version` through `compose exec`,
  since Dovecot's greeting carries no version. `release_from` says so.
- [ ] **Step 3: Up.** Run `mise exec -- just servers-up dovecot`. Expected: IMAP, submission and
  ManageSieve `ok`, and the sink holding the outside copy. Record the time.
- [ ] **Step 4: Gate and commit.** Subject `servers: add Dovecot with submission relayed to the
  sink`.

### Task 10: Radicale and Baikal

**Files:**
- Create: `servers/radicale/config`, `tools/servers/radicale.ts`, `tools/servers/baikal.ts`
- Modify: `servers/compose.yaml`, `servers/servers.toml`

- [ ] **Step 1: Radicale.** Read `dav-servers.md` §3, §4 T5 and §5.
  - The configuration turns TLS on with the seed's certificate, sets `htpasswd` authentication
    in the plain format, and stores data in the volume `radicale-data`.
  - `prepare` writes the password file to `build/servers/radicale/users`.
  - `createAccounts` makes the collections the seed needs, since a new account has none.
  - `release` comes from the `Server` header, or from `radicale --version` through `compose
    exec`.
- [ ] **Step 2: Baikal.** The image is `ghcr.io/divbast/baikal`, at the tag that carries 0.13.0.
  - Inspect the image first: its ports, whether it serves TLS, its health check, and where it
    keeps data. Record each in the log.
  - `BAIKAL_ADMIN_PASSWORD` comes from an environment file under `build/servers/baikal/`.
  - `createAccounts` makes users through the administration pages over HTTP: log in, then post
    the user form, as `dav-servers.md` T6 did on 0.10.1.
  - If the image serves no TLS, the endpoint is plain, and Task 13 enters it as a limitation.
  - If accounts cannot be made this way, stop and report what the pages answered (SPEC §17
    names it at the checkpoint).
- [ ] **Step 3: Up.** Run `mise exec -- just servers-up radicale` and `… baikal`. Expected:
  CalDAV and CardDAV `ok` on each. Record the times.
- [ ] **Step 4: All six from nothing.** Run `just servers-down`, remove the project's volumes by
  name (`docker volume ls -q --filter label=com.docker.compose.project=zganda-servers`, removed
  one by one) and `build/servers/`, then run `mise exec -- just servers-up`. Expected: every
  server and protocol of `servers.toml` `ok`. Record the time from nothing, the time with
  images present, `docker system df` for this project's images and volumes, and a reset of each
  server.
- [ ] **Step 5: Gate and commit.** Subject `servers: add Radicale and Baikal for calendars and
  contacts`.

### Task 11: The checkpoint

- [ ] **Step 1: Prepare the evidence** in the log:
  - each conflict of SPEC §11 that has arisen, with its output and the narrowest grant;
  - what `config:best-practices` changed (Task 2);
  - the two open cells of SPEC §5.1 (Task 7, Step 4; James's ManageSieve);
  - how Baikal's accounts are made;
  - the budgets measured so far.
- [ ] **Step 2: Ask the developer,** one question at a time: each conflict that needs a grant
  (recommendation first), then the open cells, then Baikal, then the budgets. Apply each answer.
  A grant goes in its tool's configuration with its reason and in `docs/ANALYZER-CONFIG.md`.
- [ ] **Step 3: Commit** what the answers changed, one commit per concern.

### Task 12: The recorder and the comparison

**Files:**
- Create: `tools/exchanges.ts`, `servers/exchanges.toml`, the first recordings under
  `servers/exchanges/jmap/`
- Modify: `crates/testkit/tests/corpus.rs`, `justfile` (`exchanges-record`), `.gitattributes`,
  `REUSE.toml`

**Interfaces:**
- Consumes: `wire.ts` `openLine` and `Line.turns`; `info.ts` `readInfo`; `engine.ts`
  `imageOf`; `register::check_recording` (Task 4).
- Produces:
  - `bun tools/exchanges.ts record [--server <name>]` and `compare [--server <name>]`.
  - The export `compareAll(): Promise<string[]>`, whose findings are empty when everything
    agrees. Task 15 uses it.
  - The recipe `exchanges-record`.

An exchange in `servers/exchanges.toml`:

```toml
[[exchange]]
id = "jmap/session"                # <protocol>/<exchange>; the file is <id>.<server>.warc
servers = ["stalwart", "cyrus", "james"]
endpoint = "jmap"                  # a key of the seed JSON's endpoints
framing = "http"                   # http | imap | smtp | sieve
volatile = ['(?m)^[Dd]ate: [^\r]*'] # masked in both files before comparing, never in the file
[[exchange.turn]]                  # one turn: bytes sent, then one answer read
send = "GET {path} HTTP/1.1\r\nHost: {host}\r\nAuthorization: Basic {basic}\r\nAccept: application/json\r\nConnection: close\r\n\r\n"
# starttls = true                  # after this turn's answer, the line becomes TLS
# expect_close = true              # the answer runs to the end of the stream
```

Template fields come from the seed JSON alone:

- `{host}`, `{path}` (the endpoint's), `{login}` and `{account_id}` of alice;
- `{basic}`, `{password}` and `{sasl_plain}`, the credential forms.

When the recorder writes a request record, each credential field holds `PLACEHOLDER` in place
of its value. A greeting is a turn with `send = ""`. The `{tag}` of an IMAP turn is `a1`, `a2`
and so on, in turn order.

The file, written by `record`:

- A `warcinfo` record (`WARC/1.1`, `Content-Type: application/warc-fields`) with the fields
  `server`, `release` (the seed JSON's), `image`, `digest`, `protocol`, `endpoint`, `security`,
  and `entries`. `entries` lists the register entries that name this file, read from
  `servers/deviations.toml`.
- Then one record per turn and direction, `request` and `response` in order. Each has
  `WARC-Record-ID: <urn:uuid:00000000-0000-0000-0000-NNNNNNNNNNNN>` numbered from 1, the fixed
  `WARC-Date: 2026-01-01T00:00:00Z`, `WARC-Target-URI` built from the endpoint with
  `127.0.0.1` and the container port, `Content-Type` as the Global Constraints say, and
  `Zganda-Security: plain` or `tls`.
- No digest fields.

What `compare` does for each exchange and server:

1. Read the server's JSON. A server that is not up is a finding.
2. Record into memory.
3. Mask the `volatile` patterns in both the fresh and the tracked bytes.
4. Report a difference with the file name and the first differing record and offset.
5. Report a tracked `release` that differs from the JSON's, compared as strings for equality.
6. Ignore files with a release in their name, which are frozen.

`record` first runs `bun tools/servers.ts reset` for the servers it records, records into
`target/exchanges/`, then copies only the files whose masked bytes differ, or that are new, into
`servers/exchanges/`, and prints `git status --short servers/exchanges`. It never writes a
frozen file.

- [ ] **Step 1: Write the per-file fast test first.** In `tests/corpus.rs`, add to the trials one
  `files::Directory` for each subdirectory of `servers/exchanges/`, named `exchanges-<protocol>`,
  whose check is `parse, then assert check_recording is empty`. While no subdirectory exists,
  this gives no trial. The directory is `Optional` until Step 6.
- [ ] **Step 2: The recorder.** Write `tools/exchanges.ts` to the interface. Define
  `jmap/session` and `jmap/mailbox-get` (a `Mailbox/get` of every mailbox's `name`, `role` and
  `totalEmails`) for Stalwart.
- [ ] **Step 3: Record and read.** With Stalwart up, run `mise exec -- just exchanges-record`.
  Expected: two files. Run `mise exec -- just test`: two `exchanges-jmap::` trials, PASS. Open
  one and confirm `zganda-credential-removed` stands where the credentials were.
- [ ] **Step 4: Exact bytes.** Add `servers/exchanges/** -text` to `.gitattributes` with its
  reason, and add an annotation for `servers/exchanges/**` to `REUSE.toml`. After `git add`,
  `git ls-files --eol servers/exchanges/jmap/session.stalwart.warc` shows `attr/-text`. Then
  `git clone --quiet . target/clone-check`, and `cmp` the clone's file with the working tree's.
  Expected: equal. Record this as the fresh-clone row of SPEC §14. Remove the clone.
- [ ] **Step 5: Planted, each recorded and reverted.**
  - (a) Change one byte of a response block in the tracked file and run `bun tools/exchanges.ts
    compare`. Expected: exit 1, naming the file.
  - (b) Set the warcinfo `release` to `0.0.0` and run `compare`. Expected: exit 1, naming the
    file and both releases.
  - (c) Write the real password over the placeholder and run `mise exec -- just test`. Expected:
    FAIL, naming the file.
  - (d) Copy `session.stalwart.warc` to `session.stalwart-0.0.0.warc`, change a byte in it, and
    run `just exchanges-record`. Expected: the copy unchanged (`cmp` against a saved copy).
    Delete it.
- [ ] **Step 6: Required.** Make the corpus directory `Required`, so that a corpus deleted by
  mistake fails.
- [ ] **Step 7: Gate and commit.** Run `mise exec -- just scripts lint test reuse fmt-check
  secrets suppressions`. Subject `servers: record exchanges in WARC and compare them with a
  fresh run`.

### Task 13: The first corpus and the register's first entries

**Files:**
- Modify: `servers/exchanges.toml`, `servers/deviations.toml`
- Create: recordings under `servers/exchanges/{jmap,imap,submission,managesieve,caldav,carddav}/`

- [ ] **Step 1: The exchanges of each listed protocol,** for every server listed for it:

  | Protocol | Exchanges |
  | --- | --- |
  | JMAP | `session`, `mailbox-get` |
  | IMAP | `greeting` (greeting and `CAPABILITY`), `status-inbox` (greeting, STARTTLS where the endpoint has it, `LOGIN`, `STATUS INBOX (MESSAGES)`, `LOGOUT`) |
  | Submission | `ehlo` (greeting, `EHLO client.example.test`, `QUIT`), `auth` (greeting, `EHLO`, STARTTLS where needed, `EHLO`, `AUTH PLAIN`, `QUIT`) |
  | ManageSieve | `greeting`, `listscripts` (greeting, STARTTLS where offered, `AUTHENTICATE "PLAIN"`, `LISTSCRIPTS`, `LOGOUT`) |
  | CalDAV | `principal` (`PROPFIND` of `current-user-principal`), `calendar-query` (`REPORT` over the seeded calendar) |
  | CardDAV | `principal`, `addressbook-query` |

  Each exchange's `volatile` list holds only what changed between two runs from a reset. Find it
  by recording twice and reading the difference.
- [ ] **Step 2: The register's entries.** For each item of SPEC §16 on each server, write an
  exchange that shows it, under the name of the entry's id. Record it, read the server's answer,
  and write the entry: `kind`, `seen` (the release), the standard and section cited from
  `references/ref-standards/`, a one-sentence summary, and the exchange.
  - An item that does not show again is not entered. Note it in the log.
  - Baikal's two items are tried on 0.13.0.
  - Add a limitation for each listed protocol a server cannot serve. Each holds the server's own
    refusal: Cyrus's submission if Task 7 left it open; Cyrus without TLS on IMAP and
    ManageSieve; James's ManageSieve after STARTTLS; Baikal's TLS if it has none.
  - Ids take the form `<protocol>-<server>-<what>`, in lower case with hyphens.
- [ ] **Step 3: Record and tie.** Run `mise exec -- just exchanges-record`, which writes each
  warcinfo's `entries` from the register. Then run `mise exec -- just test`. Expected: one trial
  per file, PASS, and `the_repository_register_corpus_and_server_table_agree` PASS.
- [ ] **Step 4: Planted, each recorded and reverted.**
  - (a) An entry naming `jmap/missing.stalwart.warc`.
  - (b) A recording's `entries` naming `no-such-entry`.
  - (c) An entry with the field `colour = "red"`.

  Run `mise exec -- just test` after each. Expected: FAIL, naming each.
- [ ] **Step 5: Read every recording** for an address outside the reserved domains or anything
  private. `just test` has already passed, so this is a reading for meaning, recorded as done.
- [ ] **Step 6: Gate and commit.** Run `mise exec -- just test reuse fmt-check secrets
  suppressions`. Subject `servers: record the first corpus and the servers' known deviations`.

### Task 14: The fault-injecting proxy

**Files:**
- Modify: `servers/compose.yaml` (service `proxy`, profile `proxy`, also started by `up` with no
  name), `servers/servers.toml` (Stalwart's `http-plain`, `imap-starttls` and submission
  endpoints are those the proxy uses)
- Create: `tools/servers/proxy.ts`

**Interfaces:**
- Produces: `bun tools/servers.ts faults`, which prints one line per break with what the client
  saw and whether the server acted, and exits 1 when a break did not behave as expected.
  `showBreaks(): Promise<BreakResult[]>` is used by Task 15.

The six calls are `POST /proxies`, `DELETE /proxies/{name}`, `POST /proxies/{name}/toxics`,
`POST /proxies/{name}` for `enabled`, `GET /version` and `POST /reset`. Each break follows the
three rules of SPEC §5.6:

- a proxy per check, with its faults set first and the proxy deleted after;
- the client connects to the proxy container's own address;
- "delivered, response lost" is a `downstream` `limit_data` at 0.

Offsets come from the bytes the script sends and from the length of the tracked recording of
the same exchange.

| Exchange (on Stalwart) | Breaks shown | What "acted" is asked of the server directly |
| --- | --- | --- |
| JMAP `Mailbox/set` creating `zganda-break-<n>` over `http-plain` | All six rows of SPEC §5.6 | `Mailbox/get` on the published HTTPS port: does the mailbox exist |
| IMAP up to STARTTLS (`imap-starttls`) | refused; a cut before the greeting; part-way through the greeting; part-way through `a1 CAPABILITY`; after the STARTTLS answer | none: nothing is changed |
| Submission over STARTTLS (alice to bob) | the plain rows as for IMAP; then `downstream` cuts at byte counts across the encrypted part, stepping through the window | bob's inbox count, and the sink |

Every check runs against a freshly reset Stalwart. Each mailbox or message a break leaves
behind is gone at the next reset.

- [ ] **Step 1: The service.** `ghcr.io/shopify/toxiproxy:2.13.0@sha256:…`, with the API
  published on `21140`. Its health check is `GET /version`, written in the Compose file.
- [ ] **Step 2: `proxy.ts`,** to the interface.
- [ ] **Step 3: Show it.** Run `just servers-reset stalwart`, then `bun tools/servers.ts faults`.
  Expected: every row as SPEC §5.6 states. Record each row's result as SPEC §14's proxy row,
  and the byte window in which submission reports a failure but delivers.
- [ ] **Step 4: Planted.** Make the "delivered, response lost" row use an `upstream` cut at the
  request's length. Expected: `faults` reports that the server did not act and exits 1. Revert,
  and record.
- [ ] **Step 5: Gate and commit.** Run `mise exec -- just scripts fmt-check`. Subject
  `servers: break exchanges at a chosen byte with Toxiproxy`.

### Task 15: The live tier and its workflow

**Files:**
- Modify: `tools/servers.ts` (`live`), `justfile` (`live`), `tools/mirror.ts`
- Create: `.github/workflows/live.yml`

**Interfaces:**
- Consumes: `checkAll`, `compareAll`, `showBreaks`, `checkMillion`.

`bun tools/servers.ts live`:

1. Refuse, naming the server, if any small server has no JSON or its container is not running.
2. Reset each small server (`reset <name>` in turn, keeping the authority).
3. Run `compareAll`.
4. Run every listed protocol's check but submission.
5. Run the submission checks.
6. Run `showBreaks`.
7. Run `checkMillion`, printing `million: skipped, not loaded` when it is absent.
8. Exit 1 if any part failed, printing every finding.

- [ ] **Step 1: The recipe.** `live` runs `bun tools/servers.ts live`. Its comment says the tier
  runs at a stage's end and in `live.yml`, and never in `ci`.
- [ ] **Step 2: Run it.** Run `mise exec -- just live` with all servers up. Expected: PASS.
  Record the time, resets included.
- [ ] **Step 3: Planted: a server down.** Run `docker compose -p zganda-servers stop radicale`,
  then `just live`. Expected: a refusal naming `radicale`, before any reset. Run `just
  servers-up radicale`, and record.
- [ ] **Step 4: `live.yml`.** It follows the sketch of `containers-and-seeding.md` §3
  Decision 3, with these changes:
  - triggers `workflow_dispatch` and `schedule: - cron: "17 7 * * 1"`, and no input;
  - action pins and `MISE_VERSION` copied from `slow.yml`;
  - `install_args` with `just` and `bun`, plus `rust` for `seed-mail`;
  - steps: `just servers-up`, `just live`, then `just servers-logs > servers-logs.txt` with
    `if: ${{ !cancelled() }}`, an artifact upload of it, and `just servers-down` with
    `if: ${{ always() }}`;
  - a header comment saying when it runs, and that the Mac runs the same tier at a stage's end.
- [ ] **Step 5: `mirror` learns it.** Add `[".github/workflows/live.yml", ["servers-up",
  "live"]]` to `OTHER_WORKFLOWS`. Then delete the `just live` line and run `mise exec -- just
  mirror`. Expected: `.github/workflows/live.yml: no step runs \`just live\``. Restore it.
- [ ] **Step 6: Twice in a row.** Run `mise exec -- just live` again right after Step 2's run.
  Expected: PASS with the same counts (Review Focus 1).
- [ ] **Step 7: Gate and commit.** Run `fish -c 'just workflows'` and `mise exec -- just mirror
  scripts fmt-check`. Subject `servers: run the live tier from one recipe and weekly in CI`.

### Task 16: The million-message account

**Files:**
- Modify: `servers/compose.yaml` (service `stalwart-million`, profile `million`, volume
  `stalwart-million-data`), `justfile` (`servers-million`)
- Create: `tools/servers/million.ts`

- [ ] **Step 1: The loader.** `loadMillion` does the following:
  1. Start the service and set it up as Stalwart is, with alice alone.
  2. Write `build/servers/stalwart-million.json`, which adds `loadedUnder` (the image digest)
     and `loaded` (the count).
  3. Load messages `0..1_000_000` of the mail seed. Each batch of 10,000 is written by
     `writeMail` into `build/servers/million-batch/`, imported by `Email/import` (upload, then
     import in calls of the session's `maxObjectsInSet`), and deleted.
  4. Raise `loaded` after each batch. A load that stops part-way resumes from `loaded`.
  5. When the JSON's `loadedUnder` differs from the running image's digest, empty the volume and
     load again.

  `servers-reset` never names this service, and `live.yml` never starts it. `checkMillion`
  counts by `Email/query` with `calculateTotal`.
- [ ] **Step 2: Load and measure.** On mains power, run `/usr/bin/time -l mise exec -- just
  servers-million`. Record the wall time, the peak resident memory of the container
  (`docker stats` sampled every 5 s into `target/`), the volume's size settled and at its peak,
  and the machine (model, chip, memory).
- [ ] **Step 3: Planted.** Set `loaded` to 999,999 in the JSON and delete one message through
  JMAP. Run `bun tools/servers.ts live` with only the count part (`live --part million`, a flag
  this step adds). Expected: fail, naming the count. Then run `just servers-million`, which
  reloads the missing message from `loaded`, and record.
- [ ] **Step 4: Gate and commit.** Subject `servers: load a million generated messages into a
  second Stalwart`.

### Task 17: The documents

**Files:**
- Modify: `docs/TESTING.md`, `docs/DEPENDENCIES.md`, `docs/STANDARDS.md`, `docs/PLATFORMS.md`,
  `docs/ANALYZER-CONFIG.md`, `AGENTS.md`, `.claude/skills/opening-and-closing-stages/SKILL.md`

- [ ] **Step 1: `docs/TESTING.md`,** rewritten in place as SPEC §5.9 lists:
  - the live tier beside the two groups: what it holds, where and when it runs, and that an
    agent starts on the Mac the servers its task touches;
  - a section "The servers": the recipes, the seed JSON's fields, the corpus and how a recording
    is taken again and frozen, the register's kinds, and the proxy's three rules;
  - the sentences on a workflow's own pull request removed;
  - SPEC §15's table;
  - Stalwart's web interface fetch, as Task 6 found it;
  - the verification log, keeping every row.
- [ ] **Step 2: `docs/DEPENDENCIES.md`:** the `toml` row (its version, its features, where it may
  be used: `zganda-testkit`); `winnow` marked first used; one row per image with its source,
  what it is for, and what was rejected beside it (SPEC §6).
- [ ] **Step 3: The rest.**
  - `docs/STANDARDS.md`: WARC 1.1, what the recorder writes and what the reader reads; RFC 6838
    for the media types; RFC 2606 and 6761 for every address.
  - `docs/PLATFORMS.md`: SPEC §13's table, with what the tasks found filled in, and OrbStack as
    the container engine.
  - `docs/ANALYZER-CONFIG.md`: the new `.gitattributes` and `REUSE.toml` lines.
  - `AGENTS.md`'s rule 17 reads: "Tests are in two groups, and a live tier." The fast group runs
    in `just ci`; an agent implementing or reviewing a task runs it, the slow tests the task
    touched, and on the Mac the servers the task touches with their checks. The slow group and
    the whole live tier run at the stage's end, and in CI on request and weekly.
  - The skill gains a closing row: "`just live` passes on the host; after a failure, fix and
    rerun it all", with source "rule 17, `docs/TESTING.md`, The servers".
- [ ] **Step 4: Gate and commit.** Run `mise exec -- just fmt-check reuse suppressions`. Subject
  `docs: describe the test servers, the corpus and the live tier`.

### Task 18: Closing

- [ ] **Step 1: The clean machine,** on the branch's last commit:
  1. Run `just servers-down`.
  2. Remove this project's containers, its volumes (by the project label, one by one), the
     images this work pulled or built (each by name, never `-f` on another's), and
     `build/servers/`.
  3. Run `mise exec -- just servers-up`.

  Record the output, which names each server, its release and each protocol answered. This is
  the umbrella's "closes when".
- [ ] **Step 2: The planted failures on the last commit.** Run every row of SPEC §14 again, each
  reverted after, and record each with today's date and machine. The fuzz row runs on
  `zganda-linux`.
- [ ] **Step 3: The whole live tier** on the host: `mise exec -- just live`. After any failure,
  fix it and run the whole tier again.
- [ ] **Step 4: The whole slow group** on the host (`mise exec -- just test-slow`) and on
  `zganda-linux`, with the fuzz run. After any failure, fix it and run the whole group again.
- [ ] **Step 5: The gate** on the host (`fish -c 'just ci'`) and on `zganda-linux`
  (`mise exec -- just ci` but `workflows`).
- [ ] **Step 6: Stage-end measurements.**
  - `mise exec -- just snapshots`.
  - `mise exec -- just mutation main`: each survivor is killed by a test, or noted for the pull
    request with why it stands.
  - The fast group's time after the stage, from three warm runs, against Task 1's baseline.
  - The other projects' containers, volumes and images, compared with
    `target/servers-before/`. Expected: identical.
- [ ] **Step 7: Records.**
  - The verification log is complete.
  - The budgets of SPEC §14 are recorded with their machine.
  - `docs/TESTING.md` is approved by the developer: ask one question.
  - `ARCHITECTURE.md` and the umbrella are changed only as `26700e4` made them.
- [ ] **Step 8: Commit** what Steps 1–7 wrote. Subject `docs: record the evidence that closes
  the test servers stage`.
- [ ] **Step 9: Ask the developer whether to push** (rule 12).
  - On yes, push and open the pull request. Its body is brief, as a human engineer would write
    it, with no stage, plan, spec, task or AI line.
  - Fix CI by updating the pull request. Merge only when the developer says so.
  - After the merge, ask the developer for the first requested run of `live.yml`, and read
    Renovate's first run for what it found in `servers/` (SPEC §11.1, §14).

## Tasks added after the developer's review of `docs/TESTING.md`

On 2026-12-10 the developer declined to approve `docs/TESTING.md` until every tool adopted or
rejected was put to them, one question each. Their answers confirmed every call but four, which
these tasks carry out. SPEC §3 holds the rows. The servers changed, so Task 18's closing evidence
is taken again after them (Task 22).

### Task 19: Postfix in front of Dovecot

**Files:** `servers/postfix/` (new: `Containerfile`, `main.cf`, `master.cf`), `servers/compose.yaml`,
`servers/dovecot/zganda.conf`, `servers/servers.toml`, `tools/servers/` (`postfix.ts` new; `table.ts`,
`drivers.ts`, `seed.ts` or `info.ts`, `checks.ts`, `million.ts`), `servers/exchanges.toml`,
`servers/deviations.toml`, `servers/exchanges/submission/`, the documents.

- [ ] **Step 1:** A `postfix` image built from `servers/postfix/Containerfile`: pinned
  `alpine:<tag>@sha256:<digest>` and `apk add postfix`. The research is
  `.superpowers/sdd/2026-12-09-stage-03-test-servers/postfix-research.md` (the trial's `main.cf` and
  `master.cf`): submission on 587 (STARTTLS required) and 465, sign-in through Dovecot's SASL over
  TCP, `example.test` delivered to Dovecot over LMTP, everything else relayed to the sink. Sender
  ownership is not checked (the developer's call). `reject_unknown_recipient_domain` stays off, since
  `example.org` publishes a null MX.
- [ ] **Step 2:** Dovecot gains a plain LMTP listener and an auth listener on the project network,
  never published; `protocols` adds `lmtp`. Its own submission service stays, published as now, and
  relays to Postfix instead of the sink.
- [ ] **Step 3:** A separate `postfix` entry in `servers/servers.toml` (`protocols =
  ["submission"]`, in the `dovecot` profile) that uses Dovecot's accounts; its release is read from
  `postconf -h mail_version`. `relays_only` goes from the table and the scripts: through either
  submission endpoint, bob's copy is now delivered to his INBOX and the outside copy reaches the
  sink. Postfix waits for Dovecot's health.
- [ ] **Step 4:** The submission recordings taken again with `just exchanges-record`: Postfix's as
  `*.postfix.warc`; Dovecot's own where its relay changes them. The `relays_only` limitation goes;
  the `SIZE` deviation stays with Dovecot. Plant: Postfix stopped, `servers-up` refuses naming it.
- [ ] **Step 5:** `docs/DEPENDENCIES.md` (the Alpine image and its `postfix` package, and what was
  rejected beside it), `docs/TESTING.md` (The servers), `docs/PLATFORMS.md` if anything differs.
  Gate: `just ci`; `just live`.

### Task 20: The small decisions

- [ ] `Brewfile` gains `brew "openssl"`, which the scripts need before macOS's LibreSSL;
  `just doctor` checks it if it checks the others.
- [ ] `renovate.json`: images under `ghcr.io/divbast/` take no minimum release age, as
  `docs/DEPENDENCIES.md` already says.
- [ ] `docs/TESTING.md` and `docs/DEPENDENCIES.md` state each tool decision as the developer's,
  with its reason.

### Task 21: Codecov and Coveralls

From the research at `.superpowers/sdd/2026-12-09-stage-03-test-servers/coverage-services-research.md`
and the developer's sign-ups: `measure.yml` uploads `lcov.info` to both, after `just coverage`,
never failing the run and posting no status or comment that could become a gate. `docs/TESTING.md`
rule 16 and Coverage and mutation, `docs/DEPENDENCIES.md` and `docs/ANALYZER-CONFIG.md` follow. Shown
working on the first requested run after the merge.

### Task 22: Closing again

Task 18's Steps 1 to 6 on the new last commit, then the developer's approval of `docs/TESTING.md`
and the question of the push.
