# Stage 3: Test servers

**Status:** approved by the developer on 2026-12-09. Names of files, recipes and
services are provisional.

This document designs stage 3 of the [umbrella specification](2026-12-07-umbrella-v2-design.md)
(§6.3 there). Stage 2 built the mechanisms that produce evidence inside the repository. Stage 3
builds what the wire is checked against: real mail, calendar and contact servers in containers,
a corpus of what they send, a register of where they depart from their standards, and a proxy
that breaks an exchange at a chosen point. It adds no client code.

Three documents are authoritative and are not repeated here:

- [`ARCHITECTURE.md`](../../../ARCHITECTURE.md), the design. "§7 of the architecture" points
  into it.
- The umbrella: the rules every stage inherits. "Rule 6" below is rule 6 of its §4.
- [`docs/TESTING.md`](../../TESTING.md) and [`docs/DEPENDENCIES.md`](../../DEPENDENCIES.md), which
  this stage extends.

The research behind every choice is in
[`docs/superpowers/research/stage-03/`](../research/stage-03/): six reports, each with the field
of candidates, what a trial said, and what was not measured. Every server named below was
started and exercised on the Mac during that research, natively on arm64, with one exception:
Baikal ran from another image, at 0.10.1, and `ghcr.io/divbast/baikal` was not inspected.

## 1. Intent

Every protocol crate that follows must read what real servers send, not what their standards say
they send (rule 6, and "Backends read real servers" in §17 of the architecture). The stages that
write those crates are far apart: JMAP from stage 16, IMAP from stage 37, DAV from stage 49. If
each stood up its own servers, the set-ups would differ and the first one would have decayed by
the time the third arrived.

Stage 3 stands the servers up once, at pinned releases that Renovate moves, behind one recipe.
It records a first corpus from them with plain protocol tools, so that the format, the way a
recording is taken again and the tie between a recording and the register are all settled before
any parser reads one. The developer's earlier project, `~/projects/jmap-client`, has a working
three-server set-up of this kind; it is the model, adapted to this repository's tools and rules.

## 2. Goals, non-goals and anti-goals

### Goals

- **Six servers behind one recipe.** From a machine that has only the repository's tools and a
  container engine, `just servers-up` brings every server up, seeds it, and shows that each
  answers a seeded account over every protocol it is listed for.
- **The same small accounts on every server:** two users, generated mail, a calendar with events
  and a to-do, an address book, a Sieve script.
- **A corpus of recorded exchanges,** one exchange to a file, each naming its server and
  release, which a recipe takes again and compares.
- **A deviations register** that is data, tied to the corpus in both directions by a fast test.
- **A fault-injecting proxy** shown to break an exchange before, during and after each direction
  of it, at a point the caller chooses.
- **A million-message account** on Stalwart, seeded from stage 2's generator.
- **A live tier with its own recipe and workflow,** and the heavy workflows moved off pull
  requests.

### Non-goals

- **No client code, and no Rust that touches the network.** The servers are driven by `curl`
  and by the Bun script. The Rust side of the live tier (a nextest profile, a test target, a
  module that reads what the seed wrote) is built by the first stage that has a client.
- **Not a conformance suite.** `imaptest` and `caldav-server-tester` were run in the research
  and are not adopted; stages 37 and 49 decide whether they want them.
- **No provider.** Gmail, Fastmail and the rest belong to the stages that name them.
- **No further servers.** mox, Nextcloud, Xandikos and RustiCal were run and are left out (§6).
- **No servers inside `zganda-linux`.** Locally the live tier belongs to the Mac.
- **No front that ends TLS before the proxy.** Whether fault tests need one is decided by the
  stage that writes them, from the facts in §5.6.
- **No million-message account on a second server, and none in CI.**

### Anti-goals

- **A recording that holds a credential, or an address outside a reserved domain** (rule 10).
- **Mail that leaves the machine.**
- **A server that counts as up because its container is healthy.** Up means it answered a
  seeded account.
- **A register entry with no recording behind it.**
- **A set-up that touches another project's containers, images or volumes.** The Mac runs
  several.
- **A pin nothing moves.** Every image has a tag and a digest that Renovate reads.

## 3. Decisions

"Developer" marks what the developer decided on 2026-12-09, one question at a time. "Proposed"
marks a call of this document, open to correction.

