# M013 · Scrolling and conquest frame times

**25 December 2026 · ThinkPad X270.** Debian XFCE on physical X11,
i5-6300U, Intel HD Graphics 520, 16 GB, 1920 × 1080 at 60 Hz. The
logical desktop was 854 × 480 sharp fullscreen. This follows the
[original performance investigation](M013_PERFORMANCE.md). The reference
build is the working M013 release before this follow-up, including the
software hand, Intel presentation, national stones and donkey loads.

**Result.** In the final six-launch comparison the median conquest
frame fell from 58.68 to 35.34 ms. At 8×, combat 1% lows rose from
10.25 to 23.44 FPS. Both 8× pans also improved. The game used less
drawing CPU time in every case. The **1× scrolling results were mixed**.
The larger campaign's short sample got worse and its longer sample
showed little change in the slowest frames. The X270 still misses
the 16.67 ms target under load.

## Physical XFCE results

Each main comparison ran five cases in six fullscreen launches, in the order
before, after, after, before, before, after. Every launch reported Mesa
Intel HD Graphics 520 and a 1920 × 1080 client. The private timing
driver used the release library, the same desktop workload and output
code on both sides, a monotonic timer and the Linux thread CPU clock.
No compiler or stress run was active during these measurements. Audio
was silent. No host input was injected.

The [per-run records](M013_SPIKES.csv) include all three comparisons.
`initial` covers the first change, `grading` the final change and
`long` the extended 1× check.
Each uses `base` for the pre-follow-up build and `final` for the candidate
in that comparison. CPU percent is game thread time as a share of one
logical CPU. RSS is process memory at sample end, including the driver.
Tick times cover completed steps. The test emits nanoseconds in TRACE
and milliseconds in FRAME. The two extra poll columns in the CSV come
from the private driver.

The following tables use the grading comparison. Each cell gives
**before → after**. Pool 900 intervals per version per case after
12 warm-up frames per trial. FPS is the reciprocal of the mean interval.
The 1% low uses the mean of the nine longest intervals. Timing columns
are milliseconds. p95 and p99 use nearest rank.

| Scene | FPS | 1% low FPS | Median | p95 | p99 | Worst |
|---|---:|---:|---:|---:|---:|---:|
| AKARTE07 1× | 57.83 → 57.11 | 24.20 → 23.85 | 16.80 → 16.84 | 23.39 → 26.50 | 33.83 → 36.83 | 53.12 → 51.90 |
| AKARTE07 8× | 55.87 → 58.79 | 21.44 → 30.76 | 17.13 → 16.81 | 27.77 → 22.33 | 42.31 → 28.32 | 57.88 → 41.82 |
| Roman III 1× | 57.80 → 53.53 | 22.51 → 14.11 | 16.87 → 17.17 | 23.34 → 31.04 | 39.75 → 56.79 | 51.79 → 89.04 |
| Roman III 8× | 55.33 → 56.91 | 20.76 → 22.23 | 16.87 → 17.02 | 31.37 → 25.12 | 43.36 → 40.56 | 64.37 → 53.94 |
| Roman II 8× | 53.64 → 57.53 | 10.25 → 23.44 | 16.94 → 16.80 | 30.94 → 25.70 | 52.04 → 35.07 | 178.67 → 55.16 |

The slow-frame column counts intervals over two 60 Hz refresh periods.
Debt is the maximum whole ticks still due after a pump. Poll measures
the X11 window update. Post-poll is elapsed time from its return through
simulation, UI, drawing and the return of submission. Neither includes
physical input or display scanout. In particular these numbers cannot
measure motion-to-photon latency.

| Scene | Slow frames | Peak debt | Poll p99 | Post-poll p99 | Draw CPU p99 |
|---|---:|---:|---:|---:|---:|
| AKARTE07 1× | 11 → 17 | 0 → 0 | 8.45 → 11.07 | 22.21 → 23.50 | 15.32 → 11.76 |
| AKARTE07 8× | 24 → 2 | 0 → 0 | 8.19 → 6.82 | 30.71 → 17.63 | 14.99 → 11.37 |
| Roman III 1× | 19 → 38 | 0 → 0 | 6.14 → 7.72 | 30.49 → 50.41 | 25.63 → 16.14 |
| Roman III 8× | 39 → 20 | 1 → 2 | 7.42 → 6.22 | 33.76 → 34.89 | 28.59 → 18.92 |
| Roman II 8× | 38 → 13 | 11 → 2 | 9.52 → 10.32 | 41.07 → 23.04 | 15.15 → 12.11 |

