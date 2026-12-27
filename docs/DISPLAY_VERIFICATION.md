# Intermediate milestone · Fullscreen and logical resolution

## M015.5 follow-up

[Reference coordinates](M015_5_INTERFACE.md) now separate interface size
from world resolution. The final physical scaling policies still apply to
the completed framebuffer. Full HD is a supported game mode. See the
[bilingual matrix, palette comparison and timing runs](M015_5_VERIFICATION.md).
The [fullscreen follow-up](M015_5_FRAME_PACING.md) repeats the matrix with
the optimized compositor and checks the change to synchronized swaps.
The [management window follow-up](M015_5_PATHFINDING_AUDIT.md) includes
per-frame and per-tick measurements with the later submission guard.
The original report below describes the earlier display implementation.

## Original display checks

The X270 profile uses **854 × 480, sharp, fullscreen**. On a 1920 × 1080
panel this keeps all 480 lines of the VGA game view and adds 107 columns
of terrain at each side. That increases horizontal coverage by 33.44%.
For uniform pixel squares choose **960 × 540, integer**. Both settings
cover the panel. The fixed 640 × 480 launcher retains side bars.

**25 December 2026 follow-up.** The [M013 timing report](M013_PERFORMANCE.md)
covers OpenGL, shared images, row reuse, input sampling, exact RGB
comparisons and the 60 Hz limiter. The original measurements below used full XPutImage uploads.

## Reproduce the comparison