| Topic | Decision | By |
| --- | --- | --- |
| The live tests | A tier of their own, beside the fast and slow groups. In CI they run on request and once a week, never on a pull request or a merge. Locally they run on the Mac alone, against containers in OrbStack, at a stage's end before the pull request | Developer |
| The other heavy workflows | `slow.yml`, `fuzz.yml` and `measure.yml` also run only on request and once a week. No workflow but `ci.yml` runs on a pull request, and the trigger "a pull request that changes the workflow's own file" is removed everywhere | Developer |
| The model | The container set-up of `~/projects/jmap-client`, adapted | Developer |
| The servers | Six: Stalwart, Cyrus, James, Dovecot, Radicale and Baikal (§4, approach A) | Developer |
| James on arm64 | An image of our own, which copies the Java files out of the pinned published image onto an arm64 Java runtime | Developer |
| Cyrus | The Cyrus project's own test-server image, pinned by digest | Developer |
| Baikal | The developer's published image, `ghcr.io/divbast/baikal` | Developer |
| Names | Engine-neutral: `Containerfile`, `compose.yaml`, "container", "image" | Developer |
| The corpus format | WARC (ISO 28500), uncompressed, one exchange to a file | Developer |
| Where submitted mail goes | Mailpit, as a sink | Developer |
| Setting Stalwart up | Stalwart's own command-line image applies a plan | Developer |
| The fault-injecting proxy | Toxiproxy | Developer |
| Reading a recording in Rust | A reader of our own on `winnow`, in `zganda-testkit` | Developer |
| Reading the register in Rust | The `toml` crate, with its `parse` and `serde` features only, in `zganda-testkit` | Developer |
| The register's format | Not Markdown | Developer |
| What runs the live checks in this stage | The Bun script alone; nothing in Rust reaches a server yet | Developer |
| The million-message account | Stalwart, on the Mac, on request | Developer |
| Fast tests of the corpus and the register | All four of §5.5. They test files the tests depend on, as the oracle replays do, and are not enforcement scripts in rule 2's sense | Developer |
| An agent and the servers | An agent implementing or reviewing a task starts the servers that task touches, on the Mac, and runs their checks; the whole live tier runs once, at the stage's end | Developer |
| Renovate and image digests | `renovate.json` extends `config:best-practices` in place of `config:recommended` | Developer |
| The register's file and kinds | TOML, at `servers/deviations.toml`; an entry is a deviation or a limitation (§5.5) | Proposed |
| Where things live | One directory, `servers/`, for the Compose file, each server's configuration, the seeds, the corpus and the register; two scripts under `tools/` | Proposed |
| Credentials | None is tracked. The seed generates every password and the test certificates into `build/servers/`, new at each reset | Proposed |
| Who uploads generated mail | A small Rust program writes the generator's messages and records to files; the Bun script uploads them. No HTTP or TLS crate is brought forward | Proposed |
| What sends a recorded exchange | The Bun script, over connections it opens itself, TLS included, sending exactly the bytes the exchange's data defines; Bun's pin in `mise.toml` makes a request the same on every machine | Developer |
| The tools of the checks | The host's `curl` and `openssl`; ManageSieve, which `curl` does not speak, through the script's own connection | Proposed |
| Transport security | Every server listens with TLS wherever it can, under one test certificate authority made by the seed; plain listeners stay where a server needs them, and the proxy uses Stalwart's plain HTTP and the plain text before STARTTLS. No plain sign-in is opened for the proxy (§5.6) | Proposed |
| Where a pin is written | Once, as `name:tag@sha256:digest`, in `servers/compose.yaml` or the `Containerfile` | Proposed |
| A recording and volatile values | The file holds the bytes the server sent, with credentials replaced. Values that change from run to run are masked only when two recordings are compared | Proposed |
| When a server's pin moves | Renovate's pull request merges on `ci.yml` alone, as every pin does. The next live run fails on each recording that differs or names another release than the server reports, and a person takes them again | Proposed |
| What "behind the pin" compares | The release the server reports, for equality; the digest is recorded but a new one alone does not fail (§5.4) | Proposed |
| A recording of a fixed deviation | Frozen under a name with its release, never taken again; only the current release's file is re-taken (§5.4) | Proposed |
| The state a live run starts from | Each small server reset to its seed; reads before writes; a seed refuses an account that holds mail (§5.3) | Proposed |
| The proxy and TLS | Protocol points on Stalwart's plain HTTP and before STARTTLS; byte-count cuts after it; no plain sign-in opened (§5.6) | Proposed |
| The container engine | Not in the `Brewfile`. The script says what is missing; `docs/PLATFORMS.md` names OrbStack | Proposed |
| The project's own departures from a standard | Stay in `docs/REGISTER.md`, as `docs/STANDARDS.md` says; rule 18's words are brought in line (§7) | Proposed |
| Postfix in front of Dovecot | Our own image, pinned Alpine with its `postfix` package; a separate `postfix` entry using Dovecot's accounts; Dovecot's submission kept, relaying to Postfix; sender ownership not checked (Tasks 19, after review) | Developer |
| The host's OpenSSL | Kept, and added to the `Brewfile` | Developer |
| Coverage services | Codecov and Coveralls, from `measure.yml`, informational only, in this stage | Developer |

## 4. Approaches considered

| Approach | What it gives | What it costs |
| --- | --- | --- |
| **A. Six servers now:** Stalwart, Cyrus, James, Dovecot with a sink, Radicale, Baikal | Every protocol has Stalwart and at least two independent servers beside it. Recordings of an independent IMAP server and two DAV servers exist before the engine and the store are designed | Three seeds are kept for a long time before a client uses them |
| **B. The JMAP three now:** Stalwart, Cyrus, James; Dovecot at stage 37, Radicale and Baikal at stage 49 | The least upkeep. Between them the three speak every protocol, so each mechanism is still proven | The umbrella changes, the research is done again later, and the DAV servers left are two that share Stalwart's and Cyrus's code |
| **C. All ten tried:** A, and mox, Nextcloud, Xandikos and RustiCal behind an on-request profile | The widest behaviour | Ten seeds; Nextcloud alone is 2.1 GB on a disk that is 97 % full; RustiCal needs a token made through its web pages |

**Chosen by the developer: A.** It is what the umbrella's §6.3 asks for, and what was learnt
about the four servers left out is kept in the research for the stages that may want them.

## 5. What the stage delivers

### 5.1 The servers

| Server | Release judged | JMAP | IMAP | Submission | ManageSieve | CalDAV | CardDAV |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Stalwart | 1.2.4 | yes | yes | yes | yes | yes | yes |
| Cyrus | the test image; it reports 3.13.8-650 | yes | yes | open | yes | yes | yes |
| Apache James | 3.9.1 | yes, mail only | yes | yes | yes, without STARTTLS | | |
| Dovecot | 2.4.5 | | yes | yes, relaying to the sink | yes | | |
| Radicale | 3.9.3 | | | | | yes | yes |
| Baikal | 0.13.0 | | | | | yes | yes |

"Yes" is a protocol the server is **listed for**: `just servers-up` fails unless a seeded
account is answered over it. The list is data, in one table the script reads
(`servers/servers.toml`), so the recipe, the check and the documents cannot disagree.

Two cells are not plain:

- **Cyrus, submission: open.** In the research every sign-in was refused with 535 and the cause
  was not found; `curl` had chosen a mechanism the image's password check cannot serve. The
  plan tries again with the PLAIN mechanism forced. If it works the cell is "yes"; if not, the
  cell is a limitation in the register with the server's own answer as its recording.
- **James, ManageSieve.** James rejects the first command after STARTTLS, so it is listed for
  ManageSieve on its plain listener, and the STARTTLS failure is a register entry.