**Conquest.** The nine fullscreen frames ending at ticks 49,938, 49,970
and 50,003 had a median interval of 58.68 → 35.34 ms. Median combined
simulation, UI and draw CPU fell from 43.60 to 17.74 ms. All nine
original frames exceeded 33.33 ms. Five still did after the changes.
Peak combat debt fell from 11 ticks to two. Every case ended with
zero whole ticks due. The worst original frame, at tick 50,003, spent
81.87 ms in simulation and UI and 80.42 ms in drawing. Only 58.02 ms
of that combined time ran on the game thread. The improvement in the
worst frame includes a difference in scheduling delays.

**Scrolling.** At 8× the two pans improved both p95 and 1% lows.
The Roman III 8× post-poll p99 still rose by 1.13 ms and its maximum
debt went from one tick to two. At 1× both pans had poorer elapsed
tails in this comparison. The first updated Roman III trial recorded
47.40 FPS and an 11.55 FPS low. Its 89.04 ms frame included 15.47 ms
in polling, 16.94 ms in simulation and UI and 51.36 ms in drawing.
The draw consumed 8.77 ms of thread CPU. The next frame spent 82.87 ms
in drawing with 9.74 ms of CPU. The two other updated trials had
23.30 and 26.25 FPS lows. These pauses are visible to the player even
though the draw CPU p99 improved in all five cases.

### Longer 1× check

The short 1× results prompted an additional comparison in reverse
starting order, after, before, before, after. Use the same pan command
with `S2_RATES=1 S2_FRAMES=900`. Each version contributes 1,800 frames
per scene, including 18 in the 1% low. The longer route visits more
of the map, so this check stays separate from the 300-frame trials.

| Scene | FPS | 1% low FPS | Median ms | p95 ms | p99 ms | Worst ms | Draw CPU p99 ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| AKARTE07 | 56.11 → 57.66 | 22.81 → 25.17 | 16.86 → 16.81 | 28.66 → 24.58 | 40.30 → 33.46 | 49.34 → 48.31 | 15.96 → 10.86 |
| Roman III | 56.67 → 56.66 | 21.06 → 21.17 | 16.78 → 17.01 | 26.69 → 26.05 | 40.49 → 38.10 | 64.73 → 64.46 | 20.94 → 12.80 |

The small map had 48 → 19 frames over 33.33 ms. The Roman III count
remained 35. Game thread utilization on the campaign was 49.4% and
48.9% before, 36.6% and 37.0% after. The updated trial lows of 19.02
and 25.63 FPS straddle the original 20.93 and 21.19 FPS. The CPU
reduction is clear. A consistent improvement to 1× campaign pacing
on this desktop remains unproven.

## What caused the spikes

**Observed on the X270.** The first fullscreen sample caught all three
Roman II transfers. This exploratory run is separate from the repeated
measurements below. Times are milliseconds. Simulation includes the
small amount of UI work between polling and drawing.

| Tick | Frame | Simulation wall | Simulation CPU | Draw wall | Draw CPU |
|---:|---:|---:|---:|---:|---:|
| 49,938 | 51.26 | 21.95 | 19.78 | 15.10 | 14.20 |
| 49,970 | 60.01 | 24.96 | 23.20 | 21.51 | 20.30 |
| 50,003 | 81.72 | 38.10 | 28.93 | 34.39 | 29.93 |

* **Conquest.** The transfer changed one of 23 influence sources.
  Temporary timers in a separate optimized replay showed 2,530 claimed
  cells. Resolving influence took 6.88–10.22 ms per transfer, rebuilding
  the edge masks took 7.50–7.73 ms and initializing the claim and border
  maps took 2.83–4.09 ms. These are elapsed times on a busy machine.
  Every new post also expanded exploration. A change to the total number
  of explored nodes invalidated the entire viewport. The next frame paid
  for both the transfer and a full terrain raster.
* **Scrolling.** At 854 × 480 the pan covered 630 tiles with 18 graded
  nodes. The terrain pass took a median 2.02 ms at 1× and 2.07 ms at
  8× in the instrumented replay. Even a seven-pixel shift projected four
  corners per tile and repeatedly sampled the same grade and lighting
  stencil. After sharing vertices the intermediate build measured 0.74
  and 0.70 ms. These separate instrumented samples locate costs. Use the
  repeated runs below to judge the result.
* **Host stalls.** In the first 1× pan a 69.97 ms frame spent 41.03 ms
  inside the draw call with just 4.11 ms of drawing thread CPU time.
  Another frame spent 41.88 ms in window polling. The UI thread can be
  descheduled or wait on X11. A long wall time alone cannot identify
  the code that consumed CPU. The tests left other desktop applications,
  CPU policy and the compositor alone.

## Changes

