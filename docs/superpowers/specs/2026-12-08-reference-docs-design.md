# Reference docs for agents: design

## Intent

An agent working on zganda needs the official documentation of Qt and QML, Kirigami and the KDE
Frameworks, CXX-Qt, and Rust's standard library and crates, at exactly the versions the
repository pins. Memory and web search give other versions; Context7 is not tied to our pins.
Four project skills give each library a short guide, and point at a local copy of that
library's official documentation and source, which `just reference` builds for the pinned
versions. Context stays clean: a skill's description is all that loads until an agent needs it,
and the agent then searches the copy rather than reading it whole.

`just reference` also copies the RFCs and Unicode reports the umbrella's stages implement. A
fifth skill, `opening-and-closing-stages`, points at the parts of the umbrella and the rules an
agent needs when it opens or closes a stage.

## Goals

- One skill per library, in `.claude/skills/`: `searching-qt-docs`, `searching-kde-docs`,
  `searching-cxx-qt-docs`, `searching-rust-docs`.
- Each skill says what the library is in zganda, which pin sets its version, how the local copy
  is laid out, how to search it, and where to start reading for common questions.
- `just reference` builds every copy under `references/ref-docs/` for the pinned versions, and does
  nothing when the copy is current. `bun tools/reference.ts check` says whether it is current.
- The copies follow every pin move without hand work, as `just kde` does.
- `references/ref-standards/` holds the RFCs, grouped by area, and the Unicode reports, each at
  a pinned address and checksum.
- `opening-and-closing-stages` loads when a stage is opened or closed, and sends the agent to
  the umbrella's section for the stage, its §8 and the rules that decide whether a stage may
  close.

## Non-goals

- The copies are not committed, and are not part of `just ci`: they serve agents, not the gate.
- No rendered HTML and no conversion: source and the text the official sites are generated from
  are what agents search best.
- No new dependency or tool.
- Blitz arrives with `Cargo.lock` once a stage adopts it. SQLite's documentation and the
  accessibility standard are added by the stages that choose them (7 and 11); the WHATWG HTML
  standard is left out, as it has no fixed version.
- Skills for testing, adopting a dependency, the test servers, the review checklists and adding a
  capability through the layers are written by the stages that create what they would point at
  (1, 3, 4, 11 and 17), not here.

## Decisions taken with the developer

- The copies are built locally into `references/`, which git ignores but for its pin tables;
  downloads stay in `build/`.
- The first set is Qt and QML, Kirigami and KF6, CXX-Qt, and Rust's standard library and crates.
- Qt's documentation comes from Qt's source tarballs: the `.qdoc` pages and doc comments that
  doc.qt.io is generated from, and Qt's examples.
- This work has its own short spec, plan, branch and pull request, merged before stage 1 starts.
- The copies live in `references/ref-docs/` and `references/ref-standards/`, beside the pin tables
  in `references/`, which are tracked; build artefacts, the downloads included, stay in `build/`.
- After the first four skills, the developer added the standards copies and a stage skill to
  the same branch. A `standards-docs` skill was planned too, and dropped with the developer's
  agreement: agents without it found the copies, cited sections, and chose the newer RFC where
  one replaces another, so it had nothing to correct. `AGENTS.md` names the copies instead.
- After a review against `superpowers:writing-skills`, the developer had the skills renamed
  verb-first (`searching-qt-docs` and so on, and `opening-and-closing-stages`), every skill held
  under 500 words, and version numbers replaced by where to read them, so that a pin move leaves
  the skills true.

## Sources

| Copy | Comes from | Version from |
| --- | --- | --- |
| `references/ref-docs/qt/{qtbase,qtdeclarative,qtdoc}` | download.qt.io submodule tarballs, checked against pinned SHA-256 sums; `qtbase` without `src/3rdparty` and `tests` | `ZGANDA_QT_VERSION` in `mise.toml` |
| `references/ref-docs/kde/<name>` | KDE release tarballs, the same addresses and checksums as `kde/pins.toml`; every package but `breeze-icons` | `kde/pins.toml` |
| `references/ref-docs/kde/develop-kde-org` | a sparse git checkout of KDE's developer site: `content/hig` (the HIG) and `content/docs/getting-started/kirigami` (the Kirigami tutorial) | a commit pinned in `references/pins.toml` |
| `references/ref-docs/cxx-qt` | a copy of Cargo's git checkout of CXX-Qt, which holds `book/`, `examples/` and `crates/` | `Cargo.lock` |
| `references/ref-docs/rust/library` | a copy of the toolchain's `rust-src` | `rust` in `mise.toml` |
| `references/ref-docs/crates/<name>-<version>` | a copy of each locked package's source, found with `cargo metadata` | `Cargo.lock` |
| `references/ref-standards/rfc/<area>/rfc<N>.txt` | the RFC Editor's plain text, checked against a pinned SHA-256 sum | the RFC numbers in `references/standards.toml` |
| `references/ref-standards/unicode/tr<N>-<revision>.html` | unicode.org, by the report's revision address, checked against a pinned sum | the revisions in `references/standards.toml` |

Every copy is a real copy, never a link, so that the directory holds the documentation itself and
stays whole when Cargo or rustup clean their own stores. Test suites and translation catalogues
are left out of every copy.

## Shape

- `references/pins.toml` holds what no other pin file does: Qt's tarball checksums, keyed by module
  and version, and the develop-kde-org commit. `bun tools/reference.ts pin` rewrites the Qt checksums
  from Qt's published `.sha256` files; nothing is fetched unchecked at build time.
- `tools/reference.ts` has three commands, as `tools/kde.ts` does: `build`, `check`, `pin`. It reuses
  `tools/kde-pins.ts` for the KDE packages and `tools/lib.ts` for downloads and checksums.
- `references/STAMP` records the versions the copy was built from: Qt's version and checksums, the
  bytes of `kde/pins.toml`, the develop-kde-org commit, the CXX-Qt revision, the Rust toolchain
  and the hash of `Cargo.lock`. `check` fails, naming `just reference`, when any differs.
- Renovate: the Qt rule gains a post-upgrade task running `bun tools/reference.ts pin`; a regex manager
  moves the develop-kde-org commit with the `git-refs` datasource.
- `references/standards.toml` lists the RFCs by area and the Unicode reports by revision, with
  a SHA-256 sum per document. A published RFC never changes, so its sum is written once: `pin`
  fills in the sum of a document that has none and leaves every other sum alone, and `build`
  refuses a document whose bytes differ from its sum. Addresses are derived, never stored.
- The skills are Markdown, covered by `REUSE.toml`'s rule for `**/*.md`.

## Skills

Each `SKILL.md` is short: a description that says when to use it, the copy's layout, search
recipes, the main starting points, and what to do when
`check` reports the copy stale. Each is tested as `superpowers:writing-skills` asks: a fresh agent
answers version-specific questions without the skill, then with it, and the skill closes the gaps
the baseline shows.

## Left to the builder

The exact search recipes and starting points, and how `docs.ts` lays out its code, within the
repository's lints.

The recipe is `just reference` rather than `just docs`, which would sit one letter from the gate's
`just doc`.
