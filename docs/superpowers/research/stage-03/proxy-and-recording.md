# Stage 3 research: the fault-injecting proxy, the recording of exchanges, the deviations register

Written 2026-12-09 on a Mac17,7 (Apple M5 Max), macOS 26.7.3, with OrbStack's Docker engine
(Docker 29.8 as the brief states; the version string was not read again). Host `curl` is 8.23.0
(the trace's `User-Agent`). Claims are marked **verified** (a URL read, a file read, a command run
today) or **recalled** (memory, unchecked). Scratch directory:
`/private/tmp/claude-501/s/037488178697/scratchpad/stage3/proxy/`. Compose project prefix `zg3d`,
host ports 21300 to 21331, all bound to `127.0.0.1`.

## 1. What I would propose

**The proxy: Toxiproxy 2.13.0, with the test servers' plain-text ports behind it, driven by the
test through its HTTP API.** Of every candidate it is the only one that places a break at an exact
byte of either direction of a raw TCP connection, so it serves HTTP, EventSource, IMAP and SMTP
alike. The break is chosen by the test, never drawn at random: `limit_data` with `bytes = N` on
the `upstream` (client to server) or `downstream` (server to client) stream cuts after exactly N
bytes of that stream, in the middle of a chunk if need be (**verified**, source and trials).

The break points of the umbrella map as follows (all **verified** unless marked):

| Point | Toxic and stream |
| --- | --- |
| Before the connection is accepted | `enabled: false` on the proxy (a client inside the Docker network gets "connection refused") |
| Accepted, before any request byte | `reset_peer` (RST) or `limit_data` with `bytes: 0` (FIN) or `timeout` with `timeout: 0` (stall), on `upstream`; each fires when the first client byte arrives, not at accept |
| Part-way through the request | `limit_data`, `upstream`, `bytes` below the request length |
| Whole request delivered, no response byte | `limit_data`, `downstream`, `bytes: 0` (or `reset_peer`, or `timeout: 0`). The server has processed the request |
| Part-way through the response | `limit_data`, `downstream`, `bytes` below the response length |
| Whole response, before the close | `limit_data`, `downstream`, `bytes` = response length, then `slow_close` placed after it; or just the cut, which closes at once |
| Delay | `latency` on either stream (per chunk, not per exchange) |
| Stall without closing, anywhere | `limit_data` at N then `slow_close` with a long `delay`, added in that order |
| Reset instead of close | `reset_peer` (SO_LINGER 0, RST) |

Two rules make it deterministic:

1. **Toxics are added before the first connection of the test, on a proxy made for the test, and
   the proxy is deleted at the end.** Adding toxics to a proxy that still holds a live link
   crashed the 2.13.0 daemon in one sequence I tried (section 4, T18).
2. **The test connects to the proxy container's own address, not to its published port.** On the
   Mac, OrbStack's published ports turn a reset and a refusal into "accepted, then closed"; the
   container address keeps them (T8, T9).

The test learns every offset from material it already has: the request is built by the test, and
the response length is that of the recorded exchange in the corpus (part two). So the enumeration
"break at every point the sender lists" is a loop over `0..=request_len` and `0..=response_len`.

**TLS.** Toxiproxy only carries bytes and has no TLS (**verified**: the README does not mention
it). Byte offsets inside a TLS stream are not stable (T14, T15). So the fault tests meet the
servers on their plain-text listeners: Stalwart's HTTP on 8080, SMTP on 25, and IMAP on 143 up to
STARTTLS. Everything after STARTTLS is TLS and cannot be cut at a protocol point. Section 3.3
gives the other choices and their cost.

**mitmproxy is the runner-up, and I would not adopt it for this.** It cuts exactly at the HTTP
message boundaries (whole request read, whole response read) and terminates TLS, but it cannot
cut inside a message, cannot see STARTTLS, and "kill" does nothing to a flow in transit (T20,
T21).

**How a programmer meets it** (a sketch, not a decision):

```text
just servers-up                 # the stage's recipe; includes one toxiproxy container per run
just proxy-up                   # or part of the above: toxiproxy 2.13.0 pinned by digest
cargo nextest run -p zganda-jmap --features live  -E 'test(faults::)'
```

```rust
// in a live test (names are illustrative)
let proxy = Proxy::create("send-once", upstream_addr)?;        // POST /proxies, listen port 0
proxy.add_toxic(Stream::Downstream, LimitData { bytes: 0 })?;   // before any connection
let outcome = client.send(&message).await;                      // sees a closed connection
assert_eq!(server.count_sent("send-once")?, 1);                 // asked directly, not via proxy
proxy.delete()?;                                                // closes every link
```

Rust client: **no maintained crate.** `toxiproxy_rust` 0.1.6 on crates.io is from 2021 (blocking
`reqwest` 0.11); its GitHub head says 0.1.9 and was last pushed 2025-09-23 but is not published.
`noxious-client` 1.0.4 is from 2021. The API is 14 JSON endpoints; a test needs six
(`POST /proxies`, `DELETE /proxies/{name}`, `POST /proxies/{name}/toxics`, `POST
/proxies/{name}` for `enabled`, `GET /version`, `POST /reset`). A thin wrapper over whatever HTTP
client the project adopts is the smallest thing, and rule 3 allows it because every published
client is stale (section 3.1).

**`turmoil` is a different tool and the two do not overlap** (section 3.5).

**The corpus and register (parts two and three), in one paragraph.** Recordings are made with
plain tools (`curl --trace`, `wget --warc-file`, `openssl s_client`) and kept one exchange to a
file. I recommend WARC (ISO 28500) uncompressed as the container for both HTTP and line protocols,
with a post-capture normalisation step that makes a second recording byte-equal (T24, T25); the
runner-up is a pair of raw files per HTTP exchange in the style of the repository's `.snap.eml`
files. The register is one Markdown file, an entry per deviation, each entry naming a corpus file,
and each corpus file's header naming the entry; a fast test in `zganda-testkit`'s style checks
that the two sides exist.

## 2. The field

### 2.1 Proxies and fault injectors

Versions and dates are from the GitHub API today (**verified**) unless marked.

