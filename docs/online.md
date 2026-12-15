# Optional capabilities

Play starts locally. A configured client sends one background
`GetCapabilities` request at launch. The status reflects that response.
It stays local or offline for an absent server, failed request or unknown API
version. Version 1 has no enabled online features. The installation ID is
public, and clients send no player identity, input history or results.

The [schema](../crates/server/proto/bellwake/v1/game.proto) and
[server instructions](../crates/server/README.md) cover both the JSON and
Protobuf wire formats. The status is a startup check. Restart the client or
reload the page to retry after bringing up the server.

## Trying discovery

With Rust, Node 26 and the web dependencies installed, start the server
from the repository root.

```sh
BELLWAKE_ORIGIN=http://127.0.0.1:4321 cargo run -p bellwake-server
```

In another terminal start the web client, then open
[127.0.0.1:4321](http://127.0.0.1:4321).

```sh
cd web
PUBLIC_BELLWAKE_SERVER=http://127.0.0.1:8080 npm run dev -- --host 127.0.0.1
```

Astro embeds this public URL during a production build. Match the origin
exactly, including the port. For desktop set `BELLWAKE_SERVER` before launch.
Use an HTTPS URL in the [iOS scheme](../ios/README.md) or
[Android build](../android/README.md). A phone's loopback address refers to
the phone itself.

## Adding features later

Introduce each feature behind a new capability and show it only when both
client and server support it. Keep the local simulation independent of remote
calls. The following decisions remain open.

| Feature | First design questions |
| --- | --- |
| Saves | How should a versioned snapshot identify its owner and handle conflicting revisions after offline play? |
| Speedrun leaderboard | Which rules version and input log can the server replay? How will it validate elapsed time and reject invalid submissions? |
| Multiplayer | Which simulation owns each tick, and how should clients resolve late input or a disconnect? |
| Voice | How should players opt in, mute, block and leave? Keep audio transport and permissions separate from game state. |

A local finish time is a practice result. A public ranking needs its own
validation, especially for focus loss or delayed frames.
