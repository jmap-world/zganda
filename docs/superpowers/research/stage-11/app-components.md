# `kirigami-app-components`: can it carry the actions, palette and shortcut page?

Read 2027-01-02. Source: a clone of <https://invent.kde.org/libraries/kirigami-app-components> at
tag `v1.1.1` (`10f9863`), and its `master` (`f5fc86e`, 2027-01-01). **Ran** means built and run in
KDE's SDK 6.12 (commit `8d224b9…`) on Linux arm64, offscreen. **Read** means source or web only.
Nothing was run on macOS or Windows.

## Verdict

- **Linux:** viable. It builds in seconds against the SDK, its tests pass, and a bare `J` records
  and saves (ran).
- **macOS and Windows:** nothing read blocks it, and a static build works on Linux, but it is not
  demonstrated. `zganda-platform` would have to add the library and KItemModels.
- **Release 1.1.1 is not usable as it stands for the palette.** Enter does not run the chosen
  action, and in a second window the palette runs the first window's action (both ran). Both are
  fixed on `master`, in no release.

Three largest risks:

1. **Young, outside Frameworks, no stability promise.** The latest release has the two faults above;
   2,300 lines were added to `master` in two months.
2. **It owns the stored shortcuts.** It writes them to the application's KConfig file, only when
   the program ends (ran), with no way to keep them in our store.
3. **A new build on every platform,** kept at one version in two places (`zganda-platform` and the
   Linux module). Upstream CI has no macOS job.

**My pick: way 3,** on two conditions: the developer accepts shortcuts living in a KConfig file
outside the store, and the fixes on `master` are in what we build (a newer release, or backports).
The deciding fact: way 1 is dearer than assumed, because **no public QML key recorder exists** in
what we ship (section 7). If the first condition is refused, take way 1.

## 1. Standing

