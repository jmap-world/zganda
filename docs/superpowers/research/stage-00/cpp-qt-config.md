# C++ and Qt compiler, analyser and build configuration for a strict Qt 6.12 Widgets layer

Read on 2026-12-07. Tags: **[V]** = verified today against the primary source named; **[R]** = recalled or inferred
and not confirmed today (must be measured). Nothing was installed; downloads went to
`/private/tmp/claude-501/s/713062087652/scratchpad/dl-cpp/`.

Shape of the C++ here: `ui/` (widgets, `main`, built by CMake) plus C++ that CXX-Qt generates. One fact shapes
everything below and was found in the source, not the docs: **cxx-qt-build compiles its generated C++ (the
`.cxx.cpp`, moc output and the Qt glue) itself, inside Cargo, through the `cc` crate, not through CMake**
[V: `crates/cxx-qt-build/src/lib.rs` v0.10.0, `setup_cc_builder`: `builder.std("c++17")`, `/Zc:__cplusplus`,
`/permissive-`, `/bigobj`, `-Wa,-mbig-obj`; Qt include paths added with `.include()`, i.e. `-I`, not `-isystem`].
CMake sees only the exported headers (`CXX_QT_EXPORT_DIR`, documented as unstable/SemVer-exempt [V: book
`concepts/build_systems.md`]). So CMake's warning flags, Qt macros, `CMAKE_CXX_CLANG_TIDY` and
`compile_commands.json` do **not** reach the CXX-Qt-generated translation units unless we route them there
(`CXXFLAGS`/`CXX_<target>` environment read by `cc`, or an extra step). That is a gap to close in 6.0.

---

## 1. Recommendation table

