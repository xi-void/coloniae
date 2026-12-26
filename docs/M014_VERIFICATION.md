# M014 · Pathfinding, movement and logistics verification

26 December 2026 · [Design](PATHFINDING_AND_MOVEMENT.md) ·
[Engineering comparison](M014_WIDELANDS_COMPARISON.md) ·
[Gold trace](ARCHAEOLOGY.md#m014--routing-and-motion) ·
[Deliberate differences](DEVIATIONS.md#m014--display-sampling-and-recovery)

**Native release under review.** On the industrial grid, 100,000 ticks
took 24.3–24.6 s versus 45.3–67.1 s in the control. All 1,459 receipts
and 58 exchanges were preserved. The installed economy matched all ten
save checksums. The [X270 frame runs](#physical-x11-results) show
58.9–59.4 FPS across the five rates at 854×480 in the medium economy,
with extra draw cost and occasional slower frames. The
[acceptance limits](#acceptance-limits-and-m015-handoff) remain explicit.

The [maritime follow-up](M014_MARITIME_VERIFICATION.md) records the
subsequent candidate separately. See also the
[manual transport checks](M014_MANUAL_VERIFICATION.md) and
[Roman IV warehouse and harbor verification](M014_REPLENISHMENT.md).
The [final supply measurements](M014_CONTINUOUS_SUPPLY.md) compare that
warehouse build against independent gates. Figures below describe the earlier build.

The [waterway regression](#waterway-regression) covers automatic boat
service and the subsequent release checks on independent Roman IV saves.

## Builds and controls

The control is main at `89d730f06a55119b7f31518e893357f37feb35f9`,
after the toolbar correction. The candidate is the unstaged M014 tree.
Cargo release defaults, rustc 1.100.1, x86_64 Linux. SHA-256 values
identify the actual local binaries and inputs. No binaries, game files,
captures or private saves are part of the change.

| Item | SHA-256 |
|---|---|
| Control executable | `5d68de986712eda2cdde98cbcce6cef9d54ea9047adf7528453673a2c204118a` |
| M014 executable | `e2d36242322a35af6bc22dacfafc8d3b6fb5e89cb52889b54d515e888a84f156` |
| German S2.EXE | `9af818e837b1b34db72fe2e055e54f111a5258465d347915835488ad73051392` |
| MISS200.WLD | `9b4ae511d1c68225853a72c04c849d68bfe8d23e279dc9268022766c7e68f843` |
| AKARTE07.WLD | `b3be0f8f19e6ddbcfd3109d5edcf100c9c1dd067201bcdf2c1b06868a8312e2e` |

Both builds ran on the physical ThinkPad X270, i5-6300U, 16 GB,
HD Graphics 520, Debian 13.8, kernel 6.12.122+deb13-amd64, XFCE on
X11, Mesa 25.0.7. AC power, powersave governor. The desktop remained
in ordinary use. Load and thermal variation affect wall times and tails.
No CPU pinning, frequency changes, virtual display or manually disabled
background services. Headless results measure simulation or offscreen
rendering. Only the X11 section measures physical presentation.

For a new control build use a separate copy of the named revision.
Use the same measurement code in both copies. Apply only the benchmark
drivers, test fixtures and optional timing spans to the control. Its
renderer setter was named `military_substep`. Omit the motion example's
new moving-pixel assertion for the old renderer. All changes to the game
are independent Rust. The control was retained outside the checkout.
Test-only spans sample elapsed time and count scans on the thread
running the fixture. They never influence selection. The game has no
such instrumentation. Inclusive timings overlap. Separate runs of
the same tests without spans measure tick costs.

## Economic equivalence

Installed AKARTE07, seed 1234, ordinary stock, `schedule_economy`,
50,000 ticks. Match each issued ID to disappearance on this uncut run.
Check the count each tick against the receipt counter. The interval
includes departure and queuing. Exclude loads still in flight. These
latencies cannot classify a cancellation in a different workload.
Decode each checkpoint, resume and compare complete state including
RNG. The payload checksums are from the encoded native save.

| Tick | CRC32 in both builds | Cumulative receipts | Stored tools returned | Workers stalled ≥2,400 ticks |
|---:|---|---:|---:|---:|
| 10,000 | `c2b05d01` | 182 | 6 | 0 |
| 20,000 | `d7680d11` | 394 | 19 | 0 |
| 30,000 | `1b57b7f3` | 559 | 26 | 0 |
| 40,000 | `c7e2f97b` | 693 | 26 | 0 |
| 50,000 | `699b2550` | 811 | 26 | 0 |

Each build recorded 12 completed buildings, 30 peak workers, first
tool at HQ on tick 6,030, first meal on 7,677, 53 extractions, 590
route checks and 8,260 demand candidates. Both delivered 811 wares
in 6,250 simulated seconds. Receipt latency p50/p95/max was
248/585/1,798 ticks (31/73.125/224.75 simulated seconds). These
checks constrain gameplay effects much more tightly than wall time.

A second run continued to 100,000 ticks with `S2_LARGE_SOAK=1`.
The exhaustion count was two at 50,000 and every subsequent sample.
The next five checksums were `322a11d9`, `a3ef8986`, `363115ee`,
`fe2d6ea7` and `5bad46f4` in both builds. Output continued through
resource depletion. Each run ended with 1,396 receipts, 226/480/1,798
ticks latency, 53 extractions and no 2,400-tick stall.

## Interrupted freight

The coin regression cuts only the road under a loaded carrier and
retains both flags. Branches exercise immediate rebuilding, a five-step
detour, no rebuild, destruction of the recipient, and temporary isolation
with admission closed for 500 ticks. It reloads at the cut and again
after the intervention, advances twins for 2,400 more ticks, checks
custody until deposit, follows adjacent steps and checks conservation
throughout. Reconstruction and the detour yield one promotion. The other
three cases put the coin back in stock. Existing tests also cover an
intermediate full flag, reverse-load exchange, invalidated claims and
replacement of a split hop.

A separate reduced case exposed a real wait. Eight final board deliveries
occupied the home flag indefinitely. A returning helper held a ninth
board for a disconnected flag. Before the fix, linking that flag still
left the board in hand 200 ticks later. The same test now checks the
initial wait, reconnects, saves and reloads, then observes the carrier
and board at the other end without displacing any original slot.
This deliberately starts at the post-interruption state. It isolates
the full gate from the 240-tick reconstruction boundary. The fix is
limited to the [return path](DEVIATIONS.md#m014--display-sampling-and-recovery).
It cannot cure true isolation, a refused admission or an entirely
saturated network.

## Road and field workloads

`examples/routing.rs` builds grid-v1 with seed 6190878 on a synthetic
128×128 sheet, 2,304 flags and 4,464 two-step roads split into disconnected
halves. The same 256 pairs run in each mode with the same queue and usage
values and cost limit 250. The first call pays any index and label setup.
A successful route still needs its exact road chain. Many failed queries
are now connectivity checks, so a mixed median is misleading.

| Mode | Failures in both | Control expansions | M014 expansions | Failed expansions before → after |
|---|---:|---:|---:|---:|
| Walk | 139 | 228,990 | 68,862 | 160,128 → 0 |
| Ware | 172 | 178,256 | 63,372 | 139,490 → 24,606 |

The remaining failed expansions are reachable components where a cheap
enough route was absent. The independent small-grid oracle checks costs
by forward relaxation and checks complete routes with a separate linear
slot search. It includes both modes, repeated edits, live load, asymmetric
charging and limits 0, 12, 65 and 250. Unit cases cover six exits,
parallel segments, mixed connectivity, tie order, disconnected then
reconnected suppliers, slot reuse, cold clones and generation wrap.
A component label can reject a crossing. It cannot certify affordability.

### Search cost and memory

Three alternating control/candidate process pairs without profiling.
Each cell gives the median of the three run statistics in microseconds.
The hit and miss columns are separate medians. The Walk first call also
constructs the candidate graph. Ware reuses it and initializes mixed
labels. The first pair paid an especially high scheduling cost. Retain
the first query in the aggregate.

| Search | First | Mean | All p50 | All p95 | Success p50 | Failure p50 |
|---|---:|---:|---:|---:|---:|---:|
| Walk control | 2,332 | 1,811 | 1,548 | 3,695 | 1,098 | 2,067 |
| Walk M014 | 2,373 | 52 | 1.37 | 144 | 86.7 | 0.65 |
| Ware control | 1,779 | 1,206 | 1,232 | 2,034 | 815 | 1,329 |
| Ware M014 | 60.9 | 129 | 1.51 | 470 | 254 | 0.96 |

Peak RSS rose from 4,684 to 5,280 KiB. In a separate run a process-local
glibc counter wrapping malloc, calloc and realloc counted 180,225 calls
before and 23,627 after, down 86.9%. This counts the entire single-threaded
routing example, including construction, startup, formatting and returned
paths. It excludes stack space and does not measure live bytes. For a
repeat, count those three libc entry points for the release routing
example only. Timing results exclude the counter. Scratch retains the
largest visited array and heap capacity. The adjacency and component
labels trade additional resident memory and first-use work for cheaper
later requests. No route-answer cache or simulation thread was added.

In the same three alternating pairs the 50,000-tick installed economy
used the following microseconds per tick. The last column is the highest
single tick observed across all three runs. Timing encloses `Replay::step`
alone, excluding the receipt and snapshot diagnostics.

| Build | Mean | p50 | p95 | p99 | Worst | Median peak KiB |
|---|---:|---:|---:|---:|---:|---:|
| Control | 3.23 | 1.46 | 11.26 | 35.00 | 13,498 | 6,964 |
| M014 | 2.42 | 1.30 | 6.11 | 28.35 | 2,671 | 6,988 |

### Profiles and scheduling

One matched pair per fixture with inclusive timing enabled. Values are
milliseconds summed across calls. Calls count actual frontier starts
after any connectivity rejection. Expanded counts exclude a successful
terminal hit. The fixtures include their own restored twins and fixed
probes in both runs. These are measurements of an entire test invocation.
Small timing differences are within desktop noise.

| Fixture and span | Calls before → after | Expanded before → after | ms before → after |
|---|---:|---:|---:|
| 16 suppliers, road scans | 8,192 → 512 | 1,047,529 → 7,676 | 1,252.48 → 1.10 |
| Board selection including stock checks | 256 → 256 | | 663.16 → 10.35 |
| Hiring including eligibility | 256 → 256 | | 637.95 → 1.03 |
| Outdoor trails | 32 → 32 | | 113.02 → 9.53 |
| Small mills, road scans | 7,199 → 7,199 | 230,098 → 230,098 | 247.35 → 83.98 |
| Small mills, worker passes | 31,250 → 31,250 | | 726.32 → 441.78 |
| Small mills, freight dispatch | 1,953 → 1,953 | | 57.50 → 16.44 |
| Small mills, road edits | 623 → 623 | | 2.66 → 1.05 |
| Six cuts, road scans | 5,598 → 5,446 | 181,797 → 173,523 | 163.07 → 45.88 |
| Six cuts, road edits | 659 → 659 | | 5.59 → 2.38 |
| Six cuts, rerouting | 187 → 187 | | 3.60 → 1.01 |
| Six cuts, outdoor navigation | 14 → 14 | | 18.72 → 1.51 |
| HQ assault, military pass | 415 → 415 | | 0.131 → 0.118 |
| Frontier contest, military pass | 400 → 400 | | 0.086 → 0.082 |
| Inland and sea, road scans | 91,159 → 23,552 | 162,688 → 22,128 | 55.10 → 11.09 |
| Inland and sea, maritime freight | 199,902 → 199,902 | | 241.43 → 236.78 |
| Inland and sea, water routes | 794 → 794 | | 78.47 → 85.38 |
| Trade, maritime freight | 101,500 → 101,500 | | 117.64 → 100.81 |
| Trade, water routes | 616 → 616 | | 57.76 → 54.11 |

The supplier fixture gives 16 independently stocked gates on a 16×16
four-step grid, 256 successive board reservations and 256 hiring probes.
The complete sequence of chosen source pairs has CRC32 `1f1e9103` in
both builds. Time including reservation setup fell from 1,302.16 to
11.72 ms. The 32 terrain probes still cover 432 steps. These probes
isolate selection and walking. The real dispatch and hiring paths run
in the settlements below. Outstanding reservation counting is now a
larger share of supply time. An incremental reservation index would need
explicit tests for rejection, cancellation, reallocation and restore.

In the 30,000-tick small economy both builds completed 16 mills, with
133 peak workers, 112 staffed roads, 518 receipts and two exchanges.
The six-cut case saw 120 receipts during recovery and ended without
a 2,400-tick stall. The military profiles did not justify changes to
the battle scheduler. The water search counts are unchanged. Maritime
timings moved in both directions. No maritime optimization is claimed.

## Long and dense economies

The industrial case starts with 1,500 helpers, 1,000 each of boards,
stone and grain, 100 builders and 100 millers on a 128×128 synthetic
sheet. Seed 1234. Recruit through the normal exit for 100 sites on
576 flags and 1,104 four-step roads. Every 5,000 ticks validate demand
and conservation, encode and resume, compare state and run up to 250
ticks with the restored twin. Timing excludes that extra twin step.
After 100,000 ticks both builds had completed 38 mills, staffed all
1,104 roads, reached 1,209 peak workers and made 58 exchanges, 1,459
deliveries and 638 stored flour. The final window had 216 receipts,
16 queued requests and no worker stalled for 2,400 ticks. All 20 saves
round-tripped. The last was 397,410 bytes in each build.

| Release run | Wall seconds | Tick p50 / p95 / p99 µs | 128 route probes p50 / p95 / p99 µs | Peak KiB |
|---|---:|---|---|---:|
| Initial control | 67.06 | 498 / 1,623 / 2,896 | 744 / 1,607 / 2,051 | 15,076 |
| Later control repeat | 45.29 | 339 / 1,036 / 1,608 | 652 / 859 / 1,385 | 15,056 |
| M014 installation run | 24.34 | 185 / 503 / 1,126 | 227 / 448 / 594 | 15,432 |
| M014 standalone repeat | 24.64 | 187 / 506 / 1,137 | 165 / 237 / 314 | 15,608 |

All probe sets expanded 65,322 vertices. The probes are connected
freight searches using the actual final loads. Wall time includes
construction, validation, snapshots, twin continuations and the probes.
Comparisons span different desktop loads.

* **Dynamic infrastructure.** The same large grid alternates removing
  one HQ approach and removing both, waits 160 ticks with a restored
  twin per cycle, rebuilds and checks inventory and reservations. Both
  builds saw 15 cuts over 44,010 ticks and exactly the same 12 window
  totals (8, 18, 3, 3, 5, 0, 0, 4, 4, 0, 0, 2). The unassigned count
  peaked at 11. Several windows with a full HQ flag had no receipts
  and up to 14 aged workers. The last 6,000 ticks brought 23 receipts
  and zero pending or stalled. Standalone wall time 48.70 → 6.39 s,
  peak RSS 13,156 → 13,504 KiB. A later control repeat took 34.91 s
  at 13,208 KiB. The M014 installation run took 10.14 s.
* **Congestion.** Two restored copies of the crowded entrance ran for
  100,000 ticks with specialist orders reissued every 5,000. Eight
  original loads drained, 80 distinct departures completed the checks,
  and each window ended with one worker and no 1,000-tick stall.
  Standalone wall time 40.38 → 4.03 s, peak RSS 7,716 → 7,628 KiB.
  A later control repeat took 26.91 s at 7,908 KiB. The M014
  installation run took 4.36 s.
* **Shipping.** At 100,000 ticks the combined road/sea fixture retained
  1,153 receipts, 300 boards produced, 122 returns and 113 boats in the
  test counters. The independent trade fixture reported 9,600 ore,
  4,080 coal and 480 boards with three simultaneous movements in both
  builds. The existing trade policy, chart and vessel scheduling remain.
* **Multiple settlements.** A 100,000-tick Der Ring run with three
  opponents reached 41/55/61 buildings and 89/115/127 workers by side,
  saved, loaded and continued. Roman II reached 100,000 ticks with 27
  ready opponent sites, 50 workers and zero rejected commands. Its
  median/p95 tick was 8.73/56.74 µs. The session was still in progress.

### Dense two-step roads

A separate 256×256 synthetic sheet starts with a helper carrying one
board on each two-step segment. The two grids use 2,601 flags and 5,000
segments or 5,184 flags and 10,000 segments. The first tick asserts all
workers are simultaneously in motion. Each load reached its specified
flag on tick 33. At tick 96 the fixture checks every ID against the
corresponding flag slot. At 192 it checks the original worker count with
no cargo or outstanding wait. This tests a burst of moving actors and
idle service with real occupancy. It bypasses recruitment and cannot
stand in for a 10,000-worker self-sustaining town. The first 96 ticks
include a return to the midpoint and idle time. The second 96 have no
new orders.

The table gives median statistics across five additional process pairs
without spans, alternating launch order. Within each 96-tick block it
uses ranks 48, 92 and 96. This small block makes the 99th percentile
the worst sample in the block. The test only asserts the total delivered
at tick 96. The reported arrival range comes from the actual receipt
fields.

| Workers and interval | Control p50 / p95 / max ms | M014 p50 / p95 / max ms |
|---|---|---|
| 5,000 first | 2.20 / 3.72 / 4.53 | 1.80 / 2.43 / 3.61 |
| 5,000 idle | 2.76 / 4.10 / 4.54 | 2.01 / 2.45 / 3.39 |
| 10,000 first | 4.68 / 7.57 / 8.45 | 4.08 / 5.85 / 8.11 |
| 10,000 idle | 5.87 / 7.60 / 8.28 | 4.34 / 5.52 / 6.72 |

Median peak RSS for both sizes in one process was 20,376 → 20,296 KiB.
Median wall time was 1.52 → 1.15 s. Empty service still visits every
actor in order. With profiling on, a noisy first pair even saw worker
time rise from 1,535 to 1,616 ms across 384 passes. The later repetitions
clarify the typical tick change. At 16×, 7.81 ms of real time is available
per logical tick before rendering and other work. Some individual 10,000
worker ticks still exceed that interval. No sustained 16× claim follows.

## Display schedules and latency

The motion driver starts from the first moving loaded road carrier in
the MISS200 board delivery, tick 153 at (34,40). It fixes the 854×480
view and palette phase, freezes elapsed time while panning and returning,
then samples one synthetic second per rate from a decoded snapshot. Each
case catches up headlessly to the same tick 281 and checks the full
checkpoint against the undrawn run. One board arrived. All first-frame
pixel CRCs are `f440e6dc`, including on the control.

The table counts changes over adjacent frame pairs **within the same
simulation tick**. The control changed zero such pairs in this scene.
A dash means no pair shared a tick. Whole-pixel rendering necessarily
repeats some positions at high refresh.

| Simulated FPS | 1× | 2× | 4× | 8× | 16× |
|---:|---:|---:|---:|---:|---:|
| 30 | 12/22 | 14/14 | — | — | — |
| 60 | 13/52 | 24/44 | 27/28 | — | — |
| 120 | 13/112 | 26/104 | 46/88 | 51/56 | — |

The endpoint test covers all six planar directions, shifts representative
of doors, rises −5 through +5, four speeds and short final steps. Every
intermediate coordinate lies monotonically between the original signed
endpoints. A one-tick history displays decisions up to 125 ms late at
1×, 62.5 ms at 2× and 7.8125 ms at 16×. The selected display samples
only the already committed walk, with no such extra delay. This measures
algorithmic delay. It cannot determine keyboard-to-panel latency.

For the projected 56-pixel level test, one speed debit has already
occurred at the first sample. Error is mean absolute deviation from a
constant-speed line in logical pixels, truncated to hundredths. The
history variant holds the starting pixel until history is available.

| Synthetic FPS | Hold the tick | Previous to current | Current to bounded next |
|---:|---:|---:|---:|
| 30 | 1.84 | 3.84 | 0.32 |
| 60 | 1.81 | 3.83 | 0.31 |
| 120 | 1.80 | 3.82 | 0.31 |

The same 15 schedules per scene also ran on three private copies. Each
case checks restored state, first-frame repeatability, camera return
and equality with an undrawn continuation. The initial CRCs matched the
control. Counts below are whole-frame changes at 60 FPS and 1×. Other
moving actors can contribute. A ship already used substeps in M013.

| Scene | Start → final tick | Camera | Initial CRC | Before → after, of 52 |
|---|---|---|---|---|
| Roman III fortress | 8,441 → 8,569 | (23,104) | `83074016` | 37 → 51 |
| Roman IV service near seam | 36,363 → 36,491 | (2,84) | `36139a89` | 12 → 12 |
| Roman IV expedition | 21,629 → 21,757 | (12,51) | `75ac7226` | 11 → 11 |

The Roman III occupation check separately observed six arrivals at offsets
194, 242, 290, 338, 386 and 434 with 16 porters at each tested speed
(1× through 8×). In the service check the ship moved from (2,84) to
(2,76). These runs exercise wrapped views and loaded movement. They
cannot establish that every seam crossing, doorway, turn and shadow
matches a DOS capture.

## Physical X11 results

Internal 1920×1080 display at 60 Hz. Each run checked the actual
fullscreen 1920×1080 client and the Mesa Intel HD 520 OpenGL presenter.
Sharp scaling fills the panel for 854×480 and preserves the 4:3 view
for 800×600. Full HD uses a test-only logical surface. Player settings
are unchanged. These are intervals between host presentations, including
wait and polling. No photodiode or scanout measurement was made.

For the medium case start AKARTE07 at HQ with seed 1234, normal stock
and the exact economy driver. Advance headlessly to 30,000 ticks (28
workers). Each rate starts from the same saved state. Exclude 12 warm-up
frames with no simulation, then measure 120 frames with the real
accumulator and normal 6 ms host budget. Run the three logical sizes
in order, in four passes (control, M014, M014, control). The inputs and
command stream are identical. An equal number of presentations can
cover different numbers of ticks. See the separate fixed-tick checks
for gameplay equivalence. There was no active compilation during this
matrix.

The [per-run CSV](M014_FRAME_TIMES.csv) includes mean FPS, 1% lows, frame
and tick p50/p95/p99/max, peak and ending debt in whole ticks, CPU as
percent of one core, process RSS in KiB at sample end, median draw,
scale and submission times, achieved ticks/s and debt clearance. OpenGL
accounts for scaling at submission. A zero scale column means no CPU
scaling pass. Debt clearance measures the longest time from the first
indebted presentation to a later debt-free presentation in the sample.
The final column counts consecutive indebted frames still outstanding.

The table pools the 240 intervals per build, resolution and rate for
the economy. Pan and the intermediate combat rates use 120 frames per build.
Combat at 1× pools 240 and at 16× pools 360 after a repeat of the
largest spikes. The first pair in each build is **average FPS / 1% low**. Timing
columns give **p50 / p95 / p99 / worst** in ms using nearest ranks. The
low is the reciprocal of the mean of the slowest 1%, rounded up to a
whole frame. Three slow frames determine it in a pooled medium sample,
so small changes in the tails deserve caution.

| Case and rate | Control FPS | Control frame ms | M014 FPS | M014 frame ms |
|---|---:|---|---:|---|
| 854×480 1× | 59.1 / 29.0 | 16.8 / 20.6 / 24.9 / 44.7 | 59.1 / 31.5 | 16.8 / 20.8 / 24.5 / 45.1 |
| 854×480 2× | 59.0 / 30.5 | 16.8 / 22.8 / 29.4 / 37.6 | 59.4 / 41.3 | 16.7 / 20.5 / 23.7 / 25.3 |
| 854×480 4× | 58.9 / 31.0 | 17.2 / 23.2 / 27.2 / 38.9 | 59.0 / 30.4 | 16.9 / 21.0 / 24.6 / 45.8 |
| 854×480 8× | 59.6 / 37.7 | 16.8 / 20.3 / 25.7 / 28.2 | 59.1 / 38.1 | 16.8 / 20.4 / 23.5 / 28.7 |
| 854×480 16× | 59.3 / 32.5 | 16.8 / 19.9 / 24.4 / 42.6 | 58.9 / 31.3 | 16.8 / 21.2 / 25.6 / 39.5 |
| 800×600 1× | 59.3 / 37.1 | 16.8 / 21.1 / 26.1 / 27.6 | 59.3 / 38.6 | 16.8 / 19.9 / 24.4 / 27.9 |
| 800×600 2× | 59.2 / 34.4 | 16.8 / 21.8 / 25.8 / 33.4 | 59.1 / 33.4 | 16.8 / 20.9 / 25.0 / 33.0 |
| 800×600 4× | 59.0 / 28.5 | 16.6 / 22.5 / 27.3 / 49.5 | 59.2 / 38.3 | 16.8 / 20.9 / 25.3 / 26.7 |
| 800×600 8× | 59.1 / 35.5 | 16.9 / 20.1 / 23.9 / 33.7 | 58.7 / 27.4 | 16.8 / 20.6 / 29.3 / 41.7 |
| 800×600 16× | 58.8 / 31.0 | 16.8 / 21.4 / 26.0 / 43.2 | 59.3 / 38.4 | 16.8 / 19.4 / 25.5 / 26.6 |
| 1920×1080 1× | 59.0 / 36.2 | 16.8 / 21.4 / 24.9 / 29.7 | 58.4 / 24.7 | 16.7 / 20.9 / 30.4 / 51.8 |
| 1920×1080 2× | 58.4 / 25.5 | 16.7 / 22.9 / 33.9 / 49.2 | 59.2 / 37.0 | 16.7 / 19.9 / 26.7 / 27.5 |
| 1920×1080 4× | 58.8 / 26.8 | 16.6 / 21.2 / 28.8 / 48.4 | 58.0 / 29.6 | 16.7 / 23.4 / 31.2 / 35.2 |
| 1920×1080 8× | 58.7 / 27.9 | 16.7 / 20.7 / 29.0 / 48.2 | 57.5 / 27.0 | 16.8 / 23.2 / 36.3 / 38.2 |
| 1920×1080 16× | 58.7 / 29.7 | 16.8 / 19.9 / 25.9 / 46.0 | 58.7 / 31.6 | 16.8 / 19.9 / 27.1 / 38.4 |
| 854×480 combat 1× | 59.0 / 30.0 | 16.8 / 21.7 / 29.1 / 36.0 | 59.3 / 35.9 | 16.8 / 22.1 / 27.4 / 28.6 |
| 854×480 combat 2× | 59.4 / 44.2 | 17.0 / 21.2 / 22.4 / 22.8 | 59.1 / 33.2 | 16.7 / 22.4 / 27.2 / 33.0 |
| 854×480 combat 4× | 59.4 / 36.2 | 16.6 / 22.5 / 25.5 / 29.8 | 59.3 / 42.5 | 17.1 / 22.7 / 23.3 / 23.7 |
| 854×480 combat 8× | 58.5 / 28.4 | 16.8 / 20.8 / 31.4 / 39.1 | 58.1 / 21.5 | 16.8 / 22.4 / 42.6 / 50.4 |
| 854×480 combat 16× | 58.4 / 24.0 | 16.8 / 22.0 / 34.3 / 51.6 | 58.3 / 21.0 | 16.8 / 23.1 / 37.4 / 52.4 |
| 854×480 campaign-pan 1× | 59.0 / 32.6 | 16.7 / 26.0 / 29.7 / 31.6 | 59.1 / 38.9 | 16.8 / 19.3 / 25.5 / 25.8 |
| 854×480 campaign-pan 16× | 57.9 / 23.5 | 16.8 / 27.4 / 34.6 / 50.4 | 57.6 / 25.6 | 16.8 / 24.4 / 37.5 / 40.7 |

The combat scene uses the Roman II dispatch save, three barracks orders
and a 450-tick approach. The pan starts at the HQ in the Roman IV
service save and moves seven logical pixels per frame. The camera moves
at display frequency. Both scenes stress different paths from a fixed
view of the medium economy.

```sh
export S2_TIMING=1 S2_PRESENT=gl XMODIFIERS=@im=none
for size in 854x480 800x600 1920x1080
do
    S2_BENCH_SIZE="$size" S2_FRAMES=120 S2_CASES=medium \
        S2_RATES=1,2,4,8,16 S2_TRACE_FRAMES=1 \
        cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
done
S2_GL_VERIFY=1 cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
S2_PAN_SAVE="$S2_SERVICE_SAVE" S2_FRAMES=120 S2_CASES=combat,campaign-pan \
    S2_RATES=1,16 S2_TRACE_FRAMES=1 \
    cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
for rates in 1,2,4,8,16 16
do
    S2_FRAMES=120 S2_CASES=combat S2_RATES="$rates" S2_TRACE_FRAMES=1 \
        cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
done
```

**Reading the numbers.** The 1-minute load average sampled at each main
launch ranged from 3.62 to 4.70. Thermal zone 0 ranged from 60 to 76 °C.
The separate OpenGL pixel comparison passed at 533×333, 971×797 and
1920×1080. The fullscreen tests used the same display backend throughout.

At 854×480 and 1× the two control draw medians were 1.51 and 1.55 ms
versus 3.58 and 3.53 ms with interpolation. CPU rose from 18.6–20.4%
to 28.4–29.5% of one core. This is the cost of repainting between
ticks. Mean FPS was essentially unchanged. Over all five speeds peak
sampled RSS for this view was 183,268 → 183,512 KiB. At full HD the
corresponding peak rose from 195,804 to 196,880 KiB. Full HD at 1×
had a worse low and at 8× missed more presentation intervals. The
short samples cannot establish a universal pacing improvement.

All 60 medium windows had zero whole ticks of debt after every pump.
At primary resolution M014 tick p50 was 0.017–0.038 ms, p95 at most
0.098 ms, worst 0.380 ms. Across all medium sizes the 16× request
for 128 ticks/s yielded 126.9–127.6 observed ticks/s. Elapsed time is
accrued before simulation and the denominator includes the final draw
and presentation. A fractional remainder can also be present. The
fixed-duration headless schedules check the exact tick counts.

**Conquest is still visible.** At 16× the three control launches had
worst frames of 39.2, 51.6 and 31.6 ms. M014 recorded 52.4, 48.4 and
28.1 ms. The pooled combat low fell from 24.0 to 21.0 FPS. In the first
M014 run the frame ending at tick 49,970 included 7.44 ms wait/poll,
21.95 ms simulation and UI, 21.83 ms drawing and 1.23 ms submission.
The frame at 49,938 also exceeded 52 ms. These are the same ownership
events as the [M013 spike investigation](M013_SPIKES.md). A shorter
repeat had much smaller durations in both builds. Repainting between
ticks alone cannot explain a stall at a conquest tick. The profiles
isolate the frames, but cannot attribute the variation to a single
function or prove a steady improvement.

Across those 16× combat samples, peak whole ticks due went from five
to two, longest observed debt clearance from 36.409 to 14.237 ms.
All windows ended debt-free. The pan had one tick of debt in the
control and none in M014. These short physical samples are evidence
against sustained backlog in the tested scenes. They leave the slow
end of high-speed combat open for further profiling.

## Release checks and reproduction

Use the [repository verification commands](../README.md#verify) in the
project root. Keep S2_DATA pointed to the read-only installation. The
private paths are optional and must identify the matching copies. Keep
S2_PROFILE, S2_LARGE_SOAK and display flags unset outside the indicated
commands.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release
cargo test --release --locked -- --include-ignored --nocapture
for name in baseline routing replay viewport delivery timber economy campaign motion
do
    cargo run --release --locked --example "$name"
done
S2_LARGE_SOAK=1 cargo run --release --locked --example economy
for name in sustained_iron_ore_route inland_orders_cross
do
    S2_MARITIME_SOAK=1 cargo test --release --locked --lib "$name" -- --nocapture
done
cargo test --release --locked --lib clustered_cancellation_and_demand -- --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib congestion_soak -- --nocapture
for name in linked_mills repeated_freight_cuts
do
    S2_LARGE_SOAK=1 cargo test --release --locked --lib "$name" -- --ignored --nocapture
done
S2_FREE_TICKS=100000 cargo test --release --locked --lib free_settlements_resume_and_develop -- --ignored --nocapture
S2_SESSION=2 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign
for name in supplier_grid dense_carriers marching_into garrisons_contest inland_orders_cross sustained_iron_ore_route linked_mills repeated_freight_cuts
do
    S2_PROFILE=1 S2_MARITIME_SOAK=1 cargo test --release --locked --lib "$name" -- --include-ignored --nocapture
done
```

Formatting and strict Clippy passed. Debug reported 338 passes and 125
ignored. Release including ignored reported 385 library, 49 application,
28 installation and one independent routing test, zero failures.
Counts include tests returning early when optional inputs are absent.
The release examples ran against the installation. The normal campaign
example opened all 19 sessions for 160 ticks each. Neither the smoke
test nor that short run represents campaign completion.

Private inputs exercised dispatch (49,396), defeat (53,567), occupation
(8,201), stranded freight (63,124), seafaring (6,733), expedition
(21,629) and service (36,363). The optional Roman II soldier copy at
24,570 and developed four-port trade copy were unavailable. Four
fixture-dependent test bodies reported those skips. The existing
automated trade fixture and the occupation checks above remain separate
evidence. Installation checks used the configured external SoundFont.
No audio code or music changed.

### Ordinary X11 smoke

Started the release with `--silent --fullscreen --resolution 854x480 --scaling sharp`
and isolated XDG config and state. Used keyboard input in the ordinary
German startup menu, selected **Letztes Spiel fortsetzen** with a single
copied Roman IV slot and observed the game resume at 36,363. V cycled
1× → 2× → 4× → 8× → 16× → 1×. P paused at 36,813, then resumed and
the camera panned. The X11 log identified Mesa Intel HD Graphics 520.
I inspected samples from the game's own window with workers, roads,
loads and donkeys visible. Captures stayed outside the checkout.
The launch used menu automation on the physical machine. Human assessment
of continuous pacing and matched German DOSBox frames remain open.
The smoke ran during compilation and is excluded from FPS comparisons.

## Acceptance limits and M015 handoff

The measurements support the routing and field changes and the bounded
civilian display sample. They also show a trade-off. Painting moving actors
more often raises the CPU cost at 1×. Large edits and conquest can still
interrupt a frame. Retain the single-threaded clock and real freight
capacity. Profile object-layer redraw, reservation counting and worker
visits before adding a new scheduler, speculative paths or threads.
Measure component relabels under frequent split/rejoin traffic separately
before adopting a dynamic-connectivity algorithm. The current profiles
combine maintenance with ordinary work and do not provide a per-invalidation
or per-allocation-site breakdown.

Open verification includes the missing private cases, human pacing
review and matched DOS frames. A 60 Hz display cannot provide physical
120 Hz verification. The local DOSBox executable was unavailable.
Frame differences establish sub-tick movement. Some visual artifacts
could remain. In particular retain focused checks on diagonal loaded
donkeys, upgraded junctions, opposing shadows at doors, fog boundaries
and interruptions just before a handoff. The M013 campaign and
presentation backlog remains open independently.

For **M015**, use the planned Roman V *Im Ödland* (MISS204.WLD) save as
a new control when available. Record the pre-shot garrison, supply,
ownership and affected flag IDs. Trace Gold's target selection, costs,
firing, projectile timing, hit and destruction handlers first. Resume
before launch and in flight, then compare the affected territory, roads,
displaced workers, reservations and loads at each impact. Reuse the
three-conquest frame trace to isolate ownership work from redraw. Keep
catapults out of these M014 results. AI planning remains M016. No new
civilian or inventory capture policy follows from this work.

## Waterway regression

26 December 2026 · [Gold handlers](ARCHAEOLOGY.md#m014--boatmen-on-short-waterways) ·
[Recovery decisions](DEVIATIONS.md#m014--waterway-service) ·
[Native save v15](NATIVE_SAVES.md#waterway-service-v15)

**Both existing waterways staffed themselves after loading.** The player
issued no building, recruitment, production, dispatch or shipping orders.
The longer crossing carried fish to a gold mine and returned gold in the
opposite direction. The shorter one ended at an isolated landing and had
no through demand. Its idle boat is expected.

### Baseline before the fix

The primary fixture was an untouched copy of Roman IV, MISS203.WLD,
slot 6, sequence 33, native v14, tick 83,561, phase 2,922, payload CRC32
`a9933438`. Work used private copies and isolated XDG directories. The
originals, executable, maps, graphics and screenshots stay outside Git.

| Road | Origin flag and node | Interior nodes in order | Destination flag and node |
|---|---|---|---|
| 229 | 28 at (8,37) | (9,38) | 164 at (9,39) |
| 295 | 120 at (40,36) | (40,37), (41,38), (41,39) | 207 at (42,40) |

Both were complete southeast segments. Flag 164 had only its water exit.
The land network from 207 reached harbor 82. The four endpoint queues
were empty. All seven gates were free. The last four columns give walking
cost from the depot flag, excluding the door step. A dash means no land
route. Coordinates in the second column are the buildings.

| Depot flag | Building | Helpers | Free boats | 28 | 164 | 120 | 207 |
|---:|---|---:|---:|---:|---:|---:|---:|
| 0 | Headquarters (17,28) | 100 | 3 | 14 | — | 30 | — |
| 28 | Harbor (8,36) | 100 | 15 | 0 | — | 37 | — |
| 49 | Storehouse (23,28) | 101 | 9 | 20 | — | 24 | — |
| 73 | Harbor (14,101) | 100 | 0 | — | — | — | — |
| 82 | Harbor (40,46) | 100 | 0 | — | — | — | 32 |
| 120 | Harbor (39,35) | 100 | 0 | 37 | — | 0 | — |
| 193 | Storehouse (51,29) | 23 | 0 | 52 | — | 15 | — |

**Root cause verified in the pre-fix Rust build.** The road editor stored
both connections. Logistics and its save validator registered only land
segments. The 200 staff entries excluded both water roads. Neither had
a pending request, assigned worker, failure reason or operational load
entry. The orders pass had nothing to dispatch. It could only send
an unequipped helper to a road origin. Freight searches, input grouping
and interrupted orders also required land, even though topology inspection
could find a water edge. The economy had produced 25 boats over its
history and held 27 free. None was reserved, moving or equipped. There
is no separate permanent boatman inventory. Sampling every 500 ticks
through 85,561 showed both roads still unassigned and all 27 boats free.

### Dispatch and physical delivery after loading the same bytes

A v14 file round trips before play with its original checksum. Resuming
adds the two missing orders without touching stock. Each road tests the
origin, then the opposite end if needed. A single reachable store must
supply both items. A normal gate departure withdraws a helper and one
unreserved boat together. The land search cannot use a crossing. Only
arrival opens it for economic traffic. No maritime vessel is involved.

| Tick | Event | Custody or inventory |
|---:|---|---|
| 83,561 | Resume with two requests | 27 free boats, zero equipped |
| 83,567 | Helper 2285 leaves harbor 28 for road 229 | Helpers 100 → 99, boats 15 → 14 |
| 83,567 | Helper 2286 leaves storehouse 49 for road 295 | Helpers 101 → 100, boats 9 → 8. Total free 25, equipped 2. HQ retains 3 boats |
| 83,586 | 2285 completes the door step to flag 28 | Road 229 opens. At 83,587 the boat heads to its midpoint (9,38) |
| 84,010 | 2286 begins the final step to flag 120 | 24 land steps after the store exit |
| 84,026 | 2286 arrives at flag 120 | Road 295 opens. Empty rowing starts at 84,027 |
| 84,177 | Fish 6887 reaches flag 120 by land from 121 | Same ware, destination 155 |
| 84,213 | 2286 collects the fish | Four rowing steps start at 84,214, 84,234, 84,254 and 84,273 |
| 84,292 | Unload at 207 | Fish in flag slot 0. Carrier 2133 takes it at 84,314 |
| 84,686 | Gold mine at 155 receives fish 6887 | Fish stock 0 → 1, inbound 2 → 1, ware retired |
| 85,348–85,423 | Gold 6928 travels from 207 back to 120 | Origin 82, destination 38 |
| 88,561 | Both crews still active | 25 boats free, 2 equipped |

The walking flags for 2286 were 49 → 134 → 133 → 132 → 127 → 124 →
123 → 103 → 105 → 122 → 121 → 120. The fish continued via 208, 209,
210 and 211 to the mine. A walking search between its source and target
failed throughout its time on the boat. The trace checks the same ware ID
on the worker and at the recipient. In 5,000 ticks the boat carried 28
distinct loads. Of those, 22 had left the live ware registry by the end.
The mine stock check provides direct evidence of receipt.

The restored twin matched command outcomes each step and state at nine
checkpoints covering departure, both activations, first pickup and every
1,000 ticks. Only campaign diary acknowledgements were allowed. The test
also resumes the initial pending orders. Nine synthetic regressions cover
a single boat with either reachable shore, reserved equipment and absent
helpers, actual shipyard output, competition and eight rebuilds, a land
detour, an interrupted approach, an island mill, interrupted gold and
five demolition phases. The mill receives construction goods and grain,
then sends flour back over its only connection. Local workers still walk.
The cuts include approach, endpoint, empty and loaded motion and a full
eight-place destination. Returns keep the equipment and original ware
until physical handoff. Save round trips include recovery and stranding.

### Native graphical play

Used the installed German data and the native Linux release at 1024×768
with isolated configuration and save directories on a private X11 display
(Xvfb, xfwm4). Captured both shore views on the unmodified build first.
In the review build, **Letztes Spiel fortsetzen** loaded the copy at
83,561. At 83,572 the helper was emerging with the boat. The harbor
inventory and people pages showed 14 boats and 99 helpers. The deployed
boat waited at (9,38) at 83,638.

For the longer approach a separate launch loaded the same copy directly.
At 83,597 the equipped worker was walking from the storehouse. With the
camera centered near (41,38), samples showed empty rowing at 84,040,
midpoint rest at 84,120 and fish aboard at 84,235. Used the normal save
window to write disposable slot 8 at 84,235 (CRC32 `fbddc003`), continued
to 84,298, then reloaded 84,235 from the load window. The fish was aboard
again and the boat was empty at 84,293. The return load of gold was
visible at 85,372. The simulation trace above identifies the cargo, the
handoff tick and the mine receipt independently of display sampling.

The samples show the boat at the shore and between flags, cargo following
the hull, opposite directions and idle positioning. The renderer uses
the existing sampled step and depth order. The asset check loads all 48
directional frames and checks the small cargo shapes in each graphics
set. The display is virtual. These observations cannot establish physical
refresh smoothness or pixel equality with DOS. No DOSBox executable was
available for a matched runtime comparison. Doorway overlap, exact stroke
timing and behavior on a stranded shore remain comparison points.

**Final release retest.** The **Spiel laden** list identified the original
as **#33, IV – Auf hoher See**. The first review build migrated too early,
changing the number inferred from the metadata fingerprint. Applying
migration at resume now preserves the original listing. On the final
build, samples showed the worker carrying a boat at 83,601, the boat
waiting at 84,100 and the fish aboard at 84,245. A fresh private directory
with only slot 6 left slot 8 empty. Saving there gave sequence 34,
v15, CRC32 `77f390f5`. At 84,292 the fish was on the flag and the boat
was empty. Reloading 84,245 restored it aboard. Two continuations reached
the **Goldbergwerk** at (49,46). The open inventory showed an empty fish
slot at 84,637 and a filled one at 84,688. In the other run it was filled
at 84,693 and empty at 84,723. A headless continuation of that same v15
file reported receipt at 84,686 and consumption at 84,717.

### Removing the occupied crossing

For a separate release probe, start with a copy of the slot 8 file at
84,245 and submit `Edit::RemoveRoad` for 295 at 84,246, sequence 0.
Worker 2286 retained fish 6887, finished the current leg, rowed back to
120 and placed the same fish in slot 0 at 84,291. The disconnected mine
order cleared. At 84,316 the ware acquired harbor 28 as its destination.
Worker 2286 walked home. At 84,787 storehouse 49 went from 100 helpers
and 8 boats to 101 helpers and 9 boats. The equipment count fell from
two to one, leaving road 229 in service. No early refund occurred.
At 86,341 harbor 28 received the fish, stock 109 → 110. Repeating with
in-memory capture, encode, decode and resume at 84,246, 84,258, 84,305,
84,700 and 84,787 preserved each checkpoint and the eventual receipt.
This additional observation used a local probe. The permanent synthetic
demolition and gold tests exercise the same return path without a save.

### Independent production control

Slot 4, sequence 31, is a different Roman IV v14 save at 69,972, payload
CRC32 `ab58276d`. It already contains road 229, with zero equipped boats
on load. One boat becomes equipped at 70,015. It therefore also exercises
the new gate behavior. Keep the [earlier measurements](M014_CONTINUOUS_SUPPLY.md#measurement-method)
as the record of the supply-only build. The new runs use neither the
later slot 6 economy nor its second crossing.

| Cumulative from #31 | 10,000 ticks | 100,000 ticks |
|---|---:|---:|
| Smelter 52 cycles / settlement iron | 14 / 29 | 28 / 57 |
| Ore receipts / coal receipts at 52 | 19 / 15 | 27 / 29 |
| Goods produced / deliveries | 892 / 1,306 | 6,850 / 9,292 |
| Departures / blocked events | 414 / 38 | 2,403 / 38 |
| Full flag-ticks / peak combined inbound | 337 / 8 | 351 / 8 |
| Primary thread CPU, µs/tick | 455.4 | 439.0 |

The 100,000-tick continuation agreed at all 21 save checks. Each of the
27 ore and 29 coal orders reached the plant, with zero cancellations.
Harbor 28 supplied all ore, HQ supplied 28 coal and storehouse 49 supplied
one. The long tail still shows ore exhaustion. Of 81,126 ticks blocked
on ore, 334 had free supply at the tracked source. The earlier supply-only
run recorded 211 such ticks. The long run retained 28 cycles and 57 iron,
with 49 fewer deliveries and 46 fewer goods produced than the published
supply-only run. These figures describe a changed dispatch sequence.
They do not isolate the cost of the new route or establish a speedup.

### Timing and stress checks

The isolated slot 6 release replay averaged **394.7 µs per step** over
5,000 ticks on the primary timeline, timing only the call to advance the
simulation with a monotonic wall clock. Twin work, checkpoint encoding,
diagnostics and rendering are outside this number. The same test under
concurrent installation checks averaged 1,190.1 µs. Slot 4 uses thread
CPU time instead. No timing value selects work in the simulation.

The display run panned from headquarters on a fresh resume at 83,561 with
356 workers and two rivals (66 and 74). Each rate used 120 measured frames
at 854×480 on Xvfb with MIT-SHM. This short run covers initial recruitment.
The longer player run above covers the second deployment and actual cargo.
The earlier physical X11 series used a different renderer and workload.

| Rate | FPS | p95 frame, ms | Worst frame, ms | Ticks | Peak / final tick debt |
|---:|---:|---:|---:|---:|---:|
| 1× | 42.72 | 34.73 | 44.56 | 22 | 0 / 0 |
| 2× | 43.22 | 36.30 | 57.89 | 44 | 0 / 0 |
| 4× | 52.74 | 26.03 | 30.73 | 72 | 0 / 0 |
| 8× | 47.76 | 32.30 | 64.05 | 160 | 0 / 0 |
| 16× | 46.29 | 27.78 | 39.77 | 328 | 3 / 0 |

All 15 extended cases passed. The 100,000-tick mill grid built 100 mills
and staffed all 1,104 roads with 1,299 deliveries, 429 flour stored, 8
exchanges, 20 save checks and no remaining 2,400-tick stalls. The 15-cut
run had 11 unassigned loads at peak. After 44,010 ticks it had 23 recovery
deliveries and zero pending or long-stalled loads. Congestion, clustered
timber and free settlements also passed. The separate 100,000-tick ship
tests included three simultaneous services with 9,600 ore, 4,080 coal and
480 boards, plus inland orders and cyclic trade.

### Release verification and reproduction

On the Core i5-6300U with rustc 1.100.1 the tested
`target/release/settlers2-rs` had SHA-256
`fe594e0a7c7699d0f0df4e4710ecb4ab82f9b8cebe04953654f04dbb5045408a`.
Formatting, strict Clippy and the release build passed. Debug reported
349 library, 30 application and one routing test passing, 132 ignored.
Release including ignored reported 432 library, 51 application, 28
installation and one routing test passing with zero failures. Counts
include optional early returns. Only slots 4 and 6 were provided as
private inputs for this run. Other private campaign fixtures were
unset. The German installation and external SoundFont checks ran.

The clock, routing, replay, viewport, delivery, timber, economy, campaign
and motion examples all completed. All 19 short campaign sessions opened.
Roman II ran 100,000 ticks with 28 ready sites and zero rejected sites.
The installed 100,000-tick economy retained CRC32 `1acdc9b8`, 12 completed
buildings, 1,557 receipts, 26 tools returned and zero loads stalled for
2,400 ticks. Three frame-cost trials retained pixel/cue CRC `ff78222b`
and save CRC `29de9c02`. Synthetic motion schedules retained tick hash
`f440e6dc`. These examples ran alongside other tests. Use the deterministic
totals for comparison. The X11 GL readback matched CPU scaling at 533×333,
971×797 and 1920×1080 with Mesa llvmpipe forced for the check.

To repeat, use the [installation variables](../README.md#verify).
Set `S2_WATER_SAVE` and `S2_INPUT_SAVE` to isolated copies of slot 6
and slot 4 respectively. Keep the optional display variables unset
for the headless checks. The commands below use the same release tests
and examples as the direct harness runs.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
cargo test --release --locked -- --include-ignored --nocapture
S2_INPUT_TICKS=100000 cargo test --release --locked --lib roman_iv_input_trace -- --ignored --nocapture
cargo test --release --locked --lib roman_iv_waterway_trace -- --ignored --nocapture
S2_LARGE_SOAK=1 S2_MARITIME_SOAK=1 S2_FREE_TICKS=100000 \
  cargo test --release --locked --lib -- --include-ignored --test-threads=1 --nocapture \
  clustered_cancellation_and_demand congestion_soak repeated_freight_cuts linked_mills \
  sustained_iron_ore_route inland_orders_cross trade::cycles free_settlements_resume_and_develop
for name in baseline routing replay viewport delivery timber economy campaign motion
do
    cargo run --release --locked --example "$name"
done
S2_LARGE_SOAK=1 cargo run --release --locked --example economy
S2_SESSION=2 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign
S2_TRIALS=3 cargo run --release --locked --example frame_cost
```

On an isolated 1920×1080 X11 display with an active window manager, point
`XDG_CONFIG_HOME` and `XDG_STATE_HOME` to scratch directories. Place the
slot 6 copy and its matching metadata in the private save directory.

```sh
target/release/settlers2-rs --silent --windowed --resolution 1024x768
S2_GL_VERIFY=1 S2_PRESENT=gl S2_TIMING=1 LIBGL_ALWAYS_SOFTWARE=true LP_NUM_THREADS=1 \
  cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
S2_PAN_SAVE="$S2_WATER_SAVE" S2_BENCH_SIZE=854x480 S2_CASES=campaign-pan \
  S2_RATES=1,2,4,8,16 S2_FRAMES=120 S2_TIMING=1 S2_TRACE_CPU=1 \
  cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
```