Stalwart's ManageSieve was not tried in the research; the stage shows it.

**The images.** Each is written once as `name:tag@sha256:digest`. Each is native on arm64.

| Image | For |
| --- | --- |
| `stalwartlabs/stalwart` | Stalwart |
| `ghcr.io/stalwartlabs/cli` | Applying Stalwart's set-up plan |
| `ghcr.io/cyrusimap/cyrus-docker-test-server` | Cyrus. A development build, so its tag is `latest` and only its digest says which |
| `apache/james`, the `memory` application | The Java files of James. Published for amd64 only |
| `eclipse-temurin`, a Java 21 runtime | What our James image runs on |
| `dovecot/dovecot` | Dovecot |
| `axllent/mailpit` | The sink |
| `ghcr.io/kozea/radicale` | Radicale |
| `ghcr.io/divbast/baikal` | Baikal |
| `ghcr.io/shopify/toxiproxy` | The fault-injecting proxy |

**James.** `servers/james/Containerfile` has two stages. The first names the pinned published
image and runs nothing in it; the second starts from the Java runtime and copies the
application's directory across. No amd64 program is executed, so nothing is emulated, and
Renovate moves both pins. The research copied the files with the engine's copy command and ran
the result on arm64 (ready in under 3 s); the two-stage form is unshown and the plan shows it.

**How they are run.** One Compose file, `servers/compose.yaml`, with a service and a profile for
each server, under a project name of this repository's own, so that no container, network or
volume can be mistaken for another project's. No service sets a container name. Every published
port is bound to `127.0.0.1`, in a range the plan assigns clear of the ports other projects on
the Mac use. Every service has a health check, written in the Compose file where the image has
none.

**Set-up differs by server,** and each server's files are in `servers/<name>/`:

| Server | How an account comes to exist |
| --- | --- |
| Stalwart | Started in recovery mode with one administrator, its command-line image applies a plan (`servers/stalwart/`), and it is restarted without recovery: 8 to 14 s. Accounts can also be made by JMAP calls of Stalwart's own (`x:Account/set`), as the research did; the plan is chosen because it states the whole set-up in one file that Stalwart's own tool applies. The plan also lifts the default request, upload and sign-in limits and the automatic ban, each with its reason beside it, since a seed and a test run trip them |
| Cyrus | The image's own administration interface creates a user; any password is accepted |
| James | Its WebAdmin interface, with the administrator's password pinned to a generated value. The memory store forgets users on a restart, so a start is always followed by the seed |
| Dovecot | A password file the seed writes and mounts |
| Radicale | A password file the seed writes and mounts |
| Baikal | The image creates the administrator from `BAIKAL_ADMIN_PASSWORD`; users are created over HTTP through its administration pages. Unshown: the research ran another image at 0.10.1, and the image has no shell |

**Recipes.**

```text
just servers-up [name]      start, wait for each to answer, seed, check; no name means all
just servers-down [name]    stop and remove the containers; volumes are kept
just servers-reset [name]   remove the volumes as well, then servers-up
just servers-status         what runs, at which release, and what answers
just servers-logs [name]
just servers-million        the million-message Stalwart (§5.7)
just exchanges-record       take the recordings again and rewrite the files that differ (§5.4)
just live                   the live tier (§5.3)
```

All of them are `tools/servers.ts` and `tools/exchanges.ts`, Bun scripts in the style of
`tools/kde.ts`. A script first checks that a container engine with Compose answers, and says
what to install when none does. It never removes anything it did not create: every command
names the project, and no prune of any kind is used.

**What the seed leaves behind.** `build/servers/<name>.json`, which git ignores: the server's
release as the server reports it, each protocol's host, port and security, the container's own
address, the two accounts with their generated passwords, and the path of the certificate
authority. Later stages' live tests read these files.

### 5.2 Accounts and seeding

Every server gets `alice` and `bob` at `example.test`, a domain RFC 6761 reserves. What each
account holds is the same everywhere, as far as the server's protocols reach:

| Content | From | Written by |
| --- | --- | --- |
| A few dozen messages, in the mailboxes and with the keywords their records name | `zganda-mailgen`, at a fixed seed | JMAP `Email/import` where the server has JMAP; IMAP `APPEND` on Dovecot |
| A calendar: a single event, an all-day event, a recurring event with an exception, an event in a named time zone, a to-do | iCalendar files in `servers/seed/`, written by hand | CalDAV `MKCALENDAR` and `PUT` |
| An address book of a few cards, one with a name outside ASCII | vCard files in `servers/seed/` | CardDAV `MKCOL` and `PUT` |
| One Sieve script | A file in `servers/seed/` | ManageSieve `PUTSCRIPT` |

Seeding goes through the protocol a client would use, never through a server's files, so the
seed is itself a first check of each protocol. A message is sent with CRLF line ends, which
Cyrus requires.

**The Rust program.** `zganda-testkit` gains a program that writes a range of the generator's
messages, and the record of each, to files. The script reads them and uploads. The crate
already writes generated messages to a directory for the oracle, and already depends on
`serde_json`; nothing is added to `zganda-mailgen`, which stays free of our crates and of
effects.

**Nothing leaves the machine.** Each mail server's only route for outgoing mail is the sink.
The check submits one message to the other account and to an address at a reserved domain that
resolves, and finds the copy in the sink. An isolated network cannot publish ports, so this
rests on each server's configuration and on that check, not on the network.

### 5.3 The live tier

The tier is everything that needs a real server or the proxy. In this stage it has four parts,
all run by `just live`, which first refuses, naming the server, if any server is not up. It
then resets each small server to its seed, so that every run starts from the same accounts,
and runs the parts that only read before those that write: the recordings, then the reads of
part 1, then the submission check and the proxy. A seed refuses an account that already holds
mail, since Stalwart's import does not notice a message it already has, and a second seed on a
kept volume would double the mail.