| Candidate | Latest release | Maintenance | Licence | Image and platforms | How a test drives it | Break placement | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Toxiproxy** (Shopify) | v2.13.0, 2026-10-14; 2.12.0 was 2025-03-18, so 2 releases in 12 months | Active: pushes on 2026-11-24 and 2026-10-14 | MIT | `ghcr.io/shopify/toxiproxy:2.13.0`: amd64, arm64, arm/v6 (`docker manifest inspect`) | HTTP API on 8474 (JSON); `toxiproxy-cli`; clients: Go (in the repo), Ruby, Python, Java, Node, .NET, PHP, Haskell, Rust, Elixir (README) | Byte-exact per stream and direction; stall, reset, delay, slice, bandwidth | **Best.** Faults: crash on a toxic added to a live link (T18); no TLS; no knowledge of protocol points |
| noxious (Rust port of Toxiproxy) | v1.0.4, 2021-04-02 | Last push 2023-08-30; 14 open issues | MIT OR Apache-2.0 on crates.io; GitHub shows NOASSERTION | Docker Hub image said to cover AMD64 and ARM (README, **not checked**) | Same REST API as Toxiproxy; `noxious-client` crate | Same toxics, compatible API | **Reject**: stale and a re-implementation of what the original does today |
| mitmproxy / `mitmdump` with an addon | v12.3.1, 2026-10-25 | Active: push 2026-12-08; 47k stars | MIT | `mitmproxy/mitmproxy:12.3.1`: amd64, arm64; 376 MB | A Python addon (`request`, `response`, `tcp_message` hooks) reading a control file; no Rust client; Rust enters only as `mitmproxy_rs` (internal) | HTTP: at whole-message hooks. TCP: per message, not per byte. `flow.kill()` does not close a flow in transit | **Runner-up** for HTTP-level breaks and TLS interception; cannot do STARTTLS |
| Envoy fault filter | v1.40.2, 2026-10-27 | Active | Apache-2.0 | `envoyproxy/envoy:v1.40.2`: amd64, arm64 | YAML config, runtime keys, or request headers (`x-envoy-fault-*`) | HTTP only: abort with a status code, delay, response rate limit. No byte position, no TCP or IMAP fault | **Reject** for this: an abort is an HTTP response, not a broken connection |
| `tc netem` | part of the Linux kernel (**recalled**) | n/a | GPL (**recalled**) | needs `NET_ADMIN` in a Linux network namespace; not available on the macOS host | shell commands | Probabilistic delay, loss, reorder, corrupt, rate; no byte position | **Reject**: not deterministic by byte, Linux only, and privileged |
| Pumba (netem and iptables over containers) | 1.6.0, 2026-11-05 | Active: push 2026-12-07 | Apache-2.0 | `ghcr.io/alexei-led/pumba:1.6.0`: arm64, amd64; needs the container runtime socket and Linux primitives (README) | CLI against a container name | netem delay, loss, duplicate, corrupt, rate; kill, pause containers | **Reject** for breaks; useful only for whole-server kill or pause, which `docker kill` and `docker pause` already do |
| Comcast (over `tc`/`ipfw`) | v1.0.1, 2015-11-27 | Last push 2025-03-20 | Apache-2.0 | none (host tool) | CLI | Network-wide shaping | **Reject**: unmaintained, host-wide |
| HAProxy, nginx `stream`, `stunnel` | not looked up | n/a | n/a | n/a | n/a | They can end TLS; none counts bytes per stream and breaks at N (**recalled**) | Candidates only as a TLS front in front of Toxiproxy (section 3.3), **not tried** |
| WireMock / mountebank faults | not looked up | n/a | n/a | n/a | n/a | They are mock servers with canned faults (connection reset, empty response, garbage then close) (**recalled**), not proxies of a real server | **Reject**: they replace the server under test |
| `turmoil` 0.7.2 (tokio-rs) | 2026-04-24 | Active: push 2026-12-07 | MIT | a library, not a process | Rust API in the test | Simulated hosts and sockets in one process (README: latency, drops, partitions, crashes) | **Different job** (section 3.5) |
| Pingora 0.9.1 (crate) | 2026-11-03 | Active | Apache-2.0 (**recalled**) | a framework for writing a proxy | Rust | Would be the base of a proxy of our own | **Not needed**: the case against writing one is section 3.6 |

### 2.2 Rust client crates for Toxiproxy (**verified**, crates.io API)

| Crate | Version, date | Downloads (recent) | Note |
| --- | --- | --- | --- |
| `toxiproxy_rust` | 0.1.6, 2021-03-20 (repository head: 0.1.9, pushed 2025-09-23, unpublished) | 554k (73k) | MIT; blocking `reqwest` 0.11, `serde_json`, `lazy_static` |
| `noxious-client` | 1.0.4, 2021-04-02 | 138k (40k) | async; same age |
| `testcontainers-modules` 0.15.0 (2026-02-21) | | 36.5M (15.7M) | the module list in `src/` has no `toxiproxy` entry (listing searched, **verified**) |

### 2.3 Capture and format candidates

Listed in part two, section 7 and 8.

## 3. Reasoning per decision

### 3.1 Why Toxiproxy, and why a thin client of our own

- It is the only candidate whose single mechanism (a per-stream, per-direction toxic chain on a TCP
  pipe) covers every protocol of the project. The break tables of section 4 show each of the
  umbrella's points on JMAP, EventSource and IMAP, and a send on SMTP.
- It is deterministic if used the way section 1 says. `toxicity` below 1.0 and `jitter` are
  random and are not used.
- Strongest alternative: **mitmproxy with a script.** It is maintained, speaks HTTP/1, HTTP/2 and
  WebSocket, ends TLS, can also record, and gives clean "whole request read, nothing sent to the
  server" and "server answered, client gets nothing" breaks (T19). It loses on four counts: no cut
  inside a message (T20: after `resp-part:100` the client got 100 bytes and then waited until its
  own timeout), `kill()` does not close a flow in transit (the source says "we cannot kill flows
  in transit" and links issue 4711; **verified**, the file read in the image), no STARTTLS (the
  docs say so; **verified**), and it is Python in a Rust project. Where HTTP-level breaks on
  decrypted traffic are wanted, it is a fit; the project should not need it for stage 3.
- The client: rule 3 asks for the established tool first. The established Rust client is stale
  (2021). A new crate dependency is the developer's to approve. The wrapper is six calls of JSON.
  Alternatives: use `toxiproxy_rust` from git (head 0.1.9; not on crates.io, and `deny.toml`
  likely refuses a git source: **not checked**), or the Go client (not Rust).

### 3.2 Breaks are placed in the proxy's own terms, so the tests need the byte offsets

`limit_data` counts the bytes that crossed that stream of that link, from byte 0 of the
connection (state is per link; **verified** in `toxics/limit_data.go`). So:

- A keep-alive connection that carries two requests needs the offset of the second to include the
  first. The test, which knows both, computes it.
- Cutting at exactly the request length (T4, T5) closes the whole link at once; Stalwart then did
  not process the request in 3 of 3 tries, though it had every byte. "Request delivered, response
  lost" is therefore a **downstream** cut at `bytes: 0`, which fired after the server had acted
  (T6, T7). This matters for the "never sent twice" enumeration: the two cases are different
  breaks and the test must choose the right one for what it wants to show.
- `limit_data` and `reset_peer` act when the first chunk arrives, not at accept. So the point
  "after the connection, before any byte" is observed as "when the first byte would have passed".
  A server that speaks first (IMAP, SMTP greeting) is cut with `downstream` toxics; a server that
  waits (HTTP) with `upstream` ones.
- **Order of toxics in a stream matters** (T11): `slow_close` added after `limit_data` delays the
  close; added before it, the close is immediate.
- A cut inside the response headers made `curl` report success (T5b, S1): exit 0, HTTP 200, no
  body, for a response cut at 60 of 125 header bytes. That is curl's leniency. A zganda client
  that accepts a truncated header block is a defect, and this cut is a test of it.

### 3.3 TLS: what each candidate can do, and what the choices cost

When the client speaks TLS through a byte-carrying proxy, the proxy sees records, not requests.
Toxiproxy still breaks TLS connections by byte count (T14), but:

- The byte count at which a given application point falls is not constant between connections:
  five TLS sessions to Stalwart's HTTPS listener moved 6333, 6332, 6332, 6332 and 6332 bytes in
  the logged direction, one byte apart (T14). The cause is probably the length of the DER
  signature in the handshake (**recalled**, not shown). Application records have constant
  overhead in TLS 1.3, so offsets after the handshake are stable relative to its end; the end of
  the handshake is the unstable part. I did not measure the client direction.
- A TLS client reports every cut as "unexpected eof" (curl exit 56, OpenSSL error 0A000126), so
  the cut's place is invisible to the client except by timing and by what the server did.

The choices:

