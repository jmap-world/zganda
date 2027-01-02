# Making and keeping wireframes

All web pages and registry figures were read on 2027-01-02. "Brew" is Homebrew installs in the
last 365 days; "npm" is downloads in the week ending 2026-12-31.

## What GitHub shows

- GitHub displays SVG files and diffs two versions of one as pictures (2-up, swipe, onion skin);
  SVG there has no scripting or animation
  (GitHub Docs, "Working with non-code files":
  <https://docs.github.com/en/repositories/working-with-files/using-files/working-with-non-code-files>
  ). A Markdown image link to a committed SVG shows it in a document.
- It renders Mermaid natively, in fenced blocks and `.mmd` files (same page). That page names no
  rendering for PlantUML, D2, Typst, Pikchr, svgbob, Excalidraw or draw.io sources; those need a
  committed SVG or PNG beside the source.
- An SVG shown as an image loads no external file or font. Text is drawn with the viewer's fonts
  unless the SVG holds it as paths, so widths differ a little between machines. Shared parts
  cannot be pulled from another file: each SVG carries its own. (This is how SVG-as-image works
  in browsers; I did not check it on GitHub itself.)

## Repository facts that bear on the choice

- `mise.toml` sets `disable_tools = ["node"]`: Node must not run here, Bun only.
- `REUSE.toml` covers `docs/**/*.png` and Markdown as CC-BY-4.0, not SVG. A hand-written SVG can
  hold the usual header as an XML comment; a generated SVG cannot keep one and needs an
  annotation.
- The host has `rsvg-convert` 2.63.5, `dot` and `magick` from Homebrew; none is pinned.

## A trial: hand-written SVG

I wrote a 20-line SVG with a left-to-right pane pair and an Arabic one, and rendered it with
`rsvg-convert`. It rendered first time. `direction="rtl"` on a group right-aligned the text and
applied the bidi algorithm, including the awkward cases worth showing ("(final).pdf" inside
Arabic reorders). CJK drew through font fallback. A long line ran straight out of its pane: SVG
neither wraps nor clips unless told to. So an agent can check its own SVG by rendering it to PNG
and looking, and must do so. Geometry is not mirrored by `direction`: the mirrored picture has
its own coordinates (a `scale(-1,1)` transform would mirror the letters too).

## The candidates

### Hand-written SVG

- Source: the picture itself; one element per line diffs well, though a moved column changes many
  coordinates.
- Agent: writes it directly. Rectangles, lines and text are reliable; alignment, truncation and
  overflow are the usual faults, found by rendering (`rsvg-convert`, or `resvg`).
- GitHub: inline, with picture diff.
- Detail: anything, columns, toolbars, fields, icons as paths, RTL text. Mirroring is a second
  drawing.
- Licence and tool: none to view or write. To render: `resvg` 0.51.0 (Apache-2.0 or MIT, crate
  released 2026-12-07, 60.2 million crate downloads, 26,958 brew; `aqua:linebender/resvg` is in
  mise, <https://github.com/linebender/resvg>) or librsvg 2.63.5 (557,850 brew; `conda:librsvg`
  in mise reaches 2.62.4). `resvg` uses no system text libraries and renders reproducibly (its
  README), so its output is not exactly a browser's.
- Projects that keep UI wireframes so: none confirmed.

### Typst

- Source: a compact text program; functions give shared parts (a toolbar, a list row) written
  once and used by every wireframe. Diffs well.
- Agent: writes it directly. A layout engine sizes and wraps text, so fewer coordinates to get
  wrong. Renders PNG and SVG from the command line.
