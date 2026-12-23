# Settlers2-RS

A native Rust reimplementation of **The Settlers II Gold Edition** for Linux.
The goal is to preserve the experience of building a settlement, from the shape of the land
to the time a carrier spends walking a road. The engine can change where DOS limits,
timing errors or performance bottlenecks get in the way. We document those decisions in
[Deviations](docs/DEVIATIONS.md).

**[M003 is complete and verified](docs/M003_VERIFICATION.md).** Open an original
map, inspect terrain and sites, build roads between flags in a temporary test
scenario, and compare walking and ware routes. Settlers, deliveries, buildings,
missions and saved games remain future work.

For graphics, the target is the original German Gold presentation, including its
integer arithmetic and animation timing. For simulation, we preserve gameplay
semantics while improving determinism, reliability and performance.

## What works

- The native 1024 × 768 window uses a CPU renderer and the X11 backend of `minifb`.
  It runs on X11 or XWayland without DOSBox or Wine.
- The viewer reads original WLD maps and draws the wrapped hex grid with height,
  textured terrain, shadows, rocks, animated trees and palette cycling.
- The simulation advances at **8 Hz**. The accumulator retains fractional time and
  overdue ticks. Rendering and animation never draw from the seeded gameplay RNG.
  There are no simulated settlers yet.
- The camera crosses map edges. A diagnostic overlay shows FPS, tick count and
  the map node at the center of the window.
- Local queries classify the six incident triangles, slopes, site capacity, flag
  eligibility and forward road steps. They include committed network changes.
- The optional construction mode supports land roads, four-step waterways, undo,
  cancellation, junctions and demolition. Route probes use the recovered Gold
  weights and tie order. The flag pictures and road textures come from your installation.
- Headless replay fixtures apply commands in tick and sequence order and compare
  outcomes, pending work and the full seeded simulation state.

The [M001 verification report](docs/M001_VERIFICATION.md) covers Debian x86_64 with
Intel HD Graphics 520. The viewer rendered 48 of the 49 maps in the test installation
across all three terrain sets. It rejects the shifted layer in `AKARTE08.WLD` with
a diagnostic. M002 tests competing alignments in memory. Pixel accuracy against
DOS captures remains unverified.

## Build on Debian Linux

Use a current stable Rust toolchain with Cargo. Install the native dependencies
and build from the repository root with the checked-in lockfile.

```sh
sudo apt update
sudo apt install build-essential pkg-config libx11-6 libxcursor1
cargo build --release --locked
```

The executable is `target/release/settlers2-rs`. Building and running the default
tests require no game files. For the development checks, install rustfmt and
Clippy for your toolchain. With rustup, run `rustup component add rustfmt clippy`.

## Run with an original installation

Supply your own **German Gold Edition V1.51** installation. The loader checks the size
and build markers of the verified `S2.EXE` dated `Aug 11 1997 15:21:40`. It reads
terrain and decoration tables from that file without executing it. Other builds
need separate verification. Keep the installation outside the repository, with
`S2.EXE`, `DATA/` and `GFX/` together and the original filename case intact.
The viewer opens these files read-only. No original files are included here.

```sh
# Open DATA/MAPS/MISS200.WLD from the default installation
./target/release/settlers2-rs

# Select an installation and a winter map
./target/release/settlers2-rs --data "$HOME/Games/siedler2" --map DATA/MAPS4/KARTE02.WLD

# Inspect the default start without a display
./target/release/settlers2-rs --inspect 33 38
```

`--inspect X Y` wraps signed map coordinates and prints elevation, flags, ground
kinds, stored and computed site values, and all six movement edges. Site capacity
is independent of ownership. A fresh map has no claimed territory.

The viewer looks for the installation in this order — `--data DIR`, the `S2_DATA`
environment variable, then `$HOME/Games/siedler2`. A relative `--map` path starts
at the installation root. Absolute paths also work. Use `--help` for a summary.

