# M014 · Conquest frame times and interpolation CPU cost

26 December 2026 · [First M014 results](M014_VERIFICATION.md) · [Per-run data](M014_FOLLOWUP_FRAMES.csv) · [Driver](../examples/frame_cost.rs)

**At 854×480 the 16× combat 1% low rose from 21.4 to 28.9 FPS.**
Median presentation time on the three capture events fell from 37.6
to 25.1 ms across six runs per build. All combat runs finished with
zero tick debt. Some captures still missed a refresh. Full HD at
16× remains a weaker result.

**Between-tick drawing used 17.9% less CPU** in a paired comparison
with forced redraws in the final build. Across separate desktop runs
at 1× the median main-thread CPU share fell from 31.7% to 25.5% of
one core. Those readings include more than worker drawing and have
substantial run-to-run variation.

## What caused the spikes

The [earlier run](M014_VERIFICATION.md#physical-x11-results) compared M013
with the first M014 implementation. The 16× Roman II combat 1% low
went from 24.0 to 21.0 FPS. Four slow intervals determined each value.
The 1× economy exposed a separate cost. A worker between two tick poses invalidated the object pass, including
a new search for visible roads, borders and objects. Many of the
affected tiles were empty.

In the original 16× combat traces all 720 intervals advanced at least
one tick, including the first after warm-up. None reused the preceding
tick's scene. The four slowest frames in each build all included a
conquest. Group frames by whether the interval from the preceding
completed tick (exclusive) to the current tick (inclusive) contains a
capture. This identifies the same nine events in each build even when
the pump finishes several ticks at once.

| Original 16× traces | M013 | First M014 |
|---|---:|---:|
| Frames outside conquest per build | 351 | 351 |
| Outside conquest p50 / p99 / max, ms | 16.74 / 25.33 / 27.99 | 16.76 / 25.19 / 29.43 |
| Conquest p50 / max, ms | 31.63 / 51.60 | 31.31 / 52.44 |
| Median simulation plus UI on capture frames, ms | 8.15 | 11.37 |
| Median draw on capture frames, ms | 9.60 | 8.32 |
| Four longest frames, ms | 51.60, 41.70, 39.18, 34.33 | 52.44, 52.34, 48.39, 37.42 |

At ticks 49,938, 49,970 and 50,003 the simulation rebuilds claims
and edges. In the same presentation the renderer discovers newly visible terrain,
recomposes roads and borders, and draws the scene. The host can also
spend time waiting on the window system or submitting to GL. The
original tail comparison alone cannot assign a cost to interpolation.

Temporary timers in a separate build split the conquest ticks and
world pass. On the first instrumented replay at 49,938, walking the
old disks and sorting took 0.69 ms. Frontier comparison and marking
edges took 1.35 ms. Rechecking loss took another 0.38 ms. Updating
terrain took 3.16 ms, roads 0.78 ms and objects 0.89 ms. The timers
are inclusive of scheduling delays. These individual observations
guided the changes. The comparisons below use builds without those
timers.

## Implementation and safeguards

- Collect the same union of affected nodes with one bit per cell in
  x-major order. Iterate set bits in ascending order to preserve the
  previous sorted traversal. A 256×256 map needs 8 KiB for the mask.
  Copy the old overlay values into the existing temporary flood field.
  When a key is absent, use the map value. Compare against the completed
  frontier before publishing, then demolish and prune in the old order.
  Keep the strength, protection, equal-claim and contact rules.
- In-bounds coordinates skip two Euclidean remainders. Out-of-bounds
  coordinates still wrap on both axes. Tests include negative coordinates,
  distant seams and the extrema of signed 32-bit coordinates.
- On a reveal or grade change, include both the old and new projected
  footprints, clipped into horizontal strips two grid rows high. This
  limits the amount of already lit terrain repainted between separated
  changes. Preserve draw order, the one-pixel face margins, vertex light,
  fog and the exposed scroll strips.
- For each clipped scan line, compute the three weighted numerators
  for texture U, texture V and light at the first pixel. Each edge
  weight is affine in x. If the first two weights change by dp and dq,
  the third changes by −dp−dq. Add the weighted delta on every pixel,
  even where the triangle misses. Keep exact signed 64-bit numerators
  and apply the existing integer division only at covered pixels.
  This preserves texture truncation, transparent index zero and flat
  lighting. The [pixel oracle](../src/render/tests.rs) evaluates the
  three edge functions and divides directly at each pixel.
- For a new fraction at the same tick, camera and overlay settings,
  restore the indexed road and terrain layer. Replay occupied projected
  tile indices in their original order, including scenery, figures,
  loads, shadows, labels and cues. A later row can hide an earlier
  figure. Keep clipped actors in the list because a fraction can bring
  them into view. A new tick, camera or map overlay rebuilds the list.
  A new replay gets a new renderer. The hand, windows and palette
  still update independently. There is no frame skipping, extra tick
  delay or cache data in saves.

For the fixed camera, a separate diagnostic compared visibility and
effective elevation immediately before and after each conquest. No
elevation changed at these ticks. For each visible tile with at least
one changed corner, project the four vertices, include the one-pixel
margin and clip to 854×480. Compare the union's bounding rectangle
to the sum of bounding rectangles in 56-pixel-high strips. Areas
count pixels cleared, independent of CPU speed or triangle coverage.

| Tick | Newly seen nodes on map | Changed tiles in view | Old area | New area | Reduction |
|---:|---:|---:|---:|---:|---:|
| 49,938 | 214 | 82 | 198,682 | 134,062 | 32.5% |
| 49,970 | 79 | 71 | 131,328 | 103,064 | 21.5% |
| 50,003 | 52 | 8 | 30,720 | 8,984 | 70.8% |

## Fixed work on the X270

Use the same German Gold installation, seed 1234, camera, palette
sequence and 854×480 surface across three builds. **A** is the initial
M014 release, **I** is the intermediate build before the scan-line
change, and **B** is the final release candidate. No X11 window
opens. Run three trials per invocation in order A I B, B A I, I B A.
Decode the same snapshot before each trial. Start with a separate
renderer holding the simulation still for eight cycles of all 16 fractions.
Read Linux thread CPU time from `/proc/thread-self/schedstat` across
all 128 draws and divide by 128. Exclude first paint. Compare the
last pose to the first. This batch isolates drawing from simulation,
window polling and submission.

For the advancing sequence start AKARTE07 at HQ after 30,000 ticks,
step 32 times and draw fractions 0, 2, …, 14 after each step. For
combat use the Roman II dispatch save at 49,396. Issue the three
strongest-first attacks, advance 450 ticks and then draw at each of
the next 270 tick boundaries. Time the step and draw separately with
a monotonic clock. Hash every output frame and ordered animation cue
outside those timings. The digest covers all 256 or 270 frames.
Serialize the final replay using the benchmark's settlement envelope.

The table gives medians of nine trial values. The first row measures
CPU time on the held economy scene. For the other rows, take the
median elapsed draw time within each trial, excluding the first tick.
The advancing sequence includes desktop compositing and palette
expansion. The three executables use the same Rust driver compiled
with `rustc -O` against their respective Cargo release libraries.

| Draw workload | A ms | I ms | B ms |
|---|---:|---:|---:|
| Economy CPU per held sample | 1.031 | 1.060 | 1.057 |
| Economy elapsed at tick boundary | 1.108 | 1.263 | 1.164 |
| Economy elapsed between ticks | 1.064 | 1.083 | 0.924 |
| Combat elapsed at tick boundary, all ticks after the first | 1.523 | 1.319 | 1.412 |

The held CPU numbers changed substantially between sessions. In the
initial A/I comparison the medians were 1.138 and 0.874 ms per draw.
In the three-way comparison above, individual A trial means ranged
from 0.989 to 1.974 ms and B from 0.936 to 2.200 ms. A cross-process
CPU saving of a specific size is unreliable here.

**Paired interpolation check.** Hold B at tick 30,000. First compare
all 16 fractions against forced redraws, including cues. The frame
changed on 11 of the 15 transitions. Alternate which path goes first
for 12 pairs of 128 draws on the same renderer. No minimap is open.
Both paths use identical interpolation. `draw_play` forces the ground
comparison and a full traversal of the visible object layer.
`draw_live` reuses the ground and occupied tile list.

The median CPU time per frame across batches was **1.218 ms forced
and 1.000 ms cached**. The cached path used less CPU in 11 of the
12 pairs. The ratio of medians gives a 17.9% reduction. This comparison
isolates the redraw strategy inside the final build. It does not
estimate the cost of the interpolation arithmetic alone.

For each of the three capture ticks, take the median over nine
repetitions. The last row pools all 27 captures per build. The sum
is measured per event before taking the median.

| Tick | Step A → B, ms | Draw A → B, ms | Step + draw A → B, ms |
|---:|---:|---:|---:|
| 49,938 | 3.587 → 2.254 | 6.456 → 4.590 | 9.898 → 6.659 |
| 49,970 | 5.222 → 2.088 | 5.784 → 4.804 | 10.263 → 7.012 |
| 50,003 | 4.839 → 1.720 | 3.014 → 2.765 | 7.784 → 4.433 |
| All | 4.839 → 2.042 | 5.563 → 3.892 | 9.553 → 5.625 |

The combined median fell **41.1%**. This measures the same work
independent of how many simulation steps fit into a host frame.
For I the pooled draw median was 4.025 ms and the combined median
was 5.781 ms. The difference between I and B is small relative to
the variation across runs. All three builds matched every trial's
aggregate CRC32 for pixels and cues and for the final encoded save.

| Sequence | Last tick | Pixels and cues | Save |
|---|---:|---|---|
| Economy | 30,032 | `d6e6d4a5` | `53c2413c` |
| Combat | 50,116 | `21494730` | `978801dd` |

## What changed after the first desktop comparison

Round 1 compared the first M014 release with an **intermediate**
build containing all changes above except incremental scan-line
sampling. Its application SHA-256 was
`30a52f8eab312e9a351db305d77704dede85314eee89c8e6bcc2dbd68303193c`.
The corresponding X11 test binary was
`01da09726ebb18aa7ca8090cabf4ae9cff9a9a5f454ac84b70310efa1e284256`.

Six windows per build at each primary setting showed a reduction in
1× economy CPU from 29.7% to 27.4% of one core. In 16× combat the
median capture frame fell from 36.29 to 32.85 ms, but the pooled 1%
low barely moved, 21.6 to 21.5 FPS. The worst frame rose from 54.0
to 61.6 ms. At 49,938 the intermediate build spent 15.15 ms on
simulation and UI and 29.53 ms on drawing during that slowest
presentation. The remaining 16.92 ms covered waiting and submission.
The next frame completed seven ticks and cleared debt in 8.92 ms.

A narrower rectangle helps only with pixels that can be skipped. The
first capture still clears 134,062 pixels. A separate synthetic check
of clipped triangles suggested that advancing weighted texture and
light coordinates could cut the remaining raster work. That prompted
the direct pixel oracle and a second run of the entire desktop matrix.
The [CSV](M014_FOLLOWUP_FRAMES.csv) preserves both rounds. Each has
its own control. The comparison below uses **round 2** for both builds.

## Physical X11 comparison

**Control A** is the unstaged M014 build measured in the original
report. **Optimized B** adds the changes above. The builds use release
optimization, rustc 1.100.1, the same desktop benchmark source and the
same private save copies. The control application SHA-256 matches
the first report. The timing runs use the release library test
executables.

| SHA-256 | Control A | Optimized B |
|---|---|---|
| Application | `e2d36242322a35af6bc22dacfafc8d3b6fb5e89cb52889b54d515e888a84f156` | `5177b387daa208c35c3c341a619c1c56e0d6fbb92875e33bfa856ece7f711dd0` |
| X11 test binary | `b168832c131e1c134e766dfa2e651fb2a41941ebfe543ee961500151aea1e387` | `2b35b3ac2ac75f214d3e96cfee04bdbf6a400559f65b5036fcb74cc0dddbea47` |

Physical ThinkPad X270, i5-6300U, 16 GB, HD Graphics 520, Debian
13.8, XFCE on X11, Mesa 25.0.7, internal 1920×1080 display at 60 Hz.
AC power and powersave governor. Sharp scaling, Mesa GL and a
1920×1080 fullscreen client. Full HD logical rendering is a test
fixture. The shipping resolution choices are unchanged. No builds
ran during the matrix. Other desktop activity, scheduling and
temperature can affect these short samples. Timings cover host
presentations, including polling and waits. They do not measure
physical scanout or input latency.

Run A B B A. Each pass measures the medium economy at three logical
sizes, then combat and a seven-pixel-per-frame pan from Roman IV HQ
at tick 36,363. Restore each case at each rate. Exclude 12 warm-up
frames, then time 120 presentations with the real accumulator and
6 ms host budget. Repeat the primary 854×480 economy at 1× and
16× combat in order A B B A A B B A.
These two rows have 720 intervals per build. The others have 240.
Eight intervals determine each of the two larger samples’ 1% lows.

Pool intervals within each build and row. FPS columns give mean FPS
and the reciprocal of the mean of the slowest 1% rounded up to whole
frames. Frame times are nearest-rank p50, p95, p99 and maximum in ms.
The [CSV](M014_FOLLOWUP_FRAMES.csv) labels A as `control` in both rounds.
The `optimized` rows describe I in round 1 and B in round 2.
It includes per-run tick distributions,
ticks/s, thread CPU as a percentage of one core, process RSS, draw and
submission medians, peak and ending debt in ticks and longest time to
a debt-free presentation. The GL presenter scales during submission.

| Scene and speed | A FPS / low | A frame ms | B FPS / low | B frame ms |
|---|---:|---|---:|---|
| 854x480 medium 1× | 59.1 / 32.1 | 16.8 / 20.9 / 25.9 / 38.4 | 59.1 / 30.6 | 16.8 / 21.0 / 28.2 / 43.7 |
| 854x480 medium 2× | 59.0 / 28.9 | 16.8 / 20.9 / 27.4 / 48.6 | 59.0 / 30.2 | 16.8 / 21.8 / 27.6 / 35.8 |
| 854x480 medium 4× | 59.2 / 30.4 | 16.8 / 21.2 / 24.0 / 45.3 | 59.0 / 31.7 | 16.8 / 21.9 / 27.0 / 37.1 |
| 854x480 medium 8× | 59.2 / 30.0 | 16.9 / 20.7 / 26.6 / 42.7 | 59.0 / 28.7 | 16.7 / 20.4 / 29.7 / 42.0 |
| 854x480 medium 16× | 59.0 / 27.6 | 16.8 / 21.3 / 27.2 / 52.2 | 58.6 / 27.2 | 16.8 / 21.9 / 27.3 / 51.5 |
| 800x600 medium 1× | 59.2 / 33.7 | 16.8 / 21.0 / 26.4 / 35.0 | 59.1 / 31.1 | 16.9 / 20.8 / 27.1 / 36.9 |
| 800x600 medium 2× | 59.3 / 35.8 | 16.8 / 19.5 / 23.4 / 35.1 | 59.3 / 39.0 | 16.8 / 20.8 / 24.5 / 26.8 |
| 800x600 medium 4× | 58.8 / 29.1 | 16.8 / 21.0 / 29.4 / 40.4 | 59.4 / 34.9 | 16.8 / 21.5 / 26.0 / 33.6 |
| 800x600 medium 8× | 59.1 / 29.9 | 16.9 / 21.8 / 24.2 / 47.6 | 59.0 / 30.6 | 16.8 / 21.1 / 26.3 / 42.4 |
| 800x600 medium 16× | 59.4 / 42.4 | 16.8 / 19.9 / 23.2 / 23.9 | 59.4 / 45.4 | 16.8 / 20.0 / 21.7 / 22.5 |
| 1920x1080 medium 1× | 58.6 / 28.2 | 16.7 / 19.3 / 33.5 / 37.7 | 58.5 / 29.5 | 16.7 / 21.1 / 31.5 / 37.8 |
| 1920x1080 medium 2× | 58.9 / 32.9 | 16.7 / 20.3 / 27.5 / 35.3 | 58.4 / 32.0 | 16.8 / 21.5 / 29.6 / 33.2 |
| 1920x1080 medium 4× | 55.1 / 24.8 | 16.8 / 29.5 / 36.5 / 45.3 | 58.3 / 30.6 | 16.6 / 24.1 / 30.3 / 36.8 |
| 1920x1080 medium 8× | 58.9 / 33.3 | 16.7 / 20.0 / 25.9 / 33.8 | 58.8 / 30.1 | 16.8 / 20.0 / 30.7 / 37.4 |
| 1920x1080 medium 16× | 58.7 / 31.2 | 16.7 / 19.1 / 30.6 / 33.5 | 55.0 / 22.9 | 16.8 / 28.9 / 40.7 / 49.2 |
| 854x480 combat 1× | 58.8 / 29.9 | 16.8 / 23.0 / 30.6 / 36.1 | 59.2 / 35.4 | 16.8 / 22.4 / 26.3 / 30.5 |
| 854x480 combat 2× | 58.3 / 22.8 | 16.7 / 22.3 / 34.2 / 55.8 | 59.0 / 31.2 | 16.9 / 23.5 / 28.8 / 34.0 |
| 854x480 combat 4× | 59.4 / 35.8 | 16.3 / 22.6 / 27.0 / 29.3 | 59.1 / 32.7 | 16.9 / 23.9 / 29.0 / 33.6 |
| 854x480 combat 8× | 58.2 / 26.5 | 16.8 / 24.8 / 33.4 / 42.9 | 58.3 / 23.4 | 16.7 / 21.5 / 38.5 / 45.8 |
| 854x480 combat 16× | 58.2 / 21.4 | 16.8 / 22.2 / 38.4 / 63.4 | 58.9 / 28.9 | 16.8 / 21.8 / 30.1 / 49.5 |
| 854x480 campaign-pan 1× | 57.7 / 26.5 | 16.8 / 24.6 / 33.2 / 42.1 | 58.6 / 26.5 | 16.8 / 24.0 / 29.8 / 47.9 |
| 854x480 campaign-pan 2× | 59.2 / 33.2 | 16.8 / 21.5 / 26.6 / 37.2 | 57.6 / 30.2 | 16.7 / 25.7 / 30.7 / 35.9 |
| 854x480 campaign-pan 4× | 58.9 / 27.5 | 16.7 / 20.0 / 28.6 / 51.5 | 57.8 / 29.0 | 16.8 / 25.8 / 31.0 / 37.8 |
| 854x480 campaign-pan 8× | 58.5 / 27.0 | 16.8 / 21.2 / 36.0 / 38.4 | 58.3 / 27.3 | 16.7 / 22.4 / 33.3 / 42.9 |
| 854x480 campaign-pan 16× | 57.5 / 26.6 | 16.7 / 28.0 / 33.7 / 45.0 | 58.7 / 34.5 | 16.7 / 24.3 / 28.5 / 29.4 |

### Reading the final desktop results

At 854×480 the medium economy held 58.6–59.1 FPS in B. For 1× the
median of the six draw medians fell from 3.985 to 3.143 ms. The CPU
ranges were 27.4–39.7% in A and 24.0–29.3% in B. Both averaged
59.1 FPS. The 1% low went from 32.1 to 30.6 FPS. Interpolation still
has a cost compared with the earlier M013 tick-only control. Peak
sampled RSS for this view across all speeds was 183,640 → 183,440 KiB.
Every medium window at all sizes ended each pump with zero whole
ticks of debt.

Group the 16× combat intervals by capture as in the original trace.
In each build 18 frames included a capture and 702 did not. The
components are medians, in ms, and need not sum to the frame median.

| 16× event | Simulation + UI A → B | Draw A → B | Whole frame A → B |
|---|---:|---:|---:|
| 49,938 | 13.75 → 6.58 | 13.98 → 12.54 | 38.89 → 30.26 |
| 49,970 | 10.41 → 6.58 | 12.05 → 10.80 | 35.80 → 26.51 |
| 50,003 | 14.06 → 4.91 | 9.60 → 5.31 | 34.88 → 23.76 |
| All captures | 12.24 → 6.37 | 12.43 → 10.29 | 37.60 → 25.10 |
| Other frames | 0.41 → 0.40 | 4.06 → 3.77 | 16.75 → 16.74 |

All eight intervals used in A's 1% low contained a conquest. Six of
B's eight contained one. The longest capture fell from 63.44 to
39.02 ms. B's longest overall interval was 49.47 ms at tick 50,076,
including 42.39 ms in wait and poll. The median of each run's worst
simulation tick fell from 16.69 to 6.94 ms. Median achieved rates were
127.40 and 127.34 ticks/s. Combat debt peaked at three ticks in A and
one in B. In B two of six runs accumulated any debt, cleared within
10.84 ms. All twelve 16× combat windows ended debt-free.

The desktop sample is sensitive to host conditions. The one-minute
load average ranged from 2.98 to 6.60 and thermal zone 0 from 56 to
75 °C at the twelve launches. Short intervals amplify the influence
of a few stalls. The two rounds support a reduction in capture work.
They cannot isolate an FPS gain attributable to the scan-line change
alone.

### Remaining frame-time risks

At 1920×1080 and 16× the medium economy fell from 58.7 to 55.0 FPS.
In 240 intervals per build, 4 → 23 exceeded 25 ms. Median draw time
was similar at 6.62 → 6.74 ms, while draw p95 rose from 8.99 to
17.32 ms and GL submission p95 from 5.00 to 6.60 ms. Simulation
and UI p95 stayed below 0.2 ms. Treat this as a display issue.

For a separate sensitivity check at 16×, repeat only the Full HD
economy with `S2_FRAMES=240`, order B A A B. Across 480 intervals
per build the mean was 57.4 → 57.3 FPS, the 1% low 27.1 → 24.4 FPS
and p99 32.1 → 34.1 ms. Neither build accumulated whole-tick debt.
The weaker tail persisted. This longer run did not reproduce the
full size of the first average FPS difference. Before changing the
renderer again, measure time on CPU versus time descheduled during
draw and GL submission at Full HD.

One of B's 120-frame Roman IV pans ended with one tick due on the
last presentation, tick 36,621. The sample ended before any subsequent
pump. In a separate B run with `S2_FRAMES=360`, the same 16× pan
advanced 800 ticks to 37,163 at 57.5 FPS. Nine episodes of debt
peaked at four ticks, all cleared within 35.55 ms. This longer
replay cannot establish when the truncated run would have cleared.
These extra samples are kept separate from the two 120-frame matrices.

## Verification

- `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
  `cargo test --locked` and `cargo build --release` passed. Debug
  reported 339 passes and 126 ignored.
- Ran `cargo test --release --locked -- --include-ignored --nocapture`
  with the installation, external SoundFont and seven private copies
  from the [first verification](M014_VERIFICATION.md). The harness
  reported 387 library, 49 application, 28 installation and one
  independent routing test, zero failures. Those counts include four
  early returns for absent `S2_SOLDIER_SAVE` and `S2_TRADE_SAVE`.
  The release compilation was interrupted once. The retry completed.
  Opt-in display benchmarks ran separately. GL pixel checks passed at
  533×333, 971×797 and 1920×1080. The installed texture
  check covers clipped and reversed scan lines, a thin blend, a
  zero-area triangle and a large face using wide division.
- Extended the loaded-carrier and simultaneous frontier installation
  checks. Compare full frames and ordered cues across fractions, a
  repeated fraction, a return to zero, overlays, camera movement and
  capture. The existing five encoded conquest checksums matched for
  both choices of troops. Save, resume and subsequent campaign state
  matched. The movement driver retained the MISS200 frame CRC
  `f440e6dc` and tested the additional occupation, expedition and service
  views across synthetic 30, 60 and 120 Hz schedules.
- Ran the remaining [installation and soak commands](../README.md#verify).
  The 100,000-tick economy finished at CRC32 `5bad46f4`, 1,396 receipts,
  p50/p95/max latency 226/480/1,798 ticks, 1,104 route checks and 15,456
  candidates. The 100,000-tick mill grid reached 1,209 peak workers,
  1,459 deliveries and 58 exchanges. Both reported zero 2,400-tick
  stalls at the last sample. Repeated freight cuts, congestion,
  maritime orders, free settlements, Roman II and the synthetic
  5,000/10,000-carrier workloads passed.

### Native smoke and limits

Ran the release on the physical X270 with isolated XDG state, one copied
Roman IV save and its sidecar. Launched with
`--silent --fullscreen --resolution 854x480 --scaling sharp`. Used the
German menu to resume at 36,363. V cycled through 2×, 4×, 8× and
16× back to 1×. P paused and resumed at 36,592. The camera panned.
I inspected the menu and game-window samples before and after the
pan. Workers, cargo, donkeys and buildings were visible. On the
intermediate build an automation pass hit a stale X11 window during
enumeration. Reusing the game window ID with process and title checks
completed the second pass. The smoke overlapped compilation and contributes no
performance samples.

This is an automated native check. Continuous human pacing review,
a matched DOSBox comparison and the missing private fortress and
trade cases remain open. No DOSBox executable was on PATH. The
ordinary client still uses the same 8 Hz simulation and the original
M014 sampling law. Keep the existing M015 handoff. No siege, AI,
inventory transfer or maritime policy changed.

## Repeating the checks

Set `S2_DATA`, `S2_DISPATCH_SAVE` and `S2_SERVICE_SAVE` as described
in [Verify](../README.md#verify). Use private copies of the saved
games. The first three commands run offscreen. The X11 commands take
over the display for each run. Run each build separately, with the
same benchmark driver. For the control, use the initial M014 sources
and add just the new `examples/frame_cost.rs`. All game code remained
identical to that release in the control.

```sh
env -u S2_DISPATCH_SAVE S2_COMPARE_REDRAWS=1 cargo run --release --locked --example frame_cost
env -u S2_DISPATCH_SAVE S2_TRIALS=3 cargo run --release --locked --example frame_cost
S2_TRIALS=3 cargo run --release --locked --example frame_cost
export S2_TIMING=1 S2_PRESENT=gl XMODIFIERS=@im=none
export S2_TRACE_FRAMES=1 S2_FRAMES=120 S2_RATES=1,2,4,8,16
for size in 854x480 800x600 1920x1080
do
    S2_BENCH_SIZE="$size" S2_CASES=medium \
        cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
done
S2_BENCH_SIZE=854x480 S2_CASES=combat,campaign-pan S2_PAN_SAVE="$S2_SERVICE_SAVE" \
    cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
S2_BENCH_SIZE=854x480 S2_CASES=medium S2_RATES=1 \
    cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
S2_BENCH_SIZE=854x480 S2_CASES=combat S2_RATES=16 \
    cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
S2_GL_VERIFY=1 cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
```