1. **Every server answers on every protocol it is listed for,** with a seeded account and the
   expected count:

   | Protocol | The check |
   | --- | --- |
   | JMAP | The session with credentials, then `Email/query` whose total is the seeded count |
   | IMAP | Sign in; `STATUS` of the inbox gives the seeded count |
   | Submission | Sign in and send; the message is in the recipient's inbox and in the sink |
   | ManageSieve | Sign in; `LISTSCRIPTS` names the seeded script |
   | CalDAV | From the principal to the calendar home to the calendar; a report counts the events |
   | CardDAV | The same, to the address book and its cards |

   Each runs over TLS against the test certificate authority wherever the server offers TLS.
2. **Every recording is taken again and compared** (§5.4).
3. **Each break point of the proxy is shown** (§5.6).
4. **The million-message account, when it exists, still counts a million.** It is skipped, and
   said to be skipped, where it does not exist.

`just servers-up` ends with part 1 alone, which is what the umbrella's "closes when" asks.

**Where it runs.** On the Mac, at a stage's end, before the pull request, with the fast and
slow groups. In CI, `live.yml` runs it on request and once a week on the Linux arm64 runner,
which has a container engine and Compose: `just servers-up`, `just live`, the servers' logs
kept as an artifact, and `just servers-down` whatever happened. An agent implementing or
reviewing a task starts the servers that task touches, on the Mac and never in `zganda-linux`,
and runs their checks (`just servers-up <name>`, and the parts of the live tier the task
changed); it does not run the whole tier, which runs once at the stage's end.

### 5.4 The corpus

```text
servers/exchanges/<protocol>/<exchange>.<server>.warc
servers/exchanges/jmap/session.stalwart.warc
servers/exchanges/imap/select-inbox.dovecot.warc
```

- **One exchange to a file.** For HTTP, a request and its response. For a line protocol, one
  short session: the turns from the greeting to the point of interest.
- **The file is WARC 1.1, uncompressed.** It opens with a `warcinfo` record that names the
  server, the release the server reported, the image's tag and digest, the protocol, and the
  register entries the exchange is evidence for. An HTTP exchange is a `request` and a `response` record
  of type `application/http`. A turn of a line protocol is a record whose block is the bytes
  that crossed, under a media type of our own; WARC leaves the type of such a block open, and
  the plan names ours in the tree RFC 6838 gives to unregistered types.
- **Recorded by the script itself.** `tools/exchanges.ts` opens the connection, with TLS or
  STARTTLS where the exchange asks for it, sends the bytes the exchange defines, and keeps every
  byte that crosses in either direction, after TLS. It sends a turn, reads until the protocol's
  end of answer (a tagged line, a final reply code, a complete HTTP message), and goes on, so
  one session can hold any commands an entry needs. It writes the file: fixed record
  identifiers and dates, no digests, every credential replaced with one fixed placeholder. No
  `curl` or `openssl` build shapes a request, so a recording taken on the Mac compares with one
  taken on the runner. The research found that `wget`'s own WARC writer stores its command
  line, password included; nothing of the kind is written here.
- **An exchange is defined once, as data:** the bytes to send, turn by turn, with the
  credential as a placeholder the script fills in, and the servers it is taken from. The
  recording, and taking it again, are the same code path.
- **Compared, not regenerated.** `just live` records each exchange afresh and compares it with
  the tracked file after masking, in both, the values that exchange declares volatile (a time,
  a state string, an identifier a server draws at random). A difference outside the mask
  fails, naming the file. So does a recording whose reported release differs from the release
  the running server reports. Releases are compared for equality, never for order, since
  Cyrus's test image reports a development build. A new digest under the same release is not
  a failure by itself; a change in what the server sends shows in the comparison.
  `just exchanges-record` resets the servers, records into a scratch directory, and replaces
  only the files that differ; a person reads the diff.
- **Evidence of a fixed deviation is frozen.** When a newer release stops showing a deviation,
  the recording from the release that showed it is renamed
  `<exchange>.<server>-<release>.warc`, and the register entry names that file. A frozen file
  is never taken again or replaced; the fast tests still read it. Only the file without a
  release in its name follows the current pin.
- **Kept byte for byte.** `.gitattributes` marks `servers/exchanges/**` `-text`, since a
  recording holds CRLF and bytes that are not text, and `REUSE.toml` covers the files, which
  cannot carry a header.

**The first corpus** is small. For each server and each protocol it is listed for: the
discovery or greeting, the sign-in, and one read of seeded data. Beyond that, one exchange for
each register entry. Later stages add their own (rule 6).

**The reader.** `zganda-testkit` gains a module that reads a recording: one public function
from bytes to the records, written with `winnow` as `docs/Parsing.md` says. It checks each
declared length against the bytes that remain before it takes them, keeps header values as
bytes, and refuses a file with LF line ends. As the first grammar on `winnow` it brings what
`docs/DEPENDENCIES.md` says the first user owes: a fuzz target, with its seeds and its replay
in the fast group.

### 5.5 The deviations register

`servers/deviations.toml`. An entry is one of two kinds:

- **A deviation:** a server departs from a standard, or uses a freedom of it that a client is
  likely to assume away.
- **A limitation:** a server cannot do something, which excuses it from a live test (rule 6).
  Its recording is the server's own refusal.

```toml
[[entry]]
id = "jmap-james-query-total"
kind = "deviation"
server = "james"
seen = "3.9.1"
standard = "RFC 8620"
section = "5.5"
summary = "`Email/query` with `calculateTotal` true returns no `total`."
exchanges = ["jmap/email-query-total.james.warc"]
```

An entry stays when a newer release stops showing it, since people run old servers: it gains
the release that fixed it, and keeps its recording from the release that showed it. The stage
that writes the code which tolerates a deviation adds what the client does and the test that
shows it (§7 of the architecture); this stage enters observations only.

**Fast tests,** in `zganda-testkit`, read both sides:

- every file under `servers/exchanges/` parses, one test per file;
- every exchange an entry names exists, and names that entry; every entry a recording names
  exists;
- every server named is in the server table; no identifier is used twice; no field is unknown;
- every recording's credential fields hold the placeholder, and every mail address in one is at
  a reserved domain.

