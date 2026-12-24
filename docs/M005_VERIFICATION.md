# M005 verification · 2026-12-24

**The first board from harvested timber reached HQ at tick 3,360.** This took seven simulated minutes at 8 Hz on MISS200 with seed 1234. Two headless runs reproduced the same transition ticks, source tree, ware ID and stocks. Construction spent four boards and two stones. The mill returned one new board, leaving 41 in HQ.

The native release is `target/release/settlers2-rs`, an x86-64 Linux ELF PIE. SHA-256 `b992b6819567c88ef20e39b23f29394c24a00fb180f3ea04c6fea2015f73626e`. Tested on Debian 13.8, Intel Core i5-6300U, Rust and Cargo 1.100.1, X11 and the separately installed German Gold V1.51.

## Repeat the chain

```sh
export S2_DATA="$HOME/Games/siedler2"
cargo build --release --locked
./target/release/settlers2-rs --timber
# Same inputs without a display
cargo run --release --locked --example timber
```

Press **Enter** to start, **Tab** to toggle 16×, **Space** to pause or resume and **Escape** to exit. Watch for **NEW BOARD IN HQ**. The host can show a status a few ticks after a transition when it processes several ticks between frames. The table uses simulation ticks.

| Tick | MISS200 observation |
| --- | --- |
| 1–21 | Standard stock starts with 24 logs, 44 boards and 68 stones. Eleven stamped commands build two roads from HQ via gates (32, 41) and (35, 41) and place the hut at (32, 40) and mill at (35, 40). |
| 658 | The leveler finishes the seven-node survey. Construction can now begin on the mill. |
| 1,149 | The hut is ready. Both sites have drawn their construction materials from HQ. |
| 1,435 | The tree at (29, 41) becomes a stump. The woodcutter carries one log. The first two logs go into storage while the mill is unfinished. |
| 2,637 | The mill is ready. HQ has 26 logs. The builder is released for the return journey. |
| 2,877 | The carpenter consumes the first delivered log. |
| 3,117 | Five 48-frame intervals later, one board is ready. The carpenter brings it to the flag on the following work pulse. |
| 3,213 | The next log enters processing while the first board travels back. |
| 3,360 | The final carrier completes the entrance walk with board ID 11. HQ stocks are 23 logs, 41 boards and 66 stones. Three trees have fallen, two logs have entered processing and one board has reached storage. Both workplaces are staffed. All builders and levelers are back in stock. |

The trace retains the source of harvested timber, including through HQ. The bookkeeping convention withdraws tagged logs first. A separate scenario starts with **zero logs**, exactly four boards, two stones and one harvestable tree. After 12,000 ticks it has exactly one board, no logs and no stone. A second replay agrees at every tick across the Gold scheduler wrap. The exhausted hut and idle mill report different missing inputs.

## Checks

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release
export S2_DATA="$HOME/Games/siedler2"
cargo test --release --locked -- --include-ignored --nocapture
cargo test --release --all-targets --locked -- --include-ignored --nocapture
cargo test --release --locked --lib clustered_cancellation_and_demand -- --nocapture
for name in timber delivery baseline replay routing viewport timber
do
    cargo run --release --locked --example "$name"
done
```

- Formatting, Clippy with warnings denied and the release build passed. The ordinary suite passed 64 tests with 10 installation cases skipped. Each inclusive release run passed **74 tests** with zero failures or skips. All six headless examples completed.
- The nine pre-change German installation tests passed before work and remain green. The added installation test checks 13 fixed views, redraw after panning against a fresh renderer, four intermediate fall stages, cargo custody and checkpoint equality with an unrendered replay. It retains only native frame fingerprints.
- Synthetic tests cover rejected sites, protected entrances, tool conversion, missing stone, finite stocks, survey heights, stump decay, tied and distance-adjusted recipients, the ten-hit bound and disconnection during production. After reconnection the same blocked board reaches storage.
- A manual X11 test exposed a dropped short key press between redraws. The host now queues presses from the window callback in event order, filters held-key repeats and converts queued edits to tick-stamped commands. A new test covers multiple taps in one frame. A rapid `--hq` run with **Home R 3 3 F 5 C R 1 1 1 F 5 M Tab** placed both sites and returned the board at tick 3,360.
- The native 1024 × 768 X11 `--timber` demo started with Enter, toggled 16×, paused and resumed at tick 329, and displayed **NEW BOARD IN HQ** with 41 boards at tick 3,360. Escape exited cleanly.
- The M004 `--delivery` regression passed on an isolated X11 display (Xvfb). It paused and resumed at tick 20, delivered at tick 253 with 43 boards still in HQ and exited with status zero.
- Local SHA-256 manifests matched all 321 reconstruction files and 357 installation files. No reference sources, assets, saves, screenshots or generated executables were added to the project sources. No dependency or lockfile changes.

## Headless measurements

Elapsed times include scheduling noise on a shared host. Timing surrounds the simulation step, excluding startup, rendering and reporting. Peak RSS covers the entire example process.

| Workload | Median tick | p95 | p99 | Maximum | Peak RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| timber-v1, run 1 | 398 ns | 2,166 ns | 11,483 ns | 2,799,673 ns | 4,584 KiB |
| timber-v1, run 2 | 310 ns | 1,002 ns | 5,260 ns | 899,873 ns | 4,660 KiB |

The synthetic grid uses seed 1234, a 32 × 32 meadow, 15 flags, 22 roads, five cutters, five sawmills and 65 initial workers. Remove all links in one tick with live pickups, rebuild them and measure 12,000 further ticks. Three claims were released. **All ten buildings finished and all 39 harvested logs became 39 boards in HQ**. The 25-minute post-repair sample averaged 1.56 boards stored per simulated minute including startup and exhaustion.

The two release runs measured 138 and 158 µs for the cancellation tick. Post-repair tick medians were 3.13 and 3.35 µs with p95 of 9.67 and 12.07 µs. The 78 recipient searches made 1,170 flag checks across 62 search-bearing ticks. Those whole ticks had medians of 33.72 and 34.58 µs. The test compares indexed demand against a full scan during conservation checks. These small fixtures cannot establish performance at thousands of workers.

## Evidence and limits

[Source findings](ARCHAEOLOGY.md#m005-construction-and-timber) distinguish reconstructed rules, installation bytes and interpretations. [D20–D24](DEVIATIONS.md) describe the one-store order policy, early tree reservations, off-road ties, output backpressure, provenance tags and cosmetic approximations. The exact DOS timing and pixels have no matched live reference yet. Competing priorities, traffic conflicts, building demolition, tree growth and full-flag exchange remain unresolved or outside this milestone. No other production chains, saves or M006 features were added.
