# Bellwake desktop

Build from the repository root with stable Rust and a native compiler toolchain.
The default window uses winit and raw wgpu. GPUI is a separate executable
with its own platform renderer. Both use the same Rust game and controls.

```sh
cargo run --release -p bellwake-desktop
cargo run --release -p bellwake-desktop --no-default-features --features gpui --bin bellwake-gpui
```

Move with A/D or Left/Right. Jump with Space, W or Up. Press R to restart.
For one-pointer play, press the left or right third of the window to jump
and keep holding to steer. Release on landing, then press again. Tap the
middle third to jump straight up and tap anywhere after finishing to restart.
The winit client handles native touch. GPUI uses primary mouse events,
including taps translated to mouse events by the OS.

The window title shows run time and service status. Switching windows pauses
play and clears held keys. Set `BELLWAKE_SERVER` to the HTTP(S) server base URL
for a single background capability check at startup. An absent or unreachable
server leaves the game playable offline.

On Linux use a Wayland or X11 desktop and Vulkan or OpenGL drivers. GPUI
also needs the development libraries for fontconfig, X11, XCB, Wayland,
and xkbcommon including its X11 bindings. Use Xcode on macOS or MSVC Build
Tools with the Windows SDK on Windows. The optional GPUI build compiles
Metal shaders at runtime on macOS.

## Comparing presentation costs

Run each command separately on a visible display at the same window size,
refresh rate and power settings. Let builds and other heavy jobs finish
before recording results. Repeat and alternate the order across runs.

```sh
cargo build --release -p bellwake-desktop --all-features --bins
cargo run --release -p bellwake-desktop --all-features --bin bellwake -- --bench 1200
cargo run --release -p bellwake-desktop --all-features --bin bellwake-gpui -- --bench 1200
```

Each executable discards 30 warm-up frames, then plays the same 240-tick
input sequence on a loop, one simulated tick per frame. Keyboard and server
input are disabled for the replay. After the requested number of intervals
it exits and prints the median and 95th percentile of time between frame
callbacks in milliseconds, plus whole-process CPU milliseconds per frame.

Frame intervals include display pacing and scheduling. They measure neither
GPU execution time nor input latency. The raw wgpu path reuses a texture
and draws one triangle with nearest-neighbor sampling. GPUI receives a new
BGRA image per frame and manages scaling and its sprite atlas. The comparison
includes those differences in how each window presents the same pixels.
