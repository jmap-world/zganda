# Kirigami: fact-finding report

Date of research: 2026-12-07. Scope: reasons for and against adopting KDE's Kirigami in a
GPL-3.0-only desktop mail client (Rust core, QML-only UI, CXX-Qt, Qt >= 6.12, Linux, Windows
and macOS on x64 and arm64, native CI). This report gives evidence only, no verdict.

Conventions. "V" = verified today from a primary source (URL or path given, see the sources
list at the end). "R" = recalled, not re-checked today. "I" = my inference from verified
facts, flagged so it can be challenged. Clones used for source reading (read only, never
built) are in `/private/tmp/claude-501/s/713062087652/scratchpad/dl-kirigami/` (kirigami,
kirigami-addons, qqc2-desktop-style, breeze-icons, all `--depth 1`, then deepened to
12 months of history for contributor counts). Short names such as [S12] point to the
sources list.

## 0. Headline findings (details in the numbered sections)

- Kirigami core is small and easy to build (Tier 1, needs only ECM and Qt, one private Qt
  include). Everything that makes it look and behave "right" off Plasma is in *other* KDE
  libraries (qqc2-desktop-style, KIconThemes, KColorScheme, KI18n ...) that are not in
  Homebrew, have no Windows ARM64 CI and no macOS CI.
- KDE's own Windows guide tells apps to use a `QApplication`, the Breeze `QStyle`, the
  `org.kde.desktop` Qt Quick Controls style and Breeze icons through KIconThemes. That
  pulls in Qt Widgets and about a dozen KDE Frameworks.
- Kirigami is tested against Qt's Basic style only; it ships theme glue for just two
  Qt Quick styles (org.kde.desktop and Material). With Qt's Fusion/macOS/Windows/Fluent
  styles it falls back to a `SystemPalette`-based theme (new in 2026, not exercised by me).
- No macOS CI exists for Kirigami, Kirigami Addons or qqc2-breeze-style. macOS Kirigami apps
  (Kaidan, KDE Connect, Marknote) are built with KDE Craft.
- The org.kde.desktop `MenuBar` is a plain in-window QML row, so Qt 6.8's native macOS
  menu bar is not obviously used (I).
- Accessibility on Windows and macOS is essentially untested by KDE; the KDE HIG names only
  Orca. A 2026 NVDA report on KDE Connect (Kirigami, Qt 6.11.1) showed an unnamed button
  from `Kirigami.OverlayDrawer`.
- Rust route: the official tutorial needs no hand-written C++, but is Linux-only,
  documents cxx-qt 0.8 while the bindings crate already uses 0.10, and `cxx-kde-frameworks`
  is 0.1.0, git-only, Linux-only CI, and lacks `KColorSchemeManager`.
- Feared problems that turned out not to exist: see section 11.2.

## 1. What Kirigami is today

### 1.1 Version, cadence, Qt requirement (V)

- `kirigami/CMakeLists.txt` on master (commit d4f1764, 2026-12-07): `KF_VERSION "6.34.0"`,
  `KF_DEP_VERSION "6.33.0"`, `REQUIRED_QT_VERSION 6.10.0`, `ECM 6.33.0`, `cmake >= 3.30`.
  `[S1]`
- Latest tarballs on download.kde.org: `kirigami-6.32.0.tar.xz` and
  `qqc2-desktop-style-6.32.0.tar.xz`, dated 2026-11-07; directory listing ends at 6.32.
  `[S2]` KDE announced Frameworks 6.32.0 on 13 November 2026 as one of a series of monthly
  releases. `[S3]` The announcements index also lists a "6.24.1" on 26 November 2026, which
  looks like a typo on that page (not investigated).
- Cadence: monthly Frameworks releases. Repology today shows Kirigami 6.32.0 as newest.
  `[S4]`
- KDE Frameworks policy: tested with the last three minor Qt releases; compatibility with
  distribution LTS Qt is best effort; minimum Qt is bumped at the start of each KF cycle.
  `[S5]` The Kirigami and Addons CI images are Qt 6.11 (Linux, static) and Qt 6.12 (Windows
  MSVC 2022 x64: image `windows-msvc2022-qt612`). `[S6]` So a Qt 6.12 floor is above
  Kirigami's minimum and is covered by upstream Windows CI.

### 1.2 Licence (V for the tallies, R for the legal reading)

SPDX tags counted today (non-test source):

| Repository | Main identifiers |
- kirigami / LGPL-2.0-or-later (308 files), LGPL-2.1-only OR LGPL-3.0-only OR KDE-Accepted-LGPL
  (20), LGPL-2.1-or-later (9), 4 GPL-2.0-or-later, BSD, MIT, CC0
- kirigami-addons / LGPL-2.0-or-later (177), LGPL-2.1-or-later (51), BSD-2-Clause (29),
  GPL-2.0-or-later (19), LGPL-2.0-only OR LGPL-3.0-only OR ... (23), MIT
- qqc2-desktop-style / LGPL-3.0-only OR GPL-2.0-or-later (68), LGPL-2.0-or-later (16),
  LGPL-2.1-or-later (7)
- breeze-icons / LGPL-2.0-or-later, LGPL-3.0-only OR KDE-Accepted-LGPL, CC0 (icons themselves
  under LGPL)

- No file is GPL-2.0-only or LGPL-2.1-only without an "or later"/"LGPL-3.0" alternative in
  the sampled trees, so nothing blocks a GPL-3.0-only combined work (R: LGPL-2.0+ and
  LGPL-2.1+ may be used under LGPL-3 or GPL-3; the GPL-2.0-or-later files in Addons are
  usable under GPL-3). Dynamic or static linking is both acceptable for a GPL-3.0-only app
  because the whole app is already GPL and source is available (R). vcpkg's port metadata
  lists the same licence set. `[S7]`
- Qt itself is LGPL-3/GPL-3 for the open-source modules (R).

### 1.3 Tier, category, platforms, dependencies (V)

- `kirigami/metainfo.yaml`: tier 1, type functional, `public_lib: true`, platforms Linux,
  FreeBSD, Android, Windows, macOS, iOS. `[S1]`
- Build dependencies from CMake: ECM; Qt6 Core, Quick, Gui, Svg, QuickControls2,
  Concurrent, ShaderTools; `Qt6::GuiPrivate` (see below); Qt6 DBus only where
  `USE_DBUS` (default on Linux and BSD, off elsewhere); OpenMP optional (palette
  generation). No other KDE Framework. `.kde-ci.yml` confirms only ECM. `[S1]`
- Private Qt API: exactly one include, `QtGui/private/qguiapplication_p.h`, used to ask the
  platform theme for a native menu bar (`Settings::hasPlatformMenuBar`). `[S1]`
  This refutes a fear of heavy private-API coupling in Kirigami itself.
- Kirigami is now split into modules that are separate targets: `KirigamiPlatform`
  (colours, units, device state; no visual items), Primitives, Layouts (ColumnView, C++),
  Templates, Controls, Delegates, Dialogs, Forms. `KF6::KirigamiPlatform` is a separate
  find_package component used by qqc2-desktop-style, qqc2-breeze-style and
  kirigami-app-components. `[S1][S8]`
- Run-time: a Qt Quick Controls style, and a Kirigami "platform plugin" found by name in
  `<libraryPath>/kf6/kirigami/platform` (see 3.2).
- CI coverage of Kirigami itself (`.gitlab-ci.yml`): Linux Qt6, Linux Qt6 "next", Linux
  Qt6 static, Android, Windows Qt6 (x64 MSVC), FreeBSD. No macOS job, no Windows ARM64 job.
  Tests must pass on Linux, FreeBSD and Windows. `[S1][S6]` The tests run with
  `QT_QUICK_CONTROLS_STYLE=Basic;KIRIGAMI_FORCE_STYLE=1`. `[S1]`

