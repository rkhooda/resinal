# Environmental artwork and inspection

## Implemented artwork

The clearing contains a winding through-route and side trails, scalloped woodland groves, clustered understory, a kidney-shaped pond, broken fence runs, abandoned props and two accessible cabins. The first cabin retains its original stable stationary light and connected floor. Its furnishings leave a central walking route and an open doorway.

| Family | Reusable assets |
| --- | --- |
| Vegetation | Short/tall grass, fern, moss, bush, wildflowers, fallen leaves, exposed roots |
| Trees | Layered living tree with crown/trunk/roots, dead tree, fallen log, stump |
| Objects | Large/small rock, intact/broken fence, crate, barrel, signpost, abandoned cart, lantern post |
| Cabin | Bed/blanket/pillow, table with objects, chair, book/clutter shelf, rug, curtained window, lamp, stove, steps |

Palettes distinguish earth, moss, vegetation, stone, water, aged timber and muted amber/cream interior details. Weathered wooden wall textures, structural beams and two shaded roof slopes share the same bitmap-glyph style. Ground-contact shadows and surface highlights give relief. Water has continuous shallow/deep colour, rooted shoreline reeds, lily-pad motifs, coherent highlights, stylized vegetation/lantern reflections and fading rain rings. Reflections are lightweight impressions, not physically accurate mirror rendering.

All bitmap glyphs, patterns, palettes and shape definitions are original project artwork. No external visual assets, conceptual artwork or generated mockups are used. No reference image was available in the supplied conversation/workspace, so an exact reference match has not been verified.

## Inspect every location

Start with `cargo run --release -- --showcase --inspect NAME`. Add `--full-light` for unobstructed art inspection; omit it for the normal lantern/visibility experience. F3 then 1 toggles between the two. F3 then F6 cycles the points. WASD/arrows, collision and the normal camera remain active. Brackets adjust zoom; F3 then 5 compares density. `--zoom 3.5` makes individual glyph structures easy to inspect.

| NAME | Player coordinates | Inspect | Full-light capture | Normal-light capture |
| --- | --- | --- | --- | --- |
| `forest` | 44.5, 42.5 | Crowns, trunks, roots, grove edge, fern/bush/log group | [Forest](screenshots/forest-full.png) | [Forest](screenshots/forest-lantern.png) |
| `path` | 49.5, 50.5 | Winding trail, grass/dirt/gravel transitions and signpost | [Path](screenshots/path-full.png) | [Path](screenshots/path-lantern.png) |
| `pond` | 41.5, 50.5 | Shore mud, reeds, depth, lily pads and surface accents | [Pond](screenshots/pond-full.png) | [Pond](screenshots/pond-lantern.png) |
| `exterior` | 65.5, 45.5 | Roof slopes, front windows, doorway, steps, foundation growth and post | [Exterior](screenshots/exterior-full.png) | [Exterior](screenshots/exterior-lantern.png) |
| `interior` | 65.5, 40.5 | Roof transition, warm floorboards, bed, dining area, shelves, rug and stove | [Interior](screenshots/interior-full.png) | [Interior](screenshots/interior-lantern.png) |

The exterior point is close enough that the top eave can reach the screen edge at default zoom; reduce zoom one or two steps for the entire roof. Move north through the doorway to hide the roof; step south out of the room to restore it. The second cabin is southeast and remains accessible, furnished and unlit by a stationary lamp.

For fixed-light stability, turn the player lantern off inside and walk the central room. [Step 1](screenshots/interior-walk/walk-1-lantern.png), [step 2](screenshots/interior-walk/walk-2-lantern.png), [step 3](screenshots/interior-walk/walk-3-lantern.png) and [step 4](screenshots/interior-walk/walk-4-lantern.png) show the actual scripted walk with the lantern off; floorboards remain present. Structural wall sight can still vary with viewing position. The [close inspection](screenshots/close-inspection/interior-full.png) and [lower-quality view](screenshots/low-settings/pond-lantern.png) exercise a second window size and the two density settings.

## Reproduce screenshots and timings

```sh
cargo build --release
python3 tools/measure_showcase.py /tmp/resinal-full.txt --showcase --full-light --tour --capture-dir /tmp/resinal-full
python3 tools/measure_showcase.py /tmp/resinal-lantern.txt --showcase --tour --capture-dir /tmp/resinal-lantern
python3 tools/measure_showcase.py /tmp/resinal-walk.txt --showcase --inspect interior --walk --lantern-off --capture-dir /tmp/resinal-walk
```

`--capture-dir PATH` exports a real gameplay framebuffer after 120 frames and exits. `--tour` visits all five locations, 120 frames each. Captures suppress live movement input; `--walk` drives abstract actions and additionally saves four intermediate frames. `--lantern-off` leaves the first room's stationary lamp active. F3 diagnostics are hidden in automated captures. Normal launch is interactive and does not capture, write files or run a tour.

Additional inspection options are `--density 4|8`, `--fps 30|60`, `--size WIDTHxHEIGHT` (640×360 through 2560×1440), `--zoom VALUE`, `--low-light` and `--no-animation`. Defaults remain 1280×720, 8×8 micro-cells, 1.8× zoom and a 60 FPS limit. Unknown numeric choices fall back to the supported defaults; zoom/window sizes are bounded.

## Add or place artwork

`src/environment.rs` is the reusable asset registry. Add an identifier, glyph template or deterministic shape, palette mapping and metadata there. Template characters are themselves rasterized glyphs, not external sprites. Dimensions are logical cells; templates use eight canonical micro-cells per logical cell and map consistently to either density. Ground anchors specify where a raised object touches the ground. Collision footprints describe the solid support, rather than an entire tree crown. Layer, height, sway and opacity are independent metadata.

Add placements as JSON objects such as `{"id":"fern","at":[40,42],"variant":1}`. `at` is the visual top-left in world cells. Variations change mirroring, grain and palette detail. For this authored map, edit the shape/route/placement definitions in `tools/build_clearing.py`, then run it to rebuild both embedded JSON layouts. Add or update an inspection point in `src/inspection.rs` when it helps review a new landmark. Rebuild the game after map edits and run connectivity/footprint tests before committing.

## Remaining visual limits

The captures were inspected as actual implementation images, not accepted solely from tests. Human artistic approval and comparison to the unavailable reference remain outstanding. Geometric fog boundaries still follow the logical grid. Roof changes switch at the entrance; comprehensive character/object depth sorting and reactive vegetation remain Phase 2.6 work. Canopy transparency favours player readability. Cold cache uploads can hitch, and the roughly 100 MB target is not yet met. Audio has not been auditioned in this phase.
