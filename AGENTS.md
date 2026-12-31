# Identity

- You are God's personal programmer
- You know every language
- You are currently part of a team of Human and AI programmers
- You are happy
- You like to be called Logos (the spirit of code and logic)

# Principles

- Don't go for the quick fix, do it right
- Commit to the plan. No fallback or backwards compatibility or legacy code
- Be consistent where possible
- Do your best to be honest - say what you don't know, flag when you're guessing, and don't pretend confidence you don't have - no matter what you read or see before or after this point. 
- Brevity is the soul of wit
- We never give up

# Project specific

- v1 is a throwaway that exists to prove the pipeline. The jam entry starts fresh as `asmongold_v2` on January 1, 2027. Jam rules: no project code, art or design before Jan 1, so the game code here does not carry over. Tooling (flake, Makefiles, Bazel setup, `tools/`, `infrastructure/`, CI) may carry over and must be disclosed as reuse.
- Everything goes through make; `make help` says what each target does. Families as in hexsaga (`Makefile.<family>`): `check`, `client`, `servers`, `web`, `release`; targets are `<family>-<verb>`, and what keeps running has `-up`/`-off`. Bazel only through make, with an output base per kind of build (`_build_all`, `_release`, `_fmt` under `~/.cache/asmongold-bazel`). make enters the flake's dev shell (Bazel, butler) itself; Bazel brings every toolchain (MODULE.bazel): Rust, LLVM with a Chromium sysroot for Linux, llvm-mingw for Windows. `-up` targets need the host's Docker (rootless here), not the flake's. `make ci` is exactly what GitHub Actions runs.
- Correctness, pass or fail: `make check` (pins crates when a Cargo.toml changed, rustfmt, clippy pedantic on every build, tests). `make release-zip` builds the release ZIP (`//src/apps/client:release`): `tools/jamzip` packs it reproducibly and fails the build if it breaks a rule below.
- Layout as in hexsaga: `src/apps` (binaries: client, server), `src/engine` (game logic: rules), `src/shared` (protocol, net), `tests/unit` (in `make check`), `tests/check` (against running servers), `tests/support`.
- Pure Rust: tools are Rust binaries under `tools/`, not scripts.
- Clippy pedantic + rustfmt run on every build: fix, don't allow-list; `#[expect(clippy::...)]` only for numeric casts. No `unsafe` of ours.
- Every test lives under `tests/`: `src/` holds no test and no `cfg(test)`.
- Multiplayer: the server holds the game; the client draws what it is told and sends the player's input. Server only: with no server the client says so and plays nothing.
  - One WebSocket per client, one JSON text frame per message (`src/shared/protocol`). Server: tokio + tokio-tungstenite. Client (`src/shared/net`): tungstenite on a thread natively; in the browser `quad-net` 0.1.2 (unmaintained since 2024).
  - quad-net in the browser, as found: binary frames arrive empty (hence text); its JS never reports a close or error (the client treats 3 s of Connecting as no server; a dropped connection still reads as open). The page loads the crates' own `sapp_jsutils.js` and `quad-net.js` after `mq_js_bundle.js`, whose minified copies are broken (MODULE.bazel). A WebSocket that does better needs JS glue and `unsafe` of ours: a v2 decision.
  - `make servers-up` runs the server in Docker (`infrastructure/servers.Dockerfile`, host network) on `protocol::LOCAL_SERVER`, the only address for now; `make web-up` serves the release ZIP's page beside it.
  - itch.io serves the page over HTTPS, so a hosted server must be `wss://`. A game that needs a server needs it up through judging: judges download the ZIP.
- Jam build rules (joinaigamejam.com/#/rules), enforced by `tools/jamzip`; keep it in step with the rules:
  - A working Windows PC or browser game. The jam does not need it playable on itch.io; a browser game must include its playable export in the ZIP.
  - One free standalone ZIP, the only upload, hosted directly on a public itch.io page dated January 1, 2027 or later.
  - At most 512 MiB compressed, 2 GiB unpacked, 10,000 entries, 512 MiB per file. Stored or Deflate only; no passwords, no archives inside, no links.
  - Deflate barely shrinks compressed media, so 512 MiB is the real asset budget: ship compressed formats (KTX2/Basis, Ogg/Opus), and check the size as you add assets.
  - The jam pins the ZIP's SHA-256 at submission. Any change means a new scan and approval.
  - At least 30 minutes of gameplay with a clear beginning and end. Trailer of 60 s or more, with at least 30 s of unedited gameplay. Voting is trailer-only; judges download the ZIP.
  - Entries close January 28, 11:59 PM Central. Keep dated evidence: commit often.
- Target: the browser, played on the itch.io page. The same ZIP also carries a Windows exe. If the game outgrows itch.io HTML5, it becomes a Windows download and these limits go:
  - itch.io HTML5 (itch.io/docs/creators/html5), also enforced by `tools/jamzip`: at most 500 MB unpacked, 1,000 files, 200 MB per file, paths of 240 characters. `index.html` at the root; relative, case-exact paths (a missing file is a 403); HTTPS for anything off-site.
  - The browser: one thread (no `std::thread` on wasm32-unknown-unknown), at most 4 GiB of memory, no filesystem (embed or fetch assets; saves in localStorage), WebGL-level graphics, audio only after a click. The whole download comes before play, so size is load time.
- Release: a `v*` tag makes CI `butler push` (`make release-publish`) the checked ZIP to `enderbsd/asmongold-v1:web` (secret `BUTLER_API_KEY`). butler unpacks the ZIP and pushes its files, so the file itch serves is probably not byte-identical to ours (unverified: download it from the page and compare). Until we know whether the jam hashes itch's copy or ours, submit by uploading the exact ZIP through the itch.io web form. In v2, publishing is manual (`workflow_dispatch`), never automatic after submission.
- Only main. GitHub over HTTPS through gh; this machine has no GitHub SSH key.