1. On a change of military origins allocate a temporary grid bounded by
   the existing 256 × 256 sheet limit. A visit number per source replaces
   one tree of visited nodes per flood. Reuse the queue. Keep footprint
   precedence, stable radius order, direction order, seam rejection and
   the incumbent at equal strength. Sort the union of affected nodes,
   compute both ends of each border and build ordered sparse overlays.
   Record the previous interior and collect only actual losses after
   checking exposed buildings. Preserve player and pruning order.
2. Share unwrapped projected vertices between neighboring tiles. Fetch
   their heights, light and visibility once. On a reveal translate the
   bounds of changed visible faces into the new view and include the
   one-pixel overlap. Clear and redraw that region in the original order
   together with newly exposed scroll strips. Recheck both the shape and
   the lighting of graded tiles. Road and border composition follows terrain.
3. Compute a single fixed-point reciprocal per triangle for UV and light.
   For positive doubled area A ≤ 65,536, the covered numerator N lies
   between zero and 65,535 A. Multiplying by ceil(2⁴⁸ / A) and shifting
   right 48 bits gives exactly floor(N / A). The added fraction is less
   than N / 2⁴⁸ for positive N, hence less than 1 / A. The product fits
   in 64 bits. Larger triangles retain the original division. A unit test
   checks multiples and their predecessors for every area through 65,537.
   Coverage, winding, transparent texels, shading and palette expansion
   stay unchanged.

