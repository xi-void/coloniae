# M014 · Full HD at 16× and Roman IV panning

26 December 2026 · [Earlier investigation](M014_FRAME_COSTS.md) · [Per-run measurements](M014_PACING_FRAMES.csv)

**At 16×, Full HD p99 fell from 31.90 to 27.53 ms and the 1% low
rose from 26.65 to 28.82 FPS.** Sending indices and a palette cut
median thread CPU for drawing and submission by 46.6%. Over the same
1,440 frames per build in Roman IV, the number of displays with tick
debt fell from 15 to two. Both recovered on the next display. The
[short runs](#short-matrix) were more variable. The 854×480 combat
1% low remained slightly worse after repeats.

## Investigating the two symptoms

The control is the working M014 release **after** the Roman II conquest
and interpolation work. Earlier [Full HD trials](M014_FRAME_COSTS.md)
found a 1% low of 22.9 FPS at 16×, down from 31.2 in the first M014
build. A longer comparison gave 24.4 versus 27.1. In Roman IV one
120-frame pan ended at tick 36,621 with one more tick due.

For diagnosis, record the main thread CPU clock around simulation and
UI, painting and submission. Also record each completed tick. Timers
are opt-in in the test harness. Emit traces after measuring. Elapsed
time can include preemption and blocking. The thread clock excludes
both, and excludes asynchronous GPU execution. Submission covers
upload, draw and swap calls. Neither clock measures actual scanout.

### Full HD

A separate 360-frame control probe reproduced the slow tail at
54.81 FPS and a 23.55 FPS 1% low. All 838 simulation ticks completed
with zero accumulated whole-tick debt.

| Medium economy, 16× | Elapsed p50 / p95 / p99, ms | Thread CPU p50 / p95 / p99, ms |
|---|---:|---:|
| Pacing and input poll | 4.12 / 8.69 / 18.19 | — |
| Simulation and UI | 0.13 / 0.31 / 0.65 | 0.12 / 0.25 / 0.34 |
| Draw | 8.97 / 14.27 / 21.29 | 7.89 / 10.38 / 11.24 |
| GL submission | 3.31 / 6.76 / 10.62 | 3.04 / 4.85 / 5.67 |

The worst interval lasted 57.65 ms. It included 25.44 ms in pacing
and poll, 22.84 ms drawing, 9.25 ms submitting and only 0.12 ms on
simulation and UI. These numbers identify both real pixel processing
cost and time outside the thread. They cannot identify a particular
scheduler or driver event as the reason for the earlier regression.
Percentiles in different columns can come from different frames.

The last CPU pass read every composited index, wrote four bytes of
color and handed the entire RGB buffer to GL. At 1920×1080 this
requires 8,294,400 bytes per upload. The live GL path now receives
2,073,600 index bytes plus 1,024 bytes of packed palette entries.
The renderer still chooses the palette phase, draws in the original
order and samples the cursor once. The shader looks up the palette
after integer nearest-pixel selection. No blending or filtering is
introduced. A format change invalidates texture storage even at the
same resolution. Tight unpacking also handles the 854-byte pitch.

Menus and RGB debug overlays retain the existing upload. CPU output
expands the same indexed frame, including on GL failure. The RGB
buffer remains available for fallback. The byte counts describe
application payload, independent of driver staging or physical bus
traffic. Full HD remains a benchmark-only logical size.

### Roman IV

The host retains all elapsed time and can yield after six milliseconds
of simulation work. At 16×, one tick accrues every 7.8125 ms. A costly
first tick can leave part of the batch due even when average throughput
is sufficient. The camera moves after the pump. The seven-pixel pan
affects display cost and subsequent elapsed time.

In the older long trace several backlogs fell exactly 48 ticks apart.
In a new 360-frame probe three of four nonzero samples ended on
36,669, 36,909 and 36,957. The fourth ended on 36,885. On 36,957
the tick took 7.86 ms elapsed and 3.59 ms of thread time. The 787
ticks included 17 building pulses across three economies. Inclusive
timers recorded 54.3 ms for production, 49.9 ms for terrain searches
and 3.0 ms for transfers across the whole run. These spans can nest.

A fixed replay starting at 36,363 with **no rendering** isolated the
cause. In each of 17 production pulses, two outdoor walks failed
after removing 1,571 and 1,545 nodes from their queues. All six
neighbors of each selected destination were impassable. Those 34
walks accounted for 52,972 of 58,000 queue removals over 800 ticks.

For a fixed target, any positive-length path must arrive from one of
its six wrapped neighbors. That neighbor must be the start or permit
passage. Check for this necessary condition immediately after the
existing target selection. Allow a zero-step path, a closed start
and a closed final target. No cache survives a change of obstruction.
All surviving walks still use the same FIFO order and 60-step bound.
Multi-goal rescues skip the precheck. No alternative resource is
chosen, and no attempt, RNG draw, failure, reservation or retry moves
to a different tick.

The same 135 requests now start 101 searches with 5,028 removals,
down 91.3%. The 493 road searches still visit 11,874 vertices. A
synthetic differential test compares exact paths on 2,470 pairs on
a wrapped sheet with obstructions and checks reopening an approach.
The private replay test compares encoded save CRC32 values at 36,477
(`5291cb08`), 36,621 (`f8cb7505`) and 37,163 (`f3353697`).

## Physical X270 runs

ThinkPad X270, Core i5-6300U, 16 GB, HD Graphics 520, Debian 13,
XFCE on X11, Mesa Intel hardware GL, AC power and the powersave
governor. The internal 60 Hz panel and the fullscreen client both
measured 1920×1080. The game used sharp scaling. These are physical
desktop measurements of application submission intervals. No virtual
display or headless timing is included in the frame tables.

A is the earlier working build. B adds the approach check and indexed
presentation. Restore each scenario from the same checkpoint at each
rate. The economy starts at tick 30,000 with seed 1234. Roman II
starts 450 ticks after the saved dispatch with all three battles
active. Roman IV pans east seven pixels per display from the HQ,
starting at 36,363 with 156 home and 64 and 74 rival workers.
Warm up 12 displays before starting the clock. Fixed frame counts
give identical pan distances. They can span different numbers of ticks.

Run the two 16× workloads for 360 frames each in ABBA order, the
120-frame matrix in ABBA order, then the two long workloads in BAAB
order. Long runs add thread-clock sampling. Matrix runs use the
original frame timers. No compilation or other project workloads ran
during timing. This was an ordinary desktop with varying load and
clock speeds. Keep every window, including outliers.

Pool raw intervals within each workload, rate and run length.
Average FPS is frame count divided by elapsed time. The 1% low
uses the mean duration of the slowest ceiling of 1% of intervals,
then converts to FPS. Percentiles use nearest ranks. The CSV keeps
the individual runs, with CPU share as a percentage of one core
and RSS in KiB. Runs 1–2 are the short matrix and 3–6 are the long
traces. Empty CPU stage fields denote disabled tracing or an
inapplicable measurement. Debt is counted in whole ticks after each
pump. `sum_due_ticks` sums those samples, so a held tick may appear
twice. `debt_clear_ms` is the longest time from the first presentation
showing debt to the next debt-free presentation in a recovered episode.
`uncleared_frames` counts any trailing episode separately.

### Long 16× comparisons

Each row pools four runs and 1,440 displays. The slowest 15 intervals
determine each 1% low. CPU and RSS here are medians of four run-level
readings. A faster display covers slightly less game time in the same
number of frames.

| Measurement | Full HD A | Full HD B | Roman IV A | Roman IV B |
|---|---:|---:|---:|---:|
| FPS / 1% low | 56.65 / 26.65 | 58.79 / 28.82 | 58.52 / 28.02 | 59.01 / 29.39 |
| Frame p50, ms | 16.87 | 16.78 | 16.80 | 16.76 |
| Frame p95, ms | 24.40 | 22.30 | 23.08 | 21.79 |
| Frame p99, ms | 31.90 | 27.53 | 29.49 | 28.10 |
| Worst frame, ms | 64.12 | 49.07 | 49.01 | 51.33 |
| Frames above 25 ms | 66 | 34 | 42 | 28 |
| Ticks / second | 127.78 | 127.82 | 127.81 | 127.81 |
| Tick p50 / p95, ms | 0.014 / 0.080 | 0.015 / 0.056 | 0.330 / 1.334 | 0.386 / 1.124 |
| Tick p99 / max, ms | 0.161 / 2.609 | 0.116 / 0.415 | 4.732 / 12.766 | 2.298 / 11.419 |
| Debt episodes / frames with debt | 0 / 0 | 0 / 0 | 13 / 15 | 2 / 2 |
| Peak / ending debt, ticks | 0 / 0 | 0 / 0 | 3 / 0 | 1 / 0 |
| Thread CPU, % | 51.35 | 32.25 | 35.95 | 36.30 |
| RSS, KiB | 194,288 | 185,916 | 186,656 | 184,628 |
| Draw + submit CPU p50 / p95, ms | 8.67 / 13.30 | 4.63 / 9.50 | 4.63 / 8.81 | 4.20 / 11.00 |

**Full HD.** Median combined drawing and submission CPU fell 46.6%.
The p95 draw component fell from 9.88 to 7.92 ms of CPU, submission
from 4.55 to 2.08 ms. Earlier per-run 1% lows ranged from 23.06 to
34.95 FPS, updated from 23.99 to 34.15. The long pooled improvement
is smaller than the short one. The trial ranges overlap and the
worst single pair went backwards. In seven of the slowest 15 updated
frames, pacing and polling alone exceeded 16.67 ms. The second and third
slowest frames spent 38.95 and 39.45 ms in that stage.
None of the slowest 15 used 16.67 ms of main-thread CPU after the
poll. Retain the lower CPU and upload cost. The evidence does not
justify a different speed limit, busy wait or simulation budget.

**Roman IV.** Eleven of the 15 earlier debt samples ended on building
pulses. None of the updated ones did. Median building tick CPU fell
from 3.00 to 0.91 ms in the live runs. The two remaining ticks
36,894 and 36,899 took 8.34 and 6.30 ms elapsed but only 1.76 and
0.93 ms on the thread. Their backlogs cleared 16.54 and 7.03 ms
later. The worst frame rose by 2.32 ms and spent 33.48 ms in pacing
and poll. Overall pan CPU and p95 drawing cost did not improve.
CPU spent on the occasional building pulse is only a small fraction
of an entire pan. The pacer retained elapsed time.
All long runs ended with zero whole ticks due.

### Short matrix

Each cell compares two 120-frame windows per build. Three intervals
determine a 1% low. Treat isolated differences with caution. Time
columns are p50 / p95 / p99 / worst in milliseconds.

| Logical size, scene, rate | A FPS / low | A times | B FPS / low | B times |
|---|---:|---:|---:|---:|
| 854×480 medium 1× | 59.1 / 34.1 | 16.9 / 20.9 / 27.7 / 30.7 | 58.9 / 26.7 | 16.8 / 21.2 / 28.5 / 43.2 |
| 854×480 medium 2× | 59.2 / 36.1 | 16.7 / 20.9 / 25.8 / 28.9 | 59.3 / 34.7 | 16.9 / 20.4 / 26.6 / 32.3 |
| 854×480 medium 4× | 58.7 / 24.6 | 16.8 / 22.1 / 31.0 / 49.2 | 59.1 / 31.0 | 16.9 / 20.7 / 26.6 / 38.0 |
| 854×480 medium 8× | 58.7 / 35.9 | 16.8 / 20.7 / 25.5 / 30.0 | 59.2 / 39.1 | 16.8 / 20.7 / 23.9 / 27.7 |
| 854×480 medium 16× | 59.0 / 30.9 | 16.8 / 20.6 / 25.8 / 37.5 | 58.8 / 28.5 | 16.8 / 21.6 / 32.0 / 37.7 |
| 800×600 medium 1× | 59.3 / 40.2 | 16.7 / 20.3 / 22.8 / 28.2 | 59.1 / 36.4 | 16.8 / 20.1 / 27.3 / 27.8 |
| 800×600 medium 2× | 59.4 / 39.1 | 16.8 / 20.8 / 22.9 / 28.9 | 59.0 / 30.0 | 16.8 / 19.6 / 24.0 / 41.6 |
| 800×600 medium 4× | 59.2 / 32.7 | 16.8 / 20.4 / 26.5 / 37.8 | 59.3 / 35.4 | 16.8 / 20.6 / 27.4 / 29.7 |
| 800×600 medium 8× | 59.1 / 36.7 | 16.9 / 22.0 / 26.0 / 29.1 | 59.0 / 30.1 | 16.8 / 21.5 / 26.7 / 39.5 |
| 800×600 medium 16× | 58.6 / 28.9 | 16.8 / 21.3 / 28.9 / 41.9 | 59.4 / 36.9 | 16.7 / 20.7 / 25.6 / 29.1 |
| 1920×1080 medium 1× | 58.3 / 34.5 | 16.8 / 22.4 / 27.9 / 30.4 | 58.4 / 26.1 | 16.8 / 21.2 / 34.8 / 42.6 |
| 1920×1080 medium 2× | 59.0 / 33.3 | 16.8 / 20.4 / 27.7 / 32.3 | 59.1 / 33.7 | 16.8 / 22.6 / 28.4 / 31.8 |
| 1920×1080 medium 4× | 59.5 / 41.2 | 16.7 / 19.0 / 22.5 / 27.3 | 59.2 / 32.3 | 16.9 / 23.6 / 27.0 / 38.2 |
| 1920×1080 medium 8× | 57.6 / 26.6 | 16.8 / 23.6 / 35.3 / 40.6 | 59.1 / 39.6 | 16.9 / 22.2 / 24.7 / 25.9 |
| 1920×1080 medium 16× | 56.4 / 26.7 | 16.9 / 25.7 / 33.1 / 44.4 | 59.1 / 36.7 | 16.8 / 21.3 / 26.0 / 29.2 |
| 854×480 combat 1× | 59.3 / 32.5 | 16.8 / 21.0 / 25.2 / 41.0 | 59.2 / 35.0 | 16.8 / 24.2 / 26.9 / 31.2 |
| 854×480 combat 2× | 59.1 / 30.2 | 16.9 / 22.8 / 27.1 / 45.1 | 59.4 / 36.3 | 16.8 / 22.7 / 25.7 / 31.0 |
| 854×480 combat 4× | 59.0 / 30.8 | 17.1 / 23.7 / 28.3 / 37.7 | 58.9 / 29.0 | 17.2 / 24.5 / 29.1 / 43.2 |
| 854×480 combat 8× | 59.2 / 30.9 | 16.7 / 22.9 / 30.1 / 35.5 | 58.8 / 25.3 | 16.7 / 24.5 / 36.9 / 42.0 |
| 854×480 combat 16× | 58.6 / 24.7 | 16.8 / 21.9 / 34.5 / 48.0 | 58.3 / 22.7 | 16.7 / 23.0 / 42.5 / 47.3 |
| 854×480 Roman IV pan 1× | 58.9 / 32.4 | 16.7 / 24.4 / 27.4 / 37.1 | 59.1 / 32.8 | 16.8 / 22.5 / 27.3 / 34.8 |
| 854×480 Roman IV pan 2× | 58.8 / 28.3 | 16.7 / 19.9 / 29.6 / 45.1 | 58.4 / 24.7 | 16.7 / 26.1 / 31.4 / 54.3 |
| 854×480 Roman IV pan 4× | 58.3 / 30.5 | 16.8 / 24.7 / 31.5 / 35.1 | 58.8 / 31.6 | 16.7 / 21.9 / 29.4 / 34.3 |
| 854×480 Roman IV pan 8× | 58.9 / 29.6 | 16.8 / 21.8 / 29.9 / 35.9 | 59.0 / 27.2 | 16.7 / 20.8 / 31.3 / 42.2 |
| 854×480 Roman IV pan 16× | 57.6 / 28.0 | 16.8 / 25.6 / 33.1 / 38.1 | 58.0 / 29.1 | 16.8 / 25.4 / 30.0 / 38.2 |

In the short Roman IV control a tick was due at 36,621 again. The
updated run had one at 36,481 instead. This coincides with slot one's
40-tick opponent schedule in `campaign/mod.rs` and `campaign/army.rs`.
The frame spent 6.85 ms on simulation and UI. It cleared the backlog
at the next presentation, 16.13 ms later. The other short updated pan
had none. The coincidence does not establish a cause. No AI, military
or maritime scheduling change follows from this trace.

### Repeatability at 854×480

The short 1× economy and 16× combat lows fell. Repeat both for four
more 120-frame windows per build with CPU tracing in ABBA BAAB order
(CSV runs 7–10). The table pools all six windows per build, including
the original slow frames. Only the extra four provide thread-stage
timings.

| Workload | A FPS / low | B FPS / low | A p50 / p95 / p99 / max, ms | B p50 / p95 / p99 / max, ms |
|---|---:|---:|---:|---:|
| Economy 1× | 59.14 / 33.20 | 59.16 / 32.54 | 16.82 / 20.53 / 25.22 / 41.43 | 16.81 / 20.33 / 22.97 / 43.23 |
| Combat 16× | 58.68 / 27.08 | 58.75 / 25.94 | 16.82 / 22.46 / 31.34 / 48.00 | 16.75 / 22.25 / 32.75 / 47.34 |

The additional windows alone gave lows of 32.68 → 38.79 FPS
and 28.86 → 28.67 FPS respectively. Median draw plus submission
CPU fell from 4.28 to 2.51 ms and 5.10 to 4.39 ms. The latter
reduction did not reliably improve the slowest combat frames.
Across the 18 captures per build, median frame time rose from
27.12 to 28.14 ms. Retain conquest as a regression case. Some
other short rows also regressed. No claim of smoother play at
every rate is warranted. All 132 timed windows (19,680 frames) ended without
whole-tick debt.

## Deterministic and headless checks

A standalone driver linked to each release library timed the same
800 calls to `Replay::step` with the thread clock. Four repeats per
build ran in ABBA ABBA order. Save encoding ran outside each interval.
The checked-in `service_ticks` repeats the replay and timing split.

| Thread CPU, ms per tick | Earlier p50 / p95 / max | Updated p50 / p95 / max |
|---|---:|---:|
| 68 building pulses per build | 2.077 / 3.447 / 4.622 | 0.396 / 0.736 / 1.477 |
| 3,132 other ticks per build | 0.140 / 0.393 / 2.354 | 0.124 / 0.322 / 1.968 |

The median building tick cost fell 81%. The change on ordinary ticks
also shows that clock speed and scheduling varied. The reduction in
queue work is the repeatable algorithmic result.

The 100,000-tick normal economy matched at all ten checkpoints,
ending with payload CRC32 `5bad46f4`. Both versions delivered 1,396
wares (0.112 per simulated second), with receipt latency p50 / p95 /
max of 226 / 480 / 1,798 ticks. Both made 1,104 routes and 15,456
candidate checks. No 2,400-tick stall remained. In these single runs
tick p50 / p95 went from 1.35 / 7.14 to 1.45 / 8.47 µs and peak RSS
from 7,256 to 7,288 KiB. No general economy speedup is established.

On the split grid, 256 walk and 256 freight queries again visited
68,862 and 63,372 vertices respectively, with 139 and 172 failures.
Successful search medians were 109 → 83 µs and 334 → 233 µs. This
road solver did not change. These single-run timings are controls.
The linked mills staffed all 1,104 roads with 1,459 deliveries over
100,000 ticks. Fifteen freight cuts produced a peak of eleven
unassigned loads and 23 deliveries during recovery, finishing with no pending
loads or 2,400-tick stalls. The pre-staffed carrier tests retained
tick 33 receipt at both 5,000 and 10,000 workers.

In three offscreen trials apiece the medium and combat runs retained
the earlier pixel and cue CRCs `d6e6d4a5` and `21494730` and save CRCs
`53c2413c` and `978801dd`. The held-tick redraw comparison passed.
On the physical X11 desktop both debug and release readback tests
found zero differing RGB pixels across 189 comparisons each. This
covers six player resolutions plus the Full HD fixture, three client
sizes, three scale modes, RGB, all 256 indices and a rotated palette.
The reference is the native CPU scaler. No matched DOS capture or
continuous human assessment of smoothness was available.

## Verification and limits

- `cargo fmt --check`, `cargo fmt --all --check`,
  `cargo clippy --all-targets --locked -- -D warnings`,
  `cargo test --locked` (340 passed, 127 ignored) and
  `cargo build --release` passed. Strict workspace Clippy also passed.
- `cargo test --release --locked -- --include-ignored --nocapture`
  reported 467 passes with German Gold, a local SoundFont and seven
  private save copies. Four private checks returned early. The
  original fortress fixture and four-port trade continuation are
  still missing. The opt-in desktop tests ran separately.
- Ran the [installation commands](../README.md#verify), including
  baseline, routing, replay, viewport, delivery, timber, economy,
  motion, campaign, both maritime checks, clustered demand,
  congestion, repeated cuts, linked mills, dense carriers and the
  100,000-tick free game, Roman II and economy workloads.
- The release smoke used `--silent --fullscreen --resolution 854x480
  --scaling sharp` with isolated XDG directories. A first keyboard
  sequence opened chapter selection. A direct click on **Letztes Spiel
  fortsetzen** loaded MISS203 at 36,363. The game advanced through
  1×, 2×, 4×, 8× and 16×, wrapped to 1×, paused and resumed at
  36,583 and visibly panned right. No diagnostic game mode was used.
  Repeating with `S2_PRESENT=cpu` exercised MIT-SHM, including the
  same speed cycle, pause and resume at 36,579 and the pan. This
  checks explicit CPU presentation. No GL fault was injected.
  The input was automated and the captured frames inspected locally.

## Repeating the measurements

Use the [installation variables](../README.md#verify) and isolated
private copies. The service replay starts on MISS203 at tick 36,363.
The combat replay starts at 49,396 on Roman II. A different save at
the same time does not reproduce the checksum test. Keep the X11
client visible for readback. The CPU trace and profile switches are
for test executables only. Omit them from the short matrix.

```sh
cargo test --release --locked --lib --no-run
S2_PROFILE=1 cargo test --release --locked --lib service_ticks -- --ignored --nocapture
export S2_TIMING=1 S2_PRESENT=gl XMODIFIERS=@im=none S2_TRACE_FRAMES=1
export S2_PAN_SAVE="$S2_SERVICE_SAVE"
S2_GL_VERIFY=1 cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
export S2_FRAMES=120 S2_RATES=1,2,4,8,16
for size in 854x480 800x600 1920x1080
do
    S2_BENCH_SIZE="$size" S2_CASES=medium \
        cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
done
S2_BENCH_SIZE=854x480 S2_CASES=combat,campaign-pan \
    cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
export S2_FRAMES=360 S2_RATES=16 S2_TRACE_CPU=1
S2_BENCH_SIZE=1920x1080 S2_CASES=medium \
    cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
S2_BENCH_SIZE=854x480 S2_CASES=campaign-pan \
    cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
```

For the earlier source snapshot use its RGB submission in the same
driver. Add just the thread timers and the test-only rustix time
feature for long control windows. Use the same input data and warm-up.
The development tree was unstaged throughout. The previous working
build includes M014 changes absent from the last commit. Executable
identifiers below distinguish the measured artifacts.

| Artifact | SHA-256 |
|---|---|
| Earlier application | `5177b387daa208c35c3c341a619c1c56e0d6fbb92875e33bfa856ece7f711dd0` |
| Earlier release tests | `2b35b3ac2ac75f214d3e96cfee04bdbf6a400559f65b5036fcb74cc0dddbea47` |
| Earlier tests with CPU tracing | `5fcef99bacac199a29826189b4c2662c7f91262d712867df7baf7b0b7624140d` |
| Updated release tests | `6a6cb941adc256db2a88dd45514bfd1fd3165fce0df816f4d300b69be6950ef3` |
| Updated application | `53a8576a7ebb4de3ab93c1b2fe02c68c3f972473aeb7992e03f14c96a46494e5` |
