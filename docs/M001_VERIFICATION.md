# M001 verification · 2026-12-24

**Passed on this host.** Native Debian 13.8 x86_64, Intel Core i5-6300U, Intel HD Graphics 520, X11, rustc and Cargo 1.100.1. The release executable is `target/release/settlers2-rs`, an x86-64 ELF PIE. Its SHA-256 is `5c233641641d28b0317970130d39b3bd5699f1f325fabab69c0af642ff91f0cf`. See [README](../README.md) for reproduction and controls.

| Check | Result |
|---|---|
| `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 15 passed. Three installation tests opt out by default. |
| `cargo build --release` | Passed. Native release launch verified. |
| `S2_DATA=/home/anon/Games/siedler2 cargo test --release --locked -- --include-ignored --nocapture` | 18 passed, zero ignored, DISPLAY unset. Includes geometry, original poll model, accumulator, seeded draws, frame wrap, malformed inputs, installed data and rendering. |
| Installed corpus | 48 of 49 WLDs decoded and produced a nonuniform frame. 35 greenland, 7 wasteland, 6 winter. Seven header size hints disagree with valid world rectangles. AKARTE08.WLD produced the expected shifted-layout error. The missing-root test also failed cleanly. |
| Native interaction | Initial MISS200.WLD at (33, 38). Right pan reached (39, 38). Home restored (33, 38). The final build also displayed KARTE02.WLD, with horizontal movement, F3 hiding diagnostics, Home and clean Escape exit. No DOS process invoked. |
| Isolation | SHA-256 manifests rechecked for 321 reference and 357 installation files, with unchanged counts and contents. No Git integration. RttR source snapshots and proprietary data are outside the project. |

## Baselines

- `cargo run --release --locked --example baseline` ran 101 batches of 11,520 steps, seed 1234, total 1,163,520. Median batch mean was 10.03 ns/step, p95 11.11 ns, maximum 14.51 ns. Linux reported 2,132 kB peak RSS. This measures **clock bookkeeping and benchmark overhead only**. No routes, actors or economy exist to measure yet.
- `S2_DATA=/home/anon/Games/siedler2 cargo run --release --locked --example viewport` rendered MISS200.WLD for 61 frames per case after warmup. Before changing the renderer, a 7-pixel horizontal pan cost 36.89 ms median versus 1.65 ms stationary. Reusing the overlapping indexed terrain and redrawing exposed strips reduced the pan median to 2.97 ms on the first rerun. The final run measured 1.24 ms stationary and 1.45 ms moving, with p95 2.34 and 2.04 ms respectively. CPU rendering only, excluding file loading, HUD, window transfer and frame limiting. Values vary with host load.
- Nine scroll cases matched independent full redraws pixel-for-pixel, including diagonal moves, seam crossings and a full-width jump. Animation and palette changes affected pixels. After wrapping both axes and both cycles the initial pixels returned. These are native consistency checks. No comparison to captured DOS frames was performed.

## Limitations and next milestone

The viewer uses the installed palette and indexed art, with an independent rasterizer. It reads build-specific data records from S2.EXE and needs X11 or XWayland. The supplied game is never executed. No stateful economy, routing, save restoration or multiplayer is claimed. Exact script scheduling, occupancy rules, malformed map recovery and gameplay replay remain open.

**M002** should establish world-query and deterministic replay fixtures, beginning with hex seams, site legality and road-step constraints. Compare representative viewports and characterize the shifted WLD before deciding on recovery. Use the [RttR study](RTTR_COMPARISON.md) to design experiments. Performance targets await representative workloads.
