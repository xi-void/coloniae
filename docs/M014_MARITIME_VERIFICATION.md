# M014 · Maritime management and cross-map loading

26 December 2026 · [Player guide](M013_TRADE_ROUTES.md) ·
[Save v13](NATIVE_SAVES.md#maritime-itineraries-v13) ·
[Original evidence](ARCHAEOLOGY.md#m014--maritime-management-and-loading) ·
[Earlier M014 measurements](M014_VERIFICATION.md)

The [one-off transport report](M014_MANUAL_VERIFICATION.md) covers the
following revision, including individual ship control, direct harbor naming,
the button width correction and [v14 continuation](NATIVE_SAVES.md#manual-vessels-v14).
The results below describe the route manager before that addition.

## Scope and evidence

The control was main at `d0e7fe199db59b050225a28ae9bc2524833a0b5b`.
The follow-up extends player-defined trade. The chart, editor and chosen
scheduling rules are authorized additions. German Gold provides the
presentation resources, original 40-place capacity, unloading order,
harbor and expedition references. The supplied comparison image informed
the chart and sidebar organization. There is no direct DOS comparison for
the extension. The [engineering comparison](M014_WIDELANDS_COMPARISON.md)
and [other maritime references](M013_MARITIME_LOGISTICS.md) apply to the
unchanged movement and routing layers. No external implementation or
graphics were imported.

The previous mouse regression was run before changing the interface.
Raw images, rendered X11 windows, binaries, logs and private saves stayed
outside the tree. Inputs came from read-only copies with isolated XDG
directories. These whole-file SHA-256 values identify the private runs.

| Input | SHA-256 |
| --- | --- |
| Control executable | `53a8576a7ebb4de3ab93c1b2fe02c68c3f972473aeb7992e03f14c96a46494e5` |
| Roman IV, four ports, tick 38,637 | `bf0dbca59d839d73c7d362472450090e22c40aef3292e2fc3b9ca4db6edf9211` |
| Roman IV, v12, tick 316,004 | `3057a475794cd72d93dc1eba0a6c4fd386a83b1447cababa77c0412472803a2b` |
| Roman IV, native v13 manual save, tick 316,234 | `7bb1addb4d5f56d4210ee1237ec992f0406293e2b410c0bcf55b59b40b3bc5c1` |

## Acceptance evidence

* **Migration.** The most developed available MISS203 copy had five
  completed harbors, four vessels and two services. Its v12 bytes survived
  decode and re-encode. A queued five-stop third route, assignments and
  names selected v13. The live and restored runs agreed on the command
  results, after a cancelled edit and after 1,024 further steps including
  another restore at offset 315.
* **Interaction.** The installed-art mouse test starts at the harbor
  (8,36), opens management, folds and restores it, adds four calls,
  changes the order, removes one, splits ore between two receivers, sets
  a full load, edits a name with ß and digits and commits. Two ships join
  one route. It switches between the full chart and the fleet, verifies
  the receiver's unloading view, pages through a full goods selection,
  opens the professions page and tries a replacement port. It cancels
  changes and a deletion, releases a ship, pauses and confirms deletion.
  The test compares whole checkpoints before submission and after
  cancellation. Seven logical
  desktops cover 640×480, 800×600, 1024×768, 854×480, 960×540, 1280×720 and
  1920×1080. The optional frame writer requires a new private directory
  under the system temporary directory.
* **Native X11.** On the 854×480 sharp fullscreen release, ordinary
  keyboard and pointer events opened Hauptauswahl, Schiffsregister and
  Handelsrouten. A route rename from Nordsee 15 to Nordsee 17 used cursor
  movement, Delete and Enter. Cargo and reassignment windows reflected
  the new name. In another run the player named Ostia, added two more
  calls, selected boards with a maximum of five from stop 1 to 3, applied
  Baustoffe 3, assigned the free ship and named it Victoria. Ctrl+S saved
  to a new scratch slot. Ctrl+O restored all three names, the selected
  operations and assignment after reopening the window. Victoria was
  waiting for goods at capture. This exercised the on-screen path without
  diagnostic commands. The separate simulation checks below cover receipt.
* **Physical custody.** On four connected synthetic docks, unload 20 ore
  at B while carrying another 15 ore for C and five miners for D. Load
  20 coal for D immediately. Reorder and remove D in transit. All four
  consignments reach the original depots. Name changes preserve simulation
  and logistics equality with an unrenamed control. Invalid connectivity,
  a dangling consignee and stale revisions leave the trial equal to a
  control after the same tick.
* **Capacity and recovery.** An unlimited through load leaves ten places
  for boards at the next call. A full intervening pickup must still be
  reached on an empty leg. Unrestricted dock stock cannot suppress finite
  inland orders. Destroying the intermediate port cancels remote bookings.
  The reconstruction fixture reinstates a completed harbor at the same
  site, then compares restored and live service for 2,000 ticks. It does
  not time the reconstruction work. Further regressions exercise expedition
  exclusion, held people and wares, reassignments, road cuts, blocked
  receivers, two-way trade, import history and automatic dispatch on a
  separate sea.
* **Session replacement.** Independent installation checks construct
  Roman IV, Europe, Greenland, Roman V, Free Play on KARTE01, Roman II
  and Roman IV again. These cover all terrain sets, different map
  dimensions and participant sets. Resume each candidate and compare
  checkpoints before and after 64 steps. Pair the previous snapshot
  with the wrong map and verify rejection leaves the current replay
  unchanged. A live Ctrl+O sequence loaded Roman III at 8,201 from
  Roman IV, then Roman IV at 316,004, retaining pause and resuming play.
  The save clock test covers the independent autosave slot and interval.

## Reproduction

Run in a private environment with the [installation variables](../README.md#verify).
Set S2_TRADE_SAVE and S2_ARCHIPELAGO_SAVE to the matching four- and
five-port copies. Set S2_MARITIME_SAVE and S2_PAN_SAVE to the three-route
v13 copy or record the different starting tick and save hash.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release
cargo test --release --locked -- --include-ignored --nocapture
S2_ROUTE_FRAMES="$(mktemp -d)" cargo test --release --locked --lib render::interface::trade::tests -- --ignored --nocapture
S2_GL_VERIFY=1 cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
S2_MARITIME_SOAK=1 cargo test --release --locked --lib trade::cycles -- --nocapture
S2_MARITIME_TICKS=100000 cargo run --release --locked --example maritime
for size in 854x480 800x600 1920x1080
do
  S2_BENCH_SIZE="$size" S2_CASES=campaign-pan,trade-pan S2_RATES=1,2,4,8,16 S2_FRAMES=180 \
    cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
done
```

See also the [other stress runs](M014_VERIFICATION.md#release-checks-and-reproduction).
The UI test exercises actual installed fonts and sprites. The campaign
example only reads its input and creates checkpoint bytes in memory.

## Results on the release build

The measured executable on Debian 13 x86-64, rustc 1.100.1, Cargo release
defaults, had SHA-256 `87d7781cbeb01455698d7538c55f582433ad6ee816e0630a31c2d7288a22ef27`.
The manual route creation and naming captures used an earlier release
(`1be76b912f9424686ad2752a1cb3c48cde78327a252c71ce552898965124d2a3`).
The later change bounds requests by usable through space, including
the case where the next call needs all 40 places.

The measured build opened that manual slot at 316,234. At 316,244 a scratch
slot with a flipped payload byte produced a checksum error. Dismissing
the dialog returned to the original chart with Ostia, Baustoffe 3 and
Victoria intact. Ctrl+O then took the same process to MISS202 at 8,201.
Selecting the autosave by Up and Enter restored MISS203 at 316,004.
P resumed play.

The first performance pass used the build before the backdrop change
(`b2acb8045b7b9fc46877521c8416e09ce92d120d3ce9b4dae8451ca2d6f93f48`).
The painter now repeats texture spans and rows. Across the two passes,
86 of 93 captured frames matched byte for byte. The seven pause views
follow an additional zoom and refit in the revised test. Every changed
pixel was within the refitted chart. With identical interactions, all
93 final debug and optimized frames matched byte for byte.

| Check | Result |
| --- | --- |
| Formatting and strict all-target Clippy | Passed |
| Regular tests | 316 library, 29 application and 1 routing pass |
| Release including ignored tests | 396 library, 50 application, 28 installation and 1 routing pass |
| Installed interface captures | 93 private frames covering the seven desktops and the developed save |
| X11 OpenGL readback | Matched CPU scaling at 533×333, 971×797 and fullscreen 1920×1080 with RGB, indexed and rotated palette inputs |
| Release examples | baseline, routing, replay, viewport, delivery, timber, economy, campaign, motion and maritime passed |
| 100,000 ticks on three synthetic services | Two ships each cycle 40 boards, 40 ore and 40 fish. The other ships share the same ports. Deliveries total 5,200 of each of the first three materials, 574 coal and 720 stone. Every vessel worked. |
| Original 100,000-tick seafaring checks | 9,600 ore, 4,080 coal and 480 boards in the dedicated test. The inland production test recorded 300 produced, 122 returned and 113 boats. |
| Road and economy checks | The congestion run and 100-site grid reached 100,000 ticks. The grid retained 1,459 deliveries, 58 exchanges and zero 2,400-tick stalls at the end. The repeated cut run ended at 44,010 ticks with no pending or stalled loads. Large economy and clustered cancellation passed. |
| Campaign and Free Play | All 19 short campaign starts succeeded. Roman II and the three Free Play settlements reached 100,000 ticks. |

The reported totals include optional tests that return early. Two private
fortress checks lacked the archived Roman II tick 24,570 input. The
other available campaign copies and the installed sound bank were used.
The opt-in X11 frame workload runs separately. The normal suite does
not measure presentation throughput.

### Private Roman IV endurance run

`examples/maritime.rs` read the manual v13 copy twice. Both executions
advanced from 316,234 to **416,234**. Step outcomes matched every tick.
Typed checkpoints matched immediately before and after each of 21 restores.
The comparisons cover the network, stocks, road actors, reservations,
workers, ships, trade progress, command queue, clock and gameplay RNG.
The maximum observed hold was five on this economy. The synthetic fleet
exercises all 40 places. Two runs produced the same activity counts.
Median and p95 step times were 0.1622 and 0.4832 ms on the first run,
0.1917 and 0.4981 ms after the drawing change. These exclude serialization
and comparison. Other release work overlapped the endurance tests.

| Route | Observed sailing legs | Legs with cargo |
| --- | ---: | ---: |
| 1 | 95 | 48 |
| 2 | 213 | 112 |
| Baustoffe 3 | 161 | 107 |

The observer counts an already sailing ship at the first sample, then
entries into sailing or changes of next port. Through goods can appear
on consecutive legs. These figures measure activity. The synthetic
inventory checks independently count actual receipts and compare
production, consumption, losses and the physical hold every 43 ticks.

## Physical X11 results

The X270 used Debian 13, XFCE on X11, Core i5-6300U, Intel HD 520,
16 GB RAM and a 1920×1080 display. Each sample started from the same
Roman IV v13 manual copy at tick 316,234. Both cases pan the landscape
seven pixels per frame. Open adds the chart, selected route and sidebar.
The presenter uses sharp fullscreen. Each case warms up for 12 frames,
then measures 180. No compiler, capture or parallel test was started
during this matrix.

Times are wall milliseconds. Frame time includes presentation and pacing.
Tick samples time the simulation step. Debt is the number of whole ticks
still due after the pump, peak and end. RSS is the process reading after
that case, including retained allocations. Cases share one process per
resolution. A short sample at 1× gives few tick observations. These
are measurements of this scene and desktop, with no universal FPS claim.

| Logical | Manager | Rate | FPS | Frame p50 / p95 / p99 / max | Ticks | Tick p50 / p95 / max | Debt | RSS MiB | Draw p50 |
| --- | --- | ---: | ---: | --- | ---: | --- | --- | ---: | ---: |
| 854×480 | Closed | 1× | 58.90 | 16.832 / 21.888 / 28.381 / 28.425 | 24 | 0.3324 / 0.7133 / 0.8404 | 0 / 0 | 177.6 | 3.736 |
| 854×480 | Open | 1× | 57.75 | 16.823 / 24.638 / 32.387 / 32.554 | 24 | 0.3340 / 2.2547 / 2.3499 | 0 / 0 | 182.4 | 6.789 |
| 854×480 | Closed | 2× | 59.04 | 16.730 / 21.133 / 27.942 / 42.768 | 48 | 0.3009 / 1.0854 / 4.5740 | 0 / 0 | 179.6 | 3.797 |
| 854×480 | Open | 2× | 58.00 | 16.678 / 23.912 / 36.825 / 42.591 | 49 | 0.3312 / 1.0013 / 2.0622 | 0 / 0 | 182.4 | 5.382 |
| 854×480 | Closed | 4× | 59.34 | 16.757 / 20.577 / 23.858 / 25.411 | 96 | 0.4252 / 1.4091 / 2.6746 | 0 / 0 | 181.2 | 4.569 |
| 854×480 | Open | 4× | 58.92 | 16.708 / 21.266 / 36.278 / 36.440 | 97 | 0.3618 / 1.0168 / 1.5417 | 0 / 0 | 182.5 | 6.915 |
| 854×480 | Closed | 8× | 59.31 | 16.710 / 21.952 / 25.229 / 25.466 | 194 | 0.4285 / 1.3795 / 4.2366 | 0 / 0 | 181.4 | 5.257 |
| 854×480 | Open | 8× | 57.40 | 16.775 / 25.812 / 34.928 / 43.240 | 200 | 0.3437 / 1.3623 / 3.4995 | 0 / 0 | 182.5 | 5.649 |
| 854×480 | Closed | 16× | 58.97 | 16.796 / 20.876 / 30.382 / 38.106 | 390 | 0.3736 / 0.9674 / 2.7957 | 0 / 0 | 181.4 | 4.960 |
| 854×480 | Open | 16× | 57.75 | 16.791 / 27.441 / 31.933 / 34.179 | 396 | 0.2825 / 1.1513 / 4.2227 | 0 / 0 | 182.5 | 4.833 |
| 800×600 | Closed | 1× | 58.97 | 16.785 / 21.478 / 26.740 / 43.416 | 24 | 0.4527 / 0.9575 / 1.0262 | 0 / 0 | 178.1 | 5.396 |
| 800×600 | Open | 1× | 58.41 | 16.850 / 20.468 / 27.845 / 37.334 | 24 | 0.3300 / 0.9843 / 1.5915 | 0 / 0 | 183.1 | 5.153 |
| 800×600 | Closed | 2× | 58.53 | 16.757 / 22.453 / 29.549 / 42.717 | 49 | 0.4554 / 1.1276 / 1.4557 | 0 / 0 | 181.1 | 4.808 |
| 800×600 | Open | 2× | 57.60 | 16.609 / 25.553 / 35.361 / 37.182 | 49 | 0.3971 / 1.4840 / 1.7218 | 0 / 0 | 183.1 | 7.699 |
| 800×600 | Closed | 4× | 59.17 | 16.809 / 21.394 / 28.879 / 34.302 | 97 | 0.4318 / 1.2213 / 4.0587 | 0 / 0 | 181.6 | 5.067 |
| 800×600 | Open | 4× | 57.71 | 16.786 / 25.474 / 33.836 / 35.948 | 99 | 0.2783 / 1.6666 / 5.9119 | 0 / 0 | 183.3 | 5.455 |
| 800×600 | Closed | 8× | 58.98 | 16.763 / 21.550 / 31.110 / 37.377 | 195 | 0.3581 / 1.1452 / 6.7078 | 0 / 0 | 181.6 | 4.239 |
| 800×600 | Open | 8× | 59.01 | 16.792 / 22.094 / 27.653 / 30.914 | 195 | 0.3094 / 0.9127 / 2.5115 | 0 / 0 | 183.3 | 4.850 |
| 800×600 | Closed | 16× | 58.44 | 16.732 / 21.481 / 32.264 / 52.846 | 393 | 0.3420 / 1.0844 / 4.5092 | 0 / 0 | 182.1 | 4.498 |
| 800×600 | Open | 16× | 58.65 | 16.711 / 23.804 / 29.599 / 35.848 | 392 | 0.2835 / 0.9004 / 1.5524 | 0 / 0 | 183.3 | 7.045 |
| 1920×1080 | Closed | 1× | 56.48 | 16.778 / 27.231 / 40.954 / 44.408 | 25 | 0.2659 / 0.5819 / 0.8727 | 0 / 0 | 184.4 | 7.719 |
| 1920×1080 | Open | 1× | 56.22 | 16.666 / 20.754 / 46.447 / 61.235 | 25 | 0.2437 / 1.1217 / 1.1402 | 0 / 0 | 195.3 | 11.519 |
| 1920×1080 | Closed | 2× | 56.55 | 16.721 / 30.595 / 45.411 / 49.300 | 50 | 0.2501 / 1.4543 / 1.7451 | 0 / 0 | 186.9 | 7.215 |
| 1920×1080 | Open | 2× | 58.04 | 16.695 / 21.929 / 44.786 / 46.201 | 49 | 0.2340 / 0.7062 / 1.8664 | 0 / 0 | 195.5 | 11.067 |
| 1920×1080 | Closed | 4× | 57.47 | 16.869 / 21.500 / 39.848 / 42.882 | 99 | 0.2501 / 0.9486 / 1.6348 | 0 / 0 | 194.3 | 7.835 |
| 1920×1080 | Open | 4× | 58.54 | 16.761 / 19.853 / 41.533 / 47.452 | 98 | 0.2330 / 0.5516 / 0.8239 | 0 / 0 | 195.5 | 10.531 |
| 1920×1080 | Closed | 8× | 56.55 | 16.703 / 25.094 / 44.411 / 45.593 | 203 | 0.2290 / 1.0259 / 3.7256 | 0 / 0 | 194.3 | 7.820 |
| 1920×1080 | Open | 8× | 58.49 | 16.627 / 20.559 / 41.772 / 45.314 | 196 | 0.2618 / 0.8129 / 1.7026 | 0 / 0 | 195.5 | 11.255 |
| 1920×1080 | Closed | 16× | 58.53 | 16.745 / 19.885 / 32.223 / 38.809 | 392 | 0.1883 / 0.8114 / 2.5928 | 1 / 0 | 194.3 | 7.426 |
| 1920×1080 | Open | 16× | 56.21 | 16.914 / 23.773 / 31.255 / 33.848 | 408 | 0.2301 / 0.7005 / 2.2784 | 0 / 0 | 195.5 | 11.481 |

### Reading the measurements

At 854×480 the open manager averaged 57.40–58.92 FPS across the five
speeds. The p95 frame time ranged from 21.266 to 27.441 ms. At 16× the
median simulation step was 0.2825 ms and RSS reached 182.5 MiB. All
30 cases ended with zero whole ticks due. One tick accumulated briefly
at 1920×1080 with the manager closed at 16×. The longest single open
frame was 61.235 ms in Full HD at 1×. Smooth averages can hide these
occasional long frames.

The initial pass exposed a large cost for the textured backdrop. At
1920×1080 and 1×, median drawing time rose from 12.083 ms closed to
29.845 ms open. With the row copies it rose from 7.719 to 11.519 ms.
Across speeds the open Full HD case went from 27.13–30.47 to
56.21–58.54 FPS. Closed timings also varied between runs, so the
difference between open and closed within each pass is more useful
than attributing the entire FPS improvement to the painter.

## Pre-integration review

The three-port regression reproduced an idle ship at tick 1,602. A
receiver accepted ore but refused boards. Forty boards scheduled for an
intermediate pickup had consumed the entire through allowance. The
allocator now checks admission for that pickup. The test delivers the
ore, reopens board admission and checks the boards, stock conservation
and deterministic continuation across a restore.

The installed mouse test now tries to release a ship during an edit,
reduces a one-unit limit to zero, applies with replacement mode selected
and selects an independent harbor after deleting the last route. A
release is disabled during editing. Minus at one excludes the item.
An accepted draft clears replacement mode. A disappearing selection
closes its confirmation before selecting any remaining route.

Startup and in-game loading share the home camera calculation. The
host drains keys queued during a successful load. A relative installation
root and resolved absolute map retain the full installation-relative
identifier for the next save.

The reviewed executable from `cargo build --release --locked` had
SHA-256 `d0c0a291151696130c7736670ee2642cf1f5f6f42baff2d7099863401c42815e`.
The X11 check at 854×480 again rejected a damaged scratch slot, reopened
the intact chart and loaded MISS202 then the MISS203 autosave. The
reviewed mouse workflow matched all 91 corresponding pre-review frames
at the seven resolutions. Formatting, strict Clippy and 348 regular
tests passed. The performance table above describes the measured build.
The release suite including ignored checks reported 397 library, 51
application, 28 installation and one routing pass. The same two fortress
checks returned early. All eight cycle regressions passed with the
100,000-tick workload and the same five delivery totals as above.