### 1.4 Kirigami Addons (V)

- Version 1.16.2, tagged 2026-12-03; 1.16.1 on 2026-11-06, 1.16.0 on 2026-10-29,
  1.15.0 on 2026-10-01 (monthly minor releases). `[S9]` Qt >= 6.10, KF >= 6.27.
- Hard dependencies: Kirigami, KI18n, KConfig, KCoreAddons, KGuiAddons, KColorScheme,
  and, except on iOS, KCrash and KIconThemes; KGlobalAccel on Linux/BSD only.
  Transitively KIconThemes brings KArchive, KWidgetsAddons, Qt Widgets, Qt Svg. `[S10]`
- `metainfo.yaml`: platforms Linux, FreeBSD, Android only (no Windows or macOS listed),
  `release: false`, so it is not a KDE Framework and carries no Frameworks stability
  promise. Windows static CI is commented out; there is a Windows (shared) job, no macOS
  job. `[S10]`
- Components relevant to a mail client (directory listing today): FormCard (about pages,
  settings forms: text, password with zxcvbn strength, combo, switch, date/time, file,
  folder, radio, slider, spin box, collapsible, grid); delegates (RoundedItemDelegate,
  RoundedTreeDelegate, IndicatorItemDelegate, Check/Radio delegates); components (Avatar,
  AvatarButton, Banner, MessageDialog, SearchPopupField, SegmentedButton,
  ConvergentContextMenu, FloatingToolBar, RadioSelector); settings (CategorizedSettings,
  ConfigurationView, shortcut configuration, spellchecking module); tableview
  (KTableView, ListTableView); treeview; dateandtime; onboarding; sounds; actions
  (ActionMenu, ActionMenuBar, CommandBar filter, KirigamiActionCollection); app
  (`KirigamiApp`, `KirigamiAppDefaults`); `StatefulWindow.qml`. `[S10]`
- Stability promise: none stated in README. The README says Addons is "guaranteed to be
  cross-platform" and "should look native with any QtQuick Controls style". `[S10]`
  Marco Martin, April/May 2026: Addons "is a bit more experimental of nature", some
  modules need refactoring before entering Frameworks; the `StatefulApplication` module
  was "based too much on C++" (an app must subclass in C++ and add `QAction`s), so a
  declarative `ActionCollection` module was released in a new library,
  `kirigami-app-components` 1.1.1 (Tier 1, platforms include Windows and macOS), meant to
  move into Frameworks. `[S11][S12]`
- Churn signal: the same author is adding `Kirigami.Form / FormGroup / FormEntry` to
  Kirigami core, to replace the "own separate toolkit" aspect of Addons' FormCard, with a
  style switch (`KDE_KIRIGAMI_FORMS_STYLE=cards`). `[S13]` The `forms/cards`, `flat`,
  `templates` directories are present on master. (V)

## 2. Getting it on each platform

### 2.1 Linux (V from Repology 2026-12-07 `[S4]`)

Kirigami versions in distributions: Arch 6.32.0, Debian 14 and unstable 6.32.0, Debian 13
(stable) 6.13.0, Fedora 44 6.32.0, Fedora 43 6.30.0, openSUSE Tumbleweed 6.32.0,
Alpine edge 6.32.0, Gentoo 6.32.0, FreeBSD 6.32.0, Ubuntu 24.04 5.115.0 (KF5 only),
Ubuntu 25.10 6.17.0, Ubuntu 26.04 LTS 6.24.0, nixpkgs 25.11 stable shows only the KF5
package at 5.116.0 in that listing. Qt 6.12 is not in any long-term-support distribution;
so for a Qt 6.12 floor the app must bundle Qt (Flatpak runtime, AppImage or own packages)
anyway, and bundling Kirigami next to it is the same exercise (I). Flatpak: KDE runtime
contents not checked.

### 2.2 macOS

- Homebrew core (formulae API and `brew info`, today): `extra-cmake-modules` 6.32.0,
  `ki18n` 6.32.0, `karchive`, `kdoctools`, `ktexttemplate`, `threadweaver` (all 6.32.0),
  `qtdeclarative` 6.12.1. There is NO formula for kirigami, kconfig, kcoreaddons,
  kiconthemes, kcolorscheme, kguiaddons, kcrash, sonnet, breeze-icons, qqc2-desktop-style
  or kirigami-addons. `brew search kirigami` finds only `kirimase`. A cask `kde-connect`
  26.08.2 exists. (V)
- Tap `kde-mac/kde` (invent.kde.org/packaging/homebrew-kde): KF5-era only; its Formula
  directory holds `kf5-*` formulae (including `kf5-kirigami2`, `kf5-qqc2-desktop-style`)
  and no `kf6-*`. Last commit 2026-06-19 migrated kdeconnect to the Homebrew cask. (V)
- KDE Craft is the supported route: "Get Involved/development/Mac" page last edited
  2026-11-12; needs macOS 12 or later, Python 3 and Xcode CLT; `craft --package` makes a
  `.dmg`; packaging uses `macdeployqt` (R, from a 2019 Craft blog; behaviour of current
  packager not re-read). `[S14]` KDE CI templates exist for `craft-macos-arm64-qt6` and
  `craft-macos-x86-64-qt6`. `[S6]` Real nightly DMGs exist for arm64 and x86_64
  (Kaidan, KDE Connect, Marknote) on cdn.kde.org. `[S15]`
- Craft's Qt default for desktop was not read; the Qt 6.12 floor may not match Craft's
  binary cache (not verified). Craft blueprint for `qtbase` is in
  `craft-blueprints-kde/libs/qt6`; Android is pinned to 6.11.2 there. (V, partial)

### 2.3 Windows

- KDE's own "Windows Setup" page for Kirigami: needs a Craft blueprint, Breeze `QStyle`
  (`QApplication::setStyle("breeze")`), `org.kde.desktop`, KIconThemes with
  `KIconTheme::initTheme()` before the `QApplication`, and Breeze icons as a Craft
  runtime dependency. `[S16]` The Craft docs warn that the first build "might take more than
  one hour" just downloading dependencies from the Craft cache. `[S17]`
- Craft compiler support: Windows MSVC 2022 x64 (`windows-msvc2022_64-cl`); CI templates
  list `craft-windows-x86-64-qt6`, `craft-windows-mingw64-qt6`, `craft-windows-appx-qt6`
  and no Windows ARM64 template. `[S6]` `CraftCompiler.py` knows an `arm64` architecture
  enum but KDE CDN Windows builds are all `windows-cl-msvc2022-x86_64`. `[S15]`
- Windows ARM64 evidence: KDE bug 488344 "Provide an ARM64 Windows build" (KDE Connect) is
  still open. Krita merge requests to add Windows ARM64 (llvm-mingw) were open in
  December 2025. `[S18]` Nextcloud's December 2026 proposal to add native Windows ARM64 to
  Craft shows a third party patching Craft core (toolchain discovery, `rc.exe`, OpenSSL,
  Python, libffi targets) because it was missing; they report a green build on GitHub's
  `windows-11-arm` runner with Qt 6.11.2 and Visual Studio 2026. `[S19]` MSYS2 packages
  Kirigami 6.32.0 for `clangarm64` (so it compiles for Windows ARM64 with clang). `[S4]` I
  grepped Kirigami, Addons and qqc2-desktop-style for SIMD/asm intrinsics: none (the C file
  `zxcvbn.c` aside), so no architecture-specific code is evident (V).
