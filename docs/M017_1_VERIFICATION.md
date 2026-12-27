# M017.1 · Visual profile verification

27 December 2026 · starting revision `f4b0765` on main ·
[Design](M017_1_VISUAL_ARCHITECTURE.md) · [Artist guide](M017_1_COZY_PROFILE.md) ·
[Dependencies](M017_1_ASSET_INDEPENDENCE.md)

## Reproduction

Build from the project root using the locked dependencies. Tests below
used Rust 1.100.1, the installed German and English 1.51 editions,
temporary configuration and state directories, and private copies of
Roman IV inputs. The optional variables in the [verification guide](../README.md#verify)
are specific to local fixtures. Their absence can turn an older test
into a no-op.

```sh
export S2_DATA="$HOME/Games/siedler2" S2_DATA_EN="$HOME/Games/settlers2"
export S2_SOUNDFONT="$HOME/.config/dosbox/soundfonts/SC-55.sf2"
work=$(mktemp -d)
export XDG_CONFIG_HOME="$work/config" XDG_STATE_HOME="$work/state"
mkdir -p "$XDG_CONFIG_HOME" "$XDG_STATE_HOME" "$work/images"
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --locked --test installation -- --ignored
cargo test --release --locked
cargo test --release --locked -- --include-ignored --nocapture
cargo build --release --locked
S2_UI_FRAMES="$work/images" cargo test --release --locked --lib visual_ -- --ignored --nocapture
for gold in "$work"/images/*-gold.ppm
do
    base=${gold%-gold.ppm}
    convert "$gold" "$base-cozy.ppm" +append -strip "$base.png"
done
```

The capture directory must exist under the temporary directory and have
unused filenames. Keep it outside version control. The pack, independent
artwork and example generator are the only new art inputs. There are no
recorded game frames in this repository.

## What was compared

The [DOS study](ARCHAEOLOGY.md#m0171--color-and-placement-at-the-roman-camp)
separates raw VGA output, DOSBox display processing and the pre-change
native frame. Only the native pairs below have locked simulation tick,
phase and camera. Each comparison paints one immutable state twice and
checks the full typed checkpoint after each draw. Left is Gold, right
is Cozy. Use 100% camera zoom, automatic UI scale, palette phase 0 and
the German interface. No smoothing or rescaling is applied to the
joined files.

| View | Inputs and camera |
| --- | --- |
| Roman I launch | MISS200, seed 1234, advance through the opening diary to tick 30. The additional 854 × 480 launch pair uses `Camera::at` on the HQ flag, matching `main::home_camera`. |
| Roman I regression | Same run centered with `Camera::at_site` at (33,38). VGA, 854 × 480 and 1280 × 720. The VGA Gold PPM matched the pre-change file exactly. |
| Farms and industry | AKARTE07, seed 1234, `schedule_economy` at tick 30,000, farm (18,51) and metalworks (9,51). |
| Dense forest | Same run, maximum tree count in a wrapped 9 × 9 neighborhood, (49,73). |
| Mountain | Same run at (28,16), where meadow and rock meet below the summit. The snow-only summit is outside the changed materials. |
| Frontier | Roman V display fixture at (78,24). Terrain set 1 is an intentional identical-frame control. |
| Port and siege | Optional `S2_SIEGE_SAVE` with payload CRC32 `8c2b15dd`. Harbor (8,36) at tick 112386, first airborne stone centered at (86,35) at tick 112626. Against an undrawn twin check the entire checkpoint every tick through 112755. |

The ordinary release workflow used isolated X11 displays. Open the main
menu with no profile or campaign flag, choose Optionen, switch Original to
Cozy, return, select Roman I, close the diary and inspect the map. Also
launch directly in German with OpenGL and in English with CPU presentation,
and load a copy of the Roman IV save with Cozy. Exercise Page Down to 25%,
pan, Home, reset to 100%, Page Up to 200%, reset, open the overview map,
close it and open F12. The Xvfb GL session used llvmpipe. It is a functional
check only. Separate physical runs below use the Intel GPU.

The developer workflow was exercised with a separate pack directory.
The same binary accepted a change to the dry margin without a rebuild.
Both fresh templates produced by the release example matched the shipped
PNGs byte for byte. `--inspect 33 38` agreed for the implicit default,
explicit Gold and Cozy. A nonexistent pack directory was ignored for
Gold and rejected with its pathname for an explicit Cozy request.

## Simulation comparison

`visual_cross_profile_100k` constructs separate worlds from the same
inputs and seed 1234. One side uses Gold and German and the other Cozy
and English. Each tick compares applied commands, simulation including
RNG, changed world objects, economy and production totals. Every 5,000
ticks cycle zoom and UI scale, render the scene and a pan round trip,
compare with cold Cozy draws, compare complete checkpoints including
assignments, paths, cargo, opponents and military state, and require
byte-identical native saves. At tick 50,000 resume each side from the
other's bytes. Compare test-only per-side decision counts, intent,
search work and event histories, excluding elapsed CPU time. This
covers recorded decisions and state at checkpoints. It is not a trace
of every intermediate instruction.

The MISS200 timber control rewinds only the growth stage of a map tree
at (28,37) in two in-memory copies. Check its initial stage at tick 75
and changes at 76, 588 and 1100. Compare subsequent object changes and
production on every tick. The check covers the forest's actual fell
and haul activity without requiring a particular worker to cut this
specific tree. The ordinary launch and the paired screenshots use the
unmodified installed map.

| Run at 100,000 ticks | CRC32 of both encoded saves | Observer events | Activity |
| --- | --- | ---: | --- |
| Roman I timber | `65d8f0a4` | 2 | 12 trees felled, 36 boards sawn |
| AKARTE07 economy | `ebfa3606` | 12 | 24 boards sawn, construction and board use asserted |
| Der Ring, four players, exploration off | `16522e56` | 254 | Rival building counts 30, 32, 42 |

All three pairs passed. Event counts include the observer's economic
and military records. A check of byte equality precedes the digest.
These checksums describe specific private inputs and command fixtures.

## Pack checks

The synthetic admission tests cover empty and partial packs, malformed
TOML, unknown fields and schemas, duplicates, links, traversal, missing
files, non-PNG and invalid image data, size and run budgets, invalid
anchors and strip counts, alpha gaps, opaque black, signed hotspot
placement, all six granite amounts and fallback at zero. The installed
tests compare warm and fresh draws through both directions of all six
zoom steps, panning, full map-period wraps, changing UI scales, both
launcher languages and the non-Greenland control.

The first negative-fixture run caught a tree-only test using (0,0) for
a 57-pixel sprite. Corrected its valid case to use the real root hotspot.
An initial mountain view contained only untouched snow. Moved the camera
to the slope to exercise both materials. The granite-only test now
guards against indexing a strip with the one-based deposit amount.

A private granite-only smoke pack used a 192 × 18 horizontal strip of
six synthetic diamond markers with increasing width and one color per
cell. Its anchor was (16,16). The German Roman I launch showed the
third-cell color on two deposits (86 pixels in all) and the sixth-cell
color on two full deposits (314 pixels), leaving the second family
untouched. This test used the native debug executable and CPU fallback.
No marker or game capture is shipped.

## Test results and fixture coverage

* Formatting, strict Clippy and the debug suite passed. The ordinary
  suite ran 407 library tests, 34 binary tests and one routing test.
  The separate debug installation run returned 28 passes.
* The release run including ignored tests returned 515 library, 55 binary,
  28 installation and one independent routing pass. No existing Gold
  expectation changed. The installed-interface matrix returned 17 images
  per language. Sixteen pre-change German images were byte-identical.
  Only the intended 640 × 480 launcher preferences image changed. The
  separate English installation also passed the zoom and style check.
* Optional Roman IV traces actually used the private input, waterway
  and siege copies, with payload CRC32 `ab58276d`, `a9933438` and
  `8c2b15dd` respectively. The local SoundFont was available. Tests
  needing the separate defeat, occupation, stranded, dispatch, fortress,
  seafaring, expedition, service, archipelago, direct-route and trade
  copies did not exercise those optional branches. The parameterized
  graphical probes need explicit environment variables. A passing test
  count alone does not establish that they opened a window.
* The ordinary release suite returned the same 442 passes as debug.
  The final locked production build, launcher smoke and GL launch
  succeeded. Recapturing the launch pair from the final release produced
  the same PNG. The three 100,000-tick pairs also passed a second release
  run in isolation with identical CRCs, activity and observer counts.

## Headless stress and resume

Ran the [README verification sequence](../README.md#verify) including
the baseline, routing, replay, viewport, delivery, timber, economy and
campaign examples. The clock workload covered 1,163,520 ticks.
The standalone viewport example measured median CPU times of 0.60 ms
for the 256-wide pan with the map closed and 0.89 ms with the map open.
Use the paired physical results below for profile comparisons.

| Workload | Observed result |
| --- | --- |
| Maritime soak, ore route | 100,000 ticks, 9,600 ore, 4,080 coal, 480 boards, three simultaneous services |
| Maritime soak, inland orders and trade cycles | 100,000-tick inland run with 300 produced and 122 returned, all eight cycle tests passed |
| Clustered cancellation, congestion and repeated freight cuts | Passed. The dynamic grid covered 15 cuts over 44,010 ticks. |
| Linked mills | 100,000 ticks, 100 sites built, 1,211 peak workers, 1,104 staffed roads, 1,299 deliveries, 429 stored flour, no jobs stalled for 2,400 ticks at the endpoint |
| Free-game restore and Roman II session | 100,000 ticks each. Roman II ended in play with 27 ready rival sites and zero rejected commands. |
| Roman IV supply from tick 69972 | `S2_INPUT_TICKS=100000 S2_INPUT_TRACE=1` on `roman_iv_input_trace` passed. 28 cycles and 9,292 deliveries reported. |
| Roman IV maritime example from tick 112386 | 100,000 steps to 212386, 21 checkpoint restores matched. This particular save recorded no active legs. The separate synthetic maritime soaks exercised cargo. |

To repeat the last row use a private copy of the siege input as
`S2_MARITIME_SAVE` with `S2_MARITIME_TICKS=100000` and the release
`maritime` example. The local preflight and final SHA-256 checks covered
44 existing configuration, state and private save files. They matched.
No installation, user save, config, original art or screenshot was
added to the project.

## X270 physical protocol

ThinkPad X270 on AC, Core i5-6300U, 16 GB, Intel HD Graphics 520
(SKL GT2), accelerated Mesa 25.0.7, Debian 13 X11/Xfce at 1920 × 1080
and 60 Hz. The logical sizes below use the sharp viewport. The window
test needs the unobscured real display. Stop other benchmarks first.

```sh
export S2_PRESENT=gl S2_TIMING=1 S2_TRACE_CPU=1 S2_GPU_TIME=1
S2_GL_VERIFY=1 cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
bench() {
    S2_BENCH_SIZE="$1" S2_BENCH_VISUAL="$2" S2_CASES="$3" S2_ZOOMS="$4" S2_RATES="$5" S2_FRAMES="$6" \
      cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
}
for size in 854x480 800x600 1920x1080
do
    pair="gold cozy"
    if [ "$size" = 800x600 ]; then pair="cozy gold"; fi
    for style in $pair
    do
        bench "$size" "$style" fresh,pan 100,75,50,25,150,200 1 60
    done
done
for style in cozy gold
do
    bench 1920x1080 "$style" sweep 100 1 60
    bench 1920x1080 "$style" large 50,25 8 90
done
unset S2_GPU_TIME
export S2_PRESENT=cpu
for style in gold cozy
do
    bench 1920x1080 "$style" pan 100,50,25 1 60
done
```

The measured runs invoke the built release test executable directly.
Each row restores the same typed checkpoint before twelve warm-up
frames. **Fresh** is Roman I at tick 30. **Pan** moves seven display
pixels per frame across the 30,000-tick economy. **Sweep** cycles
75, 50, 25, 50, 75, 100% around the center of the same economy, including
the first cache misses. **Large** starts a synthetic grid after 40,000
ticks with more than 1,000 workers. Game time advances at the listed
rate with retained debt. Wall-clock pacing can change the number of
due ticks within a fixed frame count. Use the independent fixed-tick
replay checks above for determinism.

[Raw measurements](M017_1_RENDERING.csv) include frame percentiles,
mean thread CPU time for simulation and drawing per frame, GPU queries,
upload, submission wall time, process RSS, visible geometry, buffers,
cache estimates and debt. Upload is part of GPU time. Submission can
wait for swap. Do not add overlapping columns. Zoom switch times
include presentation. Warm switch means exclude the first six steps.
These short samples expose large differences and stalls. Both low
percentile FPS figures reduce to one worst frame for these sample
counts. Results are specific to this machine and run.

**Physical pixel readback passed.** The library harness opened 533 × 333,
971 × 797 and fullscreen 1920 × 1080 windows on Intel HD 520. For each
of seven logical modes plus the repeated Full HD fixture it compared
sharp, integer and stretch output for RGB, indexed, rotated indexed
and independent masked two-plane inputs. All 288 comparisons had zero
RGB mismatches against software scaling. These are synthetic inputs.
The scene gallery checks the native renderer separately. GL timers
cover the submitted commands and can be very short for shared-memory
uploads. They do not measure host-side driver copies or exclude stalls.

## Physical results

Each pair is **Gold / Cozy**. All 78 GL rows finished without simulation
debt. On the first Roman view both profiles stayed near 60 FPS even at
25% zoom. Moving across the developed economy costs more, particularly
when many sprites are visible at Full HD.

| Size | Scene | Zoom | FPS | Frame p95 ms | Draw CPU ms | GPU ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 854×480 | pan | 100% | 60.0 / 58.9 | 23.70 / 21.48 | 4.45 / 6.80 | 1.51 / 1.97 |
| 854×480 | pan | 50% | 60.0 / 60.0 | 18.16 / 23.06 | 4.20 / 6.01 | 1.54 / 2.04 |
| 854×480 | pan | 25% | 60.0 / 59.1 | 19.37 / 19.99 | 5.83 / 7.58 | 1.54 / 1.83 |
| 800×600 | pan | 100% | 57.6 / 60.0 | 27.43 / 21.72 | 6.03 / 5.47 | 1.42 / 1.71 |
| 800×600 | pan | 50% | 59.1 / 60.5 | 22.94 / 22.01 | 5.46 / 6.55 | 1.45 / 1.76 |
| 800×600 | pan | 25% | 59.2 / 56.3 | 18.58 / 35.24 | 6.75 / 8.90 | 1.38 / 1.73 |
| 1920×1080 | pan | 100% | 59.8 / 58.5 | 23.42 / 22.66 | 9.05 / 12.79 | 1.75 / 2.23 |
| 1920×1080 | pan | 50% | 59.0 / 52.6 | 36.27 / 26.35 | 10.47 / 14.31 | 1.65 / 2.01 |
| 1920×1080 | pan | 25% | 53.7 / 46.0 | 24.79 / 25.74 | 15.45 / 18.41 | 1.30 / 1.87 |
| 854×480 | fresh | 100% | 60.0 / 60.2 | 19.53 / 20.20 | 0.52 / 1.18 | 1.40 / 2.12 |
| 854×480 | fresh | 50% | 60.0 / 60.2 | 18.39 / 20.23 | 0.72 / 1.44 | 1.41 / 2.06 |
| 854×480 | fresh | 25% | 60.0 / 60.1 | 18.64 / 19.93 | 0.77 / 1.23 | 1.33 / 2.12 |
| 800×600 | fresh | 100% | 60.4 / 60.0 | 18.23 / 18.39 | 1.79 / 2.22 | 1.42 / 1.61 |
| 800×600 | fresh | 50% | 60.0 / 60.0 | 18.77 / 17.32 | 1.15 / 1.51 | 1.25 / 1.56 |
| 800×600 | fresh | 25% | 60.1 / 59.6 | 18.84 / 19.55 | 1.34 / 1.94 | 1.23 / 1.66 |
| 1920×1080 | fresh | 100% | 60.0 / 59.9 | 18.81 / 21.72 | 3.91 / 4.58 | 1.78 / 2.32 |
| 1920×1080 | fresh | 50% | 60.2 / 60.1 | 20.28 / 19.27 | 3.45 / 5.47 | 1.84 / 2.40 |
| 1920×1080 | fresh | 25% | 60.2 / 60.5 | 20.70 / 22.40 | 3.14 / 6.04 | 1.80 / 2.43 |
| 1920×1080 | large | 50% | 60.0 / 60.0 | 19.57 / 19.28 | 8.90 / 9.24 | 1.48 / 2.35 |
| 1920×1080 | large | 25% | 58.8 / 45.4 | 19.98 / 29.09 | 14.44 / 17.40 | 1.36 / 2.06 |
| 1920×1080 | sweep | 100% | 55.4 / 53.7 | 36.63 / 25.75 | 11.01 / 14.19 | 1.56 / 2.14 |

The sweep label is its starting zoom. At Full HD the first change from
100% to 75% took 66.25 / 71.76 ms including presentation. The final
54 changes averaged 15.12 / 15.60 ms. Inactive terrain and view caches
reached 8,929,592 / 15,150,392 bytes. This difference is exactly three
extra Full HD planes. The largest sampled process RSS was 202,080 /
211,608 KiB across all GL rows. This includes the host, driver and
other scene allocations. At 25% the Full HD pan counted 21,573 visible
tiles and 3,665 sprite draws for each profile. The large case had 1,049
workers and more than 6,000 draws at that zoom.

The eight Cozy load samples ranged from 2.34 to 10.15 ms, median
4.98 ms, including manifest, PNG decoding and compilation. File cache
state was uncontrolled. The largest per-row mean GL upload query was
0.098 / 0.235 ms. The [byte budget](M017_1_VISUAL_ARCHITECTURE.md#choice-and-scope)
still doubles for active replacement scenes. Even when the GPU is
quick, compositing, moving the cached planes and drawing more visible
objects cost CPU time. The frame data does not isolate a single
responsible routine.

With OpenGL disabled the physical X11 MIT-SHM fallback also ran without
retained debt. These Full HD pan results include CPU palette resolution
and output.

| Zoom | FPS G / C | Frame p95 ms G / C | Resolve and scale median ms G / C |
| --- | ---: | ---: | ---: |
| 100% | 49.81 / 46.69 | 26.48 / 24.98 | 2.12 / 3.82 |
| 50% | 45.20 / 43.57 | 28.29 / 26.87 | 2.22 / 3.73 |
| 25% | 36.58 / 32.32 | 40.03 / 38.68 | 2.15 / 3.27 |

These measurements establish a baseline. They do not establish a
steady 60 FPS for every camera. Investigate the extra per-frame plane
copies and overdraw at wide zoom before expanding the color format.
Preserve the indexed path, controls and full replay checks. Subjective
acceptance of the mixed art, and a tick-locked DOS raster comparison,
remain open.

## M017.1b · Full-color follow-up

The sections above record the restricted baseline. The new comparison
keeps the previous release test binary, renderer, manifest and three
prototype PNGs together outside the checkout. Use the same
[scene driver](../examples/visual_matrix.rs) with each renderer.
Pointing the new renderer at the original pack checks compatibility
but cannot reproduce the old scaling, lighting and mask code.

### Where detail was lost

The selected file was `vegetation/sakura.png`, a single 54 × 57 image
at anchor (25,53). The 1254 × 1254 RGBA master was never opened by the
old runtime. Both reductions below start from the same independent master
identified in the [artist guide](M017_1_COZY_PROFILE.md#templates-and-origin).
The box, threshold and palette stages were exported independently.
Keep the operations together when reproducing the last row. Writing an
8-bit intermediate before applying the threshold changes the boundary.

```sh
convert "$master" -filter box -resize '54x57!' -channel A -threshold '52%' +channel +dither -colors 20 -strip "$work/old.png"
compare -metric AE visuals/cozy/vegetation/sakura.png "$work/old.png" null:
```

This comparison returned **zero different pixels**. Counts refer to
distinct RGB triples among nonzero-alpha samples and to pixels with
alpha strictly between zero and 255. The straight-color diagnostic
exports of premultiplied levels undo premultiplication with rounding.

| Stage | Size | Visible RGB | Partial samples |
| --- | --- | ---: | ---: |
| Master and decoded master | 1254 × 1254 | 82,118 | 881,794 |
| Box reduction | 54 × 57 | 1,691 | 1,848 |
| Threshold at 52% | 54 × 57 | 1,451 | 0 |
| Restricted input after quantization | 54 × 57 | 15 | 0 |
| New first standing cell including margins | 256 × 288 | 12,662 | 32,906 |
| Runtime 25% | 16 × 18 | 156 | 161 |
| Runtime 50% | 32 × 36 | 540 | 586 |
| Runtime 75% | 48 × 54 | 1,126 | 1,275 |
| Runtime 100% | 64 × 72 | 1,818 | 2,199 |
| Runtime 150% | 96 × 108 | 3,498 | 4,856 |
| Runtime 200% | 128 × 144 | 5,035 | 8,442 |

The source contains all 256 alpha values. Decoding the master, writing
RGBA and decoding it again preserved every component. A separate direct
master import with `size = [54,57]` checked the untouched logical anchor
and the 108 × 114 representation at 200%. The shipped animated strip
uses surrounding space for motion and shadows. Its less peach-colored
highlights are an intentional art choice.

| Boundary | Restricted behavior | Full-color check |
| --- | --- | --- |
| PNG and conversion | The PNG already had hard edges. Exact palette interning preserved its 15 colors. The 127-entry limit rejected richer packs instead of silently quantizing them. | Independent RGB, RGBA and expanded palettes. Synthetic graded colors, opaque black, every 8-bit alpha multiplication and a hidden red sample beside blue exercise rounding and fringes. |
| Light and shadow | Seven grass colors and six dry swatches passed through thirteen discrete brightness levels. A destination mask selected a fixed tint once. Trees used a mismatched installed shadow. | The two-row grass and margin files each contain 3,212 colors, sand 2,680. Continuous integer light and a separate configurable tint apply in the painter. The tree has its own translucent cast shadow. |
| Terrain | Fixed native texel steps, discrete shade lookup and edge stamps could expose a face or a row of repeated pixels. | The same geometry samples a zoom-specific, wrapped texture. A first attempt using half-weight edge wedges produced clear sawteeth in the MISS203 inlet. Shared corner weights on painted faces and installed masks at water removed those wedges. |
| Sprites | One frame selected for every phase. Skipped transparent runs retained no fractional silhouette. The enlarged sprite repeated already reduced samples. | Both variants use eight distinct mature cells at every zoom. The visible crown is about 54 logical pixels wide. Animation changes the boughs and blossoms, with fixed roots. A separate test checks player dye, clipping and opacity. |
| Output | Palette cycling affected installed indices only. Enlarging the finished desktop added no sprite detail. | Camera zoom chooses a source level before UI and host scaling. Integer GPU and CPU blending use the same sample center. Very small projections still lose subpixel branches. |

### Matched captures

Set the installation and temporary directories as in [Reproduction](#reproduction).
Create empty level and UI directories. The optional master test accepts
a directory containing `master.png` and creates a new `decoded.png`.
The gallery example requires an unused output path. Never add native
images, saves or the recording to the project.

```sh
mkdir "$work/levels" "$work/ui" "$work/source"
cp "$master" "$work/source/master.png"
S2_VISUAL_LEVELS="$work/levels" S2_VISUAL_MASTER_DIR="$work/source" S2_UI_FRAMES="$work/ui" \
    cargo test --release --locked --lib visual_ -- --ignored --nocapture
S2_VISUAL_MOTION=1 cargo run --release --locked --example visual_matrix -- "$work/full"
ffmpeg -framerate 24 -i "$work/full/move-%03d.ppm" -an -crf 12 -pix_fmt yuv420p -movflags +faststart "$work/animation.mp4"
```

All six views use 854 × 480, German UI, seed 1234 and palette rotation
zero for the static captures. Compare Gold, the restricted build and the
full-color build at 25, 50, 75, 100, 150 and 200%. Every one of the
36 original-versus-current Gold PPM pairs matched byte for byte.

| View | Center | Scenario |
| --- | --- | --- |
| Starting camp | (33,39) | MISS200, Roman I mission with diary dismissed, tick 30 |
| Dense grove | (91,54) | MISS203, tick 30 |
| Forest edge | (105,66) | MISS203, tick 30 |
| Individual tree | (29,107) | MISS203, tick 30 |
| Coastal inlet | (38,44) | MISS203, tick 30 |
| Industry | (9,51) | AKARTE07 scheduled economy, tick 30,000 |

The MISS203 views use an ordinary settlement on the installed map to
keep the distant forest visible without campaign fog. The movie uses
144 consecutive native frames at 24 fps with 8 simulation steps per
second, 200% camera zoom and 80 frames of westward scrolling. It is
an offline render of a running replay with no audio. Use the separate
X11 sessions for interactive timing.

Across the full 854 × 480 scene, including unchanged Gold art, the
starting view at 100% contains 218 distinct RGB values in Gold, 396 in
restricted Cozy and 46,038 in the full-color build. The individual tree
view at 200% has 210, 313 and 43,706 respectively. These counts include
terrain and lighting. They measure diversity, not fidelity.

The first release run exposed an invalid seventh granite amount reaching
a six-cell strip, plus a density test with a 64-pixel cell anchored above
the allowed bottom margin. The adapter now validates amounts before
zero-based selection and uses checked lookup. The fixture has a valid
anchor. The negative bounds test remains.

### Regression evidence

* The release run including ignored tests returned 519 library, 55 binary,
  28 installation and one independent routing pass. Optional fixture
  availability is the same as in M017.1. A separate run supplied both
  visual export directories and the 1254 × 1254 master. All five visual
  tests passed. All 48 exported mature levels and the decoded master
  matched between debug and release.
* The three 100,000-tick pairs passed twice with the exact CRCs, activity
  and event counts in [Simulation comparison](#simulation-comparison).
  The cross-load at 50,000 and the comparisons of current simulation
  state, RNG, saves, observer results, cold and panned draws still apply.
  No modification to simulation, save encoding, AI or replay was needed.
* All 72 static PPMs from the current capture driver also matched a
  second run linked to the final release test build. The six new PNGs
  regenerated byte for byte. All ten earlier Gold gallery frames, the
  pre-change VGA camp and the M017.1 German and English interface
  matrices matched. The added style selector still distinguishes
  launcher preferences from the earlier pre-extension baseline.
* Repeated the ordinary launcher workflow and GL, CPU, English and private
  Roman IV smoke tests in isolated X11 sessions. Also launched with the
  unmodified restricted manifest and images. A separate `--visual-pack`
  with a full master and logical size passed admission. The implicit
  default, explicit Gold, Cozy and master-only selections all produced
  the same `--inspect 33 38` output. No private captures are shipped.
* Repeated the standard headless examples, 100,000-tick seaborne ore
  and inland orders tests, trade cycles, congestion, repeated freight
  cuts, linked mills, free-game continuation and Roman II session.
  The mills finished at 1,299 deliveries, 429 flour stored, 1,211 peak
  workers and zero jobs stalled at the 2,400-tick cutoff. Roman II
  ended in play with 27 ready rival sites and no rejected commands.
* Formatting and strict all-target Clippy passed after correcting two
  generator lints. Both ordinary debug and ordinary release ran 409
  library tests, 34 binary tests and one routing test. The separate
  debug installation suite returned 28 passes. The locked production
  build and final CPU Gold and OpenGL Cozy native launches succeeded.
* Physical Intel HD 520 readback passed all 288 software comparisons
  across three window sizes, eight logical cases, three scaling modes
  and four input modes. The layered case now covers all alpha values
  over a rotated palette. It exercises the real fragment program and
  GPU upload using synthetic pixels. Native scene comparisons exercise
  the painter separately. No Gold image digest was updated.
* SHA-256 checks matched all 44 original private save, configuration
  and state files. Temporary XDG roots isolated the test launches.

### X270 matched performance

[141 OpenGL samples](M017_1B_RENDERING.csv) and [nine CPU fallback
samples](M017_1B_CPU.csv) use the [physical protocol](#x270-physical-protocol)
above. The previous binary ran from a separate working directory containing
its own old pack. Both executables ran directly after all compilation,
soaks and other tests finished. No compiler or stress run accompanied
the measurements. Desktop activity was uncontrolled. The display was
1920 × 1080 at 60 Hz on AC, Mesa Intel HD 520. Short samples are sensitive
to scheduling, power and other activity. Use the same-session controls
alongside the historical measurements.

The GL file labels previous Gold as `before`, current Gold as `gold`,
previous Cozy as `restricted` and current Cozy as `cozy`. Use the earlier
`bench` arguments with these changes.

* At each logical size run fresh and pan for 60 measured frames per zoom
  at 1×. Order is current Gold, restricted, full color at 854 × 480.
  Reverse at 800 × 600. At Full HD start with previous Gold, then current
  Gold, full color and restricted. Run both sweep and large in restricted,
  full-color, Gold order. Large uses 90 frames at 8× and 1,049 workers.
* For X11 MIT-SHM disable GPU timers. Run current Gold, full color,
  restricted at 100, 50 and 25% pan. The separate CPU CSV records
  frame timing, resident memory and median draw, resolve and submit time.
* In the second GL pass (`reverse`) run only the Full HD 1× pan for
  60 frames each at 100, 50 and 25%, restricted, full color, current
  Gold, previous Gold. Each case restores its own starting checkpoint.
  Each zoom uses 12 warm-up frames. Simulation time continues while
  drawing, so fixed frame counts can include different tick counts.
  The fixed-tick captures above provide the pixel comparisons.

Each cell below gives **current Gold / restricted Cozy / full-color
Cozy** for the first pass. Frame p95 and CPU and GPU times are ms.
The last two columns are per-frame means. Timings overlap.

| Logical size | Scene | Zoom | FPS | Frame p95 | Draw CPU | GPU |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 854×480 | pan | 100% | 59.16 / 60.05 / 59.88 | 24.11 / 20.57 / 21.68 | 4.35 / 5.98 / 7.69 | 1.40 / 1.88 / 2.23 |
| 854×480 | pan | 25% | 56.83 / 60.02 / 49.35 | 30.02 / 23.25 / 32.46 | 6.46 / 7.82 / 10.79 | 1.42 / 1.83 / 2.13 |
| 800×600 | pan | 100% | 60.01 / 56.77 / 44.20 | 18.70 / 30.73 / 32.87 | 4.90 / 8.77 / 10.32 | 1.38 / 1.61 / 2.00 |
| 800×600 | pan | 25% | 57.86 / 49.73 / 56.95 | 20.27 / 30.67 / 26.79 | 7.41 / 9.96 / 10.46 | 1.22 / 1.53 / 1.87 |
| 1920×1080 | pan | 100% | 46.44 / 38.42 / 24.90 | 30.18 / 34.83 / 50.88 | 12.15 / 16.66 / 22.55 | 1.53 / 2.19 / 3.94 |
| 1920×1080 | pan | 50% | 57.00 / 31.01 / 25.60 | 27.14 / 50.89 / 56.44 | 11.90 / 19.90 / 22.92 | 1.51 / 2.12 / 3.57 |
| 1920×1080 | pan | 25% | 32.60 / 24.09 / 18.67 | 43.35 / 62.36 / 69.41 | 22.61 / 28.49 / 34.46 | 1.51 / 2.10 / 3.71 |
| 1920×1080 | fresh | 100% | 59.85 / 59.12 / 39.05 | 20.10 / 20.90 / 33.53 | 3.34 / 5.35 / 9.78 | 1.92 / 2.37 / 4.01 |
| 1920×1080 | fresh | 50% | 60.04 / 58.52 / 38.32 | 17.68 / 26.28 / 38.00 | 3.44 / 5.40 / 9.46 | 1.79 / 2.33 / 3.86 |
| 1920×1080 | fresh | 25% | 59.98 / 58.60 / 37.49 | 20.81 / 29.29 / 36.74 | 3.22 / 5.89 / 10.03 | 1.66 / 2.46 / 3.99 |
| 1920×1080 | large | 50% | 56.22 / 34.43 / 25.59 | 25.14 / 44.16 / 50.65 | 9.67 / 14.87 / 21.32 | 1.60 / 2.16 / 3.74 |
| 1920×1080 | large | 25% | 27.62 / 23.72 / 20.36 | 66.29 / 64.03 / 67.17 | 24.13 / 26.27 / 33.61 | 1.55 / 2.19 / 3.81 |
| 1920×1080 | sweep | 100% | 43.09 / 33.33 / 20.60 | 52.54 / 71.77 / 85.66 | 15.41 / 19.76 / 24.46 | 1.51 / 2.21 / 3.76 |

The reverse pass confirms a real wide-view cost even with variable
host load. Previous Gold also moved from 45.35 to 59.72 FPS between
100% runs. The previous 58.5 FPS Cozy result cannot serve as a
same-session control.

| Full HD pan | Previous Gold | Current Gold | Restricted Cozy | Full color |
| --- | ---: | ---: | ---: | ---: |
| 100%, reversed | 59.72 | 49.29 | 37.19 | 34.10 |
| 50%, reversed | 60.59 | 53.02 | 45.17 | 34.20 |
| 25%, reversed | 47.95 | 49.12 | 37.35 | 26.79 |

Full HD pan at 100% in the main pass added 5.89 ms draw CPU and
1.75 ms GPU time relative to restricted Cozy. Mean submission time
rose from 3.58 to 7.83 ms. The full-color upload timer recorded
1.34 ms. GPU queries include upload and can omit driver-side copies.
A cold switch into 75% took 97.55 / 102.37 / 192.98 ms. Warm switches
averaged 19.21 / 25.93 / 36.23 ms. Only the 8× large run at 25%
accumulated temporary debt, two frames peaking at two ticks in
restricted Cozy and one frame at three ticks in full color. Every
measured run finished with zero debt.

Peak process RSS across the GL matrix was 202,764 / 211,880 / 263,284
KiB. At 1080p the active buffer difference between the two Cozy versions
is 24,883,200 bytes. Three inactive zoom images account for another
18,662,400 bytes. The full-color sweep reached 33,812,792 bytes of
view caches including geometry. The nine Cozy loads per version,
including CPU runs, had medians of 5.63 and 376.05 ms. The full-color
range was 291.95 to 569.93 ms. Precompilation trades startup time and
bounded memory for direct access to all six scales. The three
CPU-fallback Full HD pan results for full color were 21.63, 17.56 and
17.35 FPS at 100, 50 and 25%. Median CPU resolve and scale time alone
was 9.91, 11.06 and 8.30 ms.

**Remaining limitation.** Full-color Full HD panning still falls short
of a consistent 60 FPS. For the measured hardware, 854 × 480 with sharp
presentation remains a practical starting point. The current design
saves two viewport copies while moving and preserves ordered alpha
composition. Uploading both dense planes, shifting terrain, sampling
mixed faces and redrawing visible sprites remain costly. Investigate
retaining terrain on the GPU and uploading changed regions alongside
an ordered sprite batch. Measure a matching CPU path before expanding
coverage to additional materials.

## Greenland material audit

The full-color measurements above precede the meadow refinement. This
section records the subsequent artwork and mapping checks on the same
base revision. Counted the low six bits of **both** lower and right
planes of each installed German campaign map. Values are faces, including
faces outside the opening view. IDs in the header are hexadecimal.

| WLD | Set | 00 | 04 | 07 | 08 | 09 | 0A | 0E | 0F |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| MISS200 | Greenland | 358 | 226 | 555 | 558 | 129 | 10 | 434 | 83 |
| MISS201 | Greenland | 659 | 1587 | 52 | 1289 | 1201 | 209 | 751 | 32 |
| MISS202 | Greenland | 2373 | 1778 | 1549 | 3898 | 1280 | 15 | 1770 | 851 |
| MISS203 | Greenland | 1310 | 2061 | 131 | 4256 | 1437 | 4 | 1523 | 828 |
| MISS204 | Wasteland | 1676 | 2203 | 518 | 3222 | 1176 | 2098 | 1514 | 6 |
| MISS205 | Greenland | 3239 | 2086 | 1783 | 4966 | 4217 | 319 | 1672 | 527 |
| MISS206 | Greenland | 2107 | 1047 | 880 | 1684 | 4736 | 208 | 1592 | 131 |
| MISS207 | Greenland | 2724 | 2925 | 1231 | 295 | 8092 | 8 | 2619 | 68 |
| MISS208 | Wasteland | 1006 | 777 | 700 | 1762 | 2225 | 0 | 1483 | 236 |
| MISS209 | Greenland | 1303 | 435 | 615 | 5497 | 5568 | 40 | 837 | 254 |

A separate header and two-plane scan of ordinary, unshifted German WLDs
found 35 Greenland, seven Wasteland and six Winterland examples. This
is a file census, separate from full map validation. Winterland examples
include GREEN.WLD and NASIA.WLD. No Roman chapter uses that set.

| Binding | Finding and disposition |
| --- | --- |
| Greenland 08, 09, 0A, 0F | One accidental family lookup concealed three alternatives, including the flowers. Resolve each independently, including mixed orientations at one node. The four names in the [guide](M017_1_COZY_PROFILE.md) describe the new art. |
| Greenland 00, 0E | Both had individual slots. Savannah explicitly reused the old grass image, now unique to Savannah. Steppe keeps its own margin image. |
| Greenland 04, 07 | The installed renderer intentionally reuses the texture page record. Cozy had only one slot. Two separately declared roles now choose the same image and share its cache until an artist changes either declaration. |
| Greenland 01–03, 05–06, 0B–0D, 10–16 | No override. Installed terrain lookup retains the individual records, including mountain, water-like and lava variants with similar gameplay kinds. |
| Wasteland and Winterland 00–16 | Both sets bypass the Greenland pack entirely. No Cozy family mapping was collapsing these records. The installed set-specific page, orientation UVs, lights and edge permissions still apply. New artwork for these sets remains open. |

The old `greenland.meadow` key is accepted for the first meadow.
A missing binding is a per-face fallback. The synthetic RGB mapping
test supplies different pictures for all eight slots, checks the other
IDs, exercises a partial pack and rejects ambiguous or invalid references.
The Roman I regression renders each disputed face twice, switching only
that face to 08 in an in-memory control. It compares neighboring terrain
classes, fertility, site permissions and all movement edges. The original
map and independent decorations remain untouched.

### Botanical detail and sampling

Kept the original gain, elevation and zoom arithmetic. Checked the PNGs,
the six level sizes, the compiled native fields and native rendered
mixed terrain. A one-source-pixel mark in a double-density image has
25% weight at 100%, 6.25% at 50% and 1.5625% at 25% when fully inside
a sampling box. At 75% the ratio is fractional and the result depends
on alignment. Distinct placements in two equally weighted variant
rows can halve that contrast again. Linear lighting shifts channels
at the sampled point. It does not spread a mark into adjacent points.
The final alpha operation is per pixel. The host can still enlarge the
whole logical desktop after the native frame has been rendered.

In the first pass, the quiet meadows lost individual blades at normal
zoom and six bouquet shapes recurred too often. Retained the underlying
colors, soft material transitions and individual flower designs. Placed
paired strokes on whole native pixels with finer edges at double density.
Kept the same positions across both grass rows for those details.
Changed clover spacing and silhouettes, curved the seed heads, varied
the tuft heights, expanded to fifteen bouquet shapes and reduced the
number of flower groups from 225 to 185 on the larger tile. A separate
coverage layer keeps them crisp over mixed grass. No runtime scattering,
sharpening filter, new material pass or extra simulation work. Deliberate
area reduction still merges the smallest stems at overview zoom.
The final pack decodes 6,901,760 source pixels including sprite sheets.

The private review includes a scene selector, a paired Roman I detail
pass, an earlier comparison showing the mapping repair, enlarged crops,
source and runtime swatches, and 3 × 3 repeats. The extra controls are
independently generated 128 × 128 test landscapes, separate from the
installed campaign files. Center the 854 × 480 camera at (127,127) at
tick 30. Use raw 08, 09, 0A or 0F on both planes for a uniform field.
The junction has spring and lush above summer and flowers. The rolling
field uses varying elevation and vertex light. Camera centering at the
wrap exposes seams through the center. The real Roman I and IV views,
industry and campaign checks still use the original installed maps.

### Refinement checks

* `cargo fmt --check`, `cargo fmt --all --check` and
  `cargo clippy --all-targets --locked -- -D warnings` passed. Ordinary
  `cargo test --locked` and `cargo test --release --locked` each passed
  410 library, 34 binary and one routing test. The separate debug
  installation run passed all 28. With installed fixtures
  `cargo test --release --locked -- --include-ignored --nocapture`
  passed 521 library, 55 binary, 28 installation and one routing test.
  The earlier optional extended soaks and private master checks are
  reported above.
* Ran the six release visual tests separately with `S2_UI_FRAMES`
  and `S2_VISUAL_LEVELS` pointing to fresh private directories.
  Compared 48 sprite exports and eight terrain exports from the debug
  and release binaries byte for byte. All seven active terrain sheets
  regenerated exactly from the [artist commands](M017_1_COZY_PROFILE.md#templates-and-origin).
  The 100,000-tick continuation CRCs were again `65d8f0a4`, `ebfa3606`
  and `16522e56`. The private siege matched through tick 112755.
* Repeated the six campaign and settlement scenes plus six control
  landscapes at all six zooms. Both profile reruns matched for all 144
  frames. All 72 Gold views matched the previous executable. The
  separate ten Gold gallery frames also matched. Captured a six-second
  silent sequence at 24 frames per second with the same input camera
  travel and 8 Hz simulation. Kept all captures outside Git.
* `cargo build --release --locked` succeeded. Started the release
  executable under isolated X11 sessions with the German launcher,
  CPU Gold, GL Cozy and English Cozy. Verified the launcher choice,
  diary, Roman I camp, zoom, scroll and settings. The unqualified,
  explicit Gold and Cozy `--inspect 33 38` results still match.
  All 44 tracked private input checksums remained unchanged.

### Meadow performance on the physical X270

[All 189 measurements](M017_1B_MEADOWS.csv) include frame p50, p95,
p99 and worst frame, CPU cost, GPU and upload time, memory and simulation
debt. Repeated the physical Intel HD 520 readback check with all 288
comparisons passing. The display was the 1920 × 1080 internal panel at
60 Hz. Each desktop ran fullscreen via OpenGL with swap interval one.
Builds, test runs and capture work finished before measurement. The
desktop remained live. These short runs include scheduling variability.

Use the [same benchmark harness](#x270-matched-performance) and
`S2_FRAMES=60`. Run each case separately. At 854 × 480 use Gold,
restricted Cozy and revised Cozy in order. At 800 × 600 start with revised
Cozy and at Full HD start with restricted Cozy, rotating the same order.

* **pan** uses the developed economy at tick 30,000, seven screen pixels
  of horizontal motion per frame and rate 1.
* **field** uses the `fresh` benchmark at rate 1 in an isolated test
  directory with a synthetic 128 × 128 flat map in the first chapter slot,
  start (64,64), elevation 10, light 64 and both planes 0x0F. The visible
  opening settlement measures steady rendering on continuous flower
  ground. Fog still limits the visible area at low zoom. Leave the
  installation untouched.
* **sweep** enters at 100% and rapidly cycles zooms at rate 1.
* **large** uses the 40,000-tick mill grid with over 1,000 workers at
  rate 8. For the three fixed zoom cases use
  `S2_ZOOMS=100,75,50,25,150,200` and set `S2_RATES` as above.

Each cell lists **Gold / restricted M017.1 Cozy / revised Cozy**.
Time is in milliseconds per frame. Sweep zoom is the initial zoom.

| Desktop | Case | Zoom | FPS | Frame p95 | Draw CPU |
| --- | --- | --- | --- | --- | --- |
| 854x480 | pan | 100% | 60.03 / 59.10 / 59.40 | 20.70 / 21.25 / 22.18 | 5.21 / 6.73 / 9.41 |
| 854x480 | pan | 25% | 60.15 / 60.01 / 58.16 | 21.46 / 21.09 / 22.34 | 7.22 / 9.47 / 9.66 |
| 800x600 | pan | 100% | 60.01 / 60.05 / 56.71 | 20.57 / 22.90 / 24.29 | 6.02 / 7.34 / 11.67 |
| 800x600 | pan | 25% | 60.82 / 58.64 / 57.88 | 19.37 / 21.57 / 23.44 | 8.98 / 8.81 / 11.61 |
| 1920x1080 | pan | 100% | 48.93 / 51.70 / 27.76 | 28.39 / 23.96 / 44.86 | 12.19 / 14.97 / 23.53 |
| 1920x1080 | pan | 50% | 52.42 / 31.96 / 28.78 | 27.79 / 38.66 / 42.04 | 11.35 / 20.82 / 25.25 |
| 1920x1080 | pan | 25% | 33.95 / 29.72 / 25.92 | 43.76 / 45.89 / 54.92 | 23.62 / 26.82 / 30.17 |
| 854x480 | field | 100% | 60.04 / 59.89 / 59.90 | 19.63 / 18.22 / 22.26 | 0.79 / 1.30 / 2.16 |
| 800x600 | field | 100% | 59.26 / 60.00 / 60.23 | 20.03 / 22.66 / 19.90 | 1.85 / 2.06 / 4.55 |
| 1920x1080 | field | 100% | 60.02 / 59.79 / 39.18 | 19.54 / 18.94 / 41.38 | 3.49 / 5.77 / 8.04 |
| 1920x1080 | field | 50% | 59.91 / 59.94 / 52.15 | 19.51 / 18.53 / 26.76 | 3.85 / 5.83 / 9.23 |
| 1920x1080 | field | 25% | 60.24 / 60.73 / 45.64 | 20.64 / 23.55 / 30.74 | 3.29 / 5.75 / 9.71 |
| 854x480 | large | 100% | 60.22 / 60.02 / 59.97 | 21.08 / 20.30 / 19.36 | 4.62 / 4.45 / 5.80 |
| 800x600 | large | 100% | 59.63 / 58.93 / 55.04 | 20.61 / 26.66 / 28.89 | 4.79 / 5.18 / 7.23 |
| 1920x1080 | large | 100% | 56.20 / 55.41 / 30.90 | 24.89 / 24.96 / 43.07 | 9.41 / 11.69 / 19.19 |
| 1920x1080 | large | 50% | 50.20 / 39.91 / 32.07 | 29.08 / 34.56 / 44.15 | 12.11 / 14.19 / 19.76 |
| 1920x1080 | large | 25% | 38.04 / 22.18 / 19.17 | 34.01 / 60.25 / 70.20 | 20.86 / 29.45 / 33.69 |
| 854x480 | sweep | 100% | 60.01 / 58.87 / 53.62 | 26.88 / 30.91 / 21.16 | 5.85 / 7.68 / 9.43 |
| 800x600 | sweep | 100% | 57.17 / 55.42 / 56.06 | 35.80 / 31.12 / 29.82 | 7.13 / 9.43 / 8.99 |
| 1920x1080 | sweep | 100% | 51.50 / 48.13 / 25.86 | 37.91 / 38.92 / 55.24 | 13.71 / 15.98 / 25.68 |

The Full HD repeat (`reverse`) ran Gold, revised, prior and restricted
at 100%, 50% and 25%. A final field repeat (`fieldcheck`) ran prior
then revised. Here **prior** uses the same full-color executable and
the blended four-material art from immediately before the fine-detail
pass. It isolates the image changes from the earlier renderer change.

| Full HD | Prior FPS | Revised FPS | Prior draw CPU ms | Revised draw CPU ms |
| --- | ---: | ---: | ---: | ---: |
| Pan 100% | 29.50 | 30.40 | 22.57 | 22.86 |
| Pan 50% | 28.91 | 28.42 | 23.64 | 25.55 |
| Pan 25% | 23.66 | 25.41 | 33.35 | 30.50 |
| Field 100% | 45.00 | 47.04 | 8.57 | 9.31 |
| Field 50% | 50.17 | 49.85 | 9.48 | 9.41 |
| Field 25% | 46.70 | 47.93 | 9.68 | 9.47 |

The botanical pass left the layer count and memory budget unchanged.
There was no consistent change in throughput in the repeat. Full HD
panning remains expensive compared with restricted Cozy. In the 25%
primary pan, CPU drawing took 30.17 ms versus 26.82 ms in restricted
Cozy and 23.62 ms in Gold. The worst revised workload was the 25%
Full HD mill grid at 19.17 FPS. The Full HD sweep took 271.63 ms on
the first switch and averaged 28.40 ms on warm switches. Limitations
remain visible at low zoom and on first use of a large field.

Maximum observed RSS was 204,124 KiB for Gold, 212,424 for restricted
Cozy and 284,216 for revised Cozy. Across fourteen revised loads the
median pack preparation time was 1.33 seconds. This is a startup cost.
Cached terrain images include the plants. Temporary simulation debt
peaked at two ticks in revised Cozy and one in each other main profile.
All 189 samples finished with zero debt.

## M017.1b review · 27 December 2026

* Downsampling a red team-marked pixel beside an unmarked green pixel
  used to dye the average. That retained red and darkened green when the
  owner was blue. Filtering team coverage and unmarked RGB separately
  now gives blue and green with no red. The regression also checks the
  original unowned color, fractional opacity and a fully green result
  at the rounding boundary.
* The minimap now marks its indexed rows and outline as covered. With
  installed swatches the test checks a prepainted world, a cached redraw
  on a scaled interface and pixels just outside the picture.
* Underlay names now use the same schema-1 alias as resource declarations.
  The loader rejects using a standalone flower meadow as another
  material's base. This closes a path around the face-local flower
  checks. The regression covers both declaration orders. On the installed
  Roman I map the lower and right flower controls still pass above and
  left of the headquarters.

Repeated the standard checks. Formatting and strict Clippy
passed. Debug and release each passed 446 ordinary tests. The debug
installation run passed 28. With installed data, the optional private
master and the Roman IV inputs described above, the release run including
ignored tests passed 522 library, 55 binary, 28 installation and one
routing test. The three paired 100,000-tick continuations reproduced
the refinement CRCs.

Rebuilt the native release executable and checked Roman I at 854 × 480
on isolated X11 displays with CPU Gold and OpenGL Cozy. The default,
Gold and Cozy inspection outputs matched at (33,38). The six scenes
at all six zooms and both profiles matched the pre-review frames byte
for byte. All 144 motion frames, nine generated terrain images and
three compiled tree sheets also matched. The separate OpenGL readback
test matched CPU output in all 288 comparisons on Xvfb with llvmpipe
and `XMODIFIERS=@im=none`. The physical GPU performance figures above
are from the earlier X270 runs.
