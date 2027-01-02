# Language and accessibility checks as automatic tests

Read 2027-01-02. `qt/` is `references/ref-docs/qt/`, `kde/` is `references/ref-docs/kde/`,
`shell/` is `crates/shell/`. "From source" means read and not run. Stage 11's
`accessibility-and-languages.md` is not repeated here.

## Four findings that shape the design

1. **On a static build, Qt's translations are not loaded, so `fa` would not mirror.** KI18n loads
   `qtbase_<lang>.qm` from a `Q_COREAPP_STARTUP_FUNCTION` in `kde/ki18n/src/i18n/main.cpp`. Nothing
   else references that object file. `llvm-nm` on the variant's `libKF6I18n.a` shows
   `load_ctor_function_ctor_instance_` in `main.cpp.o`; `target/debug/zganda-test-qml` (built on
   this Mac today) holds other KI18n symbols and none of that file's. The linker dropped it. Qt
   takes the layout direction only from the translation of `QT_LAYOUT_DIRECTION`
   (`qt/qtbase/src/gui/kernel/qguiapplication.cpp:217-223`), which `qtbase_fa.qm` holds (it contains
   "RTL"; `qtbase_ja.qm` does not). The shipped program links the same way; only the test binary
   was inspected. Shared Linux is not affected. KDE's `.qm` loaders in static libraries may be
   dropped the same way (**not confirmed**).
2. **The accessible tree read in a test today lacks the Controls' nodes.** Qt Quick Controls set
   their role only when `QAccessible::isActive()`, which is false until a platform asks
   (`qt/qtdeclarative/src/quicktemplates/qquickcontrol.cpp:496-501, 2019-2020`;
   `qt/qtbase/src/gui/accessible/qaccessible.cpp`, `isActive`). The `offscreen` platform never
   asks. This agrees with stage 6: the in-process tree showed no "Collapse" button, AT-SPI did
   (`stage-06/accessibility-evidence.md`). A walk for unnamed controls must first call
   `QAccessible::setActive(true)` (static, `qaccessible_base.h:426`) before the window is loaded.
   From source.
3. **The macOS variant has `msgfmt` and `msgmerge` only.** Making a pseudo catalogue also needs
   `xgettext`, `msgen` and `msgfilter`. On this host they are Homebrew's (gettext 1.0), which is
   neither pinned nor part of the gate. The Flatpak SDK has all of them (1.0).
4. **`org.kde.Sdk//6.12` has no CJK font** (`zganda-linux`, arm64: `fc-list :lang=ja` inside the
   sandbox lists nothing). Flatpak also exposes the host's fonts, so the result depends on the
   machine: a clipped-text check under `ja` may measure missing-glyph boxes on one and real glyphs
   on another.

## 1. What exists

- **How a Qt Quick test starts.** `shell/tests/slow.rs` lists the functions of each
  `tests/qml/tst_*.qml` and runs `zganda-test-qml -input <file> <Case::function>` once per
  function, with `QT_QPA_PLATFORM=offscreen` and `TZ=Asia/Kolkata` (`program`, about line 192).
  `run_quick_tests` (`shell/src/lib.rs`) starts the application as the program does, and
  `quicktest.rs` sets up each engine (KDE context, import paths, refusing network factory).
  `TestSession` (`testing/session.rs`) gives a program on a real store. All of this is in the
  **slow** group; only `item_models` is in the fast one (`shell/Cargo.toml`).
- **The accessibility walk** (`testing/accessibility.rs`, `accessible.rs`,
  `tests/slow/accessibility.rs`) loads `Main.qml` in-process and reads role, name, description,
  children and the focused node. It cannot read state (a bit-field struct), so it cannot tell an
  invisible node. Its four tests check: both lists and their rows are named, message rows have a
  description and no children, two pane messages are readable, and the cursor row has focus. It
  does **not** check that every control has a name.
- **Locale, direction, colour scheme:** no test sets any of them. Tests run under the machine's
  locale and compare English strings (`compare(waiting.Accessible.name, "Loading")`,
  `tst_lists.qml:268`). Once a catalogue is loaded they must pin `LANGUAGE=en_US`.