### 5.6 The fault-injecting proxy

Toxiproxy carries bytes between a client and a server and cuts the stream at a byte the caller
chooses, in either direction. It runs as one more service of the Compose file.

| Break point | How |
| --- | --- |
| Before the connection is accepted | The proxy is disabled: the client is refused |
| Accepted, before any request byte | A reset, a close or a stall on the stream towards the server |
| Part-way through the request | A cut on that stream after N bytes |
| The whole request delivered, no byte of the response | A cut on the stream towards the client at 0 bytes. The server has acted on the request |
| Part-way through the response | A cut on that stream after N bytes |
| The whole response, then no close | A cut at the response's length, then a slow close |

Three rules make a break repeatable, and `docs/TESTING.md` records them:

1. A proxy is made for one check, its faults are set before the first connection, and it is
   deleted afterwards. Adding a fault to a connection in use crashed the daemon once.
2. The client connects to the proxy container's own address. Through a published port on the
   Mac, a reset and a refusal both arrive as an ordinary close.
3. "Delivered, but the response lost" is a cut towards the client at 0, not a cut towards the
   server at the request's length, which left Stalwart not acting on the request.

**What this stage shows,** all on Stalwart, with what the client saw and, asked of the server
directly, whether the request took effect:

- every row of the table on a JMAP call over plain HTTP, where each row is a protocol point;
- on IMAP and on submission, the rows that fall in the plain text before STARTTLS (before the
  greeting, part-way through it, part-way through a command, after the server's answer to
  STARTTLS), placed at protocol points; then, after STARTTLS, cuts by byte count across the
  encrypted stream, as the research did to find the window in which submission reports a
  failure and the message is delivered all the same.

No server opens a plain listener with plain sign-in for this. The script drives the proxy
through six calls of its HTTP interface.

**TLS, as found.** Toxiproxy has no TLS of its own. It carries a TLS connection and cuts it by
byte count, but a byte count inside TLS is not a protocol point: the end of the handshake moved
by a byte between sessions, and the client reports every cut the same way, as an unexpected end
of the stream. A cut towards the client at 0 bytes stops the handshake, not a response. A stage
that needs breaks at protocol points after STARTTLS or on HTTPS has two ways, plain listeners
with plain sign-in behind the proxy or a front that ends TLS before it; neither is built here.

### 5.7 The million-message account

`just servers-million` starts a second Stalwart, in a profile and a volume of its own, and
loads one account with the generator's first million messages by JMAP `Email/import`. It is
not part of `just servers-up`, is never reset by `just servers-reset`, and is never started in
CI. It is for reading: a test that writes uses the small servers.

The seed records the image digest it loaded under, and loads again when the pin has moved. No
archive of the loaded store is kept, since a restored one is tied to the image that wrote it.

**Unmeasured at this size.** The research loaded 100,000 messages in 11.3 s and 133,000 in
all. By that rate a million takes about two minutes and settles near 4 GiB, with about 8 GiB
at the peak and 1.6 GiB of memory while loading. The stage measures the real figures and
records them with the machine.

### 5.8 Workflows

| Workflow | Runs on |
| --- | --- |
| `ci.yml` | A push to `main`, a pull request, daily, on request: unchanged |
| `live.yml`, new | On request, and weekly |
| `slow.yml` | On request, and weekly: the schedule is new |
| `fuzz.yml` | On request, and weekly: the schedule is new, the pull request trigger goes |
| `measure.yml` | On request, and weekly: the pull request trigger goes |

The repository's `mirror` check learns that `live.yml` must run `servers-up` and `live`.

### 5.9 Documents

- **`docs/TESTING.md`:** the live tier beside the two groups, with what it holds, where and when
  it runs; a section on the servers, the corpus, the register and the proxy's three rules; the
  sentences on a workflow's own pull request rewritten; the verification log.
- **`docs/DEPENDENCIES.md`:** `toml` in `zganda-testkit`; `winnow`'s first use; the images, each
  with its source, what it is for and what was rejected beside it.
- **`docs/STANDARDS.md`:** WARC, and how far our recorder and reader go.
- **`docs/PLATFORMS.md`:** the container engine, and what differs by platform (§13).
- **`docs/ANALYZER-CONFIG.md`:** what `config:best-practices` turns on and what each part does
  here; the new `.gitattributes` and `REUSE.toml` lines.
- **`AGENTS.md`** and the skill `opening-and-closing-stages`: the short form of rule 17,
  including that an agent starts on the Mac the servers its task touches and runs their checks,
  and one more closing check, that the whole live tier passes on the host.

## 6. Survey, and what is adopted or written

Rule 3: the survey came first, and the developer approved each dependency on its own. Versions
are those judged; each is taken at the release current when it is added.

### Adopted in this stage

| Tool or library | Version judged | For | Rejected beside it |
| --- | --- | --- | --- |
| Stalwart | 1.2.4 | The reference server: every protocol | |
| Stalwart's command-line image | current | Applying the set-up plan | The same changes as JMAP calls from the script (`x:Account/set` and the rest): they work, but state the set-up as a sequence of calls rather than one file |
| Cyrus's test-server image | the digest of 2026-11-13 | JMAP, IMAP, DAV and Sieve from a second code base | An image of a Cyrus release built by us: a long build and an image to keep; not tried |
| Apache James, and a Java 21 runtime | 3.9.1 | A third code base for JMAP, IMAP and submission | The published image under emulation: none is used. A release archive: none exists for this application |
| Dovecot | 2.4.5 | The most deployed IMAP server; submission and ManageSieve | mox: strict and fast, kept for stage 37 to weigh |
| Mailpit | 1.34.1 | The sink, with an interface to ask what arrived | A server that discards: nothing to check |
| Radicale | 3.9.3 | A DAV server sharing no code with the others | Xandikos: one user, and a password only with its own certificate |
| Baikal | 0.13.0, the release the image carries | The sabre/dav family, which many hosted services run | Nextcloud: 2.1 GB, and it refused parallel writes |
| Toxiproxy | 2.13.0 | Breaking an exchange at a chosen byte | mitmproxy: cuts only between whole HTTP messages, and cannot see STARTTLS |
| `toml` | 1.2.3, `parse` and `serde` only | Reading the register in Rust; already in the lock file, so no package is added | `basic-toml`: no release in a year. JSON: no comments and no multi-line text |
| Renovate's `config:best-practices` | current | Pinning and moving image digests | `docker:pinDigests` alone |

