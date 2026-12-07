# Qt Quick against the four invariants, compared with Qt Widgets

Date of research: 2026-12-07. Target: Qt 6.12 LTS (6.12.1 documentation and source tag `v6.12.1`).
Scope: facts with sources. No design and no overall verdict.

Evidence marks used throughout:

- **V** = verified: primary source read today (URL in the sources list at the end; version and
  date given where the page shows them).
- **W** = weak: read today, but secondary (forum, third-party blog, search excerpt only).
- **R** = recalled: from memory, not re-read today.
- **NF** = not found: searched, no primary statement located.

Documentation pages are Qt 6.12.1 unless stated. "Source" means files in
`github.com/qt/qtdeclarative` or `qt/qtbase` at tag `v6.12.1`, read today.

Context facts for the stack (all V): Qt 6.12 LTS was released 2026-09-30 (S50), 6.12.1 on
2026-11-23 (S51). Qt Bridges (Qt's own Rust and C# to Qt Quick binding) reached Technology Preview
on 2026-10-27 and "shares its foundations with CXX-Qt"; stable planned for Q1 2027 (S52).
Qt 6.12 is the last release to support Windows 10; Linux on Arm desktop is supported only with
Raspberry Pi 5 / Ubuntu 24.04 as the reference platform (S53).

---

## A. Performance

### A1. Very large models in Qt Quick

**Views only realise what is visible.** ListView "will only load as many delegate items as needed
to fill up the view" unless `cacheBuffer` is set (V, S1). TableView "only load[s] as many delegate
items as needed"; it may pre-load some (V, S2). TreeView inherits TableView and uses an internal
proxy that flattens the tree into a table, one row per visible node (V, S3).

**Pooling.** ListView `reuseItems` exists since 5.15 and is off by default; pooled items get
`ListView.pooled` and `ListView.reused` signals; model-derived properties are refreshed on reuse; an
item is only pooled once it is completely outside the view including `cacheBuffer`;
`currentItem` is never pooled; pooled items "might still be alive and respond to connected
signals and bindings" (V, S1). TableView and TreeView recycle by default (`reuseItems` true)
(V, S2).
State in delegates must be avoided (V, S1, S2).

**`cacheBuffer`.** Not a pixel buffer: it keeps extra instantiated delegates, created
asynchronously across frames; it "will only postpone issues caused by slow-loading delegates"
and costs memory (V, S1, S4).

**Content size and scroll bar.** A vertical ListView "estimates its content size from allocated
items (usually only the visible items, the rest are assumed to be of similar size)". Variable
delegate sizes therefore make an attached ScrollBar resize and skip. Raising `cacheBuffer` improves
the estimate at a memory cost. Sections "have the same effect because they attach and elongate
the section label to the first item" (V, S1). TableView `contentHeight` is "usually an estimate
based on the initially loaded" rows (V, S2). A ListView only computes contentHeight in its main
direction; the other dimension is -1 (V, S1). Qt's workaround, visible in the forum, is to drive the
ScrollBar manually (W, S60). No primary source gives a numeric error bound.

**Jumping.** `positionViewAtIndex(index, mode)` exists; the documentation says that setting
`contentX/contentY` to reach an index "is unreliable since removing items from the start of the
list does not cause all other items to be repositioned" (V, S1). Behaviour of far jumps with
variable heights: NF beyond that statement.

**Counts and coordinates.** `ListView.count` is an `int` (source, V, S61), so one million rows fit.
`QQuickItem::x` and `y` are `qreal` (double) (V, S62 excerpt). Qt Widgets item views use `int` pixel
coordinates: one Stack Overflow report has a QTableView hanging at 71,582,789 rows, which is
2^31 / 30 px (W, S63). Float-precision limits for Qt Quick at huge content heights (the scene graph
transform nodes hold a `QMatrix4x4`, which is `float`; 1,000,000 rows of 24 px is 24 million px,
above 2^24 = 16.7 million) were searched for in the bug tracker and the documentation: **NF**. The
float-matrix point is R. This needs an experiment, not a citation.

**Model signals, from source (V, S5, S6).** `QQmlDelegateModel` (behind ListView, and the
non-table views) connects `dataChanged`, `rowsInserted`/`Removed`/`Moved`, `columns*`,
`layoutChanged`, `modelReset`:

- `dataChanged` is honoured only if the parent equals the view's root index; it becomes
  `_q_itemsChanged(row, count, roles)`.
- `rowsMoved` within the root becomes `_q_itemsMoved`; a move out of or into the root becomes a
  remove or an insert.
- `layoutChanged` with `VerticalSortHint` marks **all** items changed
  (`_q_itemsChanged(0, count, {})`); `HorizontalSortHint` is ignored; **any other hint is treated
  as a full model reset** (`handleModelReset()`).
- Column insert, remove and move at column 0 also mark all items changed.
- `modelReset` goes through a one-shot connection set up at `modelAboutToBeReset`.
- The per-signal CPU cost (the compositor and the cache walk) was not measured: NF.

**fetchMore.** ListView and other delegate-model views call `canFetchMore()` and `fetchMore()`:
`requestMoreIfNecessary()` posts an `UpdateRequest` event, then calls `fetchMore()` on the GUI
thread (V, S5). TableView connects `atYEndChanged` to `fetchMoreData()`, which calls
`canFetchMore()`/`fetchMore()` once per end-of-view event and schedules a viewport rebuild
(V, S6). Qt ships a Qt Quick example "Fetch More functionality using a worker thread" (W, search
excerpt of the 6.11.2 documentation page, S64). Qt Widgets: `canFetchMore()`/`fetchMore()` are the
documented large-data mechanism for item views (V, S65).

**Section headers.** `ListView.section.*`; `ViewSection.NextLabelAtEnd` "requires the view to scan
ahead for the next section, which has performance implications, especially for slower models";
section labels degrade the content-size estimate (V, S1). Per-row cost without that flag: NF.

**Widgets uniform-row optimisations (V, S66, S67).** `QListView::uniformItemSizes`,
`QListView::layoutMode = Batched` with `batchSize`, and `QTreeView::uniformRowHeights` ("give the
view hints ... when displaying large numbers of items"). Qt Quick has no direct equivalent; a
uniform delegate height makes the estimate exact in practice (R) and TableView accepts
`rowHeightProvider` (V, S2).

**Third-party data points (W).** A Qt Forum thread (2024-11-04) reports setup of a QTreeView with
1,000,000 items taking 0.070 s for a table model, 2.251 s for a list model and 3.447 s for a
one-level `QAbstractItemModel` (S68). Same thread: a QTableView with 101 million rows without
scroll or start-up problems. These are Widgets numbers; no equivalent Qt Quick measurement was
found.

### A2. QML start-up and steady-state cost

**Compilation chain (V, S7, S8, S9, S10).**

- `qt_add_qml_module` runs `qmlcachegen` automatically: byte code for every function and binding,
  plus C++ for those it fully understands, built into the binary. Load documents from the
  resource system (`qrc:`) for the ahead-of-time code to be found.
- `qmlsc` replaces `qmlcachegen` only when "Qt Quick Compiler Extensions" are installed, which is
  a **commercial-only** add-on. It adds *static mode* (assumes no property shadowing; wrong code
  if shadowed) and *direct mode* (includes private C++ headers; "private Qt APIs change often").
- `qmltc` is **Technology Preview** in 6.12.1. It generates C++ classes the application must
  instantiate itself in place of `QQmlComponent`; the classes cannot be re-exposed to QML; output
  is not compatible between patch releases; it needs private Qt APIs.
- Run-time cache (`.qmlc`, `.jsc`) lives in `QStandardPaths::CacheLocation/qmlcache`, is
  memory-mapped, and is skipped when the Qt version or the source changes or the QML debugger is
  active (V, S10).
- AOT native code is validated at start-up; on failure the byte code is interpreted silently
  (`QV4_FAIL_ON_INVALID_AOT` makes it fatal) (V, S10, S11).

**What must be true for functions and bindings to compile to C++** (V, S8; detail W, S54, S55):
type annotations on JavaScript functions (parameters and return, with QML types such as `int`,
`real`, `Rectangle`; not `object`, `number`); all C++ types visible to the compiler through
registered metatypes with fully qualified argument types; no unqualified access to outer scope
(qmllint category `unqualified`); a proper `qt_add_qml_module`. Constructs that cannot be expressed
in C++ make the compiler "skip the C++ code generation for functions that contain such constructs
and only generate byte code" to be interpreted or JIT-compiled (V, S8). `QT_QML_GENERATE_AOTSTATS`
and the `all_aotstats` target report what compiled (V, S8).

**Published start-up numbers.** Only one found, and it is embedded: Coffee Machine demo on an
i.MX6ULL, Qt 6.8, 100 runs, QML engine load time: compiler off 682.76 ms, qmlcachegen 428.04 ms,
qmltc 346.74 ms; frame rate unchanged (about 50 fps) (W, S55, blog dated 2025-03-21). That blog
also reports that default Qt Quick Controls could not be compiled with qmltc without a workaround
(6.8). **NF**: any desktop cold-start measurement for a Qt Quick Controls application.
Language-level speed: typed object-heavy code improved "massively" in 6.6 and 6.7 (W, S56,
2023-12-18).

**Memory.** Qt's own text: an application uses the C++ heap plus a JavaScript heap which "can be
several megabytes"; a `WorkerScript` adds a second JavaScript engine; compiling to C++ avoids much
JS heap use (V, S1, S12). A Qt developer explanation (2022-06-16): Widgets keep a raster backing
store per window; Qt Quick keeps scene-graph geometry, textures and shader programs plus QML engine
data; the footprints are not comparable (W, S57). One third-party hello-window comparison reports
4.1 MB (Widgets) against 13.2 MB (Qt Quick) (W, S58, 2025-03-14). No controlled Controls-app
comparison found.

### A3. Rendering

**Render loop (V, S13, S17).** Two loops: `basic` and `threaded`. Documented defaults: threaded on
Windows with Direct3D 11 and with OpenGL via `opengl32.dll`, Linux except Mesa llvmpipe, macOS with
Metal, and with Vulkan on any platform; `basic` on Windows with non-system OpenGL, macOS with
OpenGL, WebAssembly and some Linux drivers. Source at 6.12.1 confirms: any non-OpenGL RHI backend
gets the threaded loop; with OpenGL it depends on the platform's `ThreadedOpenGL` capability;
`QSG_RENDER_LOOP` overrides. With more than one window, or a minimised or obscured window, the
threaded loop falls back to timer-driven animation (V, S13). On a VM whose graphics stack cannot
throttle to vsync, animations can run too fast; Qt 6.4 added heuristics and `QSG_NO_VSYNC`;
Animator types remain affected (V, S13).

**RHI backends and defaults (V, S14, S15).** Default: Direct3D 11 on Windows, Metal on macOS,
OpenGL elsewhere (Linux). Vulkan and Direct3D 12 are opt-in (`QSG_RHI_BACKEND`). Windows needs a
driver with D3D11, D3D12, Vulkan 1.0 or OpenGL 2.1.

**Software fallback.**

- Windows: if D3D device or swap-chain creation fails, Qt retries with the WARP software adapter
  automatically; the source comment says this "helps a lot ... when running in a VM that cripples
  proper 3D graphics" (V, S15 excerpt, S17 source).
- Linux and macOS: no automatic fall-back to the software scene-graph backend in builds with
  OpenGL, Vulkan or Metal; it "has to be requested explicitly" (`QT_QUICK_BACKEND=software`)
  (V, S17 source). Mesa llvmpipe works through OpenGL and uses the basic loop (V, S13).
- The Software adaptation (V, S16): no `ShaderEffect`, no particles; text is software-rasterised
  with "quality similar to `Text.NativeRendering`"; partial updates are disabled under fractional
  scaling.
- Remote desktop (RDP, VNC over X): **NF**. No Qt document makes a statement about RDP
  behaviour of Qt Quick. The VM behaviour above is the closest evidence.

**Text rendering (V, S18, S19).** `Text.renderType`: `QtRendering` (default, from
`QQuickWindow::textRenderType()`; faster, more memory, artefacts at large sizes),
`NativeRendering` (OS rasteriser; poor under transforms), `CurveRendering` (since 6.7; GPU curve
rasteriser; use when graphics memory or large-size quality matters). `renderTypeQuality` tunes
`QtRendering`. Windows 6.12: DirectWrite backend now reads each font's GASP table (V, S20).

**Power use.** NF: no primary measurement. Qt documents `qt.scenegraph.time.renderloop` logging for
timing only (V, S13).

### A4. JavaScript on the GUI thread

- Bindings re-evaluate whenever a dependency changes; sequence and value-type properties have
  coarse change signals, so one element change can re-evaluate every dependent binding
  (V, S1).
- Qt's rules for the 16 ms budget: use asynchronous, event-driven code, worker threads for real
  work, never spin the event loop, "never spend more than a couple of milliseconds per frame within
  blocking functions" (V, S1).
- **GC (V, S12, S11, S69).** Mark-and-sweep, non-moving. Incremental by default since Qt 6.8
  ("shorter, but potentially more interruptions"). The per-step time limit comes from
  `QV4_GC_TIMELIMIT`; at 6.12.1 the default in source is `(1000 / 60) / 3` ms, which is 5 ms
  (V, S69; `0` makes GC non-incremental). `gc()` forces a full non-incremental cycle that "may take
  from a few hundred to more than a thousand milliseconds" (V, S1). Whether every GC phase
  honours the limit: not verified.
- `WorkerScript` runs a separate JavaScript engine on one shared thread; documented only for
  filling a `ListModel` and calling `sync()`; extra memory (V, S1). Not a way to feed a
  `QAbstractItemModel`.
- Qt's guidance on structure (V, S1, S70): keep delegates simple, prefer declarative bindings to
  imperative handlers, use a strongly typed language (C++) for business logic, complex calculation
  and "larger and more dynamic data sets", and push C++ objects into QML rather than having C++
  know QML.
- Qt 6.12 adds built-in hot reload in the QML engine (V, S50).

---

## B. Security

### B5. Showing untrusted HTML mail

#### Qt WebEngine (`WebEngineView`)

- **Chromium and cadence (V, S71, S72, S73, S74).** Qt WebEngine is "based on" Chromium 140
  (`140.0.7339.264`) with security patches integrated up to a newer Chrome (155 for Qt 6.11.3;
  156 in the documentation's example). From Qt 6.12, WebEngine and Qt PDF are a separate "Qt
  Extensions" product: version "6.140.0" (Qt major . Chromium major . patch), a minor release
  about every 3 months, each supported until the next, patch releases driven by Chromium security
  fixes; the git submodule was removed from the Qt super-repository (blog dated 2026-11-13,
  updated 2026-11-18). Qt states that if Chrome releases critical fixes outside its window the next
  patch release is sped up.
- **Advisories show the lag (V, S75, S76, S77).** Chrome 153.0.8010.48 fixes (one Critical, 16
  High) were announced by Qt on 2026-11-26, and Qt WebEngine fixes were "available now" only as Qt
  6.11.3, with Qt 6.8.10 and WebEngine 6.140.0 "once the release is published". The same advisory
  tells applications to "load only trusted web content in Qt WebEngine", keep the sandbox, and
  disable WebGL if not needed. A second advisory (2026-11-25) covers CVE-2026-87491 in Chrome
  153.0.8010.36. Mail is untrusted content; that mitigation text is Qt's, not this report's.
- **Platforms (V, S78, S53).** Windows, Linux and macOS only. Building needs a C++20 compiler,
  MSVC on Windows ("does not compile with MinGW"), Windows 11 SDK 10.0.26100, GCC 10 or Clang 17
  on Linux. Windows on Arm **ARM64EC: not supported** for WebEngine or WebView (V, S53). Native
  **Windows ARM64**: no Qt 6.12 statement found; a Qt Forum thread of 2024-12-29 says it was
  "still unsupported on Windows for ARM on 6.8+" (W, S79). Treat as unresolved.
- **Sandbox (V, S78).** "Out-of-the-box sandboxing support for Chromium render processes". Linux
  needs seccomp-bpf and anonymous namespaces (kernel 3.8); Debian and Ubuntu may need
  `unprivileged_userns_clone`; Ubuntu AppArmor can restrict namespaces
  (`apparmor_restrict_unprivileged_userns`); a setuid sandbox binary is not shipped. Disabling:
  `QTWEBENGINE_DISABLE_SANDBOX`, `--no-sandbox`. Mac App Store: not compatible (private API use,
  App Sandbox conflicts with Chromium's sandbox). The Windows and macOS sandbox designs: R (Chromium
  upstream).
- **Licence (V, S80).** Qt parts: commercial, LGPL v3, GPL v3 or v2. The Chromium part's most
  restrictive licence is LGPL 2.1; commercial customers may distribute the WebEngine source and
  allow relinking. The module is available under LGPL even where an LTS is commercial-only.
- **Size.** NF in documentation read; typically hundreds of megabytes of deployed files (R).
- **Initialisation.** `QtWebEngineQuick::initialize()` before constructing the application object
  (R: the page that states it was not among those read today). The analogous requirement for
  Qt WebView is verified: `QtWebView::initialize()` before the `QGuiApplication` (V, S81).
- **Controls available from QML (V, S82, S83, S84).** `WebEngineView.settings` (WebEngineSettings)
  has `javascriptEnabled`, `autoLoadImages`, `localContentCanAccessRemoteUrls` (off by default;
  mutually exclusive with `localContentCanAccessFileUrls`), `allowRunningInsecureContent`,
  `dnsPrefetchEnabled` (works "independently" of the remote-URL setting),
  `hyperlinkAuditingEnabled`,
  `pluginsEnabled`, `webGLEnabled`, `javascriptCanOpenWindows`, `javascriptCanAccessClipboard`,
  `pdfViewerEnabled`, `navigateOnDropEnabled` (6.4), `webRTCPublicInterfacesOnly`.
  `WebEngineView` has `navigationRequested` and `newWindowRequested` signals; C++
  `QWebEngineNavigationRequest` gained `userInitiated` in 6.12 (V, S20).
  `WebEngineProfile` in QML offers `offTheRecord`, `persistentCookiesPolicy`, `httpCacheType`,
  `httpUserAgent`, `storageName`, `userScripts`, `spellCheckEnabled`/`spellCheckLanguages`,
  `downloadRequested`, permissions API (6.8).
- **What is C++ only.** The QML `WebEngineProfile` member list has **no URL request interceptor
  and no URL scheme handler** (V, S83). Custom schemes are documented through the C++ classes
  `QWebEngineUrlScheme` and `QWebEngineUrlSchemeHandler` (V, S85). A C++ interceptor is what
  KMail uses for "load external references" (V, S86). Whether the C++ profile object behind the QML
  type can be reached to install an interceptor: R (not verified).
- **History of remote-content leaks.** Trojitá bug 390452 (2018): crafted HTML mail caused a DNS
  request to an attacker host without interaction, via DNS prefetching; resolved as upstream (V,
  S87). The relevant setting today is `dnsPrefetchEnabled` above.

#### Qt WebView (`WebView`)

Uses native APIs "to avoid including a full web browser stack": macOS uses the system web view
(WKWebView, R for the class name); Windows can use WebEngine or WebView2; **Linux depends on Qt
WebEngine** (V, S81). WebView cannot be overlapped by other QML items and does not feed events
back into Qt's event delivery (V, S81). 6.12 added loading from `qrc:` on Android, iOS, macOS,
Windows (V, S20). Its settings API is far narrower than WebEngine's (R).

#### Lighter options: `Text`, `TextEdit`, `TextDocument`

- `Text.textFormat`: `AutoText` (default; `Qt::mightBeRichText()`), `PlainText`, `StyledText`
  (HTML 3.2 subset), `RichText` (HTML 4 subset), `MarkdownText` (V, S18). Qt's own **warning**:
  with auto-detection resolving to styled or Markdown text, the item "will support rich text
  features such as changing colors, font styles and inline images. This functionality includes
  loading images remotely over the network" so untrusted content needs explicit `PlainText` or
  stripping (V, S18).
- Supported HTML subset (V, S88): no `script`; `a`, `img` (`src`, `width`, `height`, `style`),
  `table` family, fonts, and CSS including `background-image`, `font-*`, padding. Remote
  fetch vectors are therefore `img src` and `background-image`. Remote images cause a reload of
  the text (V, S18).
- Control of the fetch: network access goes through the `QQmlEngine` network manager, which a C++
  `QQmlNetworkAccessManagerFactory` or `addUrlInterceptor` can filter (V, S89 member list; the
  statement that these also cover images inside rich text was not verified).
- Qt 6.12 adds `Qt.escapeHtml()` (V, S20). `Text` now renders all underline styles (V, S20).
- `TextDocument` (the `TextEdit.textDocument` wrapper) is **technology preview**: `source`,
  `status`, `save()`, `saveAs()`; loading and saving are synchronous (V, S90).
- Advisories touching these paths, see B6.

#### What other Qt mail clients do

- **KMail (KDE PIM):** C++ `MailWebEngineView` on QtWebEngine; a 2019 patch excerpt shows
  `JavascriptEnabled` set to false (W, S91); `LoadExternalReferencesUrlInterceptor` (a
  `QWebEngineUrlRequestInterceptor`) with `allowExternalContent()` (V, S86).
- **Kube (QtQuick):** HTML shown in a QML `WebEngineView`; the author's blog (2020-02-25) says
  resizing it to fit its contents "has been a constant source of problems" and that plain text is
  now the preferred view with a button for HTML (W, S92). Current state: NF.
- **Trojitá (Widgets):** moved from QtWebKit; the QtWebEngine transition ticket was closed as
  unmaintained; it needed custom URL delegates and request filtering (W, S87, S93).
- **Merkuro:** NF (calendar and contacts; not checked for mail rendering).

### B6. Risks specific to QML

**Qt's position (V, S94, S95).** "Running untrusted QML code is explicitly not supported and is
considered a misuse of the QML engine"; "QML does not have the concept of separate privacy domains.
... any code, whether loaded remotely or locally, can access all data in its scope"; load from the
local filesystem or the resource system, and use HTTPS or a trusted network for anything remote;
use a sandbox or a DSL for untrusted content. In the Shared Security Model, attacks that need
"untrusted directories in the PATH or `QT_PLUGIN_PATH`" or malicious QML are out of scope for
Qt; the application should ship only the needed plugins (for example image plugins) and keep
`qt.conf` paths trustworthy. Source files carry `Qt-Security score:` markers (V, S5).

**Specific mechanisms.**

- *QML on disk or compiled in.* Documents loaded from `qrc:` are found as ahead-of-time compiled
  code; loose files on disk fall back to the run-time compiler and cache (V, S10).
  `QML_DISK_CACHE` options include `qmlc-read` ("load any cached compilation units ... from the
  host file system") and `QML_DISK_CACHE_PATH` changes the location; validity depends on Qt
  version and unchanged source (V, S10).
- *Import and plugin paths.* `QML_IMPORT_PATH` and the deprecated `QML2_IMPORT_PATH` are read from
  the environment; "Qt assumes that all files under the import path come from a trusted source";
  imports are "network transparent" and can name remote directories (V, S96).
  `QT_PLUGIN_PATH`: Qt does not defend against it (V, S95).
- *Debugging.* Compiled in only if `QT_QML_DEBUG` is defined; "may compromise the integrity of your
  application and system"; `-qmljsdebugger=port:...,host:...,block` opens a TCP port or local
  socket (V, S97). Whether Qt Creator's debug and profile builds define it by default: R.
- *`Qt.openUrlExternally`*: "Passing untrusted URLs ... can result in unexpected behaviour"; check
  the URL protocol against an allow-list (V, S98). On Linux 6.12 `QDesktopServices::openUrl`
  prefers the XDG OpenURI portal (V, S20).
- *`XMLHttpRequest`*: local file read and write disabled by default; enabled by
  `QML_XHR_ALLOW_FILE_READ` and `QML_XHR_ALLOW_FILE_WRITE`; "use this feature only if you know
  that the application runs trusted QML" (V, S99).
- *`Loader` with remote URLs*: covered by the privacy-domain statement above; no separate
  mechanism (V, S94).
- *JavaScript engine environment knobs* include `QV4_CRASH_ON_STACKOVERFLOW`, documented as letting
  malicious code "evade the termination and access unexpected memory locations" (V, S11).

**Advisories touching Qt Quick, text, images and SVG, last three years (V, S100).** From the Qt
wiki list (read 2026-12-07; page dated 2026-11-07):

- CVE-2025-12385: `Text` `<img>` width/height not validated, application unresponsive; Qt
  5.0 to 6.10.0; fixed 6.5.11, 6.8.6, 6.10.1.
- CVE-2025-14576: QML code injection through node IDs in SVG loaded by `VectorImage`; 6.8.0 to
  6.8.6 and 6.10.0 to 6.10.1; fixed 6.8.7, 6.10.2.
- CVE-2026-79616: out-of-bounds read parsing SVG path strings in `Context2D.path` and
  `PathSvg.path`; fixed 6.8.9, 6.11.2.
- CVE-2026-105923: null dereference in `QTriangulator` through `VectorImage`; fixed 6.8.9, 6.11.3,
  6.12.0.
- Qt SVG: CVE-2026-6210 (type confusion, marker handling; 6.8.8, 6.11.1), CVE-2026-8168
  (unbounded recursion, DoS; 6.8.9, 6.11.2, 6.12.0), CVE-2025-10729 (use after free, `<pattern>`),
  CVE-2025-10728 (recursion, `<pattern>`; both fixed 6.8.5, 6.9.3).
- Images and text: CVE-2025-5683 (crafted ICNS image crashes `QImage`, "or via another class which
  is using QImage ... such as `QTextDocument`"; fixed 6.5.10, 6.8.5, 6.9.1), CVE-2025-5455
  (`qDecodeDataUrl()` assertion, used by `QTextDocument` and `QNetworkReply`; fixed 6.8.4, 6.9.1),
  CVE-2025-3512 (heap overflow in `QTextMarkdownImporter`; fixed 6.8.4, 6.9.0), CVE-2025-5992
  (crafted ICC profile, `QColorSpace`).
- Other items a mail client's network and parsing layers meet: CVE-2026-116337 (unbounded memory
  from HTTP responses), CVE-2026-95620 and CVE-2026-96432 (HTTP/2 use after free and null
  dereference from a malicious server), CVE-2026-105946 (NTLM out-of-bounds read, server or proxy),
  CVE-2026-76151 (Cache-Control header), CVE-2026-114366 (QWebSocket credentials), CVE-2025-14575
  (rogue CA certificate from the working directory, Unix OpenSSL backend).
- QML-specific counts: no advisory in the list targets the QML engine or JavaScript engine itself
  in the three years; the Quick-related ones are `VectorImage`, `Context2D`/`PathSvg` and `Text`.
- The 2026 cluster of advisories fixed in 6.8.9, 6.11.2 and 6.11.3 shows steady discovery in
  parsers; Qt 6.12.0 and 6.12.1 are the "Fixed" versions for several.

Qt's stance on security releases (V, S50): 6.12 LTS "ships without known exploitable
vulnerabilities", has a vulnerability disclosure process, and is declared CRA-compliant for the
commercial licence.

---

## C. Accessibility

### C7. Qt Quick accessibility

**Framework and bridges (V, S101, S102).** One abstraction, `QAccessible` / `QAccessibleInterface`,
with a platform bridge per OS. At 6.12.1 the Windows platform plugin instantiates
`QWindowsUiaAccessibility` (UI Automation; V, source S103); the macOS plugin uses NSAccessibility
and Linux uses AT-SPI over D-Bus (R for file names; the 6.11 and 6.12 notes mention AT-SPI work,
V, S20, S104).

**The `Accessible` attached type (V, S105, S106).** Properties: `name`, `description`, `role`,
`checkable`, `checked`, `checkStateMixed`, `editable`, `focusable`, `focused`, `ignored`,
`multiLine`, `passwordEdit`, `readOnly`, `searchEdit`, `selectable`, `selectableText`,
`selected`, `pressed`, `defaultButton`, `id`, plus `labelFor` and `labelledBy` (6.10) and
`expandable` and `expanded` (6.12). Actions are signals (`pressAction`, `toggleAction`,
`increaseAction`, `scrollDownAction`, `showOnScreenAction`, and so on).
`Accessible.announce(message, politeness)` exists since 6.8. Qt's page says the controls "already
have built-in accessibility features" such as keyboard access, and that custom items need explicit
metadata (V, S106).

**What Qt Quick has beside the attached type (V, source S61, S103).** The accessible factory at
6.12.1 maps four Qt Quick classes to specialised accessible objects: `QQuickTextEdit`,
`QQuickTextInput`, `QQuickListView` and `QQuickFlickable`. Everything else, including every
delegate, uses the generic `QAccessibleQuickItem` (action, value, text and attributes interfaces
only). The `ListView` accessible class implements the new `QAccessibleViewportInterface`
(Qt 6.12, **technology preview**): it reports position and viewport as fractions of the item count
and can scroll with `positionViewAtIndex`; it gives no per-cell table semantics.
Qt Quick Controls add `QAccessibleQuickControl`, `ScrollBar`, `Slider`, `Page`, popup and
application-window variants (V, file list S103).

**Gap against Widgets (V, S107, S61).**

- *Lists, tables, trees.* Widgets have `QAccessibleTable`, `QAccessibleTree`, `QAccessibleList`,
  `QAccessibleTableCell` and header-cell classes implementing `QAccessibleTableInterface` and
  `QAccessibleTableCellInterface`, with row and column counts, headers, selection. Qt Quick
  `TableView` and `TreeView` have **no** corresponding accessible class at 6.12.1: cells are
  generic items under a generic parent. `Accessible.expandable` and `expanded` (6.12) and the AT-SPI
  bridge's expanded-state notifications (6.12, V, S20) are the first tree-specific pieces. How a
  screen reader presents a 1M-row ListView through only realised delegates and the viewport
  interface: not verified, needs a screen-reader test.
- *Text editing.* `TextEdit` and `TextInput` have dedicated accessible classes (V, S103). Parity
  with `QTextEdit`/`QLineEdit` was not measured.
- *Focus and order.* Focus order follows Qt Quick's item focus chain (`activeFocusOnTab`,
  `KeyNavigation`, focus scopes) (R); no automatic equivalent of Widgets' tab order from a layout.
  A 6.11 note lists "various accessibility improvements to top-level windows and focus" (V, S108).
- *Announcements.* `Accessible.announce()` since 6.8; the framework "can raise announcement
  events" (V, S105, S109).
- *High contrast.* New in 6.10: detection of high-contrast mode (Apple Increase Contrast, Windows 11
  Contrast themes, GNOME High Contrast) and updated built-in styles: Basic, Fusion, macOS and
  FluentWinUI3 for Qt Quick Controls; macOS, Windows 11 and Fusion for Widgets (V, S110). 6.12 adds
  `QAccessibilityHints::motionPreference` (reduced motion), filled on Linux from the
  `org.freedesktop.appearance` portal and GNOME's `enable-animations` (V, S20).
- *Text scaling.* Qt states widgets and controls use the OS font and font size by default and that
  layouts scale (V, S111). Behaviour of Qt Quick Controls styles under large OS text sizes: not
  verified.

**What changed 6.5 to 6.12 (V, S20, S108, S109, S110, S112).**

- 6.8: attribute reporting as key/value pairs; `QAccessibleAnnouncementEvent`;
  `Accessible.announce`.
- 6.9: `QWidget::accessibleIdentifier` for assistive tools and test tools.
- 6.10: `QAccessibilityHints` and `QStyleHints::accessibility` (contrast preference); high
  contrast styles; `Accessible.labelFor` and `labelledBy`; Qt reports it "reviewed and refined" how
  widgets and controls present themselves, particularly on WebAssembly; `titleUIElement`
  accessibility property supported (platform not stated).
- 6.11: new `Switch` role used by the Qt Quick Controls `Switch`; `Orientation` attribute for
  sliders; AT-SPI Collection interface (more efficient hierarchy queries; browse mode in Orca);
  accessibility fixes for top-level windows and focus.
- 6.12: `QAccessibleViewportInterface` (tech preview), `Accessible.expandable/expanded`, AT-SPI
  expanded-state notifications, `motionPreference`, TalkBack fixes on Android.

**Testing without a screen reader.**

- Accessibility Inspector (bundled with Xcode; R). Accerciser (GNOME's AT-SPI explorer; a
  read-only GitHub mirror and a GNOME project page exist; W, S113). Accessibility Insights for
  Windows and the Windows Inspect tool (R). All inspect the platform tree, so they apply to Widgets
  and Qt Quick alike.
- Automated checks for QML: `qmllint` at 6.12.1 has **no** accessibility warning category in its
  built-in list (V, source S114); the Quick lint plugin only warns that `Accessible` must be
  attached to an `Item` (V, source S114). Qt Quick Controls have their own accessibility
  autotest in the repository (V, file list S103). Squish is Qt's commercial GUI tester (V, S115).
  The Qt blog tag page lists "Agentic Test Generation Skills for Qt Quick" (W, excerpt only,
  not read).

---

## D. Internationalisation

### D8. Qt Quick i18n

**Translation functions (V, S116).** `qsTr(source, disambiguation, n)`, `qsTrId(id, n)`,
`qsTranslate(context, source, disambiguation, n)`, `QT_TR_NOOP`, `QT_TRID_NOOP`,
`QT_TRANSLATE_NOOP`; the `n` argument drives plural forms from `.ts` files. `Qt.uiLanguage`
selects the UI language; with `QQmlApplicationEngine`, changing it calls `QQmlEngine::retranslate()`
(V, S116). `QQmlEngine::retranslate()` is a public slot for manual refresh (V, S89). 6.12 makes
`string.arg()` accept several arguments (V, S20).

**Locale formatting (V, S116).** `Qt.locale()`, `Qt.formatDate`, `formatTime`, `formatDateTime`
with `Locale` options.

**Right to left (V, S117, S118, S119).**

- Text alignment is automatic from the text's own direction in `Text`, `TextInput`, `TextEdit`.
- `LayoutMirroring.enabled` and `childrenInherit` mirror anchors, `Row`/`Grid`/`Flow`, `ListView`
  and `GridView`, and explicit left and right text alignment. It is **opt-in**: "If the
  LayoutMirroring attaching type has not been defined for an item, mirroring is not enabled"; the
  documentation's own example binds `LayoutMirroring.enabled` to the application layout
  direction (`Qt.application.layoutDirection`, which comes from `QGuiApplication`; V, source S120).
- Qt Quick Controls: `Control.mirrored` is true "when `LayoutMirroring.enabled` is true"; "As of
  Qt 6.2, the `locale` property no longer affects this property" (V, S119). So a mail client has to
  turn mirroring on itself for RTL locales. Qt Quick Layouts have a `layoutDirection` property
  (V, S121); whether they mirror automatically with `LayoutMirroring`: R.

**Bidi and shaping (V source S122; R for engine).** `Text` and `TextInput` lay out text with
`QTextLayout`; `TextEdit` uses the same text control as `QTextDocument`. These are the same
layout engines that Qt Widgets use, which shape through HarfBuzz (R). `Text` adds
`font.contextFontMerging` (6.8), `font.features` (6.6), `font.variableAxes` (6.7) (V, S123).

**Input methods (V source S122, R for per-platform behaviour).** `TextEdit` and `TextInput`
implement `inputMethodEvent` and `inputMethodQuery`; `preeditText` and `inputMethodComposing` are
exposed to QML (V, S123). Per-platform IME quality (macOS marked text, Windows TSF, Linux IBus,
Fcitx and Wayland text-input) was not verified; Qt 6.12 adds hints `ImhNoFullscreen` and
`ImhDecimalNumbersOnly` and fixes emoji sequence backspace in `QTextCursor::deletePreviousChar()`
(V, S20).

**Font fallback and emoji.** Handled by `QFontDatabase` and the platform font engines for both
toolkits (R). Qt 6.12 changes DirectWrite antialiasing selection (V, S20). Colour emoji in Qt Quick
`Text` with the default `QtRendering`: not verified.

**Vertical text.** No vertical writing mode appears in `qquicktext.cpp` at 6.12.1 (V, source S122,
search for "vertical text", "TopToBottom", "writingMode" returned nothing); the `Text`
documentation lists only horizontal alignment control (V, S18). Widgets: also absent (R).

**Known gaps against Widgets.** Documented: mirroring is not automatic (above); `TextEdit`
WYSIWYG typing of markup is unsupported (V, S123). Others: NF.

---

## E. Desktop behaviour

### E9. Things a desktop mail client needs

Each line: feature, state in Qt 6.12, whether C++ is needed, evidence.

- **Menu bar.** `MenuBar` is a native menu bar on **macOS** since 6.8 (delegates are then not
  used; `Qt::AA_DontUseNativeMenuBar` opts out). Windows and Linux: the menu bar is drawn by
  Qt Quick. No C++ needed. V, S124.
- **Native menus elsewhere.** `Qt.labs.platform` offers native `MenuBar`, `Menu`, `MenuItem`,
  `SystemTrayIcon`; the module is "experimental" and "not guaranteed to remain compatible". No C++.
  V, S125.
- **Context menus.** `Menu.popupType` since 6.8: `Popup.Native`, `Popup.Window`, `Popup.Item`.
  Native menus support only a subset of the `Menu` API, and `open()`/`popup()` "will be a blocking
  call on some platforms". No C++. V, S126.
- **`ContextMenu` attached type.** Since 6.9; opens on the platform's context-menu trigger. Text
  controls (`TextField`, `TextArea`, `SpinBox`) ship default context menus. V, S127, S126.
- **Dialogs.** `QtQuick.Dialogs` (file, folder, colour, font, message): native on Android, iOS,
  macOS, Windows and **on Linux only with the GTK+ platform theme**; otherwise a Qt Quick
  fallback. No C++. V, S128.
- **System tray.** `Qt.labs.platform` `SystemTrayIcon` (`available`, `supportsMessages`, `menu`,
  `geometry`). No C++. V, S125.
- **Multiple top-level windows.** `Window` and `ApplicationWindow`; the threaded render loop falls
  back to timer-driven animation when several windows are on screen. No C++. V, S13.
- **Drag and drop.** `Drag.dragType: Drag.Automatic` with `Drag.mimeData`, and `DropArea`
  (V, S129). That `Automatic` drags work with other applications and other windows of the same
  application: R (not verified). Qt 6.12's `QRangeModel` gained drag-and-drop control for item
  views (V, S50).
- **Text selection across delegates.** No built-in selection spanning several delegates; forum
  answers say it must be built by hand. `QListView` items have the same limit. W, S130.
- **Rich-text composer.** `TextEdit` and `TextArea` accept `RichText` and Markdown content.
  `TextEdit.cursorSelection` (technology preview since 6.7) reads and changes `font`, `color`,
  `alignment` and `text` of the selection; 6.11 added explicit `TextSelection` instances,
  `selectionStart/End`, `linkTo()`, `duplicate()`, `moveSelectionStart/End()`. `TextDocument`
  (`source`, `save`, `saveAs`) is tech preview and synchronous. "Interactively typing markup ...
  is not supported" in WYSIWYG mode. Lists, tables, inline images, block-level commands and
  anything not in the `TextSelection` property list need `QQuickTextDocument::textDocument()` and
  `QTextCursor` in C++. V, S123, S131, S90; the "needs C++" part is an inference from the
  property list.
- **Spell checking.** No spell-check property in the `Text`, `TextEdit`, `TextInput` or
  `TextArea` pages (V, absence, S123). `WebEngineProfile.spellCheckEnabled` exists for web
  content only (V, S83). KDE Sonnet provides a QML `SpellcheckHighlighter` to attach to a
  `TextArea`'s document, from KDE Frameworks (W, S132); its platform coverage on Windows and
  macOS: NF.
- **Printing.** The Qt Print Support module page has no QML types (V, absence, S133); forum
  answers route QML printing through a C++ object using `QPrinter` (W, S134). The print dialog is
  a Widgets class (R).
- **Shortcuts.** `Shortcut`, `Action`; 6.12: `MenuItem` shows the shortcut from an `Action`.
  No C++. V, S20.
- **Tooltips.** `ToolTip`; 6.12 adds `ToolTip.policy` and `QStyleHints::toolTipWakeUpDelay`.
  V, S135, S20.
- **Table header, resizing, sorting.** `HorizontalHeaderView` and `VerticalHeaderView` with
  `syncView`, `textRole`, `movableColumns` (6.8); `TableView.resizableColumns/Rows` (6.5). The
  header has no sort-on-click property; the application sorts the model. V, S136, S2.
- **Tree view.** `TreeView` (6.3) with `TreeViewDelegate`, `expand`, `collapse`,
  `expandRecursively`, `rootIndex` (6.6); editing triggers differ from `TableView` because
  double-tap expands. `Qt.labs.qmlmodels.TreeModel` for prototypes. V, S3, S20.
- **Platform look.** 6.12 adds `QtQuick.Controls.Native`, choosing the platform style at compile
  time. V, S20.

Other 6.12 desktop facts (V, S20): Windows CMake projects get a generated application manifest
(long-path awareness, UAC level); on Linux `QDesktopServices::openUrl()` prefers the XDG
OpenURI portal; on macOS `QScreen::grabWindow()` uses ScreenCaptureKit with a permission prompt.

---

### E10. Closing summary by invariant

"At least as good" means the evidence shows parity or better than Qt Widgets. "Weaker" means
Qt Quick is worse, or the evidence shows a gap that Widgets do not have. Strength: strong =
primary source read (V) and unambiguous; moderate = primary source but indirect or partial;
weak = secondary, excerpt, recalled, or absence of evidence.

### Performance

At least as good:

- Delegates are created only for the visible range plus `cacheBuffer`; pooling is available.
  Strong. S1, S2, S5.
- Scene-graph rendering on a dedicated thread on Windows (D3D11), macOS (Metal) and Linux
  (non-llvmpipe); the GUI thread is not blocked by GPU work. Strong. S13, S17.
- Coordinates are `qreal`/`int` row counts, so no 2^31-pixel wall of the kind reported for
  QTableView. Weak (Widgets side is a single Stack Overflow report; Quick float limits
  unmeasured). S62, S63.
- `fetchMore` works in Qt Quick views, TableView by `atYEndChanged`. Strong. S5, S6.
- Windows software fall-back (WARP) is automatic. Strong. S17.

Weaker:

- Scroll-bar and `contentHeight` are estimates for variable-height rows; sections worsen it;
  Widgets with uniform sizes have exact geometry. Strong. S1, S2.
- `layoutChanged` with an unknown hint and `modelReset` rebuild the view; a sort hint touches every
  item. Strong (source). S5.
- JavaScript on the GUI thread: GC runs on it in 5 ms steps by default; `gc()` stalls for hundreds
  of milliseconds; `WorkerScript` cannot feed a C++ model. Strong. S1, S12, S69.
- `qmlsc` (the stronger compiler) is commercial-only; `qmltc` is a tech preview. Strong. S8, S9.
- No measured desktop cold-start or memory comparison was found; the one number is embedded.
  Weak. S55.
- Linux and macOS have no automatic software fall-back; RDP behaviour has no source. Moderate.
  S17.

### Security

At least as good:

- Qt treats image decoders and text parsers as security-critical and fixes them on a published
  schedule; Widgets and Quick share those parsers. Strong. S95, S100.
- QML sources can be compiled into the binary and loaded from `qrc:`; XHR file access and the
  debugger are off by default. Strong. S10, S97, S99.

Weaker:

- Qt does not support running untrusted QML, and treats environment variables
  (`QT_PLUGIN_PATH`, `QML_IMPORT_PATH`, `PATH`) as trusted; QML adds an interpreter, a disk cache
  and an import path to the attack surface that Widgets do not have. Strong. S94, S95, S96, S10.
- The `Text` family loads remote images by default for styled or Markdown content; Widgets' rich
  text has the same engine, but the QML warning is explicit. Moderate. S18, S100.
- Several recent advisories hit Quick-only components (`VectorImage`, `Context2D.path`,
  `Text` `<img>`). Strong. S100.
- Web content: WebEngine is the only full HTML option, lags Chromium releases (base 140,
  patches up to 155 or 156 against Chrome 153 advisories in November 2026), ships no ARM64EC build,
  has no MinGW build, and its request interceptor and custom schemes are C++ only. Strong.
  S71 to S79, S83, S85. The same dependency exists for Widgets (`QWebEngineView`); the
  difference is only the QML surface.
- Qt WebView on Linux needs WebEngine anyway. Strong. S81.

### Accessibility

At least as good:

- The `Accessible` attached type is richer in 6.12 (`expandable`, `labelledBy`, `announce`);
  UIA, AT-SPI and NSAccessibility bridges serve both toolkits. Strong. S105, S103.
- High-contrast support for Qt Quick Controls styles arrived in 6.10 alongside Widgets. Strong.
  S110.

Weaker:

- `TableView` and `TreeView` have no table or tree accessible interfaces; Widgets' item views
  have them with headers and selection. Strong (source). S103, S107.
- `ListView` accessibility is a tech-preview viewport interface; per-row semantics for a 1M-row
  list are unverified. Moderate. S103, S137.
- No lint for missing accessible names or roles in `qmllint`. Strong (source). S114.
- Delegates not created are invisible to the accessibility tree; Widgets' `QAccessibleTable`
  answers for every row from the model. Moderate (inferred from `ListView` source and views'
  realised-only design). S103, S1.

### Internationalisation

At least as good:

- `qsTr` with plurals, `qsTrId`, dynamic `Qt.uiLanguage` with `retranslate()`, `Qt.locale()`
  formatting. Strong. S116, S89.
- Bidi alignment automatic in `Text`, `TextInput`, `TextEdit`; same `QTextLayout` machinery
  as Widgets. Moderate. S117, S122.

Weaker:

- Mirroring is opt-in (`LayoutMirroring`), not driven by the locale, even for Controls since 6.2.
  Strong. S117, S119.
- Per-platform IME and emoji behaviour in Quick text inputs is unverified. Weak. S123.
- No vertical text in either toolkit. Moderate. S122.

### Desktop behaviour

At least as good:

- Native macOS menu bar since 6.8, native popup menus, `ContextMenu`, native file dialogs on
  Windows and macOS, system tray, shortcuts, tooltips, `TreeView`, `TableView` header views.
  Strong. S124 to S128, S135, S136.

Weaker:

- Windows and Linux menu bars are not native; native Linux dialogs only with the GTK+ platform
  theme; tray and native menus live in an experimental module. Strong. S124, S125, S128.
- No spell-check, printing or full rich-text editing API in QML; each needs C++ or KDE Sonnet.
  Strong for absence in the docs read. S123, S131, S133, S132.
- No column sort on click, no built-in cross-delegate text selection. Moderate. S136, S130.
- Several text-editing APIs (`TextDocument`, `cursorSelection`) are technology preview. Strong.
  S90, S131.

### What could not be established

- Float-precision behaviour of Qt Quick at about 24 million pixels of content height.
- Desktop cold-start numbers and a controlled memory comparison.
- Whether `QtWebEngineQuick::initialize()` is still required in 6.140 (page not read).
- Windows ARM64 (non-EC) WebEngine availability in 6.140.
- Behaviour over RDP; per-platform IME details; screen-reader behaviour with large `ListView`.
- Whether the C++ `QQuickWebEngineProfile` behind the QML type accepts a URL request interceptor.

---

## Sources

All read on 2026-12-07 unless stated. `doc.qt.io/qt-6.12` is the 6.12.1 documentation;
`doc.qt.io/qt-6` shows the same release (and WebEngine 6.140.0 for its own pages).

Documentation, Qt Quick and QML
- S1 https://doc.qt.io/qt-6.12/qml-qtquick-listview.html and
  https://doc.qt.io/qt-6.12/qtquick-performance.html (6.12.1)
- S2 https://doc.qt.io/qt-6.12/qml-qtquick-tableview.html
- S3 https://doc.qt.io/qt-6.12/qml-qtquick-treeview.html
- S4 https://doc.qt.io/qt-6.12/qml-qtquick-listview.html (cacheBuffer section)
- S5 https://github.com/qt/qtdeclarative/blob/v6.12.1/src/qmlmodels/qqmldelegatemodel.cpp
- S6 https://github.com/qt/qtdeclarative/blob/v6.12.1/src/quick/items/qquicktableview.cpp
- S7 https://doc.qt.io/qt-6.12/qtqml-qtquick-compiler-tech.html
- S8 https://doc.qt.io/qt-6.12/qtqml-qml-script-compiler.html
- S9 https://doc.qt.io/qt-6.12/qtqml-qml-type-compiler.html
- S10 https://doc.qt.io/qt-6.12/qmldiskcache.html
- S11 https://doc.qt.io/qt-6.12/qtqml-javascript-finetuning.html
- S12 https://doc.qt.io/qt-6.12/qtqml-javascript-memory.html
- S13 https://doc.qt.io/qt-6.12/qtquick-visualcanvas-scenegraph.html
- S14 https://doc.qt.io/qt-6.12/qtquick-visualcanvas-scenegraph-renderer.html
- S15 https://doc.qt.io/qt-6/windows-graphics.html (search excerpt only, 6.12)
- S16 https://doc.qt.io/qt-6.12/qtquick-visualcanvas-adaptations-software.html
- S17 qtdeclarative v6.12.1: `src/quick/scenegraph/qsgrenderloop.cpp`, `qsgrhisupport.cpp`,
  `qsgcontextplugin.cpp` (github.com/qt/qtdeclarative, raw files)
- S18 https://doc.qt.io/qt-6.12/qml-qtquick-text.html
- S19 https://doc.qt.io/qt-6.12/qquickwindow.html
- S20 https://doc.qt.io/qt-6.12/whatsnew612.html
- S50 https://www.qt.io/blog/qt-6.12-released (2026-09-30)
- S51 https://www.qt.io/blog/qt-6.12.1-released (2026-11-23, excerpt)
- S52 https://www.qt.io/blog/qt-bridges-technology-preview-rust-csharp (2026-10-27)
- S53 https://doc.qt.io/qt-6.12/supported-platforms.html
- S54 https://www.qt.io/blog/compiling-qml-to-c-annotating-javascript-functions (2022-08-01) and
  https://www.qt.io/blog/compiling-qml-to-c-making-types-visible (2022-08-01)
- S55 https://www.qt.io/blog/benchmark-of-qtquickcompiler-on-low-end-embedded-linux (2025-03-21)
- S56 https://www.qt.io/blog/qt-6.6-and-6.7-make-qml-faster-than-ever-a-new-benchmark-and-analysis
  (2023-12-18)
- S57 https://lists.qt-project.org/pipermail/development/2022-June/042657.html (2022-06-16)
- S58 https://www.stratuscube.dev/articles/qml-vs-qt-widgets-file-size-and-memory-cpp (2025-03-14)
- S60 https://forum.qt.io/topic/163026/mitigate-variable-delegate-size-issue-in-listview
- S61 qtdeclarative v6.12.1 `src/quick/accessible/` (factory, list view, item) and
  `src/quick/items/qquicklistview.cpp`
- S62 https://doc.qt.io/qt-6.12/qquickitem.html (excerpt: `x : qreal`)
- S63 https://stackoverflow.com/questions/78958330 (71,582,788-row limit report)
- S64 https://doc.qt.io/qt-6/qtquick-models-threadedfetchmore-example.html (excerpt)
- S65 https://doc.qt.io/qt-6.12/model-view-programming.html
- S66 https://doc.qt.io/qt-6.12/qlistview.html
- S67 https://doc.qt.io/qt-6.12/qtreeview.html
- S68 https://forum.qt.io/topic/159449 (2024-11-04)
- S69 qtdeclarative v6.12.1 `src/qml/memory/qv4mm.cpp`
- S70 https://doc.qt.io/qt-6.12/qtquick-bestpractices.html

WebEngine, WebView, security
- S71 https://doc.qt.io/qt-6/qtwebengine-overview.html (WebEngine 6.140.0)
- S72 https://doc.qt.io/qtwebengine/qwe-releases.html
- S73 https://wiki.qt.io/QtWebEngine/ChromiumVersions
- S74 https://www.qt.io/blog/new-release-cadence-for-qt-webengine-and-qt-pdf (2026-11-13)
- S75 https://lists.qt-project.org/pipermail/announce/2026-November/000697.html (2026-11-26)
- S76 https://lists.qt-project.org/pipermail/announce/2026-November/000696.html (2026-11-25)
- S77 https://www.qt.io/blog/security-advisory-chrome-153-0-8010-52-webengine (2026-11-30, excerpt)
- S78 https://doc.qt.io/qt-6/qtwebengine-platform-notes.html
- S79 https://forum.qt.io/topic/160391 (2024-12-29)
- S80 https://doc.qt.io/qt-6/qtwebengine-licensing.html
- S81 https://doc.qt.io/qt-6.12/qtwebview-index.html
- S82 https://doc.qt.io/qt-6/qml-qtwebengine-webenginesettings.html
- S83 https://doc.qt.io/qt-6/qml-qtwebengine-webengineprofile.html
- S84 https://doc.qt.io/qt-6/qml-qtwebengine-webengineview.html
- S85 https://doc.qt.io/qtwebengine/qtwebengine-features.html (custom schemes, snapshot site)
- S86 https://api.kde.org/webengineviewer-loadexternalreferencesurlinterceptor.html
- S87 https://bugs.kde.org/show_bug.cgi?id=390452 and https://bugs.kde.org/show_bug.cgi?id=365299
- S88 https://doc.qt.io/qt-6.12/richtext-html-subset.html
- S89 https://doc.qt.io/qt-6.12/qqmlengine.html
- S90 https://doc.qt.io/qt-6.12/qml-qtquick-textdocument.html
- S91 https://phabricator.kde.org/D19559 (2019, diff excerpt)
- S92 https://cmollekopf.wordpress.com/2020/02/25/last-months-in-kube-2/ (excerpt)
- S93 as S87
- S94 https://doc.qt.io/qt-6.12/untrusteddata.html
- S95 https://doc.qt.io/qt-6.12/shared-security-model.html
- S96 https://doc.qt.io/qt-6.12/qtqml-syntax-imports.html
- S97 https://doc.qt.io/qt-6.12/qtquick-debugging.html
- S98 https://doc.qt.io/qt-6.12/qml-qtqml-qt.html
- S99 https://doc.qt.io/qt-6.12/qml-qtqml-xmlhttprequest.html (search excerpt)
- S100 https://wiki.qt.io/List_of_known_vulnerabilities_in_Qt_products (page dated 2026-11-07)

Accessibility and i18n
- S101 https://doc.qt.io/qt-6.12/accessible.html
- S102 https://doc.qt.io/qt-6.12/qaccessible.html (excerpt)
- S103 qtdeclarative v6.12.1 `src/quick/accessible`, `src/quicktemplates/accessible`; qtbase
  v6.12.1 `src/plugins/platforms/windows/qwindowsintegration.cpp`
- S104 https://doc.qt.io/qt-6.12/whatsnew611.html
- S105 https://doc.qt.io/qt-6.12/qml-qtquick-accessible.html
- S106 https://doc.qt.io/qt-6.12/accessible-qtquick.html
- S107 qtbase v6.12.1 `src/widgets/accessible/itemviews.cpp` and `itemviews_p.h`
- S108 as S104
- S109 https://doc.qt.io/qt-6.12/whatsnew68.html and whatsnew69.html, whatsnew610.html
- S110 https://www.qt.io/blog/high-contrast-mode-in-qt-6.10 (2025-09-15) and
  https://www.qt.io/blog/qt-6.10-released
- S111 as S101
- S112 as S109
- S113 https://github.com/GNOME/accerciser (excerpt)
- S114 qtdeclarative v6.12.1 `src/qmlcompiler/qqmljslogger.cpp`,
  `src/plugins/qmllint/quick/quicklintplugin.cpp`
- S115 https://doc.qt.io/qt-6.12/qtquick-tools-and-utilities.html
- S116 https://doc.qt.io/qt-6.12/qml-qtqml-qt.html
- S117 https://doc.qt.io/qt-6.12/qtquick-positioning-righttoleft.html
- S118 https://doc.qt.io/qt-6.12/qml-qtquick-layoutmirroring.html
- S119 https://doc.qt.io/qt-6.12/qml-qtquick-controls-control.html
- S120 qtdeclarative v6.12.1 `src/quick/util/qquickapplication.cpp`
- S121 https://doc.qt.io/qt-6.12/qml-qtquick-layouts-layout.html
- S122 qtdeclarative v6.12.1 `src/quick/items/qquicktext.cpp`, `qquicktextinput.cpp`,
  `qquicktextedit.cpp`
- S123 https://doc.qt.io/qt-6.12/qml-qtquick-textedit.html, `...-textinput.html`,
  `...-controls-textarea.html`
- S137 https://doc.qt.io/qt-6.12/qaccessibleviewportinterface.html

Desktop behaviour
- S124 https://doc.qt.io/qt-6.12/qml-qtquick-controls-menubar.html
- S125 https://doc.qt.io/qt-6.12/qtlabsplatform-index.html and
  `qml-qt-labs-platform-systemtrayicon.html`
- S126 https://doc.qt.io/qt-6.12/qml-qtquick-controls-menu.html
- S127 https://doc.qt.io/qt-6.12/qml-qtquick-controls-contextmenu.html
- S128 https://doc.qt.io/qt-6.12/qml-qtquick-dialogs-filedialog.html
- S129 https://doc.qt.io/qt-6.12/qml-qtquick-drag.html and `qml-qtquick-droparea.html`
- S130 https://forum.qt.io/topic/109920 (2019-12-19, excerpt)
- S131 https://doc.qt.io/qt-6.12/qml-qtquick-textselection.html
- S132 https://api.kde.org/qml-org-kde-sonnet-spellcheckhighlighter.html (excerpt)
- S133 https://doc.qt.io/qt-6.12/qtprintsupport-index.html
- S134 https://forum.qt.io/topic/57861 (2015-08-20)
- S135 https://doc.qt.io/qt-6.12/qml-qtquick-controls-tooltip.html
- S136 https://doc.qt.io/qt-6.12/qml-qtquick-controls-horizontalheaderview.html
