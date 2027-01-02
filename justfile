# SPDX-License-Identifier: MPL-2.0
# SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

set shell := ["mise", "exec", "--", "bash", "-euo", "pipefail", "-c"]

# The gate's Cargo flags: the lock file is used as it stands, and every lint warning is an error.
# Everyday builds outside the recipes warn and do not fail.
cargo_gate := "--locked --config 'build.warnings=\"deny\"'"

# Where the gate's builds have CXX-Qt write the type descriptions of our QML modules, for `lint`.
# The default, target/cxxqt, is written by every build of the shell, and one without the test
# features, such as an editor's, leaves out the types only test programs have.
gate_qml_export := justfile_directory() + "/target/cxxqt-gate"

# The gate's environment. `ZGANDA_GATE` has the shim's build script add `-Werror` to the C++
# (crates/shim/build.rs).
gate_env := "ZGANDA_GATE=1 CXX_QT_EXPORT_DIR='" + gate_qml_export + "'"

# What Oxfmt formats: TypeScript, JSON, TOML and YAML; Markdown is left to review.
oxfmt_paths := "'**/*.ts' '**/*.json' '**/*.toml' '**/*.yml' '**/*.yaml'"

# Builds the test support of the crates that have one: the shell's Qt model tester and the test
# programs that need it, the store's observed writer that the crash test copies the files from,
# the testkit's way to open a store that skips its flushes, the runtime's way to its store, and
# the benchmark of the views, which waits for them through the store's hooks. Every recipe that
# builds, checks or runs tests passes it; `build-release` does not, so the shipped `zganda` links
# no Qt Test and holds no test hook. A build of the shell alone (`-p zganda-shell`) names the
# shell's feature only, as Cargo refuses a feature of a package the build leaves out.
test_features := "--features zganda-runtime/testing,zganda-shell/testing,zganda-store/testing,zganda-testkit/testing,zganda-bench/testing"

# Our QML: the window's, its Qt Quick tests, the scenarios `measure-lists` runs, and the file
# `shot` renders with. Each file is named by its whole path, as `qmllint` compares paths to find the
# file among the singletons that the `qmldir` beside it lists.
qml_root := "'" + justfile_directory() + "/crates/shell'"
qml_paths := qml_root + "/qml/*.qml " + qml_root + "/tests/qml/*.qml " + qml_root + "/tests/measure/*.qml " + qml_root + "/tests/shot/*.qml"

# The QML modules of the library KDE's Flatpak SDK does not carry, for `lint`. On macOS and
# Windows no directory is added: what a variant holds of them lies beside Qt's modules.
app_components_qml := if os() == "linux" { "-I '" + justfile_directory() + "/build/platform/app-components/lib/qml'" } else { "" }

# Where our SQL is: the store's schema under src/ and the SQL its tests read under tests/.
# sqlfluff finds every `.sql` file below the directory.
sql_dir := "crates/store"

# What provides Qt and the KDE libraries: on macOS and Windows a zganda-platform variant unpacked
# under build/platform/ (tools/platform.ts), on Linux KDE's Flatpak SDK (tools/sdk.ts). Both
# tools take `fetch` and `check`.
platform_tool := if os() == "linux" { "tools/sdk.ts" } else { "tools/platform.ts" }

# Put before a build with the release profile. On macOS and Windows it runs the command with the
# environment of the release variant in place of the debug variant's, which mise loads; on Linux
# the SDK's libraries serve every profile.
release_env := if os() == "linux" { "" } else { "bun tools/platform.ts run release --" }

# Put before a command that needs the SDK's libraries, which exist only in its sandbox.
platform_enter := if os() == "linux" { "bun tools/sdk.ts run --" } else { "" }

# Lists the recipes.
default:
    @just --list

# Compares what the repository pins with what this host has; fails on any difference.
doctor:
    #!/usr/bin/env -S mise exec -- bash
    set -uo pipefail
    status=0
    sqlfluff="$(sqlfluff --version 2>/dev/null || true)"
    if [ "$sqlfluff" = "sqlfluff, version $(mise current pipx:sqlfluff)" ]; then
        echo "${sqlfluff}"
    else
        echo "sqlfluff: host has '${sqlfluff:-none}', repository pins $(mise current pipx:sqlfluff)"
        status=1
    fi
    if found="$(bun {{platform_tool}} check 2>&1)"; then
        echo "Qt and the KDE libraries: the pinned ones"
    else
        echo "${found}"
        status=1
    fi
    exit "$status"

# On macOS and Windows, verifies and unpacks this machine's zganda-platform variant of a kind,
# `debug` or `release`, as platform.toml pins it; on Linux, installs the pinned Flatpak SDK and
# builds inside it the library the SDK does not carry. Does nothing when current.
# Fetches the pinned Qt and KDE libraries.
platform kind="debug":
    bun {{platform_tool}} fetch {{kind}}

# Fails, naming `just platform`, when the pinned Qt and KDE libraries are not the ones in use.
_platform-current:
    bun {{platform_tool}} check

# Runs `just` with the given recipes and arguments where the pinned Qt and KDE libraries are:
# inside the sandbox of KDE's Flatpak SDK on Linux, and as it is on macOS and Windows, where
# mise loads the variant's environment. Inside the sandbox already, it runs them as they are.
in-platform +recipes:
    {{platform_enter}} just {{recipes}}

# Builds references/: the documentation and source of Qt, the KDE libraries, CXX-Qt, Rust's
# standard library and the locked crates, and the documentation of Rust's toolchain, the gate's
# tools and Clang, at the pinned versions, and the standards zganda implements; does nothing when
# current. Downloads stay in build/.
reference:
    bun tools/reference.ts build

# Writes target/compile_commands.json, the compilation database clangd reads for the shim's C++
# (.clangd); run it again after a change to the shim's build script or to Qt's version.
compile-commands:
    bun tools/compile-commands.ts

# Checks REUSE compliance.
reuse:
    reuse lint

