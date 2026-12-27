# M015.5 · Fullscreen frame pacing

27 December 2026 · ThinkPad X270 · Intel HD 520 · X11

## Repeating the compositor measurement

The [earlier 45 runs](M015_5_VERIFICATION.md#initial-results-before-the-compositor-review)
preceded the 32-pixel block optimization. Both builds here include that
optimization. The control is `fc9cd12`. The update also synchronizes fullscreen
swaps and rejects unreachable approaches to outdoor jobs.

Use the [original procedure](M015_5_VERIFICATION.md#physical-display-measurements)
on each build. The internal panel ran at 1920 × 1080 and 60 Hz on AC power.
The three game buffers used sharp presentation, Automatic interface size
and the German installation. The medium scene starts at AKARTE07 tick
30,000 with 29 workers. Windows adds the priorities and main panels.
Siege starts at Roman IV tick 112,626 with 455 workers and two opponents
with 67 and 74. Each run resets to the same snapshot at the selected speed.
The benchmark excludes 12 warmup frames and records 120 intervals.

Use an isolated copy of the slot 7 save, keep builds and other benchmarks
idle and leave the fullscreen client visible. With the installation variables
set, the following commands reproduce one pass. Captures and saves stay
outside the repository.

```sh
out=$(mktemp -d)
cargo test --release --locked --lib --no-run
for size in 854x480 800x600 1920x1080
do
  S2_CASES=medium,windows,siege S2_RATES=1,2,4,8,16 \
    S2_PRESENT=gl S2_TIMING=1 S2_TRACE_FRAMES=1 S2_TRACE_CPU=1 \
    S2_FRAMES=120 S2_BENCH_SIZE="$size" cargo test --release --locked \
    --lib frame_matrix -- --ignored --nocapture > "$out/$size.log" 2>&1
done
S2_PROFILE=1 cargo test --release --locked --lib roman_iv_siege_trace -- --ignored --nocapture
```

## Diagnosis

**Display timing.** The original host started its next interval from the
actual wake time. An oversleep moved all subsequent deadlines. Interval
zero let the completion time vary with the cost of the scene on each frame.
In the control, 44 of 175 intervals above 25 ms spent more than 16.67 ms
waiting and polling. The longest interval was 52.51 ms, with 49.94 ms in
that stage. Another source of delay was real work. In 36 of those 175
intervals the thread spent over 16.67 ms on simulation, UI, drawing and
submission combined. The groups may overlap.

With interval one the driver can pace fullscreen submissions. Adding a
fixed sleep to every synchronized frame risks waiting twice. The host now
lets the driver get up to three refresh intervals ahead of the nominal
clock before it throttles polling. It advances the deadline at 60 Hz when
ahead and restarts it from the actual time when behind. A long pause
cannot accumulate unlimited catch-up frames. A rejected request, GL
fallback or return to windowed mode restores host pacing. The same
fullscreen transition is exercised in the benchmark and native client.

**Simulation work.** Several long frames coincided with the building
pass at tick 45 modulo 48. A diagnostic replay traced four starts at
(29,41), (37,33), (37,36) and (39,33). Each selected fish across water.
At least one neighbor of each target was passable, but all such neighbors
were on an unreachable shore. The four failed requests removed 1,705,
1,950, 1,884 and 2,016 nodes respectively from the FIFO on each observed
pass. Repeated attempts were legitimate. The repeated exploration of the
starting shore was avoidable.

The [terrain index](ARCHITECTURE.md#m014--pathfinding-movement-and-logistics-optimization)
uses the same six-way wrapping and permanent exclusions as the pathfinder.
A valid path longer than one step needs a passable neighbor of the goal.
If the start lies on traversable terrain, every intermediate step must be
in its terrain component. Objects can close a path within that component.
They cannot connect two excluded shores. The normal search handles all
surviving requests, including exact path ties. No work is deferred, no
fish is substituted and no additional random number is drawn. See the
[original handlers](ARCHAEOLOGY.md#m0155-fullscreen-timing-and-failed-walks).

## Isolated siege results

Separate release runs alternated control, updated, updated, control.
Each restored slot 7 at tick 112,386 and continued for 5,000 ticks with
a comparison twin. Inclusive profile counters cover both copies, each
with one player economy and two rivals. Nested durations overlap.
The per-tick timings cover only the primary replay step.

| Measurement | Control 1 | Updated 1 | Updated 2 | Control 2 |
|---|---:|---:|---:|---:|
| Single-target requests | 2,370 | 2,370 | 2,370 | 2,370 |
| Searches started | 2,370 | 1,470 | 1,470 | 2,370 |
| Nodes removed from queue | 1,784,682 | 56,842 | 56,842 | 1,784,682 |
| All requests, elapsed ms | 2,479 | 110 | 134 | 2,427 |
| All production passes, elapsed ms | 2,676 | 264 | 313 | 2,594 |
| Tick p99 ms | 13.27 | 4.20 | 5.84 | 12.86 |
| Worst tick ms | 32.17 | 33.96 | 23.20 | 38.24 |

The same 900 unnecessary searches were avoided in both comparisons.
Queue removals fell 96.8%. Each run recorded 31 deliveries, 31 shots,
31 impacts, one destroyed post, 21 casualties and 14 successful restores.
Worst tick duration varied independently of search volume.

## Fullscreen results

Each pass contains 5,400 frames. The pooled rows combine 10,800 frames per build.

| Pass | FPS | 1% low | p95 ms | p99 ms | Worst ms | >25 ms | >33⅓ ms | <8 ms | Debt frames | Peak ticks | End ticks |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Control 1 | 58.44 | 25.59 | 23.08 | 31.72 | 52.51 | 175 | 44 | 36 | 23 | 2 | 1 |
| Updated 1 | 59.09 | 23.19 | 25.35 | 35.14 | 81.68 | 290 | 78 | 154 | 44 | 6 | 1 |
| Control 2 | 57.41 | 22.48 | 25.21 | 37.27 | 85.14 | 281 | 93 | 75 | 31 | 6 | 1 |
| Updated 2 | 59.59 | 24.79 | 23.04 | 33.55 | 60.65 | 199 | 60 | 134 | 32 | 7 | 0 |
| Pooled before | 57.92 | 23.66 | 24.02 | 34.63 | 85.14 | 456 | 137 | 111 | 54 | 6 | 2 |
| Pooled after | 59.34 | 23.91 | 24.34 | 34.62 | 81.68 | 489 | 138 | 288 | 76 | 7 | 1 |

Each scene below combines both passes and all five rates, giving 1,200 intervals per build. Each cell shows **control → updated**.

| Game buffer | Scene | FPS | 1% low | p95 ms | p99 ms | >25 ms | Debt frames | CPU % | RSS MiB |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 854 × 480 | Medium | 57.87 → 59.52 | 20.78 → 24.19 | 22.70 → 25.18 | 33.81 → 34.50 | 41 → 62 | 0 → 0 | 13.4 → 22.6 | 178.5 → 178.6 |
| 854 × 480 | Windows | 58.44 → 59.51 | 25.42 → 25.40 | 22.93 → 25.53 | 32.17 → 34.17 | 42 → 71 | 0 → 0 | 16.8 → 25.7 | 179.2 → 179.8 |
| 854 × 480 | Siege | 57.75 → 57.75 | 22.76 → 19.12 | 24.45 → 26.54 | 38.25 → 40.65 | 56 → 71 | 17 → 40 | 25.4 → 37.6 | 187.0 → 187.5 |
| 800 × 600 | Medium | 58.68 → 59.77 | 27.26 → 29.43 | 22.61 → 23.03 | 30.21 → 30.05 | 27 → 40 | 0 → 0 | 21.6 → 27.3 | 178.6 → 179.1 |
| 800 × 600 | Windows | 58.13 → 59.60 | 23.92 → 24.09 | 24.10 → 22.77 | 32.43 → 34.62 | 50 → 42 | 0 → 0 | 28.0 → 32.6 | 180.1 → 180.6 |
| 800 × 600 | Siege | 57.55 → 59.47 | 23.37 → 24.29 | 26.39 → 24.69 | 34.19 → 35.14 | 73 → 55 | 19 → 22 | 33.4 → 40.3 | 187.6 → 187.9 |
| 1920 × 1080 | Medium | 58.50 → 59.64 | 27.89 → 24.98 | 23.01 → 22.54 | 29.89 → 33.12 | 40 → 39 | 0 → 0 | 37.9 → 46.4 | 191.1 → 191.3 |
| 1920 × 1080 | Windows | 57.04 → 59.52 | 24.61 → 24.96 | 26.74 → 23.88 | 36.92 → 33.80 | 73 → 55 | 0 → 0 | 43.2 → 53.8 | 192.4 → 192.5 |
| 1920 × 1080 | Siege | 57.34 → 59.30 | 22.06 → 24.35 | 24.53 → 23.85 | 38.29 → 35.17 | 54 → 54 | 18 → 14 | 44.9 → 53.5 | 200.1 → 199.9 |

[All 180 runs](M015_5_PACING_FRAMES.csv) retain case, speed, frame and tick
percentiles, resident memory, CPU, timing stages and whole ticks due.
`before` and `before2` use the control. `after` and `after2` use the update.
We ran them in the order shown above. The updated client logged successful
interval-one requests on all nine GL surfaces per pass. The shader,
texture upload, game resolution, camera and sharp sampling were unchanged.

For each group, divide frames by total elapsed time. The 1% low is
1,000 divided by the mean duration in milliseconds of the longest
1% of intervals, rounding the count up. Percentiles use nearest ranks.
CPU and RSS are medians of the individual runs. The CPU column measures
main-thread time as a percentage of one logical CPU. End ticks sum the
whole ticks still due at the end of independent samples. The CSV's
`wait` includes X11 polling. `sim` includes UI work, `swap` includes upload
and submission. The `work_cpu` series times the thread from just after
polling to just after submission. CPU clocks and wall time can differ
substantially. Percentiles for different stages need not refer to the
same interval.

### Interpretation

* **Full HD.** Over 3,600 intervals per build, average FPS rose from
  57.62 to 59.48. The p95 and p99 fell from 24.57 and 36.25 ms to 23.20
  and 33.82 ms. Intervals above 25 ms fell from 167 to 148. Full HD
  siege averaged 59.30 FPS, up from 57.34. CPU share for the Full HD
  runs rose from 41.8% to 51.4%. Peak RSS stayed close to 200 MiB.
* **Smaller buffers.** The 800 × 600 p95 improved by 1.00 ms while p99
  rose by 0.88 ms. The two 854 × 480 passes showed more intervals over
  25 ms after the update, 204 versus 139. The change in background load
  makes attribution difficult. The first updated 854 × 480 pass accounts
  for 136 of those 204 intervals. No other applications were suspended.
* **Consistency.** Across all three sizes median absolute error from
  16⅔ ms fell from 1.54 to 1.13 ms. Pooled p95 rose by 0.32 ms and
  p99 changed by only 0.01 ms. Intervals shorter than 8 ms increased.
  The host can submit quickly after a slow frame when the driver has
  room in its queue. Timing swap returns cannot measure physical scanout,
  tearing or hand-to-screen latency.
* **Simulation.** Main-thread CPU p50 / p95 for the recurring siege
  production tick fell from 8.52 / 22.72 ms across 64 pulses to
  2.62 / 5.13 ms across 61 pulses. At 16× the updated runs advanced
  126.48–127.52 ticks/s against the nominal 128. Timing starts before
  the first poll and ends after the last submission, leaving a fraction
  of the measured time for the next pump. One updated 854 × 480 siege
  run at 8× ended one tick behind. The other 89 updated runs ended
  without whole ticks outstanding. No tick was discarded.
* **Remaining stalls.** The longest updated interval lasted 81.68 ms
  at 854 × 480 during 8× siege. Waiting and polling took 31.13 ms.
  Simulation and UI took 17.79 ms elapsed but 3.15 ms of thread CPU.
  Drawing took 32.11 ms elapsed and 5.79 ms of thread CPU. This is
  consistent with substantial blocking or descheduling. The trace
  cannot establish a specific driver or scheduler cause.

## Focused 854 × 480 comparison

The full matrix showed a higher p95 at this resolution. We repeated all
three scenes with only 1× and 16×, measuring 180 intervals per case and
running the control, update, update and control back to back. Use the same
commands with `S2_BENCH_SIZE=854x480`, `S2_RATES=1,16` and `S2_FRAMES=180`.
Linux CPU pressure from `/proc/pressure/cpu` (some, avg10) ranged from
10.33% to 12.85% at the four starts. It was 53.07% at the start of the
first updated hardware pass above. Pressure is a system-wide observation,
not a measurement of which process delayed a given frame.

[The 24 additional runs](M015_5_PACING_854.csv) contain 2,160 intervals per
build. The labels baseA and baseB denote the control. Each cell below shows
**control → updated**. Keep this sample separate from the five-rate matrix.

| Scene | FPS | 1% low | p95 ms | p99 ms | >25 ms | Debt frames |
|---|---:|---:|---:|---:|---:|---:|
| Medium | 59.20 → 60.00 | 37.75 → 37.64 | 20.91 → 20.49 | 23.78 → 24.64 | 5 → 6 | 0 → 0 |
| Windows | 59.33 → 59.97 | 33.96 → 30.61 | 19.74 → 21.91 | 24.25 → 26.87 | 7 → 22 | 0 → 0 |
| Siege | 58.53 → 59.95 | 24.47 → 31.70 | 23.70 → 21.70 | 31.78 → 26.37 | 30 → 12 | 16 → 4 |
| Combined | 59.02 → 59.97 | 29.10 → 32.32 | 21.29 → 21.34 | 27.28 → 26.31 | 42 → 40 | 16 → 4 |

Every run finished without whole ticks outstanding. Median CPU share rose
from 24.1% to 33.3% of one logical CPU. The lower siege search cost and
higher average frame rate were repeatable. A general improvement in p95
at this resolution was not. Management windows still had more long
intervals. The measurements combine two changes, so they cannot assign the
difference to a single driver, rendering or polling operation.

The longest updated Windows interval in this comparison spent 44.5 of
48.74 ms waiting and polling. We tried a larger allowance before the host
limiter intervenes in a separate diagnostic harness linked to the release
library. At 854 × 480 with both windows open, we measured 180 frames at
1× and 16× in order 3, 4, 5, 5, 4, 3. Each setting gave 720 intervals.

| Allowance in frame intervals | FPS | p95 ms | p99 ms | >25 ms |
|---|---:|---:|---:|---:|
| 3 | 60.00 | 19.05 | 22.27 | 4 |
| 4 | 59.97 | 18.76 | 22.36 | 6 |
| 5 | 59.92 | 19.38 | 27.33 | 10 |

We kept three. A larger allowance increased the count of long intervals
and lets an unsynchronized driver submit more frames in quick succession.
The guard limits how far polling can advance against the host clock.
It cannot determine the actual number of frames queued by the driver.

## Regression and release checks

* Formatting and all-target Clippy with warnings denied passed. The
  default debug suite reported 427 passed, 142 ignored and no failures.
  The release library passed 393 defaults and 93 opt-in tests. We also
  ran all 21 opt-in host tests and 28 installation tests in debug.
  Some optional tests return early without private fixtures. Slots 4,
  6 and 7 were present, using copies outside the repository.
* The new wrapped two-shore test compares exact direction sequences with
  the full FIFO search on 5,184 start and destination pairs. It includes
  a solid object, a closed start, a closed target, a direct step across
  the seam, a changed ground table and a terrain edit. The existing
  2,470-pair test passed too.
* An external replay driver linked each release library in turn. Use
  the saved mission with normal starting stock and seed 1234. Resume
  the private saves, advance slots 4 and 6 for 1,250 ticks each and
  slot 7 for 5,000 ticks. Continue any open diary at the next tick
  with sequence zero. At each absolute tick equal to 45 modulo 48,
  and at each final tick, capture and encode the original map and
  scenario. All 27, 27 and 105 checkpoints respectively matched
  byte for byte. The short UI continuations also retained their
  [previous CRCs](M015_5_VERIFICATION.md#save-continuation).
* Clock tests cover blocking swaps, an immediately returning driver,
  a minute-long interruption and the host-only wait. With llvmpipe
  under Xvfb, GL readback matched the CPU image at 533 × 333, 971 × 797
  and fullscreen 1920 × 1080 across RGB, indexed and rotated palette
  patterns. This checks pixels separately from the Intel hardware timings.
* The standalone release started fullscreen on an isolated X11 server.
  We used English with OpenGL and German with MIT-SHM. In both, Alt+Enter
  restored the 640 × 480 launcher, Roman I opened at 1280 × 720, and the
  in-game menu and repeated fullscreen switches worked. The GL log
  confirmed intervals 1, 0, 1, 0 and 1. Both sessions kept ticking.
  Software GL smoke-test FPS are excluded from the hardware results.

```sh
cargo fmt --all --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --release --locked --lib
cargo test --release --locked --lib -- --ignored --nocapture
cargo test --locked --bin settlers2-rs --test installation -- --ignored --nocapture
# With a separate, unobscured X11 display for readback
S2_GL_VERIFY=1 S2_TIMING=1 S2_PRESENT=gl LIBGL_ALWAYS_SOFTWARE=true LP_NUM_THREADS=1 \
  cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
cargo build --release --locked
```

The measured test executables have SHA-256 values
`4f865a940e9d51e7f657adf76cc72216cb4138639ecdfc0311b8ba5b66ac1de4`
(control) and
`baf15679b29dde14aa50eab06dd7de7cd4dde21a6c6ad6c4613ae977801fde06`
(updated). The local `target/release/settlers2-rs` is 7,825,920 bytes,
SHA-256 `116c23bf9cd7e191b9defa900a9ea593f5d4be80430c994b1584e0048a5bc2c9`.
