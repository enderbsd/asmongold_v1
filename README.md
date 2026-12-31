# asmongold_v1

Tic-tac-toe in Rust (macroquad) against a game server. A hello world for the build-and-ship pipeline of
[Asmongold's AI Game Jam](https://joinaigamejam.com/#/rules): Nix dev shell, Bazel, make,
Docker, GitHub Actions, and butler to [itch.io](https://enderbsd.itch.io/asmongold-v1).
Throwaway: the jam entry starts fresh as `_v2` on January 1, 2027.

```
make                    # list targets
make check              # rustfmt, clippy pedantic, tests
make servers-up         # the game server in Docker on 127.0.0.1:8001
make web-up             # the release ZIP's page on http://127.0.0.1:8000
make client-run         # or play natively
make servers-off web-off
make release-zip        # the release ZIP in dist/, checked against the jam's and itch.io's rules
```

Requirements: Nix with flakes (`make` enters the dev shell itself, and Bazel downloads every
toolchain, `MODULE.bazel`), and Docker for the `-up` targets.

## How it plays

The server holds the game and plays the CPU; the client draws the state it is sent and sends
the player's clicks, over a WebSocket (JSON text frames, `src/shared/protocol`). With no server
the client says so and plays nothing. Each connection plays its own games; two players
sharing one game is next.

## Layout

| Path | What |
|---|---|
| `src/apps/client` | the client (macroquad), its page, and the release ZIP target |
| `src/apps/server` | the game server (tokio, tokio-tungstenite) |
| `src/engine/rules` | the rules and a perfect opponent |
| `src/shared/protocol` | the messages |
| `src/shared/net` | the client's connection: tungstenite natively, quad-net in the browser |
| `tests/unit` | tests in `make check`, including whole games over a loopback WebSocket |
| `tests/check` | checks against a running server (`make check-servers`, the end of `servers-up`) |
| `tests/support` | what the tests share |
| `tools/jamzip` | packs the ZIP reproducibly; checks any ZIP against the rules |
| `tools/serve` | serves a ZIP's files on localhost |
| `infrastructure/` | the servers' Docker image |
| `bazel/` | platforms, the Windows C toolchain, bazelrc |

## The upload

`dist/tictactoe.zip`: `index.html`, the wasm and its JS at the root (itch.io plays it in the
browser), plus `tictactoe.exe` for Windows. Pushing a `v*` tag makes CI run `make release-publish`
(`butler push` to `enderbsd/asmongold-v1:web`, with the `BUTLER_API_KEY` repository secret). The
itch.io page can't play until a server is hosted where it can reach it (`wss://`).
