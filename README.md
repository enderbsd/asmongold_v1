# Asmongold v1 · Ring 04

A standalone Rust melee combat prototype for evaluating Bevy and Rapier. This is a disposable
engineering prototype, separate from the jam entry. It has no login, game server or remote assets.

## Run

From this directory on x86-64 Linux with Nix and flakes enabled, run `make client-run`.
The Makefile enters the pinned dev shell. The first build downloads compilers and builds Bevy.
The native client needs X11 and a graphics driver.

| Action | Control |
| --- | --- |
| Capture mouse, start or resume | Left click |
| Move, sprint, jump | WASD, left Shift, Space |
| Turn, punch, guard | Mouse, left click, hold right button |
| Toggle first person, switch shoulders | V, Q |
| Pause and release mouse | Esc |
| Restart the match | Enter |

Win three rounds against a sparring robot. Face it and punch within arm’s reach.
When it draws back a glove, guard or step away. A guard only stops blows from
the front. Each round the robot gets quicker and takes one more hit to defeat.
You recover one health point between rounds. Best time lasts until you close the game.

## Verification and delivery

- `make check` runs rustfmt, Clippy and the tests in `tests/unit`.
- `make release-zip` produces and validates `dist/range.zip`. Extract it on Windows and run
  `range.exe`. The other files are a static WebGL2 export.
- `make web-up` serves that ZIP with Docker at http://127.0.0.1:8000/ for local browser testing.
  Stop it with `make web-off`. The web page needs HTTP because the browser loads a WebAssembly module.
- `make ci` runs the checks and release build. Nothing is uploaded.

The runtime uses Bevy 0.20.1 for input, rendering, UI and audio. Rapier's kinematic controller
moves both fighters at 120 Hz. The default shoulder camera sweeps a sphere against
the arena to avoid clipping. Both views use the same combat rules. The first-person
view draws the gloves on a separate layer. Models and sound effects are generated locally.

The prototype reuses this repository’s Nix, Make, Bazel, ZIP validation and publishing
tooling. The WebAssembly build pins the wasm-bindgen CLI to the version in Cargo.lock.
Only tooling may carry over to the jam entry, with reuse disclosed.

Use `make release-inspect ZIP=path` to check another archive. Pushing a `v*` tag
publishes the checked build to `enderbsd/asmongold-v1:web` through GitHub Actions.
