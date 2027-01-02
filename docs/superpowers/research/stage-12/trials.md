# Trials of the application shell

What was built to settle a question of the design: on which machine, by which command, and what it
showed.

## The action library on Linux

KDE's Flatpak SDK does not carry `kirigami-app-components`, so `just platform` builds it inside the
SDK, as a shared library, into `build/platform/app-components/`, from the archive `platform.toml`
pins at commit `f5fc86e`. The archive GitHub serves for that commit and the one invent.kde.org
serves are the same bytes (SHA-256 `ce85df55…`), which is also the platform variants' pin.

Command, on each machine: `just platform`, then `just in-platform ci`; and for the imports alone,
`just in-platform build` and `target/debug/zganda-test-qml -input
crates/shell/tests/qml/tst_platform.qml`, inside the SDK, offscreen.

| Machine | Result |
| --- | --- |
| `zganda-linux` (OrbStack on Mac17,7, Ubuntu 26.04, arm64), SDK 6.12 | Before the build step, the test fails: `org.kde.kirigami.actioncollection` and `org.kde.kirigami.settings` are not installed, while `org.kde.kitemmodels` and `Qt.labs.platform` import from the SDK. With it, the library builds with no patch and installs three QML modules (`actioncollection`, `settings`, `settings.private`); `libKirigamiActionCollection.so` and both plugins carry a `RUNPATH` to the prefix's `lib`, so no `LD_LIBRARY_PATH` is needed; `test_the_libraries_import` passes. Every recipe of `ci` passes but `workflows`, which was not run: the machine has no GitHub token |
