# HTML mail rendering without Qt WebEngine: Servo, Blitz and the alternatives

Date of research: 2026-12-07. Scope: facts and feasibility ratings only; no design and no overall
verdict. Earlier reports `cxx-qt-qml.md` and `qtquick-invariants.md` in this directory are cited as
"prior report" and were not redone.

Marking: **V** = verified today from a primary source (source id in square brackets, listed at the
end). **R** = recalled from memory, not re-read today. **I** = inference drawn from verified facts
(the reasoning is given). "Cloned" means a `git clone --depth 1` made today under
`/private/tmp/claude-501/s/713062087652/scratchpad/dl-html/` and only read, never built or run.
Feasibility ratings use: *feasible*, *feasible with caveats*, *doubtful*, *not feasible without
C++*.

Headline facts that shape every section (all V unless marked):

- Blitz is the only Rust-native engine found that is in use for real-world HTML mail today
  (Flectar Mail, AGPL-3.0, Slint UI, JMAP client). It carries 45 patch files on top of Blitz
  0.3.0-beta.4 for email layout [S30, S31].
- Servo has been on crates.io since 2026-04-13, but it cannot be built without SpiderMonkey, has no
  run-time switch to turn scripting off, has no find-in-page or print API, and its content-process
  sandbox does not exist on arm64 or Windows [S1, S2, S4].
- The CXX-Qt painted-item route (CPU pixels, `QQuickPaintedItem`, `QPainter`, `QImage`) is verified
  to exist in the CXX-Qt tree; the GPU route is blocked without C++ [S40, S41, S42, S43].
- `WindowContainer` is "Since: Qt 6.8", not 6.6 [S44].

---------------------------------------------------------------------------------------------------

## 1. Servo as an embeddable engine

### 1.1 State, versions, funding

- Repository `servo/servo`, licence MPL-2.0, cloned HEAD dated 2026-12-07; workspace version in
  `Cargo.toml` is `0.9.0` (development), required Rust `1.88.0`, pinned toolchain `1.99.1`
  (V, cloned `Cargo.toml`, `rust-toolchain.toml`) [S1].
- crates.io: `servo` 0.8.0, published about 2026-11-07, 15 versions, 92,563 downloads, "4.2K SLoC"
  (a facade crate over many `servo-*` crates) (V) [S2, S3]. First crates.io release v0.1.0 on
  2026-04-13; the announcement says the version number "reflects our growing confidence in Servo's
  embedding API" and that no 1.0 definition exists yet (V) [S4].