| Control | Action |
| --- | --- |
| Arrow keys or WASD | Pan across the landscape |
| Left mouse drag | Move the landscape with the pointer |
| Home | Return to the first start position, or the map center if unavailable |
| F3 | Toggle the crosshair, FPS, tick count and coordinates |
| Escape or window close | Exit |

## Try a road on MISS200

```sh
./target/release/settlers2-rs --roads
```

The original maps start unclaimed. This explicit test mode assigns unclaimed
nodes to Roman player zero in memory. All edits disappear on exit. The ordinary
viewer and `--inspect` keep original ownership. Construction also requires
`DATA/MBOB/ROM_Z.LST` or, for winter, `DATA/MBOB/WROM_Z.LST`.

At the starting crosshair (33, 38), tap **F R 1 1 1 1 F** to build east.
Then **4 4 F** splits the road at (35, 38). Press **Home T 1 1 1 1 T** to
query the whole walk. The title and terminal should show cost 4 with the next
hop at (35, 38). Repeat with G for a ware cost of 24. These are routing weights.
No goods move yet.

| Key | Action in `--roads` |
| --- | --- |
| 1 through 6 | Move one node E, SE, SW, W, NW or NE. During construction, extend from the draft tip. |
| F | Place a flag, split an eligible road or finish a draft with a new flag. Leave at least one node between flags. |
| R or V | Start a land road or waterway at the selected flag. A waterway requires a swimmable edge. |
| Backspace or reverse direction | Undo the last step. Reaching a friendly flag or a legal junction completes the road automatically. |
| X | Cancel the draft or clear a route selection when idle. |
| Delete | Remove a segment at an interior node or a flag and all its incident roads. |
| T or G | Select a start flag, then press T at the destination for walking or G for wares. Searches stop above cost 250. |

## Verify

Run the standard checks and the headless clock benchmark from the repository root.

```sh
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo run --release --locked --example baseline
cargo run --release --locked --example routing
```

The optional installation tests expect the German map collection described in the
[M001 report](docs/M001_VERIFICATION.md). These tests and the viewport benchmark
also run without a display.

```sh
export S2_DATA="$HOME/Games/siedler2"
cargo test --release --locked -- --include-ignored --nocapture
cargo run --release --locked --example replay
cargo run --release --locked --example viewport
```

## Roadmap

| Milestone | Scope |
| --- | --- |
| M001 · complete | Native viewer, original terrain data and deterministic clock |
| M002 · complete | Terrain and placement queries across map seams, deterministic replay fixtures |
| M003 · complete | Flags, physical land and water roads, edits and deterministic routing |
| M004 · planned | First carrier delivery with finite capacity |
| M005–M006 | Construction, production chains, a playable settlement economy and native saves |
| M007 | Territory, military, ships, AI and campaign progression |

See the [milestone plan](docs/MILESTONES.md), [engine architecture](docs/ARCHITECTURE.md)
and [project conventions](AGENTS.md). Future logistics must preserve travel, capacity
and congestion. We will measure representative economies before optimizing them.

## References and licensing

The [source archaeology report](docs/ARCHAEOLOGY.md) records evidence from the
reconstructed Blue Byte engine and the installed game. The Rust implementation was
written after consulting that material. This project makes no clean-room claim.

[Return to the Roots](https://github.com/Return-To-The-Roots/s25client) and
[libsiedler2](https://github.com/Return-To-The-Roots/libsiedler2) provide independent
engineering references for routing, scheduling, determinism and file formats.
The [comparison](docs/RTTR_COMPARISON.md) records the revisions, license notices
and differences from Gold. Gameplay changes need separate evidence and review.

This private repository contains no Blue Byte or RttR source trees, game assets
or executables. No project license has been selected. Cargo publishing is disabled.
Before public distribution, review provenance, rights in the original material,
and dependency licenses and attribution requirements. No GPL grant for the
proprietary material is assumed.
