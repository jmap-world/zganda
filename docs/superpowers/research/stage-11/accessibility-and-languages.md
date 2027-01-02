# Accessibility standard, inspection tools, language and script

All web pages were read on 2027-01-02. `qt/` means `references/ref-docs/qt/` and `kde/` means
`references/ref-docs/kde/`. "Not confirmed" marks what could not be checked.

## A. The standard

### A1. Versions in force and what follows them

- **WCAG 2.2**: W3C Recommendation of 5 October 2023, current edition 12 December 2024
  (<https://www.w3.org/TR/WCAG22/>); also ISO/IEC 40500:2025. No WCAG 2.3 is planned
  (<https://www.w3.org/WAI/standards-guidelines/wcag/faq/>).
- **WCAG 3.0**: Working Draft of 10 September 2026 (<https://www.w3.org/TR/wcag-3.0/>). W3C says it
  is not expected to be complete "for a few more years" and will not supersede WCAG 2 for several
  years after that (<https://www.w3.org/WAI/standards-guidelines/wcag/wcag3-intro/>). No date.
- **EN 301 549 V4.1.1 (2026-09)**: adopted 24 August 2026, published 2 September 2026; its normative
  reference [4] is WCAG 2.2. National dates: announcement 30 November 2026, publication 31 May 2027,
  withdrawal of conflicting standards 31 May 2028
  (<https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf>).
- **EN 301 549 V3.2.1 (2021-03)**: points at WCAG 2.1 (same ETSI site, `03.02.01_60`, reference
  [5]). It is the edition cited in the Official Journal for the Web Accessibility Directive
  (2016/2102), by Decision (EU) 2018/2048 as amended by 2021/1339.
- **V4.1.1 is not yet cited** in the Official Journal, as far as found. A secondary source says so
  as of 28 December 2026 (<https://accessibility.build/compliance/en-301-549-v4>); the ETSI work
  programme showed "Citation in the OJ (2027-01-22)" as the next status (wki_id 64282, seen in a
  search snippet only). EUR-Lex was not checked directly: **not confirmed**. No edition had been
  cited under the European Accessibility Act (2019/882). EU news of the new edition:
  <https://accessible-eu-centre.ec.europa.eu/content-corner/news/european-accessibility-standard-en-301-549-has-been-updated-2026-09-07_en>.
- **US Section 508**: the revised standards incorporate WCAG 2.0 A and AA and apply them to non-web
  software (E207.2, <https://www.access-board.gov/ict/>). No announced replacement was found; **not
  confirmed** that none is in rulemaking.

### A2. How WCAG applies to software that is not web

- **EN 301 549 V4.1.1 clause 11** is the binding form: clause 11.x.y.z is success criterion x.y.z,
  for "non-web software with a user interface". A criterion is met when it does not evaluate false,
  so an absent feature satisfies it (11.0, note 6). Pages 86 to 107 of the PDF above.
- **WCAG2ICT** is a W3C Group Note of 11 December 2025, informative only
  (<https://www.w3.org/TR/wcag2ict-22/>). It applies most criteria as written with word
  substitution, rewrites 1.4.4 and 2.4.2, and notes that "sets of software programs" (for 2.4.1,
  2.4.5, 3.2.3, 3.2.4, 3.2.6) are extremely rare. A "CSS pixel" reads as the platform's
  density-independent pixel (point on macOS).
- Of the 55 level A and AA criteria of WCAG 2.2, EN V4.1.1 makes **five void for software**: 2.4.1,
  2.4.5, 3.1.2, 3.2.3, 3.2.6. **Fifty apply.** 4.1.1 is removed from WCAG 2.2 and void. WCAG2ICT
  differs on 3.1.2, which it applies.

Key: **W** applies as written; **R** restated by EN in its own table (changed wording); **C**
applies only under a condition; **V** void. Third column is the ask for a mail client's windows.

| SC (level) | EN | What it asks here |
| --- | --- | --- |
| 1.1.1 Non-text content (A) | W | Text for every icon button, status mark, avatar, image |
| 1.2.1 Audio/video only (A) | W | Only for media the program itself presents |
| 1.2.2 Captions (A) | W | Same; attachments handed to another program do not count here |
| 1.2.3 Audio description or alternative (A) | W | Same |
| 1.2.4 Live captions (AA) | W | Nothing live in a mail client |
| 1.2.5 Audio description (AA) | W | Only for the program's own video |
| 1.3.1 Info and relationships (A) | W | Labels, headings, groups, lists exposed, not only drawn |
| 1.3.2 Meaningful sequence (A) | W | Accessible tree order follows reading order |
| 1.3.3 Sensory characteristics (A) | W | No "click the red button on the left" |
| 1.3.4 Orientation (AA) | C | Only on hardware meant to be rotated |
| 1.3.5 Identify input purpose (AA) | C | Only where the toolkit has purpose fields (sign-in) |
| 1.4.1 Use of colour (A) | W | Unread, selected, flagged, error: not by colour alone |
| 1.4.2 Audio control (A) | R | Any sound over 3 s can be stopped or muted |
| 1.4.3 Contrast, minimum (AA) | W | Text 4.5:1, large text 3:1, in every colour scheme |
| 1.4.4 Resize text (AA) | R | 200 %, or as far as the platform's text settings allow |
| 1.4.5 Images of text (AA) | W | No text drawn as a picture |
| 1.4.10 Reflow (AA) | R | 320 px wide, 256 high without 2D scroll; toolbars, tables excepted |
| 1.4.11 Non-text contrast (AA) | W | Icons, control edges, focus frame 3:1 |
| 1.4.12 Text spacing (AA) | C | Only markup UI whose spacing the user can change |
| 1.4.13 Hover or focus content (AA) | R | Own tooltips, popups: dismissable, hoverable, persistent |
| 2.1.1 Keyboard (A) | W | Every function by keyboard |
| 2.1.2 No keyboard trap (A) | R | Focus can leave every pane, editor and message view |
| 2.1.4 Character key shortcuts (A) | W | Single-letter keys can be off, remapped or focus-only |
| 2.2.1 Timing adjustable (A) | R | Timed notices and undo-send windows can be extended or off |
| 2.2.2 Pause, stop, hide (A) | R | Moving or auto-updating content over 5 s can be stopped |
| 2.3.1 Three flashes (A) | R | Nothing flashes more than three times a second |
| 2.4.1 Bypass blocks (A) | V | — |
| 2.4.2 Titled (A) | R | Every window and screen has a title saying what it is |
| 2.4.3 Focus order (A) | R | Tab order keeps meaning; dialogs give focus back |
| 2.4.4 Link purpose (A) | W | Link text, with context, says where it goes |
| 2.4.5 Multiple ways (AA) | V | — |
| 2.4.6 Headings and labels (AA) | W | Headings and labels describe their subject |
| 2.4.7 Focus visible (AA) | W | Keyboard focus is always drawn |
| 2.4.11 Focus not obscured (AA) | W | Banners and floating notices do not cover the focused item |
| 2.5.1 Pointer gestures (A) | R | Swipe and multi-finger actions have a single-pointer way |
| 2.5.2 Pointer cancellation (A) | R | Act on release; a press can be abandoned |
| 2.5.3 Label in name (A) | W | Accessible name contains the visible label |
| 2.5.4 Motion actuation (A) | W | Nothing triggered by moving the device |
| 2.5.7 Dragging movements (AA) | R | Dragging mail to a folder, splitters: also without dragging |
| 2.5.8 Target size (AA) | R | 24 by 24 or enough spacing; platform controls excepted |
| 3.1.1 Language of the program (A) | R | The language of the interface is determinable |
| 3.1.2 Language of parts (AA) | V | — (WCAG2ICT would apply it) |
| 3.2.1 On focus (A) | W | Focus alone changes no context |
| 3.2.2 On input (A) | W | Changing a setting or field does not jump elsewhere unannounced |
| 3.2.3 Consistent navigation (AA) | V | — |
| 3.2.4 Consistent identification (AA) | R | Same function, same name and icon in every window |
| 3.2.6 Consistent help (A) | V | — |
| 3.3.1 Error identification (A) | W | Errors name the field and say what is wrong, in text |
| 3.3.2 Labels or instructions (A) | W | Every input has a visible label or instruction |
| 3.3.3 Error suggestion (AA) | W | Say how to fix (address, server name) |
| 3.3.4 Error prevention (AA) | R | Delete or send user data: reversible, checked or confirmed |
| 3.3.7 Redundant entry (A) | W | Account set-up does not ask the same twice |
| 3.3.8 Accessible authentication (AA) | R | No memory or puzzle test; paste, password managers work |
| 4.1.2 Name, role, value (A) | R | Every control exposes name, role, state, value |
| 4.1.3 Status messages (AA) | W | "Sending", "3 new", errors announced without moving focus |

The EN table clause for each R row is Table 11.1 to 11.17 of the PDF (2.4.2 is clause 11.2.4.2,
3.2.4 is 11.3.2.4, 4.1.3 is 11.4.1.3).

**EN asks more of software than WCAG** (same PDF, "shall" unless stated):

- 11.5.2.5 to .17: expose role, state, boundary, name, description; table rows, columns and
  headers; values; label and parent-child relations; text contents, attributes and boundaries; the
  list of actions and let them be run; track and let AT change focus, caret and selection; notify
  changes. Using the platform's accessibility services (11.5.2.3) is "should".
- 11.6.2: do not disrupt the platform's accessibility features.
- 11.7: "shall follow the values of the user preference settings" of documented platform
  accessibility features unless essential (examples: colour, contrast, text size, pointer, caret).
- 5.10 (authoring tools, which covers the composer): help users make accessible content as far as
  the output format allows, keep accessibility information, templates; 12.3: document the
  accessibility features. 5.2 and 5.7 to 5.9: activating features, key repeat, double strike,
  simultaneous actions.

Qt Quick cannot meet 11.5.2.6 (table structure) today (`docs/REGISTER.md`, accepted gaps), and text
in a Blitz-drawn message is not exposed at all (same table), which bears on 1.3.1 and 4.1.2.

## B. The toolkit and the tools

### B4. What Qt Quick 6.12.1 exposes, beyond the register

- `Accessible` properties (`qt/qtdeclarative/src/quick/items/qquickaccessibleattached.cpp`, lines
  62 to 332): name, description, role, id, focusable, focused, checkable, checked,
  checkStateMixed, expandable, expanded, editable, searchEdit, ignored, multiLine, readOnly,
  selected, selectable, selectableText, pressed, defaultButton, passwordEdit, labelledBy,
  labelFor. Actions: press, toggle, increase, decrease, showOnScreen, four scrolls, previous and
  next page. `announce(message, politeness)` since 6.8. There is **no** level, position in set, set
  size, heading level, live-region or value-range property.
- `QAccessibleQuickItem` offers only the Locale attribute, and the action, attributes, value, text
  and hyperlink interfaces: no selection or table interface (`qaccessiblequickitem.cpp`).
- Announcements reach all three bridges: `qcocoaaccessibility.mm` (`case
  QAccessible::Announcement`), `atspiadaptor.cpp` lines 987 to 1103 (sent only if a client
  registered for the event, line 735), `qwindowsuiaaccessibility.cpp:131` to `raiseNotification`.
- Roles with no mapping (compared from the role enum against each bridge's map):
  - macOS (`qcocoaaccessibility.mm`, about lines 109 to 200): among others TreeItem, Document,
    Notification, Chart, Canvas, Terminal become a plain group. Heading maps to `AXHeading`;
    ListItem and StatusBar to static text. ToolBar, Pane, Client and PopupMenu are left out of the
    tree on purpose.
  - Windows (`uiautomation/qwindowsuiautils.cpp`, lines 92 to 161): Section, Notification, Form,
    Note, Footer, ComplementaryContent, ColorChooser, Terminal become Custom. List, ListItem, Tree
    and TreeItem map properly; Heading and Paragraph become Text. Level is given for headings only.
  - AT-SPI (`gui/accessible/linux/qspiaccessiblebridge.cpp`, about lines 150 to 240): every role
    is mapped; TreeItem becomes a table cell.

**System settings to honour**

| Setting | Qt 6.12 in QML | KDE side |
| --- | --- | --- |
| Colour scheme | `Qt.styleHints.colorScheme` | KColorScheme follows it; `Kirigami.Theme` |
| High contrast | `Qt.styleHints.accessibility.contrastPreference` (6.10) | see below |
| Reduced motion | `Qt.styleHints.accessibility.motionPreference` (6.12) | nothing reads it |
| Text size | none; the application font | `Kirigami.Units` follows the font |

- Sources: `qt/qtbase/src/gui/kernel/qaccessibilityhints.{h,cpp}`,
  `qt/qtdeclarative/src/quick/util/qquickforeignutils_p.h:42`. macOS (`qcocoatheme.mm`, 530 to 540),
  Windows (`qwindowstheme.cpp`, 677 to 687), GNOME and the portal (`qgnometheme.cpp`,
  `qxdgdesktopportaltheme.cpp`) and KDE (`qkdetheme.cpp`) supply contrast and motion.
- **Motion.** A search of the KDE sources in `kde/` found no reader of `motionPreference`.
  `Kirigami.Units` durations come from `qqc2-desktop-style`'s plugin
  (`kirigami-plasmadesktop-integration/plasmadesktopunits.cpp`, `animationspeedprovider.cpp`): on
  Unix, macOS included, from `AnimationDurationFactor` in `kdeglobals`; on Windows from
  `SPI_GETCLIENTAREAANIMATION`. So macOS "Reduce motion" does not shorten them (read from source,
  not run). Durations are clamped to at least 1 ms, so `> 0` tests in Kirigami stay true.
- **Contrast.** `KColorSchemeManager` on its automatic choice returns no scheme of its own under
  HighContrast, leaving the platform's palette, and picks Breeze or Breeze Dark otherwise
  (`kde/kcolorscheme/src/kcolorschememanager.cpp`, 140 to 170 and 215 to 217). What that draws on
  macOS and Windows in the static build was not run: **not confirmed**.
- **Text size.** No code in Qt's GUI or platform plugins reads Windows' "Text size"
  (`TextScaleFactor`) or GNOME's `text-scaling-factor` by name. Microsoft says classic Win32 does
  not get it for free (<https://learn.microsoft.com/en-us/windows/apps/develop/input/text-scaling>);
  a Qt program is reported ignoring it (<https://github.com/telegramdesktop/tdesktop/issues/31872>).
  The application font comes from the platform theme; `Kirigami.Units.gridUnit` is its metrics'
  height (`kde/kirigami/src/platform/units.cpp`). That macOS has no system-wide text size for
  other vendors' programs is **not confirmed**. Display scaling is a separate, working path.

### B5. Tools that inspect what is exposed

| Tool | Checks | Headless in CI | Licence | Latest, activity |
| --- | --- | --- | --- | --- |
| `QAccessibleInterface` in-process | tree, role, name, state | yes, offscreen | Qt's | in Qt |
| `QTestAccessibility` (C++) | events, announcements | yes | Qt's | in Qt |
| selenium-webdriver-at-spi (Linux) | AT-SPI find, drive | yes, own KWin | per file | no release; 2026-12-08 |
| dogtail (Linux) | AT-SPI scripting | needs a session | GPL-2.0 | 2.1.2, 2026-10-26 |
| pyatspi2 (Linux) | raw AT-SPI tree | with an a11y bus | LGPL-2.0 | 2.58.2, 2026-03-19 |
| `atspi` crate (Linux) | AT-SPI from Rust | with an a11y bus | Apache-2.0 or MIT | 0.30.0, 2026-05 |
| Accerciser (Linux) | browse, validate by hand | no, GUI | BSD style | 3.50.0, 2026-11-29 |
| KDE Accessibility Inspector | browse by hand | no, GUI | per file | 26.12.0, 2026-12-03 |
| AppleScript / AX API (macOS) | VoiceOver's tree | no, needs consent | Apple's | in macOS |
| Apple Accessibility Inspector | audit, contrast, browse | no, GUI, Xcode | Apple's | with Xcode |
| XCUITest audit (macOS 14+) | contrast, clipped text, names | needs Xcode | Apple's | with Xcode |
| appium-mac2-driver | drives by AX | needs Xcode | Apache-2.0 | 5.7.1, 2026-12-28 |
| Accessibility Insights (Windows) | rules, tabs, contrast | no, GUI | MIT | 1.1.2924.01, 2025-01 |
| Axe.Windows and its CLI | UIA rules | likely, needs desktop | MIT | 2.4.2, 2024-11-01 |
| FlaUI (Windows) | UIA automation library | likely, needs desktop | MIT | 5.0.0, 2025-02-25 |
| pywinauto (Windows) | UIA automation | likely, needs desktop | BSD-3 | 0.6.9; 1.0.0b1, 2026-10 |
| GammaRay | Qt object and Quick scene, by hand | no | GPL-2.0+ or Qt | 3.5.0, 2026-12-18 |

Notes and sources:

- selenium-webdriver-at-spi: <https://invent.kde.org/sdk/selenium-webdriver-at-spi>,
  <https://develop.kde.org/docs/apps/tests/appium/>. Used by KCalc, Discover and other KDE programs;
  runs the program in its own `kwin_wayland`, virtual when software-rendered; matches on
  `Accessible.name`, description and `objectName`; inspectors need
  `QT_LINUX_ACCESSIBILITY_ALWAYS_ON`. Its `LICENSES/` holds several, AGPL among them.
- dogtail: <https://gitlab.com/dogtail/dogtail> (Xorg and GNOME Wayland).
- pyatspi2, used by stage 6's evidence: <https://gitlab.gnome.org/GNOME/pyatspi2> (last commit
  2026-05-15). at-spi2-core 2.62.2 is of 2026-11-22.
- `atspi`: <https://github.com/odilia-app/atspi>, 30.5 M downloads (16.6 M recent), 31 dependents,
  64 stars, pushed 2026-12-30. Adopting it or any tool here needs the developer's approval.
- Accerciser: <https://gitlab.gnome.org/GNOME/accerciser>.
- macOS: `docs/superpowers/research/stage-06/ax-tree.applescript` already walks the tree. The host
  has only the Command Line Tools, so none of the Xcode tools run there now. Apple's audit:
  <https://developer.apple.com/documentation/accessibility/performing-accessibility-audits-for-your-app>.
  Which audit types work for macOS targets is **not confirmed**; so is whether the audit works on a
  Qt program.
- Windows: <https://github.com/microsoft/accessibility-insights-windows> (repository active
  2026-12-31), <https://github.com/microsoft/axe-windows> (commits to 2026-11-05),
  <https://github.com/FlaUI/FlaUI> (3260 stars), <https://github.com/pywinauto/pywinauto> (6524
  stars). Microsoft recommends automated checks in CI
  (<https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-testing>).
  That GitHub's Windows runners give UIA a usable desktop is **not confirmed**.

**Inside Qt.** `crates/shell/tests/slow/accessibility.rs` with `crates/shell/src/accessible.rs`
already walks role, text and children offscreen; state is not readable through that bridge.
`QTestAccessibility` (`qt/qtbase/src/testlib/qtestaccessible.h`) captures events from C++. Qt Quick
Test has no view of the accessibility interface: QML reads only the `Accessible` values the items
set. `qmllint` has no accessibility check (`docs/ANALYZER-CONFIG.md:797`).

**Contrast and clipped text.** No off-the-shelf checker for a Qt Quick scene was found (searched,
not exhaustively). Squish, commercial, checks `truncated`
(<https://www.qt.io/quality-assurance/blog/testing-qtquick-text-truncation>). The same is possible
in our own tests: walk the items and read `Text.truncated` (not set for rich text,
`qquicktext.cpp`), compare `contentWidth` and `contentHeight` with `width` and `height`, and compute
the WCAG ratio from `Kirigami.Theme` colours or from `grabImage` pixels (`TestCase.qml:1022`).

## C. Language and script

### C6. Right to left

- Qt turns RTL when the loaded translation of `QT_LAYOUT_DIRECTION` is `RTL`, or by the `-reverse`
  argument (`qt/qtbase/src/gui/kernel/qguiapplication.cpp`, about lines 215 and 560).
- KI18n loads Qt's catalogues at start and on macOS and Windows honours `LANGUAGE`, which Qt alone
  ignores there (`kde/ki18n/src/i18n/main.cpp`). The platform build ships `qtbase_ar.qm` and
  `qtbase_he.qm`; that our program finds them at run time is **not confirmed**.
- `LayoutMirroring` mirrors anchors, positioners and views, with `childrenInherit`; it does **not**
  move items placed by `x` (`qt/qtdeclarative/src/quick/items/qquickitem.cpp`). Qt Layouts and
  anchors mirror; Kirigami's `ApplicationWindow` and `ApplicationItem` enable mirroring from
  `Application.layoutDirection` (`AbstractApplicationItem.qml:302`,
  `AbstractApplicationHeader.qml:121`).
- A `Text` with no explicit `horizontalAlignment` aligns by its first strong character; empty text
  follows the input method; an explicit left or right is swapped under mirroring
  (`qquicktext.cpp`, about lines 2102 to 2118). `qqc2-desktop-style`'s `Label` sets AlignLeft, which
  `MessageDelegate.qml` already resets with `horizontalAlignment: undefined`.
- KDE HIG (`kde/develop-kde-org/content/hig/layout_and_nav.md:174-187`,
  `text_and_labels.md:185`): rely on automatic mirroring, test with `LANGUAGE=ar_AR`, use `-rtl`
  icon variants, do not mirror images. `hig/icons/localization/index.md`: mirror forward, back and
  time-progress icons and writing icons; do not mirror media playback, progress bars, handedness
  or clocks; keep slashes and overlays upright.
- Qt's guide (`qtdeclarative/src/quick/doc/src/concepts/positioning/righttoleft.qdoc`): content
  (photos, maps, media controls) is not mirrored; `Image.mirror` for directional pictures.
- Usual mistakes, from the above: `x` positions; explicit left alignment; hand-drawn items that do
  not look at `mirrored`; mirroring content or icons that must not; forgetting that a per-text
  automatic alignment puts an English subject on the left of an Arabic window.

### C7. CJK and input methods

- `TextInput` and `TextEdit` show the pre-edit text themselves and expose `preeditText` and
  `inputMethodComposing` (`qquicktextinput.cpp:2463` and `:2844`, `qquicktextedit.cpp:407` and
  `:2754`).
- For the program (inferred, not run): do not treat Enter, Escape or shortcuts as commands while
  composing; search-as-you-type on `text` does not see the pre-edit; test the placeholder and the
  composer with a real input method on each system.
- Line breaking is Qt's own, after UAX #14 (`qt/qtbase/src/corelib/text/qunicodetools.cpp:440`).
  Thai dictionary breaking needs `libthai`, loaded at run time if present (same file, 1702 to
  1750); the static macOS and Windows builds get none unless the system has the library.
- Line height: a run shaped by a fallback font raises the line's ascent and descent
  (`qt/qtbase/src/gui/text/qtextengine.cpp`, 1474 to 1481). So a CJK, Thai or emoji line can be
  taller than `gridUnit`, which is measured from the primary font alone. zganda's rows are fixed at
  two or three grid units, rounded to 16 px (`ClientWindow.qml`), so each needs a check with tall
  scripts.
- Japanese and Chinese glyph forms of shared Han characters depend on which font the locale picks
  first: **not confirmed** for each system.

### C8. Text that grows

- IBM's figures as published by W3C
  (<https://www.w3.org/International/articles/article-text-size>): English of up to 10 characters
  grows 200 to 300 %; 11 to 20, 180 to 200 %; 21 to 30, 160 to 180 %; 31 to 50, 140 to 160 %; 51
  to 70, 131 to 140 %; over 70, 130 %. CJK text is often shorter in characters but needs height.
- KDE HIG (`hig/text_and_labels.md:177-185`): leave room for strings 50 % longer or more, use
  context, KUIT and `i18ncp`. `hig/accessibility.md`: check text size 14 without clipping.
- `Text.elide` needs an explicit width and does not work with rich text or Markdown; wrapped text
  elides with `maximumLineCount`; strings separated by U+009C give longer and shorter forms
  (`qquicktext.cpp`, documentation of `elide`).
- **Pseudo-locale.** KDE's `x-test` wraps every translated string in `xx…xx`; KDE generates it with
  the translations, and a program runs it with `LANGUAGE=x-test`
  (<https://community.kde.org/Guidelines_and_HOWTOs/Internationalization>, edited 2021-06-09). It
  neither mirrors nor lengthens much. KI18n's sources here hold no generator and the platform build
  no `x-test` catalogue, so we would generate our own `.mo`; how KDE generates it was **not
  confirmed**. A test can also call `KLocalizedString::setLanguages`
  (`kde/ki18n/src/i18n/klocalizedstring.cpp`, 1243 to 1260); the environment is read in the order
  LANGUAGE, LC_ALL, LC_MESSAGES, LANG, plus the system locale on macOS and Windows (315 to 345).
- The umbrella already asks, from stage 12, for every window under a pseudo, an RTL and a CJK
  locale (rule 21).

### C9. Fonts and mixed direction

- zganda-platform ships Noto fonts, CJK and colour emoji included, as the fallback for every script
  (`../zganda-platform/docs/DEPENDENCIES.md:171-173`). No code of zganda's that loads them was
  found (`addApplicationFont`, `share/fonts`); whether anything else does is **not confirmed**.
- Fallback: macOS Core Text, plus fixed Noto names for minor scripts
  (`qcoretextfontdatabase.mm`); Windows per-script lists with Segoe UI Emoji, Yu Gothic UI, Malgun
  Gothic (`qwindowsfontdatabasebase.cpp`, about 946 to 1065); Linux fontconfig in the KDE runtime.
  An application adds its own per script with `QFontDatabase::addApplicationFallbackFontFamily`
  (6.8) and `addApplicationEmojiFontFamily` (6.9).
- Emoji and combining sequences are shaped by HarfBuzz (`qtextengine.cpp`); how each system's
  colour emoji render in our builds was not run.
- `Text.textFormat` defaults to `AutoText`, which can read mail text as markup and load remote
  images: mail text must be `PlainText`, as the delegates already set.
- Bidirectional text in one label: Qt runs the bidi algorithm, takes the base direction from the
  first strong character, and handles the isolates FSI, LRI, RLI and PDI (`qtextengine.cpp`, 249 to
  420). Two untrusted strings joined into one (a description, a window title, "Re: subject from
  sender") can reorder each other unless each is wrapped in FSI and PDI (UAX #9). The domain
  already flags stateful bidi controls in names (`crates/domain/src/spoof.rs:68`); isolates in
  joined interface strings are not covered by that. Which side `ElideRight` cuts in RTL text was
  **not confirmed**.

## What this means for the stage

1. **Which standard to name.** Pick EN 301 549 V4.1.1 clause 11 with 11.5 to 11.7, 5.10 and 12.3,
   that is WCAG 2.2 level AA for software. It is the newest, contains V3.2.1's WCAG 2.1 for almost
   all purposes, and covers Section 508's WCAG 2.0. Say that V3.2.1 is still the cited edition, and
   word the claim as "meets, as far as Qt allows", listing the gaps, not as conformance. Do not add
   3.1.2 back: EN voids it and Qt has no per-run language.
2. **Reduced motion.** Nothing honours it for us on macOS. Pick one rule: every animation of ours,
   and every Kirigami transition we can configure, goes through one place that reads
   `motionPreference`. Whether Kirigami's own animations can be covered without writing its units
   (which its plugin owns) is open and wants a short spike at stage 12; if not, it is a register
   entry the developer decides.
3. **Text size.** The system setting does not arrive on Windows, probably not on macOS. Pick
   "follow the application font, and test every window at 200 % font size"; ask the developer
   whether an own text-size setting is wanted, since EN 1.4.4 accepts the platform's limit but
   users of mail expect a larger-text control.
4. **Checks every window passes.** Pick three layers: (a) in `just ci`'s reach, the in-process tree
   walk on every platform (role, name) plus item-tree checks for truncation, focus order and target
   size; (b) once a stage, on the Linux desktop, an AT-SPI pass with states and actions; (c) by
   hand at a stage's end, the AppleScript walk on macOS. For (b) pick pyatspi as stage 6 did unless
   the developer wants a dependency; `atspi` or selenium-webdriver-at-spi are the candidates. Leave
   Axe.Windows until Windows has a UI to check.
5. **Pseudo-locale.** Pick our own generated catalogue that pads by at least 50 % and brackets each
   string, plus `ar` and `ja` window runs. Plain `x-test` finds untranslated strings but not
   clipping, and KDE's is not in our build. Who generates it is a tool choice for the developer.
6. **Row position in descriptions** (open in the register). Pick no: it would be said on every row,
   and the count is not true for a list that creates only some rows. Keep the gap recorded.
7. **Fixed row heights against tall scripts.** Pick a principle: row heights come from the measured
   height of a sample holding Latin, CJK, Thai and emoji, or are checked against one; never from
   the primary font alone.
8. **Joined untrusted strings.** Pick: each is isolated with FSI and PDI where two are composed,
   including accessible names, descriptions and titles; one function does it.
9. **Bundled fonts.** Pick: keep the system's fonts first, and before stage 12 check whether the
   shipped Noto fonts are reachable; register them as application fallbacks only for scripts a
   system lacks.
10. **Composer and message view.** EN 5.10 and 11.5.2.10 apply to them. The principles should name
    the plain-text view as the accessible reading path while Blitz exposes nothing, and require
    the composer to keep and let users set alternative text if it ever sends HTML.
