# Architecture

`world` loads and validates serialized terrain and supplies collision and terrain properties. `game` consumes abstract directional actions and updates player state without Macroquad. `camera` handles smoothing, bounds, and coordinate transforms; `config` holds tuning constants. `main` owns the Macroquad lifecycle, input, drawing, animation, and interface. The rendering representation is separate from logical tiles, although the current prototype uses one glyph per tile and a small two-glyph player.

The map is JSON embedded with `include_str!`, not read from disk at runtime. Movement uses bounded delta time, normalized input, substeps, and axis-separated collision. The camera uses exponential smoothing and rounds the shared screen origin to pixels. Terrain variation uses a stable coordinate hash; animation changes selected glyphs based on elapsed time. Only visible map tiles are submitted. Background and foreground are drawn in separate passes using Macroquad's built-in text system.

This is an initial implementation, not a verified renderer design: font alignment, glyph caching, batching behavior and performance still require inspection and measurement. A licensed monospaced font and explicit reusable glyph atlas remain outstanding.
