# Gem Titans

[![CI](https://github.com/thanoslabs/gem-titans/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/thanoslabs/gem-titans/actions/workflows/ci.yml)

A cosmic arcade roguelike gem buster by ThanosLabs.

## Development

Install the Rust version in `.tool-versions` with mise/asdf or rustup. Linux needs X11 and xkbcommon development libraries (see CI).

```sh
cargo run
cargo test --no-default-features
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown
```

## Browser playtest

The **Web demo and docs** Actions workflow packages a playable WebAssembly build on every PR and main push. Download the `gem-titans-browser` artifact, unzip it, then serve the extracted directory over HTTP (for example, `python3 -m http.server 8080` if Python is already available) and open http://localhost:8080. Do not open the HTML using a `file://` URL.

For local development, install the pinned Trunk version from `.tool-versions`, then run `trunk serve` from the repository root. Public repositories with Pages configured for GitHub Actions publish the game under `/gem-titans/play/` alongside the existing docs; private repositories only produce an access-controlled downloadable artifact.

### Controls

Press **T** to start guided training: choose a trial, follow the highlighted one-swap hint, watch cascades, claim a reward and visit a build encounter. Tutorial starts with a ten-second movement window and a low score target; R starts a normal journey.

- Hold and drag a gem, release to resolve (or let the timer expire).
- Click a highlighted constellation node or press 1–3 to choose a route; 1–3 also chooses one post-trial reward. R starts a new run; S starts a free sandbox; F toggles fast playback. Enter advances a cleared sandbox trial.
- 1–5: toggle prototype relics; Q: rotate their activation order.
- Z/X: cycle crafting source/destination; B: remove; C: convert; V: duplicate; N: acquire.
- Free relic and collection editing is restricted to sandbox mode, before a trial or after victory. Normal runs earn Flux and select one reward after a successful trial. At Sanctum, 1–5 buys an unowned relic for 35 Flux; at Forge, Z/X selects colors and C/V/N converts, duplicates or acquires; at Shrine, Z/B selects and removes. Enter leaves the encounter. Q rotates relics before a trial or between encounters. All prices are playtest balance values.

 See [design](docs/game-design.md), [art direction](docs/visual-style.md), and [milestones](docs/milestones.md).
