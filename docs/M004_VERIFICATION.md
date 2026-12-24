# M004 verification · 2026-12-24

**Passed on Debian 13.8 x86_64** with an Intel Core i5-6300U, Rust and Cargo 1.100.1, X11 and the separately installed German Gold V1.51. The release executable is `target/release/settlers2-rs`, an x86-64 ELF PIE. SHA-256 `4ab18763359361cf53a2bd54b19ab47418789817facfef92704540be730d5be0`.

## Repeat the delivery

```sh
export S2_DATA="$HOME/Games/siedler2"
cargo build --release --locked
./target/release/settlers2-rs --delivery
# Or run the same stamped inputs without a window
cargo run --release --locked --example delivery
```

Press **Enter** to start. **Space** pauses or resumes. With no edits, the first board arrives at tick **253** (31.625 simulation seconds). The live X11 run paused and resumed at tick 27 and gave the same result as the headless run. For manual play use [the HQ controls](../README.md#follow-a-board-from-the-hq). An independent `--hq` run with **R 2 2 F R 2 2 F B** completed at tick 238 with different input timing.

| Tick | Observed state on MISS200, seed 1234 |
| --- | --- |
| 0 | Roman HQ (33, 38), gate (33, 39), 52 helpers and 44 boards. Normal unlimited-game inventory. |
| 7, 15 | Two land segments built with ordinary construction commands. |
| 15, 47 | Helpers leave through the shared door. Their road assignments become active at 34 and 101. |
| 96, 111 | One board reserved, then withdrawn by a separate porter. Stock falls to 43. |
| 130, 152 | Porter deposits at (33, 39). First carrier picks up the board. |
| 187, 208 | Handoff at (34, 41). The second carrier takes the same board. |
| 238 | One new helper arrives and six train as privates. Stock is now 45 helpers, with two still working outside. |
| 253 | One board delivered, still owned by player zero and occupying slot zero at (35, 43). |

## Checks

| Check | Result |
| --- | --- |
| `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 55 passed. Nine installation checks opt in separately. |
| `cargo test --release --locked -- --include-ignored --nocapture` | 64 passed, none skipped. Repeated with `--all-targets`, same result. DISPLAY unset. |
| `cargo build --release` and locked rebuild | Passed. Cargo manifest and lockfile unchanged. |
| Native release | 1024 × 768. Scripted and manual delivery, F3, pan, road draft, undo, split, route probes (4 walking, 24 ware), demolition and Escape passed. An initial road smoke check lost the visible-window match. The repeat checked the specific launched window and passed. |
| Read-only evidence | Counts and SHA-256 checks matched all 321 reconstruction files and 357 installation files. No reference sources, game assets, screenshots or binary fixtures added. |

### What the tests establish

- An independent calculation from the [Gold evidence](ARCHAEOLOGY.md#m004-headquarters-and-first-delivery) matches the complete normal inventory by ID. Low and high scaling checks cover all entries. Tests cover a rejected claim with no partial changes, footprint, border, southeast stub, entrance protection, above-cap helper supply and reversed road construction.
- Each physical board is counted exactly once. Tests reconcile stock, reservations, unique cargo and flag slots, worker assignments, arrivals, training and returns. Shortages, a foreign request, a broken route, a cancelled recruit, loss of a pickup claim and road removal during carriage are covered. Immediate and delayed rebuilding preserve the same load. Eight delivered boards fill a destination. The ninth stays with the blocked carrier for the remainder of a 2,000-tick run.
- Two synthetic runs compare outcomes and full checkpoints over 600 ticks. The installed run checks outcomes, hands, positions, delivery and checkpoint agreement with a second simulation that receives no redraws. At ticks 0, 20, 78, 120, 130, 161, 187, 218 and 253, a fresh and a panned-then-restored view agree with the stored native signatures. The camera is at the gate and the palette step is zero. Roman and walker art loaded for all three terrain sets. The M002 and M003 regressions passed.

### Headless measurements

Two release runs of `delivery-v1` each measured 253 individual simulation steps, excluding setup, rendering and trace printing. Both recorded two hires, one dispatch, two pickups, one relay, one delivery and zero blocked ticks.

| Sample | Median | p95 | Maximum | Peak process RSS |
| --- | ---: | ---: | ---: | ---: |
| 1 | 161 ns | 2,068 ns | 15,930 ns | 4,300 KiB |
| 2 | 179 ns | 2,265 ns | 15,302 ns | 4,176 KiB |

The `baseline`, `replay`, `routing` and `viewport` release examples also passed. The routing example exercised 2,304 flags and 4,464 roads. The small delivery trace measures startup latency and step costs under host load. It cannot predict sustained throughput in a large economy.

## Limits

This milestone covers one uncontested HQ and land transport of boards. The fixture supplies the demand and ends at a real flag. Gold normally continues into a receiving building. There is no consuming building, production chain, mission initialization or disk persistence. State lives in the simulation and its replay checkpoints. Competing orders, multi-store selection, occupied-road splits, traffic conflicts, two-way full-flag exchange and exact DOS visuals need further evidence. A disconnected worker can remain blocked until the route is rebuilt. The conservation and scheduling decisions are recorded in [D15–D19](DEVIATIONS.md). No direct DOS timing or pixel comparison was performed.
