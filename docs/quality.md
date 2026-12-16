# Testing Bellwake

The [Quality workflow](../.github/workflows/quality.yml) reports line and
branch coverage by component. Its other jobs check whether the tests detect
deliberate bugs and whether release builds have slowed down.

## Reading a pull request

Open **Actions → Quality** for the run. Each coverage job writes a table
in its summary. Download the corresponding artifact for annotated sources
or raw data. Artifacts expire after 14 days.

The [coverage check](../scripts/quality/check.sh) measures an archive of
the pull request base and the proposed code on the same runner. It rejects
a drop in any measured component or metric, even one too small to see in
the rounded table. A missing component, an empty report or loss of a
previously available metric also fails. An improvement becomes the new
reference when merged. The first pull request introducing the suite uses
only the [initial minimum percentages](../scripts/quality/minimums.json).
Those minimums also apply on pushes and manual runs. Each array specifies
lines, branches and optionally regions. A null entry sets no minimum.
The long-term goal is complete behavioral coverage of our own code. The
minimums keep the existing gaps visible while we close them.

These checks return a failing GitHub Actions status on regression. Making
them mandatory for merging is a separate repository ruleset setting.

## Measured baseline

Local checks on aarch64 Linux on 2026-12-16 used Xvfb for desktop
presentation. Counts are covered / instrumented. Each language uses its
own coverage model. A combined percentage would hide differences among them.

| Component | Lines | Branch outcomes |
| --- | ---: | ---: |
| Game simulation | 110/110 | 34/34 |
| Game art | 763/763 | 78/78 |
| Desktop controls, UI contract and replay | 395/395 | 112/112 |
| Window, presentation and process metrics | 277/336 | 38/54 |
| Combined launcher | 9/9 | No sites |
| Standalone none | 3/3 | No sites |
| Standalone raw | 42/42 | 6/6 |
| Standalone GPUI | 114/120 | 4/4 |
| Standalone egui | 51/53 | 4/4 |
| Standalone Slint | 46/49 | 3/4 |
| Standalone Iced | 97/97 | 7/8 |
| Server and storage | 67/71 | 10/10 |
| Web ABI on host | 23/23 | No sites |
| Mobile ABI | 35/35 | 2/2 |
| Web TypeScript | 175/175 | 102/102 |
| Python benchmark tools | 260/260 | 102/102 |
| Swift host | 51/51 | Unavailable, 24/24 regions |
| Kotlin host | 54/55 | 22/24 |
| C JNI host | 19/19 | No sites |

**No sites** means the tool found no instrumented branches in that code.
**Unavailable** means the tool provided no usable branch metric. Swift
regions measure executed source ranges and are tracked separately.

## Run the checks locally

From the repository root, choose the checks relevant to the change.
The coverage scripts use Bash, Python 3.11 or newer, Git and rustup.
The Python coverage tool and CI tests use Python 3.14. Reports are under
`target/quality/`. Add a Git revision after the component name to compare
with that revision, for example `scripts/quality/check.sh python main`.
The base revision must be available locally.

```sh
# Stable Rust, generated inputs and visual checks
cargo test --locked -p bellwake-game

# Rust branch coverage on Linux with the desktop prerequisites and a display
rustup toolchain install nightly-2026-12-16 --profile minimal --component llvm-tools-preview
scripts/quality/check.sh rust

# Python benchmark code and the reporting and performance policies
python3.14 -m venv target/quality/venv
source target/quality/venv/bin/activate
python3 -m pip install coverage==7.18.0
scripts/quality/check.sh python
python3 -B -m unittest discover -s scripts/quality

# TypeScript in Node and Chromium
rustup target add wasm32-unknown-unknown
(cd web && npm ci && npx playwright install --with-deps --only-shell chromium)
scripts/quality/check.sh web

# Swift and Kotlin on their supported hosts
scripts/quality/check.sh swift
scripts/quality/check.sh kotlin

# Mutations and paired release performance
cargo install --locked --version 27.1.0 cargo-mutants
scripts/quality/mutations.sh
python3 scripts/quality/performance.py --base HEAD
```