- vcpkg has ports `kirigami` 6.32.0 (with a patch `fix-static-dependencies.patch`, depends
  only on qtbase/qtdeclarative/qtshadertools/qtsvg and ECM), `ki18n`, `kconfig`,
  `kcoreaddons`, `kiconthemes`, `kcolorscheme`, `kguiaddons`, `kcrash`, `ecm`; no ports for
  `qqc2-desktop-style`, `kirigami-addons`, `breeze-icons`. `[S7]`

### 2.4 Building from source with only CMake, ECM and a Qt from aqtinstall or Homebrew

- Kirigami alone: yes by the README recipe (ECM + Qt dev libraries, `cmake -B build`).
  Needs `Qt6ShaderTools`, `Qt6Svg`, `Qt6Concurrent`, `Qt6GuiPrivate` (aqtinstall's Qt
  includes private headers; Homebrew's too, R). ECM is in Homebrew (6.32.0) and is just
  CMake modules (R). No other KDE library is required. (V from CMake)
- Kirigami plus the polished desktop look: not with ECM alone. qqc2-desktop-style needs
  KConfig, KirigamiPlatform, KIconThemes (Widgets, Svg, KArchive, KWidgetsAddons,
  KColorScheme, KI18n, BreezeIcons), KColorScheme (KConfig, KGuiAddons, KI18n), Sonnet
  (Widgets, Quick), plus Qt Widgets. KI18n wants gettext/libintl and iso-codes (Homebrew has
  both) and Python 3 at build time. Kirigami Addons adds KCoreAddons, KCrash. So about 13
  Frameworks (ECM, KConfig, KCoreAddons, KGuiAddons, KColorScheme, KI18n, KCrash,
  KIconThemes, KArchive, KWidgetsAddons, Sonnet, BreezeIcons, KirigamiPlatform) beyond
  Kirigami. (V from the CMake files read today `[S8]`)
- Time and fragility: not measured. Craft on a cold cache takes over an hour per KDE's own
  docs (V). A hand-rolled CI chain for ~15 KDE libraries is possible (vcpkg has most of
  them) but nothing documents it end to end for macOS or Windows ARM64. Brittleness points
  seen in the sources: Kirigami builds with `NO_CACHEGEN` off Android because "on Windows
  Kirigami apparently adds too many sources so ... command line length limits" and a
  qmlcachegen bug on Qt 6.7.2 (bug 488326). `[S1]`

### 2.5 Static linking

- Option exists: `BUILD_SHARED_LIBS=OFF` (Kirigami defines `KIRIGAMI_BUILD_TYPE_STATIC`,
  `QT_STATICPLUGIN`; static QML root is the Qt resource tree; platform plugin found via
  `QPluginLoader::staticInstances()`; `org.kde.breeze` is an optional import). `[S1]`
- Evidence of working: Volker Krause (Oct 2024): Alligator builds and runs against a static
  Qt after ~50 merge requests; Linux only; "yet to reproduce on Android". `[S20]` CI jobs
  `linux-qt6-static` (Qt 6.11 static image) exist for Kirigami, Addons, qqc2-breeze-style.
  `[S6]` vcpkg carries a static patch. `[S7]` Addons has a commented-out `windows-static`
  job. No macOS static CI. The Rust tutorial's Cargo.toml notes
  `link_qt_object_files` "is required for statically linking Qt 6". `[S21]`
- Known problems: static builds silently drop initialisers unless object libraries are
  installed and imported (`qt6_import_qml_plugins`, ECM `ecm_finalize_qml_module`); an
  October 2024 MR fixed Kirigami's CMake config being generated too early for static
  consumers. `[S20]` Kirigami `StyleSelector` forces QRC root when static. (V)

## 3. Styles and look

### 3.1 Which styles exist and which does Kirigami support (V)

- Qt 6.12 documented styles: Basic, Fusion, Imagine, macOS (native-looking), iOS,
  Material, Universal, Windows (native-looking), FluentWinUI3 (runs on all platforms).
  Defaults: macOS style on macOS, Windows style on Windows, Fusion on Linux. `[S22]`
- Kirigami source ships `styles/Material/Theme.qml` (plus a few Material QML overrides) and
  `styles/org.kde.desktop/Theme.qml` only. Style lookup chain is
  `[current style, org.kde.desktop.plasma, org.kde.desktop]` on desktop. `[S1]`
- Kirigami template `main.cpp` sets `org.kde.desktop` (QApplication) on desktop and
  `org.kde.breeze` on Android (QGuiApplication). `[S1]`
- Kirigami's tests run with the Basic style. `[S1]` Nate Graham
  (Dec 2024): KDE developers "often aren't tested extensively or at all" with the upstream
  styles; many apps hard-require Breeze for that reason. `[S23]` Herzenschein (Sep 2025):
  apps "sorta-enforce" Breeze outside Plasma, overridable. `[S23]`
- "Ron" (Sep 2025) reported that `Kirigami.Theme` does not work with Qt's Material, macOS,
  Windows, FluentWinUI3 styles, so a portable Kirigami app is not achievable and docs
  over-promise. `[S23]` Counter-evidence in current source: `styles/org.kde.desktop/Theme.qml`
  (last changed 2026-11-17) maps all Kirigami colours to a `SystemPalette` (so system light
  or dark and `palette.highlight` accent are followed under any style that has no
  Kirigami plugin), with hard-coded status colours and no distinct Header, Tooltip or
  Complementary colour sets. I did not run it. `[S1]`

### 3.2 org.kde.desktop (qqc2-desktop-style): what it needs (V)

- Paints controls through the application's `QStyle` (2242-line `kquickstyleitem.cpp`),
  needs `QApplication` (README: "the application must be a QApplication rather than a
  QGuiApplication") and links Qt Widgets; Tier 3, platforms Linux, FreeBSD, Windows, macOS;
  CI requires passing tests on Linux, FreeBSD, Windows. `[S8]`
- On Windows/macOS the QStyle that is used is whatever the app sets: KDE's tutorial uses
  Breeze (`KStyleManager`/`QApplication::setStyle("breeze")`). Kirigami Addons'
  `KirigamiAppDefaults` reads `widgetStyle` from kdeglobals and falls back to `breeze`;
  also calls `KColorSchemeManager::instance()` ("Needed when not running with the Plasma
  QPlatformTheme to ensure colours get initialised"), `KIconTheme::initTheme()`,
  `QIcon::setFallbackThemeName("breeze")`, enables `QSurfaceFormat::ResetNotification`,
  attaches the parent console on Windows. `[S10]`
- Mixed-quality evidence of the QStyle approach: open bugs such as "Window background not
  taken from QStyle" (490133), "Combobox popups drawn in old visual style" (446479); 49
  open qqc2-desktop-style bugs total, 47 Linux. `[S24]`
- `qqc2-breeze-style` (org.kde.breeze): pure Qt Quick plus Kirigami, no Qt Widgets/QStyle;
  Plasma-released (v6.8.4), Qt >= 6.11.0, CI on Linux, FreeBSD, Android only; README
  claims performance "competitive with Qt Fusion and Material". `[S25]` It still requires
  KIconThemes in CMake. (V)
- `Union` (style engine, Tier 2 in metadata, Windows and macOS listed as platforms, needs a
  Rust CSS parser crate wrapper, Qt >= 6.9): first public preview in Plasma 6.7
  (June 2026), opt-in only, Qt Widgets output still in progress, "tech preview" status
  with hope to be core in Plasma 6.8; has a Kirigami platform theme (WIP). `[S26][S27]`

### 3.3 How the platform plugin works off Plasma (V)

- Kirigami's `PlatformTheme` attached property loads a plugin whose file name contains the
  Qt Quick style name from `<libraryPath>/kf6/kirigami/platform`; none found gives a
  `BasicTheme`. `[S1]` The `org.kde.desktop` plugin (in qqc2-desktop-style) builds colours
  from `KColorScheme`, fonts from `QApplication`, units from font metrics. `[S8]`
- Dark mode: `KColorSchemeManager` (KColorScheme framework) off Plasma applies Breeze or
  Breeze Dark according to `QStyleHints::colorScheme()` and reacts to
  `colorSchemeChanged`; under high-contrast preference it returns an empty id (falls back
  to the platform palette, I). I found no handling of the OS accent colour in
  `KColorSchemeManager` or `KColorScheme` sources. `[S28]` So colours are Breeze palettes,
  not Windows/macOS accent colours (V for code, I for observable behaviour).
- Icons off Linux: `kirigami_package_breeze_icons` (macro) returns immediately unless
  Android. With no theme and no `XDG_CURRENT_DESKTOP`, Kirigami sets the search path to
  its own `breeze-internal` directory; otherwise it appends a fallback path. On Windows and
  macOS KDE tells apps to ship Breeze via KIconThemes plus Breeze icons (Craft
  handles bundling). `breeze-icons` has an option `BINARY_ICONS_RESOURCE` for an `.rcc`.
  `Kirigami.Icon` has its own scene-graph node and texture cache and honours `isMask` for
  symbolic recolouring. `[S1][S16][S29]`

### 3.4 What a Kirigami app looks like on Windows and macOS

- KDE's own screenshots (apps.kde.org, NeoChat on Windows): Windows system title bar,
  Breeze-style flat controls, Breeze-like header bar, Segoe-like font; no Fluent or
  Windows 11 control look. (V, image viewed: `NeoChat-Windows-Timeline.png`.) `[S30]`
- User reports about native feel: forum threads "We need your thoughts on Kirigami"
  (2023, "too different, too unusual, too mobile-focused"), "Kirigami doesn't adhere to
  platform styles. It should" (2024-12 to 2025-09, mostly Android; Ron's detailed
  critique). `[S23][S31]` Open app-level bugs with Windows/macOS styling: KDE Connect
  522441 "White text on light-gray buttons", 507158 "colour scheme for the interactives is
  incorrect", 529032 "System tray icon context menu doesn't follow Windows theme", 468158
  macOS "Missing letters in GUI", Marknote 488696 macOS "UI buttons are not legible",
  Elisa 509116 checkbox of dark/white variants. `[S32]`
- Qt 6.10 made Qt's *built-in* styles follow platform high-contrast settings. `[S33]` I
  found nothing equivalent in org.kde.desktop, but KColorSchemeManager does read the
  contrast preference (I: org.kde.desktop on Windows may not honour Windows high contrast
  as Qt's Windows style does).

## 4. Real applications on Windows and macOS (V, apps.kde.org and CDN, 2026-12-07)

apps.kde.org lists, as Windows apps: Elisa, Kaidan, Kasts, KDE Connect, Kdenlive, Kontact,
Merkuro (Calendar), NeoChat, Tokodon, Haruna, Marknote, Drawy, KAIChat and others; as macOS
apps: Kaidan, KDE Connect, Kdenlive, Kate, Marknote, Drawy, KAIChat, Glaxnimate and others.
NeoChat, Tokodon, Elisa, Merkuro and Kasts are not listed for macOS. `[S34]`

| App | Windows | macOS | Notes |
- NeoChat 26.08.3 (2026-11-05) / MS Store badge (id 9PNXWVNRC29H), nightly `.exe` and `.appx`,
  x86_64 MSVC 2022 (182 MB exe) / none / 4 open Windows bugs (tray broken 501837, store package
  outdated 526516, image paste 473929)
| Tokodon | nightly exe | none | 57 open bugs, none Windows-tagged |
- Kaidan / nightly exe 108 MB / arm64 and x86_64 DMGs (91 MB arm64, 2026-11-29) / changelog: "Use
  breeze theme on macOS", "requires KIconThemes (for Windows)"; own bug tracker
- KDE Connect 26.08.x / MS Store, exe, appx (x86_64) / arm64 and x86_64 / 117 Windows and 21 macOS
  open bugs, mostly daemon, some UI; ARM64 build request open (488344); NVDA a11y bug 526978 fixed
  2026-10-24
- Marknote / nightly exe / arm64 and x86_64 / macOS "buttons not legible" 488696; winget install
  fails 527028
- Elisa, Kasts, Merkuro Calendar / releases on Windows / none / Kasts 527360: Windows Smart App
  Control blocks unsigned DLLs; Elisa HiDPI multi-monitor 447837
| Kube | none known | none | see below |
| Merkuro Mail | none | none | see below |

Sizes (installer bytes) are a weak signal of Craft bundle overhead (Qt, KF, Breeze icons):
Marknote 91 MB, KDE Connect 92 MB, Kaidan 108 MB. (V, CDN listings.)

### 4.1 Mail clients

- Merkuro Mail: apps.kde.org page says "currently in beta. For now, it only allows you to
  read your emails"; Carl Schwan, Nov 2025: "really backbone ... a mail client is a big
  undertaking and we are only making some slow progress." Account setup is delegated to
  KMail/Akonadi. Code is active: 68 non-translation commits since June 2025, including a
  threaded vs non-threaded delegate and accessibility label work in December 2026. It is
  built on Akonadi, not a standalone store. `[S35]`
- Kube (Sink): invent.kde.org/pim/kube shows 2 non-translation commits since June 2025
  (last 2025-10-26); effectively dormant. README is Qt5-era. Kube is GPLv2+. Whether it
  used Kirigami components: R (I recall own QML controls with Kirigami theme only). The
  Kube bugzilla product has zero bugs. `[S35]`
- Lesson from KDE's own PIM: the mail stack is delivered by Akonadi/KMail in Qt Widgets
  (Kontact is listed on Windows); no production Kirigami mail client exists in KDE.

## 5. Desktop fitness

- Docs: the Kirigami tutorial defines a convergent app as one that adapts to a desktop
  with mouse and keyboard or a phone; README claims "look and feel great on Plasma Mobile,
  Desktop Linux, Android, MacOS, and Windows". The HIG says following it gives an app "that
  feels at home when run in KDE Plasma, and works well outside of it". `[S36][S1]`
  KDE's Qt Desktop Days talk "Kirigami: convergence with Desktop as first-class" exists
  (title only read). `[S37]`
- Multi-window: nothing prevents several `Kirigami.ApplicationWindow` instances;
  NeoChat has opened rooms in new windows since 1.1.0 (V, release notes on apps.kde.org).
- Three-pane layouts: `Kirigami.PageRow` / `ColumnView` (C++ layout with swipe, column
  modes fixed or dynamic, RTL handling in C++); autotests `tst_columnview`, `tst_pagerow`.
  Whether it offers user-resizable panes was not checked; Qt's `SplitView` has its own
  org.kde.desktop implementation. (V for existence)
- Native menu bar on macOS: Qt 6.8 made `QtQuick.Controls.MenuBar` native on macOS, but
  that is the macOS style's implementation. `org.kde.desktop/MenuBar.qml` is a `T.MenuBar`
  with a `Row` in the window and no native or `popupType` handling (grep over qqc2-desktop-style,
  kirigami, addons found none besides Dialog). So with org.kde.desktop on macOS the menu
  bar is probably in-window, not global (I). Kirigami itself only asks the platform theme
  whether a native menu bar exists. `[S1][S38]`
- Keyboard and actions: `Kirigami.Action` (shortcut, mnemonic via `MnemonicAttached`),
  Addons `ActionMenu`, `CommandBar`; open bugs "Dialogs do not autofocus" (465567),
  "Kirigami.GlobalDrawer is not keyboard navigable out of the box" (505235), "Tab
  navigation isn't great" (482752), "Alt shortcut hints don't appear in MenuBar Actions"
  (529029, filed 2026-11-18). `[S24]` Kirigami has `tst_keynavigation` and
  `tst_listskeynavigation`. (V)
- Context menus: QQC2 `Menu`, custom QML in org.kde.desktop (not native). Toolbars:
  `Kirigami.ActionToolBar` with overflow, `globalToolBar` on `ApplicationWindow`.
  Dialogs: `Kirigami.Dialog`, `PromptDialog`, `MenuDialog`, `SearchDialog`, in-window
  popups (separate-window popups depend on `popupType` support). `OverlaySheet` had a
  binding-loop fix on 2026-12-07 (commit d4f1764).
- Drag and drop: only `ListItemDragHandle` (reordering, with accessibility actions) is
  provided; the rest is Qt Quick `DragHandler`/`DropArea` (R). System tray: none in
  Kirigami; Qt has `Qt.labs.platform.SystemTrayIcon` (a Labs module, no stability
  guarantee, R); NeoChat tray on Windows is listed as broken (501837). Tables and
  trees: Qt `TableView`/`TreeView`; Addons `KTableView`, `ListTableView`, `treeview`.
  Text selection: `Kirigami.SelectableLabel` exists. (V for existence)
- High DPI: Qt-level; Kirigami fractional-scale icon alignment bugs were still being fixed
  in November 2026 (6.32 "Primitives: Stabilize icon alignment during window resizing";
  Kwi weekly 2026-11). `[S3][S39]`
- Window decorations: standard system frames (NeoChat screenshot); no client-side
  decoration component in Kirigami (V by file listing).
- Known gaps (collected): native macOS menu bar (I); Windows high contrast (I); native
  context menus; resizable panes unverified; tray; no mail-specific components (message
  list with threading, recipient token field) beyond `Chip`.

## 6. Accessibility

- Platform bridge is Qt's: AT-SPI on Linux, UI Automation on Windows, NSAccessibility on
  macOS. Kirigami adds metadata in QML: counted today, `Accessible.*` appears in 37 of 127
  Kirigami QML files (86 lines), 48 of 157 Addons files, 12 of 63 qqc2-desktop-style
  files; roles set include Heading, AlertMessage, Dialog/Pane (drawers), Grip with
  toggle/increase/decrease actions (`ListItemDragHandle`), Graphic (Avatar). `[S1][S10]`
- KDE HIG accessibility page names only the Orca screen reader and Qt's `Accessible`
  attached properties; no NVDA, Narrator or VoiceOver guidance. `[S40]`
- Open Kirigami bugs: 522725 "GlobalDrawer and ContextDrawer contents are not accessible"
  (2026-07, unconfirmed); 482753 "PlaceholderMessage isn't accessible" (2024; the reply
  said apps must set names, "not in Kirigami"). `[S24][S41]`
- NVDA evidence: KDE Connect on Windows (Kirigami, Qt 6.11.1), bug 526978 (2026-10-12): the
  drawer handle was a Button with an empty UIA name; fixed in app code by setting
  `handleClosedToolTip`/`handleOpenToolTip` on the `Kirigami.OverlayDrawer`; the report
  also says containers expose only generic Group/Pane roles. So the library default left
  the control unnamed. `[S32]`
- What KDE's accessibility work produced: the recent Plasma weekly notes show Orca fixes
  (key repeat, unread controls, 2026) by Nicolas Fella; nothing found about VoiceOver or
  NVDA testing programmes for Kirigami. `[S42]`
- Qt-level facts relevant to the platforms: Qt 6.10 reviewed how Widgets and Quick
  controls present themselves to assistive tech and aligned built-in styles with high
  contrast (built-in styles only). `[S33]` macOS Cocoa plugin crashes when VoiceOver or
  another client reads selection in lists, trees and tables: QTBUG-149612, reported by
  Mudlet (Widgets) and CopyQ, fixed in Qt 6.12.1 (V from third-party issue text; I did not
  open the Qt tracker); an earlier reference-count fix landed in 6.9.1 and 6.10. `[S43]`
  Your Qt 6.12.1 contains the fix.
- Compared with Qt Widgets: no head-to-head study found. Both go through the same
  QAccessible layer; Quick's delegates are virtualised so the accessibility tree is only
  as large as instantiated delegates (R, not tested at one million rows).

## 7. Internationalisation

- Kirigami core does NOT depend on KI18n: its CMake has no KF6 find_package. Its own
  strings use `qsTr` in QML (e.g. "Remove" in `Chip.qml`, "Search" in `SearchField.qml`,
  "Copy", "Reorder"), compiled from `poqm/<lang>/libkirigami6_qt.po` into `.qm` by
  `ecm_install_po_files_as_qm` and loaded at start-up by generated code
  (`ecm_create_qm_loader(... libkirigami6_qt)`) that expects
  `<GenericDataLocation>/locale/<lang>/LC_MESSAGES/libkirigami6_qt.qm`. 56 language
  directories today. The `i18n()` calls in Kirigami sources are inside documentation
  examples. `[S1][S44]`
- So an app can use only `qsTr` and Qt Linguist for its own strings, and Kirigami core
  is happy with that: its `.qm` is a separate translator installed alongside (V for the
  mechanism; R that Qt supports several installed `QTranslator`s). For Kirigami's strings
  to appear in a bundled app, the `.qm` files must be shipped under a data directory Qt
  searches (macOS `Contents/Resources`, Windows next to the exe: R for the exact
  `QStandardPaths` list) or installed under the Craft layout. Not tested.
- Kirigami Addons does depend on KI18n: `KLocalizedContext` in `KirigamiApp::start`; as of
  today the Addons CI has a check that library QML uses a private `I18n.qml` singleton
  (`KI18nContext { translationDomain: "kirigami-addons6" }`). `ki18n_install(po)`
  builds `.mo` catalogues (50 language files). `[S10]` KI18n needs gettext (libintl) and
  iso-codes and Python at build. `[S8]` An app using only `qsTr` still needs KI18n and the
  `kirigami-addons6.mo` files at run time if it uses Addons; it does not need to call
  `KLocalizedString::setApplicationDomain` for its own strings.
- `cxx-kde-frameworks` binds `KLocalizedString` and `ki18n::setup_localized_context`
  (`i18n()` in QML needs that context); the tutorial uses it. `[S45]`
- RTL: Kirigami has explicit handling in C++ (`ColumnView` and `ToolBarLayout`, 11
  references to mirroring in the latter) and QML (icons chosen by `LayoutMirroring`, `-rtl`
  icon variants, 33 `LayoutMirroring` uses in QML). Open RTL bugs: 512048 SwipeListItem
  RTL padding, 502930 tooltip RTL; qqc2-desktop-style 502936 RTL spin box text clipped.
  Addons' test apps toggle `LayoutMirroring`. `[S1][S24]` No general RTL test suite found
  in Kirigami's autotests (I looked at the file list).
- Plurals and locale formatting: Qt Linguist `qsTr(..., n)` numerus uses CLDR rules; KI18n
  `i18np` uses gettext/Ki18n plural rules (R). `KFormat` (KCoreAddons) is bound in
  `cxx-kde-frameworks` for file sizes and dates. Qt `Qt.locale()` formatting is
  independent of Kirigami (R).

## 8. Performance

- No published startup or memory comparison of Kirigami against plain Qt Quick Controls
  found. Older data points: Noah Davis, Jan 2021 (Qt 5 era): after opening all Kirigami
  Gallery pages PC3 254 MB, qqc2-desktop-style 185 MB, qqc2-breeze-style 182 MB, Material
  180 MB (author notes variance); a 2021 MR cut Koko start-up by ~500 ms by making loaders
  asynchronous. `[S46][S47]` qqc2-desktop-style README states a "noticeable performance
  impact on mobile systems" from QStyle painting. `[S8]`
- Ahead-of-time compilation: Kirigami's own modules are built with `NO_CACHEGEN` on every
  platform except Android (comment cites Windows command-line length limits and bug
  488326). So Kirigami QML is compiled at run time (with Qt's on-disk cache) on desktop
  platforms, while your own app QML can still be compiled by qmlsc/cachegen. `[S1]`
  Qt 6.12 documents qmlsc/qmlcachegen as automatic with `qt_add_qml_module`. `[S48]`
- Known slow or fragile components from bugs: "Laggy animation and low fps in systemsettings
  and kinfocenter" (486017), "minYExtent/maxYExtent always changing when scrolling"
  (487536, assigned), "ShadowedRectangle is solid colours on older hardware" (469112),
  "Weak GPUs can cause frame drops with hardware rendering" (qqc2-desktop-style 404604),
  "ActionToolBar object destroyed during scrolling" (460101). `[S24]`
- Implementation facts: `ShadowedRectangle`/`ShadowedTexture` use custom shaders built with
  `qt6_add_shaders` (so every RHI backend is covered) and have a software fallback node
  (`SoftwareRectangleNode`, chosen when the scene-graph API is Software); `Kirigami.Icon`
  is a custom scene-graph node with a texture cache. `[S1]` Per-row cost of Kirigami
  delegates in a 1,000,000-row `ListView` has not been measured by anyone I could find; I
  did not measure either.
- Scene-graph backends (Qt docs): threaded render loop by default on Windows with Direct3D
  11, macOS with Metal, Linux (not llvmpipe) and with Vulkan; software backend available.
  `[S49]` I did not find a Kirigami-specific backend restriction.

## 9. Stability and maintenance

- Frameworks policy: binary compatibility maintained through a major version's lifetime,
  lifted during major transitions; unit tests required; compile with gcc, clang, MSVC for
  Frameworks claiming Windows. `[S5]` Kirigami uses `ecm_set_disabled_deprecation_versions(KF
  6.32.0)` internally and has deprecation macros (e.g. KirigamiPlatform items deprecated in
  6.24, `PageRow.closeDialog` deprecated since 6.18, `SwipeListItem` marked for removal).
  `[S1]` Kirigami Addons has no such promise (1.x minor releases monthly; 1.16 "material
  updates"). `[S9][S10]`
- KF5 to KF6: not researched in detail today (R: QML imports stayed `org.kde.kirigami` 2.x;
  Qt 5 to 6 port mandated changes). Within KF6: examples seen today of API movement are
  the platform split (`KirigamiPlatform`), forms module, `PageRow` attached dialog API,
  `StyleHints`, `BasicTheme` ported to `StyleSelector::componentUrlForModule`. Release
  bug example: KF 6.3 broke System Settings pages (bug 488326), fixed. `[S1][S24]`
- KF7 / Qt 7: nothing authoritative found. The KDE Rust-bindings tutorial itself warns that
  Qt Group's announced "Qt Bridges" may force "large changes" to the KDE bindings.
  `[S45]` Third-party repositories speculating on KF7 contain no KDE statement.
- Maintainer health (12 months to 2026-12-07, from git, excluding the l10n bot and
  "Sync po" commits): Kirigami 395 commits, 55 authors, 21 with at least 3 commits; top
  authors Marco Martin 80, Nicolas Fella 69, Christoph Wolk 38, Arjen Hiemstra 26, Volker
  Krause 18, Carl Schwan 18. Kirigami Addons 280 commits, 34 authors, 12 with at least 3;
  Carl Schwan 189 (68 %). qqc2-desktop-style 76 commits, 22 authors, Nicolas Fella 26.
  Open bugs: Kirigami 116 (103 Linux, 1 Windows); qqc2-desktop-style 49. `[S24]`
- "Slimming" and Union: Kirigami is gaining an independent platform layer
  (`KirigamiPlatform`), a `BasicTheme` fallback, a new Forms module and a new
  `kirigami-app-components` library; Union (Plasma tech preview, 2026) is the intended
  future style engine (opt-in in Plasma 6.7; not a default; needs Plasma/Union
  installation; Windows/macOS in its metadata but not demonstrated). Marco Martin's blog
  frames Addons' FormCard as superseded in direction. No plan to move Kirigami into Qt
  was found. `[S11][S13][S26][S27]`

## 10. Kirigami from Rust

- Official tutorial (develop.kde.org "A full Rust + Kirigami application", crawled
  2026-12-07, listed as updated September 2026): Cargo + `cxx-qt = 0.8.0`,
  `cxx-qt-lib` (`qt_full`), `cxx-qt-lib-extras`, build script with `CxxQtBuilder`, CMake +
  Corrosion only to install files, `cxx_qt_lib_extras::QApplication` and
  `QQuickStyle::set_style("org.kde.desktop")`. The project tree contains no C++ file.
  Prerequisite packages are installed on Linux (Arch, openSUSE, Fedora commands). It says
  "we will create the application on Linux". `[S21]`
- Therefore for Windows and macOS the Rust tutorial gives nothing; the C++ "Windows Setup"
  page is the reference (needs `KIconTheme::initTheme()` before the `QApplication`,
  Breeze `QStyle`, bundle icons). A Rust `main` must reproduce `KirigamiAppDefaults::apply`
  by hand. `[S16][S10]` There is a second tutorial, "Using Rust together with C++" (C++
  entry point linking a Rust crate), which does involve C++. `[S50]`
- `cxx-kde-frameworks` (invent.kde.org/libraries/cxx-kde-frameworks, MPL-2.0): crate
  `0.1.0` (not on crates.io: "does not exist"), consumed by git URL; workspace on cxx-qt
  0.10.0 (tutorial still shows 0.8), edition 2024, also depends on `qtbridge 0.4.1`.
  Bound today: KCoreAddons (KAboutData, KFormat, KPluginMetadata, licences), KCrash,
  KI18n (KLocalizedString, KLocalization), KIconThemes (`KIconTheme`), KConfigWidgets
  (`KStyleManager`), KCMUtils (`KQuickConfigModule`). Not bound: KColorScheme and
  `KColorSchemeManager`, KConfig core, KGuiAddons, Sonnet, KWindowSystem, Kirigami (not
  needed), KNotifications. CI: one Linux job (`suse-qt613` image), requires Linux/Qt6
  frameworks. 38 commits since June 2025 by four people (Darshan Phaldesai 18, Nicolas
  Fella 17); last commit 2026-11-29. The crate ships its own `.cpp`/`.h` glue (KDE's
  hand-written C++, not yours). It builds against installed KDE Frameworks via
  `cmake-package`. `[S45][S51]`
- Hand-written C++ question: the tutorials need none. A call to a missing static function
  such as `KColorSchemeManager::instance()` could be declared in a `cxx` bridge only if the
  binding is a plain function or an associated function (`#[Self = "..."]`, R); otherwise a
  C++ shim or an upstream addition to the crate would be needed (I).
- Shipped Rust + cxx-qt + Kirigami apps: the crate's own examples (`simplemdviewer`,
  `kontrast`); a personal project "Vergissmeinnicht (KDE)" (Taskwarrior client, Linux,
  Kirigami + Rust via cxx-qt) and a vendor blog. I found no widely shipped Rust Kirigami
  application on Windows or macOS. `[S51][S52]`

## 11. Candidate reasons not to adopt Kirigami, and what would be lost

### 11.1 Candidate reasons (strength of evidence)

| # | Reason | Strength | Evidence |
- 1 / Native look on Windows/macOS needs org.kde.desktop + `QApplication` + Breeze `QStyle` + ~13
  KF libraries + Qt Widgets; result looks like Breeze, not the OS / strong / [S16][S8][S30]
- 2 / Kirigami has theme glue and tests for Basic, org.kde.desktop and Material only; other Qt
  styles untested, historically broken for `Kirigami.Theme` / strong (testing gap), moderate
  (current breakage, fallback is new) / [S1][S23]
- 3 / No macOS CI for Kirigami, Addons, qqc2-breeze-style; Addons metadata lists no Windows/macOS
  / strong / [S1][S10][S25]
- 4 / No Windows ARM64 in Craft/KDE CI/CDN; ARM64 build request open; third parties patching Craft
  / strong for Craft, weak for Kirigami itself (builds in MSYS2 clangarm64) / [S6][S18][S19][S4]
- 5 / Packaging of the full stack is not available in Homebrew (no kirigami, KIconThemes,
  KColorScheme, KConfig, ...); only Craft (cold cache > 1 h) or hand-rolled / strong / brew
  search/info; [S14][S17]
- 6 / Accessibility on NVDA/Narrator/VoiceOver is untested by KDE, library defaults leave unnamed
  controls (OverlayDrawer handle; open GlobalDrawer a11y bug) / strong (NVDA evidence), moderate
  overall / [S32][S24][S40]
- 7 / Native macOS global menu bar is probably not provided by org.kde.desktop's MenuBar /
  moderate (code read, not run) / [S38][S1]
- 8 / Addons (FormCard, StatefulApp, settings) has no stability promise, one author wrote 68 % of
  recent commits, and is being superseded (Kirigami.Form, ActionCollection) / strong /
  [S11][S13][S10]
- 9 / Official Rust route is Linux-only, documented against an older cxx-qt, depends on a 0.1.0
  git-only crate with Linux-only CI and missing bindings (colour scheme manager); Qt Bridges may
  change it / strong / [S21][S45][S51]
- 10 / Kirigami's own QML is not ahead-of-time compiled on desktop (`NO_CACHEGEN`); no published
  start-up or 1M-row delegate measurements / moderate / [S1][S46]
- 11 / `org.kde.desktop` paints through QStyle into the scene graph; KDE says it has a noticeable
  cost on weak devices and recommends the Qt Quick-only breeze style elsewhere / moderate /
  [S8][S25]
- 12 / Static linking works on Linux CI only; Windows static CI disabled in Addons; none on macOS
  / moderate / [S6][S10][S20]
- 13 / Qt 6.12 floor vs Craft binary cache (Qt pinned lower for Android; desktop default not read)
  / weak (unverified) / [craft qt6.py]
- 14 / Windows high-contrast: Qt 6.10 aligned *built-in* styles; org.kde.desktop not shown to
  follow / weak (inference) / [S33]
- 15 / OS accent colour not followed (Breeze Light/Dark palettes by dark/light only) / moderate
  (no accent code found) / [S28]
- 16 / Mobile-first heritage / questionable defaults, "no strong design vision" (2023 forum) /
  weak (opinion, dated, desktop now first-class talk) / [S31][S37]
- 17 / Kirigami core size/behaviour burden: 127 QML files, Kirigami controls are re-implemented
  rather than Qt's / weak / [S1]
- 18 / Windows Smart App Control blocks unsigned DLLs of a Kirigami app (many DLLs) / weak (single
  report) / bug 527360
- 19 / Merkuro Mail beta/slow, Kube dormant: no production Kirigami mail client to copy / moderate
  / [S35]
- 20 / Tutorial/docs drift ("nobody is updating them", cxx-qt 0.8 vs 0.10) / moderate /
  [S23][S21][S51]

### 11.2 Feared problems that turned out not to exist or to be smaller than feared

- Licence: all files allow a GPL-3.0-only combination; static or dynamic. (V tags; R legal)
- Qt floor: Kirigami master needs only Qt 6.10; KF policy tracks the last three minors;
  upstream Windows CI uses Qt 6.12. `[S1][S5][S6]`
- Heavy private-API dependency: one `qguiapplication_p.h` include in Kirigami. `[S1]`
- Kirigami core is not tied to KI18n; core strings use `qsTr`/`.qm`. `[S1]`
- Kirigami core requires no KDE libraries beyond ECM; vcpkg builds it with qtbase,
  qtdeclarative, qtshadertools, qtsvg. `[S7]`
- Building Kirigami with plain CMake and ECM is documented and simple; ECM is in Homebrew.
- Windows x64 works and is shipped (NeoChat, KDE Connect on the Microsoft Store; Kasts,
  Elisa, Merkuro Calendar). macOS works and is shipped for several apps (arm64 and x86_64
  DMGs). `[S15][S34]`
- Software rendering: `ShadowedRectangle` has a software fallback. `[S1]`
- No hand-written C++ needed for the official Rust tutorial. `[S21]`
- Kirigami follows system light/dark off Plasma (via KColorSchemeManager or SystemPalette).
  `[S28][S1]`
- Kirigami upstream is healthy: 395 commits in 12 months from 55 authors; Union is a
  styling layer that Kirigami is adopting, not a replacement. `[S1][S27]`

### 11.3 What would be lost by using plain Qt Quick Controls without Kirigami

Lost (compared with Kirigami core and Addons): `Kirigami.Theme` colour sets and Units;
`ApplicationWindow` / `PageRow` / `ColumnView` adaptive page navigation, `GlobalDrawer` and
`ContextDrawer`; `ActionToolBar` with overflow and `Action` with shortcut and mnemonic
handling; `Avatar` with initials (NameUtils), `Chip`, `Card`, `InlineMessage`,
`PlaceholderMessage`, `SearchField`, `PasswordField`, `SelectableLabel`, `LinkButton`,
`FormLayout`; `Dialog`/`PromptDialog`/`MenuDialog`/`SearchDialog`; `Kirigami.Icon` with
fallback and symbolic recolouring; `ShadowedRectangle`; Addons FormCard settings and about
pages, categorised settings, shortcut configuration UI, ListTableView, tree view,
date/time pickers, delegates; KDE HIG alignment and the KDE community's QML review.

Not lost (Qt supplies equivalents): `SplitView`, `TableView`, `TreeView`, `ToolBar`,
`Menu`/`MenuBar` (native menu bar on macOS since Qt 6.8, with Qt's macOS style), `Popup`,
Qt 6.10 `SearchField`, flex layouts, native-looking Windows/macOS/FluentWinUI3 styles and
Qt 6.10 high-contrast handling, `Qt.labs.platform` tray and native dialogs, and Qt's own
accessibility metadata.

## 12. Not verified

- Actual run of any Kirigami app on macOS, Windows or Windows ARM64 (I built nothing).
- Build durations and CI fragility of a hand-rolled KF stack; Craft's current default Qt
  version for desktop and whether it can target Qt 6.12.
- Whether org.kde.desktop produces a native macOS menu bar; whether Kirigami works well
  with the Fusion/macOS/Windows/FluentWinUI3 styles in practice.
- Performance of Kirigami delegates at a million rows; start-up and memory deltas.
- Accessibility behaviour with VoiceOver, Narrator and NVDA beyond the single KDE Connect
  report; the Qt bug QTBUG-149612 text (third-party quotes only).
- KF5 to KF6 breakage counts; KF7/Qt 7 plans; Flatpak KDE runtime contents.
- `KColorSchemeManager` accent colour behaviour (no accent code found in two files).
- Kube's use of Kirigami (recalled).
- Rust: whether cxx can bind the needed static functions without a shim.

## Sources

Primary and near-primary sources read today (2026-12-07) unless marked otherwise.

- [S1] Clone of https://invent.kde.org/frameworks/kirigami (master d4f1764): `CMakeLists.txt`,
  `metainfo.yaml`, `.kde-ci.yml`, `.gitlab-ci.yml`, `README.md`, `src/platform/*`,
  `src/controls/kirigamicontrolsplugin.cpp`, `src/CMakeLists.txt`, `src/primitives/*`,
  `src/styles/*`, `KF6KirigamiMacros.cmake`, `autotests/CMakeLists.txt`, `templates/`.
- [S2] https://download.kde.org/stable/frameworks/6.32/ and /stable/frameworks/.
- [S3] https://kde.org/announcements/frameworks/6/6.32.0/ ; https://kde.org/announcements/.
- [S4] https://repology.org/api/v1/project/kirigami (queried with a generic client name).
- [S5] https://community.kde.org/Frameworks/Policies ; https://develop.kde.org/products/frameworks/.
- [S6] https://invent.kde.org/sysadmin/ci-utilities/-/tree/master/gitlab-templates (file
  list, `windows-qt6.yml`, `linux-qt6-static.yml`, `craft-macos-arm64-qt6.yml`).
- [S7] https://github.com/microsoft/vcpkg/tree/master/ports/kirigami (vcpkg.json, portfile);
  ports ki18n and others by direct file probes.
- [S8] Clone of https://invent.kde.org/frameworks/qqc2-desktop-style (CMake, metainfo,
  `.kde-ci.yml`, README, `kirigami-plasmadesktop-integration/`, `org.kde.desktop/`);
  raw CMake of frameworks ki18n, kconfig, kcoreaddons, kguiaddons, kcolorscheme, kcrash,
  kiconthemes, kglobalaccel, kwidgetsaddons, sonnet.
- [S9] https://invent.kde.org/api/v4/projects/libraries%2Fkirigami-addons/repository/tags ;
  https://download.kde.org/stable/kirigami-addons/.
- [S10] Clone of https://invent.kde.org/libraries/kirigami-addons (1.16.2): `CMakeLists.txt`,
  `metainfo.yaml`, `.kde-ci.yml`, `.gitlab-ci.yml`, `README.md`, `src/app/*`, `src/*`.
- [S11] https://notmart.org/blog/2026/05/kirigami-app-components/ (Marco Martin).
- [S12] https://invent.kde.org/libraries/kirigami-app-components (CMake, metainfo).
- [S13] https://planet.kde.org/marco-martin-2026-04-30-kirigami-forms-and-configurations/.
- [S14] https://community.kde.org/Get_Involved/development/Mac ; https://community.kde.org/Craft ;
  https://invent.kde.org/packaging/homebrew-kde (API tree listing, commits).
- [S15] https://cdn.kde.org/ci-builds/ directories for kaidan, kdeconnect-kde, neochat,
  marknote, tokodon.
- [S16] https://develop.kde.org/docs/getting-started/kirigami/platforms-windows/ .
- [S17] https://develop.kde.org/docs/getting-started/building/craft/craft-windows/ ;
  https://develop.kde.org/docs/getting-started/kirigami/setup-cpp/ .
- [S18] https://mail.kde.org/pipermail/kimageshop/2025-December/017314.html ; bug 488344.
- [S19] https://github.com/nextcloud/desktop/issues/11587 (2026-12-04).
- [S20] https://www.volkerkrause.eu/2024/10/18/kf6-static-builds.html .
- [S21] https://develop.kde.org/docs/getting-started/rust/rust-app/ and `/rust/`.
- [S22] https://doc.qt.io/qt-6/qtquickcontrols-styles.html (Qt 6.12).
- [S23] https://discuss.kde.org/t/kirigami-doesnt-adhere-to-platform-styles-it-should/27140 .
- [S24] https://bugs.kde.org REST queries, products frameworks-kirigami,
  frameworks-qqc2-desktop-style, kdeconnect, NeoChat, tokodon, marknote, Elisa, kasts,
  merkuro, kube; bug 488326; bugs 465567, 505235, 482752, 522725, 529029, 512048, 502930.
- [S25] https://invent.kde.org/plasma/qqc2-breeze-style (README, CMake, CI files).
- [S26] https://quantumproductions.info/articles/2026-08/union-summer-2026-update (Union).
- [S27] https://invent.kde.org/plasma/union (README, metainfo, CMake).
- [S28] https://invent.kde.org/frameworks/kcolorscheme `src/kcolorschememanager.cpp`.
- [S29] Clone of https://invent.kde.org/frameworks/breeze-icons (CMake, licences).
- [S30] https://cdn.kde.org/screenshots/neochat/NeoChat-Windows-Timeline.png ;
  https://apps.kde.org/neochat/ .
- [S31] https://discuss.kde.org/t/we-need-your-thoughts-on-kirigami/6115 (snippet only).
- [S32] bugs 522441, 507158, 529032, 468158, 488696, 509116, 526978 (and comment text).
- [S33] https://www.qt.io/blog/qt-6.10-released .
- [S34] https://apps.kde.org/platforms/windows/ and /platforms/macos/ ; app pages for
  neochat, tokodon, kaidan, marknote, kdeconnect, kasts, elisa, merkuro.calendar, kaichat.
- [S35] https://apps.kde.org/merkuro.mail/ ;
  https://discuss.kde.org/t/merkuro-mail-install-and-future/41375 ;
  https://invent.kde.org/api/v4/projects/pim%2Fmerkuro and `pim%2Fkube` (commit queries).
- [S36] https://develop.kde.org/docs/getting-started/kirigami/ ; https://develop.kde.org/hig/ .
- [S37] https://www.youtube.com/watch?v=2YkKRqV55vI (title and abstract only).
- [S38] https://doc.qt.io/qt-6/qml-qtquick-controls-menubar.html (Qt 6.12);
  `qqc2-desktop-style/org.kde.desktop/MenuBar.qml` in the clone.
- [S39] https://blogs.kde.org/2026/11/06/this-week-in-kwi-2026-w45/ (snippet only).
- [S40] https://develop.kde.org/hig/accessibility/ .
- [S41] https://bugs.kde.org/show_bug.cgi?id=482753 (snippet only).
- [S42]
  https://blogs.kde.org/2026/04/25/this-week-in-plasma-fanciness-in-discover-and-more-power-efficiency/
  and 2026/05/02 issue (snippets).
- [S43] https://github.com/hluk/CopyQ/issues/3808 ; https://github.com/Mudlet/Mudlet/issues/13052 ;
  https://github.com/Ancientkingg/EGTRAIN/issues/1171 (search snippets, third party).
- [S44] https://api.kde.org/ecm/module/ECMPoQmTools.html ; `kirigami/poqm/`.
- [S45] https://develop.kde.org/docs/getting-started/rust/rust-bindings/ ;
  https://invent.kde.org/libraries/cxx-kde-frameworks (tree, `Cargo.toml`, CI, commits);
  crates.io API for cxx-qt 0.10.0 and absence of `cxx-kde-frameworks`.
- [S46] https://mail.kde.org/pipermail/kde-core-devel/2021-January/091166.html (2021).
- [S47] https://invent.kde.org/frameworks/kirigami/-/merge_requests/356 (snippet, 2021).
- [S48] https://doc.qt.io/qt-6/qtqml-qtquick-compiler-tech.html (Qt 6.12.1, snippet).
- [S49] https://doc.qt.io/qt-6/qtquick-visualcanvas-scenegraph.html .
- [S50] https://develop.kde.org/docs/getting-started/rust/rust-mixed/ (snippet).
- [S51] https://github.com/hnsstrk/vergissmeinnicht-kde (snippet);
  https://www.visorcraft.com/news/2026/08/why-we-picked-kirigami-for-our-linux-desktop-apps/
  (snippet).
- [S52] Homebrew: `brew info/search` and https://formulae.brew.sh/api/formula.json (2026-12-07).
