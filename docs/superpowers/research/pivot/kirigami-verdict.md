# Kirigami: verdict

Date: 2026-12-07. Input: `kirigami.md` (all), `cxx-qt-qml.md` §§1, 5, 7, 10, 12,
`qtquick-invariants.md` §§C, D, E and E10, `ARCHITECTURE.md` §§1–2. Nothing was built or run.
Four facts were checked here against primary sources: the KDE HIG pages (index, "Layout and
navigation"), and three files in the existing Kirigami clone (`AbstractApplicationWindow.qml`,
`layouts/columnview.h`, `styles/org.kde.desktop/Theme.qml`). They are marked "checked" below.

## 1. Is there a good reason not to adopt Kirigami at all?

No decisive reason against Kirigami *core*. There are decisive reasons against the *full KDE
stack*, and they are not the same question. Most of §11.1 is about the stack.

**Decisive, against form (a) only** (they break a rule the owner has already set):

- #4 Windows ARM64: Craft, KDE CI and KDE's CDN have none; a third party is patching Craft core
  to get one. Six native platforms is a fixed requirement, so Craft is out.
- #5 Packaging: the stack is not in Homebrew; off Linux it means Craft (an hour cold, Python,
  its own Qt) or hand-building about 13 Frameworks. That is a second build system the size of
  the app, against "Cargo-driven" and "one developer".
- #9 Rust route: `cxx-kde-frameworks` is 0.1.0, git-only, Linux-only CI, lacks
  `KColorSchemeManager`, and KDE itself warns Qt Bridges may change it. A dependency of that
  maturity on the start-up path is not acceptable for a many-year project.
- #1, #15 Breeze palettes and Breeze `QStyle` everywhere, no OS accent: the price of (a) is a
  Plasma look on Windows and macOS. Decisive only if §5's goal stays as written.

**Costs to accept if Kirigami core is adopted:**

- #2 Kirigami is tested only with Basic; under any other Qt style it uses a `SystemPalette`
  fallback that is new in 2026. Checked: that fallback hard-codes light status backgrounds
  (`negativeBackgroundColor: "#F5DDDF"`, `positiveBackgroundColor: "#ADF6CA"`), so
  `InlineMessage` and similar will be wrong in dark mode and ignore high contrast. A real
  defect to fix upstream or work round; the spike must show how bad it is.
- #3 No macOS CI for Kirigami. We become its macOS CI, in effect.
- #6 Accessibility on NVDA, Narrator and VoiceOver is untested by KDE and defaults have left
  controls unnamed. This matters more than the report's "moderate" suggests: the owner's rule
  is "as well as Qt Quick supports". Kirigami's own items (drawers, `ColumnView`, overflow
  toolbars) are custom, so they can fall *below* what plain Qt Quick Controls give. Each one
  used must be audited; this is the one place where Kirigami could break an invariant.
- #10 Kirigami's QML is never ahead-of-time compiled on desktop (`NO_CACHEGEN`). It costs
  first-run start-up; warm starts use the disk cache. Unmeasured; a spike number decides.
- #8 Addons: no stability promise, one author at 68 %, parts already being superseded. Under
  the recommended form it is not used at all, which turns the cost into a loss (§2).
- Missing from §11.1: KDE Frameworks track the last three Qt minors and raise the minimum each
  cycle. Kirigami needs Qt 6.10 now; on that policy it will need more than 6.12 in roughly
  18 months. The project cannot sit on the 6.12 LTS for years *and* follow Kirigami. It must
  follow Qt minors (likely fine, but a decision) or pin an old Kirigami.

**Do not matter here:** #7 (an artefact of org.kde.desktop; Qt's macOS style gives the native
menu bar); #11, #12 (avoidable by not using org.kde.desktop or static builds); #13 (Craft only);
#14 (org.kde.desktop only); #16, #17 (opinion, size); #18 (any unsigned multi-DLL Qt app;
signing is needed anyway); #19 (nothing to copy is a loss of a shortcut, not a risk); #20 (docs
drift; we read source).

## 2. Forms

**(a) Full KDE stack.** Speed: QStyle painting into the scene graph (KDE warns of the cost on
weak devices) and about 15 libraries to load. Security: largest surface (KConfig files, icon
theme lookup, plugins). Accessibility: Breeze `QStyle`, so Qt 6.10's high-contrast work is not
inherited. i18n: KI18n and gettext beside Qt Linguist, two systems. Platforms: Craft, no Windows
ARM64, nothing in Homebrew. Burden: Craft or 13 hand-built libraries, Rust bindings at 0.1.
Fully utilises Kirigami. Mobile: Android through Craft and org.kde.breeze.

**(b) Core + qqc2-breeze-style.** Qt Quick only and claimed fast, but CI on Linux, FreeBSD and
Android only, and it still needs KIconThemes, hence Qt Widgets, KI18n and most of (a). Mobile
is its home ground.

