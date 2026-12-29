# Progress

## Phase 2.4 in progress

The prototype has a toggleable flickering lantern, a fixed warm cabin light, cached line-of-sight visibility and per-observer exploration buffers. Terrain outside current visibility is remembered as dim static outlines; unexplored terrain is black. Rain and mist are cosmetic, time-based and configurable, and rain is capped at 96 particles. The first cabin has decorative furnishings and a warm lamp. Water and foliage have restrained animated overlays and the player has directional glyphs. The default zoom is 1.8× and adjustable with [ and ]. F3 exposes counts and optional full-light, collision, field-of-view and illumination overlays.

The visibility system uses integer supercover line-of-sight rather than shadowcasting, with closed diagonal corners. It recomputes on tile movement; the map is currently immutable. Lighting and exploration are separate data structures, and no networking is implemented.

The camera now has a central deadzone. The first cabin uses its connected floor and fixed lamp visibility to maintain stable illuminated floor visibility while the player is inside; the separate second cabin is not automatically illuminated. This is not a general room or door system.

## Verification

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (20 tests), and `cargo build --release` pass. The tests cover falloff, light state and combination, obstruction, symmetry, exploration, cache behavior, weather bounds, and the existing movement and collision cases.

The user previously reported launching Phase 1 manually. The user supplied a screenshot showing the earlier zoomed build. The subsequent lighting, detail and interface changes have not been graphically playtested. Visual behavior and representative performance are not verified; see the process sample below.

## Audio provenance

All sounds are synthesized by original code at runtime; there are no external sound assets. The CPAL dependency is Apache-2.0 licensed. Audio initialization errors are reported and leave the game running silently. The output supports f32, i16 and u16 audio devices; other formats fall back to silence.

## Outstanding work

Phase 2.4 is not visually accepted. A cached micro-glyph renderer and a separate playable showcase are implemented, but their visual quality, smoothness, lighting alignment, and suitability for the requested art direction have not been verified. The cabin artwork redesign, detailed humanoid, reactive vegetation, comprehensive depth sorting, screenshots, and representative performance measurements remain outstanding. The current camera and cabin changes have automated coverage but have not been graphically verified. Procedural audio is implemented but has not been auditioned on an audio device; master, ambient and effects levels can be adjusted in the pause menu. Water ripples, vegetation, lighting quality, cabin details and procedural audio need visual and auditory evaluation and tuning. The pause menu provides basic lighting, rain, fog, animation and 30/60 FPS options. Frame pacing uses a sleep before the presentation step and depends on operating-system scheduling and display synchronization; actual rates remain unmeasured. A limited foreground foliage overlap has been added but needs visual playtesting; comprehensive depth sorting and a handcrafted clearing redesign remain outstanding. Audio supports f32, i16 and u16 output devices and its terrain and cabin cues are simple synthesized approximations. Perception now requires both geometric sight and sufficient illumination; previously explored terrain remains dimly visible. The current interior details are decorative and do not affect collision. The default font, glyph alignment and batching remain unverified. Exploration and settings do not persist across launches.

## Manual playtest checklist

- Launch with `cargo run --release`; check the window, resize behavior, glyph alignment, movement and collision.
- Toggle L and walk around trees, corners and cabin walls; check darkness, light falloff, flicker, shadow leaks and visibility transitions.
- Explore an area, move away, and verify unexplored darkness and dim, static remembered terrain.
- Visit the cabin northeast of spawn; inspect its entry, interior lighting and silhouettes.
- Toggle R, F and G and exercise every pause-menu setting; inspect rain, mist, water, foliage and the directional player for readability and distracting artifacts.
- Listen for wind, rain, lantern, water, footsteps and cabin ambience; test volume controls, mute and behavior without a usable audio device.
- Toggle F3 and test 1–4, including full-light mode; check diagnostic counts and zoom; observe FPS and measure memory with platform tools on representative hardware. Displayed frame time uses the unclamped frame delta; performance has not been measured.


## Micro-ASCII verification notes

Run `cargo run --release -- --showcase`. Walk the clearing and pond, toggle F3 then 1 for full-light versus normal lantern-lit inspection, and press 5 while diagnostics are open to compare densities. Test both densities at several window sizes and zoom levels, and look for texture movement, missing chunks, hard visibility edges and cache-miss stutter. The command-line process launched, but the available computer-control interface could not attach to its window, so no screenshot or visual playtest was obtained. A single process sample from an earlier build was 93,680 KiB RSS; it is not an FPS benchmark and does not establish final-build memory use. The 8× default is provisional, not a measured choice.

## Phase 2.5 composition milestone

The authored clearing now contains woodland groves, a winding through-route with cabin and pond approaches, an irregular pond, broken fence runs, abandoned props and furnished cabins. `tools/build_clearing.py` rebuilds the committed maps from the authored shapes and placements. Both cabins and all five inspection destinations pass reachability tests, including object footprints; the original lamp coordinates and connected-floor visibility fix remain unchanged. F3/F6 cycles inspection points. `--inspect forest|path|pond|exterior|interior` selects a playable starting point. `--capture-dir PATH` captures a real framebuffer after 120 frames, and `--tour` repeats for all five views. Visual review and animation refinement are ongoing.

## Phase 2.5 animation and regression milestone

A shared bitmap atlas now renders bounded coherent water highlights, visible-vegetation reflections, warm lantern reflections, fading rain rings and gently bending grass accents over cached static artwork. Shallow/deep water colours interpolate with continuous distance to shore, and shallow areas contain original lily-pad motifs. Canopies have a restrained world-space brightness wave; lamp/window highlights vary without moving their light sources. Existing simple near-player grass response and water wakes are retained. Every walkable observer position in the furnished first cabin passes a fixed-light floor-visibility regression with the player lantern disabled. Asset opacity is consumed by geometric sight; collision remains independent of artwork. Automated checks pass (34 library tests and one renderer test). Final inspection captures and memory/latency results are being recorded separately.
