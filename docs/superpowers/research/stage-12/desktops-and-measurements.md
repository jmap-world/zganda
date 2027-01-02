# The two Linux desktops, cold start and memory, and the second window

All web pages were read on 2027-01-02. "Read" means taken from source or documentation and not run.
Nothing below was built or run, except version and listing commands on the host.

## A. The two Linux desktops

### The host and OrbStack

- Host: Apple M5 Max, 128 GB, macOS 26.7.3, 270 GB free (`sw_vers`, `sysctl`, `df`).
- OrbStack installed: **2.3.0**. Latest: 2.3.2 of 2026-12-26; 2.3.1 fixed a crash in 2.3.0 under
  heavy load (<https://docs.orbstack.dev/release-notes>).
- **2.3.0 (2026-12-24) added a display:** Linux GUI apps appear as Mac windows (Wayland and X11,
  Retina, shared clipboard, Vulkan and OpenGL in machines), from OrbStack's own compositor
  (release notes; issue <https://github.com/orbstack/orbstack/issues/2860>). The machines page
  still says graphical apps are not supported (<https://docs.orbstack.dev/machines/>); it is out of
  date. The umbrella's row "its machines have no display of their own" (§10, of 2.2.5) is too.
- It is not a display for a session: no seat, no login manager, no desktop of its own. One user
  reports running GNOME Shell `--devkit` full screen in it
  (<https://github.com/orbstack/orbstack/issues/2854>), so a **nested** desktop in one Mac window
  is possible. Nested Plasma (`startplasma-wayland`, or `kwin_wayland ... plasmashell`, inside an
  OrbStack Fedora machine): not confirmed by anything I found.
- Remote desktop into a machine (xrdp, VNC) is the older route (machines page). One user reports a
  VNC desktop that shows black on 2.3.2 and works on 2.2.5
  (<https://github.com/orbstack/orbstack/issues/2872>, open, not diagnosed).
- GNOME Remote Desktop has a "headless" single-user mode and a GDM remote-login mode, over RDP or
  VNC (its README, <https://gitlab.gnome.org/GNOME/gnome-remote-desktop>). Neither was tried in an
  OrbStack machine, which has no GPU seat for mutter to own.
- KDE's `krdp` mirrors a running session; a thread on KDE's forum reports no supported headless
  Plasma login yet, with an "unattended mode" announced for Plasma 6.8
  (<https://discuss.kde.org/t/inquiry-regarding-true-headless-multi-monitor-rdp-remote-sessions-on-plasma-wayland/45327>).
- Licence: free for personal use; paid for commercial, professional or over USD 10,000 a year
  (<https://docs.orbstack.dev/licensing>). Already in use here.

### Virtual machine tools on Apple Silicon

**The deciding fact:** Apple's Virtualization framework gives a Linux guest no 3D. KWin falls back
to llvmpipe and composites on the CPU; a UTM collaborator measured 340 to 830 % CPU with a
redrawing window on Fedora 45 KDE (<https://github.com/utmapp/UTM/issues/8287>). So UTM's Apple
backend, Tart, Lima's `vz` and Apple's `container` are out for looking at a desktop. A GPU needs
QEMU's `virtio-gpu-gl` (UTM), VMware Fusion or Parallels.

| Tool | Licence, price | Adoption (stars; Homebrew installs, 365 days) | Latest | Command line | 3D for Linux guests |
| --- | --- | --- | --- | --- | --- |
| UTM (QEMU backend) | Apache-2.0, free | 37.7k; 95,922; 1.2 M downloads of v5.0.9 | 5.0.9, 2026-11-18; **already installed** | `utmctl`, AppleScript | VirGL (OpenGL), Venus (Vulkan) |
| VMware Fusion Pro | Proprietary, free for all use; download needs a Broadcom account | No cask found | 26H2, 2026-12-17; adds Fedora 45 | `vmrun` (not re-checked) | Has "Accelerate 3D Graphics"; Linux on arm64 under Wayland not confirmed |
| Parallels Desktop | Proprietary; USD 54.99 a year (Standard), 65.99 (Pro) on offer | n/a; 6,897 | 27.1.0 | `prlctl`, Pro only | Product page lists 3D; Linux under Wayland not confirmed |
| Tart | FSL-1.1-ALv2 (source-available) | 8.6k; n/a (own tap) | 2.43.0, 2026-12-10 | Yes, the whole tool | None (Apple framework) |
| Lima (`vz`, display) | Apache-2.0 | 22.8k; 267,881 | 2.3.2, 2026-12-24 | Yes | None; its VNC display is "experimental" |
| Apple `container` | Apache-2.0 | 52.9k; not read | 1.8.0, 2026-12-15 | Yes | None, and no display |

Sources: GitHub API for stars and releases; `formulae.brew.sh` for installs; UTM's Linux guest page
<https://docs.getutm.app/guest-support/linux/>; VMware
<https://techdocs.broadcom.com/us/en/vmware-cis/desktop-hypervisors/fusion-pro/26H2/release-notes/vmware-fusion-26h2-release-notes.html>;
Parallels <https://www.parallels.com/products/desktop/buy/>;
<https://lima-vm.io/docs/releases/experimental/>; <https://github.com/openai/tart>.

- **Guest from an image:** UTM boots an installer ISO through its wizard or scripting; Fedora also
  ships a ready aarch64 disk (`raw.xz`). Tart and Lima clone or download images by command.
- **Shared folders:** UTM's QEMU backend has VirtFS (9p; host user ids need `bindfs` or `chown`)
  or SPICE WebDAV; its Apple backend, Tart and Lima have virtiofs (UTM guest page). The build
  wants a clone on the guest's own disk anyway, as in `zganda-linux`.
- **Known problems, UTM 5.0.9** (all open or recent):
  - KWin updates about once a second with dynamic resolution on: `spice-vdagent` makes 0.06 Hz
    modes (seen on X11; Wayland not reported). Turn dynamic resolution off
    (<https://github.com/utmapp/UTM/issues/8197>).
  - The Linux desktop cannot render in Vulkan; keep VirGL for it (guest page, v5.0.9 notes).
  - A Plasma black screen was fixed in 5.0.2 (<https://github.com/utmapp/UTM/issues/7626>).
  - GNOME on VirGL under UTM 5.x: no report found either way. Not confirmed to work.
- A command of mine (`utmctl list`) hung and had to be stopped; it appears to have started
  UTM.app (process start 18:05, during the command). I left the app running.

### arm64 guest images and the Flatpak SDK

- **Fedora KDE Plasma Desktop 45** (2026-11-03): aarch64 live ISO (3.3 GiB) and raw disk
  (<https://fedoraproject.org/kde/download/>; the page still labels the files "BETA"). Plasma 6.8,
  Wayland only, Plasma Login Manager
  (<https://fedoraproject.org/wiki/Changes/PlasmaLoginManager>).
- **Debian 13.8 "trixie"** (2026-11-21) with GNOME 48, Wayland by default
  (<https://www.debian.org/distrib/>; release notes). No official arm64 live image: install from
  the arm64 netinst ISO and pick GNOME (<https://www.debian.org/CD/live/> lists amd64 only).
- `org.kde.Sdk//6.12` for aarch64 is pinned in `platform.toml` (`[flatpak.commit] aarch64`), and
  the gate already runs in it on arm64 (`docs/PLATFORMS.md`, "Linux: KDE's Flatpak SDK"). So the
  guest builds as the others do: Flatpak and mise from the system, then `mise install`,
  `just setup`, `just platform`, `just in-platform build-release`. Not tried in Debian 13 or
  Fedora 45 here.

### The amd64 desktop (Bluefin, GNOME on Wayland)

- **GNOME needs nothing.** It is a full GNOME Wayland session on a real GPU, already set up.
  It is not Debian, and Bluefin ships its own extensions and defaults.
- **Nested Plasma** (`kwin_wayland` with `plasmashell` in a window, for example from a Fedora
  distrobox): KDE documents nested KWin (<https://community.kde.org/KWin/Wayland>). It is not a
  full session: no login, portals and settings daemons still the GNOME host's unless a separate
  D-Bus session is set up, and what the Flatpak sandbox then talks to is not confirmed.
- **Rebase to Aurora and back:** Universal Blue does not support rebasing between desktops, and
  says GNOME and KDE configuration in one home directory conflict; some users report doing it
  without trouble
  (<https://universal-blue.discourse.group/t/switch-from-bluefin-to-aurora/11117>,
  <https://universal-blue.discourse.group/t/rebase-bluefin-linux-to-kde/6468>). Risk to the
  developer's daily machine; not advised.
- **A Fedora KDE x86-64 virtual machine** (GNOME Boxes or virt-manager; Bluefin's developer image
  has virt-manager, <https://docs.projectbluefin.io/bluefin-dx/>; whether this machine runs that
  image I do not know). VirGL works, with one trap: since libvirt 12.5 the XML records
  `virtio-vga`, and 3D needs it changed by hand to `virtio-vga-gl`
  (<https://discussion.fedoraproject.org/t/virgl-and-fedora-45-fyi/210807>).
- **Live USB of Fedora KDE 45:** a full Plasma session on the real GPU with nothing installed on
  the disk; the SDK and the build must be set up each boot, or a persistent overlay used. My
  suggestion from general knowledge; not checked against this machine.

### What a "full session" must provide for this stage

- **Global menu: our menu bar will not appear in it.** Qt 6.12's Controls `MenuBar` is native on
  macOS only: `useNativeMenuBar()` returns false elsewhere
  (`qtdeclarative/src/quicktemplates/qquickmenubar.cpp:535-544`, read). On Plasma the menu is
  drawn in the window and the global menu stays empty. `Qt.labs.platform`'s menu bar (Addons has
  `statefulapp/labs/NativeMenuBar.qml`) goes through the platform theme, whose KDE version makes a
  platform menu bar (`qtbase/src/gui/platform/unix/qkdetheme.cpp:830`, read). This is a design
  question for the stage, whatever machine shows it.
- **Colour scheme:** `--filesystem=home` lets the sandbox read `~/.config/kdeglobals`
  (`tools/sdk-pins.ts`, `flatpakRunArgs`). Whether a change of scheme reaches a running window
  needs a session to show.
- **File dialogs:** Flatpak reaches the portals without extra permission; the portal backend is
  the session's (KDE's or GNOME's). `flatpakRunArgs` grants no session bus. Not run.
- **Fonts and scale:** the session's own; a VM window scaled by the host shows neither faithfully.
  Judge scale and text sharpness on the Mac and the amd64 desktop.
- **Orca:** needs the session's AT-SPI bus and sound. It was used on the amd64 desktop at stage 6
  (`docs/superpowers/research/stage-06/accessibility-evidence.md`). Under UTM: sound exists, Orca
  in the SDK sandbox under a guest not tried. Under a nested desktop in OrbStack: not confirmed.

### What each choice costs, and leaves unproven

Set-up times are my estimates for a person, not measurements.

| Choice | Set-up | Leaves unproven |
| --- | --- | --- |
| GNOME: the amd64 desktop | None | Debian; arm64; a stock GNOME |
| GNOME: Debian 13 arm64 in UTM | 1 to 2 hours: install, SDK download (about 1 GB), first build | Real GPU and scale; VirGL with GNOME unconfirmed |
| KDE: Fedora KDE 45 arm64 in UTM | 1 to 2 hours, the same | Real GPU and scale; frame timing; Orca in a guest |
| KDE: Fedora KDE VM on the amd64 desktop | 1 to 2 hours, plus the `virtio-vga-gl` edit | Real GPU (VirGL); arm64 |
| KDE: live USB on the amd64 desktop | 30 to 60 minutes, again at every use | Persistence of settings; an installed system |
| KDE or GNOME nested (OrbStack or on Bluefin) | 30 minutes to try; may fail | Login, session services, portals, global menu, real compositor behaviour |
| Aurora rebase | About an hour each way | Nothing about KDE; risks the daily machine |

## B. Cold start and memory

### How they were measured before (stage 0, 2026-12-08)

Records: rows "Task 10" and "Task 11" of the verification log in `docs/ANALYZER-CONFIG.md` (about
lines 1234 to 1261). The method was a throwaway launcher, not committed; no recipe exists, and
`benchmarks/` holds no cold-start record.

| | macOS host | `zganda-linux` |
| --- | --- | --- |
| Program | release `zganda`, one Quit menu, no core | the same |
| Platform | cocoa, Metal, shared Homebrew Qt and own-built KDE | `offscreen`, software renderer |
| First frame, median of 5 | 258 ms; 268.5 ms on the later release profile | 79.5 ms |
| Resident memory 2 s and 5 s after | 134.8 MiB (`footprint`: 51 MB, peak 358 MB) | 78.2 MiB |

- Method: `QT_LOGGING_RULES=qt.scenegraph.time.renderloop=true` with
  `QT_MESSAGE_PATTERN=%{time boot}`; the first "Frame rendered" stamp minus the launcher's
  monotonic reading before the spawn.
- **All warm.** The log says so: no `purge` without `sudo`, and dropping the guest's caches still
  left the Mac's. A true cold start has never been measured. The pivot spike saw 538 ms with an
  empty QML disk cache against 290 ms warm (`docs/superpowers/research/pivot/spike-kde.md`, e).
- `ARCHITECTURE.md` §17 still says "To be measured, because nobody has: cold start with the KDE
  stack loaded". The stage 0 figures exist, so the sentence is right only for a cold one, and for
  today's program.
- What `measure-lists` records as memory is another thing: the resident size of the test program
  `zganda-test-qml` (`ps -o rss=`, `crates/shell/src/testing/measure.rs:560`), growing across
  scenarios. Its first "memory, 0 rows" window: 165 to 196 MiB after on the Mac, 247 to 321 MiB on
  amd64 (`benchmarks/2027-01-0*-lists-*.json`).
- `crates/bench` has no start-up benchmark; its instruction counts are parsing, models, store and
  views.

### What a repeat takes

- **Build:** `mise exec -- just platform release`, then `mise exec -- just build-release`: on macOS
  this links the release variant (static, LTO, `apple-m1`). On amd64:
  `mise exec -- just in-platform build-release`.
- **Which window is timed must be said.** The program now has two: `StartWindow` shows while the
  phase is not `Ready` (`crates/shell/qml/Main.qml`). "First frame" may be the start window's. The
  figure a user feels is the first frame of a `ClientWindow` with rows. It needs either a second
  stamp or a log line the stage's new logging can give.
- **Data:** `StartupPaths` takes the directory from `dirs`, so a run sets `HOME` (macOS) or
  `XDG_DATA_HOME` (Linux) to a scratch directory. Empty, it measures "No account". With mail:
  `mise exec -- just fixture-db 1000000 '<scratch>/Library/Application Support/zganda'` (the parent
  must exist; `fixture-db` makes the directory), or the same under `$XDG_DATA_HOME/zganda`. That
  the program reaches `Ready` from such a store is read from how the tests use it, not run.
- **Runs:** as before, 5 warm runs, median; memory 2 s and 5 s after the frame with `ps -o rss`,
  and `footprint -p` once on the Mac. Plus, for "cold": the first run after a reboot (or after
  `sudo purge`, which only the developer can do), and one run with the program's QML cache
  directory emptied.
- **Machines:** wall time and memory on the host (quiet, on mains; `docs/TESTING.md`, Benchmark
  records) and, since only it has a real Linux desktop, the amd64 desktop for Linux. Instruction
  counts on `zganda-linux` would need the whole program under Valgrind, offscreen and inside the
  SDK; no such benchmark exists, whether the SDK's sandbox runs Valgrind on the program I did not
  check, and a count would not include the GPU or the disk. I would not add one.
- **With the static variants** the figures are not comparable with stage 0's: Qt and KDE are now in
  the binary (dyld loads only system libraries, `docs/PLATFORMS.md`), so resident memory no longer
  counts shared Qt dylibs; Kirigami's QML has compiled units in the release variant
  (`libKirigamiControls.a` holds `QmlCacheGeneratedCode` symbols; seen with `nm`), where stage 0
  recorded it as not compiled ahead of time.

## C. The second window

### What the records say

- Longest turn while a second window opens, amd64, 2027-01-02: 63.4 to 121.8 ms over scale 1, 1.5
  and 2 (scenarios "memory, 100000/1000000 rows" and "… delegate: opening" in
  `benchmarks/2027-01-02-7fb397c-linux-x86_64-lists-scale-*.json`). The host, 2027-01-01: 37.9 to
  64.3 ms. The first window: 81 to 97 ms on amd64, 93 to 108 ms on the host.
- The whole opening (`worst_frame_ms`, the first frame time) is 118 to 312 ms on amd64.
- The 122 ms outlier is one scenario at one scale (100,000 rows, 1.5); the same at scale 1 was 82.
- The test is `measureWindow` in `crates/shell/tests/measure/tst_measure.qml:272-292`: a second
  window of a running program, asked through the core. The probe is armed before. A later window
  past 150 ms fails `tst_million.qml`'s `test_opening`; in `measure-lists` it is only marked.
- **Which turn is long, and what is in it, the records do not say.** They keep one number, the
  longest turn. `stall.rs` (the doc of `OPENING_LIMIT`) and `ARCHITECTURE.md` §17 say Qt makes "a
  window, its style and its first frame" in turns nobody can split, "inside the creation or layout
  of one item"; no breakdown by item is recorded anywhere, so this is a stated cause and not a
  measured one for the second window (fonts and style are the first window's cost).
- The three delegates (styled, plain background, bare) open in about the same time, so the row's
  style is not it.

### How creation is spread today

- `Main.qml`: `Instantiator { asynchronous: true; delegate: ClientWindow {} }`.
- `ClientWindow.qml`: the two panes in one `Loader { asynchronous: true }`; menu bar, page row,
  page and header are outside it, made as part of the window's own incubation.
- `ClientWindow` sets `visible: true`, so the platform window, its scene graph and its first
  polish and render follow creation; those are not QML objects and are not incubated.

### What Qt offers (`references/ref-docs/qt/qtdeclarative/src/`, read)

| Means | What it does | Source | For the second window |
| --- | --- | --- | --- |
| Asynchronous `Loader` | Creates across frames | `quick/items/qquickloader.cpp:839-858` | In use; more parts can go behind more Loaders |
| `Instantiator.asynchronous` | The same for windows | `qmlmodels/qqmlinstantiator.cpp:236-246` | In use |
| `Component.incubateObject` | Same machinery from script | `qml/qml/qqmlcomponent.cpp:2029` | Nothing beyond the two above |
| `AsynchronousIfNested` | Nested views join the outer incubation | `qml/qml/qqmlincubator.cpp:544-570` | Already what views do |
| Incubation controller | The window's spends a third of a frame at a time, more when not animating; objects are never split | `quick/items/qquickwindow.cpp:79-140`; `qqmlincubator.cpp:163-210` | A turn is as long as the slowest single step |
| Lazy creation (`Loader` with `active` false until needed) | Does not create what is not shown | `qquickloader.cpp` | The one that removes work |
| Hidden spare window | Create the next window ahead with `visible: false` | `Window.visible`, `qquickwindow.cpp:3764` | Moves item creation earlier; surface, first polish and first frame are still paid on show (my reading, not measured). Costs memory and complicates the model of windows |
| `persistentSceneGraph`, `persistentGraphics` | Keep resources of a window that is hidden | `qquickwindow.cpp:1340-1420` | Default true already; no help for a new window |
| `Qt.labs.platform` or native menus | Menus outside the scene | `qquickmenubar.cpp:535` | Controls `MenuBar` is native on macOS only |

Qt's controller is set on the engine by the first window
(`quick/items/qquickwindowmodule.cpp:89`), so the second window incubates at that window's pace.

### What the stage adds to each window

No record says that a menu bar, toolbar, reading pane or details panel is costly in Kirigami: I
found no measurement and no warning in Kirigami's or Addons' source or documentation. What source
shows:

- `Kirigami.ActionToolBar` already creates its delegates with asynchronous incubators
  (`kirigami/src/layouts/toolbarlayoutdelegate.cpp:14-15`).
- A `MenuBar` with its `Menu`s and items declared inline is created with the window. On macOS each
  is also a native menu item (`qquickmenubar.cpp:47-56`). "The menu bar holds every action"
  (`INTERFACE-PRINCIPLES.md`, P-12) makes it the largest new set of objects that is neither in a
  Loader nor visible.
- Kirigami Addons' own window loads its command bar in a `Loader` only when asked
  (`kirigami-addons/src/actions/StatefulWindow.qml:94, 135-140`): a precedent for the palette,
  dialogs and the details panel.
- The reading pane's `TextArea` and header are new text: the first window of a process pays font
  fallback for each script (§17); later ones should not (read, not measured).

### A gap found on the way

The variant `platform.toml` pins (unpacked copy matches, `zganda-platform.ref`) holds neither
`kirigami-app-components` nor KItemModels: no library or QML module of either under
`build/platform/`. `docs/DEPENDENCIES.md` (lines 579-580) says the variants carry them.
`zganda-platform`'s `origin/main` added both on 2027-01-02 (commits `da93c06`, `b9e9b76`), so the
stage must move the pin first, and should measure after moving it.

## Not confirmed

- A nested Plasma in OrbStack 2.3; whether the Flatpak program shows a window there.
- GNOME on UTM 5.0.9's VirGL; KWin on Wayland with dynamic resolution on.
- VMware Fusion's and Parallels' Wayland behaviour with Linux arm64 guests.
- Which Bluefin image the amd64 desktop runs.
- What fills the longest turn of a second window.

## What this means for the stage

1. **Which desktops.** The umbrella asks for Fedora KDE and Debian GNOME, arm64, on the host. I
   would ask the developer to take: GNOME on the amd64 desktop (free, real hardware, Orca already
   heard there), and KDE in **Fedora KDE 45 aarch64 under UTM's QEMU backend** with VirGL and
   dynamic resolution off (UTM is installed and free; no risk to the daily machine). The stage's
   SPEC must say so (rule 16), and the Debian machine is then a departure the developer grants, or
   is built as well for one to two hours more. Fallback if the guest misbehaves: a Fedora KDE VM
   on the amd64 desktop. No purchase of Fusion or Parallels before UTM has failed.
2. **OrbStack.** §10 and §11 of the umbrella should record that 2.3 shows windows but gives no
   session. A half-hour spike of nested Plasma is worth it only if UTM fails; I would not build the
   evidence on a nested desktop. Update to 2.3.2 in any case, outside a run.
3. **Global menu.** Decide now: accept an in-window menu bar on Plasma and record it (my pick: it
   is Qt's own behaviour for the component the design names, and nothing new to carry), or adopt
   the platform-menu component. The second is a design and register question, not a detail.
4. **Cold start.** Measure the release program on the host and the amd64 desktop, warm and "first
   run", with a million-message store, both to the start window and to a window with rows; memory
   at 2 s and 5 s. No instruction count. Add a small recipe or a logged timestamp so that the next
   stage can repeat it; a throwaway script is why there is nothing to rerun now. Correct the
   sentence in `ARCHITECTURE.md` §17 with the result.
5. **Second window.** Look before changing: one profile on the amd64 desktop (the render-loop log
   for polish, sync and render times per frame, and `perf` for the long turn), after the new
   window contents exist. Then, in this order: build the palette, dialogs, details panel and
   reading pane's heavy parts only on demand; split the remaining panes into separate asynchronous
   Loaders; leave a spare window alone. Keep the 150 ms limit: 122 ms leaves little room, and the
   stage adds objects to every window.
6. **Pin first.** Move to the platform variants with KItemModels and the app components before any
   figure is taken, so that it is taken once.
