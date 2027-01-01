---
name: searching-kde-docs
description: Use when writing or reviewing QML that uses Kirigami, Kirigami Addons (FormCard and the rest) or another KDE Framework (ki18n, KCoreAddons, KConfig, KIconThemes, qqc2-desktop-style), before opening or downloading any page or source file of one from invent.kde.org, GitHub, api.kde.org or develop.kde.org, when packaging for Flatpak, Windows or Android the way KDE does, when choosing i18n context markers, or when wording, capitalising or laying out anything the user sees, which the KDE Human Interface Guidelines govern
---

# Searching the KDE libraries and HIG at the pinned versions

## Overview

`references/ref-docs/kde/` holds the source of every library in `references/kde.toml` (except
Breeze's icons) at the pinned version, and a checkout of KDE's developer site with the Human
Interface Guidelines, the Kirigami and Rust tutorials and the pages on applications and packaging.
The libraries' qdoc comments document the API. Check here before writing Kirigami or KDE code, or
user-visible text, from memory.

The libraries' trees are whole, CMake files included, with the paths they have upstream:
`invent.kde.org/frameworks/kio/-/raw/v<version>/src/kioworkers/trash/CMakeLists.txt` is
`references/ref-docs/kde/kio/src/kioworkers/trash/CMakeLists.txt`. Only `src/3rdparty/`, `tests/`
and `po/` are left out. Fetch `master` only to see what changed after our version.

## First

- `bun tools/reference.ts check` says whether the copy is current; if it is missing or stale, run
  `just reference`. In a git worktree without the copies, read the main checkout's: its path is
  the first line of `git worktree list`.
- `references/` is git-ignored, so a search from the repository root skips it. Always give the
  search a path inside `references/ref-docs/kde/`.
- Paths in the tables are relative to `references/ref-docs/kde/`; patterns are ripgrep's.
- A library's version is the `version` of the `[[package]]` whose `name` is that library in
  `references/kde.toml`; match the `name`, since entries differ (`kirigami-addons` has its own).

## Layout

| Path | Holds |
| --- | --- |
| `kirigami/src/controls/` | Pages, `ApplicationWindow`, drawers, `Action`, `AboutPage`, `SearchField` |
| `kirigami/src/templates/` | The base and qdoc of some controls (`InlineMessage`) |
| `kirigami/src/{delegates,dialogs,layouts,platform,primitives}/` | List delegates, dialogs, `FormLayout`, `Theme`/`Units`/`ColorUtils`, icons and separators |
| `kirigami-addons/src/{formcard,components,delegates,settings,dateandtime,tableview}/` | Kirigami Addons |
| `ki18n/docs/programmers-guide.md` | `i18n`/`i18nc`; under "User Interface Markers", a table of each major marker (`@action`, `@option`, `@info`) and its subcues (`:button`, `:check`, `:tooltip`); semantic markup |
| `kcoreaddons/src/lib/kaboutdata.h` | `KAboutData`, the shape of `AboutPage.aboutData` |
| `qqc2-desktop-style/org.kde.desktop/` | How the desktop style draws each control |
| `develop-kde-org/content/hig/` | Human Interface Guidelines: `text_and_labels.md`, `accessibility.md`, `layout_and_nav.md` and more |
| `develop-kde-org/content/docs/getting-started/kirigami/` | The Kirigami tutorial, `setup-rust/` among it |
| `develop-kde-org/content/docs/getting-started/rust/` | KDE applications in Rust: a first application, its Flatpak, Rust beside C++, and binding a KDE library |
| `develop-kde-org/content/docs/packaging/` | Packaging for Flatpak, Windows, Android and Plasma Mobile |
| `develop-kde-org/content/docs/apps/` | Extending and testing KDE's applications; `tests/appium/` drives an interface through accessibility |

## Searching

| To find | Search for |
| --- | --- |
| A QML type and its file | `\\qmltype InlineMessage\b` |
| Every property, method, signal and enum of it | `\\qml(property\|method\|signal\|enum) .*\bAboutPage::` |
| What our version added | `\\since 6\.NN` (Kirigami, Frameworks) or `\\since 1\.NN` (Addons), with the minor version of that library's entry |
| A C++ class | `\\class KAboutData\b` |
| A HIG rule | a plain word (`ellipsis`, `title case`, `tooltip`) in `develop-kde-org/content/hig/` |

Example, from the repository root:
`rg -n '\\qml(property|method|signal|enum) .*\bAboutPage::' references/ref-docs/kde/kirigami/src`

## Common mistakes

- Choosing context markers or markup from memory: the table under "User Interface Markers" in
  `ki18n/docs/programmers-guide.md` gives each marker and the control it belongs to.
- Hand-building a component Kirigami or Addons already has; list `kirigami/src/controls/` and
  `kirigami-addons/src/` first. Kirigami comes before Addons, Addons before our own.
- Treating the HIG as versioned with the Frameworks: it is the developer site at the commit in
  `references/pins.toml`, moved by Renovate.
- Looking for the site's pictures: the copy of the site holds its text and examples only.
- Taking Qt Quick's own types from here: those are in `searching-qt-docs`.
