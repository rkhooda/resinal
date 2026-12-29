# Resinal

Resinal is a lightweight atmospheric ASCII exploration game built with Rust and Macroquad. Phase 2.5 adds a handcrafted forest clearing, reusable micro-glyph environmental artwork, an irregular pond, abandoned props and a furnished wooden cabin. Movement, lanterns, fog of war, rain, mist and procedural ambience remain playable. Networking is not implemented.

![Actual playable clearing in full-light inspection](docs/screenshots/forest-full.png)

## Run

Install stable Rust and the platform dependencies required by Macroquad and CPAL (on Linux, ALSA development headers/libraries), then run:

```sh
cargo run --release
```

WASD/arrows move; `[` / `]` adjust zoom (1.2–5×). L toggles the lantern; R rain; F fog; G reduced rain; M mute. Escape pauses/resumes; Q quits while paused. The pause menu provides audio levels, lighting quality, rain, fog, environmental animation and 30/60 FPS limits. Settings are not persisted.

## Playable artwork inspection

```sh
cargo run --release -- --showcase --inspect forest --full-light
```

Use `--inspect forest|path|pond|exterior|interior` for the five inspection points. They use the real game, collision, camera and visibility systems. Both launch modes currently share the same authored layout. F3 enables diagnostics; 1 toggles full illumination, 2 collision, 3 geometric sight edges, 4 light values, 5 the 4×4/8×8 micro-grid, and F6 cycles inspection points. Use brackets to inspect individual glyphs closely.

See [the artwork guide](docs/ENVIRONMENT.md) for every location, screenshots, map editing, capture commands and asset metadata. [Measured performance](docs/PERFORMANCE.md) records roughly 60 FPS average on an Apple M1 at default settings, with capture-process peak RSS of 128–137 MiB. The roughly 100 MB target is not yet met; frame pacing is not perfectly uniform and low-end Linux remains untested.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
```

There are 37 passing tests. Read [architecture](docs/ARCHITECTURE.md), [progress and limitations](docs/PROGRESS.md), [design](docs/GAME_DESIGN.md) and [roadmap](docs/ROADMAP.md). Static artwork, palettes, glyph bitmaps and templates are original project work; no external visual assets are used. Phase 2.6 has not begun.
