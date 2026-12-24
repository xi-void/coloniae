# M006 verification · Classic interface and scenery

**Passed on 24 December 2026.** Debian 13.8 x86-64, Rust and Cargo 1.100.1.
Base revision `bfa2e126ad8b26c6c3aeae470c1f9c477c1bd637`. The only new direct
dependency is `x11rb` 0.13.2 for X11 pointer motion. The crate and
`x11rb-protocol` declare MIT OR Apache-2.0. Checked the lockfile additions
and Linux dependency tree. No reference implementation was vendored.
The [modding proposal](MODDING_ARCHITECTURE.md) adds no runtime.

The release executable is `target/release/settlers2-rs`, an x86-64 Linux ELF
PIE. Its SHA-256 for this build is
`ea8f4cdebf8656a1b2f2f6c720831f905a999715539c36f92537432281949a68`.

## Try the desktop

```sh
export S2_DATA="$HOME/Games/siedler2"
./target/release/settlers2-rs --play
```

Open the HQ and switch stock pages with the book. Close with the upper-left
button. Toggle Bauhilfe with Space or the third bottom button. Select the HQ
flag and the road icon. Follow the markers two steps southwest. Click the tip
and release. The pointer should land on **Fahne setzen**. Click it again
to build. Choose the woodcutter one step northwest of that flag.
Continue three steps east from the new flag, finish with another flag and
choose the sawmill northwest of it. Tab accelerates the simulation. P pauses.
Right drag scrolls. See the [control guide](../README.md#build-with-the-mouse).

## Verification commands

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release
export S2_DATA="$HOME/Games/siedler2"
cargo test --release --locked -- --include-ignored --nocapture
cargo test --release --all-targets --locked -- --include-ignored --nocapture
for name in timber delivery baseline replay routing viewport
do
    cargo run --release --locked --example "$name"
done
```

All commands passed. The ordinary run passed 70 tests and skipped 18 that
need the installation. Each full release run passed **88 tests** with zero
failures, covering 67 library tests, seven host tests, 13 installation tests
and one routing test. Headless checks ran without DISPLAY. The ten pre-existing
installation tests also passed before the changes.

| Check | Result |
|---|---|
| Local world queries | Covered all six visible marker classes, unowned land, water, slope, obstacle, flag placement, road insertion and demolition. Confirmed aid disappears at both new buildings. |
| Pointer and command order | Checked elevation, live grading and horizontal and vertical wrap. Held buttons, drag, invalid road entry, cancellation, confirmation and removal passed. Stamped keyboard and mouse runs had identical complete checkpoints after each input and after 3,600 more ticks. |
| Rapid clicks | Reproduced the extra southwest step on the earlier host. Two clicks on the same step or back marker before a tick now change the draft once. A fresh click behind a stale one still applies immediately. Two deliberate keyboard steps still work. |
| Paused draft | Reproduced the unintended resume on Escape. Repeated Escape, X and stop requests leave the paused checkpoint intact. A single cancellation executes on resuming with P. |
| Flag targeting | Checked plain and landing icons at clamped edges, a draft endpoint, existing flags and a cancel-only tip. Opening, holding, moving and releasing submit no build. Tested dismissal, release outside, re-entry, two successive placements and an ignored move with manual selection. |
| Desktop redraw | Loaded original resources for all three terrain sets. Pinned five MISS200 tick-zero frames at palette step 3 covering aid off and on, both HQ pages and a dragged view. Cached and fresh frames matched. Presentation left the simulation checkpoint unchanged. |
| Scenery and clipping | Verified ordinary and mission slot mapping, unused entries, campaign list selection and 2,087 affected placements in 12 maps. With the wreck centered at phase 0 and palette step 0, 1,449 pixels changed inside the expected bounds. Pinned the centered frame and four clipped views. Returning to center restored the same frame. |
| Prior fixtures | Kept all earlier expected values. Three MISS200 pixel tests include the newly restored wreck in their view. They explicitly use the former base lists for historical comparison. Every executable mode includes the restored art. New tests exercise the corrected output independently. |
| Source integrity | SHA-256 manifests matched all 321 reconstruction files and 364 installation files. No reference sources, game assets, screenshots, saved games, extracted data or generated archives were added to project sources. |

## Native X11 exercise

The release binary ran at 1024 × 768 on an isolated Xvfb display with X11
mouse and keyboard events from xdotool. Inspected local window captures of
Bauhilfe, inventory, road direction marks, contextual menus and sites.
Adjusted the HQ window height to keep the page label clear of the last row
and corrected the pause hint before repeating the run.

- With MISS200 at home, opening at (456, 440) moved the actual X11
  pointer to (456, 505). Opening at (624, 440) selected (588, 505) in
  a three-button menu. After moving away, redraws and dismissal left
  the pointer alone. Reopening and clicking again placed exactly two
  flags. Existing flags left the pointer in place. At a two-step road
  tip the hand moved to (438, 505) and the next click finished the road.
- Sent two rapid press/release pairs to the first southwest marker. The
  draft advanced once. Captured the log before resuming to confirm that
  pause and queued cancellation both reported tick 19. After P there was
  one cancellation. The normal HQ title can replace its message in the
  same redraw when a tick is due. Use the command log to verify ordering.
- In `--play`, switched HQ pages, toggled aid, dragged and returned home,
  attempted a blocked step, cancelled a draft, built a road, confirmed road
  and flag removal and rebuilt the network. The two workplaces were founded
  with mouse actions. At tick 3,581 the first newly produced board arrived at
  HQ, bringing stock to 41. Paused and exited cleanly at tick 3,598.
- In `--hq`, the prior rapid keyboard sequence built both roads and sites.
  A new board arrived at tick 3,361. The standalone scripted timber run
  remained at 3,360 and the delivery run at 253. Interactive command ticks
  depend on the input timing. The checkpoint comparison fixes that timing.
- The smoke tests exercise real window events on a virtual display. They do
  not establish physical display latency or hardware-specific rendering speed.

## German DOS comparison

The December 24 capture is a scaled JPEG with a different viewport, occupation,
road network and exploration state. Checked the matching MISS200 coast using the
installed PAL5 colors, the two neighboring rocks and the projected wreck anchor.
The wooden ship is a mission decoration at **(32, 51)**. The grey shape is
the normal pointer near (34, 49), where both map object bytes are zero.

For a local cross-check, sampled opaque sprite interiors with four opaque
neighbors at approximately 5/3 display scale. Searched a small translation
neighborhood around the observed positions. Mean absolute differences per
8-bit color channel were 14.20 for the wreck, 13.02 for the normal glove,
14.79 for the flag, 13.78 for the small hut, 12.45 for the medium house and
14.64 for the bottom surround. The pressed and scroll gloves scored 18.08
and 52.01 on the same pointer search. These are identification checks.
They compare installed material to the screenshot. Exact parity would
require matching complete native and unscaled DOS frames. See the
[lookup and rendering trace](ARCHAEOLOGY.md#m006-desktop-and-mission-scenery).

## Headless measurements

A separate run of the viewport example measured 61 frames per case after
warming the renderer. The camera moves 0 or 7 pixels horizontally per frame.
Desktop runs use the same starting HQ, seed 1234 and tick zero.

| CPU drawing, milliseconds per frame | Stationary median / p95 | Moving median / p95 |
|---|---:|---:|
| Terrain viewer | 1.79 / 4.82 | 2.88 / 28.24 |
| Desktop | 2.79 / 5.47 | 3.40 / 6.25 |
| Desktop with Bauhilfe | 3.37 / 6.77 | 4.78 / 11.94 |

The 3,360-tick timber example reported 323 ns median, 1,131 ns p95 and
4,536 KiB process high-water RSS. The grid example used 2,304 flags and
4,464 roads. Walk and ware expansion totals remained 228,990 and 178,256
respectively. These are local baseline observations. Host load varies and
the viewport timing excludes window presentation.

## Limits

- X11 was verified on Xvfb. XWayland and physical display behavior remain
  unverified. Pointer motion can be denied. Manual selection stays available.
  Flag targeting occurs once per eligible menu, including mixed building
  sites. Closing does not pull the pointer back. See [D27](DEVIATIONS.md).
  Button sampling can miss taps shorter than a redraw interval.
- The map, main menu and post buttons have their original artwork only.
  The compact German activity window omits unsupported actions. It uses
  adjacent road steps. Remote-click automatic path search, window dragging,
  full storage policy pages, building demolition and exact menu geometry
  remain deferred. Road and flag removal use the existing protected edits.
- The current settlement shows explored terrain everywhere. No mission
  control, scripted HQ overlay or fog of war is simulated. Standalone map
  list selection is inferred from decoration metadata. The existing shifted
  AKARTE08 rejection is unchanged. Exact shading, cursor overlap, menu
  clipping, worker poses and animation phase still need matched DOS frames.
- [The roadmap](MILESTONES.md) moves economic expansion, native persistence
  and replay to later milestones. M007 has not started.