Also rejected: `testcontainers`, which brings `bollard`, `tokio` and the banned `ring`; the
runner's service containers, which cannot build James and would state each server's start a
second time, apart from the recipes; SOGo, DAViCal and
Davis, which add no code base the six lack.

### Decided in stage 1, first used here

| Library | Used by | What `docs/DEPENDENCIES.md` says its first user adds |
| --- | --- | --- |
| `winnow` | `zganda-testkit`, the reader of recordings | A fuzz target for its first grammar |

### Written here, and why no existing tool serves

- **The reader of recordings.** Five crates were tried. `warc` fails the advisory check through
  `chrono`; `fastwarc` fails it and the licence check, and accepts damaged files; `warc-rs` is
  asynchronous only; `warcat` brings 118 crates. `rust_warc` passes, but allocates a record's
  declared length before reading it, so a damaged file aborts the test program.
- **The recorder.** No tool writes a WARC file for IMAP, SMTP or ManageSieve, and the one that
  writes them for HTTP stores the password. `curl --trace` shows the bytes, but its requests
  differ between builds and it sends only its own IMAP and SMTP commands. The script's
  send-and-read loop, on Bun's own sockets and TLS, is small and is the same everywhere.
- **The six calls to Toxiproxy,** in the script: both published Rust clients date from 2021, and
  no Rust code reaches the proxy in this stage.
- **The ManageSieve lines,** in the script: `curl` does not speak it, `openssl s_client` speaks
  it only with STARTTLS, which two of the servers lack, and `sieve-connect` has no package on
  the Mac.

### Not adopted

`imaptest`, `caldav-server-tester`, `vdirsyncer`, `litmus`, `swaks`: each was run in the
research; none is needed to seed, check or record. Podman: the developer's machine and the
runner both have another engine, and the Compose file names none.

## 7. Changes to `ARCHITECTURE.md` and the umbrella

Rule 4: proposed here, and made in place with this document's approval.

**What the stage realises.** Of §17's row "Backends read real servers" it delivers the servers,
the recorded exchanges and the tier; the live tests of a client are added by each stage that
has one. Of §7's "provenance decides strictness" it delivers the deviations register, which
later parsers fill from the tolerances they return.

**`ARCHITECTURE.md`**

| Section | Change |
| --- | --- |
| §6, the row of `zganda-testkit` | Adds: the reader of recorded exchanges and of the deviations register, and the program that writes generated mail for a seed. Its effects add: writing that mail to files |
| §7 | The deviations register is named: `servers/deviations.toml` |

**The umbrella**

| Where | Change |
| --- | --- |
| Rule 17 | Tests are in two groups and a live tier. The slow group no longer lists real servers or the fault-injecting proxy. The live tier holds every test that needs either; it runs in full on the macOS host at a stage's end, and in CI on request and weekly. An agent implementing or reviewing a task starts the servers that task touches, on the macOS host, and runs their checks, but not the whole tier. On a pull request and on a merge CI runs `ci.yml` alone; the slow, fuzz, measure and live workflows run on request and weekly |
| Rule 12, and §3's row "Delivery" | "Every test, fast and slow" becomes "every test: fast, slow and live" |
| §3, the rows "Tests" and "Slow group on other platforms" | Brought in line with rule 17: the live tier; the slow group in CI on request and weekly |
| Rule 18 | A departure of the project's own from a standard is entered in `docs/REGISTER.md`, which is what `docs/STANDARDS.md` already says; the deviations register is the servers' |
| §6.3 | Rewritten as in Appendix A |
| §10, the row of `~/projects/jmap-client` and the sentence under the table | Its container set-up is taken as the model for stage 3, by the developer's decision, and adapted. Nothing of it becomes a dependency |
| §10, the row "Containers and virtual machines" | Adds: the test servers run in OrbStack's container engine on the Mac |

Stage 2's decision that a new workflow also runs on a pull request that changes its own file is
superseded. That document is a record and is left as it is; `docs/TESTING.md` is rewritten.

## 8. Standards

The stage implements one format in code of its own and follows it: WARC. It implements no
protocol. The protocols' standards are what the register cites, by number and section, from
`references/ref-standards/`.

| Standard | For |
| --- | --- |
| ISO 28500:2017, WARC 1.1, read as the text the IIPC publishes | The corpus: the recorder writes it, the reader reads the records the recorder writes |
| TOML 1.1, as the `toml` crate and Bun read it | The register and the server table |
| RFC 6838 | The tree an unregistered media type belongs to |
| RFC 2606 and 6761 | The reserved domains every account and address uses |
| RFC 8620, 8621, 9610 and the others under `rfc/jmap/` | JMAP, as the register cites it |
| RFC 9051, 3501, 7162, 8474 | IMAP, CONDSTORE and QRESYNC, OBJECTID |
| RFC 5321, 6409, 4954, 3207, 8314 | Submission, its authentication, and TLS for mail |
| RFC 5804, 5228 | ManageSieve and Sieve |
| RFC 4918, 4791, 6352, 6578, 6638, 6764, 3744 | WebDAV, CalDAV, CardDAV, collection sync, scheduling, discovery, access control |
| RFC 5545, 6350 | The seeded calendar objects and cards |
| RFC 9110, 9112, 7617, 4616 | HTTP, and the two ways the checks sign in |

RFC 6838, RFC 7809 and RFC 8607 are missing from `references/ref-standards/` and are added to
`references/standards.toml`, with any other the register comes to cite. Whether a copy of the
WARC text may be kept is settled by its licence, in the plan.

## 9. Interface

None. The stage draws nothing and adds no string a user reads.

## 10. Threats

