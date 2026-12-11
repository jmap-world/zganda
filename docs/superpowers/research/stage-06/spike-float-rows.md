# Spike: where a `ListView` draws the rows of a very long list

Run on 2026-12-11, before the stage's SPEC was written, because the answer decides whether the
plain `ListView` of `ARCHITECTURE.md` §9 can show a million rows at all. Throwaway: the two QML
files were run with Qt's `qml` tool from a scratch directory and are not kept. Each used a number
as its model (`model: 1000000`), plain `Rectangle` rows with a red line on the first pixel row
and a green one on the last, no Rust and no Kirigami.

## The question

QTBUG-43193 (open since 2015, no fix version) reports `ListView` rows drawn in the wrong place
once the content is tens of millions of pixels high: Qt Quick keeps item positions as `qreal`,
but the scene graph's matrices are 32-bit floats. A million rows of 50 px is 50 million pixels.
`views-and-delegates.md` could not tell from reading whether that is visibly wrong.

## Where it was run

| | Host | Linux |
| --- | --- | --- |
| Machine | Mac17,7, Apple M5 Max, macOS 26 | AMD Radeon 780M, Bluefin 44 (Fedora Silverblue), kernel 7.2.11, x64 |
| Qt | 6.12.1, Homebrew | 6.12.1, `linux_gcc_64` through aqtinstall, in a scratch directory |
| Window | Cocoa, device pixel ratio 2 | Wayland under GNOME, fractional scale 1.5 |
| Scene graph | Metal | OpenGL 4.6 (Mesa 26.2.6, radeonsi), threaded render loop |

The Linux run was made by a second session on the developer's Linux desktop, from the same two
files. Linux on x64 is not in the gate; the run says what Qt does there and nothing about our
build.

## What was seen, the same on both

Each case jumped to the end of the list (`positionViewAtEnd`) and to a row nine tenths of the
way down (`positionViewAtIndex`), waited, and saved the window's content as a PNG. In all 40
cases every live delegate reported `y == index * height`: Qt Quick's own arithmetic is right,
and only the drawing is off.

| Rows | Row height | Content height | Float spacing there | At the end of the list |
| --- | --- | --- | --- | --- |
| 1,000,000 | 32 px | 32M px | 2 px | Every row in place |
| 1,000,000 | 48 px | 48M px | 4 px | Every row in place |
| 1,000,000 | 50 px | 50M px | 4 px | Rows 2 px high or low: 2 px gaps, and first lines hidden under the row before |
| 1,000,000 | 64 px | 64M px | 4 px | Every row in place |
| 1,000,000 | 72 px | 72M px | 8 px | Every row in place |
| 4,000,000 | 50 px | 200M px | 16 px | Most rows overlap the next; two gaps of 14 px |
| 16,000,000 | 72 px | 1,152M px | 128 px | Every second row hidden under its neighbour; gaps of 56 px |

**A row is drawn in place exactly when its height is a multiple of the float spacing at that
depth of content.** A 32-bit float holds integers exactly up to 2^24 (16.7 million); from there
to 2^25 it holds multiples of 2, to 2^26 (67.1 million) multiples of 4, to 2^27 multiples of 8.
A row's `y` is `index * height`, which is a multiple of the spacing whenever `height` is.

**The list scrolls in steps of the same spacing.** Near the end of a million rows of 48 px,
`contentY` was set to nine consecutive whole pixels. The captures for offsets 0 to 2 were
byte-identical, and so were those for 3 to 5 and for 6 to 8: the content moves 4 px at a time
(the groups are of three because a tie rounds to even). By the same arithmetic the step is 1 px
in the first 16.7 million pixels of content and 2 px in the next 16.7 million; those two were
not captured.

## What it means for the stage

- A plain `ListView` shows a million rows correctly when the row height is a multiple of 4 px
  and at most 64 px, so that the content stays under 2^26 pixels: 48, 52, 56, 60 or 64.
- With such a height, what is left of the bug is the scroll step: 2 px in the middle third of a
  million-row list and 4 px in the last third, for 48 px rows.
- The limit is on pixels of content, so it falls with the number of rows: two million rows hold
  to the same rule at 32 px, and not at 48 px (multiples of 8 only).
- Not measured here: the same with a Kirigami delegate under the desktop style, a row height in
  Kirigami's grid units at each scale factor (the unit follows the font, so a height derived
  from it need not be a multiple of 4), and how the 4 px step looks while a wheel or a flick is
  moving the list. The stage measures these on its real list.
