# SuperMa'am · Swarm

A single-player Rust and Bevy combat prototype. You start in Bryant Park and
can fly above Manhattan. Eighteen aliens crowd around you without attacking. Face one
and click when the reticle turns gold to rip out its chest arm. Each rip adds
one to the counter and brings in a replacement behind you.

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
| Jump or charge flight | Tap or hold Space |
| Toggle first person or over the shoulder | V |
| Switch shoulders | Q |
| Pause or resume | Esc |
| Resume after losing focus | Left click |
| Reset the arena and counter | Enter |

Each successful grab starts a 950 ms finisher. A miss does nothing. Holding the
button or clicking during a rip won't queue another one. Flight blocks grabs.

Each shuffle includes Uppercut, Spartan, Backhand, Headbutt, Hammer, Haymaker,
Knee, Clothesline, Double Palm and Executioner. Every move plays once before the
next shuffle, with no immediate repeats across shuffles. Switching shoulders
mirrors the strike. First person keeps the camera at eye level.

## Timing

| Real time | Action | World speed |
| --- | --- | --- |
| 0–100 ms | Close in and grab | 1× |
| 100–260 ms | Brace and stretch the arm | 1× to 0.25× |
| 260–300 ms | Detach the arm, count the rip and replace the alien | Frozen |
| 300–550 ms | Pull free, wind up and strike | 0.15× |
| 550–840 ms | Launch the victim and follow through | 0.15× |
| 840–950 ms | Restore the original view and return control | 0.15× to 1× |

Backhand uses the arm for the finishing blow. The other moves release it at
415 ms as the strike starts. The hands and camera use the real-time sequence in `src/client/combat/rip.rs`.
Rapier advances in 60 Hz simulation steps with four substeps. The launched alien
and discarded arm collide only with the environment. Each disappears after
three seconds of simulation time.

## Rendering

The build compiles the Slang libraries in `src/client/shaders` to WGSL and
embeds them with the city map in the executable. The WESL entry points connect
them to Bevy's lighting and camera data. Players need no shader compiler.
The build rule, sampling, optical reflectance, exposure and cloud scattering
are adapted from Hexsaga at `4680e334`.

City blocks stream in as you move. Distant towers use their actual footprints,
then swap to detailed facades as you approach. Curbs, trim and rooftop equipment
in the nearest nine chunks are visual details. Collision uses the building shells.

### Bryant Park survey

The checked-in `assets/nyc.city` includes 115 buildings from two NYC 3D
tiles. The game runs offline. Run `make city-bake` to rebuild the map.
The first bake downloads the city's live footprint, borough and park data
and two pinned, checksum-verified tiles to `.cache/nyc`. Keep that cache
to repeat a bake against the same city records.

The Rust baker projects the 2014 survey into local metres and joins it
to newer footprints by NYC Building Identification Number (BIN). It rejects
matches with over 4 m of bounding-box drift or a height difference above
the larger of 5 m and 12%. It aligns accepted shells by translation and
grounds them on the flat level. The five buildings from 47 West 42nd Street
to 500 Fifth Avenue are required. Elsewhere the city still uses footprint
extrusions. Bevy renders each surveyed shell at both distances and uses it
for Rapier collision. Spawn and camera queries use the footprint rings.

`assets/bryant.json` holds a December 2026 snapshot for the 132 shared BINs.
It combines GeoRocket's PLUTO 20v5 lot attributes from areas 12 and 13,
the latest informative DOB exterior wall filing per BIN and LPC primary
material and design records. The baker checks floor heights and skips
multi-building lot counts except for the tower at 1114 Avenue of the Americas.
In this bake 101 shells use lot floor counts and 81 use material records.
Slang generates the window layouts and surface finishes. Canopies and
entrance frames are also procedural. See [data credits](assets/NYC-SOURCES.txt).

## Development

- `make check` runs rustfmt, Clippy and all tests, including the headless arena.
- `make check TARGET=//tests/unit:rip_test` runs the Bevy and Rapier gameplay tests.
- `make client-build` builds the native Linux game.
- `WGPU_VALIDATION=1 make client-run` enables graphics API validation for debugging.
- `make client-profile` runs the game with frame and render pass timings in the log.
- `make client-city-shot OUT=dist/city` captures four 1080p PPM images from
  fixed cameras at the park, street, Fifth Avenue and skyline.
- `make client-bench` renders park and skyline views at 1920×1080 on the selected
  GPU without a window, HUD or vsync. Each view gets 120 warmup frames followed
  by 180 timed frames, including simulation. The log names the graphics adapter.
- `make release-zip` cross-compiles and validates the Windows ZIP.
- `make release-inspect ZIP=path` checks an existing Windows archive.
- CI builds and tests on each system, one `make` target per job: `ci-linux-build`, `ci-linux-test`,
  `ci-windows-build` (the tests cross-built, and the release ZIP), then the Windows tests on a Windows runner.
  `make ci` runs every stage but that last one locally, without uploading anything.

This is a disposable prototype. Only tooling may carry over to the jam entry, with
reuse disclosed. Pushing a `v*` tag publishes the checked Windows build to
`enderbsd/asmongold-v1:windows` through GitHub Actions.
