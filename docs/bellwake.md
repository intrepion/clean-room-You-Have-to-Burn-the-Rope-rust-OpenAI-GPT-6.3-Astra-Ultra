# Bellwake release scope

This is the agreed first release for the project. Bellwake is an original
one-room pixel platformer. The artwork, characters, layout, code and the
payoff of waking a sleeping sky whale are original.

- A small keeper climbs floating ruins and jumps into a bronze bell. The
  bell wakes the sky whale. The player can restart immediately.
- Support left, right, jump, restart and touch controls on touch devices.
  Start the clock on movement or jump. Freeze on focus loss. A fall causes
  an immediate respawn without resetting time. Bell contact stops the clock.
- Share a deterministic fixed-step Rust game and pixel renderer across
  Astro with Rust WebAssembly, Rust on Windows, macOS and Linux, Swift on
  iOS and Kotlin on Android. Use current stable or LTS tools where practical.
- Present the desktop game in one winit window with raw wgpu in every mode.
  Draw the timer and pause menu by default with a hand-written overlay
  (`--ui raw`). Compare GPUI, egui, Slint and Iced on the same game frames
  and UI transitions. Keep `--ui none` for the bare wgpu baseline.
  Give each desktop mode its own Cargo workspace and lockfile. Share the
  game, controls, rendering path and benchmark workload across all six.
- Play must work without the game server. Discover capabilities in the
  background when configured, through Rust, Axum, ConnectRPC and SQLite.
  Save sync, speedrun leaderboards, multiplayer and voice are future work.
- Prioritize responsive 60 fps play, deterministic timing and a small Wasm
  download. Compare real Rust package choices using identical workloads,
  record measurements and keep alternatives easy to exercise.

## Agreed test interfaces

Check gameplay through input, time, state and pixels. Exercise client
controls, the Wasm exports and native bridges, including offline behavior.
Check the public RPC and reopening storage. Verify benchmark commands and
equivalent workloads. Keep device and network performance claims scoped to
what was actually run.
