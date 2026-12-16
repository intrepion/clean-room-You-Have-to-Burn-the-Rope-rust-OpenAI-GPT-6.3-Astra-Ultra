# Measuring Bellwake

A frame at 60 Hz has 16.67 ms available for the whole application. Start with
the same inputs and compare one change at a time. These are local baselines
from an Apple M1 Pro running aarch64 Linux with Rust 1.100.1 and Node
26.14.0. The standalone desktop results are from 2026-12-16. Earlier
measurements are from 2026-12-15. They describe this host, build and workload.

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

### Standalone clients

Run the [comparison harness](../crates/desktop/README.md#comparing-presentation-costs)
from the repository root. Each client uses its own lockfile.

```sh
python3 benchmarks/compare.py controlled --audit
python3 benchmarks/compare.py independent --clean --verify-only --audit
```

All six release binaries used wgpu 31.0.1 and winit 0.30.13 with matching
graphics features. They finished at tick 167, reset on the last input and
produced the same rolling game-pixel hash (`3757876420`). The display runs
used the GL backend on Wayland with a 1474×1852 surface. Each column below
is the median of three runs with 30 warmup and 480 measured frames each.
The harness rotated the starting client between passes. Each overlay
repainted 60 times per pass.

| Client | p50 (ms) | p95 (ms) | CPU (ms/frame) | Paint (µs/update) | Startup (ms) | Peak RSS (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| none | 8.317 | 9.547 | 0.441 | — | 40.95 | 115.2 |
| raw | 8.317 | 9.389 | 0.485 | 12.89 | 38.64 | 117.0 |
| GPUI | 8.318 | 9.209 | 0.479 | 111.87 | 42.60 | 120.5 |
| egui | 8.312 | 9.318 | 0.491 | 202.10 | 38.41 | 119.8 |
| Slint | 8.321 | 9.452 | 0.451 | 175.76 | 54.73 | 125.2 |
| Iced | 8.314 | 9.284 | 0.477 | 176.14 | 45.90 | 119.5 |

Raw painted the panels fastest on this machine. The longest mean paint
cost, 202.10 µs for egui, applied to only one frame in eight. All median
frame intervals fell within 0.009 ms of each other and include display
pacing. Process CPU ranges overlapped across all six clients. These
measurements give little evidence of a difference in gameplay frame rate.

The **active** count includes external normal and build dependencies for
this target. **Locked** includes all external packages in the client's
lockfile. Each name and version counts once. For example, the Slint
lockfile also contains wgpu 30.0.2, which was inactive on this target.
An adapter can add and remove dependencies at the same time. egui added
29 packages relative to raw and removed the bitmap font library.

| Client | Active | Locked | Executable (MiB) | Clean build (s) | Binary rebuild (s) |
| --- | ---: | ---: | ---: | ---: | ---: |
| none | 150 | 318 | 15.60 | 35.71 | 0.87 |
| raw | 151 | 319 | 15.60 | 37.12 | 0.92 |
| GPUI | 348 | 575 | 25.03 | 69.61 | 1.50 |
| egui | 179 | 347 | 20.26 | 47.51 | 1.09 |
| Slint | 268 | 539 | 23.51 | 55.02 | 1.36 |
| Iced | 206 | 365 | 19.28 | 45.12 | 1.25 |

Each size comes from a fresh release build. Build timings are single
observations with `CARGO_BUILD_JOBS=8` and packages already downloaded.
Each client started with a new target directory and compiler wrappers
disabled. The binary rebuild recompiled and linked the executable with
its dependencies cached. Small differences between builds can come from
OS caching, background activity or thermal conditions.

### Earlier combined launcher with a raw overlay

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