- Mirroring: `grid` follows the text direction; its "start" border is the left one in LTR and the
  right one in RTL (<https://typst.app/docs/reference/layout/grid/>), and `text(dir: rtl)` sets
  it (<https://typst.app/docs/reference/text/text/>). One source could give both pictures. Anything
  placed by absolute `left` or `right` would not flip. **Not trialled**: Typst is not installed.
- GitHub: source not rendered; commit the SVG. Typst writes glyphs as paths (my knowledge, not
  re-checked), so the picture is the same everywhere but its own source diff is unreadable.
- Detail: as SVG, with more effort for icons. Nothing is UI-specific; we write the widgets.
- Licence and tool: Apache-2.0; one binary, macOS arm64 and Linux; `aqua:typst/typst`, new in
  `mise.toml`. 58,222 stars, 0.15.1 on 2026-07-17 (2.9 million asset downloads), two or three
  feature releases a year, 37,834 brew (<https://github.com/typst/typst>). The committed SVG can
  go stale against its source; only a recipe run by hand keeps them together.
- Its drawing package CeTZ (1,911 stars, 0.5.3 on 2026-10-19, LGPL-3.0) is not needed for boxes.

### PlantUML Salt

- The one text language made for GUI wireframes: buttons, fields, drop-downs, check boxes, tabs,
  menus, trees, tables, scroll bars (<https://plantuml.com/salt>). Diffs very well; an agent
  writes it easily; renders PNG and SVG from the command line.
- Limits: it is a grid of widgets with an old desktop look. No pane widths, banners or toolbars
  as such, and its documentation shows nothing on right-to-left; mirroring would be hand
  reordering of cells. The page itself marks some style settings as not working.
- GitHub: not rendered (a browser extension exists, which a reader must install).
- GPL-3.0-or-later per Homebrew (the repository reports LGPL-3.0); needs Java or a native build.
  13,501 stars, v1.2026.10 on 2026-11-11, about monthly, 32,828 brew
  (<https://github.com/plantuml/plantuml>).

### Box drawings in Markdown; svgbob

- Source and picture are one; best diff; GitHub shows it in a code block; no tool, no licence.
- Boxes only. CJK double-width characters depend on the reader's font, and a browser reorders
  Arabic or Hebrew inside a code block by the bidi algorithm, which breaks the drawing. It cannot
  show RTL or CJK wireframes, which this stage must.
- svgbob (ASCII to SVG): Apache-2.0, 4,237 stars, crate 0.7.6 of 2025-01-27 (655,653 downloads),
  last commit 2026-03-12, 59 brew; same monospace limits (<https://github.com/ivanceras/svgbob>).
- AsciiFlow (web editor, MIT, 6,083 stars) and Monodraw (macOS only, 9.99 USD, 392 cask installs,
  <https://monodraw.helftone.com/>) are editors for the same form.

### D2, Mermaid, Graphviz, Pikchr

All are diagram languages: nodes, edges, and nested or gridded boxes. Text diffs well and agents
write them well, but none has UI widgets, and I know of no RTL mirroring in any.

| Tool | Licence | Stars | Latest release | Downloads | GitHub renders |
| --- | --- | --- | --- | --- | --- |
| D2 | MPL-2.0 | 26,336 | v0.12.2, 2026-12-31; five in 31 days | 22,293 brew; 152,246 npm | no |
| Mermaid | MIT | 91,743 | 13.0.0, 2026-12-16 | 27.4 million npm; CLI 670,311 | yes |
| Graphviz | EPL-1.0 | not read | 16.1.2 (brew) | 399,660 brew | no |
| Pikchr | 0BSD | 159 (mirror) | no releases; commits 2027-01 | not published | no |

Mermaid's block diagrams give a three-pane sketch inline with no tool, no more; which Mermaid
version GitHub runs decides what syntax works, and GitHub's page does not say. `mermaid-cli`
needs a headless browser and Node. Pikchr (<https://pikchr.org>) places boxes precisely and is
built from one C file; I found no mise package.

### Excalidraw

- Source: `.excalidraw` JSON; each element carries coordinates, sizes, ids and random seed and
  version numbers, so diffs are noisy. An agent can write it, but must compute text box sizes.
- Render: the maker's `@excalidraw/cli` 1.4.0 (2026-12-14, MIT, 2,491 npm) renders PNG and SVG
  locally without an account, through an installed browser (playwright-core), and needs Node 22
  or newer (<https://github.com/excalidraw/cli>): against this repository's no-Node rule, Bun
  untried. `excalidraw-to-svg` (235 npm, 2024-02-13) is all but unused.
- GitHub: not rendered; commit SVG. Hand-drawn look; shapes and text only; no mirroring.
- 138,454 stars; library 0.18.1 on 2026-04-21, before it 0.18.0 on 2025-03-11; 2.37 million npm.

### tldraw

JSON records, an SDK in TypeScript. Its licence allows use in development environments only
without a commercial or alternative licence
(<https://github.com/tldraw/tldraw/blob/main/LICENSE.md>), so it is not open source. 52,018
stars, 5.7.0 on 2026-12-02, a release every few weeks, 505,377 npm. No case for it.

### draw.io

- Source: XML with absolute geometry and style strings; diffs moderately (uncompressed). An agent
  can write it, with the same blind-coordinate risk as SVG plus a second format.
- `.drawio.svg` holds the editable diagram inside a picture GitHub shows
  (<https://github.com/jgraph/drawio/wiki/Embed-Diagrams>); the embedded copy is encoded, so that
  file does not diff usefully.
- `drawio -x -f svg` exports from the desktop app (<https://github.com/jgraph/drawio-desktop>);
  on Linux without a display it has needed `xvfb-run`. Has mockup shape libraries.
- Apache-2.0 core, GPL-3.0 desktop; 64,706 stars (desktop), v33.0.9 on 2026-12-24, several a
  month, 840,515 asset downloads of that release, 95,021 cask installs. A large Electron app to
  pin on each platform.

### Penpot

- `.penpot` is a ZIP of JSON files and media
  (<https://help.penpot.app/user-guide/export-import/penpot-file-format/>). Git sees a binary
  unless unpacked before each commit and repacked to open.
- Needs the Penpot server (hosted, or self-hosted containers); SVG export runs in a headless
  browser on that server
  (<https://help.penpot.app/technical-guide/developer/architecture/exporter/>). An agent would
  work through its API or MCP server, not by writing files.
- Real interface detail and component libraries. MPL-2.0, 64,047 stars, 2.20.2 on 2026-12-29,
  several releases a month. Fails (c) and, in practice, (b).

### Balsamiq and Figma

- Balsamiq: good low-fidelity UI kit; `.bmpr` files are a database, not text. Desktop sales ended
  2026-12-31 (<https://balsamiq.com/support/plans-and-billing/desktop/>); Cloud is from 16 USD
  per editor per month (<https://balsamiq.com/pricing/>). Fails (b) and (c).
- Figma: highest fidelity; account and service; the local `.fig` copy is binary, without history
  (<https://help.figma.com/hc/en-us/articles/8403626871063>). Fails (b) and (c).

### KDE's own design material

- KDE recommends "wireframes or low-fidelity mockups", with Penpot and Inkscape, because the
  shipping style moves and design kits lag it
  (<https://community.kde.org/Get_Involved/design>,
  <https://community.kde.org/Design_visual_and_human_interface_features_for_KDE>, edited
  2025-08-18).
- The old Breeze mockup toolkit is mentioned only as history; the kit linked is Ocean, in Figma
  (<https://community.kde.org/Get_Involved/design/Breeze>, edited 2021-10-31). By 2026-09-26 only
  Ocean's icons were moving to Penpot
  (<https://planet.kde.org/andres-betts-2026-09-26-akademy-2026-a-recap/>).
- I found no current Breeze component library for Inkscape or Penpot, and no mockup kit in
  `references/ref-docs/kde/develop-kde-org`. There is nothing of KDE's to adopt here.

### Contrast: a running QML prototype

It would show the real style, fonts, focus order and mirroring, and could grab PNGs offscreen.
It costs code (which this stage writes none of), the platform build to view or change, and upkeep
at every Qt or Kirigami move; on GitHub it still shows only as committed screenshots.

## Recommendation

1. **Hand-written SVG**, one file per picture, shown by a Markdown image link; mirrored pictures
   as separate files, only where mirroring changes something worth judging. Cost: repeated parts
   across files, hand arithmetic, and a second drawing for each mirror. **No new tool** for (a)
   to (d). For a repeatable agent check, optionally pin `aqua:linebender/resvg`, `lazy`, as no
   gate uses it; on this host `rsvg-convert` already works, unpinned.
2. **Typst source with committed SVG.** Cost: **a new tool in `mise.toml`** (`aqua:typst/typst`),
   widgets of our own in Typst, two files per picture that can drift, and a REUSE annotation.
   Gain: shared parts, real text layout, and mirroring from one source, if a trial confirms it.
3. **Unicode box drawings in Markdown**, only if pictures are to show arrangement and nothing
   else. **No new tool.** Cannot show RTL or CJK, so it does not meet the stage alone.

## What this means for the stage

- **Format.** I would take 1. It meets all four needs with nothing to adopt, and the trial worked.
  The open point is mirroring: with more than about five mirrored pictures, or if later stages are
  expected to draw many, try one three-pane window in Typst first (an approval and a short trial)
  and take 2 if one source gives both directions.
- **Which mirrors to draw.** I would draw the main three-pane window, the composer and one
  settings page; state the rule in the document for the rest.
- **Fidelity.** I would stay low: greys, real strings, no imitation of Breeze, as KDE advises;
  the pictures then do not age with the style.
- **Conventions for the SVG** (to state once in the document): a fixed canvas size, white
  background (GitHub has a dark theme), `font-family="sans-serif"`, explicit `clipPath` or
  truncated strings, room to spare around text, one element per line, grouped by pane, and the
  licence header as a comment.
- **Checking.** Looking at the rendered PNG is the check. A gate for pictures would be machinery
  of our own; I would add none.
