# M015.6 · Camera verification

27 December 2026 · Native Linux x86-64 · M015.5 control `04a2082` · Rust 1.100.1

See [camera and controls](M015_6_CAMERA_ZOOM.md), [Gold evidence](ARCHAEOLOGY.md#m0156--world-view-and-input)
and the [measurements](M015_6_FRAME_TIMES.csv).

## Final review

* Road join and split arrows now follow the short edge across the map
  seam. The regression places horizontal and diagonal neighbours on
  opposite sides of the Full HD 25% view.
* Construction follows [Gold's source row cut](ARCHAEOLOGY.md#m0156--world-view-and-input)
  before shrinking a building, shadow or hull. A synthetic sprite checks
  zero revealed rows and a partially visible footprint at all six scales.
* The Roman V regression branches at the same tick and reveals equally
  many fields in different locations. Returning to the inactive 50%
  view via `draw_play` must match a fresh renderer. Live play still
  reuses terrain while exploration grows within one campaign.
* The `jump` benchmark now starts at 25% if `S2_ZOOMS` is absent.
  The published runs already selected 25% explicitly. Regenerating the
  1,134 physical rows and 384 phase rows from the preserved traces
  reproduced both CSV files byte for byte. Those measurements belong
  to the optimized build below, before the final review.

Formatting, strict Clippy and the locked debug and release suites passed.
Each default run passed 438 tests. The additional debug host and installation
runs passed 21 and 28. The German release run including ignored tests passed
505 library, 55 host, 28 installation and one routing check. Optional
historical saves that were unavailable still take their early return.
The selected English runs passed 30 checks. All 106 static images matched,
including the 46 original-scale controls. All 27 pan frames matched the
previous release and a fresh render. The 24 one-pixel steps had zero
differences in the overlapping area.

The 100,000-tick twin replay repeated CRC32 `ebfa3606`. The three private
continuations, extended economy, maritime, congestion, freight, movement,
free settlement, Roman II and Roman IV runs passed again. The mill grid
built 100 sites, staffed 1,104 roads and recorded zero 2,400-tick stalls.
The ordinary menu runs reached Roman I in German over MIT-SHM and in
English over OpenGL with llvmpipe. Both exercised the six scales,
scrolling, dragging, window input and minimap, ending at 75% in isolated
settings. GL readback passed at all three sizes. The original 43 files
covering configuration, saves, progress and metadata kept their names
and SHA-256 digests.

The reviewed `cargo build --release --locked` executable at
`target/release/settlers2-rs` is 7,956,520 bytes with SHA-256
`3cb07f02c819d7323295d862934cda2ddba762baf0141e4bec0ced0bad007d2d`.

### Full HD review runs

The first hardware repeat fell below the earlier 57.39 FPS average.
I repeated the same X270 workload using the preserved optimized build
and the reviewed build. Each started with 1,049 workers at tick 40,000,
25% zoom and 8× speed. The four 300-frame runs in order were reviewed
(36.76 FPS), preserved (35.10 and 34.06 FPS), then reviewed (34.71 FPS).
The table pools all frame intervals per build. These checks are separate
from the [original pairs](M015_6_RENDERING_PROFILE.md#crowded-full-hd-overview).

| Library test build | FPS | p95 ms | p99 ms | Worst ms | Mean draw CPU ms |
|---|---:|---:|---:|---:|---:|
| Preserved optimized | 34.57 | 44.74 | 53.56 | 63.84 | 21.26 |
| Reviewed | 35.70 | 42.81 | 49.10 | 70.00 | 21.31 |

The 60-second CPU pressure average in `/proc/pressure/cpu` was 34–35%
around the repeats, compared with 13–25% at the earlier optimized starts.
Both builds ran slower. The small difference in draw CPU does not establish
a regression or isolate the cause. The reviewed 120-frame sweep averaged
53.45 FPS and the 25% ↔ 200% jump averaged 47.90 FPS at 1×. Both used
the default starting scales with `S2_ZOOMS` unset. All six runs had zero
whole ticks of debt after every pump. The reviewed release library test
executable has SHA-256
`bc13732fb34219870516833d41f9fb99cd908fd673388b32b7e866219e2f064d`.

## Follow-up verification

The [rendering investigation](M015_6_RENDERING_PROFILE.md) and its
[physical runs](M015_6_RENDERING_BENCHMARKS.csv) compare the initial
uncommitted build with the optimized renderer. The original measurements
below remain the historical control. The change leaves the commands,
translation data, nation selection, save format and simulation untouched.

* Workspace formatting, strict Clippy and locked debug and release
  tests passed. Each default suite passed 436 checks with 151 ignored.
  Additional debug host and installation checks passed 21 and 28.
  The German release run with ignored tests included passed 503 library,
  55 host, 28 installation and one routing test. As before, opt-in tests
  for missing historical saves can return early. The selected English
  installation, host and library checks passed 9, 7 and 14.
* Isolated copies at ticks 69,972, 83,561 and 112,386 produced the same
  three continuation checksums. The 100,000-tick economy compared every
  event with a headless twin, checked serialized bytes every 5,000 ticks,
  recreated the renderer on reload at 50,000, compared a zoom round trip
  to the uninterrupted twin and ended at CRC32 `ebfa3606`.
* All **106/106** PPM streams matched the initial build, including the
  **46/46** M015.5 controls. Another 27 static Roman IV pan frames matched
  both the initial build and cold rendering. These local comparisons
  contain installed art and remain outside the repository. The native
  review gallery has paired views for ten scenes and a one-pixel slider.
* The new `zoom_return` checks exercise founding a woodcutter, demolition,
  raised and restored terrain, and a Roman V reveal while another scale
  is active. Each return must match a cold render. A separate unit test
  checks collisions, exhaustion and reset of the occupancy filter.
  Repeated zoom cycles still plateau. Indexed and RGB GL readback passed
  under Xvfb at 533 × 333, 971 × 797 and 1920 × 1080.
* A fresh release run repeated the extended checks listed below. The
  100,000-tick mill grid built all 100 sites, peaked at 1,211 workers,
  staffed all 1,104 roads and recorded zero 2,400-tick stalls. The two
  freight cut and linked mill tests, ten maritime checks, two congestion
  and cancellation checks, free settlement, Roman II and Roman IV input
  continuations passed.
* Nine frame-cost trials, the extended economy run and both movement
  profiles completed. Both native menu smoke tests described below
  were repeated with the optimized binary. German MIT-SHM and English
  llvmpipe reached Roman I, exercised wheel, keys, scrolling, dragging,
  window capture and minimap display, and persisted 75% in isolated
  configurations. The physical benchmark used the HD 520 separately.
* The optimized native executable at `target/release/settlers2-rs` is
  7,939,440 bytes. SHA-256
  `f16b9664ea7882933733195f4ccd47f108b2403f7e062a9a09012633b0e2e19a`.

## Acceptance

The remaining sections describe the initial M015.6 build before the
rendering follow-up. See the [paired profile](M015_6_RENDERING_PROFILE.md)
for current results.

**Steady management reached the 75% target.** At normal speed the
scripted economy, management windows and Roman IV siege averaged
60.03, 60.00 and 60.07 FPS when pooled by resolution in the order
below. Full HD at 50% also stayed close to 60 FPS in the longer pan.
For routine work at Full HD, use 75% or 50%. The 25% view is useful
for surveying an economy, with visible hitches during rapid changes
and lower throughput on crowded maps. All measured samples ended with
zero whole ticks of debt. The application retains the full 8 Hz clock.

The base matrix has **810 conditions** across nine scenes, three
resolutions, six camera levels and five speeds, plus 45 M015.5 controls.
The [CSV](M015_6_FRAME_TIMES.csv) keeps those rows and 138 separate
follow-ups, for **993 rows and 74,856 frames**. Nineteen frames had
whole ticks left after a pump. No slow frames were discarded.
One [presentation stall](#presentation-stall)
in the early-game scene did not recur in three repeats.

### Stationary camera

These are pooled client intervals for `medium`, `windows` and `siege`
at **all five speeds**, 1,620 frames per resolution and zoom. Values
are average FPS / p95 milliseconds. The separate M015.5 control has
1,800 frames per size. The underlying frame traces supply the pooled percentiles.

| World | 854 × 480 | 800 × 600 | 1920 × 1080 |
| --- | ---: | ---: | ---: |
| M015.5 100% | 60.01 / 18.28 | 59.95 / 18.42 | 59.93 / 19.86 |
| 25% | 60.00 / 18.63 | 60.01 / 20.82 | 59.24 / 21.66 |
| 50% | 60.01 / 17.76 | 60.01 / 18.36 | 59.90 / 19.24 |
| 75% | 60.00 / 18.34 | 60.01 / 18.22 | 59.97 / 20.17 |
| 100% | 60.00 / 18.31 | 60.01 / 18.30 | 59.99 / 19.19 |
| 150% | 60.00 / 18.45 | 59.94 / 18.08 | 59.79 / 19.35 |
| 200% | 59.99 / 18.24 | 59.92 / 18.37 | 59.90 / 19.84 |

At Full HD, p99 rose from 24.97 ms at 100% to 42.05 ms at 25%.
The slowest 1% averaged 35.90 and 19.03 FPS respectively. Frames over
25 ms rose from 16 to 54. Mean render CPU rose from 6.45 to 9.21 ms,
while GPU work stayed near 1.5 ms. The average hides this uneven pacing.
At 854 × 480 the 100% count over 25 ms was 11 against three in the
original control. A single short pair is sensitive to desktop load.

| Full HD windows, 1×, 1,200 frames each | FPS | 1% low | 0.1% low | p95 ms | Worst ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| M015.5 100% | 59.86 | 29.76 | 21.17 | 18.93 | 59.47 |
| M015.6 100% | 60.00 | 39.15 | 28.51 | 18.22 | 36.04 |
| M015.6 75% | 60.00 | 32.40 | 29.17 | 19.32 | 34.40 |

### Paired original-scale check

The initial 100% render CPU averages were 0.39 to 0.63 ms above the old
control. To check for a repeatable regression, run the three stationary
scenes again at 1× and 16×, 120 frames each, in new / old / old / new
order per resolution. Each build contributes 1,440 frames per size.
Cells give M015.5 followed by M015.6.

| Resolution | FPS | p95 ms | p99 ms | Mean render CPU ms | Over 25 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| 854 × 480 | 60.01 → 60.01 | 18.18 → 18.25 | 20.20 → 21.67 | 3.82 → 3.59 | 2 → 7 |
| 800 × 600 | 60.00 → 59.97 | 17.99 → 17.86 | 20.49 → 21.37 | 4.27 → 4.43 | 6 → 7 |
| 1920 × 1080 | 59.94 → 59.93 | 18.82 → 19.28 | 24.72 → 27.10 | 5.96 → 5.75 | 13 → 17 |

Average throughput held within 0.03 FPS. The CPU increase was inconsistent.
The paired tests had slightly longer p99 intervals and more frames over
25 ms at all three sizes. A small tail cost remains possible. Synchronized
presentation limits what a 60 FPS average says about spare capacity.

### Movement and worker load

Full HD repeats used 240 frames per row. CPU and GPU columns are mean
milliseconds per frame. The first 36-frame pan at 50% gave 43.04 FPS.
The longer repeat below improved. The mill grid at 8× was slow both
times, initially 39.17 FPS.

| Scene | Scale | Rate | FPS | p95 ms | Sim CPU | Render CPU | GPU |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Pan | 75% | 1× | 59.87 | 18.51 | 0.007 | 9.18 | 1.77 |
| Pan | 50% | 1× | 59.77 | 17.27 | 0.005 | 9.54 | 1.71 |
| Pan | 25% | 1× | 55.61 | 21.71 | 0.003 | 16.64 | 1.26 |
| 1,049 workers | 25% | 1× | 59.00 | 27.07 | 0.12 | 10.47 | 1.65 |
| 1,049 workers | 25% | 8× | 43.14 | 26.26 | 0.57 | 21.16 | 1.32 |
| 1,049 workers | 25% | 16× | 42.06 | 27.34 | 1.09 | 21.44 | 1.38 |

The last row has 21,684 visible tile bounds and 6,110 sprite blits.
Drawing alone exceeds a 60 Hz frame. Profile visible road and territory
queries, actor grouping and overdraw before moving more work to GL.
The simulation and GPU times give little reason to alter tick frequency
or remove actors. At 854 × 480 the same grid at 25% reached 60.02 FPS
at 4× and 58.78 FPS at 16× in the repeats.

### Zoom response

Thirty changes per cell, normal speed, 180 frames. Values are median /
p95 milliseconds from applying the change to finishing its submission.

| Alternating scales | 854 × 480 | 800 × 600 | 1920 × 1080 |
| --- | ---: | ---: | ---: |
| 25 ↔ 50% | 34.44 / 69.69 | 25.26 / 49.40 | 40.37 / 53.15 |
| 75 ↔ 100% | 20.32 / 61.29 | 27.70 / 62.89 | 35.89 / 62.13 |
| 100 ↔ 150% | 21.99 / 64.64 | 29.15 / 74.75 | 55.75 / 63.05 |

**The pause-free transition target remains open.** At Full HD and 4×,
100 ↔ 150% reached 106.84 ms at p95. Changing the scale invalidates
screen-space terrain and projected tiles. Shorter subsequent frames can
restore the mean without eliminating the hitch. A bounded cache of
recent terrain samples could help if it revalidates visibility, grading,
lighting and sampling phase. A first visit to uncached sprites may cost
more than these warm switches.

### Memory

The base matrix gave these maxima per resolution. Each column has its
own high point. Surface sizes stayed constant across the six scales.

| Logical size | Raster bytes | View cache bytes | Scaled span bytes | Process RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| 854 × 480 | 3,279,360 | 658,254 | 7,262,365 | 202,020 |
| 800 × 600 | 3,840,000 | 662,144 | 7,436,436 | 202,800 |
| 1920 × 1080 | 16,588,800 | 2,644,096 | 13,190,132 | 223,480 |

The maritime case accumulated the most variant storage after visiting
every zoom. A Full HD indexed upload at 60 FPS is about 124.4 MB/s
of index data plus the palette, independent of world scale. This is
the requested payload. Actual driver traffic was not measured.

## Installed data and controls

The German installation was the reference for the captures. The English
installation was checked separately. Isolated configuration and state
directories kept the working copies away from user data. No original
image, map, save, soundtrack or installation is included here.
All 43 original configuration, progress, save and metadata files
matched the pre-edit SHA-256 manifest after the runs.

* Roman IV working copies start at ticks 69,972, 83,561 and 112,386.
  The original M015.5 acceptance run reached continuation CRC32 values
  `6805b568`, `b436ca65` and `fe56c688` respectively after 64 ticks.
* The image control is the M015.5 release test binary built before the
  edits. Its 46 RGB captures include both interface languages. Match by
  filename, logical size, UI scale and game state. Compare the entire
  PPM byte stream. This is a native regression check. It makes no claim
  about DOS raster equivalence.
* The new review series fixes the state, camera center, 1280 × 720
  framebuffer, Automatic UI and palette step within each set. The Roman IV
  series starts at 112,386 and covers the HQ, priorities, Landkarte, aid,
  harbor, first ship, trade chart and highest explored point. The Roman I
  map shows an active eastbound road draft. The Roman V series uses the
  existing controlled frontier on MISS204 at tick 87 with an airborne
  stone. The test arranges the gun and captured post without a full
  campaign playthrough. The gallery and native client captures stay local.
* An exact anchor test walks all six scales 100 times for each starting
  scale and resolution. A raised corner, negative pans and repeated map
  copies exercise picking across the seam. The placement check opens
  a woodcutter menu, zooms, checks its button, places the site and uses
  the HQ flag to build a road after cycling all scales. The independent
  keyboard timber route uses an 854 × 480 camera at 50%.
* At 200%, compare every pixel of an 800 × 600 view with the replicated
  center crop at 100%. For wrapped terrain, exercise five complete scale
  cycles with opposing pans, comparing hashes and retained buffer and
  span counters after each cycle. This checks repeated use of the same
  artwork. Seeing new artwork can still populate more variants.
* The long economy comparison steps two copies identically. Every 5,000
  ticks one copy changes the camera, aid, palette and motion sample.
  Compare five live views with fresh renders and compare encoded saves
  against the headless twin. Reload the displayed copy halfway through.
  Compare the final checkpoint and report the encoded save checksum.
  Neither the simulation nor its save format contains zoom state.

### Results

| Check | Result |
| --- | --- |
| `cargo fmt --check`, workspace format, strict Clippy for all targets | Passed |
| Locked debug and release suites | 435 passed in each, 148 opt-in tests ignored in each |
| Additional debug host and installation checks | 21 + 28 passed |
| German release suite with ignored tests included | 499 library, 55 host, 28 installation and one routing test passed |
| Selected English installation, host and library checks | 9 + 7 + 14 passed |
| M015.5 controls | 46/46 byte-identical images and 3/3 matching continuations |
| Zoom replay | 100,000 ticks, 100 live versus fresh comparisons, final CRC32 `ebfa3606` in debug and release |
| Indexed and RGB GL readback | Passed at 533 × 333, 971 × 797 and 1920 × 1080 under Xvfb with Mesa llvmpipe |
| Native release | `target/release/settlers2-rs`, 7,940,184 bytes, SHA-256 `86d059d59dd89049577466668e93ca9490422603b4f90d125bdb46b6157cab4a` |

Some historical opt-in tests return early when their specific private
save is absent. Only the three named saves were supplied. The extended
checks included the 100,000-tick linked mills run (1,211 peak workers,
1,104 staffed roads, zero 2,400-tick stalls), repeated freight cuts,
congestion, maritime services and trade cycles. Free settlement and
Roman II ran to tick 100,000. Roman IV input supply advanced by 100,000
ticks. The baseline, routing, replay, viewport, delivery, timber,
economy, campaign and motion examples completed. These checks are
correctness evidence. They shared CPU time with other development work.

The final binary started through the ordinary menu in two separate Xvfb
desktops, German with MIT-SHM and English with software OpenGL. From the
Roman I diary, the check dismissed the message, changed scale with
wheel and keys, held Right, dragged with the right button, scrolled over
the main window, reset with 0, reached 200%, cycled quickly, opened the
Landkarte and ended at 75%. Both isolated configurations recorded the
expected percentages. The wheel left the view at 25% over the window.
The controlled review renders are separate from these live input checks.
The scripted checks do not replace manual assessment of motion, small
targets, every translated dialog or each individual military and ship order.

### Reduced sprite comparison

Across 1,279 nonempty installed shapes the covered representation preserved
every shape. The nearest column counts source mask samples on the fixed
point lattice. It does not measure final occlusion. Times are one
release pass in milliseconds for the whole corpus. The warm pass only
looks up spans and counts pixels. These are engineering probes and
exclude the cost of drawing to a surface.

| Scale | Point samples | Empty shapes | Covered pixels | Point scan | Build and count | Cached count |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 25% | 31,006 | 16 | 54,733 | 2.67 | 11.65 | 0.10 |
| 50% | 123,798 | 2 | 163,881 | 4.19 | 16.25 | 0.27 |
| 75% | 279,008 | 0 | 309,744 | 4.38 | 21.89 | 1.27 |

The review shows a stable desktop over a wider view, repeated islands
at small scales and crisp replicated details at 200%. Dense clusters of
workers and flags become hard to distinguish at 25%. The private trade
chart covers most of the view at this UI size and stays fixed. All
60 local PNGs decoded to the same RGB bytes as the native captures.
Fixed crops of the trade chart, priorities dialog, minimap title and
toolbar matched across all six scales in their respective series.

## Repeating the checks

Set the two installation roots, optional SoundFont, private working
copies and disposable XDG paths as in [M015.5](M015_5_VERIFICATION.md#reproducing-the-checks).
Use an empty directory for each capture. Run the [installation and soak
checks](../README.md#verify) before starting physical measurements.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --release --locked
cargo test --release --locked -- --include-ignored --nocapture
S2_UI_FRAMES="$(mktemp -d)" cargo test --release --locked --lib -- \
  --ignored --test-threads=1 --nocapture render::interface::acceptance zoom_preserves zoom_integer
cargo build --release --locked
```

## Physical protocol

ThinkPad X270, Core i5-6300U, Intel HD Graphics 520 (SKL GT2), Mesa
25.0.7, X11. The logical sizes use the same 1920 × 1080 desktop and
Sharp scaling. Use a release library test executable directly for each
batch. The old executable was retained separately before editing. The
older harness only supports the original camera. The two versions use
the same display pump, elapsed-time accumulator and automatic UI size.

All compilation, correctness tests, stress work and screenshot conversion
finished before physical timing began. The laptop was on AC. The pilot
confirmed the Mesa Intel renderer, a 1920 × 1080 client, swap interval 1
and nonzero timer samples. The pilot is excluded from the CSV. No Cargo,
Clippy or other test workload ran during the measurement batches.
Ordinary desktop activity remained. Linux CPU pressure (some, 10-second
average) at the nine main batch starts ranged from 8.33 to 16.47%.
The baseline preceded the new runs at each resolution. Desktop pressure
tended to be lower later in the sequence. Small timing differences
cannot establish a speedup.

```sh
# Set bench to the release library test executable printed by Cargo.
export S2_RATES=1,2,4,8,16 S2_PRESENT=gl S2_TIMING=1
export S2_TRACE_CPU=1 S2_TRACE_FRAMES=1 S2_GPU_TIME=1
export S2_ZOOMS=100,75,50,25,150,200
for size in 854x480 800x600 1920x1080
do
  export S2_BENCH_SIZE="$size"
  S2_FRAMES=120 S2_CASES=medium,windows,siege "$old" frame_matrix --ignored --nocapture
  S2_FRAMES=108 S2_CASES=medium,windows,siege "$bench" frame_matrix --ignored --nocapture
  S2_FRAMES=36 S2_CASES=fresh,pan,maritime,frontier,large,zoom "$bench" frame_matrix --ignored --nocapture
done
```

| Scene | Start and motion |
| --- | --- |
| fresh | Roman I HQ at tick 30 after the opening diary |
| medium | Scripted AKARTE07 economy at tick 30,000, 29 workers, windows closed |
| windows | Same state, priorities and main window open |
| pan | Same state, seven logical pixels east per displayed frame |
| zoom | Same state, alternate with the next larger scale every six frames, 200% pairs with 150% |
| frontier | Controlled Roman V firing position at tick 66 |
| siege | Developed Roman IV economy at tick 112,626, first airborne stone, 455 home workers and 141 opponents' workers |
| maritime | Roman IV at tick 83,561, first ship, 356 home workers and 140 opponents' workers |
| large | Synthetic 24 × 24 mill grid after 40,000 ticks, 1,049 workers |

Each rate starts from a restored checkpoint. Twelve unmeasured frames
prime the display. The camera moves during warmup, the simulation does
not. Clock time then accrues at the selected rate. Equal frame counts
can cover different numbers of ticks. Short trials can miss a rare
hitch. Repeated zoom measures warm transitions.

### Reading the CSV

The `pass` field identifies the control (`baseline`), three stationary
scenes (`main`) and six additional scenes (`extra`). Use only `main`
and `extra` for the 810-condition camera matrix. To reproduce a follow-up,
select the scene, scale, rate, size and frame count from its row.

* `pair1`, `baselinePair1`, `baselinePair2` and `pair2` give the
  original-scale comparison in execution order. All passes starting
  with `baseline` use the M015.5 executable.
* `baselineLong` and `long` have 1,200 frames. The latter also covers
  the isolated early-game repeat. `repeat1` reruns the early-game scene
  in matrix order and `repeat2` isolates the affected condition.
* `changes` and `close` extend the scale switches to 30 changes.
  `moving`, `mills` and `check` repeat scrolling, worker and open-window
  samples. Cumulative span storage depends on which scenes and scales
  have already used the same loaded artwork.

One row covers one condition. FPS is measured frames divided by elapsed
time. Frame intervals are wall times between client submissions including
pacing and presentation. Percentiles use nearest rank. Each low in FPS
is the reciprocal of the mean of the slowest fraction of intervals,
rounding the count up. In 36 frames both lows describe one frame. In
108 or 120 frames the 1% low describes two and 0.1% describes one.
These are short-sample diagnostics. Counts use strict thresholds at
16.67, 25 and 33.33 ms. The first is particularly sensitive to refresh
jitter. Blank cells indicate unavailable or inapplicable measurements.

* Simulation CPU sums the thread clock around replay steps and divides
  by frames. Render CPU measures the indexed world and UI draw. GPU time
  uses GL_TIME_ELAPSED around the indexed upload and draw, with results
  read after the last swap. Submission wall time includes driver work
  and synchronized swapping. GPU and CPU can overlap. Do not add these
  columns. The baseline has CPU and wall traces only. The new harness
  also counts blits and issues queries, so small differences include
  instrumentation.
* Visible tiles count projected face bounds overlapping the final view
  with at least one explored vertex. Sprite counts cover nonempty world
  blits including shadows and partial buildings before occlusion. Repeated
  copies count separately. Desktop and cursor overlays are excluded.
* Raster bytes cover four indexed images and the RGB fallback. View cache
  bytes count reserved capacity for projected vertices, both visible lists,
  ground records and occupied indices. Scaled span bytes accumulate lazy
  variant records and their pixel storage over the case in execution
  order. They exclude cache headers and allocator overhead. RSS includes
  the entire process and driver mappings. These measures overlap.
* Debt is whole steps due after each pump, reported as affected frames,
  peak and final steps. Transition latency runs from a center zoom
  through its first completed submission. It includes a possible pacing
  wait and excludes host input delivery, configuration writes and physical
  scanout. The zoom column gives the starting scale for that pair.

### Presentation stall

Retain the original `extra` row for 800 × 600, `fresh`, 25%, 8×.
Its 7.91 FPS average reflects three consecutive long frames. The first
spent 370.68 ms waiting or polling. The next frame took 2,604.03 ms,
including 3.47 ms drawing and 2,598.08 ms submitting. The third spent
987.51 ms submitting. Peak debt reached 73 ticks and cleared. The mean
GL time for the condition was 1.50 ms. The interruption is visible
outside the world draw. Its underlying cause remains unknown.

The 36-frame repeat in the full early-game sequence returned 60.06 FPS.
An isolated 1,200-frame repeat returned 59.97 FPS, p95 18.17 ms,
worst 44.91 ms. A second isolated 36-frame repeat returned 59.95 FPS.
All three cleared each pump. During the repeats the X11 window mapped
at 1920 × 1080. The AC and panel checks matched before and after each
run. Focus events were logged on repeats only. The original incident
cannot be attributed to focus, power, a driver or camera code from this
evidence. See the [earlier observation](KNOWN_ISSUES.md#intermittent-fullscreen-opengl-stalls).
