# asmongold_v1

Tic-tac-toe in Rust (macroquad). A hello world for the build-and-ship pipeline of
[Asmongold's AI Game Jam](https://joinaigamejam.com/#/rules): Nix dev shell, Bazel, make,
GitHub Actions, and butler to [itch.io](https://enderbsd.itch.io/asmongold-v1).
Throwaway: the jam entry starts fresh as `_v2` on January 1, 2027.

```
make          # list targets
make check    # rustfmt, clippy pedantic, tests
make run      # play natively
make serve    # play the release ZIP in the browser on http://localhost:8000
make zip      # the release ZIP in dist/, checked against the jam's and itch.io's rules
```

The only requirement is Nix with flakes: `make` enters the dev shell itself, and Bazel
downloads every toolchain (`MODULE.bazel`).

## Layout

| Path | What |
|---|---|
| `src/rules` | the rules and a perfect opponent (library) |
| `src/game` | the game (macroquad), its page, and the release ZIP target |
| `tests/rules` | the rules' tests |
| `tools/jamzip` | packs the ZIP reproducibly; checks any ZIP against the rules |
| `tools/serve` | serves a ZIP's files on localhost |
| `bazel/` | platforms, the Windows C toolchain, bazelrc |

## The upload

`dist/tictactoe.zip`: `index.html`, the wasm and its JS loader at the root (itch.io plays it
in the browser), plus `tictactoe.exe` for Windows. Pushing a `v*` tag makes CI run
`butler push` to `enderbsd/asmongold-v1:web`, using the `BUTLER_API_KEY` repository secret.