**(c) Core over a Qt style.** Speed: adds Kirigami's QML, not AOT-compiled. Security: one
library plus ECM. Accessibility: Qt's styles keep 6.10 high contrast; Kirigami's own items need
an audit. i18n: `qsTr` only, Kirigami ships its own `.qm`; RTL mirroring on by default
(checked). Platforms: plain CMake and ECM, no architecture-specific code, MSYS2 already builds
it for clangarm64. Burden: one pinned CMake build per runner. Utilises core, not Addons.
Mobile: convergence intact; Material theme glue exists.

**(d) Plain Qt Quick Controls.** Qt only; exact Qt behaviour and accessibility; mirroring must
be switched on by hand; no shell, units or HIG; mobile adaptation built by hand.

(b) is dominated: it drags in most of (a)'s dependencies through KIconThemes while having less
platform coverage than (a). Discard it.

(a) cannot meet the six-platform rule today and gives a Plasma-looking app off Linux. Discard.

(c) versus (d) is the real choice. (c) gains what §11.3 lists, plus two things the report
missed: `ApplicationWindow` turns on `LayoutMirroring` for RTL with `childrenInherit` (checked),
which closes a gap the invariants report rates "strong"; and `ColumnView` already has
user-resizable columns with minimum, preferred and maximum widths (checked; the report says
"not checked"). That is the three-pane layout, adaptive down to one column on a phone. (d)
keeps exact Qt behaviour and accessibility, and loses the shell, the units, the HIG and the
mobile story.

"Fully utilise" is not reachable in (c): Addons needs KI18n, KConfig, KColorScheme, KIconThemes
and KCrash, i.e. most of (a). The owner should hear this plainly: his own constraints, not a
flaw in Kirigami, rule out full adoption. What (c) can honestly promise is "all of Kirigami
core, the KDE HIG, Breeze icons, no Addons".

**Staged paths.** (c) now, then take pieces of Addons as they move into Frameworks (the forms
work is already moving into core; `kirigami-app-components` is Tier 1 with Windows and macOS)
makes sense: the direction of KDE's own work is toward what (c) can use. (c) now and (a)
later is a trap: (a) is a different build system, look and i18n system, and code written to
(c)'s Qt-style assumptions would be re-skinned, not extended. (d) now and Kirigami later is
also a trap: `ApplicationWindow` and `PageRow` are the frame of every page, so adding them
later rewrites the shell. Decide (c) or (d) before writing the shell, and keep the shell thin
(pages over Rust models) so the exit from (c) to (d) stays a shell rewrite, not more.

## 3. Recommendation

Form (c): Kirigami core only, built from source with CMake and ECM in CI on all six runners,
pinned per release, over one of Qt's own styles, Breeze icons bundled as an `.rcc`, no other
KDE library, no `cxx-kde-frameworks`. Which Qt style is a spike output, not a choice to make
now: the per-platform styles (macOS, Windows) best meet "current practice", but restrict
customisation that Kirigami items may rely on; Fusion or FluentWinUI3 everywhere is the
fallback.

Confidence: high (about 90 %) that (a) and (b) are wrong for this project; moderate (about
60 %) that (c) beats (d). The 60 % is because the claim that matters most, that Kirigami
behaves under a non-Basic Qt style, has no tests upstream and only a 2025 user report that it
did not.

What would change it: Kirigami unreadable or broken under every Qt style except Basic (then
(d)); Kirigami's custom items less accessible than plain controls and not fixable from QML
(then (d)); KDE shipping Windows ARM64 and macOS CI, plus a full stack in vcpkg or Homebrew,
and a released `cxx-kde-frameworks` (then reconsider (a) for its Addons); the owner deciding
that a KDE look on every desktop is the goal (then (a)'s look is no longer a cost, though its
build still is).

## 4. What a spike must prove, in order

1. **Six-platform build and deploy.** Kirigami core from tarball, CMake + ECM, against
   aqtinstall Qt 6.12.1 on all six runners, Windows ARM64 with MSVC included; a Cargo CXX-Qt
   0.10 app with no project C++ imports it; the bundle (DMG, Windows zip, AppImage) ships the
   Kirigami QML plugin and its `.qm` files and starts on a clean machine. Note that the deploy
   tools miss QML embedded in `qrc:` (the Grexa trap), so Kirigami must be found some other
   way. Overturns (c): any platform needing patches to Kirigami's sources, not just flags.
2. **Kirigami under Qt's styles.** A three-pane skeleton (`ApplicationWindow`, `PageRow` with
   three resizable columns, sidebar, `ActionToolBar` with overflow, `MenuBar`, `InlineMessage`,
   `Dialog`, `SearchField`) under macOS, Windows, FluentWinUI3 and Fusion, in light, dark and
   high contrast, and in Arabic. Screenshots plus the console for "style does not support
   customization" warnings. Overturns (c): no style in which it is correct and readable
   without forking Kirigami QML.