- Cadence: monthly releases (GitHub tag v0.8.0 on 2026-11-09 holds October's 588 commits) (V)
  [S3, S5]. Breaking API changes are "expected" monthly; a half-yearly LTS branch exists
  (new LTS every 6 months, 9 months support, security fixes only, "best-effort" by community
  volunteers, one named maintainer plus "TBD") (V) [S6]. The migration guide from 0.1 to the
  0.6 LTS lists renamed prefs, moved features and "if you use a preference that doesn't exist
  servo will panic" (V) [S6].
- Funding and governance: Servo is a Linux Foundation Europe project; donations are 8,057 USD per
  month (October 2026), used for CI servers, an intern and "maintainer work" (V) [S5, S7]. A year of
  donation-funded maintainer work is reported in a 2026-09-15 post (title V; body not read) [S7].
  Corporate contributors (Igalia and others): R, not checked today.
- The LTS page says plainly: "Servo is provided AS IS and no specific guarantees are given,
  including security guarantees", and "The risk profile of using Servo in an app to render known,
  trusted content is very different from using Servo as a browser to render arbitrary content" (V)
  [S6]. Mail is arbitrary content.

### 1.2 Platforms, build requirements, size

- Developed on 64-bit macOS, Linux, Windows, OpenHarmony, Android (V) [S2].
- v0.8.0 release assets: `x86_64-windows-msvc` (exe 109 MiB, zip 98 MiB),
  `aarch64-apple-darwin` and `x86_64-apple-darwin` (dmg 109 and 112 MiB), `aarch64-linux-gnu` and
  `x86_64-linux-gnu` (tar.gz 46 and 47 MiB). **No Windows ARM64 asset** (V) [S3]. The Windows CI
  workflow runs on `windows-2022`; no arm64 job found (V, cloned `.github/workflows/windows.yml`)
  [S1]. macOS CI has an `arm64` input and Linux has `linux-arm64.yml` (V) [S1].
- Build: `./mach bootstrap` needs `uv`, `rustup`, on Windows Visual Studio 2022 with the ATL
  component; the LTS notes give "minimum supported C/C++ compiler is clang-19" (V) [S2, S6].
  `mozjs` (SpiderMonkey) is pinned `=0.28.0` in the workspace and built by `mozjs_sys` (C++, V
  cloned `Cargo.toml`, `Cargo.lock`) [S1]. Build time: not measured, not found in docs (unknown).
  A bare compile of SpiderMonkey is known to be long (R).
- Binary size for an embedder: unknown. The release assets above are the servoshell demo with
  default features (WebGL, WebGPU, media), so they are an upper bound only. The `servo` crate has
  optional features (`webgl`, `webgpu`, `webxr`, `media-gstreamer`, `devtools`, `multiprocess`,
  `js_jit`) and a `default_web_features` group (V cloned `components/servo/Cargo.toml`) [S1].
  October's post says devtools can now be compiled out "which can reduce the size" (V) [S5].

### 1.3 Embedding API

- Entry points (V, cloned `components/servo/`, `doc.servo.org/servo` snippet) [S1, S8]: `Servo`
  (via `ServoBuilder`), `WebViewBuilder::new(&servo, rendering_context)`, `WebView` (methods
  include `load`, `resize`, `set_hidpi_scale_factor`, `notify_input_event`, `notify_scroll_event`,
  `set_page_zoom`, `pinch_zoom`, `notify_theme_change`, `take_screenshot`, `paint`,
  `evaluate_javascript`, `set_accessibility_active`, `accesskit_tree_id`), `WebViewDelegate`
  (a trait of about 25 callbacks), `ServoDelegate`, `ClipboardDelegate`, `UserContentManager`
  (user scripts and user stylesheets), `NetworkManager`, `SiteDataManager`.
- Event loop: Servo runs its own threads; the embedder supplies an `EventLoopWaker` and pumps
  `servo.spin_event_loop()` (V, Slint post and example) [S9, S10].
- Rendering contexts (trait `RenderingContext`, V cloned
  `components/shared/paint/rendering_context.rs`) [S1]: `WindowRenderingContext` (a native window
  handle), `OffscreenRenderingContext`, `SoftwareRenderingContext` (surfman software context), plus
  any custom implementation. The trait includes
  `fn read_to_image(&self, rect) -> Option<RgbaImage>` ("read the contents into an in-memory
  image"), `resize`, `present`, `make_current`.
- Compositor: WebRender over OpenGL, via the `surfman` crate; ANGLE through `mozangle` with the
  `no-wgl` feature on Windows (V, `Cargo.toml` features) [S1]. A `vello` feature exists
  (`servo-constellation/vello`, V) but I did not establish what it covers (canvas, R). wgpu is used
  by the optional WebGPU feature (V) and by Slint's glue, not by Servo's page compositor [S10].

### 1.4 Network control, custom schemes, JavaScript

- Resource interception: `WebViewDelegate::load_web_resource(&self, webview, load:
  WebResourceLoad)`;
  doc comment: "created for all HTTP requests"; the embedder may call `load.intercept(response)`,
  stream `send_body_data`, then `finish()` or `cancel()` (V, cloned `webview_delegate.rs`) [S1].
  `WebResourceRequest` carries method, url, headers, destination, referrer, `is_for_main_frame`,
  `is_redirect` (V, `net/request_interceptor.rs`) [S1].
- **Default is allow**: if the delegate does nothing the load proceeds (`DoNotIntercept` is the
  default response, V). A deny-everything policy therefore needs an explicit `cancel()` per request.
- Coverage: `RequestInterceptor::intercept_request` is called in `main_fetch` before the
  scheme-specific fetch steps and before the cache and preload candidates (V, cloned
  `components/net/fetch/methods.rs` lines 574-585) [S1]. I infer (I) it therefore also sees `data:`,
  `blob:` and unknown schemes such as `cid:`; I did not run it. Servo also has an HTTP cache and
  service workers (gated by a pref) that I did not check against the interceptor (unknown).
- Custom protocol handlers: `WebViewDelegate::request_protocol_handler` exists, but it answers
  `navigator.registerProtocolHandler` (V, delegate method list) [S1]. Serving `cid:` is done by the
  interceptor above (I), or by rewriting `cid:` to `data:` URLs beforehand.
- **JavaScript cannot be compiled out and no run-time switch exists in this snapshot.**
  `script` (with `mozjs`) is an unconditional dependency of `servo`; `grep` for
  `javascript_enabled`, `js_enabled`, `scripting_enabled` over `components` and `ports` finds only
  the internal `Document::scripting_enabled()`, which returns true when the document has a browsing
  context and the active sandboxing flags do not include `SANDBOXED_SCRIPTS_BROWSING_CONTEXT_FLAG`
  (V, cloned `components/script/dom/document/document.rs` line 1707; prefs file lists only
  `js_asmjs_enabled` for JS) [S1]. Issue #49296 asks for dynamic JIT control and is open (V)
  [S11]. Routes to "no script" are therefore (I): a `Content-Security-Policy` response header on an
  intercepted document, or `sandbox` on the frame. The `content-security-policy` crate 0.9 is a
  dependency (V), but I did not test CSP enforcement. **The sandbox route has a recent advisory**,
  see 1.8.

### 1.5 Interaction and mail-relevant features

- Text selection: implemented; double and triple click extend to word and line (V, October post)
  [S5]; August post is titled "CSS Grid, text selection" (title V) [S7]. Copy goes through
  `ClipboardDelegate::set_text` (V) [S1].
- Link clicks: `WebViewDelegate::request_navigation(webview, NavigationRequest)` lets the embedder
  allow or deny navigation (V, method list) [S1]; middle-click opens a new WebView request (V) [S5].
- Find in page: **no embedding API** (V: no `find` method in `components/servo`; feature request
  #49921 "Ctrl + F for searching text on a page" is open) [S1, S11].
- Printing: **no embedding API found** (V: no print method in `components/servo`; no open or closed
  issue found by the search "window.print printing") [S1, S11].
- Zoom: `WebView::set_page_zoom` (0.1 to 10, relayout) and pinch zoom (V) [S1].
- Dark mode: `WebView::notify_theme_change(Theme)` (V) and `UserContentManager::add_stylesheet` for
  injected CSS (V) [S1]. Automatic colour inversion of light-only emails: not provided (R).
- Accessibility: `set_accessibility_active`, `notify_accessibility_tree_update(TreeUpdate)`
  (AccessKit 0.25), enabled by the `accessibility_enabled` preference; "many more ARIA roles" in
  October; still listed under "work in progress" (V) [S1, S5]. The embedder must graft the subtree
  into its own AccessKit tree.
- CSS coverage: Grid default-on, flexbox, floats, tables, quirks mode (October post lists quirks
  mode fixes #48942, #39869, #48978, #49211), table appearance attributes (#49120 and others),
  `hspace`/`vspace` on images (V) [S5]. WPT pass rates: `servo.org/wpt` (not read).
- Web fonts: network-fetched, so blocked by the interceptor; embedder font handling uses
  FreeType (`bundled_freetype` feature, default `bundled`) and `harfrust` shaping by default;
  HarfBuzz is a selectable alternative (`harfbuzz` feature) (V, `Cargo.toml`) [S1].
- RTL and complex scripts: ISO-8859-8 and bidi fixes appear in release notes (V) [S5]; no
  systematic evidence read (unknown).

### 1.6 Multi-process and sandboxing

- `multiprocess` is a default crate feature but needs the `--multiprocess` run-time preference;
  `--sandbox` activates `gaol`'s `ChildSandbox` **only** when the target is not Windows, iOS,
  Android, ARM, `aarch64`, RISC-V or OHOS; otherwise `create_sandbox()` panics with "Sandboxing is
  not supported on Windows, iOS, ARM, RISC-V targets and android" (V, cloned
  `components/servo/servo.rs` lines 1474-1570) [S1]. So a content-process sandbox exists only on
  x86_64 Linux and macOS, and not on macOS arm64, Linux arm64 or Windows (any arch).
- Process isolation roadmap: issue #20567 "Process isolation metabug" is open (V) [S11].
- Existing wrapper that runs Servo in a child process by re-executing the host binary:
  `nacho/servo-gtk` ("You must call `run_as_runner_if_requested()` as the very first thing in
  `main()`") (V, search snippet; repository not cloned) [S12].

### 1.7 Existing embeddings in other toolkits

- **Qt**: KDAB `cxx-qt-servo-webview` (blog 2024-04-05). Uses CXX-Qt 0.6, a surfman OpenGL
  context, `QQuickFramebufferObject` and **hand-written C++** (`cpp/helpers.cpp`, a 30-line
  `QOpenGLFramebufferObject` blit helper) (V, cloned) [S13, S14]. Last commit 2024-04-26 (V,
  cloned `git log`); README says Wayland only; depends on a `libservo` git revision and a patched
  `surfman`; a reader's comment notes the private APIs changed constantly (V) [S13, S14]. It is
  stale and not a no-C++ example.
- **Slint**: official example `examples/servo` (blog 2026-01-19). GPU path by sharing textures into
  a wgpu device (IOSurface to Metal on macOS, Vulkan external memory on Linux and Android, DirectX
  on Windows "has since landed"); first iteration was a software buffer copied into a Slint `Image`
  every frame, which the authors call "far from performant" (V) [S9, S10].
- **GTK**: `nacho/servo-gtk` (V, snippet) [S12]. **winit**: `components/servo/examples/
  winit_minimal.rs` (V, cloned) [S1]. **egui**: R, not checked.
- **Tauri/wry**: Verso (Servo-based browser) was the vehicle; Tauri published an "experimental
  Tauri Verso integration" on 2025-03-30; the Verso repository is now **archived** with the note
  "no longer maintained ... unable to keep pace with these updates due to limited manpower and
  funding" (V) [S15, S16].
- Servo in QML with zero C++: none found (the search for Servo plus Qt, QML returned only the KDAB
  demo).

### 1.8 Security posture

- Rust code plus SpiderMonkey (C++ in `mozjs_sys`), FreeType (`freetype-sys`), HarfBuzz (optional),
  ANGLE (`mozangle`), GStreamer (optional), libz (V, `Cargo.lock` names) [S1].
- GitHub security advisories on `servo/servo`, five published **2026-11-04**, all severity high (V)
  [S17]: GHSA-g642-f7qj-wgxp (privileged `navigator.servo` prefs API reachable from web content in
  `about:srcdoc` iframes); GHSA-vvch-3239-m2r8 (ASan SEGV in SpiderMonkey GC header code);
  GHSA-cf7w-84p6-grm7 (heap use-after-free in Rust `Cell`); **GHSA-mg7q-9x8x-p5p8** ("`meta
  refresh` can execute `javascript:` in `sandbox=""`": "bypasses the sandbox's script
  prohibition"); GHSA-pxh3-4qqv-58mg (declarative refresh can auto-navigate a sandboxed iframe).
  Consequence for a no-JS requirement: the `sandbox=""` route has been shown to fail in this
  engine within the last five weeks (I from V).
- Fuzzing: no fuzz harness found by `grep fuzz` over `.github` and `docs` in the clone;
  `libfuzzer-sys`
  appears only as a transitive lockfile entry (V; absence in two directories is weak evidence) [S1].

### 1.9 Feasibility rating, Servo

- Technically reachable: *feasible with caveats* for the CPU path (custom or software
  `RenderingContext`, `read_to_image`, `QImage`, painted item); no verified example exists for
  CXX-Qt 0.10 and Servo 0.8 (I).
- Fit to the stated threat model (hostile HTML, no code, no network): *doubtful*; scripting cannot
  be removed, a sandbox does not exist on arm64 or Windows, the project disclaims security
  guarantees (V). Fit to the feature list: no find, no print (V).

---------------------------------------------------------------------------------------------------

## 2. Blitz (DioxusLabs/blitz)

### 2.1 State, versions, licence, activity

- Cloned HEAD 2026-12-04; workspace version `0.3.0-beta.6`; crates.io `blitz`, `blitz-dom`,
  `blitz-html`, `blitz-paint`, `blitz-net` all 0.3.0-beta.6 published 2026-11-27; `blitz-dom` has
  398,955 total downloads (V, crates.io API) [S1b, S18]. README: "currently in a **beta** state ...
  many bugs and missing features" (V) [S19]. 0.1 Alpha was June 2025; the 0.3 Beta milestone was
  "Estimated August 2026" and shipped late November (V, roadmap issue #119) [S20].
- 100 most recent commits span 2026-11-16 to 2026-12-04; 64 contributors on the first API page; 572
  open issues; 4,608 stars (V, GitHub API) [S20].
- Dependencies: Stylo 0.25 (CSS), Taffy (box layout), Parley 0.14 (text), html5ever 0.40,
  AccessKit, `image`, `usvg` (SVG), `wuff` (WOFF), ICU4X segmenter and case mapping,
  `skrifa`; painting through `anyrender` (V, workspace `Cargo.toml`) [S19].
- Licence: Blitz code `MIT OR Apache-2.0`; the dependency tree includes MPL-2.0 (Servo/Stylo and
  others); the project's review (7 October 2026) states GPL, AGPL and LGPL fail its own policy
  check, i.e. none is in the tree (V, `docs/licensing.md`) [S19]. Compatibility of MIT, Apache-2.0
  and MPL-2.0 code with a GPL-3.0-only combined work: R (standard FSF position; not a legal
  opinion).
- Funding and maintainers: Dioxus Labs; the about page names HTML email, ePUB and Markdown as
  target uses and the strategy as "HTML-and-CSS-only rendering" plus Dioxus Native (V) [S21].
  Funding detail: unknown.

### 2.2 Crates and the pieces mail needs

- `blitz-dom` (DOM, Stylo cascade, layout, events, selection, AccessKit tree), `blitz-html`
  (html5ever parser), `blitz-net` (reqwest-based fetcher), `blitz-paint` (DOM to `anyrender`
  draw calls), `blitz-traits` (traits), `blitz-shell` (winit window host), `blitz` (wrapper)
  (V, README and `packages/`) [S19]. A host that does not use winit needs only `blitz-dom`,
  `blitz-html`, `blitz-paint`, `blitz-traits` plus an `anyrender` backend.
- No JavaScript engine exists in the tree (V, README: "We don't yet have Blitz bindings for ...
  JavaScript"; `<script>` is only metadata in Flectar's code) [S19, S30]. Forms: the form submit
  path calls a `NavigationProvider` and can be a no-op (V) [S1b].
- Network control: `trait NetProvider { fn fetch(&self, doc_id, request: Request, handler:
  Box<dyn NetHandler>); fn is_noop(&self) -> bool }`, installed via
  `DocumentConfig.net_provider`; `DocumentConfig.navigation_provider` receives link clicks
  (`NavigationProvider::navigate_to(NavigationOptions)`); `DocumentConfig.base_url`,
  `.ua_stylesheets`, `.media_type`, `.font_ctx`, `.abort_signal`, `.subdocument_depth` also
  exist (V, cloned `blitz-traits/src/net.rs`, `navigation.rs`, `blitz-dom/src/config.rs`) [S1b].
  Every sub-resource fetch (images, stylesheets, fonts, iframes) goes through the provider, so
  a provider that fails everything blocks everything. `data:` handling lives in `blitz-net`'s
  `Provider` (V, `blitz-net/src/lib.rs` line 154), so a custom provider must decode `data:`
  itself. `is_noop()` exists because "callers must NOT register resources as pending critical" or
  painting blocks forever (V).
- **Existence proof for the mail case**: Flectar's `src/remote.rs` is a "bounded network provider
  for images embedded in email HTML": embedded `data:` images always available, HTTP(S) "feature-
  and consent-gated" with byte and pixel budgets and "public-address pinning"; CID images are
  resolved to data URIs in the mail core before rendering (V, cloned) [S30].

### 2.3 Painting backends and offscreen rendering

- `anyrender` 0.15.1 (2026-11-24) and backends published or in the workspace:
  `anyrender_vello` (wgpu GPU), `anyrender_vello_cpu` 0.19.0 (pure-Rust CPU), `anyrender_vello_gpu`,
  `anyrender_skia`, `anyrender_tiny_skia` 0.1.0, `anyrender_serialize`, `anyrender_svg`,
  `softbuffer_window_renderer`, `pixels_window_renderer`, `wgpu_context` (V, crates.io API and
  GitHub contents listing) [S18, S22]. `vello_cpu` 0.5.0 was published 2026-12-07 (V) [S18].
- CPU render to a buffer: the `screenshot` example uses `anyrender::render_to_buffer` with
  `VelloCpuImageRenderer`, then `paint_scene(...)` (V, cloned `examples/screenshot.rs`) [S1b].
- Signature: `paint_scene(scene, doc, scale: f64, width: u32, height: u32, x_offset: u32,
  y_offset: u32)` (V, cloned `blitz-paint/src/lib.rs` line 45): a viewport or a tile is
  painted at an offset, so tiling is a supported shape. Flectar uses 512-device-pixel-tall tiles
  with one tile of overscan above and below (V) [S30].
- GPU: `examples/wgpu_texture` and Flectar's "GPU - WGPU" mode (Slint and Vello on a shared wgpu 30
  device, falls back to CPU) (V) [S1b, S31]. Vello CPU is the default in Flectar ("CPU - Low
  Memory ... Doesn't initialize WGPU") (V) [S31].
- Filter support is renderer-dependent: `filter` is "Supported with the Skia backend. Partially
  supported (blur and drop-shadow only) with Vello Hybrid"; Flectar wraps `vello_cpu` because it
  "runs only the first effect of a filter, and panics on the colour matrices" (V) [S23, S30].

### 2.4 CSS and HTML coverage relevant to mail

From the project's own status page (V, fetched 2026-12-07) [S23]:

- Supported: `display` block, inline, inline-block, flex, grid, contents, none; `position`
  static, relative, absolute, fixed; `float` and `clear` (listed as supported); `@font-face`;
  `box-sizing`; `max-width`; `opacity`; borders and radii; backgrounds including images and
  gradients; `text-shadow`; `border-spacing`, `table-layout`; `vertical-align`;
  `white-space-collapse`; media queries are evaluated, WPT `mediaqueries` interop score 52.69%
  (V) [S23, S24].
- **Floats are behind a cargo feature** `floats` (`taffy/float_layout`), not in `blitz-dom`'s
  default feature list (V, cloned `blitz-dom/Cargo.toml`); Flectar enables it (V) [S1b, S30].
- Tables: `display: table` is "Partial support ... emulated with CSS Grid"; `border-collapse`
  partial (borders assumed uniform, first cell's style used); `caption-side` and `empty-cells`
  unsupported (V) [S23]. Open issues: #1431 (cell height treated as fixed, not minimum), #1813
  (empty column takes a share of width) (V) [S25].
- Legacy presentational attributes: a `presentational_hints.rs` handles `bgcolor`, `align`,
  `valign`, `width`, `cellpadding`, `cellspacing` (V, cloned) [S1b]. Open: #1814 "The legacy
  `background` attribute isn't mapped to `background-image`" (V) [S25].
- **Quirks mode is not applied.** `blitz-html` records the parser's quirks mode but layout never
  reads it; issue #1812 (open, 2026-11-27): "About half of real-world HTML email is like this ...
  image-built layouts such as sliced banners or spacer rows come apart" (V, cloned
  `html_sink.rs`, issue text) [S1b, S25].
- Not supported (V, status page) [S23]: `overflow: auto`, `position: sticky` (in progress),
  `zoom`, `color-scheme` (and `<meta name=color-scheme>` ignored, issue #1077 open), `counter-*`,
  `content` images, `text-overflow` (in progress), `hyphens`, `line-clamp`, `border-image`, SVG
  styling (`fill`, `stroke`), `unicode-bidi`, `column-*`, `@page`, `break-*`, `appearance`.
- Overall WPT `css` subsuite at commit 56fe76f (2026-12-04): interop 54.17%; CSS2 75.62%
  (tests 75.48%); css-tables 58.60%; css-flexbox 88.07%; css-text 71.22%; css-writing-modes 46.60%;
  printing 2.38% (V) [S24].
- Real-mail maturity: Flectar's patch series README lists 45 files (0002 to 0042 plus 0090), titled
  for example "email table layout and presentational hints", "inline float layout", "table
  captions, anonymous tables and bevels", "percentage columns fill their table", "blocks inside
  inline elements", "skip unresolvable resource URLs" (the last "instead of panicking ... a
  relative `<img src>` failed the whole message") (V, cloned `patches/blitz/README.md`) [S31].
  Flectar's own README calls HTML rendering "the most experimental part" (V) [S30].
  Upstream Blitz issue #1828 (open): remote `@import` and `@font-face` "fail to resolve or panic"
  (V) [S25]. Some of Flectar's patches are backports of upstream work ("Backports upstream #1375
  and #1449", V) [S31]; how many have been merged upstream: unknown.

### 2.5 Text, scripts, interaction

- Text: Parley with `fontique` font discovery and `skrifa`/HarfRust-style shaping (R for the shaping
  crate; `parley` is a V dependency); `complex-scripts` feature enables dictionary-based line
  breaking; ICU4X segmenter and case mapping are dependencies (V) [S1b, S19].
- RTL: `direction` "Partial support: Supported for block-level but not inline-level boxes.
  Auto-detection of RTL text is supported for inline content"; `unicode-bidi` unsupported;
  `writing-mode` partial (V) [S23]. Mixed-direction emails with `<span dir=rtl>` are the risk (I).
- Selection: `selection.rs`, `get_selected_text()`, `find_text_position(x, y)`, hit testing via
  `BaseDocument::hit(x, y)`; `user-select` partly supported (V, cloned) [S1b, S23]. Flectar patches
  selection line breaks and selection across blocks (patches 0015, 0020, V) [S31].
- Links: pointer events and `NavigationProvider` (V). Scrolling: `viewport_scroll`,
  `set_viewport_scroll`, nested scroll nodes, overlay scrollbars (V) [S1b, S20]. Zoom: `zoom_by`,
  `zoom_to` on `BaseDocument` (V, `document.rs` lines 2481 and 2485) [S1b].
- Find in page: no engine API found (V: only element lookups by tag in `document.rs`); Flectar has
  its own `find_index` state in `renderer.rs` (V) [S1b, S30]. Browser UI "find" is listed as a
  wish in issue #363 (V) [S25].
- Dark mode: `Viewport::new(w, h, scale, ColorScheme::Light|Dark)` drives `prefers-color-scheme`
  (V, `screenshot.rs`) [S1b]; no `color-scheme` and no automatic inversion (V/I).
- Printing: `@page` and `break-*` unsupported, WPT printing 2.38%; the `anyrender` list has no PDF
  backend (V). The about page mentions rendering to PNG, JPEG "or even SVG" (V) [S21, S22, S23].
- Images: `image` crate (decoders chosen by features; `default-features = false` at workspace
  level, V), SVG via `usvg`, WOFF via `wuff`; Flectar adds decode limits and EXIF handling (V)
  [S19, S30, S31].
- Accessibility: `blitz-dom` builds an AccessKit tree (default feature `accessibility`). Open
  issues: #262 tracking ("needs a lot of work": incremental updates, ARIA, responding to events),
  #1498 "Accessibility action requests are ignored", #1499 "Buttons, links and headings named by
  their text content have no accessible name" (V) [S25]. AccessKit platform adapters "don't yet
  support rich text or hypertext" (V, AccessKit README) [S26].
- Performance: no benchmark found for large mail-like documents; issue #293 "Very slow resizing"
  open (V) [S25]. Flectar reports about 19.6 MiB private memory idle with the CPU renderer,
  measured by the vendor 2026-11-24 (V, vendor claim) [S32].

### 2.6 Embedding in a non-winit host

- `blitz-dom` and `blitz-paint` are independent of winit (winit is in `blitz-shell` only, V,
  README) [S19]. Flectar hosts Blitz inside Slint (it patches `i-slint-*` and Slint's winit backend)
  (V, `Cargo.toml` excludes and `crates/`) [S30]. The `screenshot` and `wgpu_texture` examples show
  no-window use (V).

### 2.7 Security posture

- Rust throughout the engine; `unsafe` occurrences in `blitz-dom`, `blitz-html`, `blitz-paint`
  source: 30 lines by `grep` (V, cloned) [S1b]. Native C code in the wider lockfile appears via
  system-font and codec crates (for example `yeslogic-fontconfig-sys` for Linux font discovery,
  `dav1d-sys`), but the lockfile covers example apps too, so the library's own native surface is
  not established (V for names; scope unknown).
- No fuzz harness found by `grep fuzz` in the clone (V, weak). No GitHub security advisories
  published for the repository (V: API returned none) [S17]. In-process, no sandbox. Panics are
  real (issues #1828, #1488; the vendor patched an `<img src>` panic); Flectar wraps Blitz calls in
  `std::panic::catch_unwind` at several call sites (V, `renderer.rs` lines 420, 449, 1026, 1225)
  [S30]. That requires `panic = "unwind"` (R).

### 2.8 Feasibility rating, Blitz

- *Feasible with caveats* for display of most mail with a CPU path; the caveats are layout
  fidelity (tables, quirks, floats feature, `background` attribute), missing find and print,
  incomplete RTL, immature accessibility, and either carrying a patch series like Flectar's or
  waiting for upstream. The only production-like user found says it is experimental (V).

---------------------------------------------------------------------------------------------------

## 3. Other Rust-native or small engines, parsing and sanitising

### 3.1 Engines

- **litehtml** (C++, BSD-3-Clause, 2,505 stars; pushed 2026-12-07): "does not draw any text,
  images, or other graphics" and requires the host to implement a `document_container` callback
  interface; "Using it as a full-featured browser engine is not recommended" (V) [S27]. A `litehtml`
  crate 0.2.6 (3,100 downloads) exists on crates.io; its nature not examined. The container
  interface is a C++ abstract class, which CXX-Qt cannot subclass: *not feasible without C++* (I).
- **Ladybird LibWeb** (C++): "alpha software, so some websites won't work, and it will crash
  sometimes"; multi-process with sandboxed WebContent; own LibJS (V, README) [S28]. Not an
  embeddable
  library as far as read (R). Unusable here on state alone.
- **Verso**: archived (V) [S16]. **Kosmonaut** (Rust, hobby): R, abandoned; not checked. **NetSurf**
  (C, own libcss/hubbub): R, not checked.
- **Stylo plus Taffy directly**: that is Blitz's core (`blitz-dom` is this combination);
  `stylo_taffy`
  is a published bridge crate (V) [S19]. Doing it again would repeat Blitz's work (I).
- **Dioxus Native**: a Dioxus front end on Blitz (V, README); not relevant to read-only HTML [S19].
- **Vello** (`vello_cpu` 0.5.0, 2026-12-07), **tiny-skia** 0.12.0 (2026-02-02), **cosmic-text**
  0.19.0 (2026-04-22): painters and text layout, not HTML engines (V, crates.io) [S18].

### 3.2 Parsing, sanitising, inlining

| Crate | Version (date) | Notes |
| --- | --- | --- |
| `ammonia` | 4.2.6 (2026-12-05) | whitelist sanitiser on html5ever; 24.6 M downloads |
| `html5ever` | 0.40.1 (2026-09-14) | the parser used by Servo, Blitz, ammonia |
| `scraper` | 0.29.0 (2026-10-21) | DOM and selectors over html5ever |
| `lol_html` | 3.0.3 (2026-10-28) | streaming rewriter (Cloudflare) |
| `css-inline` | 0.26.0 (2026-12-06) | inlines `<style>` into `style=""` |
| `html2text` | 0.17.4 (2026-10-18) | HTML to plain text |
| `mail-parser` | 1.0.4 (2026-12-03) | MIME parsing |

(V, crates.io API, all fetched 2026-12-07) [S18]. Usage notes are R.

- **ammonia**: "Ammonia is a whitelist-based HTML sanitization library ... uses html5ever to parse
  and serialize" (V, README) [S29]. By default it removes the content of `script` and `style`
  elements (V, `src/lib.rs` line 390). Four advisories in 2026, all category format-injection:
  RUSTSEC-2026-0193 (2026-06-30, mXSS via MathML `annotation-xml`), -0213 (2026-07-21, XSS via SVG
  `animate`/`set`), -0373 (2026-10-16, CSS `url()` case-insensitivity), -0533 (2026-11-12, embedded
  SVG and MathML mutation XSS); plus RUSTSEC-2025-0071 (V, advisory-db) [S33]. 4.2.6 (2026-12-05)
  adds URL sanitisation for `<source srcset>` and `cite` attributes, which "can lead to leaked IP
  addresses or remote request forgery" (V, CHANGELOG) [S29]. Flectar pins `ammonia = "4.1.9"` in its
  core crate (V) [S30]. How mail clients use it: Flectar (V); others R.
  Ammonia does not implement a CSS sanitiser beyond what these advisories imply (unknown depth);
  mail needs `<style>` kept, so a CSS-aware step is a separate task (I).
- **css-inline** and **lol_html** are standard companions for rewriting `cid:` and `src` URLs and
  inlining CSS before handing HTML to an engine (R).
- **Plain-text fallback**: `html2text` 0.17.4 is maintained (V). aerc, meli and Himalaya convert
  HTML to text (R, not checked).

### 3.3 Converting sanitised HTML to Qt rich text (`Text`, `TextEdit`)

- Qt's own warning and the supported subset are in the prior report (V there: `RichText` is an
  HTML 4 subset with a limited CSS set; `AutoText` can turn on remote image loading).
- **Remote image fetching, verified in Qt source today**: `QQuickText::loadResource` returns early
  for local files (left to `QTextDocument`) and `qrc:`; every other URL goes to
  `new QQuickPixmap(context->engine(), url, ...)`, i.e. the QML engine's loader, which uses the
  engine's network access manager (V, qtdeclarative `dev` branch `qquicktext.cpp` lines 296-358)
  [S34]. So `http(s)` images in `img src` are fetched unless the URL is rewritten.
- Control without C++: rewrite every `img src` and CSS `background` URL on the Rust side to
  `file:` or `qrc:` (local, loaded by `QTextDocument`) or strip it. A C++ interceptor
  (`QQmlNetworkAccessManagerFactory` or `addUrlInterceptor`) is the engine-level control and is
  C++-only (prior report). Whether `data:` URLs in `Text` bypass the network entirely: unknown
  (the `QQuickPixmap` path was not read).
- Loss (R, not tested): no cascade of `<style>` blocks beyond what Qt's parser accepts, no media
  queries, no flex or grid, no `position`, `max-width` handling is limited, tables are laid out by
  Qt's own algorithm, and widths in nested tables differ from browsers. Selection, copy, a11y and
  RTL come free from `TextEdit` (the prior report verifies a dedicated accessible class). Rating:
  *feasible*, with high fidelity loss on marketing mail.

---------------------------------------------------------------------------------------------------

## 4. OS web views (comparison only)

- **Qt WebView** (prior report, V there): WKWebView on macOS, WebView2 or WebEngine on Windows,
  Linux requires WebEngine; cannot be overlapped by other QML items; far narrower settings than
  WebEngine; `QtWebView::initialize()` is required before the `QGuiApplication` (V there; a C++
  free function, so a hand-written declaration would be needed; I). No request interception from
  QML (prior report). Rating: *doubtful* (no resource control, Linux needs Chromium anyway).
- **wry** 0.58.2 (2026-11-26) (V) [S18, S35]: needs a window type implementing `HasWindowHandle`
  or a GTK container; child webviews "supported on macOS, Windows and Linux (X11 Only)"; Wayland
  wants `build_gtk` (V, README) [S35]. A Qt Quick window is neither a GTK container nor an X11-only
  target on Wayland sessions (I). Wry exposes custom protocols and navigation handlers (R), but not
  a general request filter (R, not verified); WKWebView and WebView2 have their own content filters
  that wry may not surface. The Servo backend of Tauri (Verso) is archived (V). Rating: *doubtful*
  on Linux Wayland; zero-C++ embedding into Qt Quick would still need `QWindow::fromWinId`
  and `WindowContainer` (see 6c).

---------------------------------------------------------------------------------------------------

## 5. What other mail clients do

| Client | Engine and controls | Status |
| --- | --- | --- |
| Flectar Mail | Blitz, CPU or wgpu; custom net provider; AGPL-3.0 | V [S30, S31] |
| KMail | Qt WebEngine, JS off, C++ URL interceptor | V prior report |
| Kube | QML `WebEngineView`; author prefers plain text | V prior report |
| Trojita | WebKit then WebEngine; custom URL filtering | V prior report |
| Geary | WebKitGTK; web-process extension inspects each request, blocks remote | V [S36] |
| K-9 / Thunderbird Android | `WebView`; notes "Disable webview cache and javascript" | V [S37] |
| Proton web | sanitised HTML inside an `iframe` with `sandbox` | V (snippet) [S38] |
| Proton iOS | `WKWebView`; HTML first passed through DOMPurify | V (snippet) [S38] |
| Delta Chat | webxdc apps in a "network-isolated webview"; HTML mail not read | part V [S39] |
| Thunderbird desktop | Gecko, remote content blocked, JS off | R |
| Mailspring | Electron (Chromium) | R |
| Mimestream, Fastmail apps | not found | unknown |
| aerc, meli, Himalaya | text conversion or external filters | R |

- Mail clients using Servo: none found. Using Blitz: Flectar Mail (the only one found; its README:
  "As far as we know, Flectar Mail is one of the first projects using Blitz for arbitrary,
  real-world email HTML"; it also lists the platforms Windows, macOS, Linux, Android, iOS) (V)
  [S30, S31]. A fork or mirror `btey/rustmail` carries the same text (V, search snippet).
- Proton's 2023 vulnerability write-up (Sonar) shows that sanitiser plus sandboxed iframe was
  itself a battleground (title V, body not read) [S38].
- The author of a Rust mail client wrote on Hacker News (2026) that they once "was trying to write
  my own HTML+CSS renderer for an email client" (V, snippet only) [S21b].

---------------------------------------------------------------------------------------------------

## 6. Integration with Qt Quick under the no-C++ rule

### 6a. CPU path: pixels into a Rust-defined `QQuickPaintedItem`

- **Painted-item example exists and is verified**: `examples/qml_features/rust/src/
  custom_parent_class.rs` in the CXX-Qt tree (cloned HEAD 2026-12-02, workspace version 0.10.0)
  declares `#[base = QQuickPaintedItem]`, `#[cxx_override] unsafe fn paint(self: Pin<&mut Self>,
  painter: *mut QPainter)`, `#[inherit] fn size()` and `#[inherit] fn update()`, and draws with
  `QPainter::fill_rect` (V) [S40].
- `cxx-qt-lib` `QPainter` binds many methods including `drawImage(&QRect, &QImage)`, `fillRect`,
  `setClipRect`, `save`/`restore`, `setOpacity`, `drawText` (V, `qpainter.rs`) [S41].
- `QImage` without copying: `unsafe QImage::from_raw_parts(data, w, h, format, cleanup_fn,
  cleanup_info)`, `from_raw_parts_mut`, and `from_raw_bytes(Vec<u8>, w, h, format)` (which boxes the
  `Vec` and frees it from the Qt cleanup callback "when the last copy is destroyed") (V,
  `qimage.rs` lines 503-570) [S42]. The caller must keep the pixel format and stride consistent
  (documented "unsafe"). Which `QImageFormat` variants are bound (premultiplied RGBA needed for
  `vello_cpu` output): enum exists (V, line 36), variants not listed (unknown). `From<image::
  RgbaImage>` is provided behind a feature (V, line 603).
- Cost model (V from Qt docs): "The render target in Qt 6 is always a QImage ... QPainter first
  renders into the image then the content is uploaded to the texture ... potentially slow if the
  item is large" [S43]. Hence per repaint: one engine render, one `drawImage` blit into the item's
  `QImage`, one GPU texture upload. `update()` takes no sub-rectangle in the CXX-Qt example (V; Qt
  has `update(QRect)`, R). `FramebufferObject` target is ignored except on OpenGL in 6.9+ (V) [S43].
- Large documents: one item the height of a long message is a single huge texture (limits per GPU,
  R). A viewport-sized item repainted on scroll, or fixed-height tile items (Flectar's design:
  about 512 device pixels, one tile overscan, V) are the two shapes; scroll smoothness is unmeasured
  here (unknown). Painting runs on the GUI thread, so the engine render must be done in a Rust
  worker and `paint()` should only blit a ready buffer (R).
- Engine side: Blitz renders to RGBA via `render_to_buffer` (V); Servo via `read_to_image` on a
  software or offscreen context (V). Servo's page compositor runs its own threads (V, 1.3).
- Rating: *feasible* as a mechanism; no end-to-end Rust-only demo with either engine found.

### 6b. GPU path: sharing a texture with the scene graph

- `QQuickRhiItem` (Since 6.7, QQuickRhiItem and its renderer still "technology preview" on the
  6.12.1
  pages, V): "Applications must subclass both `QQuickRhiItem` and `QQuickRhiItemRenderer`"; the pure
  virtuals `createRenderer()`, `initialize(QRhiCommandBuffer*)`, `render(...)`, `synchronize(...)`
  are C++ overrides on a non-QObject renderer class (V) [S45]. The `QRhi` family has "no source or
  binary compatibility guarantees" and needs `Qt::GuiPrivate` headers (V) [S45]. CXX-Qt can subclass
  QObject-derived classes only (prior report); the renderer is not one. *Not feasible without C++*
  (I from V).
- `QQuickFramebufferObject`: same shape and OpenGL-only (R). KDAB's Servo demo had to add
  `cpp/helpers.cpp` for it (V) [S14]. `QSGNode` bindings: CXX-Qt issue #604, open since 2023-07-11
  (V) [S46]. `QQuickPaintedItem::FramebufferObject` target is OpenGL-only (V).
- Engine side for later reference: Blitz has `anyrender_vello` on wgpu; Servo's compositor draws
  into an OpenGL context via surfman; Slint needed per-OS interop (IOSurface to Metal, Vulkan
  external memory, DirectX) (V) [S10]. None of that reaches Qt's RHI without a C++ node.

### 6c. A separate native child window with `WindowContainer`

- `WindowContainer` QML type: "Since: Qt 6.8" (not 6.6), `window: QWindow`; "The window will become
  a
  child of the item's window, with its position, size, z-order, etc. managed by the item";
  siblings and children do not overlap the embedded window; it "does not interoperate with
  QQuickWidget, QQuickWindow::setRenderTarget(), QQuickRenderControl" (V) [S44].
- Reachability from Rust: `cxx-qt-lib` has no binding for `QWindow`, `QQuickWindow`,
  `QMouseEvent`, `QWheelEvent` or `QKeyEvent` (V: zero source hits across `crates/`) [S40]. A
  `QWindow::fromWinId(WId)` is a static C++ function that could be declared in the project's own
  `extern "C++"` block with the header include (I: the cxx mechanism allows declaring external types
  and functions; this is a declaration, not a C++ file, but I did not compile it).
  `WindowContainer.window` is a QML property of type `QWindow`, assignable from a Rust-exposed
  `QWindow*` (I).
- Engine side: Servo can render into a native window from a raw window handle
  (`WindowRenderingContext::new(display_handle, window_handle, ...)`, V, `winit_minimal.rs`) [S1];
  Blitz's own shell uses winit (V). On Wayland, handle and sub-surface behaviour is unverified; the
  KDAB demo "supports Wayland only, not X11" (V) [S13].
- Consequences (V for the Qt statements, I otherwise): no QML item can overlap it (hover popups,
  toolbars, find bar must be separate child windows); focus and tab order are the window's; clipping
  in scrolling QML views is not possible (a native window is not clipped by a `Flickable`); the
  engine's accessibility tree is not part of Qt's. Qt WebView has the same overlap limitation
  (prior report V).
- Rating: *doubtful*.

### 6d. Input from a Rust-defined item

- Without `QMouseEvent` bindings (V above) a Rust item cannot override `mousePressEvent` and the
  like without hand declarations. The QML-only route: pointer handlers on top of the item
  (`TapHandler`, `DragHandler`, `HoverHandler` with `cursorShape`, `WheelHandler`, `PinchHandler`,
  `MouseArea`) and `Keys.onPressed`, forwarding coordinates and key codes into `#[qinvokable]`
  methods (R for the handler types; Qt Quick standard). Selection drag, double and triple click
  (`TapHandler.tapCount`), link hover cursor and wheel zoom are all expressible this way (I).
  Cursor shape returned by the engine (Servo: `notify_cursor_changed`; Blitz:
  `stylo_to_cursor_icon.rs`, V) must be mapped to a QML `cursorShape` property (I).
- Clipboard: not bound in `cxx-qt-lib` (V: only a doc comment mentions printers). Servo uses the
  `arboard` crate by default (V, `clipboard` feature) [S1]; the same crate would serve Blitz
  selections (R). IME and text input are not needed for read-only display (I).
- Scrolling inertia on macOS and touchpads is whatever `WheelHandler` or `Flickable` supplies (R).

### 6e. Accessibility of a custom-rendered item

- Qt Quick's generic items use `QAccessibleQuickItem`; only `TextEdit`, `TextInput`, `ListView` and
  `Flickable` have specialised accessible classes at 6.12.1; the `Accessible` attached type exposes
  name, role, description, actions, `selectableText` but no per-character caret and text-range
  interface for arbitrary items (V, prior report). `QAccessibleInterface` itself is C++.
- QML-only techniques (I): mirror the engine's tree as invisible QML items (`Repeater` over a
  Rust-provided model) with `Accessible.role` (`StaticText`, `Heading`, `Link`, `Table`), `name`,
  `description`, and a `pressAction` for links; or mirror paragraphs into read-only, invisible
  `TextEdit` items so that Qt's dedicated text accessibility applies. Cost and fidelity with long
  messages (thousands of nodes) are unknown.
- Bridging an engine's AccessKit tree: no existing Qt bridge found. AccessKit's platform adapters
  attach to a native window and push AT-SPI, UI Automation or NSAccessibility trees themselves
  (V, AccessKit README: Unix, Windows, macOS, Android, iOS adapters) [S26]; running one beside Qt's
  own adapter for the same window would conflict (I). Servo's API supports grafting a subtree into
  an
  embedder's AccessKit tree (V) but Qt is not an AccessKit host. Blitz's tree is incomplete (V,
  2.5).
  The adapters "don't yet support rich text or hypertext" (V) [S26].
- Rating: *doubtful* for full parity with a Chromium-backed view (which supplies a real tree).

### 6f. Printing and PDF

- Qt: `QPrinter` and `QPdfWriter` are not bound in `cxx-qt-lib` (V: only a comment in
  `qpainter.rs` mentions them); the Qt PrintSupport module is separate (R). A hand declaration is
  the
  only no-file way (I).
- Blitz: no `@page`, no fragmentation, no PDF backend among `anyrender` crates (V). A PDF would
  mean painting into a custom `PaintScene` implementation or rasterising pages (I).
- Servo: no print API (V). Qt WebEngine has `printToPdf` (R, QML `WebEngineView.printToPdf`).
- Text fallback: the printer-friendly route is rendering pages as images onto `QPainter` (I).

---------------------------------------------------------------------------------------------------

## 7. Security comparison

Per aspect, Blitz (in process) / Servo (in process) / Qt WebEngine with JS off / OS web view:

- **Script engine in the binary**: none (V) / SpiderMonkey, C++ (V) / V8, C++ (R) / the OS
  engine's own (R).
- **Way to forbid script**: not applicable / CSP header or `sandbox` (I), with a sandbox-bypass
  advisory on record (V) / `javascriptEnabled=false` (V prior) / platform setting (R).
- **Network by default**: only through the embedder's provider (V) / allowed unless intercepted
  (V) / allowed unless `autoLoadImages` is off or a C++ interceptor is set (V prior) / allowed (R).
- **Process isolation**: none, panics catchable with `catch_unwind` (V) / optional multiprocess,
  sandbox only on x86_64 Linux and macOS (V) / sandboxed renderer processes on all three OSs
  (V prior) / OS-managed (R).
- **Parsers and decoders**: html5ever, Stylo, Parley, Rust image decoders (V) / the same plus
  mozjs and FreeType (V) / Blink, Skia, FreeType, HarfBuzz in C++ (R) / C and C++ (R).
- **Advisories seen today**: none on the Blitz repository (V) / five high-severity ones dated
  2026-11-04 (V) / Chrome 153 fixes, one critical and 16 high, patched in Qt late (V prior) /
  not examined.
- **Update path**: crates.io beta releases, beta.6 on 2026-11-27 (V) / monthly releases and a
  6-monthly best-effort LTS (V) / Qt Extensions release every 3 months (V prior) / OS vendor.

- Attack surface that remains for a no-JS Rust engine: HTML and CSS parsers (html5ever, Stylo),
  layout recursion and allocation (denial of service, panics: V in 2.7), image decoders (`image`
  crate and its optional C decoders such as `dav1d-sys`, the lockfile names in 2.7), font parsing
  and shaping (`skrifa`/`harfrust` or FreeType/HarfBuzz), SVG (`usvg`), and the embedder's own
  fetcher. Memory safety shields from memory corruption in Rust parts; it does not shield from
  panics, stack exhaustion, or runaway CPU (I).
- Process isolation would be the embedder's job for Blitz (the `servo-gtk` pattern of re-executing
  the host binary is one example for Servo, V). Chromium isolates by design and the Qt advisory
  tells applications to "load only trusted web content in Qt WebEngine" (V prior).
- CVE history for Blitz and Stylo: no RustSec entries for crate names `blitz-dom`, `taffy`,
  `parley`, `vello`, `stylo`, `html5ever`, `skrifa`, `harfrust` (V: advisory-db returned 404 for
  those directories); `rustybuzz` is flagged unmaintained, RUSTSEC-2026-0206 (V) [S33]. The `image`
  crate has two old entries (RUSTSEC-2019-0014, -2020-0073, V). Absence of advisories is weak
  evidence for young crates (I).

---------------------------------------------------------------------------------------------------

## 8. Closing table

Key: Y = met, P = partly, N = not met, ? = unknown. Second letter = evidence strength: V =
verified today, R = recalled, I = inferred from verified facts. "Prior" = prior report.

### 8.1 Content and security needs

| Option | Tables, attrs | Media q. | Block, cid/data | No JS, no net | Links |
| --- | --- | --- | --- | --- | --- |
| Blitz CPU | P/V | P/V | Y/V | Y/V | Y/V |
| Servo CPU | Y/R | Y/R | Y/V | P/I | Y/V |
| Qt rich text | P/R | N/R | P/V | Y/I | Y/R |
| Qt WebEngine | Y/R | Y/R | P/V prior | P/V prior | P/V prior |
| Qt WebView | Y/R | Y/R | N/V prior | P/R | P/R |
| Text only | N/V | N/V | Y/I | Y/I | Y/I |

### 8.2 Interaction needs

| Option | Select, copy | Find | Zoom | Dark | Print, PDF | RTL, complex |
| --- | --- | --- | --- | --- | --- | --- |
| Blitz CPU | P/V | N/V | Y/V | P/V | N/V | P/V |
| Servo CPU | Y/V | N/V | Y/V | P/V | N/V | P/R |
| Qt rich text | Y/R | N/R | Y/R | P/R | P/I | Y/R |
| Qt WebEngine | Y/R | Y/R | Y/R | P/R | Y/R | Y/R |
| Qt WebView | Y/R | ?/R | ?/R | ?/R | ?/R | Y/R |
| Text only | Y/I | P/I | Y/I | Y/I | P/I | Y/I |

### 8.3 Platform and integration needs

| Option | High-DPI | Scroll | A11y | No C++ in Qt | 6 platforms | Crash |
| --- | --- | --- | --- | --- | --- | --- |
| Blitz CPU | Y/V | ?/I | P/V | P/I | P/V | P/V |
| Servo CPU | Y/V | ?/I | P/V | P/I | P/V | P/V |
| Qt rich text | Y/R | P/R | Y/V prior | Y/V | Y/R | P/R |
| Qt WebEngine | Y/R | Y/R | Y/R | Y/V prior | P/V prior | Y/V prior |
| Qt WebView | Y/R | Y/R | ?/R | P/V prior | N/V prior | Y/R |
| Text only | Y/R | Y/R | Y/V prior | Y/V | Y/R | Y/R |

Cell notes:

- Blitz "6 platforms": Flectar ships Windows, macOS, Linux (and mobile); arm64 builds not confirmed
  (V for platform list; arm64 unknown). Blitz "crash containment": panics are catchable
  (V) but there is no process boundary (V).
- Servo "6 platforms": no Windows ARM64 release asset and no sandbox on aarch64 or Windows (V).
- "Zero-C++" for engines: the CPU route is verified up to `QPainter` and `QImage`; input needs QML
  handlers; accessibility is an overlay (I). No end-to-end example exists (V: none found).
- Qt rich text "Zero-C++": `Text` and `TextEdit` are plain QML; the remote-image rewrite is on the
  Rust side (V from 3.3).
- "Smooth scroll": nothing measured; Flectar's tiling is evidence of a working approach (V) but no
  frame-time numbers were read.

### 8.4 Maturity, risk, size, build cost

- **Blitz**: beta (0.3.0-beta.6), one production-like user. Risk: fidelity gaps, accessibility,
  quirks mode, patch carrying. Mostly pure Rust; binary size and build time not measured.
- **Servo**: pre-1.0 (0.8.0), monthly breaking changes. Risk: scripting always present, no
  sandbox on arm64 and Windows, no find or print. Needs clang 19 and a SpiderMonkey build;
  servoshell release assets are 46 to 112 MiB (V).
- **Qt rich text**: stable. Risk: fidelity loss on modern mail. No build cost beyond Qt.
- **Qt WebEngine**: stable, lags Chromium (V prior). Risk: interceptor and scheme handler need C++
  (V prior). Hundreds of megabytes (R).
- **Qt WebView**: stable. Risk: no Linux engine of its own, cannot be overlapped by QML items.
- **Text only**: stable. Risk: information loss. Trivial build cost.

---------------------------------------------------------------------------------------------------

## Items not verified

- Build time and release binary size of an embedder-only Servo or Blitz build (neither measured).
- Whether Servo's interceptor sees `data:`, `blob:` and `cid:` loads in practice (code read only).
- Whether Servo enforces CSP `script-src 'none'` and `sandbox` CSP on an intercepted document.
- Frame-time cost of repainting large `QQuickPaintedItem` tiles while scrolling; Blitz and Servo
  render speed on 1 MB newsletters.
- Which `QImageFormat` values `cxx-qt-lib` exposes, and the byte order `vello_cpu` produces.
- Whether `data:` URLs inside Qt `Text` avoid the network layer.
- Upstream status of Flectar's Blitz patches; Blitz funding; Windows ARM64 and Linux arm64 builds
  of Blitz.
- Thunderbird desktop, Mailspring, Mimestream, Fastmail, Delta Chat HTML-mail internals, aerc,
  meli, Himalaya: recalled or not found.
- Licence compatibility of MPL-2.0 and MIT or Apache-2.0 code with GPL-3.0-only, and of AGPL-3.0
  Flectar patches if reused (no legal review).
- Servo WPT pass rates and fuzzing coverage; Servo fuzzing outside `.github` and `docs`.

---------------------------------------------------------------------------------------------------

## Sources

Local clones (read only, under `/private/tmp/claude-501/s/713062087652/scratchpad/dl-html/`):
- S1 `servo/src` (HEAD 2026-12-07). S1b `blitz/src` (HEAD 2026-12-04).
- S30 `flectar/src` (HEAD 2026-12-07): `README.md`, `docs/features.md` line 1400,
  `docs/performance.md`,
  `src/remote.rs`, `src/renderer.rs`, `Cargo.toml`.
- S31 `flectar/src/patches/blitz/README.md`.
- S13 `kdab-servo/src` (HEAD 2024-04-26). S40 `cxx-qt/src` (HEAD 2026-12-02, 0.10.0).
- S29 `ammonia/src` (README, CHANGELOG, `src/lib.rs`).

Web and API sources (all fetched 2026-12-07):
- S2 https://crates.io/crates/servo and crates.io API for all crate versions in sections 2 and 3
  (S18).
- S3 https://github.com/servo/servo/releases/tag/v0.8.0 (assets via `gh release view`).
- S4 https://servo.org/blog/2026/04/13/servo-0.1.0-release/
- S5 https://servo.org/blog/2026/11/25/october-in-servo/
- S6 https://book.servo.org/embedding/lts-release.html
- S7 https://servo.org/blog/ (index), https://servo.org/sponsorship/ (not read)
- S8 https://doc.servo.org/servo/ (search snippet).
- S9, S10 https://slint.dev/blog/using-servo-with-slint and
  https://github.com/slint-ui/slint/blob/507b650e/examples/servo/src/webview/mod.rs (snippet).
- S11 https://github.com/servo/servo/issues (#49921, #49296, #20567).
- S12 https://github.com/nacho/servo-gtk/ (snippet).
- S14 https://www.kdab.com/embedding-servo-in-qt/ and
  https://github.com/KDABLabs/cxx-qt-servo-webview
- S15 https://v2.tauri.app/blog/tauri-verso-integration/ (snippet).
- S16 https://github.com/versotile-org/verso (README: archived).
- S17 GitHub security advisories API for `servo/servo` and `DioxusLabs/blitz`.
- S19 https://github.com/DioxusLabs/blitz (README, `docs/licensing.md`, `Cargo.toml`).
- S20 https://github.com/DioxusLabs/blitz/issues/119 and the GitHub API (commits, contributors,
  releases).
- S21 https://blitz.is/about ; S21b https://news.ycombinator.com/item?id=50769304 (snippet).
- S22 https://github.com/DioxusLabs/anyrender (crates directory listing).
- S23 https://blitz.is/status/css ; S24 https://blitz.is/status/wpt
- S25 Blitz issues #1812, #1499, #1498, #262, #1814, #1813, #1431, #1828, #1488, #1077, #363, #293.
- S26 https://github.com/AccessKit/accesskit (README).
- S27 https://github.com/litehtml/litehtml ; S28 https://github.com/LadybirdBrowser/ladybird
- S32 `flectar/src/docs/performance.md` (vendor measurements).
- S33 https://github.com/rustsec/advisory-db (`crates/ammonia`, `crates/rustybuzz`, `crates/image`).
- S34 https://raw.githubusercontent.com/qt/qtdeclarative/dev/src/quick/items/qquicktext.cpp
- S35 https://github.com/tauri-apps/wry (README).
- S36 https://github.com/GNOME/geary/blob/mainline/src/client/web-process/web-process-extension.vala
  (search snippet).
- S37 https://github.com/thunderbird/thunderbird-android/wiki/ReleaseNotes and PR #11714 (snippets).
- S38 https://www.sonarsource.com/blog/code-vulnerabilities-leak-emails-in-proton-mail/ and
  https://proton.me/blog/ios-security-model (snippets).
- S39 https://delta.chat/en/2023-05-22-webxdc-security (snippet).
- S41, S42 CXX-Qt `crates/cxx-qt-lib/src/gui/qpainter.rs` and `qimage.rs` (S40 clone).
- S43 https://doc.qt.io/qt-6/qquickpainteditem.html
- S44 https://doc.qt.io/qt-6/qml-qtquick-windowcontainer.html
- S45 https://doc.qt.io/qt-6/qquickrhiitem.html and `qquickrhiitemrenderer.html`
- S46 https://github.com/KDAB/cxx-qt/issues/604
- Prior reports: `/Users/admin/projects/jmap-world/zganda/docs/superpowers/research/pivot/
  cxx-qt-qml.md` and `qtquick-invariants.md`.
