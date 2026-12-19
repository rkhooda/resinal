# Development instructions

Preserve working behavior and tests across phases. Keep simulation and world state independent of rendering, input frameworks and networking; expose abstract actions and deterministic state updates. Prefer small modules and dependencies over premature frameworks. Never introduce networking or other planned features until their phase is authorized.

Use Git: initialize the repository if needed, ignore build products, secrets and machine-specific files, verify each complete feature before committing it with a conventional commit message, and maintain separate meaningful commits. Never commit broken or incomplete work or push/create remotes without explicit authorization. Keep README and docs synchronized with actual functionality and measurements.

Aim for 60 FPS and roughly 100 MB memory on modest hardware, including Apple Silicon and low-end Linux. Cull to the viewport, reuse glyphs, avoid per-frame allocations and blocking operations, and measure performance rather than asserting it. Run formatting, Clippy with warnings denied, tests, and release builds; perform a graphical playtest when possible. Record any unverified checks and known limitations honestly.
