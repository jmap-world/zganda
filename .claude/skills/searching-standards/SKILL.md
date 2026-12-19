---
name: searching-standards
description: "Use when citing, implementing or checking anything an RFC or a Unicode report defines (JMAP, IMAP, SMTP, Sieve, MIME and message headers, CalDAV and CardDAV, OAuth, TLS, OpenPGP, S/MIME, HTTP, URIs, IDNA, bidi, collation, normalisation, grapheme and word boundaries, confusables), when asking which RFC covers a topic, is obsolete or has errata, when looking for an ABNF rule or an error code, or before opening rfc-editor.org, datatracker.ietf.org or unicode.org"
---

# Searching the RFCs and Unicode reports

## Overview

`references/ref-standards/` holds the standards `references/standards.toml` lists: RFCs as plain
text in `rfc/<area>/rfc<N>.txt`, Unicode reports as HTML in `unicode/tr<N>-<revision>.html`. Quote
and cite them from here, not from memory or a web page.

## First

- `bun tools/reference.ts check` says whether the copy is current; if it is missing or stale, run
  `just reference`. In a git worktree without the copies, read the main checkout's: its path is the
  first line of `git worktree list`.
- Run every command below from the repository root, with its path: `references/` is git-ignored, so
  a search without one skips it.
- See what is held, by area and topic: `rg -N '^(#|[a-z]+ =)' references/standards.toml`. Line
  breaking (UAX #14), for one, is not among the Unicode reports.

## RFCs

| To find | Run |
| --- | --- |
| An RFC by number | `rg --files -g 'rfc8314*' references/ref-standards` |
| Which RFC covers a topic | `rg -ic 'format=flowed' references/ref-standards/rfc`; the one that defines it usually has the highest count |
| An ABNF rule | `rg -A4 '^ *addr-spec +=' references/ref-standards/rfc`; a rule can run over several lines |
| What a later RFC adds to a rule | `rg '^ *atext +=/' references/ref-standards/rfc` |

List an RFC's sections, name the section of each match, then read one section with its
subsections, without page breaks:

```sh
rg -n '^([0-9]+(\.[0-9]+)*\.?|Appendix) ' references/ref-standards/rfc/jmap/rfc8620.txt
awk '/^[0-9]+(\.[0-9]+)*\.? /{h=$0} /cannotCalculateChanges/{print FNR": "h}' \
  references/ref-standards/rfc/jmap/rfc8620.txt
awk -v s='5.6.' '/^[0-9]+(\.[0-9]+)*\.? /{p=(index($0,s)==1)} p' \
  references/ref-standards/rfc/jmap/rfc8620.txt |
  sed '/\[Page [0-9]*\]$/,/^RFC [0-9]/d' | cat -s
```

Write the number as the heading does: with its final dot, but for a few older RFCs.

## Whether an RFC still stands

An RFC's text never says what replaced, updated or corrected it. The RFC Editor's record decides:

```sh
curl -s https://www.rfc-editor.org/rfc/rfc6376.json |
  jq '{status, obsoleted_by, updated_by, errata_url}'
```

- Before implementing a grammar or an algorithm, read the "Verified" errata on the page
  `errata_url` names; `null` means there are none.
- `rg '^(Obsoletes|Updates):.*\b3501\b' references/ref-standards/rfc` finds later RFCs among those
  held. An empty result means none of those held, not that none exists.

## Unicode reports

Every rule, definition and section has an anchor, and is cited by it. List a report's anchors, then
read one rule as text:

```sh
rg -oN 'name="([^"]*)" href="#' -r '$1' references/ref-standards/unicode/tr29-49.html
rg -A8 'name="GB11"' references/ref-standards/unicode/tr29-49.html |
  sed 's/<[^>]*>//g' | tr -s ' \t\n' ' '
```

## A standard that is not held

To answer one question, read it at `https://www.rfc-editor.org/rfc/rfc<N>.txt` or
`https://www.unicode.org/reports/tr<N>/`, and say it was read there. When a change relies on it:

1. Put the number in its area in `references/standards.toml`, or `tr<N>-<revision>` in `reports`;
   the report's page names the revision under "This Version".
2. `bun tools/reference.ts pin` fetches it and writes its checksum.
3. `just reference` rebuilds the copy.

## Citing

Cite by section or rule: `RFC 5322 §3.4.1`, `UAX #29 GB11`. A standard our code implements has a
row in `docs/STANDARDS.md`, whose introduction says how rows and departures are recorded.

## Common mistakes

- Stopping at a term's first match: RFC 8620 defines `cannotCalculateChanges` for `/changes` (§5.2)
  and again for `/queryChanges` (§5.6).
- Taking a grammar rule from the wrong RFC: `mailbox` in RFC 5322 §3.4 is a header's, with display
  name and comments; `Mailbox` in RFC 5321 §4.1.2 is the SMTP envelope's.
- Citing RFC 8621 alone for a JMAP Mail method: the shared behaviour and errors are in RFC 8620 §5.
