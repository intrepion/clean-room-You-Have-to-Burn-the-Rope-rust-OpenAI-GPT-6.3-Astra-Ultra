# Measuring Bellwake

A frame at 60 Hz has 16.67 ms available for the whole application. Start with
the same inputs and compare one change at a time. These are local baselines
from an Apple M1 Pro running aarch64 Linux on 2026-12-15 with Rust 1.100.1
and Node 26.14.0. They describe this host, build and workload.

## Simulation and pixels

```sh
rustup target add wasm32-unknown-unknown
cd web
npm ci
npm run bench
```

The [native runner](../crates/game/examples/replay.rs) supplies the inputs for
the [Node runner](../web/compare.mjs). Both play 240 ticks at 16,667 μs each.
Before timing either implementation, its runner checks the finish time,
restart and a rolling hash over every RGBA frame. The comparison fails on
diverging output. Each runner then discards five warmups and measures 31
replays. The number below is the median of the per-replay mean frame costs.
It includes drawing the scene into memory. It excludes browser layout,
canvas updates, GPU presentation and startup.

| Build | Time per simulated and drawn frame |
| --- | ---: |
| Native Rust release | 56.1 μs |
| Rust WebAssembly, size-optimized, Node | 61.9 μs |
| Rust WebAssembly, optimization level 3, Node | 52.8 μs |

The default Wasm module measured 45,585 bytes, or 19,946 bytes with gzip.
Level 3 needed 112,393 bytes, or 31,455 with gzip. We chose the smaller
build because both fit the frame budget comfortably on this host. The
JavaScript, HTML, CSS and fonts are separate. To compare optimizations,
change the Wasm profile and rerun `npm run bench`. For example, set
`CARGO_PROFILE_WASM_OPT_LEVEL=3` for a speed-oriented build. Run the
default command again to restore the normal web artifact.

## Desktop presentation

Follow the [desktop commands](../crates/desktop/README.md#comparing-presentation-costs)
with `--bench 480` on both release executables. The same replay feeds
each renderer. Timings below are in milliseconds, in execution order,
on Wayland with 30 warmup frames per run.

| Window | Median interval | p95 interval | Process CPU per frame |
| --- | ---: | ---: | ---: |
| winit + wgpu | 8.367 | 11.897 | 1.158 |
| GPUI | 8.366 | 11.795 | 1.691 |
| GPUI | 8.409 | 12.130 | 1.709 |
| winit + wgpu | 8.396 | 11.853 | 1.180 |

Both windows were display paced. The wgpu client used less process CPU here,
so it remains the default. Compare at the same window size and display
refresh rate. Measurements include driver and scheduler effects. They do
not measure input latency, GPU time or frame pacing on another OS. To try
another desktop library, drive the shared `Client::begin_frame` loop and
present `Game::frame()` once per callback.

## Optional server

```sh
cargo bench -p bellwake-server --bench alternatives
```

See the [server measurements](../crates/server/README.md#compare-rust-packages)
for the six Criterion comparisons, confidence intervals and instructions
for adding another Tower route or storage engine. Direct Tower dispatch and
redb were faster for the isolated calls. Axum supplies routing and CORS,
and SQLite reads the installation ID once at startup. Neither operation
is on the path that produces a gameplay frame.
