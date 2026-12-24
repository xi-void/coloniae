# M007 verification · 24 December 2026

**Passed** on Debian 13.8 x86-64, Intel Core i5-6300U, Rust 1.100.1.
Native executable `target/release/settlers2-rs`, 1,905,960 bytes, Linux x86-64
ELF. SHA-256 `a34efa49890f433a8b178149b1509636592b7701f7413395943eb0da718dd742`.
The original German Gold V1.51 installation is required separately. No new
dependencies. M008 and Git integration remain untouched.

## Repeat the checks

```sh
export S2_DATA="$HOME/Games/siedler2"
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release
cargo test --release --locked -- --include-ignored --nocapture
cargo test --release --all-targets --locked -- --include-ignored --nocapture
cargo run --release --locked --example economy
S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture
./target/release/settlers2-rs --economy
```

- Formatting, Clippy and the release build passed. Default tests passed 86
  with 26 opt-in tests skipped. Each complete release run passed all 112,
  including 84 library tests, ten executable tests, 17 installation checks
  and one routing integration test. The additional all-target run covered
  example compilation. All seven headless examples also ran successfully.
- The pre-change M006 release suite passed 88 tests. Existing terrain, desktop,
  timber, physical delivery, pointer and replay checks still pass. New tests
  include depletion and meal accounting for all four mines, missing workers
  and inputs, water, fishing, growth on short maps, a paid tool batch paused
  at zero weights, owner and reset scope, a full-flag exchange and an
  extended network with sampled conservation checks.
- All 321 files in the reconstruction and all 364 installation files matched
  the SHA-256 manifests used for this review. The installation differs from
  the earlier M006 manifest in one file, `DATA/RESOURCE.IDX`. Its timestamp
  predates the review copy. The installed version was left in place.
  The DOS run used an isolated copy. No capture, data file or upstream
  source is included. A file scan of 73 project files outside .git and
  target found no matching reference files, four-line source excerpts or
  credential patterns. The two long sequences in the interface reader
  are IDs for locally loaded images and German text. Publication still
  requires provenance and licensing review.

## Gold interface and native run

