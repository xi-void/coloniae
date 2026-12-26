# Landkarte and harbor lights on Auf hoher See

26 December 2026 · [Intermediate seafaring milestone](M013_SEAFARING.md) ·
[German minimap evidence](M013_GOLD_MINIMAP.md) ·
[Beacon diagnosis and comparison](M013_HARBOR_BEACON.md)

## What changed for players

Click the globe on the left of the bottom panel or press **L** while
running. Click anywhere on the **Landkarte** to center the view and keep
the window open. The original orange arrows indicate the view center.
Drag the title to leave the center clear. The red buttons switch player
colors, buildings and roads independently. The magnifier switches map
sizes. Right-click the picture to dismiss it. The mouse works on pause.
**M** still opens Hauptauswahl and the **Schiffsregister** locates ships.

Completed harbors show their national lights without waiting for a worker,
a delivery or an expedition. The eight national slots starting at 500
were already correct. German Gold also draws a shared flame from map
slots 740–747 at the position specified by the builder's nation. The
decoder skipped those type 4 frames and the native painter lacked that
layer. The Roman harbor uses both. Viking and African harbors use the
shared flame. The Japanese harbor uses its own animation alone.

## Native acceptance

The previous local release, SHA-256
`7f749091524fff6cbab28d93db0c732bd56b987839f231c6e38251cbad4589c4`,
left the globe inactive on the developed Roman IV map. The [fixed-camera
baseline](M013_HARBOR_BEACON.md#comparison) isolates the unchanging tip
from the working Roman windows. All inputs below were private copies of
`DATA/MAPS/MISS203.WLD` continuations. CRC32 covers the save payload.

| Input | Tick | CRC32 | Use |
|---|---:|---|---|
| `S2_SEAFARING_SAVE` | 6,733 | `b4776bde` | Earlier construction and shipping regression |
| `S2_EXPEDITION_SAVE` | 21,629 | `96d879d2` | Playtest slot 1, sailing expedition |
| `S2_SERVICE_SAVE` | 36,363 | `4c74b2bc` | Playtest slot 2, four ports and two routes |
| `S2_TRADE_SAVE` | 38,637 | `3684b870` | Four ports with idle ships, new expedition order |
| `S2_PAN_SAVE` | 223,226 | `013f307a` | Five ports, four ships, two bread and ore services |

Use a private state and configuration directory. Set 854 × 480 fullscreen
and sharp scaling. These mouse checks used a separate 1920 × 1080 X11
display. All coordinates below are logical pixels.

1. Load the service copy. Pause and click the globe. The 182 × 232
   window opens at (336,124). Click (364,194) for the home harbor at
   (8,36). Click the magnifier at (481,322) and the southern island at
   (380,331). The camera centers on (14,101).
2. Drag the title from (450,132) to (699,48). Check the arrows over
   the southern port and the light on the main view. Right-click the
   picture, resume and press L. Reopening retains the position and
   resets the size and filters. Click (746,212). Undiscovered terrain
   stays dark and the arrows clip at the corner. Visit the eastern
   coast and return home.
3. Pause again. Save with Ctrl+S to a disposable slot and reload with
   Ctrl+O. Reopen the map, recenter the home harbor and dismiss the map.
   At tick 36,610 the saved payload CRC32 was `725a9002`. The 12 × 27
   RGB tip crop at (431,99) was identical before and after reload.
   The exit report gave center (8,36).

**Release smoke through the launcher.** Run `target/release/settlers2-rs`
without arguments. On the isolated Intel OpenGL display choose
**Spiel laden**, select the expedition copy and press L. Clicking
(373,224) moved ahead of the ship into unknown water. With the window
dragged aside, the ship entered the view, uncovered the coast and
extended the visible strip of sea on the Landkarte. Pause at 21,833,
return to (8,36) and close the map by right-click. The tip changed
after resuming to tick 21,844. Escape returned to the launcher with
the correct center in the exit report.

## Automated coverage

Set `S2_DATA` to the installed German edition and the save variables
above to private paths. Tests with unavailable private inputs can
return early. Check their output.

```sh
cargo test --locked --lib minimap -- --include-ignored --nocapture
cargo test --locked --lib beacon -- --include-ignored --nocapture
```

* The seven minimap tests cover all six game resolutions, both wrap
  boundaries, even and odd rows, graded terrain, an elevated view,
  dragging, folding, resizing against the lower right edge, reopening
  and dismissal. On Der Ring, all eight filter combinations keep the
  rival HQ and entrance hidden with exploration on. With Aufklärung
  off, the vacant player slot, building precedence and road stub are
  visible as expected.
* In 128 ticks the expedition moved from (12,51) to (16,59) and uncovered
  75 additional picture samples. The service ship moved from (2,84) to
  (2,76) through known water. After a final sweep both pictures respected
  discovery and both checkpoints equaled their independently stepped
  copies without map drawing. Map interaction leaves the trade editor,
  routes, simulation and save formats unchanged.
* Three beacon tests cover decoding, 96 completed combinations of nation,
  terrain and phase, construction, bottom-edge clipping, scrolling, pause,
  a new preparation order, restore and demolition. Two Roman phases
  have exact DOS RGB checks. A separate player screenshot agrees with
  the placement of phase 7. Other combinations use installed file
  evidence. See [D82](DEVIATIONS.md#d82--landkarte-and-harbor-lights)
  for camera alignment, exploration edges and animation timing.
* The earlier 16-building inspection test initially failed only for
  the harbor. Clearing just the Roman harbor animation enable word in
  a disposable data copy recovered the previous whole-frame checksum
  `22ae61a56889b4b9`. The unmodified installation gives
  `a355795e7790d5ca` with the flame. Only that expectation changed.

## Performance and reproduction

On the ThinkPad X270, use the same release profile for both cases.
The [viewport example](../examples/viewport.rs) also measures a fully
visible 256 × 256 sheet with one HQ. It warms the picture once and
advances one tick every eight frames, including that step in the sample.
The CPU timings cover the whole draw. Each mode has 61 still frames
and 61 frames panning seven pixels horizontally per frame.

```sh
cargo run --release --locked --example viewport
S2_FRAMES=240 S2_RATES=1,2,4,8 S2_CASES=campaign-pan,minimap-pan S2_TIMING=1 \
  cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
S2_GL_VERIFY=1 S2_TIMING=1 cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
```

**Large map.** Median of the three run medians and of their p95s,
in milliseconds, after the build and other test workloads stopped.
The map adds at most 1,024 samples per live frame after opening on
this sheet. The original size needs 65,536 bytes of picture storage.
The arrow sprite moves every draw independently of the sweep.

| 256 × 256 sheet | Still median | Still p95 | Panning median | Panning p95 |
|---|---:|---:|---:|---:|
| Closed | 0.39 | 0.85 | 0.70 | 1.45 |
| Open | 1.05 | 1.96 | 1.29 | 1.94 |

**Roman IV fullscreen.** Intel HD Graphics 520 (SKL GT2), Mesa OpenGL,
854 × 480 sharp on a private 1920 × 1080 headless Sway output with
Xwayland. Each rate starts at the same tick with 84 human and 67 and
74 rival workers. Pan from the HQ seven pixels per frame. Exclude 12
warm-up frames, measure 240. The 1% low uses the three longest frames.
These are client timings on the X270 hardware. They exclude physical
panel latency. The two cases run in sequence and small differences can
reflect scheduling and CPU frequency.

| Landkarte | Rate | FPS | 1% low | Median ms | p95 ms | Worst ms | Peak tick debt |
|---|---:|---:|---:|---:|---:|---:|---:|
| Closed | 1× | 59.18 | 36.44 | 16.637 | 22.657 | 29.047 | 0 |
| Closed | 2× | 58.37 | 20.77 | 16.800 | 21.009 | 64.781 | 0 |
| Closed | 4× | 58.97 | 29.62 | 16.724 | 22.228 | 38.644 | 0 |
| Closed | 8× | 58.63 | 24.54 | 16.720 | 22.439 | 43.751 | 1 |
| Open | 1× | 59.26 | 30.84 | 16.726 | 20.366 | 43.705 | 0 |
| Open | 2× | 59.46 | 35.82 | 16.724 | 19.930 | 35.862 | 0 |
| Open | 4× | 58.43 | 22.95 | 16.731 | 21.610 | 49.881 | 0 |
| Open | 8× | 58.01 | 17.93 | 16.687 | 23.228 | 64.149 | 0 |

**Pixel verification.** The separate RGB test requires an unobscured,
resizable window. Sway initially tiled it. Floating it fixed the size,
but unredirected Xwayland readback differed on a switch to stretch at
533 × 333. Under rootful Xwayland the two windowed sizes matched and
the mismatch recurred on a fullscreen mode switch. With automatic
XComposite redirection of the root's children on that same server,
Intel OpenGL matched the CPU scaler in all 54 combinations. An
independent Xvfb run with `S2_PRESENT=gl LP_NUM_THREADS=2` also
passed all 54 using llvmpipe. These results depend on the readback
path. Direct unredirected Xwayland readback remains unresolved.

**Repeat with XComposite.** On the Intel setup that passed all pixel
checks, the same workload gave the following results. At 8× the
longest open-map frame took 50.312 ms. Both cases briefly owed one
tick. Average frame rate alone hides those delays.

| Rate | Closed FPS | Open FPS | Open 1% low | Open p95 ms |
|---|---:|---:|---:|---:|
| 1× | 58.71 | 59.42 | 38.60 | 19.821 |
| 2× | 59.24 | 59.44 | 37.23 | 21.358 |
| 4× | 58.78 | 59.18 | 29.86 | 25.082 |
| 8× | 58.57 | 58.10 | 22.34 | 25.686 |

## Verification

The [standard checks](../README.md#verify) used Debian 13 on the
ThinkPad X270, Core i5-6300U, Rust and Cargo 1.100.1, the installed
German 1.51 files and an external soundfont. Formatting and strict
all-target Clippy passed. The default locked run passed 330 tests and
ignored 122. The corrected building inspection also passed separately
with the installed files.

`cargo test --release --locked -- --include-ignored --nocapture`
reported 374 library, 49 application, 28 installation and one routing
test passing. Two private fortress cases returned early because
`S2_SOLDIER_SAVE` at tick 24,570 was unavailable. The Roman IV
regression delivered stone by 62,738 and ore by 64,875. All eight
release examples and the 100,000-tick chapter II run passed.
`cargo build --release` produced the same executable used for the
launcher check, SHA-256
`9c79f468264840a01c3c67b74d2fd47ee7ede867a329054a7213b5c475e1dbe7`.
The original native save directory matched the initial private copy
byte for byte. Captures and fixtures stay outside the repository.

All seven extended cases passed across two runs. An interrupted command
required repeating the last two. The 100,000-tick dedicated route
delivered 9,600 ore, 4,080 coal and 480 boards with three simultaneous
loads. The separate inland return test reported 1,153 deliveries. The
mill grid had 1,459 deliveries and no 2,400-tick stalls at the end.
The repeated-cut case finished after 15 cuts with no pending transfers
or 2,400-tick stalls. The other cases covered congestion, clustered
cancellation and a 100,000-tick Free Play continuation.

```sh
S2_MARITIME_SOAK=1 S2_LARGE_SOAK=1 S2_FREE_TICKS=100000 \
  cargo test --release --locked --lib -- --include-ignored --nocapture --test-threads=1 \
  congestion_soak repeated_freight_cuts linked_mills clustered_cancellation_and_demand \
  free_settlements_resume_and_develop inland_orders_cross sustained_iron_ore_route
```

## Review before integration

Three regressions failed before the fixes and passed afterward.

* Grading land across the western seam left the old shade on the map.
  The map now uses the landscape's [updated light](M013_GOLD_MINIMAP.md#what-a-pixel-means).
* An assigned vessel at (0,−1) in a malformed v12 state caused an
  out-of-bounds sea chart lookup. [Validation](NATIVE_SAVES.md#trade-routes-v12)
  now rejects invalid voyages before checking their trade assignments.
* A rejected storage order could send a waiting ship to collect ore
  before the next harbor phase. Only accepted storage orders prompt
  a route check. The four-island test compares both ship status and
  the full simulation checkpoint with a run without the stale order.

To repeat with the German installation set `S2_DATA` as above and run

```sh
cargo test --locked --lib -- --include-ignored --nocapture \
  minimap_relights validate_assigned_ship_coordinates rejected_storage_command
```

Formatting and strict Clippy passed again. The locked default suite
passed 332 tests and ignored 123. The release suite with installation
checks reported 377 library, 49 application, 28 installation and one
routing test passing. The two fortress checks still lacked the private
tick 24,570 save. All eight release examples and 100,000 ticks of
chapter II passed. The Roman IV delivery ticks matched the earlier run.

`cargo build --release --locked` produced SHA-256
`c3ceecaa2d035b94121d92597b6ed8622069b6412e6b81f30d587cd7e6246612`.
Two launcher runs at 854 × 480 fullscreen on the isolated Intel display
loaded the service copy through **Spiel laden**. Both **L** and the
globe allowed jumps to (14,101) and back. The two exit reports confirmed
(8,36). Right-click closed the map. At the home harbor, the same
12 × 27 tip sample stayed constant for 50 reads at tick 36,373, cycled
through eight distinct pictures over 50 reads during play and stayed
constant for 50 more at tick 36,395. The original saves still matched
the private copies byte for byte.

All seven extended cases passed again. The last two ran separately
after an interruption during the road cuts. The rerun finished all
15 cuts with no pending transfers or 2,400-tick stalls. The two
100,000-tick maritime cases matched the earlier delivery counts.
The separate Intel XComposite pixel check passed all 54 combinations.
One standalone repeat of the large map pan measured 0.76 ms median
and 1.39 ms p95 closed, 1.67 ms median and 3.30 ms p95 open.

The final Roman IV XComposite run used the same 240-frame pan per
speed. The slowest open-map frame took 66.451 ms at 2×. At 8× the
open map briefly owed one simulation tick. The other seven samples
recorded no tick debt.

| Rate | Closed FPS | Open FPS | Open 1% low | Open p95 ms |
|---|---:|---:|---:|---:|
| 1× | 59.52 | 59.28 | 37.68 | 20.211 |
| 2× | 58.40 | 58.83 | 23.64 | 20.837 |
| 4× | 58.67 | 58.79 | 23.66 | 20.268 |
| 8× | 58.37 | 57.44 | 18.74 | 22.774 |
