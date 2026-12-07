# Platforms

What differs by platform, and how each difference is met. Stage 0 begins the list (rule 24).
The gate covers macOS 26 on arm64 and Ubuntu 26.04 on arm64; the last column is on paper.

| What differs | macOS | Linux | Linux on x64 and Windows, on paper |
| --- | --- | --- | --- |
| Where Qt comes from | Homebrew on the host; Qt's binaries in CI | Qt's binaries | Qt's binaries, by the same installer |
| The compiler | Homebrew's clang | GCC | GCC on x64; MSVC on Windows, as Qt's Windows binaries expect (to be confirmed at stage 62) |
| How the program finds the KDE libraries in development | Install names into the prefix | Run paths into the prefix | Run paths on x64; on Windows, the prefix's `bin` directory on the search path, since Windows has no run path |
| What the KDE libraries need from the system | Nothing beyond Qt (seen) | The development packages the first Linux build finds, for Wayland only (owed) | The same list on x64; on Windows, what the source build finds |
| Where the helper is found | Beside the program | Beside the program | Beside the program, with the `.exe` suffix on Windows |
| What the scripts need | Bun | Bun | Bun, which publishes builds for both (read) |

## The Linux machine

Linux development runs in the OrbStack machine `zganda-linux` (Ubuntu 26.04, arm64, no
emulation). The repository is reached through OrbStack's mount of the Mac's home. Qt is installed
by aqtinstall into `~/Qt` inside the machine, and the system packages are listed in
`kde/linux-packages.txt`.
