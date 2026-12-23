# M003 verification · 2026-12-24

**Passed on Debian 13.8 x86_64**, Intel Core i5-6300U, Rust and Cargo 1.100.1, X11 and the separately installed German Gold V1.51. The release executable is `target/release/settlers2-rs`, an x86-64 ELF PIE. SHA-256 `e4cca0af2e9d62ab3dff16161afd99e682f0efb09b90b8c77cc0e5e5659bfbc8`.

## Checks

| Check | Result |
| --- | --- |
| `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 40 passed. Seven tests require an explicit installation. |
| `cargo test --release --locked -- --include-ignored --nocapture` | 47 passed with DISPLAY unset and S2_DATA set to the installation. Repeated with `--all-targets`, zero failures or ignored tests. |
| `cargo build --release` | Passed. No new dependencies or change to the lockfile. |
| Default native smoke | MISS200 opened at 1024 × 768. Toggled F3, panned right from (33, 38) to (46, 38) and exited with Escape, status 0. Headless inspection still reported unclaimed, elevation 2 and site 0x04. |
| Native `--roads` smoke | Rejected an adjacent endpoint, undid the step, cancelled and built four steps east. Split at (35, 38). Both searches returned this next flag, walking cost 4 and idle ware cost 24. Removing a road disconnected the flags. Removing the junction left two flags and zero roads. Escape exited with status 0. See [controls](../README.md#try-a-road-on-miss200). |
| Read-only inputs | Rechecked counts and SHA-256 for all 321 source and 357 installation files. No changes. The project includes no original art, maps, reference source files or captured frames. |

## Mechanical evidence

The [reconstructed source trace](ARCHAEOLOGY.md#m003-flag-and-road-network) anchors the tests. Coverage includes all six exits, wrapped paths, stale IDs, atomic rejection, explicit and automatic coastal flag types, split and cascade removal, undo, cancellation, replay order and draft checkpoints. Walking excludes water. Ware charges include idle or busy roads and the sender-side flag load. Tests cover cost 250 exactly, changed loads, parallel roads and a new shortcut that improves a route without deleting any old edges.

A 10 × 10 network uses real two-step paths. An independent forward relaxation oracle checked four sources against 100 destinations in both modes, initially, after a bridge and after 48 seeded removals. **All 2,400 costs or unreachable outcomes matched.** Tests also check path continuity, clockwise tie order and the case where a reused temporary slot changes a tie. These verify the Rust interpretation. No trace from a running DOS instance was available.

## Native graphics checks

The three M002 camera sequence signatures remained unchanged. The new MISS200 land test checked that preview cancellation restored the flag frame, five views agreed with fresh redraws and final removal restored the original landscape. On each terrain set, an installed four-step water route connected two landing flags at ware cost 14 and excluded walkers. The signatures below cover RGB words without the diagnostic overlay.

| Scene | Inputs | FNV-1a signature |
| --- | --- | --- |
| MISS200 land, split | Start (33, 38), four east, middle flag, five camera and phase pairs in `tests/installation.rs` | `817029382b86a847` |
| MISS200 water | (19, 10), SE × 4, phase 3, palette step 2 | `69440721d41237a2` |
| MISS204 water | (119, 4), SW × 4, same phase and palette | `1bb6a8a7ca29a005` |
| KARTE02 winter water | (53, 3), E × 4, same phase and palette | `06c3967fde0ffa0a` |

The earlier corpus checks still cover 48 ordinary WLDs, 921,600 lighting values, nine known site differences and both AKARTE08 alignment hypotheses. The production loader still rejects that shifted map.

## Repeatable headless baseline

Run `cargo run --release --locked --example routing`. Grid v1 uses seed 0x5e771e, 2,304 flags, 4,464 land roads, two disconnected halves, synthetic busy and waiting values and the same 256 ordered pairs per mode. Each query starts with an empty frontier except for the destination and an inclusive bound of 250. Times include path construction. Grid setup is excluded. No cache or worker thread.

| Mode | No path in budget | Expansions, total / failed | Equal / improved candidates | Over limit | Peak frontier p50 / p95 / max | ms per query p50 / p95 / max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Walk | 139 | 228,990 / 160,128 | 215,324 / 0 | 0 | 51 / 71 / 72 | 2.10 / 5.26 / 8.83 |
| Ware | 172 | 178,256 / 139,490 | 7,102 / 35,956 | 12,632 | 54 / 77 / 85 | 1.62 / 4.23 / 7.40 |

Peak process RSS was 4,728 kB. A repeat produced identical search counts and widths, 4,780 kB peak RSS and median times of 1.43 and 1.56 ms respectively. Failed searches consumed most expansions. Preserve this comparison before considering connectivity indexes or route caching. Host load affects timings.

The [README examples](../README.md#verify) also ran headlessly. Over 101 batches of 11,520 ticks with seed 1234, clock median/p95 was 10.67/14.08 ns per tick. Replay v1 processed 3,490,560 commands at 1,720.52/2,152.80 ns per tick. The default viewport median/p95 was 1.81/5.61 ms stationary and 2.02/4.50 ms panning seven pixels. These observations set no performance targets.

**Limits.** Construction uses an in-memory ownership fixture, one keyboard cursor and Roman flags. Direct DOS pixel and input parity, mixed junction surfaces and real territory changes remain open. No actor, carrier, ware inventory, delivery throughput, road upgrades or saves are implemented. See [deviations](DEVIATIONS.md) and [milestones](MILESTONES.md).