3. **Accessibility.** The same skeleton with NVDA, Narrator, VoiceOver and Orca, and the
   platform inspectors: every control named and reachable by keyboard; compare with the same
   skeleton in plain QQC. Overturns (c) if the shell items (drawer, `ColumnView`, toolbar
   overflow) are worse than plain QQC and app QML cannot fix it.
4. **Speed.** Cold start (first run and warm) with and without Kirigami; one million rows in a
   `ListView` with a Kirigami delegate against a plain `ItemDelegate`; frame times while
   resizing columns. Overturns (c) if Kirigami adds a cost the invariant cannot absorb; a slow
   delegate alone only means using plain delegates in the list.
5. **macOS integration.** Native global menu bar and native context menus with
   `Kirigami.ApplicationWindow` under Qt's macOS style.

## 5. The HIG and "current practice on each desktop"

The two goals conflict and the document must pick one. The HIG's own promise is an app that
"feels at home when run in KDE Plasma, and works well outside of it" (checked). It prescribes
Kirigami units for spacing, Breeze icons, its own toolbar and menu rules. Current practice on
macOS is a global menu bar, SF Symbols and unified toolbars; on Windows 11, Fluent controls,
accent colour and Segoe icons. Under (c) the honest goal is: "an interface that follows the KDE
HIG on every desktop, and uses the platform's own menu bar, dialogs, context menus, style and
contrast settings wherever Qt Quick provides them". That keeps the HIG as the design authority
and Qt's style as the look; it is not "current practice on each desktop".

Tensions with a three-pane mail client (from "Layout and navigation", checked):

- The HIG's layout table has a sidebar, a content area and a trailing "contextual preview".
  A mail client's message pane is primary content, not a preview; the HIG fits only if the
  message list and the reading pane are treated as one content area. Workable, but a stretch.
- Navigation: the HIG says to use a `GlobalDrawer` beyond five destinations. A folder tree of
  hundreds of folders across accounts is not a drawer of actions; a `TreeView` column in
  `PageRow` is the better fit, and that is a deliberate departure to record.
- Menus: the HIG requires a real menu bar once global actions exceed about 15. A mail client
  exceeds that, so a menu bar it is; good, and it maps to the native one on macOS.
- Shortcuts: "never just a function key". Mail and desktop convention use F5 or F9 in places;
  a minor conflict, resolvable with modifier alternatives.
- "Simple by default" sits uneasily with a power-user client that wants a million-row list,
  filters and threading visible at once. A matter of judgement, not a rule clash.
- The HIG's RTL page says mirroring "works automatically" for anchors and layouts. That is true
  under Kirigami's `ApplicationWindow`, not under plain Qt Quick (invariants report D8).
  Another reason the HIG presumes Kirigami rather than describing Qt.
- Its accessibility guidance names only Orca; nothing for Windows or macOS readers.

## 6. Errors, over-statements and gaps in the reports

- `ColumnView` resizable panes: the report says "not checked". They exist
  (`interactiveResizeEnabled`, `minimumWidth`, `preferredWidth`, `maximumWidth` in
  `columnview.h`).
- Kirigami's automatic RTL mirroring in `ApplicationWindow` is missing from §11.3's list of
  what (d) loses, and the invariants report's "mirroring is opt-in" weakness does not apply
  to a Kirigami app.
- §11.2 "Kirigami follows system light/dark off Plasma" is over-stated for (c): status
  colours in the `SystemPalette` fallback are hard-coded light values.
- The Qt support window (§1 above) is not drawn out against a Qt 6.12 LTS floor.
- Windows ARM64 is framed as a Kirigami risk; the larger arm64 risk is CXX-Qt, whose CI has no
  Linux or Windows arm64 runner. Kirigami core has no architecture-specific code; it adds
  little arm64 risk beside that.
- #18 (Smart App Control) is a signing matter for every Qt app; listing it against Kirigami
  inflates the case.
- Missing: how the Cargo-built app finds a *shared* Kirigami QML plugin at run time and in
  each bundle (import path, `windeployqt`/`macdeployqt` with qrc-embedded QML). The reports
  cover the trap for linuxdeploy only.
- Missing: whether `Kirigami.Icon` or `Avatar` will fetch a remote URL if handed one, which
  matters for hostile mail (sender images). Restricting the QML engine's network access needs
  `QQmlNetworkAccessManagerFactory`, which `cxx-qt-qml.md` lists as needing C++. This is a Qt
  Quick issue more than a Kirigami one, but Kirigami adds components that take URLs.
- Missing: whether Kirigami's controls set `background` or `contentItem` on QQC controls,
  which Qt's macOS and Windows styles reject; this decides which style (c) can use.
- `qtquick-invariants.md` writes "6.140" twice where it seems to mean the Chromium 140 base or
  a WebEngine version; harmless here but should be fixed.
- Evidence weight: the "Kirigami does not work with Qt's styles" claim rests on one 2025 forum
  post against a 2026 code change; neither side has been run. It is the pivot of the whole
  decision and the reports give it no more weight than items that do not matter.