These are [engineering choices](DEVIATIONS.md#m013--scrolling-and-capture-latency).
See the [source evidence](ARCHAEOLOGY.md#scrolling-and-conquest-costs).
There is no new cursor, thread, frame limiter, simulation budget, route
algorithm or save field.

## How to repeat the desktop workloads

Use the [installation variables](../README.md#verify) and the separate
Roman II dispatch copy at tick 49,396. The benchmark opens a fullscreen
window. Set `S2_PAN_SAVE` to an isolated native campaign checkpoint for
the larger pan. Cases without their private checkpoints are skipped.

```sh
export S2_TIMING=1 S2_TRACE_FRAMES=1 S2_FRAMES=300
S2_CASES=pan,campaign-pan S2_RATES=1,8 cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
S2_CASES=combat S2_RATES=8 cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
```

The opt-in TRACE rows record the frame number, last completed tick,
whole ticks due and elapsed nanoseconds for the frame, wait and poll,
simulation and UI, draw, CPU scale and submission. Logging follows the
timed interval. The pan starts at AKARTE07 tick 30,000, moving seven
pixels per frame. The same movement starts at HQ (25,97) in the Roman
III campaign at tick 63,124 with 404 home workers and 77 and 75 workers
in the opposing economies. Combat repeats three strongest-first orders, advances
450 ticks and centers on (33,27). The [original workload description](M013_PERFORMANCE.md#repeating-the-workload)
gives the setup and other cases.

## Why the first optimization needed another pass

The first version localized exploration changes while grading still
invalidated all terrain. Across 320 deterministic Roman III ticks a
diagnostic compared the explored nodes and the elevation at every node
after each step. This scan ran only in the diagnostic. Fifteen steps
revealed four to nine nodes each. Only tick 63,381 changed a height.
Three identical 8× scrolling replays per build showed the effect.

| Trigger | Frames per build | Median draw CPU before, ms | First change, ms |
|---|---:|---:|---:|
| Reveal | 45 | 25.52 | 6.34 |
| One grade | 3 | 18.23 | 17.53 |
| Other | 852 | 8.27 | 5.73 |

In the first set of six fullscreen runs the Roman III 8× 1% low rose
from 12.07 to 21.49 FPS and the median conquest frame fell from
58.93 to 32.34 ms. The smaller 1× pan was less consistent. Its p95
rose from 26.26 to 29.84 ms. Of the 93 updated frames above 25 ms,
65 came from a single run. In that run the p95 time off CPU inside
drawing was 18.24 ms, versus 5.45 and 3.99 ms in the other two runs.
Its p95 thread CPU time for the whole frame was 8.51 ms, the lowest
of the three. Polling, sleep overshoot and submission also varied.
This supports retaining the existing limiter and measuring all trials.
It does not establish a single external cause.

The final change compares projected corners at the old camera for
both grading and sight. The old and new positions bound the redraw
even when the camera also scrolls. A change to light alone counts.
The terrain margin, original lighting stencil and paint order are
unchanged.

## Fixed-input replay

A separate optimized driver ran 12 warm-up frames and 300 measured
frames per case with a fixed 16,666,667 ns advance, fixed pointer and
palette phase from the frame index. It drained the simulation steps due
and omitted the display. This isolates rendering from variable host
timing. Frame hashes were computed outside the draw timer. Each case
ran three times per build. Times below are Linux thread CPU milliseconds
for drawing the logical frame, pooled over 900 measured draws per row.

| Scene | Median draw CPU, ms | p99 draw CPU, ms |
|---|---:|---:|
| AKARTE07 1× | 2.67 → 1.72 | 6.08 → 5.21 |
| AKARTE07 8× | 3.23 → 1.70 | 6.47 → 4.92 |
| Roman III 1× | 6.16 → 4.63 | 13.05 → 9.16 |
| Roman III 8× | 6.33 → 4.65 | 21.38 → 9.52 |
| Roman II 8× | 2.34 → 1.90 | 7.66 → 5.76 |

The nine capture frames had a median combined simulation, UI and
drawing CPU time of 30.58 ms before and 9.60 ms after. For the 8×
Roman III pan, classifying all 900 frames per build by the actual
terrain change gives the following results. The three grading frames
correspond to the same event at 63,381. The sample supports a conclusion
about this particular edit. Wider changes still need larger redraws.

| Update | Frames | Median draw CPU before → after, ms |
|---|---:|---:|
| Reveal | 45 | 18.73 → 4.56 |
| Grade | 3 | 17.07 → 5.01 |
| Other | 852 | 6.19 → 4.64 |

### Conquest without drawing

Repeat the [three-duel continuation](M013_PERFORMANCE.md#slow-combat-ticks)
from the same checkpoint 15 times per build. Time each complete step
from tick 49,847 through 50,116, then inspect the barracks count outside
the timed section. All 45 transfers in each build occurred at the same
ticks. Each entry below gives before → after in milliseconds. Use this
paired sample for comparison as host load differs from the earlier study.

| Tick | Barracks | Median CPU | Median elapsed | Maximum elapsed |
|---:|---:|---:|---:|---:|
| 49,938 | 3 | 15.43 → 6.00 | 15.94 → 6.12 | 31.00 → 40.95 |
| 49,970 | 4 | 14.49 → 5.30 | 14.82 → 5.85 | 23.15 → 22.40 |
| 50,003 | 5 | 14.39 → 5.57 | 15.66 → 5.63 | 20.36 → 10.21 |

### Equivalence

* The CRC32 of every logical framebuffer matched the pre-change release
  for all 1,560 inputs, including warm-up, repeated three times. The five
  final encoded save lengths and checksums also matched on every pass.
* A separate sweep on MISS200, MISS204 and KARTE02 covered all six
  logical sizes and 12 positions per map and size. All 216 checksums
  matched across builds and each cached frame matched a fresh draw
  pixel for pixel. Positions included both seams, short diagonal pans
  and jumps larger than a viewport.
* The private dispatch regression checks the pre-change encoded save
  CRCs at the two weak-first and three strong-first captures. It compares
  fixed and moving views with fresh terrain and checks animation cues,
  casualties, flag ownership and continuation through repeated restores.
* The existing timber test now checks the first draw after leveling
  during a pan and the same scene with a stationary camera against
  fresh renders. Fixtures and generated frame data stay outside the
  repository.

## Release checks

* `cargo fmt --check` and `cargo fmt --all --check` passed. Strict
  `cargo clippy --all-targets --locked -- -D warnings` passed with
  and without `--workspace`.
* `cargo test --locked` passed 270 tests with 106 ignored.
  `cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture`
  passed 376 tests with the Gold installation, external sound bank
  and private soldier, defeat, occupation and dispatch copies. The
  guarded display entry points were exercised separately.
* The eight [release examples](../README.md#verify), continuous
  construction, clustered demand, simultaneous fortress response,
  congestion, 100,000-tick campaign and Free Play runs and linked
  mills passed. The mill grid repeated 1,209 peak workers, 1,104
  staffed roads, 1,459 deliveries, 638 stored flour and zero stalls
  lasting 2,400 ticks.
* A separate MIT-SHM test on Xvfb exercised `S2_RATES=1,8` with
  all three scenes. Every one of the 1,050 trace records had a total
  duration equal to the sum of its stages. This checks instrumentation.
  The fullscreen results above come from the physical desktop.
* `cargo build --release --locked` produced `target/release/settlers2-rs`
  with SHA-256 `f1073b715f269b4c89e2a17c45cdc0c258b49e67078375a22b90da6540638dfe`.
  The native smoke test loaded a disposable Roman III copy at tick
  8,201. XFCE reported focused fullscreen at 1920 × 1080. The game
  logged the Intel HD 520, 58–59 FPS and zero whole-tick debt during
  both three-second samples. The i915 render counters advanced. The
  game reached tick 8,257. The opt-in GL readback matched the CPU scaler for all 54
  combinations of six logical sizes, three scaling modes and three
  client sizes, including fullscreen. Readback is confined to the test.