**Releases** (<https://download.kde.org/stable/kirigami-app-components/>, signed tarballs):
1.0.0 2026-05-14, 1.0.1 2026-07-14, 1.0.2 2026-07-28, 1.1.0 2026-10-02, 1.1.1 2026-10-06. No
release schedule found. `master` is 48 commits past 1.1.1, mostly translations.

**Activity** (`git log`): 69 commits since 2026-07-02, 40 of them by the translation script; 29 by
nine people (Marco Martin 12, Eike Hein 7). Of 197 commits in all, 109 are Martin's. Martin is the
maintainer (`REUSE.toml`, default bug assignee).

**Open** (GitLab and Bugzilla APIs):

- Issues, 3 of 10: #1 "KDE Review Request", #8 "ReportBug action can go to wrong URL", #10 "Edit
  <appname>" shows as "Edit %1".
- Merge requests, 4: !12 and !35 drafts, !30 (the `%1` label), !34 (an inverted check in
  `IconGroup::setSource`, and an uninitialised pointer for actions made from C++).
- Bugzilla: 2 reports, both resolved.

**Stability:** no API or ABI promise in `README.md` or `metainfo.yaml`. `SOVERSION 6`. The author:
the "standalone release … with a single module inside for testing purposes", the target being
Frameworks "with all the stability promises and quality constraints of Frameworks"
(<https://notmart.org/blog/2026/05/kirigami-app-components/>). So there is none today.

**Into Frameworks:** Martin asked on 2026-08-28
(<https://www.mail-archive.com/kde-core-devel@kde.org/msg25224.html>). Aleix Pol answered +1 "in
general", wanting a plan to phase out Kirigami Addons
(<https://www.mail-archive.com/kde-core-devel@kde.org/msg25225.html>). Martin: pieces of Addons
migrate case by case, and are slowly marked deprecated
(<https://www.mail-archive.com/kde-core-devel@kde.org/msg25226.html>). I found no later message and
no date. The review issue #1 is still open.

**Licences** (`LICENSES/`): LGPL-2.1-or-later for the code, some files LGPL-2.0-or-later or
`LicenseRef-KDE-Accepted-LGPL`; BSD-3-Clause, CC0-1.0, FSFAP for build files and texts.

**Applications** (their `CMakeLists.txt` and QML on invent.kde.org):

| Application | Released use (Gear v26.12.0) | What it uses |
| --- | --- | --- |
| NeoChat | yes, needs ≥ 1.0.0 | `ActionCollectionManager`, its palette and editor |
| Koko | yes, needs ≥ 1.1 | 20 actions with single letters (`I`, `T`, `F`, `Space`); `ShortcutsEditor` with `allowModifierlessShortcuts: true` |
| KeepSecret | yes | palette and editor through the manager's actions |

Tokodon, Merkuro, Kasts, Itinerary, Elisa, Marknote, Haruna, Kaidan, Drawy, Ghostwriter, Kalk,
KClock, KWeather, Discover and a dozen more showed no use in their top-level `CMakeLists.txt` on
the default branch. That is not a full code search (the search API needs a login), so a use only
on a topic branch or found only in QML would be missed.

**Packaging** (<https://repology.org/project/kirigami-app-components/versions>): 1.1.1 in Alpine,
Arch, Fedora 44 and 45, Gentoo, FreeBSD, OpenBSD, NixOS 26.11, Mageia, Manjaro, Void, Solus,
Slackware current, KDE neon and others; 1.0.2 in EPEL 10 and AOSC. No Debian or Ubuntu entry, and
no Homebrew or MSYS2. No download or install figures exist that I found. Invent project: 0 stars,
6 forks.

**KDE's Flatpak runtime:** not in `org.kde.Sdk.json.in` on the default branch (`qt6.11`) or on
`qt6.12` (<https://invent.kde.org/packaging/flatpak-kde-runtime>); no `qt6.13` or `master` branch;
no merge request found for "app-components". Both manifests carry `kitemmodels` and
`kirigami-addons`. No plan found.

## 2. What it needs

| Need | 1.1.1 asks | We have |
| --- | --- | --- |
| CMake / C++ | 3.16 / C++23 | met; C++23 under MSVC 19.52 not tried |
| Qt (Core, Qml, Quick, QuickControls2, Widgets) | ≥ 6.5 | 6.12.1 |
| ECM | ≥ 6.20 | 6.33 |
| KF6 Config, GuiAddons, I18n, Kirigami | ≥ 6.29 | 6.33 |
| KItemModels (QML import at run time; in CMake on `master`) | any | in the SDK; **not in the macOS variant** |
| KCoreAddons QML, Addons `formcard` | only `ActionCollectionManager` | in the variant |

The macOS variant under `build/platform/` has no `libKF6ItemModels` and no `org/kde/kitemmodels`
(looked); `docs/REGISTER.md` already records the gap.

**Static:** `-DBUILD_SHARED_LIBS=OFF` configures, builds and installs
`libKirigamiActionCollection.a`, `libKirigamiActionCollectionplugin.a` and the resource objects;
the module uses `GENERATE_PLUGIN_SOURCE`, as Kirigami does (ran). Two faults:

- Its own test program fails to link (`-lKirigamiPolyfillplugin` not found), since it expects a
  static Kirigami, which the SDK has not. Use `-DBUILD_TESTING=OFF`.
- The installed `KF6KirigamiAppComponentsConfig.cmake` finds only Qt6Core and ECM. A consumer of
  the static build fails to configure until it has itself found Qt6 QuickControls2 and KF6 Config,
  GuiAddons and I18n; then it links (ran, with a small consumer). Our probe must find them first.

## 3. What it gives (1.1.1 unless said)

**Declaration.** Once, in QML:

```qml
AC.ActionCollection {
    name: "…mail"; text: i18n("Mail")
    AC.ActionData { name: "archive"; text: i18n("Archive"); icon.name: "…"; defaultShortcut: "A" }
}
Kirigami.Action {
    AC.ActionCollection.collection: "…mail"; AC.ActionCollection.action: "archive"
    onTriggered: …
}
```

`ActionData` is a `QAction`: `text`, `icon`, `toolTip`, `checkable`, `actionGroup`, plus `name`,
`defaultShortcut`, `defaultAlternateShortcut`, `data`, `action`. `StandardActionData` fills these
from `KStandardActions`. No C++ is subclassed or registered, and no singleton is provided by the
application. My probe used `ShortcutsEditor` and `ActionsExplorer` with no
`ActionCollectionManager` (ran).

**Menu bar, toolbar, context menu.** The library offers nothing for them. The `Kirigami.Action`
instance takes text, icon, checkable and the shortcut from the `ActionData`
(`kirigami/src/controls/Action.qml`, `fromQAction`; the alternate gets its own `Shortcut`), and is
placed in menus and toolbars as any action. So one instance per action per window, reused; two
instances with one shortcut in one window would be ambiguous to Qt (read).

**Multi-window.** Collections are global to the process; a second declaration of a name aborts
(`qFatal`, read). Declare them once, outside the windows. In 1.1.1 the palette triggers
`actionInstances[0]` (ran: second window fired the first's). `master` d95f15e filters by window.

**Palette** (`ActionsExplorer.qml`, a `Kirigami.SearchDialog`):

- Case-insensitive substring of the action's text only; `&` mnemonics are matched until `master`.
- Lists only actions that have a live, visible, enabled instance. Unloaded pages do not appear.
- **Order: collections by internal name, then declaration order.** Its proxy sets `sortRole` but
  rows came out unsorted on 1.1.1 and `master` (ran). Not alphabetical, and no recent use. There is
  no property or hook for ranking.
- Enter does nothing (ran): `accepted` is unhandled. Fixed by `master` 486242b.
- "No results found" uses domain `kirigami-actioncollection`; the catalogues are
  `kirigami-app-components`, so it stays English, on `master` too (read).
- **Replaceable:** it is a separate type, and `AC.ActionModel` is public QML (roles `display`,
  `actionDescription`, `actionInstances`, `actionCollection`, `shortcut`, `alternateShortcut`). A
  palette of ours can sit on it. Ranking by recent use needs our own model, since KItemModels'
  proxy sorts by a role only.
- It knows actions only: a palette that also jumps to folders or messages is ours in any case.

**Shortcut editor** (`ShortcutsEditor.qml`, a page):

- Sections by collection; a filter on names (ran: 2 rows to 1). `master` also searches keys.
- A primary and one alternate; each a recorder with "Default" and custom choices and a clear
  button. The dialog's Reset only drops unsaved changes; the page's Reset drops all unsaved ones.
  "Default" is how one returns to the shipped key. Save applies.
- **Bare letters:** `allowModifierlessShortcuts: true` recorded `J` and saved `Shortcut=J` (ran).
- Conflicts: the application's own saved shortcuts (pending ones are not seen), KDE's standard
  shortcuts, and on Windows an F12 message. Global shortcuts are never checked, since
  `HAVE_KGLOBALACCEL` is not defined by the build. In 1.1.1 the standard-shortcut prompt asks
  whether to use it "as a global shortcut"; `master` d0056ad drops that check (read).
- It lists every declared action, including ones with no instance.

**Storage** (`actiondata.cpp`): `KSharedConfig::openConfig()`, the application's `<name>rc`, group
`[Shortcuts][<collection>][<action>]`, keys `Shortcut` and `AlternateShortcut`, removed when equal
to the default. Written on the GUI thread. The library never calls `sync()`. In the probe, the
file did not exist about a second after Save and did after exit (ran). A crash loses the change.
The file name and place cannot be chosen, and there is no read or write hook.

**Keyboard** (read): Ctrl+Alt+I for the palette (if the manager or we declare it); Escape, Up,
Down, Page keys from `SearchDialog`. The editor's rows are `ItemDelegate`s, `currentIndex: -1`;
keyboard traversal of it was not tested.

**Accessibility** (read, no assistive technology used):

- Palette rows are named by `text`; the shortcut labels are separate texts, not part of the name.
- Editor rows have the name and, as description, the primary shortcut as saved, not the alternate
  or a pending one.
- The record button's name is the key sequence, its description the instruction; nothing ties it
  to the "Shortcut:" or "Alternative:" label.

**Right-to-left** (read): no mirroring code of its own; layouts mirror; the clear icon follows
`layoutDirection`. Catalogues include Arabic and Hebrew. Not tested.

**i18n:** strings go through KI18n, with the one wrong domain above. Our own texts are our
`i18n`. Shortcuts show in native form, as Qt converts them.

**Size, as a measure of what way 1 would write** (lines, comments included):

| Part | QML | C++ |
| --- | --- | --- |
| Palette (`ActionsExplorer` + `ActionModel`) | 115 | 398 |
| Editor (`ShortcutsEditor`, `KeySequenceItem`, recorder helper) | 520 | 356 |
| Declaration, attachment and storage (`actiondata`, collections, standard) | — | about 2,000 |

## 4. Fit with the architecture

Fits:

- Actions declared in QML, with their words in `i18n`; `onTriggered` posts an event.
- No application subclass, no shim code, no registration call, no singleton to supply.
- Uses KDE's own route (P13), and `Kirigami.Action` as we would anyway.

Cuts across (`ARCHITECTURE.md` §12, §13):

- **State:** the shortcuts are a user setting held by a library in a file, not by the core or the
  store. Stage 13 makes settings "local-only data" in the database, and P6 wants one place. The
  core cannot see or migrate them, and `zganda-cli` would have to read KConfig.
- **"QML … performs no I/O":** the module reads and writes a file from the GUI thread.
- **Static actions only:** `ActionData` is declared in QML or made from C++. "Move to <folder>" per
  mailbox stays outside it.
- `ActionCollectionManager` should not be used: it adds ReportBug (bugs.kde.org) and Donate
  (kde.org) entries, needs one `PageRow`, and brings KCoreAddons and Addons about pages.
- `checked` is on the shared `ActionData`, so it is the same in every window (read).
- Not checked: whether our `qmllint` settings accept the attached properties.

## 5. The Linux cost

- **Build:** one CMake project inside the SDK, installed into a prefix under `build/`, with
  `-DBUILD_TESTING=OFF`. `just platform` would gain a step that fetches the pinned tarball, checks
  its hash (and KDE's signature), and builds it; CI needs the same and a cache key.
- **Finding it:** `CMAKE_PREFIX_PATH` for any CMake use. `crates/shell/build.rs` gives the program
  one QML directory, Qt's (`ZGANDA_SHELL_QT_QML`); it needs the prefix's `lib/qml` as a second
  import path, and `qmllint` and the QML tests the same. The installed plugin carries a `RUNPATH`
  to the prefix's `lib` (looked), so no `LD_LIBRARY_PATH`.
- **Pin:** version and SHA-256 in `platform.toml`, equal to the variant's on macOS and Windows,
  with a check that they agree. Renovate: a regex manager with `git-tags` on the invent
  repository, plus the hash rewritten by a post-upgrade task, as the corpus pin does now. No KDE
  library version is moved by Renovate here today.
- **Packaging:** what KDE's applications do is a module in their Flatpak manifest. NeoChat's:
  <https://invent.kde.org/network/neochat/-/blob/master/.flatpak-manifest.json> (module
  `kirigami-app-components`, `cmake-ninja`, `-DBUILD_TESTING=OFF`, git source). Koko and
  KeepSecret do the same. Ours would name a tarball and hash.

## 6. The build trial

All in `~/kac-trial` on `zganda-linux`, outside `~/zganda`; it is still there (about 260 MB).
Commands were run by `orb -m zganda-linux bash -lc …`, and inside the SDK by
`flatpak run --user --devel --filesystem=home --command=bash org.kde.Sdk//6.12 <script>`, not
through `tools/sdk.ts`.

```sh
git clone --branch v1.1.1 --depth 1 https://invent.kde.org/libraries/kirigami-app-components.git src
cmake -S src -B build-shared -G Ninja -DCMAKE_BUILD_TYPE=Debug -DBUILD_SHARED_LIBS=ON \
      -DBUILD_TESTING=ON -DCMAKE_INSTALL_PREFIX=$HOME/kac-trial/prefix-shared
cmake --build build-shared
QT_QPA_PLATFORM=offscreen ctest --test-dir build-shared --output-on-failure
cmake --install build-shared
```

| Build | Result |
| --- | --- |
| 1.1.1 shared | built with no compiler warning; 1 test file, 7 checks, all pass; installs |
| 1.1.1 static (`OFF`) | libraries build and install; test program fails to link (section 2) |
| `master` shared | built in 8 s; 3 test files, 25 checks, all pass; installs |

The clone, both 1.1.1 builds, tests and installs took 12 s together (18 processors).

Probes of mine, run with the built `qmltest` (all assertions about behaviour were read from log
lines):

| Probe | 1.1.1 | `master` |
| --- | --- | --- |
| Type "arc" in the palette, press Return | nothing runs, stays open | action runs, closes |
| Palette in a second window | runs the **first** window's action | runs the second's |
| Editor filter "Reply" | 2 rows to 1 | same |
| Record bare `J`, Save | recorded and saved | same |
| Config file just after Save | absent | not looked |
| Order of `a{Zeta, Alpha}`, `b{Mid}` | Zeta, Alpha, Mid | same |

## 7. Way 1, and the middle ways

**A correction to `prior-art-named.md`:** `org.kde.guiaddons` has **no key recorder** for QML. Its
plugin offers only `ColorUtils`, `SystemInhibitor` and window insets
(`kguiaddons/src/qml/kguiaddonsplugin.cpp`, and the variant's `.qmltypes`).
`KKeySequenceRecorder` is a C++ class. The QML `KeySequenceItem` that wraps it in our variant is
Addons' `org.kde.kirigamiaddons.statefulapp.private`: a private module, which depends on the
delegates module that cannot be imported without KItemModels (read from `qmldir` and the
register; not run).

What way 1 would have us write (sizes are my estimates, not measured):

| Part | Carried by KDE | Ours |
| --- | --- | --- |
| Action table | `Kirigami.Action`, `ActionToolBar`, style's menu items | the declarations, needed in either way; a stable name per action |
| Palette window | `Kirigami.SearchDialog` (search field, arrows, modal, Escape) | delegate with shortcut, `onAccepted`, current-window rule: about 80 lines of QML |
| Palette model and ranking | nothing | a Rust list model, matching and recent-use ranking, its state in the store: 150 to 300 lines with tests |
| Recorder | `KKeySequenceRecorder` (KGuiAddons) | a bridge, probably with a shim entry for the C++ constructor and window: 50 to 150 lines; register entry |
| Shortcut page | Kirigami page, forms, dialogs | list, filter, record, alternate, reset, save: 200 to 350 lines of QML plus a model |
| Conflicts | `KStandardShortcut::find` (KConfigGui) | a declaration in Rust, and the check against our own table |
| Storage | nothing | shortcuts as settings in the store (stage 13); before it, nothing persists at stage 12 |
| Accessibility | controls' own roles | names for rows with their shortcut, label ties for the recorder, tests |

In return: one place for state, ranking as we want it, no new library, no C++ logic beyond the
bridge. The cost is perhaps 600 to 1,000 lines and their tests, and a recorder to keep working on
three platforms.

**Middle way A: the library's actions and editor, a palette of ours.** Sound. It avoids both 1.1.1
palette faults and gives ranking, and keeps the recorder and editor, which are the costly parts.
Our palette reads `AC.ActionModel` or the declarations, filters instances by window, and feeds a
Rust model. It keeps all three risks. With the fixes backported I would start with their palette
and write ours only when recent-use ranking is wanted.

**Middle way B: way 1 now, move when in Frameworks.** Possible but it pays for the recorder and
editor, then throws them away. The move would: rewrite each declaration to `ActionData` plus the
attached property (mechanical if names are kept); move saved overrides from our store into KConfig
once (or persuade upstream to offer a storage hook, which does not exist); delete the recorder
bridge, page and model. No date for Frameworks exists, so "later" cannot be planned.

## Not confirmed

- Anything on macOS or Windows: build, native menu bar, the recorder, glyph display, translation
  loading, VoiceOver and Narrator.
- Behaviour with Orca or AT-SPI, right-to-left, keyboard-only use of the editor.
- A single-letter shortcut with an input method composing.
- Adoption beyond the packaging list; uses on topic branches; a Frameworks date.

## What this means for the stage

- **Where do shortcuts live?** The real choice between the ways. I would accept the KConfig file
  for shortcuts alone, state it in `ARCHITECTURE.md` as an exception to the store, and record the
  loss on a crash in the register.
- **Which build?** 1.1.1 plus backports of `master`'s 486242b and d95f15e (and d0056ad, 477724b,
  f03f550), or the next release if it is out when stage 12 starts. `zganda-platform` needs
  KItemModels and the library before then.
- **Palette order.** The principles should not promise recent-use ranking if we take the library's
  palette; it is unsorted. Say "grouped, in declared order", or plan our own palette.
- **What the document should say either way:** every action is declared once with a stable name;
  the palette, menus and toolbar use that one action; the palette acts on the window it was opened
  in; shortcuts may be single letters and are changed in settings.
