# Progress

## Phase 2.5 environmental implementation

The environmental scope is implemented in playable gameplay and inspected through actual framebuffer captures. The authored clearing contains dense woodland groves, winding paths, an irregular pond and shore, overgrowth, broken fence lines, rocks, logs, signs, a cart, lantern-post artwork and two accessible cabins. Thirty reusable original asset types supply vegetation, objects and cabin furnishings. Terrain, object palettes, ground shadows, surface highlights and layered crowns share one micro-ASCII style.

The first cabin has weathered timber, a two-slope top-down roof, windows/curtains, steps, beams, foundation growth, bed/blanket/pillow, dining furniture, shelves/clutter, a rug, lamp and stove. Entering removes that cabin's roof. The stationary light and connected-floor visibility remain stable as the observer moves. The second cabin remains unlit by a stationary lamp.

Lantern lighting, fog of war, exploration, camera deadzone, weather, graphics settings, audio controls and 30/60 FPS options remain functional. Water depth is continuous near shore; lilies, reeds, coherent highlights, stylized vegetation/lantern reflections and fading rain rings add detail. Canopies and low vegetation move gently without regenerating static artwork. Basic near-player grass response and water wakes are retained. Networking, accounts, quests, inventory, combat, creatures, persistent progression, character redesign and full village expansion were not added. Phase 2.6 has not begun.

## Verification

The final code passes `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (**36 library tests plus one renderer test**) and `cargo build --release`. Existing movement, collision, lighting, visibility, camera, weather and audio tests remain. New coverage checks asset definitions/placement/opacity/footprints, deterministic world alignment at both densities, neighbour-aware material transitions, continuous water depth, map and cabin connectivity, roof/object silhouette discovery without hidden-cell revelation, every walkable first-room observer position, cache reuse/eviction/invalidation and presentation-aware pacing.

Actual graphical execution succeeded on Apple M1/macOS. All five inspection locations were captured in full light and normal lighting and the images reviewed. Additional real captures exercise a fixed-lamp interior walk with the player lantern off, the 4×4 grid at 960×640/30 FPS, and a close 8×8 view at zoom 3.5. The cabin walk showed stable floorboards; a dedicated automated test also verifies that property. Capture tools use the live game framebuffer, not mockups or generated concept art. See [the inspection guide and screenshots](ENVIRONMENT.md).

The default tours average approximately 60 FPS with p95 frame intervals up to 22.03 ms. Peak capture-process RSS is 128.23–136.67 MiB; the smaller 4×4/30 FPS configuration peaked at 111.08 MiB. These are short measured runs, not a guarantee for all hardware or a perfectly uniform 60 FPS. Read [methodology and raw reports](PERFORMANCE.md).

## Known limitations and unverified acceptance

- The roughly 100 MB memory target is not met. Cold cache construction/upload is synchronous, and long-run traversal/thermal behavior has not been profiled.
- Low-end Linux and other graphics/audio devices are untested. The pause-menu implementation was preserved; every interactive menu/key combination was not manually exercised during the automated graphical runs.
- Human artistic approval remains outstanding. No reference image was available in this conversation/workspace, so an exact visual match cannot be asserted.
- Fog boundaries still use logical cells. Roof transitions switch at the doorway. Object/body/player/canopy passes preserve readability, while comprehensive contact-depth sorting and reactive vegetation remain Phase 2.6 scope.
- Water reflections are stylized. The second cabin has no fixed lamp. Exploration/settings are not saved.
- Existing audio has not been auditioned in this phase. CPAL supports f32, i16 and u16 devices and falls back to silence if initialization fails.

## Artwork and audio provenance

All visual templates, glyph bitmaps, palettes and procedural shapes are original project work. There are no third-party visual assets. Existing sounds remain synthesized by the project's original runtime code; no new sound assets or music were added. The CPAL dependency is Apache-2.0 licensed.

## Manual review

Run `cargo run --release -- --showcase --inspect forest --full-light`. With F3 enabled, F6 cycles forest/path/pond/exterior/interior and 1 toggles normal illumination. Inspect both densities with 5 and several zooms with brackets. Walk through the cabin entrance, turn L off, and check the static room while moving. Exercise rain/fog/reduced rain, every pause-menu setting, resize behavior and audio on a real device. Detailed commands, coordinates and per-view images are in [ENVIRONMENT.md](ENVIRONMENT.md).

## Phase 2.5 commits

- `8dfcc98` feat: add reusable environmental artwork assets
- `8cfa745` feat: layer environmental materials foliage and cabin roofs
- `e51c7e5` feat: compose forest clearing and furnish playable cabin showcase
- `2ca5125` perf: retain visible artwork chunks and account for presentation pacing
- `5f07d39` feat: animate pond and vegetation with stable cabin illumination
- `b615c4c` fix: discover cabin roofs independently of hidden room floors
- `593633a` fix: preserve discovered environmental silhouettes with shared asset textures

A separate documentation commit records the final guide, screenshots and measurements. The original project history remains intact.

## Phase 2.6 foundation (incomplete)

`character` adds renderer-independent per-entity presentation state, eight-way facing,
idle/walk transitions, distance-based animation phase and foot-contact events,
teleport suppression and deterministic world-contact ordering keys. This module is
not yet integrated into gameplay rendering or audio. The existing environment and
simulation remain unchanged. Formatting, strict Clippy, all 40 tests and the release
build pass. Character artwork, gameplay integration, responsive movement refinement,
reactive vegetation, water interaction, comprehensive sorting, graphical validation
and new performance measurements remain outstanding. No technical blocker has been
established; Phase 2.6 must not be considered complete.
