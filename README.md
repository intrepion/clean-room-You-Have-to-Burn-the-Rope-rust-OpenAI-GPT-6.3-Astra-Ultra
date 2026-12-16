# Bellwake

**[Play Bellwake on GitHub Pages](https://intrepion.github.io/clean-room-You-Have-to-Burn-the-Rope-rust-OpenAI-GPT-6.3-Astra-Ultra/)**

Climb five floating islands and jump into the bronze bell to wake a sleeping
sky whale. Bellwake is an original, single-room pixel platformer. It uses
one Rust simulation and renderer across web, desktop, iOS and Android.
All play and timing work without a game server.

![The keeper at the first island, a sleeping blue sky whale and a bell above the clouds](docs/bellwake.png)

## Play in a browser

Use [stable Rust](https://rustup.rs/), [Node.js 26 LTS](https://nodejs.org/en/about/previous-releases)
and npm. From the repo root run the following.

```sh
rustup target add wasm32-unknown-unknown
cd web
npm ci
npm run dev
```

Open [localhost:4321](http://localhost:4321). Start moving to begin the
clock. A fall sends the keeper back to the starting island and the clock
keeps running. Losing focus pauses play. The clock stops when the bell rings.

| Action | Keyboard | Touch |
| --- | --- | --- |
| Move | ← / → or A / D | Hold an arrow |
| Jump | Space, W or ↑ | Tap Jump |
| Restart | R | Restart |

On the web, use P to pause, M for sound and F for fullscreen where supported.
For a static site run `npm run build` and serve `web/dist/` at the site
root over HTTP. The Astro scripts compile the Wasm module before each
build or dev launch. Restart the dev command after Rust changes.

The [Pages workflow](.github/workflows/pages.yml) tests the browser game
under the repository path and publishes `web/dist/` after web or shared game
changes reach `main`. The hosted game runs locally in your browser with
the optional server disabled. To test a subdirectory build locally, run
`BELLWAKE_BASE=/example/ npm test` from `web/`.

## Run locally on other platforms

Run the Cargo commands from the repository root.

| Platform | Start here |
| --- | --- |
| [Windows, macOS, Linux](crates/desktop/README.md) | `cargo run --release -p bellwake-desktop` |
| [wgpu with GPUI, egui, Slint or Iced](crates/desktop/README.md) | `cargo run --release -p bellwake-desktop --all-features -- --ui gpui` |
| [iOS with Swift and Metal](ios/README.md) | On an Apple silicon Mac run `ios/prepare.sh` and open the generated Xcode project |
| [Android with Kotlin](android/README.md) | Install the SDK, NDK and Rust targets, then run `./gradlew assembleDebug` in `android/` |

Every desktop mode uses wgpu for gameplay. The default (`--ui raw`) draws
the timer and pause menu without a UI framework. Press P or Escape to
pause and resume. Use `--ui none` to play without an overlay. With
`--all-features`, choose `--ui gpui`, `--ui egui`, `--ui slint` or `--ui iced`
to draw the same controls with a framework.

Each [standalone desktop client](clients/) has its own Cargo workspace and
lockfile. The commands below run just GPUI, compare the six dependency
graphs, then [benchmark all six executables](crates/desktop/README.md#comparing-presentation-costs)
on a visible display. The comparison script requires Python 3.11 or newer.

```sh
cargo run --release --locked --manifest-path clients/desktop-gpui/Cargo.toml
python3 benchmarks/compare.py controlled --check
python3 benchmarks/compare.py controlled
```

## Optional server

`cargo run -p bellwake-server` starts Axum and ConnectRPC at
`127.0.0.1:8080`. SQLite stores a public installation ID.
[Opt in to discovery](docs/online.md) on each client. Saves, speedrun
leaderboards, multiplayer and voice chat are future work.

## Dependency security

[Install the scanners and enable the pre-push hook](docs/dependency-security.md)
once per clone. Run `./scripts/check-dependencies.sh` to check npm and Cargo
locally. GitHub runs **Dependency audit** on pushes, pull requests and daily.
Push a topic branch so the required check can pass before merging into `main`.

## Test and compare

The [quality guide](docs/quality.md) lists coverage by component, open gaps
and how to reproduce the pull request checks. The suite includes generated
gameplay inputs, visual baselines, mutation testing and native/Wasm
performance comparisons against the base revision.

For a quick check of the simulation and rendered frames, run
`cargo test --locked -p bellwake-game`. The broader checks follow.

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo test --locked --workspace --all-targets --all-features
python3 -B -m unittest discover -s benchmarks
python3 benchmarks/compare.py controlled --verify-only
cd web
npm ci
npx playwright install chromium
npm run check
npm test
npm run bench
```

The root all-features build includes every desktop UI and needs the
[platform prerequisites](crates/desktop/README.md). Browser tests can use
`CHROMIUM` to select an existing executable. See the platform guides for
Swift and Kotlin host checks.

[Performance results and benchmark recipes](docs/performance.md) cover
native and Wasm frames, desktop UI modes, Connect dispatch and two
storage engines. The [release scope](docs/bellwake.md),
[glossary](GLOSSARY.md) and [decisions](docs/adr/) describe the game and
architecture.

The implementation and procedural pixel art are original and released
under the [MIT license](LICENSE). The site bundles Pixelify Sans and Space
Grotesk with their SIL Open Font Licenses.
