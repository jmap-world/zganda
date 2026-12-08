---
name: kde-docs
description: Use when writing or reviewing QML that uses Kirigami, Kirigami Addons (FormCard and the rest) or another KDE Framework (ki18n, KCoreAddons, KConfig, KIconThemes, qqc2-desktop-style), when choosing i18n context markers, or when wording, capitalising or laying out anything the user sees, which the KDE Human Interface Guidelines govern
---

# KDE libraries and HIG at the pinned versions

## Overview

`references/ref-docs/kde/` holds the source of every library in `kde/pins.toml` (except Breeze's
icons) at the pinned version, and a checkout of KDE's developer site with the Human Interface
Guidelines and the Kirigami tutorial. Kirigami, its Addons and the Frameworks document their API
with qdoc comments in this source. Check here before writing Kirigami or KDE code, or user-visible
text, from memory.

## First

- `bun tools/reference.ts check` says whether the copy is current; if it is missing or stale, run
  `just reference`.
- `references/` is git-ignored, so a search from the repository root skips it. Always give the
  search a path inside `references/ref-docs/kde/`. Paths below are relative to the repository root;
  patterns are ripgrep's.

## Layout

| Path under `references/ref-docs/kde/` | Holds |
| --- | --- |
| `kirigami/src/controls/` | Pages, `ApplicationWindow`, drawers, `Action`, `InlineMessage`, `AboutPage`, `SearchField` |
| `kirigami/src/{delegates,dialogs,layouts,platform,primitives}/` | List delegates, dialogs, `FormLayout`, `Theme`/`Units`/`ColorUtils`, icons and separators |
| `kirigami/examples/` | Small Kirigami applications |
| `kirigami-addons/src/{formcard,components,delegates,settings,dateandtime,tableview}/` | Kirigami Addons |
| `ki18n/docs/programmers-guide.md` | `i18n`/`i18nc`; the marker for each kind of control (`@action:button`, `@option:check`, `@info:tooltip`) under "User Interface Markers"; semantic markup |
| `kcoreaddons/src/lib/kaboutdata.h` | `KAboutData`, the shape of `AboutPage.aboutData` |
| `qqc2-desktop-style/org.kde.desktop/` | How the desktop style draws each control |
| `develop-kde-org/content/hig/` | Human Interface Guidelines: `text_and_labels.md`, `accessibility.md`, `layout_and_nav.md` and more |
| `develop-kde-org/content/docs/getting-started/kirigami/` | The Kirigami tutorial, `setup-rust/` among it |

## Searching

| To find | Search for |
| --- | --- |
| A QML type and its file | `\\qmltype InlineMessage\b` |
| Every property, method, signal and enum of it | `\\qml(property\|method\|signal\|enum) .*\bAboutPage::` |
| What a version added | `\\since 6\.3[0-2]` (Kirigami, Frameworks), `\\since 1\.1[4-6]` (Addons) |
| A C++ class | `\\class KAboutData\b` |
| A HIG rule | a plain word (`ellipsis`, `title case`, `tooltip`) in `develop-kde-org/content/hig/` |

Example: `rg -n '\\qml(property|method|signal|enum) .*\bAboutPage::' references/ref-docs/kde/kirigami/src`

## Common mistakes

- Choosing context markers or markup from memory: "User Interface Markers" in
  `ki18n/docs/programmers-guide.md` lists every marker and the control it belongs to.
- Hand-building a component Kirigami or Addons already has; list `kirigami/src/controls/` and
  `kirigami-addons/src/` first. Kirigami comes before Addons, Addons before our own.
- Treating the HIG as versioned with the Frameworks: it is the developer site at the commit in
  `references/pins.toml`, moved by Renovate.
- Taking Qt Quick's own types from here: those are in the `qt-docs` skill.