The prototype list was removed. The main selector opens the separate
distribution and tool windows. German labels, tool pairs, six category icons,
frame states, fonts and help are read from the installation. See the
[original routines and evidence](ARCHAEOLOGY.md#german-priority-windows).

- Fixed MISS200 camera, tick zero, palette step 3. Twelve checksums cover six
  categories, hover and depression, rolled frame, help, main selector and
  tool tips. Four more cover the settlement on AKARTE07 at ticks 1, 6,500,
  15,000 and 50,000. Every cached redraw matched a fresh renderer. Mouse
  tests cover every distribution row, non-draggable bars, held input, exit
  and re-entry, cancellation, title drag, roll-up, reset and closing.
- On an isolated X11 server (Xvfb), the release opened at 1024 × 768. Real
  X11 mouse and keyboard events exercised the main selector, all six pages,
  help, roll-up, tools, Bauhilfe, 16×, pause and exit. The command log
  confirmed iron mine food from 70 to 80, tongs from 10 to 20, and a tool
  reset. All 12 workplaces completed. At the pause on tick 7,556 there
  were 11 extractions, four iron, three tools made, two returned, and one
  meal produced. The result is a live input run, so individual command
  timestamps differ from the fixed replay below.
- On MISS200, X11 input switched 1× → 2× → 1×, checked V while paused,
  changed HQ pages, opened help, dismissed contexts, checked initial flag
  focus and placed one woodcutter with the gallery. The isolated site
  reported the missing road. A separate connected run followed the same
  window through completion and first harvest. Right-click dismissal during
  pause preserved pause. Earlier M007 checks covered repeated one-shot
  pointer movement, rapid clicks and a paused draft cancellation.
- A paused terrain drag began at (700,300), moved (+35,+14), then (+10,+5)
  and three times (+250,0). The X11 pointer recentered twice, returned
  to (700,300) at release and the wrapped camera ended at (12,40).
  A 265 × 71 patch of land was unchanged across release. The X11 tests
  used a virtual server with normal X11 event delivery. A compositor that
  forbids capture or warping can limit travel and restoration. Real
  XWayland acceleration and very fast boundary crossings remain unverified.
- Unit and installed-data tests cover the tolerance and accumulated drag,
  queued motion during a warp, menu ownership across release, German
  glyphs, site eligibility, disabled icons, flag focus, speed changes
  with fractional debt and equal simulation checkpoints under different
  host rates. No camera movement produces a replay command.

## Direct DOS comparisons

The [reconstructed desktop routines](ARCHAEOLOGY.md#m007-gold-desktop-review)
guided the implementation. For independent measurements the German 1.51
campaign was resumed in DOSBox at 640 × 480 with surface output, no scaling,
aspect correction off, 55,000 fixed cycles, mouse sensitivity 100 and sound
off. Compare window-relative RGB pixels at native scale. The Rust frame
is 1024 × 768 on MISS200 with a normal start, seed 1234, camera at (33,39)
and palette step 3. `tests/installation.rs::gold_dos_window_crops_match_native_rgb`
recreates the interactions, then compares against six checksums calculated
from DOS pixels. Only the checksums are retained in the test.

| Matched region | DOS origin | Width × height | Result |
| --- | --- | --- | --- |
| HQ goods title and first four pictures | (280,0) | 167 × 48 | Exact |
| HQ professions title and first four pictures | (280,0) | 167 × 48 | Exact |
| Entire HQ entrance flag action window and hand | (284,153) | 202 × 138 | Exact |
| Distribution through the category and slider controls | (207,112) | 226 × 202 | Exact |
| Woodcutter order and preview, native tick 21 | (271,126) | 226 × 147 | Exact |
| Staffed woodcutter at 0%, native tick 1,430 | (137,48) | 226 × 147 | Exact |

The five supplied DOS JPEGs provide a separate visual check. Both site
images show “Auftrag der Baustelle” above the commissioned house. The
activity window shows five small buildings above four more, and the HQ
shows staggered four- and five-item rows, red zeros and gold quantities.
The options screenshot also shows the highlighted close control. Scaled
JPEGs are unsuitable for exact RGB baselines.

**Confirmed differences.** The DOS campaign has different stock and
unlocks. The sandbox shows unavailable choices shaded, including demolition,
production switches and storage policies without implemented effects.
A hand overlaps the lower part of the DOS distribution window. Full-frame
equality is not claimed. A help crop differed at 256 of 32,760 pixels.

**Still unverified.** Help wrapping and clipping, cursor overlap in other
states, all counts and occupations, unsupported building controls,
overlapping windows, other zoom and driver combinations and the precise
accelerated worker animation phase. Independent warehouses, military
reserves and a functional options window remain outside M007.

## Reproducible settlement

The unmodified AKARTE07 start uses seed 1234, normal stock, 14 flags and
13 land roads. Two grain priority clicks in the plan give the pig farm and
mill equal settings. No additional inventory or map grants. The two independent
50,000-tick replays matched command outcomes and four full checkpoints with
rendering enabled in only one run.

The first new tool entered HQ at tick 6,284. The first locally made meal
followed at 7,629. Starting reserves account for the order. Production
continued beyond those reserves. Miners ate 4 fish, 43 bread and 6 ham
for 43 coal and 10 iron ore. The smelter used 26 ore including 16 from
initial stock. It provided 26 iron for 26 tools, all returned to HQ.
Other production included 122 grain, 66 flour, 143 water, 65 bread, 54 pork,
53 ham and 24 boards. Both deposits exhausted. Of 858 completed deliveries,
none required a capacity override. No open ware had waited 2,400 ticks at
the end. The plan has no fishery. A separate single-fish fixture checks
shoreline work and delivery.

## Headless measurements

Times are microseconds at p50 / p95 / p99. Linux peak RSS includes the
driver and, for the small grid, concurrent library tests. The large grid
ran in isolation from other tests in its process. These are shared-host observations, with other CPU work running.
They provide baselines for subsequent profiling.

| Workload, seed 1234 | Peak workers | Tick µs | Route probe µs | Peak RSS KiB | Deliveries |
| --- | ---: | --- | --- | ---: | ---: |
| AKARTE07, 50,000 ticks | 29 | 2.06 / 11.83 / 69.89 | 630 customer searches, 8,820 candidate checks | 4,692 | 858 |
| 64 flags, 112 roads, 30,000 ticks | 134 | 26.2 / 126.5 / 371.6 | 79.9 / 207.8 / 444.0 | 14,060 | 492 |
| 576 flags, 1,104 roads, 100,000 ticks | 1,213 | 745.8 / 3,259.3 / 7,692.6 | 1,076.5 / 3,161.1 / 4,038.7 | 6,948 | 1,160 |

The grids use synthetic terrain, ample depot stock, fixture speeds and real
staffing, construction, slot and production paths. Each probes 128 routes
after stepping. Conservation and demand index checks run every 5,000 ticks.
The smaller grid finished 16 mills. In the large grid all roads were staffed,
46 of 100 mills were complete, 418 flour reached storage and 21 requests
remained queued. Before the full-flag exchange fix the last 30,000 ticks
had zero deliveries. The corrected run recorded 109 exchanges, 204 deliveries
in the last 10,000 ticks and no ware stalled for 2,400 ticks at the end.
The one HQ exit remains a bottleneck. A separate workload is still needed to measure
a thousand completed buildings and very long sessions approaching the
current 16-bit per-ware storage limit.

## Remaining limits

One Roman HQ and land freight. No hunting, geologist signs, military expansion,
transport rank editor, building demolition or persistence. Workplace demand,
outdoor paths and transport order are partial reconstructions. The native
engine corrects the zero-weight tool lottery, bow identity, fish withdrawal,
return-load custody and water label mismatch. See [D28–D34](DEVIATIONS.md)
and [play instructions](../README.md#play-the-economy-on-akarte07).
