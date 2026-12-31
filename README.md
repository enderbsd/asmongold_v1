# asmongold_v1

Tic-tac-toe in Rust (macroquad). A hello world for the build-and-ship pipeline of
[Asmongold's AI Game Jam](https://joinaigamejam.com/#/rules): Nix dev shell, Makefile,
GitHub Actions, and butler to [itch.io](https://enderbsd.itch.io/asmongold-v1).
Throwaway: the jam entry starts fresh as `_v2` on January 1, 2027.

```
make          # list targets
make run      # play natively
make serve    # browser build on http://localhost:8000
make ci       # lint, test, build the zip, check it against the jam's limits
```

`make` enters the flake's dev shell itself, so the only requirement is Nix with flakes.

## The upload

`dist/tictactoe.zip` is the jam's single upload: `index.html`, the wasm and its JS
loader at the root (itch.io plays it in the browser), plus `tictactoe.exe` for Windows.
`scripts/check_zip.py` enforces the jam's ZIP rules and itch.io's HTML5 limits, prints the
headroom against each, and the SHA-256.

Pushing a `v*` tag makes CI run `butler push` to `enderbsd/asmongold-v1:web`, using the
`BUTLER_API_KEY` repository secret.
