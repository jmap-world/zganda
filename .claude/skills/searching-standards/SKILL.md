---
name: searching-standards
description: "Use when citing, implementing or checking anything an RFC or a Unicode report defines (JMAP, IMAP, SMTP, Sieve, MIME and message headers, CalDAV and CardDAV, OAuth, TLS, OpenPGP, S/MIME, HTTP, URIs, IDNA, bidi, collation, normalisation, segmentation, confusables), when asking which RFC covers a topic, is obsolete or has errata, when looking for an ABNF rule or an error code, or before opening rfc-editor.org, datatracker.ietf.org or unicode.org"
---

# Searching the RFCs and Unicode reports

## Overview

`references/ref-standards/` holds the standards that `references/standards.toml` lists: each RFC as
the RFC Editor's plain text, each Unicode report as its HTML at a pinned revision. Quote and cite
them from here, by section, not from memory or a web page.

## First

- `bun tools/reference.ts check` says whether the copy is current; if it is missing or stale, run
  `just reference`. In a git worktree without the copies, read the main checkout's: its path is the
  first line of `git worktree list`.
- `references/` is git-ignored, so a search from the repository root skips it. Always give the
  search a path inside `references/ref-standards/`.

## Layout

| Path | Holds |
| --- | --- |
| `rfc/<area>/rfc<N>.txt` | The RFCs, by area: `message`, `jmap`, `imap`, `smtp`, `sieve`, `dav`, `auth`, `security`, `web`, `text`, `naming` |
| `unicode/tr<N>-<revision>.html` | The Unicode reports |

The comment above each area in `references/standards.toml` says what it covers. An RFC may sit in
an area you do not expect, so find one by number with
`rg --files -g 'rfc8314*' references/ref-standards`.

## Finding the RFC and the section

| To find | Run, in `references/ref-standards/rfc` |
| --- | --- |
| Which RFC covers a topic | `rg -ic 'format=flowed' .`; the one that defines it usually has the highest count |
| An RFC's sections | `rg -n '^[0-9]+(\.[0-9]+)*\.? ' jmap/rfc8620.txt`; headings start in the first column, the contents' lines are indented, and appendices start with `Appendix` |
| Which section each match is in | `awk '/^[0-9]+(\.[0-9]+)*\.? /{h=$0} /cannotCalculateChanges/{print FNR": "h}' jmap/rfc8620.txt` |
| An ABNF rule | `rg -A4 '^ *addr-spec +=' .`; a rule can run over several lines |
| What a later RFC adds to a rule | `rg -n '^ *atext +=/' .` (`=/` adds alternatives; RFC 6532 does so to RFC 5322) |

Read one section, its subsections included, without the page breaks:

```sh
awk -v s='5.6.' '/^[0-9]+(\.[0-9]+)*\.? /{p=(index($0,s)==1)} p' \
  references/ref-standards/rfc/jmap/rfc8620.txt |
  sed '/\[Page [0-9]*\]$/,/^RFC [0-9]/d' | cat -s
```

Write the number as the heading does, with its final dot; a few older RFCs have none
(`4.1 Simple Chunking`). The `sed` drops each page's footer and the next page's header, which
otherwise cut sentences and grammar in two. The newest RFCs have no pages, and it leaves them alone.

## Whether an RFC still stands

- An RFC's header says what it obsoletes and updates, never what came after it. Among those held,
  `rg -n '^(Obsoletes|Updates):.*\b3501\b' references/ref-standards/rfc` finds the later ones; a
  list that runs on to a second line is missed.
- The RFC Editor's record is complete: `curl -s https://www.rfc-editor.org/rfc/rfc5322.json | jq .`
  gives `status`, `obsoleted_by`, `updated_by` and `errata_url`.
- The text never contains its errata. Before implementing a grammar or an algorithm, read the page
  `errata_url` names; `null` means there are none. "Verified" errata are corrections to follow:
  RFC 5322's change `obs-FWS` and `obs-unstruct`.
- An obsolete RFC is held on purpose where servers still speak it (3501 beside 9051).

## Unicode reports

Every rule, definition and section has an anchor, which is also how to cite it. List a report's
anchors, then read one rule as text:

```sh
cd references/ref-standards/unicode
rg -oN 'name="([^"]*)" href="#' -r '$1' tr29-49.html
rg -A8 'name="GB11"' tr29-49.html | sed 's/<[^>]*>//g' | tr -s ' \t\n' ' '
```

The reports hold rules, not data: the property tables are the Unicode Character Database's, at
`https://www.unicode.org/Public/<version>/`.

## A standard that is not here

Only what zganda cites is held, and no Internet-Draft. To answer one question, read it at
`https://www.rfc-editor.org/rfc/rfc<N>.txt` or `https://www.unicode.org/reports/tr<N>/`, and say it
was read there. When a change relies on it, add it:

1. Put the number in its area in `references/standards.toml`, or `tr<N>-<revision>` in `reports`.
   The page at `tr<N>/` names the revision under "This Version".
2. `bun tools/reference.ts pin` fetches it and writes its checksum.
3. `just reference` rebuilds the copy.

## Citing

- In code, `RFC 5322 §3.4.1` or `UAX #29 GB11` where the reader needs the reason, not a path.
- A standard our code implements, or is held for, has a row in `docs/STANDARDS.md`: the sections,
  the stage, and how far. A departure from one goes to the developer, then to `docs/REGISTER.md`.
- The held RFC 9525 has its reference labels replaced: cite it by section number.

## Common mistakes

- Taking a term's first match as its definition: in RFC 8620 `cannotCalculateChanges` is defined
  once for `/changes` (§5.2) and again for `/queryChanges` (§5.6). Read every match's section.
- Taking a grammar rule from the wrong RFC: `mailbox` in RFC 5322 §3.4 is a header's, with display
  name and comments, and `Mailbox` in RFC 5321 §4.1.2 is the SMTP envelope's.
- Citing JMAP Mail's methods from RFC 8621 alone: their shared behaviour and errors are in
  RFC 8620 §5.