# Fails unless GITHUB_TOKEN is a fine-grained token (`github_pat_`) or a job token (`ghs_`), and
# says which kind it is, never the value. The recipes that ask GitHub's API depend on it.
_github-token:
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    case "${GITHUB_TOKEN:-}" in
        github_pat_?*) echo "GITHUB_TOKEN: a fine-grained personal access token" ;;
        ghs_?*) echo "GITHUB_TOKEN: a GitHub Actions job token" ;;
        "") echo "GITHUB_TOKEN is empty; pass a fine-grained, read-only, public-repositories token" >&2; exit 1 ;;
        gho_*) echo "GITHUB_TOKEN is an OAuth token; only github_pat_ and ghs_ are accepted" >&2; exit 1 ;;
        ghp_*) echo "GITHUB_TOKEN is a classic personal access token; only github_pat_ and ghs_ are accepted" >&2; exit 1 ;;
        ghu_*) echo "GITHUB_TOKEN is a user-to-server token; only github_pat_ and ghs_ are accepted" >&2; exit 1 ;;
        ghr_*) echo "GITHUB_TOKEN is a refresh token; only github_pat_ and ghs_ are accepted" >&2; exit 1 ;;
        *) echo "GITHUB_TOKEN is of no kind this recipe accepts; only github_pat_ and ghs_ are" >&2; exit 1 ;;
    esac

# Checks the workflows with actionlint, zizmor (no configuration, no inline ignores) and pinact.
workflows: _github-token
    actionlint
    zizmor --persona=auditor --no-config --no-ignores --strict-collection .github/workflows
    pinact run --check --verify-comment

# Scans every commit of every ref for secrets, ignoring inline allow comments and redacting.
secrets:
    betterleaks git --ignore-gitleaks-allow --redact --verbose --no-color --no-banner .

# Fails on any suppression in a tracked text file, and on any betterleaks or gitleaks file.
suppressions:
    bun tools/suppressions.ts

# Fails unless the workflows agree on mise's version, and oracle/global.json pins the .NET SDK
# that mise.toml installs.
versions:
    bun tools/versions.ts

# Fails unless every recipe `ci` runs is a step of the right job in ci.yml.
mirror:
    bun tools/mirror.ts

# Fails on any C or C++ source or header outside crates/shim/.
no-cpp:
    bun tools/no-cpp.ts

# Installs the scripts' packages from the frozen lock.
setup:
    bun install --frozen-lockfile

# Lints and type-checks the scripts under tools/, then runs their tests. `--bun` runs Oxlint on
# Bun: its launcher asks for `node`, which mise.toml hides here, and without the flag bunx would
# run any Node on PATH or fail on mise's shim. The tests, `tools/**/*.test.ts`, run with Bun's own
# test runner; the path starts with `./` because a bare word is a filter, and Bun then walks the
# whole repository, references/ included, to find the files that match.
scripts:
    bunx --bun oxlint --type-aware --type-check --deny-warnings tools/
    bun test ./tools

