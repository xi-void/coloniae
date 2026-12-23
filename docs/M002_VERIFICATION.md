# M002 verification · 2026-12-24

**Passed on Debian 13.8 x86_64** with Rust and Cargo 1.100.1, X11 and the supplied German Gold V1.51 installation. The native release is `target/release/settlers2-rs`, an x86-64 ELF PIE. Its SHA-256 is `71747d242e0c5bda7404369fd3ae29ff5d689029cc52ebd56a15beb584d44d8a`.

## Checks

| Check | Result |
| --- | --- |
| `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 26 passed. The five local installation tests opt out by default. |
| `cargo build --release` | Passed. Native M002 window opened at 1024 × 768 on MISS200. Right pan moved from (33, 38) to (48, 37). Escape exited with status 0. |
| `cargo test --release --locked -- --include-ignored --nocapture` | 31 passed, zero ignored with the installation available and DISPLAY unset. The release run with `--all-targets` also passed. |
| `--inspect 33 38` on MISS200 | Elevation 2, slope 2, unclaimed, stored and computed site 0x04 (large). Negative input (-1, -1) wrapped to (63, 63). Incomplete input failed with a diagnostic. |
| Replay | Reordered batches, a simulated stall, draw order, conflicting and late inputs, pending work, frame wrap and different redraw counts checked. The rendered and headless runs agreed on the stamped trace and final checkpoint. |
| Isolation | Rechecked 321 reconstruction files and 357 installation files by count and SHA-256. No changes. No game data or captured frames bundled. |

## Independent evidence

- All **921,600 lighting values** matched the reconstructed Gold lighting calculation across 48 ordinary WLDs. **921,591 site bytes** matched. Nine differences on AKARTE02 occur at right-triangle border bits. A private in-memory control clearing just those bits matched every stored site. The game and editor paths differ here. See [source findings and uncertainties](ARCHAEOLOGY.md#m002-world-queries).
- For **AKARTE08**, the test compares two in-memory interpretations against both original planes. Appending two copies of the final height matched **11,376 light** and **17,513 site** bytes out of 18,432 each. Restoring the two zeros at the start matched **18,432 of 18,432 on both**. The production loader still rejects the shifted file. No direct observation establishes how DOS reads it.
- Nine camera moves per terrain set matched fresh redraws pixel for pixel. We ran the same test against the preserved M001 source and M002. The table gives the matching checksums over the nine RGB frames, excluding HUD. The test fixes the initial node, signed pans, tree phases and palette steps in `tests/installation.rs`. No original DOS frames were available. These are native regression baselines.

| Set | Map relative to DATA | Frame sequence checksum |
| --- | --- | --- |
| Greenland | `MAPS/MISS200.WLD` | `98bd13415a842695` |
| Wasteland | `MAPS/MISS204.WLD` | `1204add51403c1e1` |
| Winter | `MAPS4/KARTE02.WLD` | `e3da51af61d3829f` |

## Headless baseline

Run from the project root using the original installation. The [README](../README.md) includes the remaining checks.

```sh
export S2_DATA="$HOME/Games/siedler2"
unset DISPLAY
cargo test --release --all-targets --locked -- --include-ignored --nocapture
cargo run --release --locked --example baseline
cargo run --release --locked --example replay
cargo run --release --locked --example viewport
```

The clock and replay each ran 101 batches of 11,520 ticks with seed 1234. These are batch means from the final run. The replay visits the 64 × 64 MISS200 grid in row order, starting at (1, 0), using tick modulo six for the direction. Each tick schedules a site query, a land step and an explicit RNG probe in reverse sequence. The measurement includes scheduling and consuming results, excluding startup, rendering and checkpoint comparison.

| Workload | Median | p95 | Maximum | Peak RSS |
| --- | ---: | ---: | ---: | ---: |
| Clock only | 9.68 ns/tick | 11.65 | 27.62 | 1,988 kB |
| Replay v1 · 1,163,520 ticks, 3,490,560 commands | 1,229.98 ns/tick | 1,710.45 | 1,867.00 | 4,116 kB |

CPU viewport medians were 1.17 ms stationary and 2.08 ms for a seven-pixel horizontal pan. The corresponding p95s were 2.87 and 4.26 ms over 61 samples each. Host load matters. An earlier replay run measured 1,733.25 ns/tick median. These measurements set no performance target.

**Limits.** Queries operate on snapshots. No managed roads, actual flag placement, economy, routing throughput, serialized replays or game saves are implemented. The [graphics policy](ARCHITECTURE.md#two-fidelity-policies) calls for matched DOS scenes before claiming visual parity. M003 remains pending.
