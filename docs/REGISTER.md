# Register

This file keeps three lists that `ARCHITECTURE.md` refers to: what the toolkit lacks and we
accept for now, where we depart from the KDE Human Interface Guidelines, and the C++ files of
the shim crate. An entry is removed when its cause is; the register is what makes "accept it for
now" a decision that can be revisited, not one that is forgotten.

Each entry names the version it was seen on and the report that shows it. The reports are in
`docs/superpowers/research/pivot/`; stage 0's evidence is in the verification log of
`docs/ANALYZER-CONFIG.md`. When a pin of Qt, KDE Frameworks, Kirigami Addons, CXX-Qt or Blitz
moves, by Renovate or by a stage, every entry tied to that library is tested again before the next
stage closes, and an entry whose cause has gone is removed with whatever it justified (rule 23 of
the umbrella specification). No issue is filed upstream on this project's behalf; where an entry
names an upstream issue it is one already open, and where none is open the entry says so.

## Accepted gaps

| Gap | Seen on | What the user loses | What would close it | Report |
| --- | --- | --- | --- | --- |
| Qt Quick's table and tree views expose no table or tree to a screen reader | Qt 6.12.1 | The mailbox tree and any table read as flat items | Qt adding table and tree accessibility to Qt Quick | `qtquick-invariants.md` |
| Qt Quick's list view accessibility interface is a preview | Qt 6.12.1 | Screen-reader behaviour of the message list may change | Qt declaring it stable | `qtquick-invariants.md` |
| KDE tests Kirigami with Orca only | KDE's accessibility guidelines, read 2026-12-07 | Screen readers on Windows and macOS are untested upstream | KDE testing NVDA, Narrator and VoiceOver | `kirigami.md` |
| Blitz does not apply quirks mode | 0.3.0-beta.6 | Some older mail is laid out wrongly | Quirks mode in Blitz | `html-rendering.md` |
| Blitz emulates tables | 0.3.0-beta.6 | Table-heavy mail may be laid out wrongly | Table layout in Blitz | `html-rendering.md` |
| No find in a message drawn by Blitz | 0.3.0-beta.6 | Cannot search inside a rendered HTML message; the plain-text view can | Find support in Blitz | `html-rendering.md` |
| No printing of a message drawn by Blitz | 0.3.0-beta.6 | Cannot print the rendered HTML form | Printing support in Blitz | `html-rendering.md` |
| Blitz's right-to-left support is partial | 0.3.0-beta.6 | Right-to-left HTML mail may be laid out wrongly | Full bidirectional layout in Blitz | `html-rendering.md` |
| Nothing in a message drawn by Blitz is exposed to a screen reader | 0.3.0-beta.6 | A screen reader reads the plain-text view only | Accessibility tree in Blitz | `html-rendering.md` |
| CXX-Qt 0.10.0 runs the QML ahead-of-time compiler in the wrong order (its issue 1508). The fix, KDAB/cxx-qt#1509, was merged on 2026-11-17 as `2e0365c` and is in no release, so CXX-Qt's three crates come from its git repository at that commit (the developer's decision of 2026-12-08), the one git source `deny.toml` allows | CXX-Qt 0.10.0, the latest release when read on 2026-12-08; issue 1508 closed | Nothing in behaviour while the git commit is used. The cost is a dependency outside crates.io, with no publish age for Cargo's cooling-off to apply to. That the fix compiles our QML in the right order was not measured in stage 0 | A CXX-Qt release carrying the fix: the three crates return to crates.io at it, and this entry goes (rule 23) | `cxx-qt-qml.md` |
| Kirigami's own QML is not compiled ahead of time on desktop | Frameworks 6.32 | Start-up time | KDE compiling it ahead of time on desktop | `kirigami.md` |
| Not defended: Qt and the KDE libraries trust their environment variables and plugin paths | Qt 6.12.1 | A program able to set this program's environment can load code into it | Qt and KDE offering a way to ignore the environment | `qtquick-invariants.md` |
| Qt's prebuilt Linux binaries carry X11: `libQt6Gui` and the `offscreen` platform plugin name `libX11`, and the program loads `libX11` and `libxcb` through them, although every KDE library in the prefix is built for Wayland only. Accepted by the developer at stage 0's checkpoint (2026-12-08) | Qt 6.12.1 from aqtinstall, Linux arm64 | Nothing in behaviour: under Wayland the two libraries are loaded but unused | A Qt built without xcb | Stage 0's verification log; `docs/PLATFORMS.md` |
| No Qt shell on Windows on ARM | Craft; Frameworks 6.32 | No interface on that platform; the core, services and command line still build | Our source build shown to work there, or KDE's tooling covering it | `kirigami-verdict.md` |
| `cxx-kde-frameworks` does not build unpatched off Linux, so the start-up functions are declared by us. Re-read on 2026-12-08 against Frameworks 6.32: still 0.1.0, still only in KDE's Git (no release, no tag), still requiring KCMUtils and so KIO unconditionally, and built against CXX-Qt 0.10.0 from crates.io | 0.1.0 at `092cf13a` (2026-11-29); built on macOS on the spike | Nothing: stage 0's own declarations cover every function `main` calls, the icon theme and the translation context included, and each was built and called on macOS and on Linux, both on arm64 | The crate building unpatched on every platform without KCMUtils | `spike-kde.md`; stage 0's verification log |
| Printing has no QML interface | Qt 6.12.1 | Printing needs work of its own | A QML printing interface in Qt or the KDE stack | `qtquick-invariants.md` |
| Rich-text editing in QML is limited | Qt 6.12.1 | The composer's rich-text features are limited | Better rich-text editing in Qt Quick | `qtquick-invariants.md` |
| No free tool that runs on our platforms measures QML coverage or plants mutations in QML, so the strength of the QML tests is not measured. Qt Coco measures QML coverage and is commercial. Two free tools have releases, `qoverage` for coverage and `qmutant` for mutation; neither is published for macOS arm64 or Linux arm64, and neither was run | Qt 6.12.1; tools searched on 2026-12-09 | Nothing directly: a QML defect that the Qt Quick tests reach but do not check goes unseen. QML holds little logic, which the Rust tests measure | `qoverage` or `qmutant` published for, and shown to run on, macOS arm64 and Linux arm64, or another free tool that does | `docs/superpowers/research/stage-01/testing-qml-and-core.md`; `docs/superpowers/specs/2026-12-09-stage-02-verification-toolkit-design.md` §12 |