None is added to a model stage 4 has yet to write. These facts are left for it:

- **Images come from public registries.** Each is pinned by digest, so what runs is what was
  judged; a moved pin arrives as a pull request. Our James image is built from two pinned
  images and runs no step in the published one.
- **The servers listen on the loopback address only,** and hold synthetic data alone.
- **No credential is tracked.** Passwords and the certificate authority's key are generated
  into `build/servers/`, which git ignores, and are worth nothing outside the test servers.
  Nothing outside the tests trusts that authority.
- **A recording is input from outside.** Credentials are replaced when it is written, and a
  fast test refuses a recording that holds one or an address outside a reserved domain.
- **Outgoing mail** is held by configuration and a check, not by network isolation (§5.2).
- **Stalwart fetches its web interface from GitHub at its first start.** The stage turns this
  off if a setting allows, and records it if none does.
- **The scripts drive the container engine,** which on most machines is equal to administrator
  rights. They name this project in every command.

## 11. Rule conflicts foreseen, for the developer

Each is brought with its evidence at the checkpoint (§17); none is granted by this document.

1. **A new workflow cannot be run before it is on `main`.** GitHub starts a workflow on request
   only when its file is on the default branch, and no workflow now runs on a pull request that
   changes it. So `live.yml`, and the new schedules, are checked before the merge only by the
   workflow linters. The evidence for the live tier is its run on the Mac; the first run of
   `live.yml` is requested after the merge, and a failure there is fixed by a second pull
   request. This departs from rule 5 for that one workflow.
2. **A server's pin moves without a live run.** Renovate's pull request merges on `ci.yml`,
   which starts no server. Until the next live run the recordings name an older release than
   the pin. This follows from the decisions on triggers and from the rule that nothing holds a
   pin back.
3. **`config:best-practices` changes how Renovate treats the whole repository:** configuration
   migration, pinned development dependencies, a check for abandoned packages, a release-age
   rule for npm, weekly lock-file maintenance, and digest pins for actions. Each is read and
   its effect here is written down before the change is committed; one that fights an existing
   rule is reported with the narrowest setting that removes it.
4. **Limits lifted in a server.** Stalwart's request, upload and sign-in limits and its ban are
   turned off for the test. These are settings of the server under test, not of our tools.
5. **The `suppressions`, `secrets` and format checks read new kinds of file:** recordings,
   server configuration, Stalwart's plan. If one refuses a file, the file and the narrowest
   exclusion are reported.
6. **A configuration file taken from a server's image** keeps its own header and licence. The
   stage writes overrides of its own where it can, and tracks an upstream file only where the
   server needs it whole.
7. **`docs/TESTING.md` gains a tier,** and the checks of §5.3 are a kind of test it lacks; rule
   5 asks that the developer see such an addition first, which is this document.
8. **A weekly fuzz run has no person to choose its target.** It runs every target for the
   default time.
9. **The fast tests of the corpus check rule 10,** with code of our own, against rule 2's
   closing sentence. The developer ruled that they are tests of the files the tests depend on,
   as the oracle replays are, and not enforcement scripts; rule 2 is left as it is.

## 12. Register

`docs/REGISTER.md` gains nothing: no gap in the toolkit, no shim file and no departure from the
KDE guidelines. The deviations register is a different file and is this stage's subject (§5.5,
§16).

## 13. Platforms

| Thing | macOS arm64 | Linux arm64 | Not yet in the gate |
| --- | --- | --- | --- |
| The servers | In OrbStack's container engine | On the CI runner, by `live.yml`. Not in `zganda-linux`, which has no engine | x64 Linux: the images of Stalwart, Cyrus, Dovecot, Mailpit, Radicale, Toxiproxy and the Java runtime publish amd64, and ours of James builds for the machine it is built on; Baikal's image was not checked, and none was run on x64. Windows: a Linux container engine is needed; settled at stage 62 |
| The live tier | Run at a stage's end | Weekly and on request, in CI | As above |
| Reaching a container by its own address | Works: OrbStack routes to it | Expected on a native engine's bridge; unshown until `live.yml` first runs | Unknown |
| A reset or refusal through a published port | Arrives as an ordinary close | Unshown | Unknown |
| The million-message account | Here only | Not built | Not built |
| `curl`, `openssl`, for the checks | The host's | The runner's | Windows ships `curl`; not tried |
| The recorder | Bun, at the pin in `mise.toml` | The same | Not tried |
| The fast tests of the corpus and the register | Run | Run | Plain Rust |

`toml` and `winnow` are plain Rust. `winnow` was judged in stage 1. `toml` states no platform;
it is already built on every platform the gate reaches, as a dependency of `trybuild`.

## 14. Evidence that closes the stage