For a headless Linux host with Mesa software rendering, Xvfb and xauth,
use `xvfb-run -a scripts/quality/check.sh rust`. See the
[desktop](../crates/desktop/README.md#platform-prerequisites),
[Swift](../ios/README.md#measure-host-coverage) and
[Kotlin](../android/README.md#measure-host-coverage) prerequisites.
The web checks use the Node version in `web/.nvmrc`. The Rust coverage job
alone uses nightly for the experimental branch counters. Production and
performance builds stay on stable Rust.

## What the additional tests catch

- [Property tests](../crates/game/tests/properties.rs) use proptest to
  generate 48 cases per property and shrink failures. They compare one
  elapsed interval with two smaller callbacks under the same held inputs,
  including pauses. They also check that restart clears fractional time.
  The fixed seed `0xbe110060` makes failures reproducible.
- [Visual tests](../crates/game/tests/visual.rs) check all RGBA bytes of
  eight reviewed frames using fixed 64-bit FNV-1a hashes. They cover idle,
  walking, jumping, bell contact, the banner, two celebration phases and
  the left edge. The [desktop tests](../crates/desktop/tests/ui.rs) also
  compare raw and GPUI panel pixels and match painted controls to hit areas.
  To review an intentional art change, run
  `BELLWAKE_FRAME_DIR=target/frames cargo test --locked -p bellwake-game --test visual`.
  Inspect each emitted PPM image against the intended design before changing
  its expected hash. The Rust coverage artifact also contains the frames.
- [Mutation testing](../scripts/quality/mutations.sh) mutates the simulation
  and replay in `crates/game/src/lib.rs` in disposable source copies. The
  first run caught 130 of 140, missed nine and timed out on one. New tests
  exercise stopping, holding restart, jumping after leaving a ledge and the
  right boundary. The follow-up caught all 136 selected mutations. The
  script fails on survivors, timeouts, build failures or an empty selection.
- [Performance testing](../scripts/quality/performance.py) compares the
  working tree with a Git revision on the same machine using separate fresh
  targets, stable native release builds and the optimized Wasm release
  profile. It disables Rust coverage and strips instrumentation and profile
  overrides. Each pair alternates order. Each sample is the median of 31
  replays after five warmups. The gate fails for either engine if its median
  cost rises by at least 15% and at least three of five pairs also cross
  that threshold. This initial tolerance limits failures from runner noise.
  Both engines must render identical game pixels within each revision.
  An intentional visual change can produce a new hash between revisions.
  Timing covers the shared simulation and pixel renderer. Use the
  [desktop harness](../crates/desktop/README.md#comparing-presentation-costs)
  for display timing and the [server benchmarks](performance.md) for RPC and storage.

## Scope and remaining gaps

- Rust counts project source under `crates/*/src` and `clients/*/src`.
  The root tests and six separately locked executables contribute to the
  same source report. The shared game code counts once. The WebAssembly
  exports are measured through their host ABI. Browser tests also run the
  actual Wasm module. Host counters cannot measure Wasm instructions.
- OS events, surface loss, display errors, process metric failures and UI
  framework errors remain in the Rust denominator. The two panel shapes
  change both dimensions together, so a height-only resize is unobserved.
  The server library and SQLite path have full measured line coverage.
  The long-running listener does not exit during normal service, leaving
  startup and serving lines uncovered. LLVM reports only branches it maps.
- Swift covers Run and Discovery. UIKit, MetalKit and the Metal shader
  require an Apple simulator or device. macOS exercises the streaming
  network path and Linux uses FoundationNetworking. Kotlin covers Run and
  Discovery. MainActivity and the Android-only JNI bitmap copy need an
  Android runtime. The call to that copy remains uncovered in Run.
- Istanbul measures source TypeScript. Browser tests exercise the Astro
  template and styling. Shaders, markup, styles and generated bundles have
  no line or branch counters in these reports. Python coverage measures the
  two benchmark modules. Tests, coverage orchestration, CI, build scripts,
  examples and benchmark drivers serve as test infrastructure. Their own
  policy tests are separate from product coverage. Dependencies, generated
  RPC bindings and declaration-only files are outside the owned source set.
- Mutation scope is the shared simulation. Four exact sites are documented
  in the script. OR and XOR are equivalent for the disjoint input bits at
  two sites. Changing `< 0` to `<= 0` is equivalent after a nonzero check.
  Adding instead of subtracting a tick from the time remainder makes the
  loop nonterminating. The initial run confirmed the timeout. Review each
  exception if the expression or its surrounding conditions change.
