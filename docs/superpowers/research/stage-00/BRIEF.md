# Shared brief for the stage 0 research agents

Today is 2026-12-07. You are one of several agents gathering facts for a design document. You
write no product code and change nothing in the repository.

## The project

A desktop mail client (later calendar, contacts, tasks). Rust core, C++ Qt Widgets interface,
CXX-Qt between them. Qt floor: 6.12. Platforms: Linux, macOS and Windows, each on x64 and arm64,
built natively. Licence: GPL-3.0-only for code. One maintainer, for many years.

The design is in `/Users/admin/projects/jmap-world/zganda/ARCHITECTURE.md`. Read §5, §6 and
§15 to §17 before you start. The stage you are informing is "6.0 Foundation" in
`/Users/admin/projects/jmap-world/zganda/docs/superpowers/specs/2026-12-07-umbrella-design.md`
(search for `#### 6.0 Foundation`); read it, and rules 1 to 3, 5, 8 and 17 in that file's
`## 4. Rules every stage inherits`. Read only; never edit either file or anything else in that
repository.

What matters most for your judgement:

- Crates: `domain` and `session` are pure (no I/O, no async runtime, no clock, no threads).
  `store` is synchronous SQLite. `engine` and the protocol crates are async on Tokio. `bridge` is
  the only crate that names CXX-Qt and the only one that may contain `unsafe`. `cli` links no Qt.
- The program is built to abort on panic.
- Every lint of every adopted tool starts switched on, Clippy's `restriction` and `nursery`
  groups and every check of each C++ analyser included. Contradicting pairs are settled by keeping
  one side. Nothing is suppressed in source. Each exclusion is granted by the owner, one at a
  time, as narrowly as possible.
- "Adopt before writing": an established, maintained library is preferred to code of our own, but
  the owner approves each direct dependency. A candidate is judged on maintenance, the amount of
  `unsafe` and of transitive dependencies, licence compatibility with GPL-3.0-only, support for
  all six platforms, and fitness for the architecture (no hidden threads, no hidden I/O in a pure
  crate), not on popularity alone.
- Tests are in two groups: a fast group (in-process, no network, no container, no window, no
  waiting on real time, within a time budget, run by the gate and by CI) and a slow group (long
  tests, fuzzing, integration, anything that creates a window, benchmarks).
- Design target: a million messages in one account; nothing on the GUI thread waits.

## Rules for you

1. **Look it up; do not rely on memory.** These tools move quickly and your knowledge may be
   stale. Confirm every version, option name and claim against a current primary source (official
   documentation, release notes, the registry page, the repository). Say for each claim whether
   you verified it today or are recalling it. Give the URL.
2. **Searching.** Prefer the Kagi tools: load them with ToolSearch
   `select:mcp__kagi__kagi_search_fetch,mcp__kagi__kagi_extract`. For programming queries pass
   `lens_id: "15"` (it cannot be combined with domain filters, `time_relative` or `file_type`),
   and `extract_count: 2` when you will need to read the results. Context7
   (`mcp__plugin_context7_context7__*`) is good for library documentation. Fall back to built-in
   search only if Kagi fails.
3. **Privacy.** Never put the owner's name, email address, the project's name or its details
   into a query, a URL or any request to an outside service. Ask generic technical questions.
4. **Install nothing and change nothing on this machine** unless your own task says otherwise.
   Anything you download goes in a new directory of its own under
   `/private/tmp/claude-501/s/713062087652/scratchpad/`, is treated as untrusted, and is read by
   Python only with `-I`.
5. **Do not spawn further agents.**
6. **British English** in what you write.

## What to hand back

Write your full findings to the file your task names, under
`/private/tmp/claude-501/s/713062087652/scratchpad/research/`. Structure it as:

1. **Recommendation table:** one row per decision, with the recommended choice, its current
   version and release date, and one line of why.
2. **Alternatives:** for each decision, what else exists and why it loses (or when it would win).
3. **What must be measured on a build:** claims you could not settle from documentation.
4. **Known conflicts and pitfalls:** concrete, with sources.
5. **Choices that are the owner's:** where reasonable people differ and the trade-off is real.
6. **Sources:** URLs, with the date you read them.

Then reply with a summary of at most 500 words: the recommendations, the owner's choices, and
anything that surprised you or contradicts the project's documents. State plainly what you did
not manage to verify.