The umbrella: from a clean machine, one recipe brings every server up and each answers a seeded
account over every protocol it is listed for. Shown on the Mac on the branch's last commit,
after removing this project's containers, volumes and images and `build/servers/`: `just
servers-up`, with its output, which names each server, its release and each protocol answered.

Each new check is first shown to fail:

| Mechanism | Planted | Seen |
| --- | --- | --- |
| The check of a protocol | One account's password changed on the server | `just live` fails, naming the server and the protocol |
| Up means seeded | A server started and left unseeded | The check fails, though the container is healthy |
| A server down | One server stopped | `just live` refuses, naming it |
| The comparison of recordings | One byte of a tracked response changed | `just live` fails, naming the file |
| A recording behind its pin | A recording's release set to another | `just live` fails, naming the file |
| A frozen recording | A frozen file changed, and `just exchanges-record` run | The file is left as it was |
| A seed run twice | `just servers-up` on a kept volume after a seed | The seed refuses the account; the count is unchanged |
| Credentials in a recording | A password written into a recording | The fast group fails, naming the file |
| The register and the corpus | An entry naming a missing file; a recording naming an unknown entry; an unknown field | The fast group fails on each |
| The reader | A declared length too long, one too short, one of 2^62; LF line ends | An error each time; no abort |
| The reader's fuzz target | A panic behind a comparison | Found on Linux; replayed in the fast group once promoted |
| Line ends in git | A fresh clone | A recording's CRLF is intact |
| The proxy | Each break point of §5.6 | What `curl` reported, and whether the server acted |
| Nothing leaves | The sink stopped | The submission check fails |
| The million | The load stopped early | The count check fails |
| The `mirror` check | `live.yml` without its recipe | `just mirror` fails |
| Other projects | The engine's lists of containers, volumes and images outside this project, before and after | Identical |

Also shown: `just ci` on the host and on `zganda-linux`; the whole slow group on the host and
its Linux part on `zganda-linux`; and Renovate's list of what it found in `servers/`, read from
its first run after the merge, as is `live.yml`'s first run (§11, item 1).

**Budgets measured and recorded,** each with its machine: `just servers-up` from nothing and
with the images present; a reset of each server; `just live`, resets included; the disk the images and volumes
take; the million-message load's time, settled size, peak size and memory; the fast group's
time before and after the stage.

## 15. Slow tests

| Slow, or live | What the fast group covers in its place |
| --- | --- |
| Live: the servers answer | Nothing. This is the stage's exception under rule 17: a server's answer cannot be had without the server |
| Live: recordings taken again | Every tracked recording parses and is tied to the register |
| Live: the proxy's break points | Nothing here. In later stages `turmoil` breaks the same exchanges in-process |
| Slow, on Linux: the fuzz run of the reader | The replay of every saved input and past crash |

## 16. Test servers

What each server is known to do differently, from the research. These become the register's
first entries, each with a recording taken in this stage; one that cannot be shown again is not
entered.

| Server | Seen |
| --- | --- |
| Stalwart | Answers a session request without credentials with 200 and an empty session. Its session addresses are always `https` and name its configured host. Adds a keyword to imported mail. Answers a sync token it never issued with the whole collection. Lists the collection itself in a first sync. Stores a version 3 vCard as version 4. Paths take the account's address, never its bare name |
| Cyrus | Serves the session at `/jmap`. Takes `receivedAt` from the `Date` header on import. Refuses a message with bare LF. A contact's identifier is `urn:uuid:…`, outside the identifier characters of RFC 8620. Lists no collation algorithms. Returns a version 4 vCard as version 3. Shows `LOGINDISABLED` after a successful sign-in. A deleted mailbox's name is not free at once. No TLS on IMAP as shipped |
| James | Ignores `calculateTotal`. Omits `oldState` from `EmailSubmission/set`. Omits `replyTo` and `bcc` from an identity. Reports a `HIGHESTMODSEQ` below a message's own after `APPEND`. Advertises QRESYNC without CONDSTORE. Refuses a plain sign-in on IMAP until STARTTLS. Breaks ManageSieve after STARTTLS |
| Dovecot | No OBJECTID. A submission `SIZE` with no number |
| Radicale | The principal is also both home collections, and a new account has no collection. No scheduling and no access control. A delete answers 200 with a body. Adds a time zone definition to an object sent without one |
| Baikal | To be tried on 0.13.0, since neither was seen on it: an error body names the library's version (seen on 0.10.1, from another image); two objects with one UID are both stored (from python-caldav's notes on Baikal, not run in the research) |
| All three JMAP servers | An implicit `Email/set` answer comes only with `onSuccess…` arguments, the one deviation of `~/projects/jmap-client`'s six that still shows |

The reports hold the rest, with the evidence for each:
[`jmap-servers.md`](../research/stage-03/jmap-servers.md) §5,
[`dav-servers.md`](../research/stage-03/dav-servers.md) §5 and
[`imap-smtp-sieve-servers.md`](../research/stage-03/imap-smtp-sieve-servers.md) §5.

## 17. What the stage needs from the developer

- **Approval of this document,** and of the changes in §7.
- **One checkpoint,** when every server is up and seeded: the conflicts of §11 with their
  evidence, what `config:best-practices` changes, the two open cells of §5.1, how Baikal's
  accounts are made, and the measured budgets.
- **Approval of `docs/TESTING.md`** at the end.
- **After the merge:** one requested run of `live.yml`.

## 18. Left to the PLAN

The port range and each port; the Compose project's name; each server's configuration files and
Stalwart's plan; the fields of the server table, of the register and of a seed's JSON file; the
form of an entry's identifier; how an exchange is defined as data, and how its volatile values
are named; the media types of the line protocols' records; the list of first exchanges; the
framing of the Rust program's output and its name; how the certificates are made and mounted;
the reserved domain the outside address uses; the weekly times of the schedules; how each
planted failure of §14 is made and removed; the order of work.

## Appendix A. The umbrella's §6.3, rewritten

> #### 6.3 Test servers
>
> - **For:** real servers to test against, and a corpus of what they actually send.
> - **Delivers:**
>   - six servers in containers at pinned releases that Renovate moves: Stalwart, Cyrus, Apache
>     James, Dovecot, Radicale and Baikal, with a sink that holds every message they send;
>   - the same seeded accounts on each: generated mail, a calendar, an address book and a Sieve
>     script, written through the protocols;
>   - recipes to start, stop, reset and inspect each, and a file per server that tells a test
>     its addresses and credentials;
>   - a corpus of recorded exchanges in WARC, one to a file, naming the server and release each
>     came from, taken again and compared by the live tier, with a reader for tests;
>   - the deviations register, as data, tied to the corpus in both directions by a fast test;
>   - a fault-injecting proxy, shown to break an exchange before, during and after each
>     direction of it;
>   - an account of a million messages on Stalwart, seeded from stage 2's generator, on the
>     macOS host;
>   - the live tier: its recipe, and a workflow that runs it on request and weekly.
> - **Assesses:** which servers stand beside Stalwart for each protocol; existing
>   fault-injecting proxies; formats for a recorded exchange.
> - **Stops at:** no client code, and no Rust that reaches a server. The servers are exercised
>   with plain protocol tools.
> - **Closes when:** from a clean machine, one recipe brings every server up and each answers a
>   seeded account over every protocol it is listed for.
