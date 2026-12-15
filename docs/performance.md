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

### Default raw UI and four frameworks

The [six-mode comparison](../crates/desktop/README.md#comparing-presentation-costs)
used one all-features release binary on Wayland on the M1 Pro described
above. Each run discarded 30 warmup frames and measured 480 frames.
Every overlay painted 60 times per run. Explicit `--ui none` painted zero
panels. The table gives the median of three runs per mode with the order
varied between passes. Paint is the mean time per changed panel within a
run and excludes texture upload and presentation.

| Mode | Median interval (ms) | p95 interval (ms) | Process CPU (ms/frame) | Mean paint (µs) |
| --- | ---: | ---: | ---: | ---: |
| `none` | 8.313 | 9.300 | 0.383 | — |
| `raw` (default) | 8.314 | 8.969 | 0.380 | 12.39 |
| `gpui` | 8.311 | 9.229 | 0.390 | 113.59 |
| `egui` | 8.303 | 9.177 | 0.397 | 194.47 |
| `slint` | 8.309 | 9.257 | 0.397 | 159.15 |
| `iced` | 8.309 | 9.248 | 0.392 | 169.09 |

Raw and GPUI use the same bitmap font. Their timer, hover and two menu
selection samples produced identical RGBA bytes. Raw spent less time
painting changed panels. Median frame intervals stayed within 0.011 ms
across all six modes. Process CPU ranges overlapped for `none`
(0.366–0.407 ms/frame) and `raw` (0.374–0.402 ms/frame). These results
cover the offscreen adapters on this host. The intervals include display
pacing and scheduling. They do not measure GPU execution time or input latency.

### Earlier comparison before the raw UI

The earlier five-mode comparison used `--bench 480` on Wayland.
All five modes shared the release build at
`822a778`, the same winit window setup and the same wgpu render pass.
Each run discarded 30 warmup frames. The four UI modes each repainted 60
panels over 480 measured frames. The tests check
the underlying gameplay pixels against the bare mode throughout the replay.

Each column below is the median of three runs with the order varied between
passes. Intervals and process CPU are in milliseconds per frame. The last
column measures microseconds per changed panel, before upload.

| wgpu mode | Median interval | p95 interval | Process CPU | Mean paint (μs) |
| --- | ---: | ---: | ---: | ---: |
| Bare | 8.355 | 11.127 | 1.028 | — |
| GPUI | 8.362 | 11.247 | 1.206 | 229.75 |
| egui | 8.370 | 11.710 | 1.266 | 437.11 |
| Slint | 8.346 | 11.078 | 1.095 | 286.48 |
| Iced | 8.366 | 11.537 | 1.212 | 433.12 |

All five p95 intervals were under 16.67 ms here. Differences in median
frame interval were under 0.03 ms and process CPU ranges overlapped. For
example, bare wgpu ranged from 0.991 to 1.213 ms and wgpu with GPUI from
1.132 to 1.220 ms. Recheck on the target device before choosing an adapter.
The measurements include scheduling and display pacing. They exclude
startup and do not measure GPU execution time or input latency.

### Previous GPUI window

For context, we also rebuilt the separate GPUI executable from `2c26bbe`
and interleaved three 480-frame runs on the same display. It presented
the entire game through a new GPUI image each frame. Its median interval
was 40.027 ms, p95 was 46.647 ms and CPU was 3.082 ms per frame. Earlier
runs of that design on this host recorded 8.366–8.409 ms median intervals
and 1.691–1.709 ms of CPU per frame.

A further 480-frame check after the timer and keyboard fixes reproduced the
faster pacing of the previous client. The numbers below are single runs,
separate from the three-pass comparison.

| Mode | Median interval (ms) | p95 interval (ms) | Process CPU (ms/frame) |
| --- | ---: | ---: | ---: |
| Bare wgpu | 8.322 | 9.100 | 0.416 |
| wgpu with GPUI panels | 8.316 | 9.146 | 0.365 |
| Previous full-frame GPUI | 8.313 | 9.205 | 0.616 |

The new GPUI adapter used less process CPU than the previous window in
both sets of measurements. The large variation in frame intervals for
the previous window remains unexplained. The two clients differ in window
management, image upload and presentation, so these results cannot isolate
the cost of any one change or establish a consistent frame rate gain.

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
