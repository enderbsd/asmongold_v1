# Asmongold v1 · Range 04

A standalone Rust FPS test range for evaluating Bevy and Rapier. This is a disposable
engineering prototype, separate from the jam entry. It has no login, game server or remote assets.

## Run

From this directory on x86-64 Linux with Nix and flakes enabled, run `make client-run`.
The Makefile enters the pinned dev shell. The first build downloads compilers and builds Bevy.
The native client needs X11 and a graphics driver.

| Action | Control |
| --- | --- |
| Capture mouse, start or resume | Left click |
| Move, sprint, jump | WASD, left Shift, Space |
| Aim, fire | Mouse, hold left button |
| Reload | R, or empty the magazine |
| Pause and release mouse | Esc |
| Reset the drill and return to spawn | Enter |

Clear all eight orange plates. The clock stops on the last hit. The best time is kept
until the app closes. Look around the range if a plate is outside the starting view.

## Verification and delivery

- `make check` runs rustfmt, Clippy and the tests in `tests/unit`.
- `make release-zip` produces and validates `dist/range.zip`. Extract it on Windows and run
  `range.exe`. The other files are a static WebGL2 export.
- `make web-up` serves that ZIP with Docker at http://127.0.0.1:8000/ for local browser testing.
  Stop it with `make web-off`. The web page needs HTTP because the browser loads a WebAssembly module.
- `make ci` runs the checks and release build. Nothing is uploaded.

The runtime uses Bevy 0.20.1 for input, rendering, UI and audio. Rapier's kinematic controller
moves the player at 120 Hz. The camera interpolates between physics poses, and shots query
the physics world from the rendered eye position. Scene geometry, models and sounds are
generated locally. The range uses a separate camera layer for the rifle.

The prototype reuses this repository’s Nix, Make, Bazel, ZIP validation and publishing
tooling. The WebAssembly build pins the wasm-bindgen CLI to the version in Cargo.lock.
Only tooling may carry over to the jam entry, with reuse disclosed.

Use `make release-inspect ZIP=path` to check another archive. Pushing a `v*` tag
publishes the checked build to `enderbsd/asmongold-v1:web` through GitHub Actions.
