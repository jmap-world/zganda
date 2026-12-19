---
paths:
  - "crates/{shell,shim,test-abort}/**/*.rs"
  - "crates/shim/cpp/**"
  - "build-support/**"
---

# CXX-Qt bridges and the shim

- Check bridge macros, cxx-qt-lib types and cxx-qt-build with the skill `searching-cxx-qt-docs`,
  and Qt's own C++ and CMake files with `searching-qt-docs`.
- `docs/REGISTER.md` lists the shim's files and why each exists; `docs/PLATFORMS.md` what
  differs by platform.
- `just expand <crate> <module>` prints the Rust a bridge generated; the skill says where its C++
  is.
