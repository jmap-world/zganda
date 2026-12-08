---
name: qt-docs
description: Use when writing or reviewing QML, Qt Quick, Qt Quick Controls, Qt Quick Test or Qt C++ in zganda, when a qmllint warning needs explaining, or when unsure whether a Qt type, property, method or signal exists in the Qt version the repository pins (ZGANDA_QT_VERSION in mise.toml)
---

# Qt documentation at the pinned version

## Overview

`references/ref-docs/qt/` holds the source of qtbase, qtdeclarative and qtdoc at exactly the Qt
version `mise.toml` pins. The `.qdoc` pages and doc comments in it are what doc.qt.io is generated
from, so they answer API questions for our version; memory and the web often describe another one.
Check here before writing Qt code from memory.

## First

- `bun tools/reference.ts check` says whether the copy is current; if it is missing or stale, run
  `just reference` (about two minutes).
- `references/` is git-ignored, so a search from the repository root skips it. Always give the
  search a path inside `references/ref-docs/qt/`.

## Layout

| Path under `references/ref-docs/qt/` | Holds |
| --- | --- |
| `qtdeclarative/src/qml/` | QML language, engine, `Qt.*` global functions (`qml/qqmlbuiltinfunctions.cpp`) |
| `qtdeclarative/src/qml/doc/src/` | QML reference (`qmllanguageref/`), C++ integration (`cppintegration/`), qmllint warnings (`qmllint/`) |
| `qtdeclarative/src/quick/` | Qt Quick types (singletons such as `Color` in `util/`); guides in `doc/src/`, best practices in `doc/src/guidelines/` |
| `qtdeclarative/src/quickcontrols/`, `quicktemplates/`, `quicklayouts/`, `qmltest/`, `qmlmodels/` | Controls, their templates, layouts, Qt Quick Test, models (`SortFilterProxyModel` in `qmlmodels/sfpm/`) |
| `qtdeclarative/examples/` | Examples, by module |
| `qtbase/src/{corelib,gui,widgets}/` | C++ classes; `doc/src/` beside each |
| `qtdoc/doc/src/whatsnew/whatsnew6NN.qdoc` | What each Qt release added or changed |

## Searching

Paths here are relative to the repository root; patterns are ripgrep's. Search for qdoc commands, not for the name alone: the name finds hundreds of uses, the command
finds the one definition.

| To find | Search for |
| --- | --- |
| A QML type and its file | `\\qmltype Color\b` |
| Every property, method, signal and enum of it | `\\qml(property\|method\|signal\|enum) .*\bListView::` (names may carry a module, `QtQuick::ListView::`) |
| A C++ class or function | `\\class QString\b`, `\\fn .*QString::arg` |
| What is new in our version | `\\since 6\.12` in the area's directory; the release's `whatsnew` page is a summary and can miss members |
| Whether QML can create it | `QML_ELEMENT`/`QML_NAMED_ELEMENT` in its `_p.h`, against `QML_UNCREATABLE`, `QML_ANONYMOUS`, `QML_SINGLETON` |
| A qmllint warning | its category name in `qtdeclarative/src/qml/doc/src/qmllint/` |

Example: `rg -n '\\qml(property|method|signal|enum) .*\bColor::' references/ref-docs/qt/qtdeclarative/src`

## Common mistakes

- Writing an idiom remembered from an older Qt when our version has a direct API. Before writing a
  helper, search the `whatsnew` pages and `\since` for the area.
- Guessing a source path or reading a private header to infer the API. The qdoc comment states it.
- Taking Kirigami's API from here: Kirigami and the other KDE libraries are in the `kde-docs` skill.
