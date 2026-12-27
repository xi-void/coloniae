# M017.2 · Greenland land and asset coverage

27 December 2026 · starting revision `1e402de` · [Artist guide](M017_1_COZY_PROFILE.md) · [Architecture](M017_1_VISUAL_ARCHITECTURE.md) · [Remaining dependencies](M017_1_ASSET_INDEPENDENCE.md)

## Terrain audit

**Verified original behavior.** The reconstructed `include/map.hpp`,
`game/groundtab.cpp`, `game/sites.cpp` and `game/mapview.cpp` distinguish
the face selector, gameplay class, orientation-specific texture record
and asymmetric edge permission. Checked the German executable records
used by `assets/graphics.rs`. Both planes index the same 23 materials
with their low six bits. The high bits include harbor on lower 0x40
and mountain road and border on right 0x40 and 0x80. The renderer leaves
these bits with the map. A kind describes one face. Site and movement
queries still use incident faces, grade, occupancy and other rules.

**File evidence.** Counted both planes of 35 ordinary Greenland WLDs in
the German DATA/MAPS* directories. Excluded shifted headers. The 19
nonzero counts measure authored triangles across maps, including hidden
areas. They say nothing about how many replacement images have shipped.
The UV column identifies the installed texture record in decimal.
Except for the provisional 11 treatment, the Cozy filenames identify
independent artwork. The first column uses hexadecimal.

| ID | Installed meaning and evidence | UV | Faces | Before | Current binding under `greenland.` |
|---|---|---:|---:|---|---|
| 00 | Savannah, fertile | 5 | 70,493 | Independent grass study | savannah → grass.png |
| 01 | Mountain class 1 | 0 | 116,769 | Gold | bedrock → bedrock.png |
| 02 | Snow, impassable | 10 | 28,989 | Gold | snow → snow.png |
| 03 | Swamp, impassable | 9 | 14,648 | Gold | marsh → marsh.png |
| 04 | Desert, walkable | 14 | 72,425 | Shared with 07 | desert → desert.png |
| 05 | Navigable water | 12 | 665,511 | Gold | Gold water |
| 06 | Walkable fake water, nonfertile | 13 | 3,400 | Gold | Gold water, separate face |
| 07 | Unnamed sand appearance, own class and site flags | 14 | 15,782 | Shared with 04 | sand → sand.png |
| 08 | Meadow | 6 | 101,094 | Independent spring | meadow1 → spring.png |
| 09 | Meadow | 7 | 160,393 | Independent lush | meadow2 → lush.png |
| 0A | Meadow | 8 | 40,071 | Independent summer | meadow3 → summer.png |
| 0B | Mountain class 2 | 1 | 5,850 | Gold | scree → scree.png |
| 0C | Mountain class 1 | 2 | 15,289 | Gold | slate → slate.png |
| 0D | Mountain class 2 | 3 | 11,061 | Gold | terrace → terrace.png |
| 0E | Steppe, fertile | 16 | 57,193 | Independent dry margin | steppe → margin.png |
| 0F | Meadow | 15 | 35,260 | Independent flower layer | flower_meadow → flowers.png over meadow1 |
| 10 | Lava, impassable, flat lighting | 17 | 158 | Gold, cycling | lava → lava.png, static |
| 11 | Unnamed class 12, no terrain bits, no walk or swim | 18 | 0 | Gold solid pink | void → void.png, **placeholder** |
| 12 | Mountain meadow, walkable, nonfertile, same class as 06 | 19 | 12,220 | Gold | upland → upland.png |
| 13 | Water appearance, own class, no walk or swim | 20 | 10,066 | Gold | Gold water, separate face |
| 14 | Lava variant, flat lighting | 21 | 0 | Gold solid pink | basalt → basalt.png |
| 15 | Lava variant, flat lighting | 22 | 0 | Gold solid pink | cinder → cinder.png |
| 16 | Lava variant, flat lighting | 23 | 0 | Gold solid pink | magma → magma.png |