| # | Decision | Recommendation | Version / date | Why (one line) |
|---|---|---|---|---|
| 1 | Qt | **Qt 6.12 LTS, pin 6.12.1** | 6.12.0 2026-09-30; 6.12.1 2026-11-22; standard support to 2031-09-30 [V] | The project's floor and the current LTS; 5-year maintenance. Open-source users get the early patch releases only (see §5). |
| 2 | C++ standard | **C++20** (`CMAKE_CXX_STANDARD 20`, `CXX_STANDARD_REQUIRED ON`, `CMAKE_CXX_EXTENSIONS OFF`) for our C++ | CMake 4.5 knows 20/23/26 [V] | Qt 6 officially needs only C++17 but offers `<=>`, `std::chrono` calendar bridges when built as C++20 [V]; every default toolchain is C++20-capable; C++23 buys nothing Qt-side and MSVC only got a proper `/std:c++23` in the Nov 2026 update [V]. CXX-Qt's own C++ is hard-coded C++17 [V]. |
| 3 | Qt build system | **CMake ≥ 3.25 declared; Ninja; `qt_standard_project_setup(REQUIRES 6.12)`; `qt_add_executable`** | Qt 6.12 requires CMake 3.25 to use *and* build Qt [V] | `REQUIRES 6.12` turns Qt CMake policies QTP0001–QTP0008 to NEW [V]. |
| 4 | Compilers (Linux) | **GCC 16.2 and Clang 23.1.7, both in the gate** | GCC 16.2.0 (tag 2026-08-07) [V]; LLVM 23.1.7 2026-12-02 [V] | Different warning sets and different standard libraries (libstdc++ / libc++). Qt's tested Linux matrix is GCC only (GCC 10–15) [V]. |
| 5 | Compilers (macOS) | **Apple Clang (shipping, Xcode ≥ 16) for build+tests; Homebrew LLVM 23 only for clang-tidy, clazy, IWYU-class tools** | Qt: Xcode 16 (macOS 15 SDK), target macOS ≥ 14.4 [V]; Homebrew `llvm` 23.1.7 [V] | Apple Clang is Qt's tested configuration; Apple ships no `clang-tidy`/plugins. This machine: Apple clang 21.0.0 (clang-2100.3.34.2) on Command Line Tools [V, observed]. |
| 6 | Compilers (Windows) | **MSVC 2026 (v14.5x) primary; clang-cl (LLVM 23) as second gate**; arm64 native on both | Qt 6.12 lists MSVC 2026 and 2022 for x64 and ARM64; ARM64EC MSVC 2026 only; MinGW-w64 15.1 x64 only [V]. Qt 6.12 is the last to support Windows 10 [V] | clang-cl is not in Qt's supported list [V by absence]; use it for the Clang-family diagnostics and clang-tidy parity, not for shipping. |
| 7 | Warnings, GCC | `-Wall -Wextra -Wpedantic` plus the explicit extras in §3, `-Werror` in the gate | GCC has no "everything" switch [R] | Enumerate and subtract. |
| 8 | Warnings, Clang | **`-Weverything` minus a short, owner-approved list** | LLVM 23 [V that `-Weverything` exists and is "not recommended" by Clang's own manual] | The project rule is "all on". The manual itself names the contradictions (`-Wc++98-compat*`). |
| 9 | Warnings, MSVC | **`/W4 /permissive- /Zc:__cplusplus /utf-8 /EHsc /WX`**, then try `/Wall` with `/wd` for the noise set | VS 2026 / MSVC 14.5x [V for flag semantics] | `/Wall` is the "all on" form; expect a long, stable exclusion list. |
| 10 | Keeping Qt out of warnings | Imported Qt targets are SYSTEM (CMake default); MSVC `/external:anglebrackets /external:W0 /external:templates-`; `--warning-suppression-mappings` on Clang | CMake 4.5.1 | See §3. |
| 11 | Qt strict macros | **`QT_ENABLE_STRICT_MODE_UP_TO=0x060C00`** plus the five it does *not* cover (§4) | Qt 6.12 | One macro enables 17 sub-macros and also defines `QT_DISABLE_DEPRECATED_UP_TO` [V from `qtconfigmacros.h` v6.12.1]. |
| 12 | clang-tidy | **clang-tidy 23.1.7**, `Checks: '*'` minus owner-granted exclusions, `WarningsAsErrors: '*'`, run by **`run-clang-tidy` over `compile_commands.json`** from a Clang build | 23.1.7 [V] | `CMAKE_CXX_CLANG_TIDY` is the wrong runner for a GCC/MSVC build (see §2.5). |
| 13 | clazy | **clazy 1.17.1**, `clazy-standalone` over `compile_commands.json`, levels `level0,level1,level2` plus every manual check | 1.17.1 (Changelog: 2026-03-22; 1.17: 2026-02-15) [V] | Only analyser that understands Qt semantics; not replaced by clang-tidy [V]. Release lag against LLVM 23 is a risk. |
| 14 | Other analysers | Clang static analyzer **via clang-tidy `clang-analyzer-*`**: yes. `misc-include-cleaner` instead of IWYU: yes. **GCC `-fanalyzer` on C++: no.** cppcheck 2.22.0: optional, measure first. | cppcheck 2.22.0 2026-09-19 [V]; IWYU 0.27 = Clang 23 [V] | GCC 16's own release notes say `-fanalyzer` is "not likely to be usable on production C++ code in this release" [V]. |
| 15 | C++ format | **clang-format 23.1.7**, Qt's `_clang-format` (from `qt/qt5`) as base | 23.1.7 [V]; Qt file at `qt/qt5` tag v6.12.1 [V] | The file Qt itself publishes; WebKit-based, 100 columns. |
| 16 | CMake format | **gersemi 0.29.2**, with `--check` in the gate | 2026-10-01 [V] | Alive. `cmake-format`/`cmake-lint` (cmakelang) is dead: last release 0.6.13, 2020-08-19; repo last pushed 2024-05 [V]. |
| 17 | Sanitizers | ASan+UBSan(+LSan) on Linux and macOS; TSan separately; MSVC ASan x64 only | see §9 | Rust code built with the same sanitizer only on nightly with `-Zbuild-std`; see §9. |
| 18 | CMake | **CMake 4.5.1**, presets schema **13**, Ninja 1.13.2, `CMAKE_EXPORT_COMPILE_COMMANDS=ON`, `CMAKE_COMPILE_WARNING_AS_ERROR`, `CMAKE_LINK_WARNING_AS_ERROR` | 4.5.1 2026-11-19 [V]; Ninja 1.13.2 (Homebrew) [V] | Named presets are the gate's build matrix. |
| 19 | Hardening | OpenSSF set for GCC/Clang (§10); `-fhardened` on GCC where it applies; MSVC `/sdl /GS /guard:cf /CETCOMPAT /DYNAMICBASE /HIGHENTROPYVA /guard:ehcont` | OpenSSF guide dated 2026-08-20 [V] | One written source for every flag, per platform. |

---

## 2. Findings by question

### 2.1 Qt: release, LTS, requirements

- Qt 6.12 LTS released 2026-09-30; 6.12.1 on 2026-11-22. Standard support to 2031-09-30. Supported versions table:
  6.12 (6.12.1), 6.11 (6.11.3, to 2027-03-17), 6.8 LTS (6.8.9, commercial-only patch releases, to 2029-10-08)
  [V: https://doc.qt.io/qt-6.12/qt-releases.html, https://www.qt.io/blog/qt-6.12-released].
- Since 6.8 every fourth minor is LTS (6.8, 6.12, next 6.16); LTS "initial patch releases are also available to open-source
  users, immediate access to LTS releases is limited to commercial customers" [V qt-releases]. For a GPL-3.0-only
  project that means later 6.12.x patch releases may arrive late through distributions or by building from source
  (owner's note, §5).
- **Requirements, Qt 6.12** [V https://doc.qt.io/qt-6.12/supported-platforms.html,
  https://doc.qt.io/qt-6.12/qt6-buildsystem.html, https://doc.qt.io/qt-6.12/whatsnew612.html]:
  - Minimum C++: **C++17** ("Qt 6 officially requires C++17"; WebEngine alone needs C++20) [V cpp20-overview].
  - Minimum CMake: **3.25** for building Qt *and* for using Qt ("Using Qt now requires CMake 3.25 or later") [V].
    Qt's own docs: for most targets 3.25 is the practical version [V cmake-supported-cmake-versions].
  - Linux (tested): Ubuntu 22.04 GCC 11 (x64), 24.04 GCC 13 (x64, arm64), Debian 11 GCC 10 and 12 (x64, arm64),
    RHEL 9.6 GCC 11, RHEL 10 GCC 14, openSUSE 16 GCC 15, SLES 15 SP6 GCC 11. Arm64 desktop Linux reference: Raspberry Pi 5 on
    Ubuntu 24.04. Official binaries built on Ubuntu 24.04 (glibc 2.39); "Linux binary packages are linked against glibc 2.34" [V].
  - macOS: Xcode 16 (macOS 15 SDK) or newer, target macOS 14.4+ including macOS 26, `x86_64`, `x86_64h`, `arm64` [V].
  - Windows: Windows 10 1809+ and 11; x64 with MSVC 2026, MSVC 2022, MinGW-w64 15.1; ARM64 with MSVC 2026/2022;
    ARM64EC with MSVC 2026 (no installer packages). **Qt 6.12 is the last version to support Windows 10** [V].
  - Qt Online Installer 6.12 ships llvm-mingw 22.1.7 and CMake 3.30.5 components (from a user's installer log, weak evidence) [V as quoted].
- Qt 6.12 itself is built with `QT_LEAN_HEADERS=1` for qtbase [V code.qt.io `.cmake.conf`], and strict mode at 6.12 turns
  `QT_LEAN_HEADERS=2` on for users (see §4).
- Homebrew has `qt` 6.12.1 and `qtbase` 6.12.1 [V formulae.brew.sh].

### 2.1b Which C++ standard

Choice: **C++20**, revisit C++23 at the next LTS.

- What limits it: (a) Qt's headers: C++17 floor, C++20 features are opt-in by build standard and Qt promises "no C++20 types in API and ABI"
  [V cpp20-overview], so a C++20 UI against a Qt built as C++17 is expected to work. [R: official binaries are built as C++17; the effect on inline
  functions of the mismatch is not documented; measure with a test that links `QDate` `<=>` use]. (b) Compilers: GCC 16 defaults to `gnu++20`
  [V gcc.gnu.org/gcc-16/changes.html]; VS 2026 makes C++20 the default for new projects [V Microsoft Learn "What's new for MSVC Build Tools"];
  Apple Clang 21 and Clang 23 handle C++20 fully [R]. Qt's older tested distros (GCC 10/11) are not a constraint for us because we build our own toolchain choice.
  (c) **CXX-Qt**: `cxx-qt-build` hard-codes `std("c++17")` for everything it compiles [V]; there is no documented switch in 0.10.0. So two standards coexist in one binary.
  The UI at C++20 includes headers generated for C++17; the generated headers are plain declarations, so this is expected to be fine, but is [R].
- C++23: GCC 16 and Clang 23 have it; MSVC added `/std:c++23` as an alias of `/std:c++23preview` in VS 18.12 (Nov 2026 update) and the
  preview spelling is "deprecated and will be removed" [V Microsoft Learn VS release notes]; before that only `/std:c++latest` (which also enables in-progress C++26).
  CMake maps `CXX_STANDARD 23` to whatever the MSVC in use accepts (CMake ≥ 3.20 knows 23) [V cmake CXX_STANDARD doc].
- C++26: GCC 16 has reflection (`-std=c++26 -freflection`) experimental [V]; Qt has no use. Do not.
- Qt 7: QTBUG-109362 once planned "C++20 mandatory for users of Qt" for "Qt 6.12+" (tentative, mailing-list quote) [V as search snippet]; the Qt 6.12 docs still say C++17. Not a constraint today.

### 2.2 Compilers in the gate, and why more than one

[V unless tagged] Qt tests GCC on Linux, Apple Clang on macOS, MSVC on Windows. The argument for a second compiler per platform:
- Different diagnostic sets: Clang's `-Weverything` includes `-Wunsafe-buffer-usage`, `-Wthread-safety*`, `-Wdocumentation`; GCC has `-Wuseless-cast`,
  `-Wduplicated-branches`, `-Wlogical-op`, `-Wnull-dereference`, `-Wsuggest-override` [R names; confirm each on 16.2]. MSVC has `/analyze` (SAL) [V exists].
- Different standard libraries: libstdc++ `_GLIBCXX_ASSERTIONS` vs libc++ `_LIBCPP_HARDENING_MODE_*`; MSVC STL has its own checked iterators in Debug [V OpenSSF guide for the first two].
- clang-tidy and clazy are Clang front ends: running a Clang compile in the same preset family means the analysed code is the code that builds, and the compile database has Clang flags.
  Running them against a GCC compile database fails on GCC-only flags [R; known behaviour, measure].
- On macOS only one Apple compiler exists; the second is Homebrew LLVM 23. Caveat [R]: Homebrew LLVM's `libc++` differs from the system one; link against the system `libc++` (default) and
  use the Homebrew toolchain only for the analysis builds; do not mix the two in one binary.
- Windows: MSVC + clang-cl catches non-conformance both ways. clang-cl on ARM64 Windows ships in LLVM 23 [R]; ASan story differs (§9).

### 2.3 Warning sets

**GCC 16.2** [R names; the baseline from OpenSSF is V]. Baseline: `-Wall -Wextra -Wpedantic`. OpenSSF adds `-Wformat -Wformat=2 -Wconversion -Wimplicit-fallthrough
-Werror=format-security`, GCC-only `-Wtrampolines`, `-Wbidi-chars=any` [V]. Extras worth switching on (each to be measured on Qt headers and moc output):
`-Wsign-conversion -Wshadow -Wnon-virtual-dtor -Wold-style-cast -Wcast-align -Wcast-qual -Woverloaded-virtual -Wnull-dereference -Wdouble-promotion
-Wuseless-cast -Wduplicated-cond -Wduplicated-branches -Wlogical-op -Wmisleading-indentation -Wextra-semi -Wzero-as-null-pointer-constant -Wsuggest-override
-Wundef -Wredundant-decls -Wunused-macros -Wswitch-enum -Wswitch-default`. `-Weffc++` is noisy and partly contradicts modern style; treat as an exclusion
decision. GCC has no `-Weverything`; the full list is `gcc --help=warnings`.

**Clang 23 / Apple Clang** [V that `-Weverything` "enables all diagnostics", "includes the warnings from -pedantic", "some diagnostics contradict each other, therefore users of
`-Weverything` often disable many such as `-Wno-c++98-compat` and `-Wno-c++-compat`", and Clang's manual "generally [doesn't] recommend" it:
https://releases.llvm.org/23.1.0/tools/clang/docs/UsersManual.html]. Practice: `-Weverything` then `-Wno-` the contradictions, each owner-granted. Usual subtraction candidates [R, measure]:
`-Wc++98-compat`, `-Wc++98-compat-pedantic`, `-Wpre-c++20-compat-pedantic` (and the other `pre-c++NN-compat-pedantic`), `-Wpadded`, `-Wunsafe-buffer-usage`
(very noisy), `-Wglobal-constructors`/`-Wexit-time-destructors` (Qt statics), `-Wweak-vtables`, `-Wswitch-default` vs `-Wcovered-switch-default` (contradict), `-Wmissing-prototypes`
vs C++ (n/a), `-Wctad-maybe-unsupported`, `-Wdocumentation-unknown-command`. Apple Clang's warning set is Clang's of its own (older) base version; flags LLVM 23 has may be unknown to Apple Clang 21 ->
`-Wunknown-warning-option` becomes an error under `-Werror`; guard flags per compiler version in CMake.
Per-file relief without source comments: **`--warning-suppression-mappings=file`** [V in UsersManual], a file-based mechanism that keeps the source clean (fits the "nothing suppressed in source" rule).

**MSVC** [V https://learn.microsoft.com/cpp/build/reference/compiler-option-warning-level]: `/W4` ("recommend ... for a new project it may be best to use /W4 in all compilations"), `/Wall` ("all warnings /W4 shows
plus those off by default"), `/WX` (compiler) and linker `/WX` separately ("specifying /WX for the compilation doesn't imply /WX in effect for the link phase"), `/wd`, `/we`, `/w1..4nnnn`.
`/permissive-` is implied by `/std:c++20` [V]. Add `/Zc:__cplusplus` (Qt tooling reads `__cplusplus`; CXX-Qt itself passes it [V]), `/utf-8`, `/EHsc`, `/Zc:preprocessor` [R].
Expected `/Wall` noise to subtract [R]: C4514, C4710, C4711, C4820, C5045 (Spectre), C4464, C4868, C4365/C4242 depending on Qt headers.
`/analyze` (PREfast/SAL) is the MSVC static analyser [V exists]; heavy.

**Warnings as errors** [V]: `CMAKE_COMPILE_WARNING_AS_ERROR` (since CMake 3.24; initialises `COMPILE_WARNING_AS_ERROR` per target);
`CMAKE_LINK_WARNING_AS_ERROR` (since 4.0). OpenSSF: blanket `-Werror` "should **not** be used ... when **distributing** source code, as it creates a dependency on specific
toolchain vendors and versions"; use it during development; selective `-Werror=<flag>` for distribution [V]. Hence: ON in `dev`, `ci` and gate presets; OFF in the release/packager preset. Owner's choice (§5).

**Keeping third-party and Qt headers out**:
- `find_package(Qt6)` imported targets give SYSTEM include directories by default; target property `SYSTEM` (and deprecated `IMPORTED_NO_SYSTEM`) control it [V cmake docs]. Verify per compiler that
  CMake emitted `-isystem` (GCC/Clang) or `/external:I` (MSVC) in `compile_commands.json` [R for MSVC details].
- MSVC: `/external:anglebrackets /external:W0` and `/external:templates-` (re-enables warnings from external templates instantiated in our code — a trade-off: more real findings, more Qt noise) [V
  https://learn.microsoft.com/cpp/build/reference/external-external-headers-diagnostics].
- Clang: `-isystem` already silences; `-Wsystem-headers` is off by default [V]; never enable. `--warning-suppression-mappings` for files [V].
- moc output (`mocs_compilation.cpp`, `moc_*.cpp`, `qrc_*.cpp`, `*_autogen`) lives in the build tree. The autogen include directory is SYSTEM by default (policy CMP0151, property
  `AUTOGEN_USE_SYSTEM_INCLUDE`, since 3.27) [V]. The `.cpp` files themselves are still compiled with our flags; if `-Weverything`/`/Wall` fires there, per-file relief is the only route
  (`--warning-suppression-mappings`, or `set_source_files_properties(... COMPILE_OPTIONS ...)` on the autogen file) [R: measure whether it fires].
- There is no `QT_NO_...` macro that silences Qt's warnings. `QT_NO_DEPRECATED_WARNINGS` hides deprecation warnings: **do not define it** [V semantics].

### 2.4 Qt strictness macros (Qt 6.12)

Sources: `qtconfigmacros.h` at tag v6.12.1 [V https://raw.githubusercontent.com/qt/qtbase/v6.12.1/src/corelib/global/qtconfigmacros.h]; docs
https://doc.qt.io/qt-6.12/qtglobal.html, qtdeprecationmarkers.html, qstring.html, qbytearray.html, qurl.html, qobject.html.

**`QT_ENABLE_STRICT_MODE_UP_TO=0x060C00`** (since 6.8). Value is a `QT_VERSION_CHECK` number. "This macro should always be set to the minimum Qt version that your project wants to support"
(docs). It also defines `QT_DISABLE_DEPRECATED_UP_TO` to the same value if you did not [V]. Exactly what the header defines, by threshold:

| Threshold | Macros it defines |
|---|---|
| ≥ 6.12.0 | `QT_LEAN_HEADERS=2` (drops certain transitive includes in public headers), `QT_NO_DISCONNECT_CONST_CONNECTION`, `QT_NO_QPAIR` (removes `QPair`, `qMakePair`; use `std::pair`), `QT_NO_SINGLE_ARGUMENT_QHASH_OVERLOAD` |
| ≥ 6.0.0 | `QT_NO_FOREACH`, `QT_NO_CAST_TO_ASCII`, `QT_NO_CAST_FROM_BYTEARRAY`, `QT_NO_URL_CAST_FROM_STRING`, `QT_NO_NARROWING_CONVERSIONS_IN_CONNECT`, `QT_NO_JAVA_STYLE_ITERATORS` |
| ≥ 6.6.0 | `QT_NO_QEXCHANGE` |
| ≥ 6.7.0 | `QT_NO_CONTEXTLESS_CONNECT` |
| ≥ 6.8.0 | `QT_NO_QASCONST`, `QT_USE_NODISCARD_FILE_OPEN` (unless `QT_NO_USE_NODISCARD_FILE_OPEN` is defined) |
| ≥ 6.9.0 | `QT_NO_QSNPRINTF` |

**Not covered by strict mode (must be added by us)**: `QT_NO_CAST_FROM_ASCII`, `QT_NO_KEYWORDS`, `QT_USE_QSTRINGBUILDER`, `QT_RESTRICTED_CAST_FROM_ASCII`, and (gone) `QT_STRICT_ITERATORS`.
There is **no single macro** that turns on the whole set.

What each does [V, docs unless noted]:
- `QT_NO_CAST_FROM_ASCII`: disables implicit conversion from `char*` to `QString` and from `char`/`unsigned char` to `QChar`. Needs `QStringLiteral`, `u"..."_s`, `QLatin1StringView`.
- `QT_NO_CAST_TO_ASCII`: disables implicit `QString` to `char*`.
- `QT_RESTRICTED_CAST_FROM_ASCII`: softer form; allows `QChar(char)`, `QString(const char(&)[N])`, `operator=(const char(&)[N])`; undefined for non-7-bit, non-literal or embedded-NUL data. **`qstring.h` has `#error` if both `QT_NO_CAST_FROM_ASCII` and `QT_RESTRICTED_CAST_FROM_ASCII` are defined** [V v6.12.1]. A contradicting pair: keep `QT_NO_CAST_FROM_ASCII`.
- `QT_NO_CAST_FROM_BYTEARRAY`: no implicit `QByteArray` to `const char*`/`const void*`.
- `QT_NO_URL_CAST_FROM_STRING`: no implicit `QString`/`char*` to `QUrl`.
- `QT_NO_NARROWING_CONVERSIONS_IN_CONNECT`: for PMF-style `connect`, narrowing and float-to-integral argument conversions between signal and slot are errors.
- `QT_NO_FOREACH`: removes `foreach`/`Q_FOREACH`.
- `QT_NO_KEYWORDS`: removes `signals`, `slots`, `emit`, `foreach`, `forever` keyword macros; use `Q_SIGNALS`, `Q_SLOTS`, `Q_EMIT`. Open item: whether CXX-Qt-generated C++ uses only `Q_*` forms [R: measure].
- `QT_USE_QSTRINGBUILDER`: `+` on strings becomes `%` (QStringBuilder); `auto` then deduces a builder type (docs warn). Interacts with clazy `auto-unexpected-qstringbuilder`.
- `QT_STRICT_ITERATORS`: **no occurrence in `qlist.h`, `qarraydatapointer.h`, `qstring.h`, `qchar.h`, `qcontainerfwd.h`, `qobject.h`, `qhash.h`, `qiodevice.h` at v6.12.1** [V by grep of those headers]. Treat as gone; clazy still has a `strict-iterators` level-0 check [V]. Not checked: other modules.
- `QT_NO_CONTEXTLESS_CONNECT`: removes the 3-argument `connect(sender, signal, functor)` overload (no context object).
- `QT_NO_DISCONNECT_CONST_CONNECTION` (6.12): removes `disconnect(const QMetaObject::Connection&)`.
- `QT_USE_NODISCARD_FILE_OPEN` / `QT_NO_USE_NODISCARD_FILE_OPEN`: `open()` on file I/O classes is `[[nodiscard]]`; the `NO_` form opts out of the strict-mode default [V header].
- `QT_NO_QASCONST`, `QT_NO_QEXCHANGE`, `QT_NO_QSNPRINTF` (docs: "qsnprintf() and qvsnprintf()" removed), `QT_NO_QPAIR`, `QT_NO_JAVA_STYLE_ITERATORS`, `QT_NO_SINGLE_ARGUMENT_QHASH_OVERLOAD`: remove the named API.
- `QT_DISABLE_DEPRECATED_UP_TO=0x060C00`: removes APIs deprecated up to that version (replaces `QT_DISABLE_DEPRECATED_BEFORE`, deprecated since 6.5). In static builds Qt itself must use the same level (linker errors otherwise) [V docs].
- `QT_WARN_DEPRECATED_UP_TO`: limits deprecation *warnings* to versions above the given one. Leave undefined (all warnings on).
- `QT_NO_DEPRECATED_WARNINGS`: suppresses deprecation warnings; do not define. `QT_DEPRECATED_WARNINGS`: no effect since 5.13 [V].
- `QT_LEAN_HEADERS`: set to 2 by strict mode at ≥ 6.12; source-compatibility effect: missing transitive includes become errors, so include what you use [V table row "Certain transitive includes..."].
- Others worth adding [R]: `QT_NO_CAST_FROM_ASCII` already above; `QT_FORCE_ASSERTS` keeps `Q_ASSERT` in release; `QT_NO_DEBUG` is set by the build type (also by `cc` in CXX-Qt when not debug [V]).
  Runtime: `QT_FATAL_WARNINGS=1` and `QT_LOGGING_RULES` for tests [R].
- Where to set: `target_compile_definitions(zganda_ui PRIVATE QT_ENABLE_STRICT_MODE_UP_TO=0x060C00 QT_NO_CAST_FROM_ASCII QT_NO_KEYWORDS QT_USE_QSTRINGBUILDER)`. They must also reach the CXX-Qt `cc` compile (§top).

### 2.5 clang-tidy

- **Version 23.1.7** (2026-12-02) [V github.com/llvm/llvm-project releases]; Homebrew `llvm` 23.1.7 and `clang-format` 23.1.7 [V].
- Check inventory in 23.1.0 docs [V https://releases.llvm.org/23.1.0/tools/clang/tools/extra/docs/clang-tidy/checks/list.html; counts from the page's hrefs, 471 pages including `clang-analyzer` and aliases not counted]:
  abseil 20, altera 5, android 15, boost 2, bugprone 109, cert 42, concurrency 2, cppcoreguidelines 43, darwin 2, fuchsia 9, google 20, linuxkernel 1, llvm 15, llvmlibc 4, misc 29, modernize 49, mpi 2, objc 9, openmp 2,
  performance 22, portability 6, readability 62, zircon 1; plus `hicpp-*` aliases and `clang-analyzer-*` (the Clang static analyzer, ~100 checkers).
- **`Checks: '*'` in practice**: enables everything in the binary except `clang-analyzer` *alpha* checkers (needs `-allow-enabling-analyzer-alpha-checkers` in `run-clang-tidy` [V flag exists]) and checks whose
  prerequisites are missing; options-less checks like `readability-identifier-naming` do nothing until configured (so "on" means "configured"). Checks needing
  configuration: `readability-identifier-naming`, `readability-identifier-length`, `readability-magic-numbers`, `misc-include-cleaner` (ignored headers), `cppcoreguidelines-macro-usage`, `bugprone-easily-swappable-parameters`,
  `llvmlibc-*`, `portability-restrict-system-includes`.
- **Groups meant for other code bases** [V names; behaviour from check descriptions, measure on a build]:
  - Fire only when the specific API appears, so harmless to leave on: `abseil-*`, `boost-*`, `mpi-*`, `openmp-*`, `objc-*`, `google-objc-*`, `darwin-*`, `altera-kernel-name-restriction`, `altera-single-work-item-barrier`,
    `altera-id-dependent-backward-branch`, `android-cloexec-*` (flag raw `open`, `socket`, `pipe`… calls without `O_CLOEXEC`; relevant to POSIX call sites we may have, not on Windows), `linuxkernel-must-check-errs`, `zircon-temporary-objects`.
  - Fire on ordinary application code and conflict with Qt/modern C++ (these are the real exclusion candidates): `fuchsia-default-arguments-calls`, `fuchsia-default-arguments-declarations`, `fuchsia-overloaded-operator`,
    `fuchsia-multiple-inheritance`, `fuchsia-virtual-inheritance`, `fuchsia-statically-constructed-objects`, `fuchsia-header-anon-namespaces`, `fuchsia-temporary-objects`, `fuchsia-trailing-return`;
    `llvmlibc-restrict-system-libc-headers` (flags every system header include), `llvmlibc-callee-namespace`, `llvmlibc-implementation-in-namespace`, `llvmlibc-inline-function-decl`;
    `altera-struct-pack-align`, `altera-unroll-loops`; `llvm-header-guard`, `llvm-include-order`, `llvm-namespace-comment`, `llvm-qualified-auto`, `llvm-else-after-return`; `google-build-using-namespace`,
    `google-runtime-int`, `google-readability-todo`, `google-readability-casting`.
  - Qt interaction: `cppcoreguidelines-owning-memory` (Qt parent-owned `new`), `cppcoreguidelines-pro-type-vararg`, `readability-redundant-access-specifiers` and `readability-convert-member-functions-to-static`
    around `signals:`/`slots:` and moc-visible members, `misc-non-private-member-variables-in-classes`, `misc-include-cleaner` vs Qt umbrella headers, `bugprone-easily-swappable-parameters`,
    `cppcoreguidelines-special-member-functions` vs `QObject` non-copyability [R].
- **Contradicting pairs** [V = both checks exist and the description of one is verified; the rest by description, measure]:
  - `modernize-use-trailing-return-type` vs `fuchsia-trailing-return` [V: fuchsia text "Functions that have trailing returns are disallowed"]. Keep one (owner's choice; Qt style uses leading returns).
  - `fuchsia-default-arguments-*` vs the Qt idiom of default arguments; `google-default-arguments` (virtual only) is compatible.
  - `misc-use-anonymous-namespace` vs `llvm-prefer-static-over-anonymous-namespace` [both exist V; opposed by description].
  - `llvm-header-guard`/`llvm-include-order` vs Qt style + clang-format include handling (Qt's `_clang-format` has `SortIncludes: false`) and `portability-avoid-pragma-once` (demands guards) [V all exist].
  - `readability-braces-around-statements` family vs `google-readability-braces-around-statements`: aliases, not contradictions.
  - `cppcoreguidelines-avoid-magic-numbers` = alias of `readability-magic-numbers`; `hicpp-*` and `cert-*` mostly aliases; duplicates are not contradictions but double-report; harmless.
  - Clang `-Wswitch-default` vs `-Wcovered-switch-default`; `-Wc++98-compat` vs C++20; `modernize-avoid-c-arrays` vs `cppcoreguidelines-avoid-c-arrays` (alias).
- **`WarningsAsErrors: '*'`** is a key in `.clang-tidy` [V], as is `HeaderFilterRegex`, `ExcludeHeaderFilterRegex` ("Must be used together with --header-filter. Diagnostics from the main file of each translation unit
  are always displayed" [V]), `SystemHeaders`, `InheritParentConfig`, `FormatStyle`, `User`, `CheckOptions`, `ExtraArgs`, `ExtraArgsBefore`, `RemovedArgs`, `HeaderFileExtensions`, `ImplementationFileExtensions`, `CustomChecks` (experimental, clang-query based) [V on the dev docs page https://clang.llvm.org/extra/clang-tidy/].
  Header scope: `HeaderFilterRegex: '^.*/ui/.*'` (our headers only) and `ExcludeHeaderFilterRegex` for CXX-Qt's exported headers directory, e.g. the build-tree path. System headers (Qt, std) are dropped by default (`SystemHeaders: false`).
- **Keeping generated sources and moc output out** [V CMake docs]: with `CMAKE_CXX_CLANG_TIDY`, set `SKIP_LINTING ON` on a source (CMake ≥ 3.27; honoured by `<LANG>_CLANG_TIDY`, `_CPPCHECK`, `_CPPLINT`, `_INCLUDE_WHAT_YOU_USE`). With
  `run-clang-tidy` (23.1.7 flags: `-p`, `-checks`, `-header-filter`, `-exclude-header-filter`, `-source-filter`, `-line-filter`, `-warnings-as-errors`, `-quiet`, `-extra-arg`, `-extra-arg-before`, `-config-file`, `-export-fixes`, `-allow-no-checks`,
  `-allow-enabling-analyzer-alpha-checkers`, `-load` [V from the script]), pass a file list or `-source-filter '^(?!.*(autogen|mocs_compilation|moc_|qrc_)).*$'`, and give clang-tidy the `ui/` dir only.
- **CMake integration versus `run-clang-tidy`**: `CMAKE_CXX_CLANG_TIDY` runs per compile via the launcher "along with the compiler" and "report[s] a warning if the tool reports any problems" [V]; if the command line has `-p` it is invoked
  without the `--`+compile line [V, since 3.25]. Drawbacks [R]: re-runs on every rebuild, serialises with compiles, breaks on GCC-only/MSVC-only flags and on PCH, and CMake's exit-code handling of `WarningsAsErrors` must be measured. Recommendation:
  `run-clang-tidy -p build/clang-tidy-preset` over `compile_commands.json` from a Clang preset, with `CMAKE_EXPORT_COMPILE_COMMANDS=ON` (Makefile and Ninja generators only; the Visual Studio generators do not emit it [R]).
- **Forbidding `NOLINT`**: **no clang-tidy option disables NOLINT handling** [V: I read the options list in the dev docs and the `run-clang-tidy.py` argument list; none exists]. The docs describe `NOLINT`, `NOLINTNEXTLINE`, `NOLINTBEGIN/END`; mismatched BEGIN/END raise a `clang-tidy-nolint` error [V]. Enforce by a gate
  step that fails on `grep -rE 'NOLINT|clazy:|#pragma (clang|GCC) diagnostic|#pragma warning|// cppcheck-suppress|IWYU pragma'` in owned sources (`rg` in the justfile). Inline cppcheck suppression is already off unless `--inline-suppr` is passed [V manual line 634].
- 23.1 additions worth knowing [V release notes]: new `bugprone-assignment-in-selection-statement`, `bugprone-missing-end-comparison`, `bugprone-unsafe-to-allow-exceptions`, `misc-static-initialization-cycle`, `modernize-use-std-bit`, `modernize-use-string-view`,
  `modernize-use-structured-binding`, `performance-string-view-conversions`, `performance-use-std-move`, `readability-trailing-comma`, `readability-redundant-nested-if`; renames: `google-explicit-constructor` and `cppcoreguidelines-explicit-constructor` -> `misc-explicit-constructor`, `performance-faster-string-find` -> `performance-prefer-single-char-overloads`, `cert-exp45-c` -> `bugprone-assignment-in-selection-statement`.
  A check set pinned by `*` therefore **changes with every LLVM major**: pin LLVM in `mise.toml`/Brewfile and re-run the exclusion review on each upgrade.
- Useful: `--verify-config`, `--explain-config`, `--enable-check-profile`, `--experimental-sarif-export` [V options list].

### 2.6 clazy

- **Version 1.17.1** (Changelog: "Released: 2026-03-22"); 1.17 on 2026-02-15 [V Changelog on master; https://apps.kde.org/clazy/]. 1.18 is "TBD" on master with new checks (`modernize-overloaded-connects`, `modernize-list-initialization`, `cache-model-rolenames`),
  `clazy-standalone -line-filter`, the `run-clazy-clang-tidy` wrapper, and "later LLVM 22.x" fixes [V Changelog]. Commits continue to 2026-09-22 in `src/` [V GitHub API]; translation commits to 2026-12-02. Maintained by KDE (hosted at invent.kde.org/sdk/clazy; GitHub mirror `KDE/clazy`), licence LGPL-2.0-or-later [V Homebrew formula].
- **LLVM support**: 1.16.1 note: "supports LLVM versions 19 to 21"; 1.17 "Update minimum Clang/LLVM to 19", "Make project compile with LLVM22", "C++20 is now required for compilation", "qt6-* porting checks are removed" [V Changelog]. **No release names LLVM 23 support; LLVM 23.1.0 shipped 2026-08-25.** Homebrew builds 1.17.1 against its unversioned `llvm` (23.1.7) and ships bottles [V formula], so it at least compiles; whether every check works on 23 is [R, measure].
- **Qt 6**: yes (`qt6-*` porting checks removed because Qt 6 is the baseline; `qstring-ref` moved to manual as not Qt 6 compatible) [V]. 1.16.1 fixed `readlock-detaching` for Qt 6.11 [V].
- **Levels** [V README on master; counts from the list]: level0 (29 checks), level1 (24, default), level2 (15), manual (31).
  - Level 0: connect-by-name, connect-non-signal, connect-not-normalized, container-anti-pattern, empty-qstringliteral, fully-qualified-moc-types, lambda-in-connect, lambda-unique-connection, lowercase-qml-type-name, mutable-container-key, no-module-include, overloaded-signal, qcolor-from-literal, qdatetime-utc, qenums, qfileinfo-exists, qgetenv, qmap-with-pointer-key, qstring-arg, qstring-comparison-to-implicit-char, qstring-insensitive-allocation, qt-macros, strict-iterators, temporary-iterator, unused-non-trivial-variable, use-static-qregularexpression, writing-to-temporary, wrong-qevent-cast, wrong-qglobalstatic.
  - Level 1: auto-unexpected-qstringbuilder, child-event-qobject-cast, connect-3arg-lambda, const-signal-or-slot, detaching-temporary, foreach, incorrect-emit, install-event-filter, modernize-overloaded-connects, non-pod-global-static, overridden-signal, post-event, qdeleteall, qhash-namespace, qlatin1string-non-ascii, qproperty-without-notify, qstring-left, range-loop-detach, range-loop-reference, readlock-detaching, returning-data-from-temporary, rule-of-two-soft, skipped-base-method, virtual-signal.
  - Level 2: base-class-event, copyable-polymorphic, ctor-missing-parent-argument, function-args-by-ref, function-args-by-value, global-const-char-pointer, implicit-casts, missing-qobject-macro, missing-typeinfo, old-style-connect, qstring-allocations, returning-void-expression, rule-of-three, static-pmf, virtual-call-ctor.
  - Manual: assert-with-side-effects, cache-model-rolenames, compare-member-check, container-inside-loop, detaching-member, heap-allocated-small-trivial-type, ifndef-define-typo, isempty-vs-count, jni-signatures, modernize-list-initialization, qbytearray-conversion-to-c-style, qhash-with-char-pointer-key, qproperty-type-mismatch, qrequiredresult-candidates, qstring-ref, qstring-varargs, qt-keyword-emit, qt-keywords, qvariant-template-instantiation, raw-environment-function, reserve-candidates, sanitize-inline-keyword, signal-with-return-value, thread-with-slots, tr-non-literal, unexpected-flag-enumerator-value, unneeded-cast, unused-result-check, use-arrow-operator-instead-of-data, use-chrono-in-qtimer, used-qunused-variable.
  - "Every check" therefore means `-checks=level0,level1,level2` plus each manual name, or `-checks=` listing all names [V syntax `clazy-standalone -checks=...,level0 -p compile_commands.json`; levels combine with names, `no-<check>` removes].
  - Probable contradictions with our macro choices [R]: `qt-keywords` (manual) says "use Q_SIGNALS" (consistent with `QT_NO_KEYWORDS`); `old-style-connect` vs `connect-3arg-lambda`/`lambda-in-connect` (consistent with `QT_NO_CONTEXTLESS_CONNECT`); `function-args-by-value` vs `function-args-by-ref` (level 2, opposite directions by size threshold, not exact contradictions); `qstring-allocations` vs `QT_NO_CAST_FROM_ASCII` (the latter forces what the check asks for); `implicit-casts`, `qstring-arg`.
- **Running** [V README]: (a) compiler plugin: `clazy` wrapper, or `-Xclang -load -Xclang ClazyPlugin.so -Xclang -add-plugin -Xclang clazy`, `CLAZY_CHECKS` env var; recommended "disable pre-compiled headers and don't use ccache";
  (b) `clazy-standalone -checks=... -p compile_commands.json file.cpp` — "be sure the clazy-standalone binary is located in the same folder as the clang binary" (resource-dir lookup); on macOS ensure the `clang` it uses is not Apple's (the README's `clang++ '-###'` check); (c) optional **clang-tidy plugin** `ClazyClangTidy` loaded with `-load=ClazyClangTidy.so`: "Checks need to be enabled explicitly ... one can not specify levels" [V]; wrapper `run-clazy-clang-tidy` (1.18, unreleased) also skips `mocs_compilation.cpp` [V Changelog + script].
- **Are clazy's checks in clang-tidy proper?** No. No Qt/clazy module exists in the 23.1.0 check list (modules enumerated above) [V]. Only the plugin route.
- **Install** [V Homebrew; rest from README]: macOS `brew install clazy` (formula 1.17.1, bottles for arm64 Tahoe/Sequoia/Sonoma and Intel Sonoma, depends on `llvm`) [V]; also MacPorts and a `kde-mac` tap in the README (stale). Linux: distro packages exist for Debian/Ubuntu/Fedora/Arch/openSUSE (README lists build deps) [R for exact versions; the AppImage `Clazy-x86_64.AppImage` is mentioned in README [V]]. **Windows: no official binary evidence found.** README gives a manual LLVM build with `-DLLVM_EXPORT_SYMBOLS_FOR_PLUGINS=ON`, copying `clang.lib`, and `clazy-cl.bat`; the repo has `windows-package/` and `clazy-cl.bat` [V present]. Qt Creator (21) bundles clazy support [R]. For Windows, plan for building clazy-standalone from source against LLVM 23, or running clazy only on Linux and macOS and treating Windows as covered by the Linux compile (the UI code is identical) — owner's choice (§5).

### 2.7 Other analysers

| Tool | Verdict | Evidence |
|---|---|---|
| Clang static analyzer | **Yes, through clang-tidy `clang-analyzer-*`** (no separate scan-build step); alpha checkers stay off | Checkers listed in the clang-tidy list [V]; alpha need explicit flag [V]. Cross-TU analysis is not available through plain clang-tidy [R]. |
| GCC `-fanalyzer` for C++ | **No** | GCC 16: "usable on simple C++ examples ... due to scaling issues it is not likely to be usable on production C++ code in this release" [V https://gcc.gnu.org/gcc-16/changes.html]. |
| cppcheck 2.22.0 | **Optional; measure.** Has `cfg/qt.cfg` [V], `--project=compile_commands.json`, GPL, inline suppressions off by default [V manual]. Overlaps clang-tidy; the premium MISRA/CERT add-ons are not free | 2.22.0 on 2026-09-19 [V]. The repository now lives under `cppcheck-opensource/cppcheck` [V link in manual]. |
| include-what-you-use 0.27 | **No; use `misc-include-cleaner`** (in clang-tidy 23 [V]) | IWYU 0.27 pairs with Clang 23 [V]; Qt's umbrella-header habits need mapping files either way. Strict-mode `QT_LEAN_HEADERS=2` makes include hygiene mandatory anyway. |
| Qt tools | `QAbstractItemModelTester` (already in ARCHITECTURE §17), Qt Test, `QT_FATAL_WARNINGS=1` [R], offscreen platform `QT_QPA_PLATFORM=offscreen` [R]; moc's own warnings | `qmllint` irrelevant |
| MSVC `/analyze` | Optional on Windows; measure noise on Qt headers (SAL) | exists [V]; signal unknown |

### 2.8 Formatting

- **clang-format 23.1.7** [V Homebrew; LLVM release 2026-12-02]. Pin together with clang-tidy (same LLVM).
- **Qt's style**: the `_clang-format` is in the **`qt/qt5` repository** (not qtbase, not qtrepotools) [V HTTP 200 for `https://raw.githubusercontent.com/qt/qt5/v6.12.1/_clang-format`; `qtbase/.clang-format` and
  `qtrepotools/.../_clang-format` return 404]. Content [V read]: `BasedOnStyle: WebKit`, `Standard: c++17`, `ColumnLimit: 100`, `PointerBindsToType: false`, `BreakBeforeBraces: Custom` with braces on a new line after class/struct/function only,
  `ConstructorInitializerAllOnOneLineOrOnePerLine: true`, `ContinuationIndentWidth: 8`, `NamespaceIndentation: None`, `IndentPPDirectives: AfterHash`, `AllowShortFunctionsOnASingleLine: Inline`, **`SortIncludes: false`**, `ForEachMacros [foreach, Q_FOREACH, ...]`, `FixNamespaceComments: true`, `ReflowComments: false`. Change `Standard` to `c++20`.
  KDE's `.clang-format` (used by clazy itself, MIT-licensed text, also `.editorconfig`) is an alternative [V present in the clazy tree]; KDE's wider style is [R] not fetched. Recommendation: Qt's, because the Qt headers the code reads use it; sorting includes is then done by `misc-include-cleaner`/review rather than clang-format.
- **CMake**: **gersemi 0.29.2** (2026-10-01; PyPI, requires Python ≥ 3.8; Homebrew formula `gersemi` 0.29.2) [V]. **cmake-format / cmake-lint (cmakelang)** last release 0.6.13 on 2020-08-19; the GitHub repo's last push was 2024-05-01 [V]: treat as dead. CMake's own lint: configure with `-Werror=dev -Werror=deprecated` and `--warn-uninitialized`; CMake 4.5 added `cmake_diagnostic()`, `-Wstrict` and a presets `warnings` object [V release notes] — try `-Wstrict`.

### 2.9 Sanitizers

| Sanitizer | Linux x64/arm64 | macOS arm64/x64 | Windows x64 | Windows arm64 |
|---|---|---|---|---|
| ASan | GCC and Clang `-fsanitize=address` [V OpenSSF] | Apple Clang and Homebrew LLVM [R] | MSVC `/fsanitize=address`, **x86 and x64 only**: "Current support is limited to x86 and x64 on Windows 10 or later" (error MSB8058) [V Learn] | **Not on MSVC.** clang-cl ASan on arm64 [R, unknown]. |
| UBSan | `-fsanitize=undefined` GCC 4.9+/Clang 3.3+ [V OpenSSF] | Apple Clang [R] | **Not offered by MSVC** (only `address`, `kernel-address`, `fuzzer`) [V Learn syntax list]; clang-cl [R] | [R] |
| LSan | `-fsanitize=leak`, and on by default inside ASan on Linux [V OpenSSF, Rust docs] | Via `ASAN_OPTIONS=detect_leaks=1`; Rust docs list standalone LSan only for `x86_64-apple-darwin`, not `aarch64-apple-darwin` [V Rust unstable book]; whether Apple Clang on arm64 leak-checks is [R, measure] | no | no |
| TSan | GCC and Clang [V]; cannot be combined with ASan | Apple Clang, `aarch64-apple-darwin` listed by Rust [V] | none | none |

- **Rust must be built with the same sanitizer or the report is weak/false.** The Rust unstable book: ASan "works with non-instrumented code although it will impede its ability to detect some bugs"; **TSan "needs to be aware of all synchronization operations ... Using it without instrumenting all the program code can lead to false positive reports"**, and does not support `std::sync::atomic::fence`; MSan needs everything instrumented [V]. Rust sanitizers need **nightly** (`-Zsanitizer=...`), `-Zbuild-std`, and `--target`; with `--target` given, RUSTFLAGS do not apply to build scripts and proc macros (what you want) [V]. Rust-documented targets: ASan on aarch64/x86_64 Linux and macOS; LSan Linux (both) and x86_64-apple-darwin; TSan Linux both, macOS both; **no Windows MSVC target is listed for any of them** [V]. Rust's use with other-language sanitizers needs `external-clangrt`, "see the section on working with other languages" [V mention]; I did not read that section in full.
- Friction with Qt [R, from experience, measure]: leak reports from fontconfig, GTK/dbus, Mesa/GL drivers and `QCoreApplication` statics -> a suppression file for LSan (an "exclusion" by the owner's rules); `QT_QPA_PLATFORM=offscreen` removes most; Qt built without sanitizers is fine for ASan/UBSan, but for TSan Qt itself (and libc++/libstdc++ internals) should be instrumented or false positives occur — Qt's own CI uses its sanitizer configure options.
- The CXX-Qt-generated C++ is compiled in Cargo, so sanitizer flags must reach it through `CXXFLAGS`/`CFLAGS` env, or the C++ side of the bridge is uninstrumented. The ASan runtime must be linked **once**: link with the C++ driver (`clang++ -fsanitize=address`) and make Rust use the same runtime (`-Zexternal-clangrt` if the Rust nightly's own bundled runtime clashes) [V option exists; mix-up risk R].
- Fuzzing: `/fsanitize=fuzzer` (MSVC, experimental) [V]; not for the thin C++ layer.

### 2.10 CMake, presets, hardening

- **CMake 4.5.1** (2026-11-19; 4.5.0 on 2026-11-12) [V GitHub releases]; Homebrew `cmake` 4.5.1 [V]. Presets schema up to **13** in 4.5 (`${configurePresetName}` macro, `warnings` object) [V]. Qt requires only 3.25, so `cmake_minimum_required(VERSION 3.25)` would be the *floor*; the gate pins 4.5.x through `mise.toml`.
- **Presets**: `configurePresets` named per gate leg, e.g. `dev` (Ninja, Debug, `-Werror`, `CMAKE_EXPORT_COMPILE_COMMANDS=ON`), `gcc-asan`, `clang-ubsan`, `clang-tsan`, `clang-tidy` (Clang compile DB for run-clang-tidy/clazy), `release-hardened`, `msvc`, `clang-cl`; `buildPresets`, `testPresets` (labels for fast/slow tests), `workflowPresets`
  for `just ci` mirrored in CI; `condition` blocks per host OS; `inherits` for shared hidden bases. Windows: use Ninja with the MSVC environment; Visual Studio generators emit no `compile_commands.json` [R].
- `qt_standard_project_setup(REQUIRES 6.12)`: sets `CMAKE_AUTOMOC`/`CMAKE_AUTOUIC`, includes `GNUInstallDirs`, `USE_FOLDERS`, on Windows `CMAKE_RUNTIME_OUTPUT_DIRECTORY`, adds `$ORIGIN` RPATHs on non-Apple Unix, and sets policies QTP0001–QTP0008 (REQUIRES 6.12 -> all NEW) [V]. Call after the first `find_package(Qt6 ... COMPONENTS Core)` and before targets [V]. `qt_add_executable` + `qt_finalize_target` (automatic since Qt 6.3 for `qt_add_executable`) [R].
- **Hardening** (OpenSSF *Compiler Options Hardening Guide for C and C++*, 2026-08-20 [V https://github.com/ossf/wg-best-practices-os-developers/blob/main/docs/Compiler-Hardening-Guides/Compiler-Options-Hardening-Guide-for-C-and-C++.md]):
  - Base (GCC/Clang): `-O2 -Wall -Wformat -Wformat=2 -Wconversion -Wimplicit-fallthrough -Werror=format-security -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=3 -D_GLIBCXX_ASSERTIONS -D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_FAST -fstrict-flex-arrays=3 -fstack-clash-protection -fstack-protector-strong -Wl,-z,nodlopen -Wl,-z,noexecstack -Wl,-z,relro -Wl,-z,now -Wl,--as-needed -Wl,--no-copy-dt-needed-entries`.
  - Add: GCC `-Wtrampolines -fzero-init-padding-bits=all`; executables `-fPIE -pie`; x86_64 `-fcf-protection=full -fzero-call-used-regs=used-gpr`; aarch64 `-mbranch-protection=standard -fzero-call-used-regs=used-gpr`;
    production `-fno-delete-null-pointer-checks -fno-strict-overflow -fno-strict-aliasing -ftrivial-auto-var-init=zero`; development `-Werror`.
  - `-fhardened` (GCC 14.0+, `-Whardened` warns on downgrades; "set may change between major releases; `--help=hardened` shows it") [V]. `_FORTIFY_SOURCE` needs `-O1` or higher [V].
  - `_GLIBCXX_DEBUG` changes the ABI of std containers; do **not** use with Qt/Rust interop; `_LIBCPP_HARDENING_MODE` does not affect the ABI [V]. libc++ modes: fast, extensive, debug, none (libc++ ≥ 18.1) [V]. Use fast in release, extensive/debug in the sanitizer legs.
  - Per platform: macOS supports `-fstack-protector-strong`, `_FORTIFY_SOURCE`, libc++ hardening, arm64 branch protection [R, measure]; Apple's `ld` rejects GNU `-z` flags (use only on Linux).
  - **MSVC** [V Learn "Build reliable and secure C++ programs", `/sdl`, `/guard`]: compile `/sdl /GS /guard:cf /guard:ehcont /Qspectre` (the last has a performance cost: measure); link `/DYNAMICBASE /HIGHENTROPYVA /LARGEADDRESSAWARE /CETCOMPAT /NXCOMPAT` (NXCOMPAT matters only on 32-bit), `/guard:cf` also on the linker, `/WX`. `/sdl` turns security-relevant warnings into errors and
    enables strict `/GS`. `/CETCOMPAT` is x64 shadow-stack; ARM64 equivalents (pointer authentication) are [R, not verified]. BinSkim is Microsoft's checker for these flags [V].
  - Rust side [R]: Linux full RELRO is default; `-C control-flow-guard` exists for MSVC targets; stack protector is nightly. These are the Rust document's decisions, noted here only because the final binary is one link.
- Others: `CMAKE_CXX_EXTENSIONS OFF`, `CMAKE_CXX_VISIBILITY_PRESET hidden` (Qt targets default), `CMAKE_INTERPROCEDURAL_OPTIMIZATION` only in release, `CMAKE_POSITION_INDEPENDENT_CODE ON`.

### 2.11 Anything else a strict 2026 Qt project is expected to have

- **Qt 6.12 is CRA-oriented** (the commercial LTS ships a Declaration of Conformity; SBOM generation exists) [V blog]; for GPL users: `-DQT_GENERATE_SBOM=ON` is the Qt 6.9+ switch [R, not confirmed on 6.12] — relevant to the project's own supply-chain story.
- **Qt CMake policies**: `qt_standard_project_setup(REQUIRES 6.12)` [V]; nothing else needed.
- **Deprecation hygiene**: leave `QT_DISABLE_DEPRECATED_UP_TO` unset (strict mode sets it) and never set `QT_NO_DEPRECATED_WARNINGS`.
- **CXX-Qt versions**: 0.10.0 (2026-08-24), 0.9.1 (2026-07-03), 0.9.0 (2026-06-23), 0.8.1 (2026-02-17), 0.8.0 (2025-12-18) [V crates.io API]. The project's "pre-1.0" description is accurate. CXX-Qt supports Qt 5.15 and all Qt 6 [V README]; its repo CMake requires 3.24 and C++17 [V].
- **GUI-thread-stall detector** and `QAbstractItemModelTester` are runtime guards already in the architecture; add Qt's `QT_FATAL_WARNINGS`/`qInstallMessageHandler` to make Qt warnings fail tests [R].
- **Reproducible/hermetic toolchain**: `mise.toml` pins LLVM (one version for clang-tidy, clang-format, clang), CMake, Ninja, gersemi; Homebrew `llvm` is unversioned (brew installs LLVM 23.1.7 now and will move to 24 without notice): pin via `llvm@23`? [R whether such a formula exists; check] or fetch LLVM from GitHub releases.
- Qt 6.13's moc will support C++ modules and CMake 4.5 already handles it [V CMake release notes] — not a 6.12 concern.

---

## 3. What must be measured on a build

1. Whether CXX-Qt's generated and Cargo-compiled C++ can be given the strict warnings, Qt macros and sanitizer flags (via `CXXFLAGS`/`cc`), and whether those translation units appear in any compile database. Whether it compiles clean under `-Weverything`/`/Wall` and `QT_NO_KEYWORDS`/`QT_NO_CAST_FROM_ASCII`; if not, the headers are generated, so the exclusion is for the owner.
2. Whether a C++20 `ui/` linking CXX-Qt's C++17 objects and a Qt built as C++17 has any ODR or ABI trouble (e.g. `QDate` `<=>` inline functions).
3. The exact `-Weverything` and `/Wall` residual lists on Qt 6.12 headers and on moc output (are Qt headers truly SYSTEM on every compiler? is `mocs_compilation.cpp` noisy?).
4. The set of clang-tidy checks that fire on trivially idiomatic Qt widget code, per group, and the contradiction pairs; which of `abseil|android|boost|darwin|llvmlibc|mpi|objc|openmp|zircon|altera|fuchsia` fire at all.
5. clazy 1.17.1 against LLVM 23.1.7 (Homebrew bottle): does every check run, does `clazy-standalone` find the resource dir, is output identical to LLVM 21? Also clazy on Windows (build from source vs skip).
6. Whether `CMAKE_CXX_CLANG_TIDY` with `--warnings-as-errors` fails the build or only warns; `run-clang-tidy` wall time on the thin layer.
7. LSan/ASan on macOS arm64 with Apple Clang vs Homebrew LLVM; ASan on Windows arm64 with clang-cl; TSan with a Rust static library (instrumented Rust nightly with `-Zbuild-std`); ASan runtime duplication between Rust and C++.
8. Whether `-fhardened` (GCC 16) and `_LIBCPP_HARDENING_MODE_FAST` break Qt-header builds, and whether `_FORTIFY_SOURCE=3` works with glibc 2.34 and musl-free targets.
9. MSVC arm64 hardening flags and `/CETCOMPAT` behaviour on ARM64; `/external:*` effect when CMake emits `/external:I`.
10. Whether `QT_ENABLE_STRICT_MODE_UP_TO=0x060C00` plus `QT_LEAN_HEADERS=2` breaks the CXX-Qt headers (missing transitive includes).
11. Panic-abort at the bridge is for another report; not touched here.

## 4. Known conflicts and pitfalls (with sources)

- **Strict mode is not "all strict"**: it omits `QT_NO_CAST_FROM_ASCII`, `QT_NO_KEYWORDS`, `QT_USE_QSTRINGBUILDER` (`qtconfigmacros.h` v6.12.1 [V]).
- **`QT_NO_CAST_FROM_ASCII` and `QT_RESTRICTED_CAST_FROM_ASCII` are mutually exclusive** (`#error` in `qstring.h` [V]); choose the former.
- **Static Qt builds need the same `QT_DISABLE_DEPRECATED_UP_TO` as Qt itself** or the link fails (docs [V]); not an issue with shared official Qt.
- `QT_STRICT_ITERATORS` is not present in the core container headers of 6.12.1 [V]; do not list it as an effective macro. Clazy's `strict-iterators` check remains.
- `QT_NO_DEPRECATED_WARNINGS` silences Qt deprecation diagnostics: forbid it.
- **Clazy has not shipped a release for LLVM 22 or 23** (latest 1.17.1, March 2026; LLVM 23.1.0 August 2026); Homebrew pairs them anyway [V]. The README's own statement "clang and LLVM >= 11.0 are required" is stale (CMake: `find_package(Clang 14.0)`, changelog: minimum 19) [V].
- **clazy-standalone must sit beside `clang`**; Apple's clang breaks the resource-dir lookup on macOS [V README].
- **Clazy and `ccache`/PCH**: README advises disabling both for the plugin route [V].
- **`NOLINT` cannot be turned off in clang-tidy** [V absence]; the gate must grep. Clang `#pragma clang diagnostic`, MSVC `#pragma warning`, cppcheck `// cppcheck-suppress` are not blocked by their tools either [V manual for the cppcheck default].
- **clang-tidy `*` drifts per LLVM major** (checks added, renamed; e.g. 23.1 renamed `google-explicit-constructor` to `misc-explicit-constructor` [V]): any exclusion list keyed on names breaks silently or fails `--verify-config`.
- **GCC 16 default is `gnu++20`; MSVC `/std:c++latest` is not C++23** [V]. Set the standard explicitly.
- **MSVC ASan is not available on ARM64 and there is no MSVC UBSan/TSan/LSan** [V]; clang-cl is the only route and is outside Qt's tested set.
- **Rust sanitizers: nightly only, `-Zbuild-std`, no Windows target in the documented lists** [V]; TSan with partially instrumented code gives false positives [V].
- **`_GLIBCXX_DEBUG` changes std container ABI; unsafe across an FFI boundary** [V OpenSSF]; `_GLIBCXX_ASSERTIONS` is safe.
- **`-Werror` in distributed source ties users to specific compilers** [V OpenSSF]; make the preset, not the default.
- **Windows 10 support ends after Qt 6.12** [V]; matters for the six-platform commitment only at the next LTS.
- **Qt's tested Linux compilers are GCC only; arm64 desktop Linux is "reference hardware Raspberry Pi 5 / Ubuntu 24.04"** [V]: Linux arm64 on other hardware is "not regular platform support".

## 5. Choices that are the owner's

1. **Blanket `-Werror` / `WarningsAsErrors: '*'` versus distribution.** OpenSSF says blanket `-Werror` should not ship to downstream builders [V]. GPL source will be built by packagers on newer compilers. Option: gate presets error, a `release` preset only errors on a named set.
2. **C++20 versus C++23.** C++20 is conservative and costs nothing; C++23 is possible on all three default toolchains but MSVC's `/std:c++23` is only days old in the Nov 2026 update, and CXX-Qt's own C++17 stays regardless.
3. **Which contradictions to keep**: trailing return type (modern vs fuchsia), `misc-use-anonymous-namespace` vs `llvm-prefer-static-over-anonymous-namespace`, header guards vs `#pragma once`, default arguments, `-Wc++98-compat` family, `-Wswitch-default` vs `-Wcovered-switch-default`. Each is a granted exclusion under rule 8.
4. **Irrelevant-by-API groups** (abseil, boost, mpi, openmp, objc, darwin, altera kernel checks, zircon): leave on (silent) or exclude. The brief says every check on; they cost nothing, but `fuchsia-*`, `llvmlibc-*`, `altera-struct-pack-align`, `llvm-header-guard`/`llvm-include-order` are noisy and will need excluding.
5. **clazy on Windows**: build from source and gate on it, or gate Windows through the Linux/macOS results. Likewise clazy against LLVM 23 without an upstream release: accept a Homebrew-built 1.17.1, build master (1.18 pre-release), or pin an older LLVM (21) *just for clazy* in a second toolchain.
6. **Second compiler per platform**: clang-cl on Windows and Homebrew LLVM on macOS add install weight for a thin C++ layer. The analysers already require LLVM 23 on macOS, so it comes with the tools; clang-cl is the real extra.
7. **cppcheck**: include (completeness with the "every check" rule) or skip (overlap, noise, an extra tool on six platforms).
8. **Hardening depth**: `-fhardened` and OpenSSF's production flags cost performance; `/Qspectre` too; the design target is a million messages and a non-blocking GUI. Decide per flag after measurement.
9. **Pin Qt to 6.12.1 or float on 6.12.x**: open-source users get later LTS patches late (§2.1); packaging via Homebrew/distros tracks 6.12.1 now.
10. **Nightly Rust for sanitizers** in the slow group only.
11. **`QT_NO_KEYWORDS` and `QT_USE_QSTRINGBUILDER`**: both change idiom; the second changes `auto` deduction (docs warn) and clazy has a check just for it.

## 6. Sources (all read 2026-12-07 unless noted)

- Qt supported platforms 6.12: https://doc.qt.io/qt-6.12/supported-platforms.html
- Qt releases and support: https://doc.qt.io/qt-6.12/qt-releases.html
- Qt 6.12 release blog: https://www.qt.io/blog/qt-6.12-released ; 6.12.1: https://www.qt.io/blog/qt-6.12.1-released (search snippet only)
- What's new in Qt 6.12: https://doc.qt.io/qt-6.12/whatsnew612.html
- Build system changes in Qt 6 (CMake 3.25): https://doc.qt.io/qt-6.12/qt6-buildsystem.html ; supported CMake: https://doc.qt.io/qt-6.12/cmake-supported-cmake-versions.html
- C++20 overview: https://doc.qt.io/qt-6.12/cpp20-overview.html ; getting started with CMake: https://doc.qt.io/qt-6.12/cmake-get-started.html
- `qt_standard_project_setup`: https://doc.qt.io/qt-6.12/qt-standard-project-setup.html
- `QtGlobal`, `QtDeprecationMarkers`, `QString`, `QByteArray`, `QUrl`, `QObject`: https://doc.qt.io/qt-6.12/qtglobal.html, qtdeprecationmarkers.html, qstring.html, qbytearray.html, qurl.html, qobject.html
- `qtconfigmacros.h`, `qstring.h` and others at v6.12.1: https://raw.githubusercontent.com/qt/qtbase/v6.12.1/src/corelib/global/qtconfigmacros.h (and `src/corelib/text/qstring.h`)
- qtbase `.cmake.conf` (`QT_LEAN_HEADERS=1`): https://code.qt.io/cgit/qt/qtbase.git/tree/.cmake.conf
- Qt `_clang-format`: https://raw.githubusercontent.com/qt/qt5/v6.12.1/_clang-format ; Qt coding style wiki: https://wiki.qt.io/Qt_Coding_Style
- CXX-Qt: https://github.com/KDAB/cxx-qt (CHANGELOG, v0.10.0 `crates/cxx-qt-build/src/lib.rs`, `book/src/concepts/build_systems.md`); crates.io API https://crates.io/api/v1/crates/cxx-qt
- LLVM releases: https://github.com/llvm/llvm-project/releases ; clang-tidy check list 23.1.0: https://releases.llvm.org/23.1.0/tools/clang/tools/extra/docs/clang-tidy/checks/list.html ; clang-tidy release notes 23.1.0: https://releases.llvm.org/23.1.0/tools/clang/tools/extra/docs/ReleaseNotes.html ; clang-tidy options (dev): https://clang.llvm.org/extra/clang-tidy/ ; `run-clang-tidy.py` at llvmorg-23.1.7; Clang user manual 23.1.0: https://releases.llvm.org/23.1.0/tools/clang/docs/UsersManual.html
- clazy: https://github.com/KDE/clazy (README, Changelog, `run-clazy-clang-tidy.cmake`), https://apps.kde.org/clazy/, Homebrew https://formulae.brew.sh/api/formula/clazy.json
- Homebrew: https://formulae.brew.sh/api/formula/{llvm,clang-format,cmake,ninja,gersemi,cppcheck,include-what-you-use,qt,qtbase,gcc}.json
- cppcheck: https://github.com/danmar/cppcheck (tag 2.22.0 `man/manual.md`, `cfg/qt.cfg`); releases API
- gersemi: https://pypi.org/pypi/gersemi/json ; cmakelang: https://pypi.org/pypi/cmakelang/json, https://github.com/cheshirekow/cmake_format
- CMake: https://cmake.org/cmake/help/v4.5/ (`manual/cmake-presets.7`, `variable/CMAKE_LANG_CLANG_TIDY`, `variable/CMAKE_COMPILE_WARNING_AS_ERROR`, `variable/CMAKE_LINK_WARNING_AS_ERROR`, `prop_sf/SKIP_LINTING`, `prop_tgt/AUTOGEN_USE_SYSTEM_INCLUDE`, `prop_tgt/CXX_STANDARD`, `prop_tgt/LANG_CLANG_TIDY`, `prop_tgt/IMPORTED_NO_SYSTEM`, `prop_tgt/SYSTEM`, `release/4.5`); GitHub releases https://github.com/Kitware/CMake/releases
- GCC 16: https://gcc.gnu.org/gcc-16/changes.html ; tags https://github.com/gcc-mirror/gcc
- Microsoft Learn (via MCP): `/W`, `/external`, `/permissive-`, `/std`, `/sdl`, `/guard`, `/fsanitize`, "Build reliable and secure C++ programs", "What's new for MSVC Build Tools", VS release notes (November Update 18.12.0), MSB8058, MSVC ASan reference.
- OpenSSF Compiler Options Hardening Guide for C and C++ (2026-08-20): https://github.com/ossf/wg-best-practices-os-developers/blob/main/docs/Compiler-Hardening-Guides/Compiler-Options-Hardening-Guide-for-C-and-C++.md
- Rust sanitizers: https://doc.rust-lang.org/nightly/unstable-book/compiler-flags/sanitizer.html
- Local observation: `clang --version` here is Apple clang 21.0.0 (clang-2100.3.34.2); `xcodebuild` is unavailable (only Command Line Tools).

### Not verified
- Apple Clang to Xcode version mapping; what Xcode 26.x ships.
- Linux distribution package versions of clazy, clang-tidy, GCC 16 availability.
- Whether Qt's official binaries are built as C++17 (and their `cxx20` feature).
- GCC/Clang/MSVC exact warning flag lists on current versions (names from memory).
- MSVC arm64 hardening flags; `/external:I` emission by CMake for MSVC.
- Windows clazy binaries; clang-cl ASan on arm64; macOS arm64 LSan.
- The "working with other languages" section of the Rust sanitizer book (`external-clangrt`).
- Qt SBOM option name on 6.12; `QT_FATAL_WARNINGS`.