## Departures from the KDE guidelines

| Guideline | What we do | Why | Report |
| --- | --- | --- | --- |
| More than five destinations go in a drawer | Mail folders are a tree in a column | A mail client's folders are its main navigation, are often many and nested, and are used constantly beside the message list | `kirigami-verdict.md` |

## Shim files

| File | Qt class | Why Rust could not write it | CXX-Qt issue to watch |
| --- | --- | --- | --- |
| `crates/shim/cpp/refusing_factory.{h,cpp}`: the network factory that refuses every request, written in stage 0 | `QQmlNetworkAccessManagerFactory` | It is not a `QObject`, so CXX-Qt cannot subclass it (CXX-Qt at `2e0365c`) | No open upstream issue. KDAB/cxx-qt#824 (non-`QObject` types) closed in 2024 with only `#[qobject]` made optional; KDAB/cxx-qt#819 (overriding a factory's virtual function) closed as answered. None is filed (the developer's instruction of 2026-12-08); the file is re-tested when CXX-Qt's pin moves. |
| `crates/shim/cpp/call_rust.{h,cpp}`: calls a Rust function from C++, through the opaque Rust type `Callback`, for `zganda-test-abort`'s `from-cpp` mode alone, written in stage 0 | None | Not a subclass: the abort test needs C++ that calls Rust, so that a panic there is seen (spec §9.6); no other program calls it | None: it goes when the abort test no longer needs it. |
