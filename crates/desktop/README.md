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

[Client](src/lib.rs) handles controls, clocks, menu selection and replay.
[Screen::draw](src/winit.rs) uploads the shared 480×270 game image into a
persistent texture. The [shader](src/pixels.wgsl) draws that texture with
nearest-neighbor sampling. All modes use this path.

A [PanelRenderer](src/ui/mod.rs) receives only timer and selection state.
It returns a 224×44 timer panel or a 320×216 menu in RGBA. wgpu updates
the corresponding texture when that state changes, normally ten times per
simulated second during a run. It draws the cached panel with one additional
triangle in the same render pass. The viewport also maps mouse and touch
coordinates through letterboxing. Only winit dispatches input.

| Adapter | How it draws a panel |
| --- | --- |
| [Raw (default)](src/ui/raw.rs) | Hand-written Rust fills rectangles and bitmap glyphs in a reusable RGBA buffer. The shared wgpu pass draws the panel. |
| [GPUI](src/ui/gpui.rs) | Headless GPUI layout with bitmap labels. The adapter fills the solid quads from GPUI's `test-support` API into the panel. This experimental dependency may need changes on GPUI upgrades. |
| [egui](src/ui/egui.rs) | egui widgets rasterized by `dream-soft-render` 2, using its bundled egui 0.37 API. |
| [Slint](src/ui/slint.rs) | Declarative components on a [MinimalSoftwareWindow](https://docs.slint.dev/latest/docs/rust/slint/platform/software_renderer/struct.MinimalSoftwareWindow). See [Slint licensing](https://slint.dev/pricing) before distribution. |
| [Iced](src/ui/iced.rs) | Iced widgets, a retained layout cache and the tiny-skia renderer. The panel's BGRA channels are swapped on updates. |

Compare `raw` with a toolkit to measure the cost of drawing equivalent
controls. Compare `raw` with `none` to measure the cost of adding the overlay.
These measurements cover the specific offscreen adapters. Fonts, layout
engines and rasterizers differ. The native GPU backends and event loops of
the UI frameworks are outside this comparison.

## Comparing presentation costs

Build once, then run on a visible display at the same window size, refresh
rate and power settings. Let builds finish before recording results. Repeat
in different orders.

```sh
cargo build --release --locked -p bellwake-desktop --all-features
for ui in none raw gpui egui slint iced; do
  cargo run --release --locked -p bellwake-desktop --all-features -- --ui "$ui" --bench 480
done
```

Each run discards 30 warmup frames and plays the same 240-tick replay in a
loop with one simulated tick per frame. Live input and server discovery are
disabled. After bell contact the UI benchmark shows Resume on ticks 180–209
and Restart on ticks 210–238. The simulation continues under this scripted
menu. Tick 239 resets the run. In interactive play, pausing freezes the run.

The report includes median and p95 intervals between frame callbacks,
whole-process CPU milliseconds per frame, the number of measured panel
updates and mean wall time per panel paint in microseconds. Paint time
excludes uploading and presenting the texture. The frame intervals include
display pacing and scheduling. See [local results](../../docs/performance.md#desktop-presentation).
