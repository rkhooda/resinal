# Architecture

## Simulation and perception

`world` validates embedded JSON maps, terrain, asset identifiers, asset bounds and spawn clearance. Terrain supplies movement and base opacity. Asset metadata supplies additional collision footprints and opacity; both are applied at load independently of rendering. `game` consumes abstract directional actions with deterministic substeps and has no Macroquad dependency. `camera` provides a central deadzone, smoothing and reversible world/screen transforms. No networking or persistence exists.

`lighting` defines identified light sources with smooth distance falloff. `visibility` caches integer supercover geometric sight and combines it with illumination in a per-observer `Perception`; explored cells remain remembered. Closed opaque diagonal corners block sight. Asset opacity participates in the same geometric calculation. The immutable map means sight is invalidated only by observer/radius changes; future map mutation must add explicit invalidation.

The first cabin's lamp remains at (65.5, 38.5). Its `LitRoom` caches connected floor cells and its own line of sight. While an observer occupies that floor region, illuminated room floor remains visible independently of the moving observer's outdoor sight. A regression visits every walkable room cell with the player lantern off. Furnishings block movement without splitting the floor connectivity or blocking the lamp. The second cabin is furnished but has no stationary room light.

## Environmental definitions

`environment` contains renderer-independent reusable definitions for 30 asset types. Definitions describe glyph composition, palette selection, visual dimensions, ground anchor, height, integer collision footprint, layer, sway and opacity. JSON placements provide identifiers, origins and variations. Trees, small rocks, fences and clustered understory can also be inferred from logical terrain. Variations use deterministic seeds and mirroring. Placement order follows ground contact; a tile index limits static ground sampling to overlapping assets.

`art` samples forest soil, dirt, mud, grass, moss, gravel, stone, shallow/deep water, wood and wooden walls. A continuous world-space warp softens outdoor transitions without changing logical collision. Neighbour information supplies shore mud, woodland soil and moss. Continuous distance to dry cell edges controls water depth colour; floorboards and walls stay unwarped. Art coordinates are canonical across both micro-grid densities. Original 3×5 bitmap glyphs supply the final pixels.

`tools/build_clearing.py` rebuilds the committed maps from authored meadow/grove shapes, routes, pond contours, cabin footprints and prop groups. Variation only breaks repeated woodland edges. Runtime code loads the finished JSON; it does not regenerate the world or its static vegetation. `inspection` defines five reachable inspection points and connectivity tests for both cabins and the north/south trail.

## Rendering and discovery

`main` owns the Macroquad window, input, camera projection, light/perception updates and draw passes. The render order is ground/material details/contact shadows, object bodies, cosmetic accents, the existing player, elevated canopies and exterior roofs. Rain and mist remain cosmetic, discovery-gated overlays. Contact anchors and height metadata are ready for Phase 2.6; comprehensive player/object depth sorting is not implemented in this phase.

`art_renderer` uses two kinds of static cache:

- Ground/details/contact shadows and roof surfaces use 8×8-logical-cell chunks. Each full-density layer is 192×320 RGBA pixels; empty layers allocate no GPU texture.
- Object bodies and crowns use shared textures keyed by asset, variation and layer. Instances reuse those textures and are culled by visual bounds. This prevents repeated tree rasterization in different chunks.

A visible contact footprint reveals the complete object's cosmetic silhouette. It never marks cells behind that object as explored and cannot reveal a separate hidden object. This avoids roots-only trees caused by masking the crown with the ground's line of sight. Remembered objects remain dim and static. Canopies rotate gently around their ground anchors; near-player transparency preserves character readability.

Cabin roofs are inferred from connected floor bounds. A discovered facade exposes only its cosmetic exterior roof, shaded by the outdoor lantern; it does not expose indoor floor or furniture. Occupying that cabin hides its roof. This prevents black roof gaps caused by using the hidden indoor floor's sight mask. Roof transitions currently switch at the doorway rather than fading.

`art_cache` is a CPU-testable deterministic LRU. It retains an 80-chunk history budget or the complete viewport working set, whichever is larger. This avoids visible-chunk eviction at larger windows. Density changes invalidate chunk and shared-sprite textures. Cache counts and misses are shown by F3. GPU uploads and cold rasterization are synchronous; this phase does not claim hitch-free first visits or an absolute memory cap for arbitrary window sizes.

## Animation, settings and timing

`ambient` supplies bounded world-space wind, water phase and fading ripple signals. `environment_effects` draws atlas-based accents without regenerating static art: at most 384 water cells, 64 ripple cells and 128 grass cells per frame, plus placed light highlights. Vegetation reflections require a discovered nearby tree. Lantern reflections use the current visible water and player light; hidden terrain is not revealed. Small near-player grass bends and water wakes preserve the earlier simple responses. Comprehensive reactive vegetation belongs to Phase 2.6.

The pause menu retains lighting quantization, rain quality, fog and environmental animation controls. Animation-off freezes terrain/object accents; rain is controlled separately. `pacing` adjusts the CPU sleep budget using observed presentation intervals so a blocking swap does not add a second full-frame delay. Simulation delta remains capped at 100 ms, while reported frame intervals use the unclamped value.

`audio` synthesizes the existing original ambience on a CPAL callback using atomic controls; output failure leaves the game running silently. Its callback does not allocate or lock. No audio assets or new music were introduced in Phase 2.5.

## Inspection and measurements

Capture mode uses the real gameplay framebuffer, suppresses live movement input for reproducibility, and can drive a short abstract-action walk. It does synchronous PNG readback/export only when explicitly requested. Per-scene statistics omit the first 30 of 120 frames. CPU timings measure input/simulation/render submission and exclude presentation and screenshot readback. They are not GPU timings. See [performance](PERFORMANCE.md) for measurements, methodology and limits.