# Rewrites every file Oxfmt formats, the Rust, the shim's C++, our QML, our SQL and the C# program
# under oracle/. Oxfmt runs on Bun (`--bun`) for the same reason as Oxlint in `scripts`. With its
# check switched off, CSharpier's build step rewrites each C# and MSBuild file it would have
# reported; the build runs inside oracle/ for the reason `oracle` gives.
# Rewrites every formatted file.
fmt:
    bunx --bun oxfmt {{oxfmt_paths}}
    cargo fmt --all
    clang-format --style=file -i crates/shim/cpp/*
    qmlformat -i {{qml_paths}}
    sqlfluff fix {{sql_dir}}
    cd oracle && dotnet build Oracle.csproj --configuration Release -p:CSharpier_Check=false

# Checks the formatting of every file Oxfmt formats, of the Rust, of the shim's C++, of our QML
# and of our SQL. `qmlformat` and `sqlfluff fix` have no check mode: each file is compared with
# what they would write. Oxfmt runs on Bun (`--bun`) for the same reason as Oxlint in `scripts`.
fmt-check:
    bunx --bun oxfmt --check {{oxfmt_paths}}
    cargo fmt --all --check
    clang-format --style=file --dry-run --Werror crates/shim/cpp/*
    for file in {{qml_paths}}; do qmlformat "$file" | diff -u "$file" -; done
    find {{sql_dir}} -name '*.sql' -print0 | while IFS= read -r -d '' file; do \
        sqlfluff fix --stdin-filename "$file" - < "$file" | diff -u "$file" -; done

# Restores the C# program under oracle/ exactly as its lock file records, then builds it with every
# analyser and CSharpier's check, a warning an error; the program is left under target/oracle/.
# The commands run inside oracle/, as the SDK looks for global.json, which pins it, from the
# working directory and not from the project.
# Restores and builds the C# program under oracle/, every analyser and the formatter checking.
[working-directory('oracle')]
oracle:
    dotnet restore Oracle.csproj --locked-mode
    dotnet build Oracle.csproj --configuration Release --no-restore

# Builds every crate and target of the workspace, spelled out as in `lint`: `--all-targets` would
# also build the shell's library test harness, which its manifest turns off.
build: _platform-current
    {{gate_env}} cargo build {{cargo_gate}} {{test_features}} --workspace --lib --bins --tests --benches --examples

# Builds the workspace with the release profile. CXX-Qt writes the QML module's type description
# to a directory of this build's own, set after `gate_env` so that it wins: the description lacks
# the types only test programs have.
build-release: _platform-current
    {{gate_env}} CXX_QT_EXPORT_DIR="{{justfile_directory()}}/target/cxxqt-release" {{release_env}} cargo build {{cargo_gate}} --workspace --release

# Runs Clippy over every crate and target, spelled out rather than `--all-targets`, which also
# checks a library's test harness when its manifest says `test = false` (the shell's). Then
# `qmllint` over our QML with every warning an error, against Qt's and KDE's modules and the
# type descriptions CXX-Qt writes for ours (`gate_qml_export`, written by the shell's build
# script, which Clippy runs). Last, `sqlfluff` over our SQL, every rule of its default set on.
lint: _platform-current
    {{gate_env}} cargo clippy {{cargo_gate}} {{test_features}} --workspace --lib --bins --tests --benches --examples
    qmllint --max-warnings 0 -I "$("${QMAKE:-qmake}" -query QT_INSTALL_QML)" -I "{{gate_qml_export}}/qml_modules" {{app_components_qml}} {{qml_paths}}
    sqlfluff lint {{sql_dir}}

# Runs the fast group, then the documentation examples, which nextest does not run.
test: _platform-current
    {{gate_env}} cargo nextest run {{cargo_gate}} {{test_features}} --workspace
    {{gate_env}} cargo test {{cargo_gate}} {{test_features}} --workspace --doc

# Runs the slow group. Every binary of the workspace is built first, which shows that each program
# still builds: nextest builds a package's binaries only for that package's own integration
# tests, and `zganda-render` has none. The C# program is built before them, as the testkit's slow
# test runs it. The properties run at 10,000 cases unless the caller sets `PROPTEST_CASES`. The
# fuzz targets are not part of the group: .github/workflows/fuzz.yml runs them, and `just fuzz`.
# The QML tests that hold the event loop to a time budget run under a release build of
# `zganda-test-qml`, named in `ZGANDA_TEST_QML_RELEASE`, because a budget describes the shipped
# program. `ZGANDA_SLOW_PROFILE` names another nextest profile: the workflows give `slow-hosted`,
# which leaves those tests out.
# Runs the slow group.
test-slow: _platform-current oracle
    {{gate_env}} cargo build {{cargo_gate}} {{test_features}} --workspace --bins
    {{gate_env}} {{release_env}} cargo build {{cargo_gate}} --features zganda-shell/testing --release -p zganda-shell --bin zganda-test-qml
    ZGANDA_TEST_QML_RELEASE="$PWD/target/release/zganda-test-qml" PROPTEST_CASES="${PROPTEST_CASES:-10000}" {{gate_env}} cargo nextest run {{cargo_gate}} {{test_features}} --workspace --profile "${ZGANDA_SLOW_PROFILE:-slow}"

# Measures the lists in a real window, over stores on disk: frame times, memory, the calls of the
# models and delegates, the time from a selection to its change and that from a request for rows to
# their arrival, for each scenario of crates/shell/tests/measure, written to `out`/lists.json with
# the machine, the Qt version, the renderer, the render loop and the build profile; the record's
# path is printed last. The store of a million messages is kept under target/fixtures/. The test
# program is built with the release profile, as the shipped program is, and runs on the platform's
# own window system, so no QT_QPA_PLATFORM is set; it opens a window. `QT_SCALE_FACTOR` and
# `QSG_RENDER_LOOP` are passed through.
measure-lists out="target/measure": _platform-current
    {{gate_env}} {{release_env}} cargo build {{cargo_gate}} --features zganda-shell/testing --release -p zganda-shell --bin zganda-test-qml
    mkdir -p "{{out}}"
    env -u QT_QPA_PLATFORM ZGANDA_TEST_QML_DIR=crates/shell/tests/measure ZGANDA_MEASURE_DIR="{{out}}" target/release/zganda-test-qml
    realpath "{{out}}/lists.json"

# Prints the Rust the macros generate in one module of a crate's library, such as a CXX-Qt
# bridge: `just expand zganda-shell model::message_list_model`; with no `module`, the whole
# library. It builds in a target directory of its own, so the gate's build is left as it was.
expand crate module="": _platform-current
    cargo expand --locked -p {{crate}} --lib --target-dir target/expand {{module}}

# Renders one QML file to a PNG, with the engine, style and imports set up as the window's, and
# prints the PNG's path last. `properties` is a JSON object of the component's initial
# properties, for those it requires; `out` defaults to target/shot/<name>.png. It renders
# offscreen unless QT_QPA_PLATFORM names another platform, whose fonts may differ.
shot $file $out="" $properties="": _platform-current
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    {{gate_env}} cargo build {{cargo_gate}} --features zganda-shell/testing -p zganda-shell --bin zganda-test-qml
    out="${out:-target/shot/$(basename "$file" .qml).png}"
    mkdir -p "$(dirname "$out")"
    out="$(cd "$(dirname "$out")" && pwd)/$(basename "$out")"
    QT_QPA_PLATFORM="${QT_QPA_PLATFORM:-offscreen}" ZGANDA_TEST_QML_DIR=crates/shell/tests/shot \
        ZGANDA_SHOT_SOURCE="$(realpath "$file")" ZGANDA_SHOT_OUT="$out" \
        ZGANDA_SHOT_PROPERTIES="$properties" target/debug/zganda-test-qml
    printf '%s\n' "$out"

# Checks that this host is Linux and installs the dated nightly and cargo-fuzz, which mise.toml
# marks lazy. Exits 1 on macOS, where libFuzzer missed in ten minutes a comparison it finds on
# Linux at once (docs/TESTING.md). The fuzz recipes take it as a dependency, so that it runs before
# their own `mise exec` starts: an environment made before cargo-fuzz was installed does not have
# its directory on PATH, and `cargo fuzz` then reaches it through mise's shim, which sets the
# first toolchain of mise.toml again and so builds the fuzz targets with stable rustc.
# Installs the fuzzer's tools, on Linux.
_fuzz-tools:
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    if [ "$(uname -s)" != Linux ]; then
        echo "the fuzzer runs on Linux only; run this recipe on the OrbStack machine zganda-linux" >&2
        exit 1
    fi
    toolchain="$(mise ls --json rust | jq -r '.[] | select(.version | startswith("nightly")) | .version')"
    mise install "rust@${toolchain}" cargo:cargo-fuzz >&2

# Prints the fuzz targets `target` names: every one for `all`. Exits 2 for a target that does not
# exist.
_fuzz-targets $target: _fuzz-tools
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    known="$(cargo fuzz list)"
    if [ "$target" = all ]; then
        printf '%s\n' "$known"
    elif printf '%s\n' "$known" | grep -qx -- "$target"; then
        printf '%s\n' "$target"
    else
        echo "no fuzz target '$target'; the targets are:" >&2
        printf '%s\n' "$known" >&2
        exit 2
    fi

# Fuzzes one target, or every target when `all`, for the given seconds each, built with the given
# sanitizer, through the dated nightly of mise.toml. libFuzzer writes new inputs only into the
# first directory it is given, so it gets fuzz/found/<target>/, which git ignores, and only reads
# the tracked fuzz/corpus/<target>/ (kept discoveries, which may not exist yet) and
# fuzz/seeds/<target>/ (written by hand): a run leaves the worktree as it found it. A crash goes to
# fuzz/artifacts/<target>/. Every target gets its time; the recipe fails at the end if any found a
# crash. cargo-fuzz's `--jobs` is not used, as a run with it exits 0 after a crash.
# Fuzzes one target or `all`, on Linux; `just fuzz-min` keeps what it found.
fuzz $target="all" $seconds="60" $sanitizer="address": _fuzz-tools
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    case "$seconds" in
        "" | *[!0-9]*) echo "seconds must be a whole number, not '$seconds'" >&2; exit 2 ;;
    esac
    # libFuzzer reads a time of 0 as no limit.
    if [ "$seconds" -eq 0 ]; then
        echo "seconds must be more than 0" >&2
        exit 2
    fi
    case "$sanitizer" in
        address | leak | memory | thread | none) ;;
        *) echo "no sanitizer '$sanitizer'; cargo-fuzz knows address, leak, memory, thread, none" >&2; exit 2 ;;
    esac
    names="$("{{just_executable()}}" _fuzz-targets "$target")"
    toolchain="$(mise ls --json rust | jq -r '.[] | select(.version | startswith("nightly")) | .version')"
    # cargo-fuzz has no `--config`; this is the gate's `build.warnings`.
    export CARGO_BUILD_WARNINGS=deny
    build=()
    case "$sanitizer" in
        memory | thread)
            # These two work only when the standard library is built with them too. cargo-fuzz does
            # that by itself for memory alone.
            build=(--build-std)
            # On arm64 a rebuilt standard library brings its own helpers for atomic operations,
            # instrumented like the rest. The sanitizer's runtime calls one while it starts, before
            # the memory the instrumentation reads is mapped, and the target crashes. Without this
            # feature the program does not get them.
            if [ "$(uname -m)" = aarch64 ]; then
                export RUSTFLAGS="${RUSTFLAGS:-} -Ctarget-feature=-outline-atomics"
            fi
            ;;
    esac
    status=0
    for name in $names; do
        # libFuzzer refuses a corpus directory that does not exist; git keeps no empty one.
        mkdir -p "fuzz/found/$name" "fuzz/corpus/$name"
        cargo "+${toolchain}" fuzz run --sanitizer "$sanitizer" "${build[@]}" "$name" \
            "fuzz/found/$name" "fuzz/corpus/$name" "fuzz/seeds/$name" -- \
            -max_total_time="$seconds" -rss_limit_mb=2048 -timeout=10 || status=1
    done
    exit "$status"

# Adds what `fuzz` found to the tracked corpus of one target, or of every target when `all`, then
# shrinks that corpus. libFuzzer's merge copies into its first directory only the inputs of the
# others that reach coverage the first does not have. It has no way to count a directory as known
# without copying from it, so the merge runs into a scratch directory under target/ that holds the
# seeds and the corpus, and only the files it adds there are copied into fuzz/corpus/<target>/:
# nothing the seeds already reach is kept. cmin then shrinks fuzz/corpus/<target>/ alone, and
# drops any input that crashes, which belongs in fuzz/regressions/<target>/ instead; it renames
# what it keeps to the SHA-1 of its content, which is why the seeds, named by hand, live apart in
# fuzz/seeds/<target>/. Read the difference it prints before committing it: a corpus holds
# synthetic material only.
# Merges what the fuzzer found into the tracked corpus and shrinks it, on Linux.
fuzz-min $target="all": _fuzz-tools
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    names="$("{{just_executable()}}" _fuzz-targets "$target")"
    toolchain="$(mise ls --json rust | jq -r '.[] | select(.version | startswith("nightly")) | .version')"
    export CARGO_BUILD_WARNINGS=deny
    for name in $names; do
        mkdir -p "fuzz/found/$name" "fuzz/corpus/$name"
        known="target/fuzz-min/$name"
        rm -rf "$known"
        mkdir -p "$known"
        cp -Rp "fuzz/seeds/$name/." "$known/"
        cp -Rp "fuzz/corpus/$name/." "$known/"
        before="$(ls -A "$known")"
        cargo "+${toolchain}" fuzz run "$name" "$known" "fuzz/found/$name" -- -merge=1
        for file in $(ls -A "$known"); do
            if ! printf '%s\n' "$before" | grep -qxF -- "$file"; then
                cp -p "$known/$file" "fuzz/corpus/$name/"
            fi
        done
        cargo "+${toolchain}" fuzz cmin "$name" "fuzz/corpus/$name"
    done
    git status --short fuzz/corpus

# Runs every test of both groups, with no snapshot written, and fails on a snapshot file that no
# test read. insta decides that from the tests of the one run, so the run must hold every test: the
# fast and the slow group cannot be checked one after the other, since each would call the other's
# files unreferenced. The nextest profile `snapshots` holds both groups. `cargo insta` takes no
# `--locked`, so the build before it, which has the flag, fails first on a lock file that is out of
# date; with a nextest profile it also runs the documentation examples through nextest, which
# cannot, so they are left to `just test`. The C# program is built first, as the testkit's slow
# test runs it. The slow group takes minutes, so this is not part of the gate's test line.
# `ZGANDA_SNAPSHOTS_PROFILE` names another nextest profile: the slow workflow gives
# `snapshots-hosted`, which leaves out the tests that hold a time budget.
# Runs both test groups and fails on a snapshot file that no test read.
snapshots: _platform-current oracle
    {{gate_env}} cargo build {{cargo_gate}} {{test_features}} --workspace --bins
    {{gate_env}} {{release_env}} cargo build {{cargo_gate}} --features zganda-shell/testing --release -p zganda-shell --bin zganda-test-qml
    ZGANDA_TEST_QML_RELEASE="$PWD/target/release/zganda-test-qml" {{gate_env}} CARGO_BUILD_WARNINGS=deny cargo insta test {{test_features}} --check --unreferenced=reject --test-runner nextest --nextest-profile "${ZGANDA_SNAPSHOTS_PROFILE:-snapshots}" --disable-nextest-doctest --workspace

# Measures which code the tests reach: the fast group, or both groups for `all`. The crates that
# link Qt are measured only when Qt and the KDE libraries are the pinned ones, and the recipe says
# whether they were.
# File names are relative to the repository, so that runs on different machines compare and no
# absolute path is written; files under `tests/` are left out of the reports by name, as
# llvm-cov's own rule for them stops matching once the names are relative. For `all` the programs
# are built with coverage first, as in `test-slow`, and the C# program as well, so that the
# processes the slow group starts write their coverage too; a program that ends by aborting
# writes none. It prints a table by file with the lines no test reached, then one by crate, and
# writes llvm-cov's summary (`coverage.json`), `lcov.info` and the HTML report (`html/`) under
# target/measure/. A measurement: no figure fails it.
# Measures what the fast group, or both groups for `all`, reach.
coverage $groups="fast":
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    case "$groups" in
        fast | all) ;;
        *) echo "groups must be fast or all, not '$groups'" >&2; exit 2 ;;
    esac
    if bun {{platform_tool}} check >/dev/null 2>&1; then
        echo "Qt and the KDE libraries are current: the crates that link Qt are measured"
        exclude=""
        # The shell's test programs are built only with its test feature. It is passed only
        # here, as Cargo refuses a feature of a package the run leaves out.
        features="{{test_features}}"
    else
        echo "Qt and the KDE libraries are missing or stale:" \
            "zganda-shell, zganda-shim and zganda-test-abort are not measured"
        exclude="--exclude zganda-shell --exclude zganda-shim --exclude zganda-test-abort"
        features="--features zganda-runtime/testing,zganda-store/testing,zganda-testkit/testing"
    fi
    # Each `--no-report` run adds its data to what is there; this removes an earlier run's.
    cargo llvm-cov clean --workspace
    if [ "$groups" = all ]; then
        "{{just_executable()}}" oracle
        # In a subshell: the variables would otherwise reach the runs below, which set their own.
        (
            source <(cargo llvm-cov show-env --sh --remap-path-prefix)
            export CARGO_TARGET_DIR="$CARGO_LLVM_COV_TARGET_DIR/llvm-cov-target"
            cargo build --locked $features --workspace --bins $exclude
        )
    fi
    cargo llvm-cov nextest --locked $features --workspace $exclude --remap-path-prefix --no-report
    if [ "$groups" = all ]; then
        # tst_million holds the timing budgets and runs only in release (`test-slow`), so a
        # coverage run leaves it out. The `trybuild` tests are left out too: the cases that
        # must fail compare the compiler's output, which `--remap-path-prefix` changes, and no case
        # runs code of ours worth measuring.
        # The tests of a module named `slow` run the bodies of fast tests at more schedules, which
        # reaches no line more, and an instrumented run would be several times slower.
        PROPTEST_CASES="${PROPTEST_CASES:-10000}" cargo llvm-cov nextest --locked $features \
            --workspace $exclude --remap-path-prefix --no-report --profile slow \
            -E 'not test(/^qml::tst_million::/) and not test(/(^|::)slow::/) and not test(/::(a_validated_value_cannot_be_built_outside_the_crate|a_shell_cannot_read_the_model|a_shell_cannot_build_a_reply_s_event|the_core_s_own_types_cross|what_is_not_plain_data_does_not_cross|an_operation_keeps_to_its_kind)$/)'
    fi
    mkdir -p target/measure
    tests='(^|/)tests/'
    cargo llvm-cov report --ignore-filename-regex "$tests" --show-missing-lines
    cargo llvm-cov report --ignore-filename-regex "$tests" --json --summary-only \
        --output-path target/measure/coverage.json
    cargo llvm-cov report --ignore-filename-regex "$tests" --lcov \
        --output-path target/measure/lcov.info
    cargo llvm-cov report --ignore-filename-regex "$tests" --html --output-dir target/measure
    jq -r '
        def per_cent(s):
            if s.count == 0 then "-" else "\((s.covered * 10000 / s.count | round) / 100) %" end;
        def total(files; kind): {
            count: (files | map(.summary[kind].count) | add),
            covered: (files | map(.summary[kind].covered) | add)
        };
        def crate: .filename | split("/")[0:2] | join("/");
        ["crate", "lines", "functions", "regions"],
        (.data[0].files | group_by(crate)[]
            | [(.[0] | crate)]
                + [per_cent(total(.; "lines")), per_cent(total(.; "functions")),
                    per_cent(total(.; "regions"))])
        | @tsv' target/measure/coverage.json |
        while IFS="$(printf '\t')" read -r crate lines fns regions; do
            printf '%-20s %10s %10s %10s\n' "$crate" "$lines" "$fns" "$regions"
        done
    echo "written: target/measure/coverage.json, target/measure/lcov.info," \
        "target/measure/html/index.html"

# Runs cargo-mutants over every crate .cargo/mutants.toml does not leave out, each mutant judged by
# the fast group in nextest's `mutants` profile, and leaves its results in
# target/measure/mutants.out/. Given a `base`, it tries only the mutants in lines this branch
# changed since it left `base` (`git diff base...HEAD`, written to target/measure/changes.diff).
# Given a `shard`, `k/n` with k from 0, it tries only that n-th of the mutants, dealt in turn so
# that each shard takes about as long; `''` as `base` leaves every line in.
# The tests of the store and the test-support crate need their `testing` feature. It is asked for
# with `--all-features`, since each mutant is built in its own package alone, and Cargo refuses a
# feature named for a package that is not being built.
# The gate's Cargo flags are not used, and warnings are set back to warnings should the caller's
# environment deny them: with warnings denied, a mutant that leaves a variable unused fails to
# build, counts as unviable, and a run where every mutant is unviable succeeds. Missed mutants
# (status 2) and timeouts (status 3) are results and the recipe succeeds; any other failure fails
# it. Read each missed mutant in target/measure/mutants.out/missed.txt.
# The mutants are built under target/, not in cargo-mutants' copy of the tree: the copy is in the
# temporary directory, which the Flatpak SDK's sandbox holds in memory, a tenth of the machine's,
# and a build of the workspace with its tests needs several gigabytes. The build is removed at the
# end, as the next copy has another path and would reuse nothing of our crates.
# Measures which changes to the code the fast group does not notice.
mutation $base="" $shard="":
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    mkdir -p target/measure
    in_diff=""
    if [ -n "$base" ]; then
        git diff --no-ext-diff "$base...HEAD" >target/measure/changes.diff
        in_diff="--in-diff target/measure/changes.diff"
    fi
    sharding=()
    if [ -n "$shard" ]; then
        sharding=(--shard "$shard" --sharding round-robin)
    fi
    export CARGO_TARGET_DIR="$PWD/target/mutants"
    trap 'rm -rf "$CARGO_TARGET_DIR"' EXIT
    status=0
    NEXTEST_PROFILE=mutants CARGO_BUILD_WARNINGS=warn \
        cargo mutants --workspace --all-features --output target/measure $in_diff \
        ${sharding[@]+"${sharding[@]}"} || status=$?
    case "$status" in
        0 | 2 | 3) ;;
        *) echo "cargo mutants could not run (status $status)" >&2; exit "$status" ;;
    esac

# Runs the CodeQL queries GitHub's code scanning runs on each pull request: the `code-scanning`
# suite of each language, at the default threat model, with no build, as the repository's default
# setup does. It scans a copy of the files git tracks or would track, uncommitted changes
# included, so that references/, build/ and target/ stay out, as they are out of a checkout in CI.
# The query packs are downloaded on first use into ~/.codeql. Each finding is printed, the SARIF
# of each language is left under target/codeql/, and any finding fails the recipe. Each language
# takes minutes, so the gate leaves this to GitHub; run it before a push that touches code the
# scan reads.
# Runs GitHub's CodeQL code scanning here: rust and actions, or the languages named, or `all`.
codeql *$langs="rust actions":
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    [ "$langs" = all ] && langs="rust actions javascript-typescript c-cpp csharp"
    root=target/codeql
    rm -rf "$root/src"
    mkdir -p "$root/src"
    git ls-files -co --exclude-standard -z | tar --null -T - -cf - | tar -xf - -C "$root/src"
    found=0
    for lang in $langs; do
        case "$lang" in
            rust | actions | csharp) pack="$lang" ;;
            javascript-typescript) pack=javascript ;;
            c-cpp) pack=cpp ;;
            *) echo "unknown language '$lang': rust, actions, javascript-typescript, c-cpp, csharp or all" >&2; exit 2 ;;
        esac
        codeql database create "$root/db-$lang" --language="$pack" --build-mode=none \
            --source-root="$root/src" --overwrite --quiet
        codeql database analyze "$root/db-$lang" --download --quiet \
            "codeql/$pack-queries:codeql-suites/$pack-code-scanning.qls" \
            --format=sarif-latest --output="$root/$lang.sarif"
        count=$(jq '[.runs[].results[]] | length' "$root/$lang.sarif")
        jq -r '.runs[].results[] | "\(.ruleId) \(.locations[0].physicalLocation.artifactLocation.uri):\(.locations[0].physicalLocation.region.startLine): \(.message.text)"' "$root/$lang.sarif"
        echo "$lang: $count finding(s)"
        found=$((found + count))
    done
    [ "$found" -eq 0 ]

# Runs the benchmarks this machine can run and writes one record of the run, with the machine,
# the toolchain and the commit it ran on, as `<dir>/<date>-<commit>-<os>-<arch>.json`, formatted
# by Oxfmt. Given an earlier record in `against`, it then prints each result beside the earlier
# one; the comparison fails nothing. `host` describes the machine a virtual one runs on, which it
# cannot see. Wall times are measured everywhere; instruction counts only on Linux, where Valgrind
# runs, and there gungraun fails the run when a count passes its benchmark's limit. The store's
# reads and the views are timed only on the databases the directories `ZGANDA_FIXTURE_DB` and
# `ZGANDA_FIXTURE_DB_MIXED` name, which `fixture-db`, `measure-store` or `measure-views` write.
# What the tools wrote under the target directory before is removed first, so the record holds
# this run alone.
# Runs the benchmarks and records them with the machine they ran on.
bench $dir="target/benchmarks" $against="" $host="": _platform-current
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    target="${CARGO_TARGET_DIR:-target}"
    rm -rf "$target/criterion" "$target/gungraun"
    # Cargo runs a benchmark in its package's directory, so a relative path is made absolute.
    if [ -n "${ZGANDA_FIXTURE_DB:-}" ]; then
        ZGANDA_FIXTURE_DB="$(realpath "$ZGANDA_FIXTURE_DB")"
        export ZGANDA_FIXTURE_DB
    fi
    {{release_env}} cargo bench --locked -p zganda-bench --bench parse -- --noplot
    {{release_env}} cargo bench --locked -p zganda-bench --bench models -- --noplot
    {{release_env}} cargo bench --locked -p zganda-bench --bench store -- --noplot
    {{release_env}} cargo bench --locked -p zganda-bench --features testing --bench views -- --noplot
    case "$(uname -s)" in
        Linux)
            os=linux
            {{release_env}} cargo bench --locked -p zganda-bench --bench parse_instructions -- --save-summary=pretty-json
            {{release_env}} cargo bench --locked -p zganda-bench --bench models_instructions -- --save-summary=pretty-json
            {{release_env}} cargo bench --locked -p zganda-bench --bench store_instructions -- --save-summary=pretty-json
            {{release_env}} cargo bench --locked -p zganda-bench --bench views_instructions -- --save-summary=pretty-json
            ;;
        Darwin)
            os=macos
            echo "the instruction counts belong to Linux: run \`just bench\` on zganda-linux"
            ;;
        *) echo "no benchmark record for $(uname -s)" >&2; exit 1 ;;
    esac
    mkdir -p "$dir"
    out="$dir/$(date -u +%F)-$(git rev-parse --short HEAD)-${os}-$(uname -m).json"
    bun tools/bench.ts write --out "$out" --host "$host"
    bunx --bun oxfmt "$out"
    if [ -n "$against" ]; then
        bun tools/bench.ts compare "$against" "$out"
    fi

# Writes a store of the first `messages` generated messages into the new directory `path`, which
# it refuses when it exists, and prints how long the store's calls took, apart from generating
# the messages. Built with the release profile, as the shipped program is. `flags` go to the
# program: `--json` prints one JSON object, and `--one-mailbox` files every message in the first
# mailbox, so that one list holds them all. Keep `path` under `target/`, which git ignores.
# Writes a store of generated mail and prints how long loading it took.
fixture-db messages path *flags: _platform-current
    {{release_env}} cargo run --locked --release -p zganda-testkit --bin fixture-db -- "{{messages}}" "{{path}}" {{flags}}

# Measures the store on this machine and writes the record, formatted by Oxfmt, as
# `out`/<date>-<commit>-<os>-<arch>-store.json. It loads the first `messages` messages of the
# fixture three times, each into a new directory, keeping the last as `out`/fixture; then once with
# the indexes dropped during the load and made again after it, and once with every commit waiting
# for the disk. Those two need the store's test hooks, so they run a build with the testkit's
# `testing` feature. Dropping the indexes makes each commit's checks scan whole tables, so that
# load is far slower than the others, not faster: it shows that no bulk path is gained that way.
# Its commit time grows with the square of the size, so a million messages would take hours; it
# loads `indexes_messages` instead, and each run's record says how many messages it loaded.
# Last, it times criterion's `read` group over the kept fixture. A measurement: nothing fails it.
# Measures the store's load and reads and records them with the machine.
measure-store out="target/measure" messages="1000000" indexes_messages="100000": _platform-current
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    out="{{out}}"
    messages="{{messages}}"
    runs="$out/store-runs"
    case "$(uname -s)" in
        Linux) os=linux ;;
        Darwin) os=macos ;;
        *) echo "no store record for $(uname -s)" >&2; exit 1 ;;
    esac
    rm -rf "$runs" "$out/fixture"
    mkdir -p "$runs"
    plain=({{release_env}} cargo run --locked --release -p zganda-testkit --bin fixture-db --)
    hooked=({{release_env}} cargo run --locked --release -p zganda-testkit --features zganda-testkit/testing
        --bin fixture-db --)
    for run in 1 2 3; do
        echo "load $run of 3: $messages messages"
        path="$runs/load-$run"
        if [ "$run" = 3 ]; then path="$out/fixture"; fi
        "${plain[@]}" "$messages" "$path" --json >"$runs/load-$run.json"
        if [ "$run" != 3 ]; then rm -rf "$path"; fi
    done
    for flag in indexes-after force-every-commit; do
        size="$messages"
        if [ "$flag" = indexes-after ]; then size="{{indexes_messages}}"; fi
        echo "load with --$flag: $size messages"
        "${hooked[@]}" "$size" "$runs/$flag" "--$flag" --json >"$runs/$flag.json"
        rm -rf "${runs:?}/$flag"
    done
    target="${CARGO_TARGET_DIR:-target}"
    rm -rf "$target/criterion/read"
    # Cargo runs a benchmark in its package's directory, so the path is made absolute.
    ZGANDA_FIXTURE_DB="$(realpath "$out/fixture")" \
        {{release_env}} cargo bench --locked -p zganda-bench --bench store -- read --noplot
    record="$out/$(date -u +%F)-$(git rev-parse --short HEAD)-${os}-$(uname -m)-store.json"
    bun tools/measure-store.ts --runs "$runs" --fixture "$out/fixture" --out "$record"
    bunx --bun oxfmt "$record"

# Runs the processes that measure the peak resident size of the views' scenarios, one scenario to
# a process, and appends each peak to the file `samples`, which `measure-views` takes the record
# from. They need `out`/views-fixture as `measure-views` leaves it, tagged, and refuse a database
# that is not. Run alone, they give the peaks without the timings. The size is read from /proc, so
# it is known on Linux only.
# Measures the peak resident size of each scenario in a process of its own.
views-peaks out="target/measure" samples="target/measure/views-samples.jsonl": _platform-current
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    export ZGANDA_FIXTURE_DB="$(realpath "{{out}}/views-fixture")"
    : >>"{{samples}}"
    export ZGANDA_VIEWS_SAMPLES="$(realpath "{{samples}}")"
    bench=({{release_env}} cargo bench --locked -p zganda-bench --features testing --bench views --)
    peaks=(overflow_batch overflow_batch_alone overflow_behind overflow_behind_alone)
    peaks+=(overflow_block overflow_block_alone open_only)
    for scenario in "${peaks[@]}"; do
        echo "peak resident size of $scenario, in a process of its own"
        ZGANDA_VIEWS_ONCE="$scenario" "${bench[@]}" --noplot
    done

# Measures the store's live views on this machine and writes the record, formatted by Oxfmt, as
# `out`/<date>-<commit>-<os>-<arch>-views.json. It writes the fixture of `messages` messages twice:
# every message in one mailbox, into `out`/views-fixture, which the views are opened and changed
# on, and as generated, into `out`/fixture, for the batch that arrives in another mailbox. Then the
# criterion groups `open`, `absorb`, `overflow`, `batch`, `count`, `record` and `mailboxes`, the
# beginning of a snapshot from `place`, and the writer's commits beside a busy views thread run,
# each scenario over a copy made beside the fixture, which first gives every thousandth message a
# keyword of its own. The four cases of `compare` that send the same change as diffs and as a
# reset follow, on lists of `messages` rows; their times are those of building the diffs or the
# reset, without the offers to a sink. Every call of a scenario is appended to
# `out`/views-samples.jsonl, from which `tools/measure-views.ts` takes the median and the slowest
# of each. Peak resident size never falls, so each overflow scenario runs once more in a process
# of its own, and once more with no list open, to be set beside it, as does a process that only
# opens the list; where the system gives no peak (it is read from /proc) the record has none. The
# record holds the load average at the start and at the end, and judges the five limits: the one
# on the load of a million messages needs `load_base` and `load_head`, directories of at least
# three reports each that `fixture-db --json` printed for loads of `messages` messages, without
# and with the counts kept. A measurement: nothing fails it.
# Measures the store's live views and records them with the machine.
measure-views out="target/measure" messages="1000000" load_base="" load_head="": _platform-current
    #!/usr/bin/env -S mise exec -- bash
    set -euo pipefail
    out="{{out}}"
    messages="{{messages}}"
    case "$(uname -s)" in
        Linux) os=linux ;;
        Darwin) os=macos ;;
        *) echo "no views record for $(uname -s)" >&2; exit 1 ;;
    esac
    mkdir -p "$out"
    views="$out/views-fixture"
    mixed="$out/fixture"
    rm -rf "$views" "$mixed" "$out/views-samples.jsonl"
    rm -rf "${out:?}"/views-copy-*
    load_start="$(bun tools/measure-views.ts load)"
    echo "fixture of $messages messages in one mailbox"
    {{release_env}} cargo run --locked --release -p zganda-testkit --bin fixture-db -- "$messages" "$views" --one-mailbox
    echo "fixture of $messages messages as generated"
    {{release_env}} cargo run --locked --release -p zganda-testkit --bin fixture-db -- "$messages" "$mixed"
    samples="$(realpath "$out")/views-samples.jsonl"
    : >"$samples"
    # Cargo runs a benchmark in its package's directory, so the paths are made absolute.
    export ZGANDA_FIXTURE_DB="$(realpath "$views")"
    export ZGANDA_FIXTURE_DB_MIXED="$(realpath "$mixed")"
    export ZGANDA_VIEWS_SAMPLES="$samples"
    bench=({{release_env}} cargo bench --locked -p zganda-bench --features testing --bench views --)
    # The fixture is tagged once, in a process of its own, so that no later process holds the
    # memory the tagging takes.
    ZGANDA_VIEWS_TAG=1 "${bench[@]}" --noplot
    target="${CARGO_TARGET_DIR:-target}"
    rm -rf "$target/criterion/open" "$target/criterion/absorb" "$target/criterion/overflow" \
        "$target/criterion/batch" "$target/criterion/count" "$target/criterion/record" \
        "$target/criterion/mailboxes" "$target/criterion/place" "$target/criterion/compare"
    "${bench[@]}" --noplot '^(open|absorb|overflow|batch|count|record|mailboxes|place/begin|writer)'
    ZGANDA_COMPARE_LEN="$messages" "${bench[@]}" --noplot 'compare/.*_as_'
    just views-peaks "$out" "$samples"
    record="$out/$(date -u +%F)-$(git rev-parse --short HEAD)-${os}-$(uname -m)-views.json"
    loads=()
    if [ -n "{{load_base}}" ] || [ -n "{{load_head}}" ]; then
        loads=(--load-base "{{load_base}}" --load-head "{{load_head}}")
    fi
    bun tools/measure-views.ts --samples "$samples" --fixture "$views" --messages "$messages" \
        --load-start "$load_start" --out "$record" ${loads[@]+"${loads[@]}"}
    bunx --bun oxfmt "$record"

# Builds the documentation; a broken link fails.
doc: _platform-current
    {{gate_env}} cargo doc {{cargo_gate}} {{test_features}} --workspace --no-deps

# Checks licences, advisories, sources, bans and the crate edges (deny.toml), then the edges of
# normal dependencies alone (deny.shipped.toml). cargo-deny cannot tell a development edge from a
# normal one, so the second run leaves development dependencies out to see that no shipped crate
# depends on a crate made for tests. The fuzz crate is a workspace of its own with a lock of its
# own, which only a fuzz run on Linux would otherwise rewrite: `cargo metadata --locked` resolves
# it with the stable toolchain, builds nothing, and fails when a crate it reaches has gained a
# dependency its lock lacks.
# Checks the dependency graph with cargo-deny, that nothing shipped depends on test code, and that
# the fuzz crate's lock is current.
deny:
    cargo deny --locked check
    cargo deny --locked --exclude-dev --config deny.shipped.toml check bans
    cargo metadata --locked --format-version 1 --manifest-path fuzz/Cargo.toml > /dev/null

# Runs the repository checks, then the platform gate, then fails if the worktree changed.
ci: reuse workflows secrets suppressions versions mirror no-cpp deny scripts oracle fmt-check doc build build-release lint test
    test -z "$(git status --porcelain)" || { echo "the worktree changed:" >&2; git status --porcelain >&2; exit 1; }

# Starts the named test server, or every one, seeds it where it holds no seed, and checks every
# protocol it is listed for (tools/servers.ts, servers/servers.toml). Needs a container engine
# with Compose.
# Starts, seeds and checks the test servers.
servers-up name="":
    bun tools/servers.ts up "{{name}}"

# Stops the named test server, or every server of servers/servers.toml and the sink, keeping
# their data and each record under build/servers/. The next `servers-up` reuses the passwords,
# and seeds a server again only when its checks fail, as they do for James, which keeps nothing.
# Stops the test servers, keeping their data.
servers-down name="":
    bun tools/servers.ts down "{{name}}"

# Removes the named test server's data, or every server's and the test authority with it, then
# starts, seeds and checks it with new passwords.
# Removes the test servers' data, then starts, seeds and checks them.
servers-reset name="":
    bun tools/servers.ts reset "{{name}}"

# The second Stalwart, in a profile and volume of its own, so `servers-up`, `-down` and `-reset`
# never reach it. A load stopped between batches resumes; one stopped inside a batch empties the
# volume and loads all again. To start over remove its record and the volume
# `zganda-servers_stalwart-million-data`. Takes minutes and several gigabytes.
# Loads the first million generated messages into alice's account, or resumes the load.
servers-million:
    bun tools/servers.ts million

# Shows which test servers run, the release each was seeded at, and what each listed protocol
# answers. The submission check sends mail, so it is left out here: `bun tools/servers.ts check`
# runs it, and `servers-up` runs it right after a seed.
# Shows the test servers and what answers.
servers-status:
    bun tools/servers.ts status

# Prints the logs of the named test server, or of every one.
servers-logs name="":
    bun tools/servers.ts logs "{{name}}"

# Resets the test servers that servers/exchanges.toml takes exchanges from, or the named one,
# takes every exchange into target/exchanges/, and copies into servers/exchanges/ only the
# recordings that are new or that differ once their volatile values are masked. A file with a
# release in its name is frozen and never written. Read the diff before committing it.
# Records the exchanges with the test servers again.
exchanges-record name="":
    bun tools/exchanges.ts record {{ if name == "" { "" } else { "--server " + name } }}

# Runs the whole live tier against the running test servers: resets each, compares the corpus,
# runs every check, shows the proxy's breaks and counts the million-message server when loaded.
# It runs on the macOS host before a change is merged and in .github/workflows/live.yml, and
# never in `ci`.
# Runs the live tier.
live:
    bun tools/servers.ts live