- `just shot` renders one file offscreen through `grabImage` (`tests/shot/tst_shot.qml`).
- `INTERFACE-PRINCIPLES.md` ("The checks every window passes") puts the walk and the checks of
  focus order, cut text and target size **in the gate**. Where QML tests are today is the slow
  group, which runs at a stage's end and weekly.

## 2. The catalogue

### How KI18n finds it (6.32/6.33, from source)

- `setApplicationDomain` only stores the domain; `kde.rs` declares it and `lib.rs` calls it with
  `zganda`. No catalogue exists yet.
- The file is `<dir>/<language>/LC_MESSAGES/zganda.mo` (`kcatalog.cpp`, `catalogLocaleDir`).
  `<dir>` is, in order: the directory given to `KLocalizedString::addDomainLocaleDir`; else
  `locale/` under `GenericDataLocation` (Linux, Windows) or `AppLocalDataLocation` (macOS, which
  includes an app bundle's `Resources`).
- **Qt resources:** not usable on desktop. libintl gets a directory for `bindtextdomain` and opens
  real files. **Android** is the exception: KI18n reads `assets:/share/locale/...` into memory, or
  unpacks it to the cache below API 23.
- `availableDomainTranslations` and `isApplicationTranslatedInto` answer whether a catalogue is
  found. KDE libraries' own strings come from their own domains and `.qm` files in the same tree;
  in the static prefix (`share/locale/`, 112 languages, `fa` and `ja` among them) that tree is not
  on any search path of ours. `fa` has fewer KDE files than `ja` (no Kirigami or desktop-style
  file).

| Where it runs | Way to place the catalogue |
| --- | --- |
| Tests and `target/` builds | Build to `target/locale/`, point `addDomainLocaleDir` at it (a bridge declaration), or on Linux `XDG_DATA_DIRS` |
| Linux package | `/app/share/locale/`, found by itself |
| macOS package | `Contents/Resources/locale/`, found by itself (from source) |
| Compiled in | `include_bytes!` and unpack to a cache directory first; no gain on desktop |

### Extraction and compiling

- KDE's flags (`kde/ki18n/docs/programmers-guide.md:1358-1388`): `--c++ --kde --from-code=UTF-8`,
  `-ki18n:1 -ki18nc:1c,2 -ki18np:1,2 -ki18ncp:1c,2,3` and the `xi18n` forms, over `*.qml`.
  **The guide's `-c i18n` fails with xgettext 1.0** ("error while opening "i18n""); write
  `--add-comments=i18n`.
- Run here to standard output: C++ mode reads `KI18n.i18nc(...)` from the shell's QML without
  warnings and gives 26 messages with their contexts. `--kde` flags them `kde-format`.
- `msgfmt --check` then checks `%1` placeholders of `kde-format` strings. `.po` to `.mo` is
  `msgfmt -o`. It is in the Flatpak SDK and the macOS variant (`bin/msgfmt`); the shell's build
  already names it to CMake (`shell/build.rs:264-267`). Windows uses MSYS2's.

### Choosing the language

- KI18n reads `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG`, and on macOS and Windows adds the
  system's UI languages (`klocalizedstring.cpp:322-350`). It reads them once, at first use:
  set the environment on the child process. `KLocalizedString::setLanguages` overrides later.
- **libintl ignores `LANGUAGE` when the locale is `C`**
  (<https://www.gnu.org/software/gettext/manual/html_node/The-LANGUAGE-variable.html>). Tests must
  set `LANG=en_US.UTF-8` (a real locale) together with `LANGUAGE`.
- `QLocale::setDefault` (dates, numbers, `Qt.locale()`) is separate. On macOS and Windows Qt takes
  the system locale from the system settings, not from `LANG`, so a test there must set it.
- **Direction** comes from Qt's translation (finding 1), not from KI18n. I found no "LTR" marker
  string in ki18n's sources at this version. Qt Quick Test can read
  `Qt.application.layoutDirection`; `QGuiApplication::setLayoutDirection` would set it from a
  test-only declaration.
- "Catalogue loaded" is checked positively: under the pseudo language a named string of ours
  reads bracketed.

## 3. The pseudo-locale

Code: install it as `x-test/LC_MESSAGES/zganda.mo` and run with `LANGUAGE=x-test`. It is KDE's
established code; KI18n takes any directory name; Qt has no catalogue for it, which is harmless.
`en_XA` would work too but is a less known convention on KDE. KDE's own `x-test` catalogues are
made on KDE's servers and wrap strings in `xx`
(<https://community.kde.org/Guidelines_and_HOWTOs/Internationalization>, 2021); **how they are
generated was not confirmed**. ki18n offers no bracket or lengthening option.

| Candidate | Brackets | Lengthens | Adoption, licence, last release |
| --- | --- | --- | --- |
| `msgen` + `msgfilter` + a short filter of ours | ours | ours | gettext: in the SDK; GPL-3.0+, build only; 1.0 |
| translate-toolkit `podebug` | `bracket`, `xxx`, `unicode`, `flipped` | none | 993 stars, 178,970 PyPI downloads a month; GPL-3.0+; 3.21.4, 2026-12-17; Python 3.11+, lxml |
| npm `pseudo-localization` | yes | yes | 80,544 a week, 141 stars; MIT; 3.1.3, 2026-09 |
| npm `pseudolocale` | yes | yes | 1,650,999 a week; MIT; 3.1.0, 2026-08 |
| A Bun script that reads and writes `.po` | ours | ours | would need `gettext-parser`: 1,195,090 a week; MIT; 10.0.4, 2026-12-14 |

Sources: pypi.org, pypistats.org, registry.npmjs.org, api.npmjs.org; `podebug` styles
<https://docs.translatehouse.org/projects/translate-toolkit/en/latest/commands/option_rewrite.html>.
Whether the npm libraries keep `%1` and KUIT tags intact was not checked; they work on strings,
not on `.po` files.

- `msgfilter` runs the filter on each `msgstr` alone, plural forms included, with
  `MSGFILTER_MSGID` and `MSGFILTER_PLURAL_FORM` set; `--keep-header` leaves the header
  (<https://www.gnu.org/software/gettext/manual/html_node/msgfilter-Invocation.html>). Run here:
  `msgen - | msgfilter --keep-header sed ...` kept `%1`, `<filename>` and both plural forms.
- The safe transform never edits inside the string: `⟦` + the string + padding of half its length
  + `⟧`. Placeholders, KUIT tags, `&` access keys and plurals then survive by construction.
  Padding should hold spaces (so wrapping still works) and some tall non-Latin letters.
- Give `xgettext` or `msgconv` a UTF-8 header first, or `msgfilter` warns on non-ASCII padding.

## 4. The faults as tests

A walk starts at each window's `contentItem` and `Overlay.overlay`, follows `children`, and
skips items not visible. Closed popups and menus are not instantiated: the test opens each. A
native menu bar (macOS) is not in the item tree: walk the action objects' `text` for it.
Read the accessible tree **before** the QML walk: reading `item.Accessible.name` from QML creates
the attached object and so changes the tree.

### (a) Untranslated string

Under `x-test`, each `Text.text`, `placeholderText`, window `title`, action `text`, tooltip text,
and accessible name and description of ours begins with `⟦` and ends with `⟧`.

| False alarm | Way to tell it apart |
| --- | --- |
| Mail and mailbox data | The fixture's strings are known to the test; give them a sentinel |
| Dates, numbers, sizes | No letters, or equal to what `Qt.locale()` formats |
| Kirigami's and Qt's own strings | They have no `x-test` catalogue; an explicit list in the test, each with its origin |
| Key names (`NativeText`) | Compare with the action's shortcut text |
| Strings joined by an i18n pattern (`"%1: %2"`) | Bracketed outside; inner data is fine |

It does not find a string joined in JavaScript inside brackets, or a wrong context. The Kirigami
list is the weak part: it must stay short and be explained, not become a dumping ground.

### (b) Clipped label

Under `x-test`, and again with the application font doubled (`cxx-qt-lib` binds
`QGuiApplication::setFont`, `set_application_font`), after `waitForPolish`, fail when:

- `truncated` is true and the full text is in no tooltip or accessible name (the design's rule);
  `item.ToolTip.text` is readable from QML;
- `elide` is none and `wrapMode` is `NoWrap` and `contentWidth > width`;
- `contentHeight > height`;
- a button or label has `implicitWidth > width` and no elide;
- the item's rectangle, mapped to a `clip: true` ancestor that is not a `Flickable`, leaves it.

False alarms: rows pooled by `reuseItems`, zero-sized items, scrolled-away content, and mail
strings elided on purpose (allowed by the first rule). `truncated` is never set for rich text
(stage 11). Overlapping siblings are not detected; that stays with the eye.

Setting the font after start changes `Kirigami.Units` through the font-change event;
**not confirmed** that every Kirigami size follows. Starting the application with the larger
font avoids the question.

### (c) Unnamed control

The existing walk does not do this (section 1). It needs two halves, both with accessibility
activated (finding 2):

- the tree walk: every node whose role is a control (button, check box, radio, combo box, edit,
  slider, menu item, tab, link, list item) has a non-empty name. Controls take their name from
  `text` by themselves (`qquickabstractbutton.cpp:1427`). False alarms: invisible nodes (state is
  unreadable; either add a small reader or match against visible items), scroll bars, separators;
- the item walk: every item that takes input (`activeFocusOnTab`, an `AbstractButton`, a text
  input, or holding a `MouseArea` or `TapHandler`) has a role and a name, or is
  `Accessible.ignored` with a named parent. Without this half a bare `MouseArea` control has no
  node and passes. False alarms: `MouseArea`s used for hover or context menus only.

### Target size and focus order

- **X7, target size:** automatic. Every visible `AbstractButton` and clickable area is at least
  24 by 24. WCAG 2.5.8 excepts spaced and platform-sized controls, so a failure on a style's own
  control (scroll bar, split handle) needs a stated rule in the test.
- **Focus order:** automatic against an expected list. Follow `nextItemInFocusChain(true)` until
  it repeats, and compare the `objectName`s; do the same backwards. This finds traps and lost
  controls. A geometric "reading order" rule gives false alarms across panes; do not use it.
- **K items:** K2, K3 (every action of the action list has a key and a menu entry), K4 (F6 visits
  each region and returns), K5 (focus after close, by `keyClick`) and K6 (no duplicate
  shortcut; bare keys only from the single-key set) can all be tests over the declared actions and
  the window. K1 and K7 are partly automatic. **X6** is (b) doubled; **X10** is a title assertion.

### Proving the checks

Each check is a function over a root item. A fast test gives it a planted QML file (an i18n-less
`Text`, a narrow `Label`, an icon-only button with no `text`) and expects the report; the same
function runs over the real windows. The three plants then stay in the suite.

## 5. Every window under `fa` and `ja`

### Fonts

- **macOS variant:** `share/fonts/noto` holds 140 MB of Noto, with Arabic, Naskh, Thai, CJK and
  emoji. No code in `crates/` loads them; whether anything in the platform does is **not
  confirmed**. Qt's `offscreen` platform on macOS uses Core Text
  (`qt/qtbase/src/plugins/platforms/offscreen/qoffscreenintegration.cpp:66-69`), so tests use
  the system's fonts, which include Persian, Japanese and Thai faces.
- **Flatpak SDK:** DejaVu (covers Arabic script), FreeSerif (some Thai), Liberation, TeX Gyre,
  Noto emoji; no Noto Arabic and no CJK (finding 4). `libthai` is there, so Thai line breaking
  works on Linux; the static builds have none (stage 11). amd64 and the CI runner's host fonts
  were not looked at.
- **Translations in the SDK:** `/usr/translations/qtbase_ja.qm` exists. KDE's `.mo` files arrive
  through `org.kde.Sdk.Locale` for the machine's configured languages only; this VM has no
  `share/locale/fa/LC_MESSAGES`. So Kirigami's own strings may stay English in `fa` and `ja`
  runs, depending on the machine.

### What a test can assert

- `Qt.application.layoutDirection` is `RightToLeft` under `fa`, without being forced. This is the
  test that catches finding 1.
- Positions: `item.mapToItem(window.contentItem, 0, 0).x` shows the order of the panes reversed,
  and a row's unread dot and date on swapped sides.
- `LayoutMirroring.enabled` on the window's item; `effectiveHorizontalAlignment` of our labels;
  a Latin string from mail stays left-aligned in the mirrored window, a Persian one is at the
  right in `en`.
- Directional icons resolve to `-rtl` names; `Image.mirror` where used.
- Under `ja` and with tall-script samples: the row height equals the measured sample's height,
  and `contentHeight <= height` everywhere.
- Text is shaped offscreen: `Text` lays out through `QTextLayout` and the platform's font
  database, which `offscreen` has (from source; `grabImage` already works in `just shot`). So
  widths are real, for the fonts the machine has.

## 6. Composing text and single keys

- `Shortcut` and `QInputMethodEvent` do not meet. The event goes to the focused item
  (`qt/qtdeclarative/src/quick/util/qquickdeliveryagent.cpp:1008-1014`); the shortcut map never
  looks at composing state (`qt/qtbase/src/gui/kernel/qshortcutmap.cpp`, `tryShortcut`).
- A focused `TextInput` takes `ShortcutOverride` for every key below `Key_Escape` with no
  modifier or Shift, and for editing keys (`qquicktextinput.cpp:1706-1755`), composing or not.
  So single keys cannot fire while a text has focus; only a text can compose.
- **Escape, Return and modified keys are not taken.** On real systems the input method eats them
  first: macOS sends no shortcut while composing (`qnsview_keys.mm`, `m_composingText`), and on
  Linux the input method sees keys before Qt. A synthetic `keyClick` skips the input method
  (`quicktestevent.cpp:55`, `QTest::keyClick`), so a test would fire an Escape or Ctrl+Return
  action during composing unless our handler checks `inputMethodComposing` or `preeditText`.
- Qt Quick Test has no way to send a composing event. A test helper must build
  `QInputMethodEvent(preedit, attributes)` and `sendEvent` it to the window's focus object.
  `QList<QInputMethodEvent::Attribute>` is not in `cxx-qt-lib`, so a few lines of test-only C++
  in the shim are the likely way (**not confirmed** that cxx alone cannot); the shim file then
  goes in the register. The test asserts `preeditText` first, so that a helper that does
  nothing cannot pass it.

## 7. Tools beyond the in-process walk

Stage 11's table B5 stands. What this round adds:

| Tool | What it adds here | Figures |
| --- | --- | --- |
| pyatspi (used by stage 6) | AT-SPI states and actions | not in the SDK (no `gi`, no `pyatspi`) |
| dogtail | Python scripting over AT-SPI | 6,213 PyPI downloads a month; GPL-2.0; 2.1.2, 2026-10 |
| Accerciser | hand inspection | GitHub mirror 19 stars; 3.50.0, 2026-11-29 |
| selenium-webdriver-at-spi | drives and asserts; used by KDE | mirror 8 stars; no release; pushed 2026-12-23 |
| `atspi` crate | AT-SPI from Rust, no Python | 64 stars; Apache-2.0 or MIT; stage 11 for downloads |
| `at-spi2-core` | only the bus launcher and registry; no inspector | in the SDK |
| `gdbus`, `dbus-send` | raw bus calls | in the SDK |
| macOS: `ax-tree.applescript` | what VoiceOver is given | ours; needs Accessibility permission |
| macOS: Accessibility Inspector | audit by hand | needs Xcode; the host has Command Line Tools only |

- **No headless AT-SPI as things stand.** `offscreen` has no accessibility bridge (no override in
  `qoffscreenintegration.cpp`), and the SDK has no `dbus-daemon`, `Xvfb` or compositor. Inside
  `flatpak run` `AT_SPI_BUS_ADDRESS` points at `/run/flatpak/at-spi-bus`, the desktop's bus;
  whether it works on the headless VM was not tried. The existing slow test answers nothing
  here: it reads in-process and uses no bus.
- Qt 6 ships no accessibility inspector of its own, as far as found (**not confirmed**).
- **Contrast (F4).** Nothing checks it for Qt Quick (stage 11). Two ways: compute the ratio from
  the colour pairs we use (`Kirigami.Theme` text, disabled, highlight, link and focus colours on
  their backgrounds) in each scheme; or `grabImage` a label and take the commonest pixel as
  background and the most distant as text, which anti-aliasing makes noisy. The first is stable
  and fits TESTING rule 11. The variant ships the schemes (`share/color-schemes/`).
  **How a test switches scheme was not confirmed:** `Qt.styleHints.colorScheme` is writable, but
  `offscreen` may ignore it; KDE's way, `KColorSchemeManager::activateScheme`, would need a
  declaration.

## 8. Versions

`docs/STANDARDS.md:41-46, 105-108` records EN 301 549 V4.1.1 (2026-09) clause 11 with 11.5 to
11.7, 5.10 and 12.3; WCAG 2.2 A and AA; W3C's WCAG2ICT note; UAX #9 and UTS #39 §3.3; CLDR. It
names no checking tool. The SPEC's list would add: Qt 6.12.1 (`QAccessibleInterface`, Qt Quick
Test); gettext 1.0 (`xgettext`, `msgfilter`, `msgfmt`); KI18n at its pin; AT-SPI2 with pyatspi or
its replacement, and their versions as run (stage 6: AT-SPI2 2.60.7, Orca 50.3); macOS 26 with
`ax-tree.applescript`. It should also date the WCAG2ICT note (11 December 2025).

## Not confirmed

- That finding 1 holds in a release link and on Windows; and for KDE's `.qm` loaders.
- Finding 2 by running: no test was built or run.
- Fonts and translations on amd64 and on the CI runner.
- That a window test fits the fast group's 5-second limit; today's tree trial is in the slow group.
- macOS libintl's behaviour with no `LANG` set.

## What this means for the stage

1. **Fix the dropped loader first.** Pick: force-link KI18n's `main.cpp.o` (and any KDE `.qm`
   loader found dropped) on static builds, as `build.rs` already adds plugin objects to the link,
   or have `zganda-platform` export it as an object. Forcing the direction ourselves would leave
   Qt's own strings English. The `fa` direction test guards it.
2. **Where the checks run.** The design says the gate. Pick: the planted-fault tests and one walk
   per window and locale in the fast group, measured against 5 s; the doubled-text and
   colour-scheme matrix in the slow group. If a window cannot be loaded in time, the developer
   decides between the gate and the design's wording.
3. **One checker, in QML with Rust helpers.** Pick a QML library of checks run by Qt Quick Test
   (items, geometry, focus), plus the Rust tree walk exposed to it for names, with
   `QAccessible::setActive(true)`. No new dependency.
4. **Pseudo catalogue.** Pick `xgettext`, `msgen`, `msgfilter` with a wrap-and-pad filter,
   `msgfmt`, into `target/locale/x-test/`. `podebug` does not lengthen and brings Python. The
   filter may be a few lines of Bun, which is already adopted.
5. **Where the gettext tools come from on macOS.** Pick: `zganda-platform` adds `xgettext`,
   `msgen` and `msgfilter` to the variant, which already builds gettext whole on macOS. Homebrew
   is unpinned; a mise backend for gettext was not found. Windows has MSYS2's.
6. **Which windows.** "Every window" needs one list of window components with their fixtures, and
   a test that fails when a QML file with a window root is not on it. Pick that over discovery.
7. **Fonts in tests.** Pick: register the variant's Noto on macOS and the same families on Linux
   as application fallbacks in the test application, or else assert that each sample string
   resolves to real glyphs and fail plainly if not. The first also serves the design's "bundled
   fonts are fallbacks"; on Linux it needs the font files, a developer decision. Without one of
   the two, `ja` clipping results differ between machines.
8. **Composing.** Pick: a test-only C++ sender in the shim, and one rule in our code that Escape,
   Return and command keys check `inputMethodComposing`.
9. **AT-SPI pass.** Pick pyatspi on the desktop's host as in stage 6, by hand, once a stage.
   selenium-webdriver-at-spi needs KWin and more than this stage; `atspi` would be a new crate.
10. **Contrast.** Pick computing ratios of the theme's colour pairs per scheme; leave pixel
    grabs out, and keep F4's look by eye.
