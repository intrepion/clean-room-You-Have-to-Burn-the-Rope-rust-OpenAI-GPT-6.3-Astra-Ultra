# Bellwake discovery server

The game works with this process stopped. The only RPC advertises API version 1
and a public installation ID. Saves, leaderboards, multiplayer and voice chat
are reserved for future work. Clients should treat an omitted or empty
`enabledFeatures` list, an unknown version or a failed request as no online features.

## Run

From the repo root, use stable Rust and a C toolchain for bundled SQLite.
The build script compiles [the schema](proto/bellwake/v1/game.proto) with
[protox](https://docs.rs/protox/) and [Connect for Rust](https://connectrpc.com/docs/rust/getting-started/).
There is no separate Protobuf compiler to install.

```sh
cargo run --release -p bellwake-server
```

| Variable | Default | Purpose |
| --- | --- | --- |
| `BELLWAKE_BIND` | `127.0.0.1:8080` | Listening address |
| `BELLWAKE_DB` | `bellwake.sqlite` | SQLite file relative to the working directory |
| `BELLWAKE_ORIGIN` | Unset | Single allowed browser origin, e.g. `http://localhost:4321` |

The server loads a single random ID from SQLite at startup, creating it once
per database. It closes the connection before accepting requests. The ID can
be shared publicly and has no authentication role. The local listener uses
plain HTTP. Configure HTTPS at a reverse proxy for a hosted client.

Run this [Connect unary request](https://connectrpc.com/docs/protocol/) from a second terminal.

```sh
curl --fail --header 'Content-Type: application/json' \
  --header 'Connect-Protocol-Version: 1' --data '{}' \
  http://127.0.0.1:8080/bellwake.v1.GameService/GetCapabilities
```

The response looks like `{"apiVersion":1,"serverId":"91b0a7ec169bbd4a95375931e8faf1a0"}`.
Binary clients use `application/proto` with an empty request body.

## Compare Rust packages

```sh
cargo test -p bellwake-server --all-targets
cargo bench -p bellwake-server --bench alternatives -- --save-baseline before
# After changing a dependency or implementation, compare with the same machine and flags.
cargo bench -p bellwake-server --bench alternatives -- --baseline before
```

[The Criterion benchmark](benches/alternatives.rs) checks each result before
timing it. Use `-- --test` for a quick check or pass `-- discovery` or
`-- identity` to time one group. Keep build flags, hardware, power mode and
background activity consistent for comparisons.

- **Discovery** builds a request, clones the service, runs it on one Tokio
  thread and collects the response body. Axum and direct Tower use the same
  generated Connect handler. HTTP sockets, CORS, TLS and client decoding are
  outside the measurement. Pass another Tower service to `bench_route` to
  compare the same JSON and binary calls.
- **Identity** reads one indexed key as an owned string in a fresh read
  transaction from each open database. SQLite reuses its prepared statement.
  redb opens its table per transaction. Setup, writes and database open times
  are outside the measurement. Both files use the system temporary directory.
  Set `TMPDIR` on Unix to select a filesystem. For another storage library,
  seed the same ID under key 1, assert the read result and time the equivalent lookup.

## Initial local measurements

On 2026-12-15, one optimized run on an Apple M1 Pro running Linux AArch64
used Rust 1.100.1, one performance core and a Btrfs temporary directory.
Other builds were active on the host. The table gives Criterion estimates
and 95% confidence intervals for this run. Repeat on target hardware before
making deployment choices.

```sh
mkdir -p target/bench-tmp
TMPDIR="$PWD/target/bench-tmp" taskset -c 9 cargo bench -p bellwake-server \
  --bench alternatives -- --sample-size 30 --warm-up-time 1 --measurement-time 3
```

On Linux, substitute a suitable core for `9`. Omit `taskset -c 9` on other platforms.

| Workload | Estimate (µs) | Interval (µs) |
| --- | ---: | ---: |
| Axum + Connect, JSON | 1.487 | 1.469–1.513 |
| Axum + Connect, Protobuf | 1.408 | 1.397–1.421 |
| Direct Tower + Connect, JSON | 1.204 | 1.198–1.211 |
| Direct Tower + Connect, Protobuf | 1.127 | 1.124–1.128 |
| SQLite via rusqlite, warm read | 2.757 | 2.749–2.769 |
| redb, warm read | 0.414 | 0.412–0.418 |

Direct dispatch saved about 0.28 µs per call in this run. The default server
keeps Axum for HTTP routing and browser middleware. SQLite is read only at
startup. A warm single-key lookup does not establish the cost of future
leaderboard queries, durable writes or concurrent clients.
