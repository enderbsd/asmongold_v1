# Asmongold v1 · Swarm

A native, single-player Bevy and Rust prototype. All 1,000 monsters spawn together on
a flat 120 × 120 metre field. They move toward you and deal no damage. Punch through
the crowd to clear the field. A single swing can send several nearby monsters flying.

## Play

Run `make client-run` on x86-64 Linux with Nix, flakes, X11 and a graphics driver.
On Windows, extract `dist/swarm.zip` and launch `swarm.exe`. No server or extra
assets are required. The first build downloads toolchains and compiles Bevy.

| Action | Control |
| --- | --- |
| Capture the mouse or resume | Left click |
| Turn | Mouse |
| Punch repeatedly | Hold left mouse after capture |
| Move, sprint, jump | WASD, left Shift, Space |
| Toggle first person | V |
| Switch shoulders | Q |
| Pause and release the mouse | Esc |
| Reset all 1,000 monsters | Enter |

## Development

- `make check` runs rustfmt, Clippy and the tests in `tests/unit`.
- `make client-build` builds the native Linux game.
- `make release-zip` cross-compiles and validates the Windows ZIP.
- `make release-inspect ZIP=path` checks an existing Windows archive.
- `make ci` runs checks and the release build locally without uploading anything.

Rapier handles the player and field boundary at 120 Hz. Monsters move on the XZ plane.
A spatial grid limits separation checks to nearby monsters at 30 Hz. Each monster
uses one of four shared meshes. Both views use the same directional punch test.

This is a disposable prototype. Only tooling may carry over to the jam entry, with
reuse disclosed. Pushing a `v*` tag publishes the checked Windows build to
`enderbsd/asmongold-v1:windows` through GitHub Actions.
