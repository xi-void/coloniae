# M015.5 · Interface verification

26–27 December 2026 · ThinkPad X270 · M015 base `0e3f89c` on main

See [how it works](M015_5_INTERFACE.md), [language profiles](LOCALIZATION.md),
[source evidence](ARCHAEOLOGY.md#m0155--edition-and-desktop-evidence) and
[deliberate differences](DEVIATIONS.md#m0155--interface-size-and-translation).
The native release binary is `target/release/settlers2-rs`. See the
[final M015.5 review](M015_5_PATHFINDING_AUDIT.md#acceptance-review) for
the subsequent worker and fullscreen checks. The next AI milestone is
outside this review.

The local x86-64 Linux release is 7,817,256 bytes, SHA-256
`0346a34ef44b322af194e1482b2519a439fa1aa66011d0731c2caa741e5e851b`.
This identifies the build before the [fullscreen follow-up](M015_5_FRAME_PACING.md).
Rebuilding in a different
directory or with a different compiler can change that value.

```sh
target/release/settlers2-rs --data "$HOME/Games/settlers2" --windowed --resolution 854x480
target/release/settlers2-rs --data "$HOME/Games/siedler2" --fullscreen --resolution 1920x1080
```

## Reproducing the checks

Use disposable copies of the three named saves and isolated host directories.
Keep the installed game roots read-only and use separate copies for DOSBox.
No reference pixels, archives or snapshots are in the repository.

```sh
export S2_DATA="$HOME/Games/siedler2"
export S2_DATA_EN="$HOME/Games/settlers2"
export S2_SOUNDFONT="$HOME/.config/dosbox/soundfonts/SC-55.sf2"
private=$(mktemp -d)
export XDG_CONFIG_HOME="$private/config" XDG_STATE_HOME="$private/state"
export S2_INPUT_SAVE="$private/slot-4.s2rs"
export S2_WATER_SAVE="$private/slot-6.s2rs"
export S2_SIEGE_SAVE="$private/slot-7.s2rs"
# Put private working copies in those three locations before running these checks.
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --release --locked
cargo test --release --locked -- --include-ignored --nocapture
cargo test --locked --lib catalog_consistency
for root in "$S2_DATA" "$S2_DATA_EN"
do
  S2_DATA="$root" S2_UI_FRAMES="$(mktemp -d)" cargo test --release --locked --lib \
    render::interface::acceptance -- --ignored --test-threads=1 --nocapture
done
export S2_DATA="$S2_DATA_EN" S2_DATA_DE="$private/unavailable"
cargo test --release --locked --test installation installed_maps_and_terrain_pages -- --ignored --nocapture
cargo test --locked --test installation -- --ignored --test-threads=1 \
  redo_and_wrap_reproduce_scene installed_road_preview_split hq_inventory_matches_source \
  miss200_wreck_uses_original roman_one_reaches_the_gate logical_modes_show_real \
  all_game_desktops_keep_ui live_frames_match_fresh
cargo test --release --locked --lib -- --ignored installed_interface_matrix installed_menu_roman_keyboard \
  settings_fit_each installed_soldier_uniforms installed_hull_script installed_catapult_has \
  installed_swatches installed_road_markers military_row_uses first_chapter_stock
cargo test --release --locked --bin settlers2-rs -- --ignored audio::mixer::installed_ \
  all_playback_rates playback_changes_keep manual_slots_and_repeating
cargo build --release --locked
```

The general historical installed suite includes German text and DOS
fingerprints and German filenames. Use the independent English selections
above. The map test opens ten Roman scripts and nine world entries, loads all
three terrain sets and draws the installed maps. English rendered 36, 7 and
6 maps respectively with zero rejections. German has one fewer drawable
temperate map because of the known shifted AKARTE08 layout. The English
OMAP08 is valid. Both have seven differing size hints among decoded maps.

With the data environment variables unset, three isolated home directories
exposed only the German installation, only English, or both. The release
client's `--inspect 33 38` used the available installation in each single
case and chose German when both were present. The map node agreed in all
three. With German lookup disabled the English checks passed one installed
map corpus, eight additional installation checks, ten library checks and
seven host checks.

Formatting and all-target Clippy with warnings denied passed. Both debug
and release reported 422 passed, 142 ignored and no failures in the default
run. The catalog consistency check is in the default library suite.
With ignored tests enabled the German release run reported 564 passed
(483 library, 52 host, 28 installation and one routing). This count
includes opt-in tests that return early when an environment variable
is absent. The private continuations supplied here are slots 4, 6 and 7.
Unrelated historical fixtures, including the private fortress save, were
unavailable for this run. The GL and frame benchmarks were enabled in
separate runs. The final locked release build passed.

The following headless release examples completed successfully. The clock
and replay checks covered 1,163,520 ticks each, with 3,490,560 commands in
the replay. The 50,000-tick economy checkpoint was `7afe4169`. All 15
motion combinations at 30, 60 and 120 Hz across the five speeds reported
the same at-tick pixel fingerprint `c4c1dfe2`. These examples ran alongside
other checks. Use the separate desktop runs below for performance.

```sh
export S2_DATA="$HOME/Games/siedler2"
for example in baseline routing replay viewport delivery timber economy campaign motion
do
  cargo run --release --locked --example "$example"
done
```

## Automated desktop and native baseline

* Replayed MISS200, Roman HQ, normal stock, seed 1234, camera at the
  entrance flag, phase zero and the installed palette. The before-build
  raw RGB words were captured outside the tree. At 640 × 480, 854 × 480
  and original-size 1920 × 1080 the corrected frame changed 11,665, 11,671
  and 11,673 pixels respectively. The middle horizontal strip and the middle
  vertical strip, including the toolbar, were unchanged. All differences
  were inside the four corner areas.
* Recompiled the M015 source separately and compared the 1024 × 768
  AKARTE07 economy frames at ticks 1, 6,500, 15,000 and 50,000, camera
  (13,52), phase three. This reproduced all five earlier native hashes,
  including the final mail indicator. At each tick exactly 11,644 pixels
  differed, all in the corner regions. No gameplay or mail pixels changed
  outside those regions. Updated these five native expectations after
  checking the differences. Both runs passed the production assertions.
* The acceptance test draws the four archive sprites independently of the
  theme at fixed Gold reference coordinates over two backgrounds. It compares
  opaque corner pixels at all seven resolutions and all six scale choices,
  in both languages. A synthetic coverage test checks every sampled toolbar
  cell against the inverse pointer map. The installed matrix clicks the
  construction aid twice, opens options, clicks the language request, drags
  the pane to the edge and dismisses it with the right button. The registry
  test exercises unknown and local IDs, override precedence, absent, partial
  and failed synthetic replacements.
* Updated full-frame native fingerprints containing the four previously
  misplaced figures. The options panel has its own new native fingerprint
  for the language and size rows. The pre-existing DOS save press,
  statistical caption, construction, inventory and toolbar checks retain
  their original expectations. During review they exposed an extra pressed
  text offset and a legacy width distinction on the chart. Both were fixed.
* The two catalog files each contain 121 native keys. The checks reject
  duplicates, missing keys, changed placeholders, malformed braces,
  unsupported characters and unreviewed equal translations. They do not
  evaluate prose quality or prove every possible string fits.

### Review corrections

* Changing scale alone previously persisted the current installation's
  language. Separate preference writes keep automatic language selection
  intact. On an isolated X11 desktop we chose Original size in the English
  launcher and reopened the German launcher with the same profile.
  Originalgröße remained selected and the language followed the installation.
  There was no `language` key in the file.
* Save, load, pause and write failure notices in the window title use the
  selected catalog's UTF-8. Bitmap captions retain the encoded glyphs.
  The font check rejects the degree sign because Gold uses that slot for
  a different symbol.
* The pointer test now covers the exact world coordinate during file dialog
  input and after a successful warp. This avoids a stale selection marker.
  Help panes also recalculate their height when the reference canvas changes.
* The compositor test compares block rendering with independent pixel
  sampling on upscaled and downscaled surfaces. It exercises all 256 palette
  values, mixed coverage, a partial last block and reuse after a solid frame.
  All 92 exported German and English PPM files were byte-identical across
  the review changes. All three continuations retained their CRCs in each
  installation.

## Save continuation

The presentation test compares a rendered run with a separate restored
twin. It inspects actual buildings, changes the host language, changes scale,
renders during continuation and executes the same 64 ticks. It compares
the complete encoded snapshots within each run. The same final CRC32 values
were observed with both original installations.

| Private copy | Start tick | End tick | Encoded continuation CRC32 |
|---|---:|---:|---|
| 4 · supply and industry | 69,972 | 70,036 | 6805b568 |
| 6 · maritime service | 83,561 | 83,625 | b436ca65 |
| 7 · catapults | 112,386 | 112,450 | fe56c688 |

No new save fields. These are compatible Roman IV continuations with no
extra player commands. The separate playback regression schedules an
identical draw command and compares each speed and reload pair. The manual
slot and autosave check uses its own scratch state.

**Extended simulation checks.** The following commands passed 13 tests and
one free-game continuation on the earlier release build, before the diary
shading fix and the review corrections above.
At 100,000 ticks the 576-node grid had 100 completed sites, 1,104 staffed
roads, 1,299 deliveries, 429 flour stored and no 2,400-tick stalls. The
three-service cycle delivered 5,200 units on each service. The free-game
settlements had 58, 55 and 61 buildings. Timing from these concurrent
checks is excluded from the performance comparison.

```sh
export S2_DATA="$HOME/Games/siedler2"
S2_MARITIME_SOAK=1 S2_LARGE_SOAK=1 cargo test --release --locked --lib -- \
  --include-ignored --nocapture --test-threads=1 sustained_iron_ore_route \
  inland_orders_cross trade::cycles congestion_soak repeated_freight_cuts linked_mills
S2_FREE_TICKS=100000 cargo test --release --locked --lib free_settlements_resume_and_develop \
  -- --ignored --nocapture
```

## Direct observations and review images

The private local gallery is separate from the source tree. Its 92
automated native frames contain the two launcher menus, campaign, free play,
options, the opening diary, all seven desktop sizes, six Full HD settings,
HQ, storehouse, harbor, military and production windows, catapult,
construction, statistics, transport, military settings, minimap, trade,
ship and manual loading, save and load. It includes both full frames and
all four corners in each desktop capture. These are deterministic RGB
framebuffer exports converted losslessly to PNG. Recreate them with
`S2_UI_FRAMES` pointing at a fresh empty directory under the temporary root.
The gallery pairs raw DOS and native views of menus, chapter selection,
free play, the first German diary and the gameplay frame. Its display
comparison shows the same DOS scene with and without image adjustments.

**Live desktop.** The English native client ran with the English installation
and no German lookup on the Intel OpenGL display. Main menu, Roman Campaign
and the English Roman II diary were observed. The first Roman II capture
predates the pause shading correction. On a separate Xvfb desktop
the CPU MIT-SHM client started with English data. The ordinary launcher
options switched to German and back. Roman I opened via the chapter button.
After dismissing the diary, F12 switched the running session to German,
changed Automatic to Original size, and switched back to English. Right-click
dismissal and resizing the 1280 × 720 client to 960 × 540 were exercised.
The isolated config retained `en` and `original`. The client continued
ticking. The gallery distinguishes live windows from framebuffer tests.

**Visual scope.** Sampled menus, the free-game roster, both settings panels,
trade buttons including Umbenennen, manual cargo and gameplay frames were
reviewed visually. Manual sign-off on every language, scale, button state,
overlapping window combination and user-entered name remains open.
Intro and Credits retain the existing launcher limitations. Fixed identifiers
such as X11, the compact statistics tag Comp, numeric shortcuts, map filenames
and developer diagnostics remain outside the catalogs. CLI and console
errors are primarily English. See [fallbacks](LOCALIZATION.md).

## Palette and brightness

The user-supplied JPEGs gave approximate luminance 68.9 versus 80.4 in a
left stone strip and 69.8 versus 81.4 across part of the top border after
the DOS pillarbox correction. These are different scenes. For the controlled
check we captured raw and rendered PNGs in DOSBox Staging 0.83.0 on a
disposable German installation. The same 640 × 480 main menu, at the same
pointer position, was measured with image adjustments enabled and disabled.
Values are mean encoded RGB luma using 0.2126 R + 0.7152 G + 0.0722 B.

| Region, half-open pixels | Raw DOS | Adjustments on | Adjustments off | Native |
|---|---:|---:|---:|---:|
| Whole German menu | 84.989 | 72.501 | 84.993 | 84.419 |
| Ship (292,168) to (524,403) | 85.394 | 72.062 | 85.394 | 85.141 |
| Campaign button (60,140) to (260,160) | 61.535 | 54.217 | 61.547 | 61.487 |

The whole native menu includes disabled actions and a different pointer.
The static ship region had **zero** differing raw versus unadjusted rendered
pixels. Raw versus native maximum channel difference was one there and on
the first campaign button. In each language the main title region
(0,35)–(320,85), first five buttons (60,140)–(260,280), free-play roster
(0,0)–(640,240) and lower controls (0,302)–(640,435) likewise had no channel
error above one. The free-play crops exclude the hand and DOS memory figures.

**Gameplay frame.** We also launched both editions' original executables
in DOSBox on disposable copies and entered the first Roman chapter. For
each raw 640 × 480 gameplay frame, compare the nontransparent run spans of
the four installed figures at the independently derived anchors with the
native automatic 640 × 480 desktop. Subtract the five ornaments from the
stone mask before comparing the border. This excludes the world where
camera, settlement and time differ. In both languages all 6,925 figure
pixels and 24,656 exposed stone pixels matched within one level per RGB
component. The following means use the English comparison.

| Region | Pixels | Raw DOS | DOSBox adjusted | Native |
|---|---:|---:|---:|---:|
| Upper left | 1,438 | 112.551 | 101.997 | 112.604 |
| Upper right | 1,432 | 114.681 | 103.915 | 114.735 |
| Lower left | 2,032 | 118.425 | 107.854 | 118.535 |
| Lower right | 2,023 | 118.881 | 108.291 | 118.987 |
| Exposed stone | 24,656 | 65.258 | 54.608 | 65.168 |
| Center ornament | 3,259 | 67.929 | 57.469 | 67.835 |
| Toolbar (246,444) to (394,478) | 5,032 | 60.878 | 52.363 | 60.734 |

Both English toolbar samples also matched within one. The German hand
overlaps the bottom center. With the pointer included, 82 ornament pixels
and 63 pixels in the toolbar rectangle exceeded that tolerance.

The DOSBox profile used sharp output, automatic P22 CRT and 7800 K,
brightness 45, contrast 65 and gamma adjustment 0. These measurements
isolate the large darkening in the DOSBox presentation stage. They cannot
recover every setting of the original JPEG session. The native DAC uses
the upper six bits and replicates the top two to fill eight. Dropping
those low two bits changes a channel by at most three. The native indexed
shadow lookup remains the weighted nearest-palette approximation documented
in [archaeology](ARCHAEOLOGY.md). Neither shadow remapping nor terrain
lighting is needed to reproduce this difference on a flat menu backdrop.
No arbitrary brightness correction was applied.

**Diary pause.** Unlike ordinary gameplay, the first German Roman diary
did expose a native error. The desktop behind it was still fully lit.
After restoring Gold's two shade lookups, the same 24,656 stone pixels
matched raw DOS within one level. Raw luma was 36.806, adjusted DOSBox
27.566 and native 36.318. Inside the diary (20,20)–(620,460) we excluded
the DOS pointer rectangle (318,265)–(358,307). Of 262,320 remaining pixels,
124 exceeded one level, including 120 at the upper-left window corner.
These small differences remain unresolved. The installed diary test also
checks the dimmed border at 1× and 1.25× and checks repeat draws.

The GL readback test used Mesa llvmpipe under Xvfb with `S2_GL_VERIFY=1`,
`S2_PRESENT=gl`, `LIBGL_ALWAYS_SOFTWARE=true`, `LP_NUM_THREADS=1`.
At 533 × 333, 971 × 797 and 1920 × 1080, RGB, indexed and rotated-palette
test patterns matched the CPU presenter with zero differing pixels.
Hardware display timings are a separate measurement.

## Physical display measurements

The X270 has an i5-6300U, 16 GB of RAM and Intel HD Graphics 520. The
internal panel is 1920 × 1080 at 60 Hz. Use the German installation and
the private copy of slot 7 from the first command block. Leave the machine
free of builds and other benchmarks for the display run.

```sh
export S2_DATA="$HOME/Games/siedler2"
export S2_CASES=medium,windows,siege S2_RATES=1,2,4,8,16
export S2_FRAMES=120 S2_PRESENT=gl S2_TIMING=1 S2_TRACE_FRAMES=1 S2_TRACE_CPU=1
for size in 854x480 800x600 1920x1080
do
  S2_BENCH_SIZE="$size" cargo test --release --locked --lib frame_matrix \
    -- --ignored --nocapture > "$private/$size.log" 2>&1
done
unset S2_CASES S2_RATES S2_FRAMES S2_PRESENT S2_TIMING S2_TRACE_FRAMES S2_TRACE_CPU
```

The benchmark runs Automatic at each logical resolution. The two smaller
buffers use sharp fullscreen presentation. Medium is the scheduled economy
at tick 30,000 on AKARTE07. Windows repeats the same scene with priorities
and main selection open. Siege starts from the first airborne stone in the
slot 7 continuation. Each speed restores the same starting snapshot for its
scene. Skip 12 frames, then time 120 including polling and presentation.
The low is the reciprocal of the mean of the two longest frame intervals.
Percentiles use nearest ranks. The CPU column is main-thread CPU time as a percentage
of one logical CPU. RSS is resident process memory at the end of each run.
This short sample measures frame pacing and does not guarantee sustained
performance.

### Initial results before the compositor review

The X11 logs confirmed Mesa Intel HD Graphics 520 OpenGL on the internal
60 Hz panel, on AC power. The desktop tests used the optimized library
test executable after the locked release build and installation checks
finished. No compiler ran during the measurement. Medium and Windows
started with 29 workers. Siege began at tick 112,626 with 455 workers and
rivals with 67 and 74. Cells show **average FPS / 1% low FPS**. See the
[45-run CSV](M015_5_FRAME_TIMES.csv) for frame and tick percentiles, resident
memory, draw and submit times, ticks per second and debt by speed. Tick
rates use the reported FPS and actual tick counts over each sample.

| Scene | Game buffer | 1× | 2× | 4× | 8× | 16× |
|---|---|---:|---:|---:|---:|---:|
| Medium | 854 × 480 | 59.01 / 28.06 | 58.81 / 28.37 | 57.43 / 26.26 | 56.50 / 26.41 | 58.52 / 28.10 |
| Medium | 800 × 600 | 57.13 / 25.74 | 58.17 / 29.61 | 59.05 / 33.85 | 57.60 / 20.95 | 59.26 / 32.38 |
| Medium | 1920 × 1080 | 57.51 / 27.73 | 56.16 / 21.24 | 57.57 / 22.19 | 54.58 / 24.44 | 55.28 / 16.99 |
| Windows | 854 × 480 | 59.07 / 37.22 | 59.30 / 28.46 | 58.37 / 28.14 | 58.63 / 26.30 | 59.15 / 34.93 |
| Windows | 800 × 600 | 57.16 / 26.41 | 58.72 / 31.42 | 57.17 / 23.57 | 57.87 / 29.15 | 56.59 / 26.70 |
| Windows | 1920 × 1080 | 54.35 / 21.73 | 58.65 / 28.98 | 53.42 / 20.26 | 56.37 / 20.11 | 56.58 / 17.65 |
| Siege | 854 × 480 | 53.68 / 17.88 | 57.03 / 20.75 | 54.95 / 16.52 | 56.34 / 30.41 | 54.59 / 23.10 |
| Siege | 800 × 600 | 57.61 / 28.13 | 56.52 / 24.43 | 56.51 / 22.98 | 57.29 / 28.83 | 55.83 / 22.42 |
| Siege | 1920 × 1080 | 55.08 / 22.43 | 53.66 / 20.12 | 55.83 / 19.81 | 52.80 / 15.88 | 55.07 / 19.22 |

### Comparison with earlier builds

The following table takes the median of each reported metric across the
five speeds. The historical controls are the [M014 optimized medium
run 1](M014_PACING_FRAMES.csv) and [M015 siege](M015_FRAME_TIMES.csv).
The Windows scene has no matching historical sample. Compare it with the
current Medium workload. These are separate sessions on the same laptop.
They do not isolate the effect of any single change.

| Game buffer | Workload | FPS | Frame p95 ms | Draw p50 ms | Tick p95 ms | CPU % | RSS MiB |
|---|---|---:|---:|---:|---:|---:|---:|
| 854 × 480 | M014 medium | 59.11 | 21.59 | 2.92 | 0.07 | 22.7 | 179.2 |
| 854 × 480 | M015 siege | 58.59 | 22.41 | 3.01 | 2.52 | 26.5 | 186.0 |
| 854 × 480 | M015.5 medium | 58.52 | 26.07 | 1.95 | 0.07 | 14.9 | 178.2 |
| 854 × 480 | M015.5 windows | 59.07 | 21.73 | 1.92 | 0.09 | 17.9 | 179.9 |
| 854 × 480 | M015.5 siege | 54.95 | 31.35 | 2.63 | 5.64 | 30.3 | 187.0 |
| 800 × 600 | M014 medium | 59.24 | 20.25 | 2.87 | 0.08 | 23.1 | 178.8 |
| 800 × 600 | M015 siege | 58.96 | 21.67 | 4.18 | 2.76 | 37.7 | 187.4 |
| 800 × 600 | M015.5 medium | 58.17 | 22.98 | 2.46 | 0.07 | 22.9 | 178.4 |
| 800 × 600 | M015.5 windows | 57.17 | 27.60 | 2.99 | 0.08 | 26.8 | 179.7 |
| 800 × 600 | M015.5 siege | 56.52 | 28.86 | 3.33 | 3.21 | 25.6 | 188.4 |
| 1920 × 1080 | M014 medium | 59.12 | 21.66 | 5.48 | 0.07 | 39.0 | 191.7 |
| 1920 × 1080 | M015 siege | 58.52 | 23.42 | 4.59 | 3.06 | 36.7 | 199.2 |
| 1920 × 1080 | M015.5 medium | 56.16 | 27.27 | 4.93 | 0.09 | 40.5 | 190.6 |
| 1920 × 1080 | M015.5 windows | 56.37 | 23.21 | 5.35 | 0.08 | 43.8 | 193.6 |
| 1920 × 1080 | M015.5 siege | 55.07 | 31.37 | 5.41 | 3.15 | 46.2 | 199.6 |

* **Frame pacing regressed.** Siege lost 2.44 to 3.64 FPS across the
  three sizes. The Full HD median of frame p95 rose from 23.42 to
  31.37 ms, median draw from 4.59 to 5.41 ms, and CPU from 36.7% to
  46.2%. At 8× Full HD siege averaged 52.80 FPS with a 15.88 FPS low.
  The automatic UI layer has a measurable cost at high resolution.
  At 854 × 480 it is bypassed and siege p95 still increased. The
  comparison cannot attribute the full slowdown to scaling.
* **Management windows.** Across all 600 frames per size the median
  thread CPU spent drawing rose from 1.66 to 1.82 ms at 854 × 480,
  2.45 to 2.92 ms at 800 × 600 and 4.52 to 5.14 ms at Full HD.
  Full HD windows used 3.0 MiB more resident memory than the current
  medium scene. Siege RSS stayed within 1.0 MiB of M015 at each size.
* **Simulation.** Every run ended with zero whole ticks outstanding.
  There were 43 indebted frames out of 5,400, all during siege at 8×
  or 16×. The peak was six ticks at 800 × 600. The longest sequence
  lasted four frames. The 16× samples achieved 127.17–127.83 ticks/s
  against a target of 128. Short samples include fractional end ticks.
  The median siege tick p95 at 854 × 480 rose from 2.52 to 5.64 ms.
  The longest frame there, 78.53 ms at 4×, included 44.25 ms of simulation
  and interface work, 35.05 ms of it thread CPU. The 74.29 ms Full HD
  medium outlier at 16× included 49.39 ms of drawing, 22.00 ms of it
  thread CPU. These are different sources of delay. Their causes remain
  open.

### Isolating scaling cost before the compositor review

A separate headless comparison linked the release library and used the
same German MISS200 HQ fixture, flag camera and phase zero as the drawing
baseline. Use a single renderer per size and two instances of the desktop
with Automatic and Original size. Warm each for 12 frames. Draw 20 pairs
of batches of 30 frames, reversing order on alternate pairs. Take the
difference of the first field of `/proc/thread-self/schedstat` around each
batch and divide by 30. The table gives median main-thread CPU milliseconds
per frame. The final column is the median of the paired differences.

| Buffer | Automatic | Original size | Additional CPU ms |
|---|---:|---:|---:|
| 854 × 480 | 1.523 | 1.502 | 0.004 |
| 800 × 600 | 2.896 | 2.014 | 0.898 |
| 1920 × 1080 | 7.332 | 5.768 | 1.528 |

This isolates the cost of the different desktop paths with an unchanged
world. It excludes simulation, the GL presenter and input. The English
launcher remained open in a separate process during this check. For users
who prefer the smallest overhead with a large UI, 854 × 480 sharp fullscreen
retains the direct path. Full HD needs further frame pacing work.

### Drawing cost after review

We repeated the same headless test with the release libraries from before
and after review. Run order was before, after, after, before. Each row
combines 40 pairs per build. Times are median main-thread CPU milliseconds
per frame. Each extra cost is the median of the differences within pairs.

| Buffer | Before Automatic | Before Original | Before extra | After Automatic | After Original | After extra |
|---|---:|---:|---:|---:|---:|---:|
| 854 × 480 | 0.954 | 1.119 | −0.007 | 1.122 | 1.066 | 0.028 |
| 800 × 600 | 1.463 | 0.922 | 0.542 | 1.449 | 1.211 | 0.164 |
| 1920 × 1080 | 6.714 | 5.592 | 1.755 | 4.773 | 4.501 | 0.374 |

The revised compositor skips transparent blocks and copies opaque blocks
without testing each pixel's coverage. With this desktop the extra cost
at Full HD fell from 1.755 to 0.374 ms. Both modes use the direct path at
854 × 480, where the small differences illustrate measurement noise.
Absolute drawing times varied even on the Original path. The 45 fullscreen
samples above predate this change. We did not repeat the Intel OpenGL
matrix in this run. The [fullscreen follow-up](M015_5_FRAME_PACING.md)
measures the optimized compositor and subsequent pacing changes separately.
