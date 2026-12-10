# Stage 4: Security baseline — Plan

**Goal:** Write the threat model, `SECURITY.md` and the edits of the SPEC's §7, add the nine
standards, and close the stage on the developer's approval.

**Spec:** `docs/superpowers/specs/2026-12-10-stage-04-security-baseline-design.md` (approved,
committed in `d2d8441`). The SPEC fixes the content of every document; this plan only orders the
work. The stage writes Markdown and one pin table, so the work is done in this session, without
subagents, on the branch `stage-04-security-baseline`. Nothing is pushed until the developer says.

## Tasks

1. **Bun's install scripts** (SPEC §5.5, last row). Read Bun's documentation on lifecycle scripts
   and its built-in list of trusted packages at the version `mise.toml` pins. Check which
   packages in `bun.lock` would run a script. Put the choice to the developer as one question,
   with pros and cons. The answer goes into the threat model's named threats.
2. **Facts marked as recalled** (SPEC §13, §18). Confirm against the pinned versions in
   `ref-docs/` or current documentation: what `rustls-platform-verifier` does about revocation
   and trust-store changes on each platform; every other fact the research reports mark as
   recalled that the threat model states. A fact that cannot be confirmed is written as
   unconfirmed, with the stage that confirms it.
3. **`docs/THREAT-MODEL.md`** (SPEC §5.1 to §5.7). Eleven parts, in the SPEC's order. Each taken
   requirement is one table row: identifier, one sentence, attacker, source, stage, how it is
   shown. Row wording comes from `standards-and-requirements.md` with §5.4's changes. Check at
   the end: every row names a stage, and every threat row of §5.5's mapping appears.
4. **`SECURITY.md`** (SPEC §5.8), at the repository's root. Check that `REUSE.toml`'s Markdown
   rule covers it.
5. **Standards** (SPEC §8). Add the eight RFCs to `references/standards.toml` in their areas and
   TR36 to the Unicode reports. Run `just reference`, then `bun tools/reference.ts pin` for the
   sums. Add rows to `docs/STANDARDS.md`: the two OWASP standards as the bar, and each new
   document with the stage that will implement it.
6. **Governing documents** (SPEC §7, §5.9). `ARCHITECTURE.md` §2, §13, §17, §21, §22; the
   umbrella's rule 22, §6.4 (Appendix A), the new entry after §6.4, §6.66, §10, §11;
   `AGENTS.md`'s list of documents; `docs/PLATFORMS.md`'s rows from SPEC §13.
7. **Close.** `just ci` on the host and on `zganda-linux` in `~/zganda`. The closing checks of
   the skill `opening-and-closing-stages` that apply: the stage adds no test, gate, benchmark or
   pin, so the slow group, snapshots, mutation and benchmark rows have nothing new to show and
   are stated as such. Then ask the developer to approve the threat model, to switch on private
   vulnerability reporting, and whether to push.

Each task ends in one signed commit in kernel style, with the project's two trailers.
