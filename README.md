# Resinal

Resinal is an atmospheric ASCII exploration game set in a rural village after its lights and inhabitants disappear. Phase 2.3 is in progress: lantern lighting, visibility, exploration, rain, mist and procedural audio are present, but visual and audio playtesting remain outstanding.

## Run

Install a stable Rust toolchain and the platform dependencies required by Macroquad and CPAL (on Linux, ALSA development headers and libraries), then run `cargo run --release` from the project root. The game embeds its JSON map at compile time; changes require a rebuild.

Move with WASD or the arrow keys; use [ and ] to adjust camera zoom. L toggles the lantern; R toggles rain; F toggles fog; G toggles reduced rain; Escape pauses or resumes; Q quits while paused. M toggles mute. In the pause menu, use Up/Down to select audio and graphics settings and Left/Right to adjust them. F3 toggles diagnostics; while enabled, 1 toggles full-light inspection, 2 collision cells, 3 FOV edges, and 4 light values. The pause menu also offers 30/60 FPS limits. Settings are not saved.

## Development

Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and `cargo build --release`. See [architecture](docs/ARCHITECTURE.md), [design](docs/GAME_DESIGN.md), [roadmap](docs/ROADMAP.md), and [progress and manual checklist](docs/PROGRESS.md).
