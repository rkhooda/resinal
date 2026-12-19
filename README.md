# Resinal

Resinal is an atmospheric ASCII exploration game set in a rural village after its lights and inhabitants disappear. This repository contains a **Phase 1 prototype**: it builds and passes its tests, and the user reports a successful manual launch, but a full graphical playtest remains unverified.

## Run

Install a stable Rust toolchain and the platform dependencies required by Macroquad, then run `cargo run --release` from the project root. The game embeds its external JSON map at compile time. Changes to the map require a rebuild.

Move with WASD or the arrow keys, including diagonals. Escape pauses or resumes; Q quits while paused. F3 toggles diagnostic information.

## Development

Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo build --release`. Run the game and check movement, collisions, resizing, animation and frame rate on a real display. See [architecture](docs/ARCHITECTURE.md), [design](docs/GAME_DESIGN.md), [roadmap](docs/ROADMAP.md), and [progress](docs/PROGRESS.md).