Use the [display settings and controls](../README.md#display) or run the
following from the project root with the local installation configured.

```sh
./target/release/settlers2-rs --play --windowed --resolution 640x480 --scaling sharp
./target/release/settlers2-rs --play --fullscreen --resolution 854x480 --scaling sharp
./target/release/settlers2-rs --play --fullscreen --resolution 960x540 --scaling integer
```

Use the same MISS200 start at (33, 39), press P, park the cursor in the
upper left and toggle Alt+Enter. Compare the HQ, edge of the coast and
button strip. Use the other sizes in the table for the remaining views.
The private PNGs capture the native X11 client. Their animation phases can
differ between launches. The automated comparison fixes the phase.

| Game pixels | Mode | Active pixels at 1920 × 1080 | Left, top margin |
| --- | --- | --- | --- |
| 640 × 480 | sharp | 1440 × 1080 | 240, 0 |
| 800 × 600 | sharp | 1440 × 1080 | 240, 0 |
| 1024 × 768 | sharp | 1440 × 1080 | 240, 0 |
| 640 × 480 | integer | 1280 × 960 | 320, 60 |
| 854 × 480 | sharp | 1920 × 1080 | 0, 0 |
| 960 × 540 | integer | 1920 × 1080 | 0, 0 |
| 1280 × 720 | sharp | 1920 × 1080 | 0, 0 |

## Rendering decisions

* The old game path composed a fixed 1024 × 768 image. Now the selected
  logical dimensions set the pitch, bounds, visible world, camera center,
  clipping, screen picking and UI layout. The [Gold frame trace](ARCHAEOLOGY.md#game-resolution-and-decorative-frame)
  identifies the three original masks. For wide sizes the native adapter
  preserves 128 pixels at both ends of each axis and repeats the interior
  of the VGA frame once at setup. The artwork, bitmap text, controls,
  cursor, shadows, terrain steps and height transform keep their logical
  dimensions. The toolbar remains centered. Context panels fit inside
  the desktop and modal dialogs use its center.
* The title, chapter selector, setup and loading screens use 640 × 480.
  The same physical window survives the transition into play. The original
  resolution menu offers the three classic modes. Configure the additional
  modes through the profile or command line. The selected width and height
  are visible in the existing field. A 640 × 360 mode would cut off the
  600 × 440 diary, 416-pixel store and 434-pixel options panel. It is
  excluded to keep full access to the original controls.
* The [DOSBox Staging scaling guide](https://www.dosbox-staging.org/preview/dev/0.83/manual/graphics/rendering/aspect-ratios-and-scaling/)
  describes a sharp shader with a narrow interpolation region. This
  implementation uses only colors from the final source image. Nearest
  sampling keeps hard edges. At 854 × 480, sharp uses nominal 16:9,
  giving 2.2482 physical pixels per column and 2.25 per row on the X270.
  That changes the aspect by about 0.078%. Adjacent pixels can occupy
  two or three columns or rows. At 1366 × 768, rounding leaves one
  black column on the right. Integer uses the largest whole factor
  that fits, then sharp fit below 1×. Small windows lose samples.
  Only explicit stretch allows unrestricted distortion.
* `src/display/viewport.rs` maps each physical pixel center to
  `floor((2p + 1) × source / (2 × extent))`, after subtracting the
  image origin. The inverse warp exchanges the dimensions and adds
  that origin. The same transform drives minifb sampling, raw X11 events
  and the hand. A press begun outside the image stays inert. A drag
  begun inside can continue across bars. Resizing rebases its physical
  position while preserving the logical anchor.
* The game retains minifb 0.28.0 and x11rb. In minifb's
  `src/os/posix/x11.rs`, the stretch modes invoke linear resampling.
  We submit an exact client-size image through UpperLeft and XPutImage.
  The presenter borrows an unchanged-size frame directly or reuses
  destination storage and a column map. It copies repeated rows and
  specializes the two-column case. There is one palette conversion
  per logical frame. A GPU texture and nearest sampling could reduce CPU
  work but require a new presentation path and upload measurements.
  No graphics driver or library was added.
* On XFCE, the window manager handles fullscreen through
  `_NET_WM_STATE_FULLSCREEN`. There is no monitor mode change. Bare
  Xvfb uses saved client bounds and root geometry. Other window managers,
  multiple monitors and compositor timing remain unverified. When the
  window manager refuses a passive right-button grab, the implicit X11
  grab uses minifb samples. Edge recentering and restoration still work.
  A complete press and release between samples can be missed in this path.
  The raw path drains ordered events.

## Isolated release verification

This change builds directly on M012 (`8c4f5b8`). The earlier local
playtest included pending changes to gameplay and saves. Those changes
are outside this commit. The tests below use only the display and
construction corrections on the M012 base.

* Formatting, strict all-target Clippy and 190 regular tests passed.
  The release run with the external installation and SoundFont passed
  all 250 tests with zero ignored. See [verification commands](../README.md#verify).
* The release X11 smoke test opened Roman I from the launcher, toggled
  fullscreen, verified hand placement and drag restoration, and reloaded
  the paused game from tick 17 to the saved tick 5.
* All 30 resize cases matched on sampling. One live read at 800 × 600
  on a 1920 × 1080 client had 72 mismatched neighboring pixels. A second
  read at the same size passed. The full 30-case rerun passed on the first
  sample at each size. See the capture limitation below.
* The isolated Linux build of `target/release/settlers2-rs` had SHA-256
  `24c0783f5f015f5a71640757bcaa87216e24c2cd8df8cfc5149a5319a731d921`.

## Earlier local playtest

The following measurements and physical checks describe the broader
development build. The differing test totals and binary hashes reflect
the additional local work.

Debian 13 amd64, ThinkPad X270, i5-6300U, Intel HD 520, XFCE/X11,
1920 × 1080 eDP-1. The release executable is
`target/release/settlers2-rs`. SHA-256
`0d36ec3387e2888910604132cb6b923ce2f9080a6e631f2d979ec97d389590e8`.

* Formatting and strict all-target Clippy passed. Both debug and release
  passed 197 regular tests. With local installation and SoundFont
  checks enabled, 262 passed with zero ignored. The all-targets run
  also passed. See [verification commands](../README.md#verify).
* `logical_modes_show_real_terrain_and_preserve_campaign_and_saves`
  loads Roman I with seed 1234. At tick 13, phase 3 and palette step 7,
  the center 640 × 480 terrain hash agreed across all six desktops.
  Larger frames included terrain outside it. The diary crop also
  matched. Panning across each seam and both axes together reproduced
  a cold redraw and the selected node. Rendering preserved the complete
  checkpoint and encoded save. After 64 more steps the resumed reference
  and live checkpoint still agreed. Existing five-speed, fog, visibility,
  RNG, save, replay, road and economy regressions passed.
* UI tests compare save, load and option crops, use the aid button and
  select the HQ on every desktop. They check the bounds of settings,
  military, help and MIDI windows and buttons. Existing road marker,
  warehouse and [construction order](M012_CONSTRUCTION_WINDOWS.md)
  comparisons remain in the suite. A direct DOS pixel match is claimed
  only for the documented original scenes. The wide layouts are extensions.
* Synthetic source values distinguish every pixel. Tests cover image
  bounds, bars, edges, warps, movement accumulation and resizing under
  all three policies, including tiny windows. They preserve the source
  buffer and check every physical output pixel at 1080p for the three
  wide modes. All 518,400 source pixels at 960 × 540 cover exactly
  four destination pixels each, in 2 × 2 squares.
* The release X11 matrix used six logical resolutions at 1280 × 720,
  1366 × 768, 1920 × 1080, 971 × 797 and 533 × 333. An independent
  XGetImage reader checked active extent, black margins and repeated
  source pixels. All 30 cases passed in a complete pass. One earlier
  live read of the 854 mode showed 50 differing neighbors. This did
  not recur on the full rerun, saved PNGs or physical panel checks.
  A read during a multi-part image transfer is possible. The cause
  remains unconfirmed and the backend does not guarantee tear-free output.
* Physical XFCE checks restored a 1017 × 673 client at its previous
  position after minimize/restore and fullscreen. The maximized
  1920 × 1011 client retained both maximization flags. Both preferred
  fullscreen modes occupied (0, 0) through (1919, 1079) without bars
  or repeated-pixel errors. The monitor stayed at 1920 × 1080.
* Native smoke checks toggled from the title and paused gameplay, ignored
  a pillarbox click, entered Roman I, dismissed the diary, selected a
  building site, opened HQ and saved and loaded while paused. At 854,
  a map click at physical (1213, 667) focused (1368, 752) and returned
  to (1212, 667), the same logical pixel. An edge drag recentered at
  (960, 540) and restored (500, 520) on release under Xvfb and XFCE.
  A right press in a bar followed by motion onto the map left the
  camera unchanged. Loading restored tick 3 from tick 15.

## Measurements

Wall time in milliseconds for the final scaling operation alone at
1920 × 1080. A local optimized Rust harness passed a distinct RGB pattern
through the actual presenter, black-boxed the result, warmed ten frames
and sorted 120 samples per mode. Workstation load was variable. These
observations describe a single run.

| Source | Scaling | Median ms | p95 ms |
| --- | --- | ---: | ---: |
| 640 × 480 | sharp | 3.49 | 8.39 |
| 800 × 600 | sharp | 4.40 | 19.53 |
| 1024 × 768 | sharp | 2.67 | 5.41 |
| 854 × 480 | sharp | 2.82 | 7.27 |
| 960 × 540 | integer | 2.42 | 5.46 |
| 1280 × 720 | sharp | 3.91 | 7.36 |

Run `cargo run --release --locked --example viewport` for the separate
logical drawing benchmark. Median desktop rendering took 1.67 ms still
and 2.76 ms panning by seven pixels. The headless replay example ran
1,163,520 ticks with 3,490,560 commands at a median batch mean of
1.57 microseconds per tick. The full README checks also passed, including
the 100,000-tick congestion, linked-mill and Roman II runs. The mill
scenario peaked at 1,212 workers with 1,104 staffed roads and recorded
1,170 deliveries. Roman II finished the test still in play with zero
rejected orders.

For the whole native loop, set `S2_TIMING=1` and add `--silent` to
the fullscreen commands above. On the same CPU under a 1920 × 1080 Xvfb
server, two consecutive three-second windows at normal speed recorded
24 ticks each and zero outstanding ticks in all four cases. The sampled
FPS readings were 44 and 57 at 640 sharp, 51 and 49 at 854 sharp,
56 and 58 at 960 integer, and 42 and 41 at 1280 sharp. These short
MISS200 runs measure a starting settlement. Physical compositor cost,
large economies and high-speed sustained performance need separate
measurements.
