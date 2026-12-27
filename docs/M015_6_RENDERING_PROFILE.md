# M015.6 · Rendering at overview scale

27 December 2026 · [Camera controls](M015_6_CAMERA_ZOOM.md) · [Verification](M015_6_VERIFICATION.md) · [Widelands](M015_6_WIDELANDS_COMPARISON.md)

**The crowded 25% overview reached 57.39 FPS across three paired runs,
up from 38.90 FPS on the preserved renderer.** The longest pair
reproduced the historical 43.14 FPS control closely and reached 59.71 FPS
after the change. Mean draw CPU across the three pairs fell from 23.01
to 12.46 ms. Most of the gain comes from avoiding unnecessary ordered
lookups on unoccupied nodes. A separate cache removes repeated terrain
rasterization on exact zoom returns. The first visit can still hitch.

The [final review](M015_6_VERIFICATION.md#full-hd-review-runs) repeated
the crowded workload under higher CPU pressure. The reviewed build
averaged 35.70 FPS and the preserved optimized build averaged 34.57 FPS
in that session. The figures below describe the earlier paired matrix.

[Physical measurements](M015_6_RENDERING_BENCHMARKS.csv) ·
[Fixed-tick phases](M015_6_RENDERING_PHASES.csv) ·
[Original measurements](M015_6_FRAME_TIMES.csv)

## Physical results

ThinkPad X270, i5-6300U, Intel HD Graphics 520 (SKL GT2), Mesa 25.0.7,
X11, 1920 × 1080 at 60 Hz on AC. The same fullscreen client used Sharp
scaling for all logical sizes, with swap interval 1 accepted. All builds,
tests, gallery conversion and CPU-intensive work finished before this
matrix. The pilot confirmed the hardware path and was excluded. The
CSV keeps **1,134 conditions and 50,328 frames**, including outliers.
There are 180 short conditions per build and resolution, covering six
scenes, all six scales and speeds 1×, 2×, 4×, 8× and 16×. The other
54 rows are paired repeats and scale transitions.

Conditions start at equal ticks. Since the pump retains elapsed time,
two runs with the same frame count can finish at different ticks. The
[fixed-tick comparison](#fixed-tick-diagnosis) isolates draw work.
All paired cells below show initial M015.6 → optimized M015.6. Pooled
FPS divides total frames by total interval time. Percentiles use the
underlying frame intervals, including missed refreshes.

### Crowded Full HD overview

1,049 workers, 25%, 8×. The first two pairs reverse order. The third
increases the sample to 1,200 frames per build. All six finish with zero
debt.

| Frames per build | FPS | p95 ms | p99 ms | Mean render CPU ms | Over 25 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 300, control first | 32.98 → 54.34 | 49.04 → 26.50 | 60.83 → 43.72 | 26.26 → 14.37 | 215 → 26 |
| 300, optimized first | 32.32 → 52.24 | 46.92 → 25.82 | 58.19 → 69.26 | 26.62 → 14.37 | 236 → 21 |
| 1,200, control first | 43.02 → 59.71 | 27.96 → 20.22 | 34.72 → 31.22 | 21.30 → 11.51 | 221 → 21 |
| **1,800 pooled** | **38.90 → 57.39** | **39.62 → 23.58** | **53.95 → 34.83** | **23.01 → 12.46** | **672 → 68** |

The pooled 1% low rose from 16.60 to 18.24 FPS. The 0.1% low fell from
12.53 to 10.17 FPS, driven by one interruption. The median fell from
23.75 to 16.68 ms. Mean simulation CPU was 0.67 → 0.77 ms per frame
and combined GPU time 1.36 → 1.58 ms. Mean GPU upload queries in the
long pair returned only 43 and 41 ns per frame. These very small results
are **not** a measurement of CPU copying or physical transfer bandwidth.
Driver staging, command submission and swap contribute to host timing.
The big change is in CPU drawing with the same texture dimensions.

Desktop load varied. The Linux CPU pressure ten-second average at
42 batch starts ranged from 7.07 to 29.97%, averaging 21.99% for the
control and 20.58% after. The last long pair started at 10.93% and
7.07%. Both builds ran faster in that pair. The early reverse-order
pair, thread times and fixed-tick passes also show a substantial gain.
No single sample establishes an unconditional 60 FPS guarantee.

### Ordinary Full HD play

Management runs have 2,400 frames per build and scrolling 720, both
pooled across two orders. The steady economy has 360 per build and
siege and maritime runs 240. All use 1× except the two Roman IV tests
at 8×. The [fixture list](M015_6_VERIFICATION.md#physical-protocol)
specifies the positions and starting ticks.

| Scene | Zoom | FPS | Draw CPU ms | p99 ms | Frames over 25 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Windows | 100% | 59.78 → 59.66 | 6.99 → 6.71 | 33.33 → 33.13 | 93 → 80 |
| Windows | 75% | 59.60 → 59.92 | 7.09 → 5.75 | 34.68 → 28.24 | 110 → 47 |
| Scrolling | 50% | 59.54 → 59.59 | 11.15 → 9.59 | 34.07 → 39.16 | 17 → 24 |
| Scrolling | 25% | 46.98 → 58.63 | 19.36 → 13.84 | 33.89 → 25.64 | 83 → 8 |
| Economy | 50% | 59.13 → 59.82 | 6.52 → 6.16 | 39.62 → 35.93 | 10 → 13 |
| Economy | 25% | 59.07 → 59.78 | 8.68 → 7.10 | 48.28 → 33.82 | 15 → 11 |
| Siege | 50% | 59.09 → 59.08 | 7.54 → 7.10 | 40.47 → 43.08 | 19 → 8 |
| Siege | 25% | 56.48 → 59.11 | 14.09 → 9.35 | 33.54 → 33.51 | 13 → 8 |
| Maritime | 50% | 59.62 → 59.67 | 10.37 → 10.86 | 39.89 → 29.87 | 4 → 6 |
| Maritime | 25% | 58.99 → 59.02 | 11.30 → 8.85 | 46.20 → 40.57 | 14 → 14 |

The [earlier measurements](M015_6_VERIFICATION.md#movement-and-worker-load)
recorded 59.77 and 55.61 FPS during 50% and 25% scrolling and 60.00
for both management views. Original-scale throughput remains close
to refresh, with inconsistent tail behavior. At 50% the scrolling p99
regressed despite lower average CPU. This deserves a longer trace of
frame pacing before further changes to sampling or animation.

### Matrix by resolution and scale

Each resolution below pools 4,320 intervals per build from windows,
pan, frontier, siege, maritime and large. Each individual scale below
pools 720 intervals at Full HD. The 24-frame cells are useful for
coverage and detecting outliers. Use the longer pairs for conclusions.

| Logical size and scale | FPS | p95 ms | p99 ms | Mean draw CPU ms |
| --- | ---: | ---: | ---: | ---: |
| 854 × 480 all | 59.56 → 59.64 | 21.30 → 21.06 | 33.60 → 32.22 | 3.99 → 3.55 |
| 800 × 600 all | 59.46 → 59.79 | 21.80 → 20.58 | 34.23 → 32.56 | 4.59 → 4.28 |
| 1920 × 1080 all | 57.61 → 59.19 | 26.11 → 22.68 | 40.34 → 33.85 | 8.46 → 7.43 |
| 25% | 51.29 → 58.90 | 33.75 → 22.85 | 45.71 → 33.47 | 12.92 → 9.60 |
| 50% | 57.91 → 59.36 | 24.37 → 21.01 | 54.10 → 30.82 | 8.33 → 7.23 |
| 75% | 59.61 → 59.86 | 21.77 → 19.67 | 35.95 → 30.62 | 7.61 → 6.59 |
| 100% | 59.25 → 59.28 | 21.01 → 23.80 | 34.42 → 36.24 | 7.41 → 6.83 |
| 150% | 59.39 → 58.54 | 20.91 → 25.52 | 35.35 → 41.05 | 7.18 → 7.22 |
| 200% | 59.24 → 59.22 | 20.98 → 23.36 | 35.23 → 32.65 | 7.29 → 7.12 |

### Rapid changes

Each fresh process warms its starting scale for 12 frames. Sweep changes
scale every frame through 100 → 75 → 50 → 25 → 50 → 75 → 100. Jump
alternates 25 → 200 → 25. The first outbound and return changes are
part of overall FPS. Warm statistics omit the first complete cycle.
Latency covers the requested camera change through its completed swap,
including driver waits. It excludes host input delivery, configuration
writes and scanout.

| Size | Sequence | FPS | First outbound ms | Warm median ms | Warm p95 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| 854 × 480 | Sweep | 58.36 → 59.48 | 16.33 → 17.21 | 16.37 → 16.21 | 29.66 → 17.23 |
| 854 × 480 | Jump | 59.43 → 58.91 | 27.56 → 22.41 | 16.19 → 16.48 | 19.31 → 20.26 |
| 800 × 600 | Sweep | 60.02 → 59.43 | 22.16 → 18.61 | 16.51 → 16.58 | 19.89 → 17.71 |
| 800 × 600 | Jump | 59.44 → 60.01 | 21.65 → 65.02 | 15.35 → 16.45 | 22.20 → 16.97 |
| Full HD | Sweep | 23.44 → 56.70 | 79.69 → 64.33 | 41.27 → 16.25 | 55.71 → 22.07 |
| Full HD | Jump | 19.47 → 57.71 | 64.67 → 74.67 | 49.61 → 16.35 | 60.25 → 23.24 |

At Full HD, the optimized first sweep took 64.33, 41.04 and 50.81 ms
going out, then 5.09, 7.88 and 8.12 ms coming back. Warm changes over
25 ms fell from 114 to three in the sweep and 118 to two in the jump.
The worst warm sweep was still 54.16 ms. The first 200% visit became
slower in both the Full HD and 800 × 600 samples. One cold visit per
case does not establish a general regression, but the history only
helps when revisiting a retained position. A separate next step is
to profile span construction on first use and cold face sampling.
Physical process high water across all runs was 223,676 → 223,856 KiB.
These peaks include the driver and other cases, so use reserved cache
bytes below to assess the actual memory trade-off.

### Debt, interruptions and the earlier stall

Across 25,164 frames per build, 51 control and 63 optimized pumps had
whole ticks due. All long runs ended clear. Three 24-frame rows ended
with one tick due at 16×. They were optimized siege and maritime at
854 × 480 and 50%, and control maritime at 800 × 600 and 150%. All
six paired 300-frame repeats ended clear. Retain the short rows.
The pump kept elapsed time throughout.

The slowest optimized interval occurred in the second crowded run,
frame 276. Of 112.48 ms, draw wall time was 108.18 ms, draw thread
CPU was 20.77 ms and submission was 1.73 ms. Pending steps peaked at
eight and returned to zero by frame 281. The difference between wall
and CPU time is consistent with the thread being off CPU. The traces
do not identify a scheduler event or other cause. Retain this interval
in the lows and treat it separately from rendering work.

The [earlier 2,598 ms submission](M015_6_VERIFICATION.md#presentation-stall)
did not recur. At 800 × 600, fresh Roman I, 25%, 8×, the 1,200-frame
runs delivered 60.00 → 59.95 FPS, p99 23.92 → 23.61 ms and maxima
39.85 → 55.23 ms. Both had zero debt on every pump. Across the complete
new dataset the longest submission wall times were 35.47 → 33.12 ms.
The original cause remains unresolved.

## Fixed-tick diagnosis

Before editing the renderer, an instrumented eight-draw sample of the
unchanged 1,049-worker state at 25% averaged **31.74 ms of draw CPU**.
Visible road inputs took 9.60 ms wall and the object loop 19.53 ms.
Grouping took 0.65 ms. A return to 25% spent 55.83 ms just drawing faces.
These exploratory times motivated two changes. They are separate from
the following order-balanced repeats after compilation.

The [384-row profile](M015_6_RENDERING_PHASES.csv) contains two passes
per build, in control / optimized / optimized / control order. Below,
each cell averages 16 fixed-tick draws in milliseconds, before → after.
All use the same anchored 24 × 24 mill grid. The last three columns use
wall time. A forced redraw compares road inputs even on a terrain hit.

| Zoom | Draw CPU | Road inputs | Actor grouping | Object layer |
| ---: | ---: | ---: | ---: | ---: |
| 25% | 23.89 → 11.00 | 8.29 → 4.27 | 0.52 → 0.37 | 13.91 → 4.90 |
| 50% | 7.79 → 5.44 | 2.05 → 1.30 | 0.38 → 0.46 | 3.80 → 2.24 |
| 75% | 5.28 → 4.70 | 1.27 → 0.97 | 0.35 → 0.40 | 2.13 → 1.71 |
| 100% | 3.90 → 4.23 | 0.61 → 0.69 | 0.36 → 0.45 | 1.45 → 1.58 |
| 150% | 3.60 → 3.21 | 0.35 → 0.35 | 0.40 → 0.33 | 1.18 → 1.09 |
| 200% | 2.68 → 3.27 | 0.23 → 0.27 | 0.32 → 0.39 | 0.74 → 0.96 |

The strongest speedup is in the wide views. In the 25% control, worker
and site helpers together took 2.09 ms inside the 13.91 ms object pass.
The filter changes which ordered lookups execute without changing the
blit count. At 100% and 200% the small stationary samples got slower.
The bounded filter can fall back to ordinary queries in a close view.
These numbers include timing overhead and variation between passes.
Use the paced measurements to judge the size of any player-facing cost.

On the same grid at 25%, a paused frame used 1.15 → 0.69 ms of CPU,
panning used 39.12 → 22.13 ms and returning from 50% used 54.90 →
20.83 ms. A return removed 22.32 ms of face drawing, while projection,
roads and actors still ran. Even the optimized dense pan can exceed a
refresh. This is a more demanding scene than the ordinary economy pan.

### Visible population

Counts below are at 25%. A worker inside a building may submit no
visible pixels. Across all five samples, 100 distinct sites produced
136 site copies, plus headquarters drawn separately. The grid occupies
21,684 visible tile bounds. Source population and camera start differ
from a full simulation at the four synthetic sizes. The 1,049-worker
row is the actual running economy held at its benchmark tick.

| Worker records | Unique visible | Worker copies | World blits | Repeat CPU ms | Paused CPU ms after |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 901 | 1,152 | 5,841 | 25.51 → 10.93 | 0.97 |
| 1,049 | 949 | 1,208 | 6,009 | 23.89 → 11.00 | 0.69 |
| 2,500 | 2,251 | 2,877 | 11,016 | 30.81 → 14.08 | 1.48 |
| 5,000 | 4,505 | 6,196 | 20,973 | 44.52 → 23.45 | 1.03 |
| 10,000 | 9,025 | 12,919 | 41,136 | 49.02 → 40.39 | 0.79 |

At 10,000 records the 50% view draws 1,813 workers and uses 13.73 ms
of CPU after optimization. At 100%, 291 draw and CPU time is 9.82 ms.
The renderer still groups the whole worker list. Under dense load,
measuring reusable actor buckets with stable order and fewer allocations
is a better next experiment than additional lookups on every visible
tile. A 60 Hz live 10,000-worker economy has not been demonstrated.

### Allocations and cache behavior

The largest view reservation observed in these fixed runs rose from
2,757,656 to 9,043,992 bytes. Peak process memory went from 119,464
to 124,764 KiB. These peaks include prior scenes. The inactive images
account for up to 6,220,800 bytes of the difference in view capacity.
The filter can reserve another 65,536 bytes.

There were 2,343,726 requests for scaled spans and 2,228 variant builds
in each version, a 99.90% hit rate. The identity pass at 100% bypasses
those lookups. Of 60 measured scale switches, the new terrain cache
restored 44. The initial renderer rebuilt on every switch. These totals
exclude the unmeasured excursion used to prepare a return. A separate
jemalloc statistics run of the full profile counted 6,736,120 and
6,739,762 allocation requests respectively. That includes simulation
setup and the extra ID sets in the optimized diagnostic.

To isolate changes of scale, a separate local release harness wrapped
the Rust system allocator, counted draw-path requests
(including reallocation sizes), and timed allocation and release calls.
It used the same private Roman IV save at tick 112,386, a Full HD
`draw_settlement` centered on HQ, palette 3 and anchor (1276, 714).
Repeat [100, 75, 50, 25, 50, 75, 100, 150, 200, 150, 100] three times.
The counters reset immediately before each draw. These are requested
bytes, not live memory. Clocks add overhead and the separate system
allocator probe is excluded from all FPS numbers.

| First pass | Calls before → after | Requested bytes before → after | Allocator ms before → after |
| --- | ---: | ---: | ---: |
| 100% | 726 → 727 | 702,128 → 710,320 | 0.23 → 0.15 |
| 75% | 16,451 → 16,453 | 2,402,028 → 4,476,012 | 2.42 → 2.36 |
| 50% | 10,385 → 10,387 | 1,955,468 → 4,045,452 | 1.75 → 2.30 |
| 25% | 6,890 → 6,892 | 4,589,252 → 6,728,388 | 1.62 → 1.80 |
| Back to 50% | 674 → 673 | 58,504 → 58,376 | 0.32 → 0.09 |
| Back to 75% | 674 → 673 | 58,504 → 58,376 | 0.21 → 0.10 |
| Back to 100% | 674 → 673 | 58,504 → 58,376 | 0.15 → 0.12 |
| 150% | 40,236 → 40,236 | 3,418,429 → 3,418,429 | 4.36 → 4.25 |
| 200% | 42,217 → 42,217 | 2,231,260 → 2,231,260 | 6.84 → 5.48 |

Warm control returns already allocated little. The substantial return
cost came from redoing terrain work. The initial visits to enlarged
art still allocate many short runs. A packed pixel arena for immutable
runs could help first use, subject to exact output checks. Do not
precompute every zoom at startup.

## Pixel review

The native contact sheet in the local review directory shows the Roman
IV settlement, Roman V siege and Roman IV ship in columns at 25%, 50%
and 75%. The gallery provides full-resolution pairs for ten scenes and
a separate pan series. These images require the installed artwork and
remain outside version control.

* At 75% the flagpoles, changing road surfaces, tree crowns, windows,
  roofs, hulls, rigging and their shadows remain distinct. At 50%
  the principal routes and ownership colors still stand out. At 25%
  colors and building footprints are useful for orientation. Thin
  roof details, military figures, cargo and individual worker poses
  can occupy only a handful of pixels. Neighboring figures merge.
  Construction marks remain visible but can crowd dense streets.
* Across 1,279 nonempty installed shapes, fixed point sampling missed
  16 shapes at 25%, two at 50% and none at 75%. The cached coverage
  method kept all shapes at every level. Its trade-off is thicker
  small details. A generic blur or palette-index average would mix
  unrelated colors, holes and owner indices.
* Holding the tick and palette fixed, eight successive one-pixel eastward
  moves at each reduced scale produced **zero** changes in the translated
  1279 × 720 overlap. The 27 full frames matched cold rendering and the
  control byte for byte. This checks map-locked sampling of terrain,
  roads, sprites and shadows. It does not measure perceived shimmer in
  moving water or moving figures. Palette cycling and changing poses
  remain live. A manual motion review is still useful.

## What goes through the renderer

The world on screen at 25% spans the equivalent of 7680 × 4320 map
pixels at Full HD. It never allocates that image. The 75%, 50% and
25% extents increase the candidate count, including repeated positions
on small maps. [Projection](../src/render/camera.rs) and the [triangle
raster](../src/render/raster.rs) map each destination pixel directly
back to the map. Scaled [sprite spans](../src/render/sprites.rs)
retain coverage, original indices and owner ramps. Transparent gaps
preserve the underlying surface. A shadow transforms the current
destination through the installed table. Rotation of the water colors
happens at final palette lookup.

| Logical pixels | Four active index planes plus RGB | Max extra terrain | Index upload per frame |
| --- | ---: | ---: | ---: |
| 854 × 480 | 3,279,360 B | 1,229,760 B | 409,920 B |
| 800 × 600 | 3,840,000 B | 1,440,000 B | 480,000 B |
| 1920 × 1080 | 16,588,800 B | 6,220,800 B | 2,073,600 B |

The [GL presenter](../host/gl/src/lib.rs) uses one texture, one triangle,
zero texture switches and 1,024 bytes of palette uniforms per indexed
frame. These counts come from the single submission path. After warmup
the source size and format stay fixed, so zoom uses subimage updates.
Two adjacent elapsed-time queries bracket uniform and index upload, then
viewport setup and drawing. Results are collected after the sample.
A submission can block on EGL. GPU duration, thread CPU and wall time
overlap. A short GL query cannot rule out a host-side driver stall.

## Why these changes

* Repeated world passes spent time resolving absent road, border,
  building, scenery and worker entries. Grouping by node already preserves
  dispatch order. There is no separate per-frame object sort. Its
  ordering cost is part of ordered insertion and traversal. The
  [candidate filter](../src/render/occupancy.rs) cheaply rules out
  some of those queries. Rebuild it on scene changes. Interpolated
  frames reuse the same memberships. Direct road previews, empty-object
  overrides, former headquarters, foreign claims, cleared stones, flags,
  rivals and seam copies still pass through the existing draw rules.
* The [terrain history](../src/render/terrain_cache.rs) retains just the
  indexed ground texture before roads. Exact camera returns skip triangle
  rasterization. All changes of scale still project visible vertices,
  check road inputs and draw actors. Grading or growing sight clears the
  history before lookup. New sessions construct a fresh renderer. No
  changes to actor state, lighting arithmetic, draw order or animation
  cadence are required. Allocation is lazy and a fourth inactive view
  evicts the least recently used one.
* The wheel already combines X11 edges and limits a burst to one change
  per poll. The scripted sweeps use one camera operation per measured
  frame. Any spikes in them occur without queued wheel events or config
  writes. One-time span creation, projection, face rasterization, actor
  collection and swapping are separate costs. A different center, a new
  scale or an eviction can still be expensive. Smoothing would add frames
  between input and the requested scale.
* The [Widelands comparison](M015_6_WIDELANDS_COMPARISON.md) explains
  the appeal of indexing visible fields. A second GPU world renderer,
  texture atlases for individually submitted actors and a downsampling
  stage would complicate exact order, transparent runs, palette cycling
  and CPU fallback. Neither GPU instancing nor an enlarged RGB world
  addresses the measured failed lookups. A 7680 × 4320 R8 upload alone
  would cost 16 times the current transfer. We did not measure hardware
  cache misses or DRAM bandwidth. There is no evidence here of saturation
  on either bus.

## Reading the evidence

[Phase CSV](M015_6_RENDERING_PHASES.csv) uses the ignored
[renderer probe](../src/display/render_profile.rs) at 1920 × 1080.
Each pair runs the same fixture in both builds. A row is the first
sample at a scale (`cold`), eight forced draws of that tick (`repeat`),
eight seven-pixel moves (`pan`), eight unchanged submissions (`paused`)
or a return from one neighboring scale (`return`). The force invalidates
the live scene key only. It retains valid terrain. A paused sample still
copies the desktop, draws the interface and rotates the palette. First
samples later in the loop may inherit shapes or a neighboring view.
Use the separate fresh processes below to study first visits.

* Mill grid and synthetic populations use tick 40,000 poses. Only the
  grid advances 1,049 real workers. The other populations are static
  render inputs made by cycling those workers and wrapping each extra
  group at a displacement of seven columns and four rows. They keep the
  source mix of jobs and cargo. No synthetic population is simulated,
  routed, serialized or claimed as a playable economy. The frontier
  uses the controlled Roman V scene at tick 66.
* `draw_cpu_ms` is the renderer thread's time per draw. Phase milliseconds
  are inclusive wall time per draw. Projection includes the bounds
  calculation and sight tests. Terrain includes projection on a rebuild,
  damage and face drawing. On a hit projection stands alone. Sight in
  a world without fog includes the empty guard and timer overhead.
  Object time includes figure, site, HQ and flag helpers. The blit and
  shadow timers cross layers, including UI. Classification uses the
  first span's pixel storage. Composition measures the desktop copy.
  Never add the columns. Per-vertex and per-sprite instrumentation
  raises these timings relative to physical runs.
* Visible tiles intersect the viewport and have an explored vertex.
  Sprite counts describe nonempty world blits on the last frame before
  occlusion. Home worker and non-HQ site copies count draws with a
  surviving blit. A single worker can appear more than once. Only the
  optimized first-frame probe additionally deduplicates by ID. An empty
  cell means no measurement. The paused path has no object pass.
* Lookup and miss counts cover the full sample. Scale hits equal lookups
  less new variants. Raster hits refer to scale switches only. The
  original has no history, so every switch is a miss by construction.
  The view cache includes reserved projection, visible lists, tile and
  occupied-index capacity, candidate bytes and retained terrain pixels.
  The cumulative span counter includes span records and pixel capacity
  across shapes touched on this thread. It omits allocator overhead
  and can outlive a scene. Process high water includes fixture setup
  and all earlier samples in the process.

The [physical CSV](M015_6_RENDERING_BENCHMARKS.csv) extends the
[frame definitions](M015_6_VERIFICATION.md#reading-the-csv). Rates
and zoom columns give playback multiplier and initial percentage.
Intervals include event polling and synchronized presentation.
The 1% and 0.1% lows use the reciprocal of the mean slowest intervals,
rounding the count up. In 24 frames each low and p99 describe one
frame. Thresholds use strict greater-than comparisons. Render CPU
includes desktop drawing. Simulation CPU only covers replay steps.
The GPU columns separate the two commands above. Submission CPU
and wall include swap. RSS is sampled after a condition. High water
covers the process to that point. Byte counts exclude driver storage.
Peak and final debt are whole ticks still due after the pump. The
screen and power checks cover the batch boundaries, not every frame.

### Repeating the measurements

The initial uncommitted state was preserved as a binary diff, untracked
source archive, executable and test binary against
`04a208243b11f4bd198740c044588b67ed882070`. The control used for
the paired runs adds measurement code only. Its SHA-256 is
`d5eab1e897be0909543b29f765311923f4d8d1dcadfe1b815f09079c39849139`.
The optimized library test executable has SHA-256
`11f05ae9855a06cb5c181c6535e416613ad147f84efb2842156c4d4244ca6844`. Both run the same scripted
inputs, frame clock and GL timer ranges. Tests run from separate
release library executables. Use the private inputs and installation
variables in [verification](M015_6_VERIFICATION.md#physical-protocol).
Complete all builds and tests before the physical run.

```sh
S2_RENDER_PROFILE=1 "$bench" rendering_profile --ignored --nocapture
export S2_PRESENT=gl S2_TIMING=1 S2_TRACE_CPU=1 S2_GPU_TIME=1 S2_TRACE_FRAMES=1
export S2_RATES=1,2,4,8,16 S2_ZOOMS=100,75,50,25,150,200
export S2_CASES=windows,pan,maritime,siege,frontier,large S2_FRAMES=24
for size in 854x480 800x600 1920x1080
do
  for exe in "$control" "$bench"
  do
    S2_BENCH_SIZE="$size" "$exe" frame_matrix --ignored --nocapture
  done
done
export S2_BENCH_SIZE=1920x1080
S2_FRAMES=300 S2_RATES=8 S2_CASES=large S2_ZOOMS=25 "$bench" frame_matrix --ignored --nocapture
S2_FRAMES=120 S2_RATES=1 S2_CASES=sweep S2_ZOOMS=100 "$bench" frame_matrix --ignored --nocapture
S2_FRAMES=120 S2_RATES=1 S2_CASES=jump S2_ZOOMS=25 "$bench" frame_matrix --ignored --nocapture
```

Each condition restores its start checkpoint and warms the initial
view for twelve frames. Separate processes run the sweep and jump.
Use the same order within each pair. The recorded matrix reverses
build order at 800 × 600. Longer runs use the frame counts, scene
selectors and rates in the CSV. For each pass run both builds.
`MEASURE` gives the main row. `TRACE` supplies additional interval
thresholds. `CPU` includes submit CPU. `STAGES` gives summed upload
and combined GPU nanoseconds followed by peak KiB, first transition
and sum after the first cycle. `SWITCH` retains ordered transition
durations. Exclude one full cycle for warm columns.