| Choice | What it costs in fidelity | What it gives |
| --- | --- | --- |
| **A. Break by byte count in the TLS stream** | The break points are not protocol points; the test asks "does the client survive a cut anywhere" and cannot say which step was cut. Offsets move by a byte or more between sessions | Real TLS end to end; no test CA; works for STARTTLS too |
| **B. End TLS at a front, test CA, Toxiproxy in plain text behind it** (client, TLS front such as HAProxy, nginx `stream` or `stunnel`, Toxiproxy, server's plain port) | The client's TLS runs against the front, not against the server, so server-specific TLS behaviour (ciphers, ALPN, certificates) is not exercised in the fault tests; one more container and hop; the test CA must be trusted by the client | Breaks at exact plain-text offsets; the client's own TLS handling (close_notify, truncation) still runs on the front hop. **Not tried** |
| **C. Run the test servers in plain text behind the proxy and the client speaks plain text** | Nothing of TLS is tested in these tests; Stalwart refuses `LOGIN` on a clear-text IMAP port until STARTTLS ("LOGINDISABLED", T10), so an authenticated IMAP session cannot be plain unless the server is configured to allow it (**not tried**) | Simplest and exact; fine for the HTTP protocols and SMTP on port 25 |
| **D. mitmproxy as the TLS-ending proxy** (`reverse:https://`) | Needs a test CA; cuts at message boundaries only; its re-serialisation of HTTP can change bytes | Exact "whole request" and "whole response" points on TLS; no STARTTLS |

My recommendation to weigh: **C for HTTP (JMAP, EventSource, CalDAV, CardDAV: Stalwart's 8080)
and for the pre-STARTTLS part of IMAP and SMTP; A for the TLS part**, with B as a later option if
a stage needs exact points after the handshake. The TLS-specific behaviour is tested once per
protocol, without the proxy, against the TLS listeners.

### 3.4 Where the client runs, and which address it uses

On the Mac, curl to the published port `127.0.0.1:21320` saw "Empty reply from server" (FIN) for a
disabled proxy and for `reset_peer`, while curl to the proxy container's address saw "Failed to
connect" (refused) and "Connection reset by peer" (T8, T9). The two reach the same proxy. So
published ports hide two of the break kinds. OrbStack lets the Mac reach container addresses
directly (**verified**: `192.168.158.3:21320` answered from the host). The address changes on
each container start, so the recipe must read it (`docker inspect`) and write it where the tests
look, as the server recipes write where each server is.

On Linux CI (the live tier runs there on request and weekly) the runner is a Linux host where
bridge-network container addresses are reachable (**recalled**, not tried). The same
container-address rule applies. From `zganda-linux` (the OrbStack VM) I did not try to reach the
containers.

### 3.5 Relation to `turmoil`

`docs/TESTING.md` names `turmoil` for the fast group: "It survives a network that drops, delays
and partitions", and rule 10 says a protocol crate's connection code runs on `turmoil`'s network
in tests. `turmoil` 0.7.2 now includes `turmoil-net`, a "deterministic simulated socket stack,
drop-in replacement for `tokio::net`" (README, **verified**). It runs the client's code and an
in-process fake peer on simulated sockets, in one thread, under a seed. It has no real server,
no real TCP, and does not talk to Stalwart.

| | `turmoil` | Toxiproxy |
| --- | --- | --- |
| For | Does the client's state machine (outbox, retry, resync) hold under every order of drops, delays and partitions, with a fake peer we write | Does the client survive, against the real server, a break at each point of a real exchange, and does the server do what we think (once, not twice) |
| Group | fast | live tier |
| Server | a fake that we write | the real container |
| Break choice | seeded or manual, in simulated time | exact byte, by the test |
| Finds | logic faults in our retry and ordering code | wire facts: what the server did with a cut request |

Nothing is built twice: the live enumeration tells the project what real servers do at each
point (and the recordings feed the fake peers' scripts), and `turmoil` explores the client's
logic under many more schedules than the live tier could. The fake peer for `turmoil` can replay
a corpus recording, which is the reason to keep the corpus exact (part two).

### 3.6 If no existing tool placed the breaks exactly: it does, with three gaps

Toxiproxy places every break of the umbrella at an exact byte. Gaps, and the smallest thing to
close each (all would be ours only if the developer wanted them; none needs writing a proxy):

1. **No named protocol points.** The test computes offsets from known lengths. That is a loop,
   not a tool. Nothing to write.
2. **A stall part-way needs two toxics in order**, and a long `slow_close` that is cut by deleting
   the proxy. A test helper of ten lines names it. Nothing to write beyond the wrapper.
3. **Adding a toxic to a live link crashed the daemon once** (T18). The rule "toxics before
   connections, one proxy per test" avoids it. If the project meets it elsewhere, the pin moves;
   Renovate moves pins.

A proxy of our own would only be warranted for "break after the n-th TLS record" or "break at a
protocol point named by a parser", neither of which stage 3 needs.

## 4. What the trials said

All trials ran against **Stalwart v1.2.4** (`stalwartlabs/stalwart:v1.2.4@sha256:df7bab39...`,
already pulled by another researcher; I did not pull it), container `zg3d-stalwart`, with
Toxiproxy 2.13.0 (`ghcr.io/shopify/toxiproxy:2.13.0`, pulled in 11.6 s wall time), mitmproxy
12.3.1 (pulled in 15.5 s, 376 MB) and `curlimages/curl:8.12.1` for clients inside the Docker
network. Network `zg3d_net`. Accounts and the domain came from the Stalwart plan used by the JMAP
researcher (`alice`, `bob` at `example.com`), applied with `ghcr.io/stalwartlabs/cli:latest`.

**Set-up facts** (all **verified**):

- A new Stalwart v1 starts in "bootstrap mode" and prints a one-time admin password; with
  `STALWART_RECOVERY_MODE=1` and `STALWART_RECOVERY_ADMIN=admin:...` it serves only management on
  8080. Readiness in recovery mode: 14 s wall time. Normal start: 8 to 10 s to `/healthz/live`.
- The plan's first object fails in bootstrap mode ("Only the 'Bootstrap' object type can be
  accessed"). One `update` of `Bootstrap` (`defaultDomain`, `defaultHostname`,
  `requestTlsCertificate: false`, `generateDkimKeys: false`), then a restart without recovery mode,
  then the plan applied: domain, `SystemSettings`, three accounts.
- Default listeners: HTTP 8080, HTTPS 443, ManageSieve 4190, POP3S 995, IMAPS 993, SMTPS 465, SMTP
  25. **No plain IMAP on 143.** I created one (`NetworkListener`, `protocol: imap`,
  `implicitTls: false`) and restarted: it greets with `LOGINDISABLED STARTTLS` (T10).
- `apiUrl` in the JMAP session is `https://mail.example.com/jmap/` although the session was
  fetched from `http://127.0.0.1:21300`. A client that follows the session's URLs leaves the
  proxy. The test client must rewrite them, or `mail.example.com` must resolve to the proxy.
- Stalwart's default inbound SMTP throttles ("Sender address to recipient throttle" and "Sender IP
  throttle", both enabled) answered `452` on `RCPT` after about fifteen sends from one test
  address in a few minutes. Disabling both through the CLI and restarting cleared it; disabling
  alone did not. (The earlier project also disabled them.)

### Break trials, JMAP over HTTP/1.1 (plain text, port 8080 behind proxy `jmap`)

Request: `POST /jmap/` with `Mailbox/get`, 201 header bytes plus 123 body bytes = 324 bytes
(`curl --trace`). Response: 125 header bytes plus 2145 body bytes = 2270 bytes. The client was
`curl` on the Mac (published port, `H`) or in a container on `zg3d_net` (`N`).

| # | Break (toxic, stream) | Client | What curl saw |
| --- | --- | --- | --- |
| T1 | proxy `enabled: false` | H | exit 52, Empty reply (accepted, closed) |
| T1 | same | N | exit 7, could not connect (refused) |
| T2 | `limit_data` 0, upstream | N | exit 52, empty reply |
| T3 | `reset_peer` 0, upstream | N | exit 56, Connection reset by peer |
| T3 | same | H | exit 52, empty reply (RST hidden by the port forward) |
| T3 | `timeout` 0, upstream | H | exit 28 after 5.0 s, 0 bytes: stalled, not closed |
| T4 | `limit_data` 100, 250, 323, 324, upstream | H | exit 52 each: closed, no response |
| T5 | `reset_peer` 0, downstream | N | exit 56 reset |
| T6 | `limit_data` 0, downstream | N | exit 52 empty reply |
| T6 | `timeout` 0, downstream | N | exit 28 after 5.0 s, 0 bytes |
| T5b | `limit_data` 60, downstream (inside headers) | N | **exit 0, HTTP 200, 0 bytes** |
| T5c | `limit_data` 1000, downstream | N | exit 18, 875 body bytes, "1270 bytes missing" |
| T5c | `limit_data` 2269 | N | exit 18, "1 bytes missing" |
| T5d | `limit_data` 2270 (whole response) | N | exit 0, 2145 bytes |
| T11 | `limit_data` 1000 then `slow_close` 60000, downstream | N | exit 28 after 4 s with 875 of 4161 bytes: **stalled mid-response** |
| T11 | `limit_data` 1000 then `slow_close` 2000 | N | exit 18 after 2.0 s, 875 bytes: delayed close |
| T11 | `slow_close` 2000 then `limit_data` 1000 (reverse order) | N | exit 18 after 0.001 s: **no delay** |
| T12 | `latency` 1500, downstream; same, upstream | N | exit 0 in 1.50 s; exit 0 in 1.51 s |
| T12 | `bandwidth` 1 KB/s | N | 2775 of 4161 bytes in 3 s: not exact |
| T12 | `slicer` 50 bytes, 20 ms | N | exit 0 in 2.76 s |

(The response grew to 4161 bytes after the trials created mailboxes.)

**Was the request processed?** `Mailbox/set` creating a mailbox with a fixed-length name, then
`Mailbox/get` straight on Stalwart (not through the proxy):

| # | Break | Mailbox created? |
| --- | --- | --- |
| T4 | upstream cut at 357 of 358 request bytes | **no** |
| T4 | upstream cut at 358 (whole request), three tries | **no, 3 of 3** |
| T6 | downstream `limit_data` 0 | **yes** (client saw an empty reply) |
| T5 | downstream cut at 60 and at 2000 | yes (client saw a partial or complete reply) |

So an upstream cut after the last byte is **not** "request delivered" as far as Stalwart
behaves; a downstream cut at 0 is. `mitmproxy` agreed with the second (T19).

### T8 to T9: published port against container address

On the Mac: `curl http://192.168.158.3:21320/...` (container address) with `reset_peer`: exit 56
"Connection reset by peer"; with the proxy disabled: exit 7 "Could not connect". The same through
`127.0.0.1:21320`: exit 52 "Empty reply" in both cases.

### T10 to T13: IMAP, `curl --ssl-reqd imap://` with STARTTLS (plain-text part through proxy `imap`)

The dialog, from `curl --trace-ascii` (**verified**): server greeting 137 bytes; client `A001
CAPABILITY` 17; server 96 + 30; client `A002 STARTTLS` 15; server `A002 OK Begin TLS negotiation now`
35; then TLS (client hello 1549 bytes). Plain text from the server before TLS: 298 bytes; from the
client: 32.

| # | Break | curl |
| --- | --- | --- |
| baseline | none | exit 0 (`LIST` printed) |
| I1 | `limit_data` 0, downstream (before the greeting) | exit 56, "response reading failed" |
| I2 | `limit_data` 100, downstream (mid-greeting) | exit 56 |
| I3 | `limit_data` 10, upstream (mid-`CAPABILITY`) | exit 56 |
| I4 | `limit_data` 298, downstream (after STARTTLS OK) | exit 35, "TLS connect error ... unexpected eof" |
| I4b | `limit_data` 297 (one byte short of the OK) | exit 56 |
| I5 | `limit_data` 32, upstream (STARTTLS sent) | exit 56 (the OK never arrived) |
| I5b | `limit_data` 800, upstream (mid-ClientHello) | exit 35, unexpected eof |
| I6 | `timeout` 0, upstream | exit 28 after 4 s |
| I7 | `reset_peer` 0, downstream | exit 56, Connection reset by peer |
| I8 | `limit_data` 137 then `slow_close` 60000, downstream | exit 28 after 4 s, 0 bytes (stalled right after the greeting arrived at the proxy; curl had not seen it) |

Eleven break points on IMAP, three kinds (cut, stall, reset). STARTTLS passed through `mitmdump`
in `tcp` mode untouched, but `flow.kill()` from `tcp_message` at message 2 did nothing (T21).

### T14: TLS through the proxy (HTTPS listener 443, `curl -k`)

| Test | Result |
| --- | --- |
| Five requests, no toxic; the proxy's log line "Source terminated ... bytes" | 6333, 6332, 6332, 6332, 6332 bytes |
| `limit_data` downstream at 3000 and 6000 | exit 56, "unexpected eof while reading" |
| at 6400, 6600, 7000, 99999 | exit 0, 4161 bytes |
| ALPN: `curl --http2` | "server did not agree on a protocol": Stalwart's HTTPS offered HTTP/1.1 only |

So HTTP/2 is not offered by Stalwart v1.2.4 on 443 in this configuration (**verified** by the
ALPN line), and the HTTP/2 question has no server to ask for now. mitmproxy's own documentation
says it translates between HTTP/1 and HTTP/2, and supports no h2c (**verified**).

### T15: SMTP send through the proxy, then count the delivered message

`curl --ssl-reqd --mail-from alice --mail-rcpt bob -T msg smtp://.../example.com`, proxy `smtp`
to port 25, 2747 bytes in the logged direction. A message per try, a unique `Message-ID`; delivery
asked of Stalwart's JMAP directly (`Email/query` by subject):

| Downstream cut | curl | Delivered to bob |
| --- | --- | --- |
| 2600 | exit 56 unexpected eof | 0 |
| 2680 | exit 28 server response timeout | 0 |
| 2700, 2720, 2740 | exit 56 unexpected eof | **1** |
| 2760, 2780, 2800, 99999 | exit 0 | 1 |

So a window of about 60 bytes of the TLS stream exists in which the **client reports failure and
the message is delivered**. It is exactly the case the "never sent twice" enumeration looks for,
and with TLS in the way it is found by scanning, not by naming the point. (Without the restart of
Stalwart, the throttle answered 452 and showed nothing: see the set-up facts. A duplicate
`Message-ID` also gave no new message, so each try needs its own.)

### T16: EventSource (`/jmap/eventsource/?types=*&closeafter=no&ping=0`)

The response head is 142 bytes; one `state` event follows (78 bytes of text, 84 on the wire with
chunk framing), produced by creating a mailbox 1 s after the connection opened. Downstream cuts:

| Cut | curl |
| --- | --- |
| none | event received, stream stays open (exit 28 at the client's own timeout) |
| 100 (mid-head) | **exit 0, 0 bytes** (curl takes a cut head as complete) |
| 142 (head whole, no event) | exit 18, "transfer closed with outstanding read data remaining" |
| 180 (mid-event) | exit 18, 34 bytes of the event |
| 226 (event whole) | exit 18, 78 bytes: stream closed without its terminating chunk |
| 226 then `slow_close` 60000 | exit 28 after 4 s with 78 bytes: stalled after the event |
| `reset_peer` 0 | exit 56 |

### T17: proxy overhead

Not measured. Toxiproxy's FAQ claims under 100 microseconds with no toxic (README; not measured).

### T18: crash of Toxiproxy 2.13.0

Sequence (repeatable): add `limit_data` and `slow_close` (60 s) on `downstream`; one request
stalls (its link stays open for 60 s); `POST /reset`; add one `slow_close` toxic. The container
exited with status 2: `panic: runtime error: index out of range [2] with length 2` in
`ToxicLink.AddToxic` (`link.go:198`). Created proxies are lost on exit; a restart plus `POST
/populate` restores them. Deleting and recreating the proxy instead of `/reset` while a stalled
link was live did not crash (twice). I found no upstream report by a search of the issues; I do
not file one.

### T19 to T21: mitmproxy

`mitmdump --mode reverse:http://zg3d-stalwart:8080 --listen-port 21330 --set connection_strategy=eager -s
brk.py`, an addon reading its break from a mounted file each time (`req`, `resp`,
`resp-part:N`, `tcp:N`). Against `Mailbox/set`:

| Spec | curl | Created? |
| --- | --- | --- |
| none | 200, 503 bytes | yes |
| `req` (kill in the `request` hook) | exit 52 empty reply | **no** |
| `resp` (kill in the `response` hook) | exit 52 empty reply | **yes** |
| `resp-part:100`, `resp-part:200` (cut a streamed response, then `kill()`) | exit 28 after the client's 4 s: 100 and 200 bytes, then **no close** | yes |

T21: with `mitmdump --mode reverse:tcp://zg3d-stalwart:143` the `tcp_message` hook saw every
message of the IMAP exchange, STARTTLS and TLS included, as opaque messages (137, 17, 126, 15, 35,
then 1554, 1841, ... bytes), and the client's `LIST` worked, so STARTTLS passes. `flow.kill()` at
message 2 did not stop it (exit 0 at `tcp:1`, `tcp:2`, `tcp:5`, `tcp:6`). The logs of the container
appear only if it has a pseudo-terminal (`docker run -t`); without it `docker logs` was empty.

### T24 and T25: recording with `wget --warc-file`, and making two recordings equal

T24: `wget -q --warc-file=run1 --no-warc-compression --warc-header="server: Stalwart"
--warc-header="release: 1.2.4" --user=... --password=... --auth-no-challenge
--header='Content-Type: application/json' --post-file=small.json -O /dev/null
http://127.0.0.1:21300/jmap/`. Result: a 4162-byte file of five records: `warcinfo`, `request`
(375 bytes of HTTP as sent, `Authorization: Basic ...` included), `response`, and two `resource`
records, one of them holding the full command line, `"--password=alice-pass-1"` in clear. Block
and payload digests, a fresh `WARC-Record-ID` and a `WARC-Date` came with each record.

T25: the same command twice, two seconds apart, then a Python script (`norm.py`, `python3 -I`, in
the scratch directory) that sets fixed ids and dates, drops digests, `WARC-IP-Address`,
`WARC-Concurrent-To` and the `resource` records, replaces the `Authorization`, `Date` and
`User-Agent` values, and recomputes `Content-Length`. Before dropping `Concurrent-To` and the
argument record the two outputs differed in four places; after, `cmp` said they were identical,
and `grep -c alice-pass` on the output was 0 once the argument record was dropped (it was 1 while
the record stayed).

### Cleanup

My containers, volumes and network (`zg3d-*`) were removed; my three images (Toxiproxy, mitmproxy,
`curlimages/curl`) were removed with `docker rmi` and no `-f`. The Stalwart and CLI images were
pulled by others and left. `docker images` before and after differ only by other researchers'
images.

## 5. What the servers do differently from their standards, as far as I saw

All against Stalwart v1.2.4. Each is a candidate first entry of the register.

1. **Session URLs name the configured host, not the host the client used** (RFC 8620 §2 requires
   the URLs to be absolute; it does not say which host). Evidence: T-setup, `apiUrl`
   `https://mail.example.com/jmap/` fetched via `127.0.0.1:21300`. What the client does: use the
   session's URLs and let the test environment resolve them, or override in tests only.
   Not a violation, a fact every test harness meets.
2. **A request whose connection is cut right after its last byte is not processed** (T4, 3 of
   3). RFC 9110 §9.2.2 and the project's own P9 say only the endpoint decides what may be
   repeated; this shows what the endpoint does, once, on one server. Evidence: section 4, request
   processing table.
3. **Plain IMAP port refuses `LOGIN` until STARTTLS** (`LOGINDISABLED`, T10). RFC 9051 §6.2.3
   allows it; it is configuration. Recorded because it fixes what a plain-text fault test of IMAP
   can authenticate.
4. **HTTP/2 not offered on 443** (ALPN not agreed, T14). Configuration or a missing feature;
   **not examined further**.
5. **Default inbound SMTP throttles answer `452` after about fifteen messages** from one sender
   address in minutes; they must be off for tests. `452` is a legal reply (RFC 5321 §4.2.3); the
   pitfall is the default.
6. **Duplicate `Message-ID` deliveries are collapsed**: a second send with the same `Message-ID`
   to the same recipient did not raise the count of messages found by subject (observed in the
   first SMTP trials, then avoided with unique ids). Not understood: it may be Stalwart's
   deduplication or the throttle. **Unverified; a candidate to test properly.**

The JMAP wire details (properties, capabilities) belong to the JMAP researcher's report; I only
used `Mailbox/get`, `Mailbox/set`, `Email/query` and the event source as probes.

Curl itself is lenient about truncated response headers (T5b, T16), which is a fact about the
test tool, not the server.

## 6. Conflicts, pitfalls, what is unmeasured, the developer's choices, sources

### 6.1 Conflicts with the rules

- **Rule 3, a dependency.** A Rust Toxiproxy client is a new dependency (an HTTP client already
  adopted could carry six calls; **the developer approves each one**). The Toxiproxy image is a
  new pinned tool: digest and tag, moved by Renovate.
- **Rule 2.** A Python addon for mitmproxy, a normaliser for recordings, or a conversion script
  from `curl --trace` would be scripts of our own. None of them enforces a rule, but the project's
  language is TypeScript for scripts and Rust for tests; I wrote my trial scripts in shell and
  Python in the scratch directory only.
- **Rule 6** asks for the wire to be checked against real servers with live tests and recorded
  exchanges: this report's design does that.
- **Rule 10.** `wget --warc-file` stores its command line, `--password` included, in a record of
  the file (T24). Any recording tool must be checked for what it stores besides the exchange.
- **Rule 24 and the tier of live tests** (live tests are their own tier, on the Mac against
  OrbStack's containers, and on Linux CI on request and weekly): the container-address rule works
  on both, the published-port rule does not on the Mac. A fault-injection proxy is a live-tier
  tool; the fast group never needs it.

### 6.2 Pitfalls

- Published ports hide resets and refusals on the Mac (section 3.4).
- Toxics added to a live link can crash Toxiproxy 2.13.0 (T18).
- Toxic order within a stream changes the result (T11).
- `limit_data` and `reset_peer` act on the first chunk, not at accept.
- Session and WebSocket URLs in JMAP sessions carry the server's configured host: through a proxy
  the client leaves it unless told (and the earlier project's fixture shows
  `ws://stalwart:8080/jmap/ws`).
- Stalwart's default throttles stop a test that sends more than a few messages.
- Docker logs of mitmproxy need `-t`.
- Byte counts after a TLS handshake differ by a byte between sessions (T14).

### 6.3 Unmeasured

- The client-direction byte total of a TLS session, and the stability of application-record
  offsets after the handshake.
- Option B (TLS front) and option C for authenticated IMAP (does Stalwart have a setting that
  allows `LOGIN` on the clear port?).
- Reaching the containers from `zganda-linux`, and the address rule on a native Linux runner.
- Toxiproxy's image size, memory and overhead; behaviour at the million-message scale (not a
  proxy matter).
- Whether the Rust `warc` crate reads the example files of part two (not built here).
- Anything on WebSocket and POP3; HTTP/2 (no server offers it today).
- Whether `ping` in EventSource can be made short enough to test pings; the 4 s trial saw none
  with `ping=1`.

### 6.4 Choices that are the developer's

1. Toxiproxy against mitmproxy against a proxy of our own (my recommendation: Toxiproxy).
2. A thin wrapper of our own for the API against a git dependency on `toxiproxy_rust` head.
3. C against A against B for TLS (section 3.3), and whether authenticated IMAP faults need TLS.
4. WARC against raw file pairs for the corpus; where the normaliser lives (part two).
5. Where the register lives and whether a test ties it to the corpus (part three).

## Part two: recording

### 7. How an exchange is captured with established tools

Tested today (**verified**) on Stalwart v1.2.4:

| Tool | Exact bytes? | Both directions? | Protocols | Notes |
| --- | --- | --- | --- | --- |
| `curl --trace FILE` | **yes**: hex dump of every send and receive, `=>` and `<=`, headers and data in separate blocks (`--trace` of `POST /jmap/` shows `0d 0a`) | yes | HTTP, IMAP, SMTP, any curl protocol; after TLS (or STARTTLS) it shows the **decrypted** bytes | `--trace-ascii` replaces `\r` and non-printable bytes: no CR in my trace file (count 0), so it is **not exact**. TLS records appear too, as "SSL data" blocks |
| `curl -D`, `-o`, `-w` | no | no | HTTP | headers and body separately; fine for a check, not a recording |
| `wget --warc-file F --no-warc-compression` | **yes** for HTTP (request and response records as sent, decrypted for HTTPS) | yes | HTTP, HTTPS, FTP | GNU Wget 1.25.0 (Homebrew; **not pinned in `mise.toml`**). Writes a `warcinfo`, `request`, `response`, and two `resource` records, one holding its **command line with `--password`** (T24). `--warc-header` adds a field |
| `mitmdump -w flows` | HTTP: headers as bytes in order, framing lost (chunk sizes) so not wire-exact; TCP: messages as bytes | yes | HTTP, raw TCP; no STARTTLS | Python tnetstring binary format; reading needs mitmproxy |
| The proxy as recorder | Toxiproxy: **no** (it keeps counts only: the "bytes" in its log) | n/a | n/a | mitmproxy yes, as above |
| `openssl s_client -starttls imap -quiet`, `nc` | exact if you script the dialog and capture stdout | yes | IMAP, SMTP, ManageSieve (`-starttls sieve`), plain TCP | `nc` gave the greeting bytes exactly (an `od -c` check); `openssl s_client` not run here |
| Packet capture (`tcpdump` plus `SSLKEYLOGFILE` and Wireshark's follow-stream) | yes, on the wire; with keys, decrypted | yes | all | needs privilege for `tcpdump` (no sudo allowed); heavy; **not tried** |

**Which gives exact bytes of both directions?** For HTTP and HTTPS: `curl --trace` (hex) and
`wget --warc-file`. For IMAP, SMTP and ManageSieve: `curl --trace` (hex), through STARTTLS, and a
scripted `openssl s_client`. Everything before STARTTLS is also exact in `mitmdump`'s TCP mode.
No established tool writes a line-protocol exchange in a standard container; it must be converted
from the trace or written by the dialog's script.

Two limits to state in each file: a recording made through TLS or STARTTLS holds the decrypted
view, not the wire; and a client's own headers (`User-Agent`, `Accept`) are the tool's, not our
client's. A later stage that records its own client's requests gets the client's real bytes.

### 8. The file format

| Format | Exact bytes | HTTP and line protocols | Diff-readable | Server, release, date | Stable when recorded twice | Rust reader |
| --- | --- | --- | --- | --- | --- | --- |
| **HAR** (JSON) | no: headers parsed, chunk framing lost, bodies decoded or base64 | HTTP only | JSON, but bodies are inside strings | fields `creator`, `comment`; no server field | no: timings, dates | `har` 0.9.0 (2026-03-22), 1.2M downloads, 74k recent |
| **WARC** 1.0 or 1.1 (ISO 28500) uncompressed | **yes** | HTTP natively (`application/http;msgtype=...`); line protocols by convention (own `Content-Type`, one record per turn) | yes: a text header block then the raw bytes; CRLF throughout | `warcinfo` record with free fields; `--warc-header` fields; `WARC-Date` per record | **not as written**: random `WARC-Record-ID`, per-record dates, digests, tool arguments. A normaliser fixes this (T25) | `warc` 0.4.0 (2024-11-27), 2.5M downloads, 210k recent; last release 13 months ago |
| mitmproxy flows | HTTP re-serialised; TCP exact | HTTP and TCP, no STARTTLS | no: binary | no field | no | none worth using (`mitmproxy` 0.0.1, 2023) |
| VCR-style cassettes (YAML or JSON) | no: tied to a client library's view | HTTP only | yes | free fields | mostly | `rvcr` 0.2.1 (2024-03, 177 recent), `reqwest-vcr` 0.4.0 (2026-03): both for HTTP clients we do not have |
| Raw request and response files, one pair per exchange (like `.snap.eml`) | **yes** | HTTP: yes. Line protocols: one file per direction loses the interleaving, unless the turn order is in the file | yes: the real thing; opens in any tool | needs a sidecar or a name | **yes** after scrubbing | none needed: `std::fs` through `zganda-testkit`'s `files` |
| A transcript file (RFC style `C:` and `S:` lines) | no unless CRLF and binary are escaped | line protocols only | yes | a header | yes | none; our own format |

Judged on the six properties, **I recommend uncompressed WARC, one file per exchange**:

- It is the only established, standardised container that holds exact bytes of both directions,
  HTTP as it is, and a convention for line protocols, and that has a place for the server, the
  release and the date. One reader covers every protocol, which suits `files`'s one `check:
  fn(&[u8])` per file.
- Its weakness is stability. As written by `wget`, two recordings of the same exchange differ in
  the record ids, dates, digests, a `resource` record with the command line and the
  `Concurrent-To` links. After a normaliser that sets fixed ids and dates, drops digests (they are
  optional), drops the arguments record and scrubs the headers, two recordings were **byte-equal**
  (T25). The normaliser is ours; it is about 30 lines (**the developer decides** whether that
  breaks rule 3 or is the glue rule 3 expects).
- The runner-up is the raw pair, or for line protocols one raw file of the client bytes and one of
  the server bytes plus a turn list. It is closer to the repository's `.snap.eml` precedent and
  needs no reader, but has nowhere for the server's name, so a sidecar or naming rule carries it.

The runtime check `zganda-testkit`'s `files` module gives is one trial per file named for the file
(read: `crates/testkit/src/files.rs`, `Directory { name, path, presence, check: fn(&[u8]) }`, trial
`<name>::<file name>`). A parser test over a WARC file would pull the response record's block out
and call the parser. For binary-exactness the repository already marks `*.snap.*` as `-text` in
`.gitattributes` (`docs/TESTING.md`); WARC files need the same attribute so CRLF is kept.

**Example 1, HTTP (a real capture, normalised and scrubbed, T24 and T25).** The stored file:

```text
WARC/1.0
WARC-Type: warcinfo
Content-Type: application/warc-fields
WARC-Date: 2026-12-09T00:00:00Z
WARC-Record-ID: <urn:uuid:00000000-0000-0000-0000-000000000001>
Content-Length: 204

software: Wget
format: WARC File Format 1.0
conformsTo: http://bibnum.bnf.fr/WARC/WARC_ISO_28500_version1_latestdraft.pdf
robots: classic
wget-arguments: <scrubbed>
server: Stalwart
release: 1.2.4


WARC/1.0
WARC-Type: request
WARC-Target-URI: <http://127.0.0.1:21300/jmap/>
Content-Type: application/http;msgtype=request
WARC-Date: 2026-12-09T00:00:00Z
WARC-Record-ID: <urn:uuid:00000000-0000-0000-0000-000000000002>
Content-Length: 397

POST /jmap/ HTTP/1.1
Host: 127.0.0.1:21300
User-Agent: <scrubbed>
Accept: */*
Accept-Encoding: identity
Authorization: Basic <scrubbed>
Connection: Keep-Alive
Content-Type: application/json
Content-Length: 178

{"using":["urn:ietf:params:jmap:core","urn:ietf:params:jmap:mail"],"methodCalls":[["Mailbox/get",{"accountId":"c","ids":["a"],"properties":["name","role","totalEmails"]},"c1"]]}


WARC/1.0
WARC-Type: response
WARC-Target-URI: <http://127.0.0.1:21300/jmap/>
Content-Type: application/http;msgtype=response
WARC-Date: 2026-12-09T00:00:00Z
WARC-Record-ID: <urn:uuid:00000000-0000-0000-0000-000000000003>
Content-Length: 284

HTTP/1.1 200 OK
content-type: application/json; charset=utf-8
content-length: 180
date: <scrubbed>

{"methodResponses":[["Mailbox/get",{"accountId":"c","state":"scm","list":[{"name":"Inbox","role":"inbox","totalEmails":0,"id":"a"}],"notFound":[]},"c1"]],"sessionState":"7aef0758"}
```

(Lines end in CRLF; the `Content-Length` of each record was recomputed after scrubbing. A real
file would also carry the capture date, which the normaliser fixed here to make recordings
comparable: it belongs in the `warcinfo` as a `captured:` field instead, one value per file.)

**Example 2, IMAP up to STARTTLS (built from the bytes of T10 to T13; record lengths match the
trace: greeting 137, `CAPABILITY` reply 126, `STARTTLS` reply 35).** `request` is client bytes,
`response` is server bytes, in order:

```text
WARC/1.0
WARC-Type: warcinfo
Content-Type: application/warc-fields
WARC-Date: 2026-12-09T00:00:00Z
WARC-Record-ID: <urn:uuid:00000000-0000-0000-0000-000000000001>
Content-Length: 158

software: zganda corpus example
server: Stalwart
release: 1.2.4
protocol: imap
note: plain-text part only; the TLS that follows STARTTLS is not recorded


WARC/1.0
WARC-Type: response
WARC-Target-URI: <imap://mail.example.com/>
Content-Type: application/x-imap-turn
WARC-Date: 2026-12-09T00:00:00Z
WARC-Record-ID: <urn:uuid:00000000-0000-0000-0000-000000000002>
Content-Length: 137

* OK [CAPABILITY IMAP4rev2 IMAP4rev1 ENABLE SASL-IR LITERAL+ ID UTF8=ACCEPT LOGINDISABLED STARTTLS] Stalwart IMAP4rev2 at your service.


WARC/1.0
WARC-Type: request
WARC-Target-URI: <imap://mail.example.com/>
Content-Type: application/x-imap-turn
...
Content-Length: 17

A001 CAPABILITY

(... then the 126-byte reply, the 15-byte `A002 STARTTLS`, the 35-byte
`A002 OK Begin TLS negotiation now`, each in its own record)
```

The `Content-Type: application/x-imap-turn` is my invention; WARC leaves the content type of a
non-HTTP block to the writer.

### 9. Secrets, repeatability, and what a parser test needs

**What must be scrubbed** (each seen in a real capture):

| Item | Where it was seen | Tool |
| --- | --- | --- |
| `Authorization: Basic ...` (a password in base64) | request header, T24 | the normaliser; or capture with a throw-away account whose password is public by design (see below) |
| `--password` and `--user` of the capturing tool | `wget`'s `warcinfo` and `resource` records (T24); `curl`'s trace shows `-u`'s header only | do not pass secrets on the command line: use `.netrc`, an environment file or `--use-askpass`; drop tool-argument records |
| `Date`, `User-Agent`, `Server` values | response and request headers | normaliser: fixed values or `<scrubbed>` |
| Tokens, cookies, `Set-Cookie`, `ETag` | none seen on Stalwart's JMAP; OAuth is not exercised in stage 3 | normaliser, by header name |
| Server-generated ids, states, blob ids, `sessionState` | `"state":"scm"`, `"sessionState":"7aef0758"`, `"id":"a"`, blob ids like `eaoj2j...` | **keep** (see below) |
| Hostnames and addresses | `mail.example.com`, `alice@example.com` | already reserved domains (RFC 2606); rule 10 holds because the accounts are test accounts |

**What must be kept because a parser test needs it.** A parser reads the server's own forms:
ids, states, the `Date` header's shape, capability objects, the exact casing and order of
headers, chunk framing. The ids and states can be kept as recorded: they are produced by the
server for a test account, they are not secret, and replaying them in the fast group needs them
unchanged. What changes between two recordings (state strings after other tests, timestamps) is a
reason for **a clean server per recording** (the recipe's reset) and a fixed sequence of
requests, not for editing the response. If a field must be edited to make two recordings equal
(`date`), the file says so (`<scrubbed>`), and the parser test for that field uses another file.

**Repeatability, as measured (T25).** Two recordings of the same request, 2 s apart, normalised:
byte-equal after the second normaliser pass; before it, they differed in the record ids, the
dates, the digests, the argument line and the `Concurrent-To` links. The JMAP `date` header is
the one volatile part of the server's own bytes in this exchange, and `state` (`"scm"`) moved with
the mailboxes created by earlier trials, which is why the recording must start from a seeded,
reset account.

**Which tool does the scrubbing.** None of the established capture tools scrubs. `mitmproxy`
has options for header modification at capture (`modify_headers`) (**recalled**); `curl --trace`
has none; `wget` has none. So a normaliser of our own is needed whichever tool is used; the
smallest is a TypeScript step in the capture recipe that rewrites listed headers and recomputes
lengths. **The developer decides.** (Rule 2: it enforces no rule.)

### 10. Refreshing a recording when a server's pin moves

- A recording names the server, the release and the image digest in its header (the `warcinfo`
  fields above). The recipe that records takes the pin from `mise.toml` or the compose file, so
  the header is written by the tool and not by a person.
- When Renovate moves the pin, the live tier (which runs on request and weekly on Linux) is the
  place to notice. A **refresh recipe** records again from a reset server into a scratch
  directory and compares with the committed files by the normalised bytes: a difference means the
  server changed, and the commit that moves the pin carries the new files and the register edits
  that follow, in the same pull request. Nothing refreshes by itself.
- The old file is kept until a person reads the diff. A recorded exchange that a parser test
  replays is also a regression of the parser against the older server release, so a second
  release's file sits beside the first, not on top of it, as long as a project supports both
  (**the developer decides** how many releases per server are kept).
- The earlier project's rule is the opposite and should not be kept: its recorder skips a file
  that exists and overwrites only with `JMAP_TEST_CAPTURE_FORCE=1`, so a fixture is never refreshed
  by a pin move, and that is how its register and its fixtures drifted (see below).

### What to keep of the earlier project's capture, and what must change

(`~/projects/jmap-client`, read today: `tests/testdata/captured/`, `tests/integration/live/
mcapture.nim`, the `capture-fixtures` recipe, `tests/serde/captured/mloader.nim`.)

**Keep:**

- A name `<exchange>-<server>.<ext>` so one exchange has one file per server, and a loader that
  runs the same check over each (`forEachCapturedServer`). 82 exchanges, three servers each, about
  1 MB in all.
- The captured files feed the always-on parser tests and also the fuzz corpus (the `fuzz-ci`
  recipe copies them in).
- Missing files fail loudly at build time (`staticRead` there, `Presence::Required` here).
- Opt-in capture by an environment variable, never in a normal run.

**Must change:**

- **It records response bodies only**: no request, no status line, no headers. Here an exchange
  is both directions, the request for the sender's tests and the response for the parser's.
- **No server release or date in the file.** The register of that project says "Stalwart 0.15.5"
  while its captured session says `"implementation":"Stalwart v1.0.0"` (**verified**, the file
  `bob-session-stalwart.json`): the two have drifted. Here the header names server, release and
  image digest.
- **The recorder is the project's own client** (`RecordingTransport`). Stage 3 has no client:
  plain tools record, and later stages add client-side recordings under the same names.
- **Only JSON.** Line protocols need a container (above).
- **It never refreshes** (skip if exists); here a refresh recipe compares normalised bytes.
- **Host-specific text stays in the fixtures** (`ws://stalwart:8080/jmap/ws`); here the host is
  a reserved domain by rule 10, and the proxy rule of section 3.4 applies.
- It lives in `/tmp/*-env.sh` files and Bash; here the recipes are TypeScript under `tools/` and
  the tests read the addresses the recipes write.

## Part three: the register

### 11. How others keep server quirks (real examples, read today)

- **python-caldav, `caldav/compatibility_hints.py`** (Apache-2.0 and GPL; pushed 2026-12-03): "a
  database of different compatibility issues we've encountered ... and descriptions on how the
  well-known servers behave". A feature set per server with a closed list of support levels
  (`full`, `unsupported`, `fragile`, `quirk`, `broken`, `ungraceful`, `unknown`), each defined in
  prose, and a separate project `caldav_server_checker` that probes a server (named in the file;
  not read). The lesson: the vocabulary is closed and defined, and `unknown` is stated to mean
  "not probed", not "missing".
- **MailKit** (`MailKit/Net/Imap/ImapEngine.cs`): an enum `ImapQuirksMode` with `Courier`,
  `Cyrus`, `Domino`, `Dovecot`, `Exchange`, `Exchange2003`, `Exchange2007`, `ExchangeTcpProxy`,
  `GMail`, and so on, chosen from the greeting and capability strings (lines 94 and 799 to 817).
  The register is the code: one value per server, and the behaviours are scattered by
  `QuirksMode ==` tests.
- **The earlier project's** `docs/design/known-server-deviations.md`: six entries, each with
  **RFC** (document and section), **Code** (the type or function that tolerates), and **Why
  kept** (the server and release and the reason). A policy paragraph says every divergence is on
  the receive path and the client never sends non-conformant output.
- I did not read Dovecot's `imap_client_workarounds`, Thunderbird's or Cyrus's own lists; I know
  such lists exist (**recalled**) and have not cited them.

**Judgement of the earlier project's file.** Keep: the three-part entry (standard and section,
code, reason), the policy sentence (receive-only leniency, strict on send: P10 of this project),
and the numbering. Change: (1) it names no recording; an entry cannot be checked against the
bytes that motivated it; (2) it names one release and says nothing of the others it was met on
(three servers were its targets); (3) it has no status (still true? fixed in release X?); (4) its
entries are prose with no stable id that a test or a code comment can cite; (5) it records
tolerances only, not the observed facts that are not tolerated but shape the tests (a throttle, a
session URL); (6) the release it cites had already moved from the one its fixtures came from.

### 12. A form I would recommend

**Where it lives.** One Markdown file for the backends' deviations (for instance
`docs/DEVIATIONS.md`, separate from `docs/REGISTER.md`, which `ARCHITECTURE.md` keeps for the
toolkit's accepted gaps; the architecture already says the two are separate). It is a living
document in the project's sense (evergreen, rewritten in place). Entries are grouped by protocol,
numbered `D-<protocol>-<nn>` (for instance `D-JMAP-003`), never renumbered or reused.

**What one entry holds:**

```text
### D-JMAP-003  newState omitted from /set responses

- Standard: RFC 8620 section 5.3 (newState is a required String).
- Observed: Stalwart 0.15.5 omits it. Present in 1.2.4 [checked / not checked].
- Exchange: corpus/jmap/stalwart-1.2.4/email-set-create.warc, response record, JSON pointer
  /methodResponses/0/1.
- Client does: reads it as optional; on absence asks Foo/get. Code: <crate>::<item>.
- Test: <test name> replays the exchange and asserts the tolerated parse.
- Status: open | fixed in <server release> | no longer reproduced on <date, release>.
```

The corpus file, in its `warcinfo`, carries `deviation: D-JMAP-003` (one per deviation it shows).

**How the two stay tied** so that neither goes stale:

1. Each entry names its corpus file or files; each such file names the entry. This is a
   two-way link written once, by the stage that records.
2. A **fast test** (a `files`-style trial per corpus file) checks that every `deviation:` field
   names an existing entry, and that every entry with an exchange names a file that exists and
   whose `warcinfo` names the entry back. This is a check on a test fixture's consistency, in the
   style of the corpus replays the repository already has, not a lint script of the kind rule 2
   forbids; **the developer decides** whether it counts as such.
3. The refresh recipe (section 10) re-records on a pin move and the pull request that moves the
   pin lists the entries whose files changed. The entry's `Status` line is then a person's
   decision.
4. The entry cites the code item and the test by name, so a rename that leaves the entry behind
   fails to compile in the test's `use` and is noticed in review, not by a script.

**What goes in the register and what does not.** Tolerances the parser applies (ARCHITECTURE.md
section 7: "each tolerance is entered in a deviations register with the data that motivated it")
are entries. Facts that only shape tests (the 452 throttle, the session's host, the plain IMAP
port's `LOGINDISABLED`) are better in the server's recipe notes in the stage's own Markdown,
since they are not deviations from a standard; the first entries from this report (section 5)
therefore split into entries (1 if the client tolerates it; 2 as a fact) and notes (3, 4, 5).
**This split is the developer's.**

### 13. Live tier and the proxy, in two lines

The live tier (Mac against OrbStack's containers; Linux CI on request and weekly) is where the
proxy, the recordings and the refresh run. None of it runs in `just ci`. The fast group uses the
recordings only, through `files`, and `turmoil` only, never Toxiproxy.

## Sources

Read today (**verified**):

- Toxiproxy README and `toxics/{limit_data,reset_peer,timeout,slow_close,bandwidth}.go`,
  `link.go`: `github.com/Shopify/toxiproxy` (GitHub API, v2.13.0).
- mitmproxy: `docs.mitmproxy.org/stable/api/events.html`; `docs.mitmproxy.org/dev/concepts/
  protocols/`; the installed `mitmproxy/flow.py` in the 12.3.1 image (`Flow.kill`); issues 4215,
  5071, 910, discussions 4988, 7437, 6116 (search results).
- Envoy: `envoyproxy.io/docs/envoy/latest/configuration/http/http_filters/fault_filter`.
- Pumba README; turmoil README (`github.com/tokio-rs/turmoil`).
- crates.io API for `toxiproxy_rust`, `noxious`, `noxious-client`, `turmoil`, `har`, `warc`,
  `rvcr`, `reqwest-vcr`, `httpmock`, `wiremock`, `mockito`, `pingora`, `testcontainers-modules`.
- WARC 1.1: `iipc.github.io/warc-specifications/specifications/warc-format/warc-1.1/`.
- `github.com/python-caldav/caldav` (`compatibility_hints.py`); `github.com/jstedfast/MailKit`
  (`ImapEngine.cs`).
- The repository: `docs/TESTING.md`, `crates/testkit/src/files.rs`, `AGENTS.md`'s referenced
  rules, the brief.
- `~/projects/jmap-client`: `justfile` (`capture-fixtures`, `fuzz-ci`), `tests/integration/live/
  mcapture.nim`, `tests/serde/captured/mloader.nim`, `tests/testdata/captured/`,
  `docs/design/known-server-deviations.md`.
- Stalwart v1.2.4 image and `ghcr.io/stalwartlabs/cli` (`--help`, `describe`, `apply`).

**Recalled, not checked:** `tc netem` and Comcast details; HAProxy, nginx `stream`, `stunnel`,
WireMock and mountebank capabilities; Pingora's licence; that TLS 1.3 record overhead is constant
and that signature length explains the one-byte variation; mitmproxy's `modify_headers`; that
container addresses are reachable on a native Linux runner; Dovecot's and Thunderbird's quirk
lists.

**Trial scripts and traces** (not in the repository): the scratch directory named at the head,
among them `brk.sh`, `brk2.sh`, `proxies.json`, `mitm/brk.py`, `norm.py`, `mkimap.py`, and the
`curl --trace` files.
