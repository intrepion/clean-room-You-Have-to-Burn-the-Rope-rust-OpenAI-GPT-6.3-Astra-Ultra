# Bellwake desktop

Every mode runs the same game in one winit window. Raw wgpu presents the game
and draws any selected UI on top. Build from the repository root with stable
Rust and a native compiler toolchain.

```sh
cargo run --release -p bellwake-desktop
cargo run --release -p bellwake-desktop -- --ui raw
cargo run --release -p bellwake-desktop -- --ui none
cargo run --release -p bellwake-desktop --features gpui -- --ui gpui
cargo run --release -p bellwake-desktop --features egui -- --ui egui
cargo run --release -p bellwake-desktop --features slint -- --ui slint
cargo run --release -p bellwake-desktop --features iced -- --ui iced
```

Running `bellwake` without `--ui` selects `raw` for play and benchmarks,
even with `--all-features`. This draws the timer and pause menu without
a UI framework. Use `--ui none` to skip the overlay entirely.
The default build supports both modes. Build with `--all-features` to
switch between `--ui raw|none|gpui|egui|slint|iced`. The legacy
`--features gpui --bin bellwake-gpui` shortcut still selects GPUI.

## Standalone builds

The [launcher](src/lib.rs) uses the root lockfile. To see exactly what an
individual client pulls in, build its workspace directly. Each directory
under [clients/](../../clients/) has its own `Cargo.toml`, `Cargo.lock` and
entry point. Replace `egui` below with `raw`, `none`, `gpui`, `slint` or
`iced` to select another client.

```sh
cargo run --release --locked --manifest-path clients/desktop-egui/Cargo.toml
cargo tree --locked --manifest-path clients/desktop-egui/Cargo.toml -e normal,build
cargo tree --locked --manifest-path clients/desktop-egui/Cargo.toml -i wgpu@31.0.1
```

Use the active version from `python3 benchmarks/compare.py controlled --check`
in the last command. Cargo can ask for a version when another release of
wgpu is present in the lockfile, even if that release is inactive.

Each client depends on [desktop-core](../desktop-core/Cargo.toml) by path.
The manifests below show which additional dependencies each client declares.

| Manifest | Direct UI dependencies |
| --- | --- |
| [none](../../clients/desktop-none/Cargo.toml) | None |
| [raw](../../clients/desktop-raw/Cargo.toml) | `font8x8` |
| [GPUI](../../clients/desktop-gpui/Cargo.toml) | `gpui`, `font8x8` |
| [egui](../../clients/desktop-egui/Cargo.toml) | `dream-soft-render` with the `egui` feature |
| [Slint](../../clients/desktop-slint/Cargo.toml) | `slint` with the software renderer |
| [Iced](../../clients/desktop-iced/Cargo.toml) | `iced_runtime`, `iced_widget`, `iced_renderer`, `tiny-skia` |

The root launcher reuses each panel library as a path dependency. Cargo
resolves these libraries against the lockfile of the workspace being built.
When changing an adapter's dependency requirements, check both its
standalone lockfile and the launcher's. Changes to the shared dependencies
can affect all seven lockfiles.

## Platform prerequisites

On Linux use a Wayland or X11 desktop, Vulkan or OpenGL drivers and system
fonts. See the [native workflow](../../.github/workflows/native.yml) for
Ubuntu build packages. Use Xcode on macOS or MSVC Build Tools with the
Windows SDK on Windows.