**Unresolved uncertainty.** The 11 record samples a tiny area at the
bottom left of TEX5. It and the three extra lava regions yield index 254
in the installed page and pink in uniform native control renders.
`game/terrain.cpp` groups the unnamed kind with snow and lava for one
test. That does not identify a substance. The muted violet fissures
are an explicit artist placeholder. The three extra lava materials
have a verified class but no Greenland picture to infer a look from.
The four mountain descriptions, wetland flora and lava names are
Cozy design choices. Granite quantity sprites remain independent of
the geology under them.

**Intentional presentation differences.** Blue water indices 240–247
still cycle, including on 06 and 13. Gold lava uses indices 248–251.
The new opaque 10 tile depicts hot rock without a moving glow. A
Cozy lava animation remains open. Gold keeps both rotations. The
installation supplied all three water selectors and the remaining
strip masks. The two sand IDs shared both an installed UV and a Cozy
image before this pass. The original sand now stays on 07. No
semantics were inferred from that earlier sharing.

## Reproduce the review

Use the [installation variables](../README.md#verify) and an unused
directory outside the checkout. All captures contain private material.
Keep a copy of the preceding executable and pack before a change.
The first baseline for this pass used the extended test cases with
the untouched M017.1b library and pack. For future comparisons use
the same example from both builds and run each in its own project root.

```sh
cargo build --release --locked --example visual_matrix
target/release/examples/visual_matrix "$work/previous"
# After changing the artwork or renderer and rebuilding the example
target/release/examples/visual_matrix "$work/current"
python3 tools/terrain_gallery.py "$work/previous" "$work/current" "$work/gallery"
```

Open `gallery/index.html` locally. Keys 1–5 change profile. The divider
reveals the reference on the left. Hover for a 4× inspection. The contact
sheet links to rendered 100% and 50% fields. Each repetition preview
tiles a crop below the HUD in the 50% view. Use a uniform field to check
the actual map wrap before judging its crop. The terrain-only filter
includes all three waters and the installed edge masks. Scenery and
the interface should stay in color. An original rock object above
independent ground is expected.

All views use 854 × 480, palette step zero and the six existing zooms
unless noted. `visual_matrix` fixes the replay seed at 1234.
Roman I and the Roman IV grove, clearing, tree and coast use tick 30.
Industry uses tick 30,000. The separate unobstructed map views run
without a replay at phase zero. Inspect Roman III around (53,92)
for marsh and (71,86) for mixed stone, IV around (52,14) for snow,
and VII around (66,30) for mountain meadow. The 128 × 128 synthetic
controls exercise both orientations through the origin. Uniform fields
use light 64 and elevation 10. The mixed relief control uses elevations
8–14 with changing vertex light. No installation file is edited.

## Acceptance record

**Native images.** 118 matched cameras × five modes yielded 590 local
lossless frames. All 118 Gold images matched the starting library byte
for byte. The 100% and 50% uniform Cozy renders of 00, 05, 06, 07,
08, 09, 0A, 0E, 0F and 13 also matched. Regenerating the 13 new tiles
with the release brush reproduced their PNG bytes. The meadow and
sakura source files were left untouched. This comparison checks the
native renderer against the previous build. It establishes no new
DOS pixel comparison.

The review exposed a bright strip where damp beach met the installed
shore mask. Extended the damp treatment across the strip. Broke up
the spacing of rocks on the snow and sand and the regular grid of
volcanic color. The small pools in Roman III read separately from
the deeper blue channels. In the exposed IV snowfields the angular
water margins remain conspicuous. Long uniform surfaces can still
reveal the repeat, especially short volcanic tiles and the clusters
of wetland plants. The gallery preserves these cases for review.

**Inspection and inventory.** Repeated the headless export and compared
the two files byte for byte. Across the 16 categories the three
adapters listed 25,841, 25,814 and 25,823 bindings respectively.
Each combination of set, category, logical name and source was unique.
All encounter flags started clear. The six-zoom Roman I, Roman IV
and industrial runs encountered 131, 216 and 206 bindings, with
no unregistered draws reported. An interactive Roman I run including
the diary, pointer and filter switches captured 280. These are counts
of adapter bindings, including duplicates across sets. Both German
and English installations yielded the same counts. With explicit
Gold the Greenland export contained 25,814 Gold bindings and no
independent claims. An unknown filter and a pre-existing export path
both failed without replacing the existing CSV.

**Player path.** Used a private configuration and state directory in
Xvfb. Ran the release client at 854 × 480 with MIT-SHM, selected
Grafikstil from its initial Original setting, returned through the
German menu, started Roman I, dismissed the diary, enabled coverage,
selected Terrain and disabled coverage again. Scrolled and changed
zoom in ordinary play. Also exercised CLI coverage, pointer inspection,
the same switches and CSV flush under software OpenGL. In a separate
native session started with `--asset-filter terrain`, exercised plain
F4 and cycled all 16 categories and All, checked their HUDs and
returned to ordinary play. Roman I draws its tent from the mission
sheet. The inspector reported `mis0.6` on its fabric. Closed both
through Escape. Map inspection at (33,38) agreed for default, explicit
Gold and Cozy. The physical panel was used separately for frame timing.

## Rendering workload

The [frame measurements](M017_2_RENDERING.csv) compare the starting
revision and the initial M017.2 implementation with coverage off,
before the review changes below. Use the same Intel HD 520
panel at 1920 × 1080 with Sharp scaling, Mesa GL and swap interval 1.
Keep the release test executable and the matching `visuals/cozy` tree
together. Run each case from that tree's root with the installation
variables set. The test binary path is printed by
`cargo test --release --locked --lib --no-run`.

```sh
export S2_PRESENT=gl S2_TIMING=1 S2_TRACE_CPU=1 S2_GPU_TIME=1
export S2_BENCH_VISUAL=cozy S2_FRAMES=45 S2_ZOOMS=100,75,50,25,150,200
for size in 854x480 800x600 1920x1080
do
    export S2_BENCH_SIZE="$size"
    S2_CASES=pan S2_RATES=1 "$bench" frame_matrix --ignored --nocapture
    S2_CASES=sweep S2_RATES=1 S2_ZOOMS=100 "$bench" frame_matrix --ignored --nocapture
    S2_CASES=large S2_RATES=8 "$bench" frame_matrix --ignored --nocapture
    S2_DATA="$mountain" S2_CASES=fresh S2_RATES=1 "$bench" frame_matrix --ignored --nocapture
done
```

Pan starts at tick 30,000 with 29 workers and scrolls seven screen
pixels per frame. Sweep starts in that developed scene and changes
zoom on every measured frame. Large uses the 1,049-worker mill grid
at tick 40,000. Mountain uses a disposable installation view with an
isolated synthetic first map. Create a 128 × 128 Greenland field with
headquarters at (64,64), elevation 10, light 64, unowned and clear of
objects. Set both faces to meadow 08 within squared distance below six
of the start. Elsewhere select from hex 01, 0B, 0C, 0D, 02, 12 with
zero-based index `(floor(x/4) + floor(y/5)) % 6`. The logged case is
`fresh` at tick 30. The CSV calls it `mountain`. This measures a
cached stationary mountain view. The pan and sweep cases exercise
invalidation separately.

The harness gives each condition 12 warm-up frames. Percentiles use
the measured interval. Upload time comes from STAGES. Warm switch
time excludes the first six switches. The two low FPS statistics
each represent the single slowest frame in the short runs. They are
unsuitable as estimates of long-run tail behavior.

### Physical X270 results

On the i5-6300U with Mesa Intel HD 520 the 57 primary conditions
per build gave the following FPS. Each cell gives M017.1b then M017.2.
The two builds used the same frame harness, workload and logical
resolution on a 1920 × 1080 desktop. The initial comparison was
sequential on a working desktop. Some early baseline samples overlapped
build activity. Workload, frame pacing and CPU scheduling can move
the short samples considerably. Do not interpret the large gains in
the 800 × 600 baseline comparison as a renderer speedup.

| Scene | 854 × 480 | 800 × 600 | 1920 × 1080 |
|---|---:|---:|---:|
| Pan 100% | 59.96 → 59.96 | 59.91 → 60.09 | 33.39 → 37.15 |
| Pan 50% | 55.63 → 59.73 | 47.24 → 59.95 | 40.61 → 38.14 |
| Pan 25% | 58.25 → 60.15 | 39.46 → 59.96 | 32.45 → 34.00 |
| Large 50% | 60.02 → 56.93 | 60.02 → 58.74 | 38.92 → 40.05 |
| Large 25% | 58.21 → 60.05 | 59.40 → 60.22 | 21.67 → 29.71 |
| Sweep | 55.20 → 53.41 | 56.64 → 51.95 | 34.54 → 24.21 |

Full HD stationary mountain at 50% fell from 49.55 to 40.64 FPS.
Draw CPU rose 7.65 → 8.30 ms, GPU time was 4.01 → 3.89 ms and
submission wall time rose 6.71 → 8.73 ms. At 25% the same scene
went from 37.89 to 43.46 FPS. Stationary frames reuse the composed
image. No consistent low-zoom trend follows from this pair. Peak
sampled RSS increased from 284,456 to 327,400 KiB. The expanded
compiled art alone adds 42,398,720 bytes. Both primary runs ended
every sample with zero due ticks. Transient maximum debts were
13 and 4 ticks respectively.

**Diagnosis.** Repeated Full HD with 90 measured frames per condition,
in the order revised build and pack, revised build with the previous
pack, previous build and pack. Repeat pan and large at 50, 25, 150,
200 percent and sweep starting at 100. The middle control uses the new
test executable in the old art directory. The CSV names that control
`M017.2-prior-pack`. No coverage filters were enabled.

| Full HD, repeat | Previous | Current code, previous pack | Revised |
|---|---:|---:|---:|
| Pan 50% FPS | 34.50 | 33.52 | 38.15 |
| Pan 25% FPS | 32.25 | 34.85 | 31.45 |
| Large 50% FPS | 44.29 | 45.30 | 35.87 |
| Large 25% FPS | 35.50 | 25.56 | 26.74 |
| Sweep FPS | 39.74 | 37.02 | 32.06 |
| First change, ms | 118.55 | 160.26 | 264.11 |
| Warm change, ms | 21.15 | 21.23 | 21.76 |
| GPU per sweep frame, ms | 3.80 | 3.78 | 3.91 |

The first three sweep transitions fill uncached terrain views. The
first transition with the new pack took 265 and 264 ms in two runs.
Revisiting a cached zoom was much closer to the previous build.
GPU time and viewport storage changed little. The measurements point
to CPU work on newly exposed terrain, including the additional painted
faces and their corner blends. The same-pack control also shows a
cost on first use. These runs cannot attribute a precise fraction to
the new branches or to each material. Results leave a real cold-zoom
regression open. Retain the existing cache and profile full repaints
before changing its size or trading away the approved transitions.

Pan at 150% also fell in the short run (38.89 → 29.93 FPS) but the
longer run reversed direction (33.53 → 36.54 FPS). At 25% the revised
90-frame pan used 25.11 ms of draw CPU against 24.2 ms previously.
At 50% it used 19.37 against 19.1 ms. The large grid is sensitive
to pacing. Its 25% repeat lost throughput even with the earlier pack.

Finally repeated the large grid for 120 frames at 50% and 25% in
reverse order (`confirm`). The first revised sample overlapped a
separate export and was rerun in isolation. At 50% the previous,
control and revised runs reached 44.62, 40.61 and 39.96 FPS. Draw CPU
rose from 14.38 to 15.9 ms. At 25% they reached 28.79, 32.90 and
34.23 FPS, with draw CPU falling from 25.07 to 21.7 ms. The two
longer runs justify tracking a loss at 50% in developed settlements.
At 25% the direction was inconsistent. Every confirm run closed
without outstanding ticks. No simulation work was dropped or
deferred by changing the presentation.

## Verification commands and scope

Ran on Debian with German Gold, the English installation, an external
soundfont and private copies for S2_INPUT_SAVE, S2_WATER_SAVE and
S2_SIEGE_SAVE. For the master test use an unused private directory
with the 1254-square sakura master named `master.png`. That test
creates `decoded.png`. No screenshot, private map, save, installation
or source master is part of the checkout.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --locked --test installation -- --ignored
cargo build --release --locked
cargo test --release --locked
S2_VISUAL_MASTER_DIR="$masters" cargo test --release --locked -- --include-ignored --nocapture
cargo run --release --locked --example baseline
cargo run --release --locked --example routing
S2_PRESENT=gl S2_GL_VERIFY=1 S2_TIMING=1 "$bench" gl_pixels --ignored --nocapture
```

* Formatting, strict Clippy and the release build passed. Both ordinary
  suites passed 413 library, 34 executable and one other integration
  test. The debug installation invocation reported 28 passed.
* The combined release invocation reported 525 library, 55 executable,
  28 installation and one other integration test passed, zero failed.
  Optional private-save cases with no supplied checkpoint return early.
  In particular the soldier, dispatch, defeat, occupation, stranded,
  seafaring, expedition, service, trade, archipelago and direct fixtures
  were absent. This pass did not rerun extended logistics soaks.
* All seven focused release visual checks passed. In both profiles
  toggling coverage restored the original frame and checkpoint.
  After panning, the cached terrain filter agreed with a cold redraw
  at every zoom. The paired 100,000-tick timber, economy and free
  settlement continuations exchanged saves at tick 50,000. Their
  final save CRC32s were `65d8f0a4`, `ebfa3606` and `16522e56`
  respectively. The private Roman IV siege launch at 112626 matched
  through 112755. The 288 hardware readbacks at two window sizes
  and fullscreen agreed with CPU output for all tested scaling
  modes and RGB, indexed, rotated and layered inputs.
* Clock-only baseline, 1,163,520 steps, median batch mean 10.03 ns
  per step, p95 12.82 ns. Grid-v1 routing with 2,304 flags and 4,464
  roads ran 256 queries per mode. Mean times were 50,982 ns for
  walking and 199,515 ns for freight, including failed queries.
  Neither benchmark measures terrain cost.

## Pre-commit review

The coverage pass now shades opaque interface samples after writing
their palette indices. The scaled hand leaves the underlying hit intact.
The viewer samples the mouse and places the FPS display below coverage.
The [mission handler](ARCHAEOLOGY.md#m0172--greenland-face-identity-and-installed-pictures)
explains why the Roman I tent and shadow belong under Buildings.
Full and clipped IO icons have distinct IDs. Missing work poses, trees,
crops and deposits keep their diagnostic category.

Filter changes reuse the catalog. An independent detail layer over
a Gold substrate retains the Gold dependency. Edge IDs come directly
from the selected ground record. The blend code reuses the triangle's
exact integer normalization for moisture and material weights. The
earlier physical timings have not been repeated for this arithmetic
change. No new performance claim follows from it.

* Rebuilt the release client, brush and visual matrix together. All 13
  generated PNGs matched their staged bytes. Compared the revised
  captures with the saved pre-review frames. All 118 Gold, 118 ordinary
  Cozy and 118 terrain-only frames matched pixel for pixel. Only the
  full diagnostic changed, in 36 frames. The regenerated gallery and
  three session reports matched the refreshed private review copy.
  Incomplete captures and a deliberately mismatched Gold reference
  both failed before creating the output directory.
* Repeated German exports matched byte for byte with 77,478 unique
  bindings across the three sets. The English counts agreed by set
  and status. A private two-layer test marked the spring base as Gold
  and the flower layer independent. The resulting flower entry named
  the spring image as its Gold dependency. Conflicting capture modes,
  an invalid installation and an unknown brush left no output file.
* Repeated the 854 × 480 menu and campaign path with MIT-SHM, the
  coverage CLI and report with software OpenGL, and a viewer launch
  with both diagnostic panels visible. Hover identified the tent as
  Buildings and the flower meadow as independent terrain. The Roman I
  report again contained 280 encountered bindings. The isolated Xvfb
  runs exercise behavior and do not measure display throughput.
* Formatting and strict all-target Clippy passed. The ordinary debug
  suite passed 414 library, 34 executable and one integration test.
  The separate debug installation run passed all 28. After adding the
  overlay regression the combined release run reported 526 library,
  55 executable, 28 installation and one other integration test passed.
  The same optional private fixtures listed above were unavailable.
  The master round trip, all three 100,000-tick save checksums and
  the siege comparison through tick 112755 passed again.
