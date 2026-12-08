# Register

This file keeps three lists that `ARCHITECTURE.md` refers to: what the toolkit lacks and we
accept for now, where we depart from the KDE Human Interface Guidelines, and the C++ files of
the shim crate. An entry is removed when its cause is; the register is what makes "accept it for
now" a decision that can be revisited, not one that is forgotten.

Each entry names the version it was seen on and the report that shows it. The reports are in
`docs/superpowers/research/pivot/`.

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
| CXX-Qt runs the QML ahead-of-time compiler in the wrong order (its issue 1508) | CXX-Qt 0.10.0 | Our QML may be compiled at first run, costing start-up time once | A CXX-Qt release carrying the fix | `cxx-qt-qml.md` |
| Kirigami's own QML is not compiled ahead of time on desktop | Frameworks 6.32 | Start-up time | KDE compiling it ahead of time on desktop | `kirigami.md` |
| Not defended: Qt and the KDE libraries trust their environment variables and plugin paths | Qt 6.12.1 | A program able to set this program's environment can load code into it | Qt and KDE offering a way to ignore the environment | `qtquick-invariants.md` |
| No Qt shell on Windows on ARM | Craft; Frameworks 6.32 | No interface on that platform; the core, services and command line still build | Our source build shown to work there, or KDE's tooling covering it | `kirigami-verdict.md` |
| `cxx-kde-frameworks` does not build unpatched off Linux, so the start-up functions are declared by us | 0.1.0, macOS only | Nothing, provided our declarations cover the icon theme and the translation context, which the spike took from the patched crate | The crate building unpatched on every platform | `spike-kde.md` |
| Printing has no QML interface | Qt 6.12.1 | Printing needs work of its own | A QML printing interface in Qt or the KDE stack | `qtquick-invariants.md` |
| Rich-text editing in QML is limited | Qt 6.12.1 | The composer's rich-text features are limited | Better rich-text editing in Qt Quick | `qtquick-invariants.md` |

## Departures from the KDE guidelines

| Guideline | What we do | Why | Report |
| --- | --- | --- | --- |
| More than five destinations go in a drawer | Mail folders are a tree in a column | A mail client's folders are its main navigation, are often many and nested, and are used constantly beside the message list | `kirigami-verdict.md` |

## Shim files

| File | Qt class | Why Rust could not write it | CXX-Qt issue to watch |
| --- | --- | --- | --- |
| `crates/shim/cpp/refusing_factory.{h,cpp}`: the network factory that refuses every request, written in stage 0 | `QQmlNetworkAccessManagerFactory` | It is not a `QObject`, so CXX-Qt cannot subclass it (CXX-Qt at `2e0365c`) | None open: KDAB/cxx-qt#824 (non-`QObject` types) closed in 2024 with only `#[qobject]` made optional, KDAB/cxx-qt#819 (overriding a factory's virtual function) closed as answered. |
| `crates/shim/cpp/call_rust.h`: calls a Rust function from C++, for `zganda-test-abort`'s `from-cpp` mode alone, written in stage 0 | None | Not a subclass: the abort test needs C++ that calls Rust, so that a panic there is seen (spec §9.6); no other program calls it | None: it goes when the abort test no longer needs it. |