For a deep Windows checkout, set a short Cargo output path in PowerShell
before building. This avoids linker errors when a generated DLL path is too long.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'bellwake-target'
```

The panels below show raw, egui, GPUI, Iced and Slint output on Linux,
from left to right. Raw and GPUI share the same bitmap font.

![Timer and pause menu panels for raw, egui, GPUI, Iced and Slint](../../docs/desktop-ui.png)

## Controls

- Move with A/D or Left/Right. Jump with Space, W or Up. Press R to restart.
- For one-pointer play, press the left or right third of the game to jump
  and keep holding to steer. Release on landing, then press again. The
  middle third jumps straight up. Tap the game after finishing to restart.
- In every mode except `none`, click or tap **Pause**, or press P or Escape. Use
  the arrow keys Up/Down or Tab to select **Resume** or **Restart** and
  Enter or Space to confirm. P or Escape resumes immediately.
- Switching windows pauses play and clears held keys. A menu stays open
  when you return. The window title shows the run time and service status.

Set `BELLWAKE_SERVER` to the HTTP(S) server base URL for one background
capability check at startup. The game works offline.

## Where the work happens

[Client](../desktop-core/src/lib.rs) handles controls, clocks, menu selection and replay.
[Screen::draw](../desktop-core/src/winit.rs) uploads the shared 480×270 game image into a
persistent texture. The [shader](../desktop-core/src/pixels.wgsl) draws that texture with
nearest-neighbor sampling. All modes use this path.

A [PanelRenderer](../desktop-core/src/ui.rs) receives only timer and selection state.
It returns a 224×44 timer panel or a 320×216 menu in RGBA. wgpu updates
the corresponding texture when that state changes, normally ten times per
simulated second during a run. It draws the cached panel with one additional
triangle in the same render pass. The viewport also maps mouse and touch
coordinates through letterboxing. Only winit dispatches input.

| Adapter | How it draws a panel |
| --- | --- |
| [Raw (default)](../../clients/desktop-raw/src/lib.rs) | Hand-written Rust fills rectangles and bitmap glyphs in a reusable RGBA buffer. The shared wgpu pass draws the panel. |
| [GPUI](../../clients/desktop-gpui/src/lib.rs) | Headless GPUI layout with bitmap labels. The adapter fills the solid quads from GPUI's `test-support` API into the panel. This experimental dependency may need changes on GPUI upgrades. |
| [egui](../../clients/desktop-egui/src/lib.rs) | egui widgets rasterized by `dream-soft-render` 2, using its bundled egui 0.37 API. |
| [Slint](../../clients/desktop-slint/src/lib.rs) | Declarative components on a [MinimalSoftwareWindow](https://docs.slint.dev/latest/docs/rust/slint/platform/software_renderer/struct.MinimalSoftwareWindow). See [Slint licensing](https://slint.dev/pricing) before distribution. |
| [Iced](../../clients/desktop-iced/src/lib.rs) | Iced widgets, a retained layout cache and the tiny-skia renderer. The panel's BGRA channels are swapped on updates. |

Compare `raw` with a toolkit to measure the cost of drawing equivalent
controls. Compare `raw` with `none` to measure the cost of adding the overlay.
These measurements cover the specific offscreen adapters. Fonts, layout
engines and rasterizers differ. The native GPU backends and event loops of
the UI frameworks are outside this comparison.

## Comparing presentation costs

Run [the comparison script](../../benchmarks/compare.py) from the repository
root with Python 3.11 or later and stable Rust. On Windows, use `python` if
that is the name of your interpreter.

```sh
python3 benchmarks/compare.py controlled --check
python3 benchmarks/compare.py controlled --verify-only
python3 benchmarks/compare.py controlled --frames 480 --runs 3
python3 benchmarks/compare.py independent --clients raw egui --clean --audit
```

- **Controlled** uses one host toolchain and environment. It checks each
  client against standalone `raw`, even when the selected subset omits it.
  It stops on differences in the shared crate paths, Cargo profile or active
  versions, sources and features of winit, wgpu, wgpu-core, wgpu-hal,
  wgpu-types and naga. Other dependency differences remain visible in the
  report. For an additional same-binary comparison, run the launcher with
  `--all-features -- --ui NAME --bench 480` for each mode.
- **Independent** reports the same differences and allows the run to
  continue with each workspace's own settings. Treat the results as a
  comparison of the complete executables. Both modes build with `--locked`.
- **`--check`** inspects dependencies only. Counts include active external
  normal and build dependencies for the host, once per name and version.
  The locked count includes inactive packages, such as dependencies for
  other platforms. The JSON lists these separately under `inactive`.
  It also lists added and removed packages relative to raw, duplicate
  versions, feature changes, declared licenses and any missing license
  expressions. **`--audit`** adds vulnerability and warning details from
  [cargo-audit](../../docs/dependency-security.md) for each entire lockfile,
  including inactive dependencies. Use the security script to enforce policy.
- **`--verify-only`** builds and checks the executable without a display.
  CI adds `--debug` to reuse test builds. Before timing, each executable
  must finish at tick 167, reset, agree on the hash of all 240 game frames
  and produce 30 changing, opaque panels per replay (zero for `none`).
- **`--clean`** times an offline release build after fetching packages,
  then forces a rebuild of just the entry point with its dependencies warm.
  It uses fresh temporary directories, disables Rust compiler wrappers and
  keeps the first executable for timing. The rebuild changes an unused cfg
  flag. This measures recompilation and linking of the binary while the
  shared library stays unchanged. OS file caches can still be warm. Ordinary runs
  reuse `CARGO_TARGET_DIR` or `target/desktop` and omit build timings.

Timing results go to `target/benchmarks/controlled.json` or
`target/benchmarks/independent.json`. Shorter checks add `-check` or
`-verify` to the filename. Pass `--output PATH` to keep a
specific run. The report includes individual samples and their medians.
All builds and replay checks finish before timing begins. Use a visible
display with a fixed refresh rate and power settings. The harness rotates
the starting client each pass and checks the GPU and final surface size.

Each run discards 30 warmup frames and plays the same 240-tick replay in a
loop with one simulated tick per frame. Live input and server discovery are
disabled. After bell contact the UI benchmark shows Resume on ticks 180–209
and Restart on ticks 210–238. The simulation continues under this scripted
menu. Tick 239 resets the run. In interactive play, pausing freezes the run.

The report includes median and p95 intervals between frame callbacks,
whole-process CPU milliseconds per frame, the number of measured panel
updates and mean wall time per panel paint in microseconds. Paint time
excludes uploading and presenting the texture. The frame intervals include
display pacing and scheduling. Startup runs from entering the desktop code
to the first return from queue presentation. It excludes process loading.
Peak resident memory includes initialization and warmup. Windows reports
the peak working set. See [local results](../../docs/performance.md#desktop-presentation).
