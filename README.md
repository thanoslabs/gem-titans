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

The WASM build is a compilation target; browser packaging/hosting follows later. See [design](docs/game-design.md), [art direction](docs/visual-style.md), and [milestones](docs/milestones.md).
