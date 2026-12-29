# Phase 2.5 measurements

Measured on 29 December 2026 on an Apple M1, macOS 26.5 arm64, using the release build of source revision `593633a`. These are actual gameplay-framebuffer capture runs. They are short reproducible smoke measurements, not estimates, GPU profiling or long-duration hardware qualification.

## Method

`tools/measure_showcase.py` launches the compiled game, retains its per-scene timings and records the child process peak resident set size using `getrusage`. The wrapper converts macOS bytes/Linux KiB to MiB. Each scene runs for 120 frames; frame statistics use the last 90. Capturing runs sequentially avoids competing game instances. Tour changes teleport the real player between inspection points; the separate walk drives ordinary abstract movement actions inside the room.

Frame intervals include presentation and the adaptive sleep limiter. CPU p95 covers input, simulation, perception and rendering submission before sleep/swap; it excludes GPU completion and PNG readback. PNG readback/export occurs after the last measured submission for a scene, and the next scene's warm-up excludes it. Peak RSS includes startup, texture construction, framebuffer readback and PNG encoding, so it is not a steady-state-only memory reading. The first 30 frames are excluded from latency summaries; cold traversal hitches have not been characterized by these summaries.

## Default 1280×720, 8×8 micro-grid, 1.8× zoom, 60 FPS limit

Rain, fog and environmental animation are enabled. The full-light tour draws all visible artwork; the normal-light tour uses lanterns, geometric sight and exploration.

| View | Full-light mean / p95 frame ms | Normal-light mean / p95 frame ms |
| --- | --- | --- |
| Forest | 16.67 / 17.31 | 16.66 / 17.05 |
| Path | 16.68 / 18.92 | 16.71 / 20.36 |
| Pond | 16.67 / 19.31 | 16.64 / 22.03 |
| Exterior | 16.67 / 18.15 | 16.67 / 19.23 |
| Interior | 16.66 / 18.26 | 16.62 / 20.76 |

These means correspond to approximately 60 FPS. They do not establish a perfectly locked 60 FPS: normal-light p95 reaches 22.03 ms. CPU p95 ranges from 0.336–0.711 ms in the full-light run and 0.300–1.289 ms in the normal-light run. Process peak RSS was **136.67 MiB full-light** and **128.23 MiB normal-light**. The roughly 100 MB target remains unmet.

The first forest view contains 36 ground/roof chunks; misses remain at 36 after warm-up. The tour finishes with 55 cached chunks and 55 cumulative misses, so there is no repeated rebuild in these stationary views. Raw reports: [full-light](measurements/full.txt) and [normal light](measurements/lantern.txt).

## Additional configurations

| Configuration | Mean / p95 frame ms | CPU p95 ms | Peak RSS MiB |
| --- | --- | --- | --- |
| 1280×720 cabin walk, player lantern off, stationary lamp on | 16.67 / 18.28 | 0.355 | 120.98 |
| 960×640 pond, 4×4 grid, zoom 1.2, low lighting, animation off, 30 FPS | 33.34 / 35.64 | 0.785 | 111.08 |
| 960×640 cabin close-up, 8×8 grid, zoom 3.5, full light, 60 FPS | 16.67 / 17.83 | 0.188 | 108.69 |

The lower-quality run confirms the 30 FPS limiter and alternate density/window/zoom paths; it is not a measurement on lower-end hardware. Rain and fog remain independently enabled. Reports: [fixed-lamp walk](measurements/interior-walk.txt), [lower settings](measurements/low-settings.txt), [close inspection](measurements/close-inspection.txt). The walk's floorboard images were reviewed, and the automated regression also verifies every walkable observer position in the first room with only its static lamp.

## Defects discovered and corrected during measurement

The initial 32-chunk, four-layer implementation repeatedly evicted visible forest chunks: 2,059 misses in 120 frames, visible missing strips, and approximately 27–30 ms mean frame intervals. The cache now preserves the entire viewport working set. Empty layers are omitted and object textures are shared between instances. Presentation-aware sleep feedback replaced a full-frame sleep added before a blocking swap. The earlier four-layer capture peaked around 150–154 MiB; shared object textures reduced the recorded default-tour peaks to 128–137 MiB.

Normal-light captures also exposed roofs masked by hidden room floors and trees masked by ground behind their trunks. Roof surfaces now follow discovered facades; whole object silhouettes follow their discovered support footprints. Neither operation changes gameplay perception or reveals separate hidden objects.

## Limits and next measurements

No low-end Linux or other GPU was available. Arbitrary large windows, extended exploration, cache churn, worst-case cold uploads, sustained thermal load and audio-device behavior are unverified. Larger viewports can increase the cache above its 80-chunk history budget to retain all visible chunks; this is not an absolute memory cap. Cache construction/uploads remain synchronous. Further memory work and long-run frame-time measurements are required before claiming the original hardware budget is satisfied.
