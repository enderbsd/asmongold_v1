# SuperMa'am · Swarm

A single-player Rust and Bevy combat prototype. Eighteen aliens close in on you
across a flat desert arena. They crowd around you without attacking. Face one
and click when the reticle turns gold to rip out its chest arm. Each rip adds
one to the counter and brings in a replacement near the edge of the arena.

## Play

Run `make client-run` on x86-64 Linux with Nix, flakes, X11 and a graphics driver.
On Windows, extract `dist/swarm.zip` and launch `swarm.exe`. The game runs offline.
The first build downloads toolchains and compiles Bevy.

| Action | Control |
| --- | --- |
| Look | Mouse |
| Rip one chest arm | Left click |
| Move | WASD |
| Dash, then sprint | Press and hold left Shift |
| Jump | Space |
| Toggle first person or over the shoulder | V |
| Switch shoulders | Q |
| Pause or resume | Esc |
| Resume after losing focus | Left click |
| Reset the arena and counter | Enter |

Each click commits to a 1.3-second sequence. A miss does nothing. Holding the
button or clicking during a rip won't queue another one.

## Timing

| Real time | Action | World speed |
| --- | --- | --- |
| 0–180 ms | Close in and grab | 1× |
| 180–600 ms | Brace and stretch the arm | 1× to 0.25× |
| 600–670 ms | Snap, camera kick and burst | Frozen |
| 670–1060 ms | Pull the arm free as the victim flies back | 0.18× |
| 1060–1300 ms | Toss the arm and return control | 0.18× to 1× |

The hands and camera use the real-time sequence in `src/client/combat/rip.rs`.
Rapier advances in 60 Hz simulation steps with four substeps. The launched alien
and discarded arm collide only with the environment. Each disappears after
three seconds of simulation time.

## Development

- `make check` runs rustfmt, Clippy and all tests, including the headless arena.
- `make check TARGET=//tests/unit:rip_test` runs the Bevy and Rapier gameplay tests.
- `make client-build` builds the native Linux game.
- `make release-zip` cross-compiles and validates the Windows ZIP.
- `make release-inspect ZIP=path` checks an existing Windows archive.
- `make ci` runs checks and the release build locally without uploading anything.

This is a disposable prototype. Only tooling may carry over to the jam entry, with
reuse disclosed. Pushing a `v*` tag publishes the checked Windows build to
`enderbsd/asmongold-v1:windows` through GitHub Actions.
