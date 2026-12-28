# M017.6 · Cozy main menu and living background

28 December 2026 · Manual visual review pending

## Player workflow

```sh
export S2_DATA="$HOME/Games/siedler2"
cargo build --release --locked
./target/release/settlers2-rs --visual-profile cozy --resolution 1280x720
```

With no profile flag, start Gold as usual. **Options → Visual style**
switches profiles for this process. **Options → Language** selects English
or German. Gold follows the installation and Cozy uses English until
the player saves a language. The [existing preference](LOCALIZATION.md)
then applies across profiles. Interface size and resolution remain host
preferences. **Animated background** switches to a still frame for this
Cozy session. Select **Static background** to resume motion.
If switching language or visual style fails, the Cozy options page
keeps the previous selection active and highlights the setting to retry.

Use the mouse or Up, Down and Enter. Right-click and Escape go back.
From the main page they open quit confirmation with Cancel selected.
A press must end on the same row to activate it. The campaigns menu
reads the registered page and translation pairs in `cozy.rs::CAMPAIGNS`.
Both entries open the existing setup flows. World selection also accepts
Left and Right over unlocked regions and returns focus to Start after
a change. Keyboard navigation cancels a pending mouse press. Free Play
opens the roster and map chooser. Load Game opens the native slot dialog.
Those controls retain the installed artwork, map text and bitmap fonts.

The launcher indexes native slots in descending save-number order with
the existing handling of older unnumbered files and ties. It offers
Continue for the first candidate that resolves within the installation,
loads its map and mission base, and passes the normal reserve and resume
checks. The temporary replay never steps. The selected slot is read again
on launch. The list refreshes on entry, after play, when opening Load
Game and after a failed slot launch. If a file disappears between checks,
the menu reports the failed load and updates Continue. Any other
available slot requires a fresh selection. No save format, progression
rule, map, tick or gameplay random stream changes.

## Authoring a scene

Start with [the external definition](../visuals/cozy/menu/scene.toml).
Paths are relative to the selected visual pack. Use lowercase names and
regular files. The existing bounded reader rejects traversal, symlinks,
APNG, unsupported pixel depths and invalid dimensions. The game reads
the menu only for the Cozy launcher. A legacy pack without this directory
can still use the installed launcher. A rejected scene logs a diagnostic.

```toml
schema = 1
background = "menu/bay.png"

[[layer]]
kind = "sprite"
image = "menu/rotor.png"
at = [1260,134]
motion = {type="rotor", pivot=[170,180], seconds=15.0, projection=0.94, shadow="menu/tower.png", mask_at=[1360,190], offset=[-14,17]}

[[layer]]
kind = "sprite"
image = "menu/blossom.png"
at = [1032,0]
motion = {type="bend", root=[540,35], amplitude=[-3,6], phase=0.4}

[[layer]]
kind = "emitter"
effect = "petal"
at = [1080,26]
spread = 407
count = 6
period = 13.7
```

The plate defines source-pixel coordinates, positive right and down.
Each layer paints over earlier layers in file order. Put water bands
before boats and foreground cutouts after the rotor. Use RGB or RGBA
PNGs with 8-bit components. Transparent margins help subpixel sampling.
The view uniformly covers the chosen framebuffer. Narrow desktops crop
mostly on the left to keep the rotor in view. A fixed indigo gradient
under the menu comes from the compositor. The UI never moves with the art.

| Layer or motion | Fields and units |
| --- | --- |
| Sprite | `image`, top-left `at` and optional `left_edge = true` to attach to the viewport's left edge. Omit `motion` for static art. |
| Rotor | The local `pivot` stays fixed. `seconds` is the nominal period, 1–180. `projection` is horizontal foreshortening, 0.5–1. The alpha of `shadow` at `mask_at` clips a displaced copy of the rotor's coverage to the receiver. `offset` is in source pixels. |
| Bend | A local `root` anchors the branch. Signed x/y `amplitude` components are bounded to 32 pixels. `phase` is in radians. A smaller delayed component varies across the tips. |
| Bob | `amplitude` is 0–32 pixels and `phase` is in radians. Optional `flutter` adds up to 16 nominal pixels of fabric motion. Use matching phases and amplitudes for a hull, sail and pennant. |
| Sequence | A horizontal strip of 1–255 equal-width `frames` at `fps` between 0.1 and 60. The time sample selects the frame. |
| Water | `bands` contains [x, y, width, height] rectangles on the plate. The renderer moves local highlights and foam with short wave fronts. Keep bands off fixed land and architectural details. |
| Emitter | `effect` is `petal` or `smoke`. Slots have a shared source `at`, horizontal `spread` in pixels, `count` and nominal `period` in seconds from 1 to 180. Each slot varies in phase and lifetime, fading before reuse. |

The manifest limit is 64 KiB with 64 layers, 128 particle slots,
2 million water-band pixels and 8 Mi decoded pixels including masks.
The plate ranges from 320 × 240 to 4096 × 2160. Sprites and strips
are at most 2048 × 2048. Rotor shadow masks are limited to 4096 × 4096
and share the total decoded pixel budget. Each external font has a
512 KiB input limit.
Menu labels live in the English and German UTF-8 TOML catalogs.
Eczar Bold and Lora Bold rasterize into a cached, premultiplied menu
layer. Width fitting uses the loaded font metrics. The cache refreshes
when labels, focus, settings or resolution change.

The monotonic host clock spans submenu transitions. Wind strength
combines two slow harmonics. The rotor angle follows their integral
so a weakening gust never reverses the sails. The same wind drives
branch flex, petal drift, smoke and flutter. A frame can be sampled
directly after a pause or skipped update. Unfocused windows slow the
host pump. The static setting caches one fully composed frame.

## Evidence and art provenance

[Gold evidence](ARCHAEOLOGY.md#m0176--launcher-boundary) and the
[deliberate differences](DEVIATIONS.md#m0176--cozy-launcher) describe
the boundary. The pre-change native German main menu was captured on
`d3a0c00` with fresh XDG paths, the German installation, `--silent` and
Enter from the title. No proprietary capture belongs in the repository.

The visual master is the user-supplied 1672 × 941 `art/bay.png` in
`CozyMenu-Rust.zip`, SHA-256
`651cc71d967561fa7577ddd7d177c1b97e5715d953de1879995782f2e0f76c26`.
The supplied standalone Rust study, catalog fragments and preview shell
establish the layout and interactions. No separate `CozyMenu.html` was
available. No browser code or prototype runtime is used. The two
unmodified font files are accompanied by their SIL Open Font Licenses.

The baked plate uses independently generated reconstructions of the
obscured dome, plaster, trees and sky, sampled locally into the master.
An offline Rust pass traced the assembly, reconstructed fine wooden
rails, isolated blossom and boat layers, filled small exposed areas
and prepared the tower shadow mask. The source-space axle is
**(1430, 314)**. It remains at the same position under the fixed projected
rotation. Foreground blossoms can occlude the rotor while its shadow
falls only on the masked tower. The original lighting is painted into
the moving lattice. Material provenance and distribution still require
manual review. Publishing remains disabled.

## Reproducing the checks

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
export S2_DATA="$HOME/Games/siedler2"
export S2_SOUNDFONT="$HOME/.config/dosbox/soundfonts/SC-55.sf2"
cargo test --release --locked -- --include-ignored --nocapture
cargo build --release --locked
S2_MENU_FRAMES=240 cargo run --release --locked --example cozy_menu
S2_TIMING=1 ./target/release/settlers2-rs --silent --visual-profile cozy --resolution 1280x720
```

`S2_PRESENT=cpu` selects the software path. With hardware presentation,
the host still draws the water, boats and emitters. It defers a contiguous
run of final bend and rotor layers to the GPU, then composites the menu.
The software path handles the complete picture for native setup panels,
the static option and the headless example. This preserves declaration
order for arbitrary layer arrangements. Petals in the supplied scene
drift behind the close branch and sail assembly.

The example warms the cache, samples at 1/60-second intervals and
reports wall time per software paint. It checks framebuffer reuse.
The normal X11 path reports 120-frame averages including the host
cadence in FPS. Its paint interval excludes presentation and sleep.
On the accelerated path it measures CPU preparation and excludes the
deferred work. Compare presentation rates with the same X11 backend
and display mode.

## Fixed-time and interaction checks

On the X270, an isolated scene harness presented the 1280 × 720
background through the GL host and read the X11 client pixels back.
Samples at 0, 1.5, 4.4, 6.9, 8.5, 12, 14.96 and 15.1 seconds initially
showed a maximum difference of 47 on an 8-bit color channel. The
software sampler dropped the last row and column of moving sprites
and used nearest-neighbor sampling on the mill shadow mask. After
filtering each tap against a transparent border and aligning the
mask at pixel centers, the maximum difference was 4 across all eight
frames. Mean absolute differences ranged from 0.07362 to 0.07506.
This comparison measures agreement between native renderers. Prototype
and DOS fidelity require separate checks.

The automated tests exercise hit regions at every built-in resolution,
menu order and routing, the installed Roman and World start actions,
compatible slot ordering, focus after slot removal and recovery,
mixed mouse and key input, one-pixel sprites, the still frame and
sequence wrapping. At a fixed time, off-menu pixels match before and
after a page change.
The axle check samples 16 orientations and the wind test covers 12
forward turns over three minutes. The scene uses independent periods.
Petals and smoke fade out before each slot starts its next cycle.

For the release smoke test, the installed German data was read in place.
Each run used a separate temporary XDG configuration and state directory.
Keyboard navigation from the Cozy shell launched Roman I on MISS200.WLD,
World I on EUROPE.WLD and a Free Play session on KARTE01.WLD. The latter
saved a new native slot at tick 24. Both Continue and Load Game restored
tick 24. A new process with a saved German preference showed Fortsetzen
and restored the same slot. An isolated truncated slot did not enable
Continue. Truncating a test slot after the file dialog opened produced
the localized error in the dialog and Escape returned to the menu.

The main menu opened in English on a fresh profile. Switching to German
and back, changing 1280 × 720 to 960 × 540 and selecting original UI
scale worked in the running launcher. The saved preferences recorded
the chosen language, size and scale. The mouse entered Campaigns, a
right-click returned, and Options switched to a static frame and back.
Two static captures 0.8 seconds apart had identical pixels. Profile
switching reached the installed 640 × 480 Gold options and returned to
Cozy. Loading the visual pack again took about nine seconds on the busy
desktop during a concurrent compile and soak. On a separate fresh
launch, Enter on the Gold title opened the
German main page. With the pointer at (275, 116), all 307,200 pixels
matched the pre-change native capture.

The local review directory contains separate English and German images
and two silent X11 client recordings, 30 seconds on the main menu and
16 seconds navigating Campaigns, Options and Language. The 60 Hz
recording stream contains repeated frames under capture load. The
additional fixed-time render samples the native CPU framebuffer every
1/60 second, independent of X11 and encoder throughput. It is for
motion inspection. Use the live measurements to judge performance.

## Verification results

The initial 28 December 2026 run on the tree based on `d3a0c00`
produced the captures and performance measurements below.

| Check | Result |
| --- | --- |
| Formatting and lint | `cargo fmt --all --check` and `cargo clippy --workspace --all-targets --locked -- -D warnings` passed. |
| Ordinary suite | 474 passed, 174 ignored. The two installed Cozy checks also passed separately. Debug information and incremental builds were disabled for test and development profiles. |
| Release | `cargo build --release --locked` passed. The smoke-tested executable has SHA-256 `5dbeb841abd1a29cbbf0eb81f595814b3a24f129d6fe4f19542199d731421109`. |
| German installation | `cargo test --release --locked -- --include-ignored --nocapture` reported 648 passed and zero failures, including the 31 installed integration checks. The external SC-55 soundfont was available. See the private fixture exceptions below. |
| Gold and Cozy continuation | The paired replay test compared events, checkpoints and native save bytes, restored both sides at tick 50,000 and reached tick 100,000. Final CRC32 values were `65d8f0a4` on MISS200, `ebfa3606` on AKARTE07 and `16522e56` on KARTE01. |
| [Additional checks](../README.md#verify) | Baseline, routing, replay, viewport, delivery, timber, economy and campaign examples passed. The maritime, congestion, cancellation, repeated freight cuts and linked mills checks passed. Free Play and the second campaign session reached 100,000 ticks. |

The full-suite count includes tests that return early when a private
checkpoint is unavailable. The soldier, dispatch, defeat, occupation,
stranded, seafaring, expedition, service, archipelago, direct trade,
four-port trade and siege fixtures were not supplied to this run.
No private-save trace or new DOS comparison is claimed. Installed
game data, screenshots, recordings, test saves and logs remain outside
the repository. The local review folder is
`~/.local/share/settlers2-rs/review/M017.6-20261228/`.

### Review checks on 28 December

After the sampling, input and slot refresh fixes, formatting and
workspace Clippy passed again. The ordinary suite reported 475 passed
and 174 ignored. Both installed Cozy tests passed separately.
The German installation run reported 649 passed with zero failures,
including all 31 integration checks. The private fixture exceptions
above still apply. The 100,000-tick cross-profile check reproduced
all three initial save checksums. The examples, maritime and economy
stress checks, long Free Play and second campaign session passed again.
The [OpenGL pixel check](../README.md#verify) with `S2_GL_VERIFY=1`
passed at 533 × 333, 971 × 797 and 1920 × 1080 on the HD 520.

The rebuilt release was tested with isolated XDG paths at 854 × 480.
Its SHA-256 was
`9770bab1a76060511d5fe006281fe098d9b8c0eeb64e99b9900ba7fd83ed74ad`.
Removing a copy of the active slot after launch caused Continue to
report a load error and disappear. Restoring the file and opening
Load Game brought Continue back without moving focus off Load Game.
The next explicit Continue restored KARTE01 at tick 24. Switching to
Gold reached its German options. A fresh Gold run again matched the
pre-change native main menu in all 307,200 pixels.

For the resource failure test, the launcher read the installation
through a temporary directory of links. Hiding the temporary GFX link
after opening Options forced both language and style changes to fail.
Each showed its own localized error and left the selected setting
focused in the English Cozy menu. Restoring the link and pressing
Enter switched to German Gold in the same process.

## Physical X270 measurements

The original five-mode comparison below predates the sampling fixes.
The repeat software measurements follow it.

The test host was a ThinkPad X270 with an i5-6300U, 16 GB of RAM,
Intel HD Graphics 520, Debian XFCE and a 1920 × 1080 X11 desktop.
The release used Mesa hardware OpenGL. The normal desktop remained
active. Compilation, recording and the soak were paused or finished
during the five-mode measurement. The first four modes ran windowed.
Full HD used fullscreen with EGL swap interval 1. The measurements
include ordinary desktop contention and a single screenshot per mode.

| Framebuffer | Software mean | Software p95 | Software frames over 16.67 ms | GL CPU preparation | X11 FPS | Range of 120-frame averages |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 640 × 480 | 5.66 ms | 8.36 ms | 0 / 240 | 2.35 ms | 59.10 | 58.69–59.34 |
| 854 × 480 | 5.85 ms | 8.20 ms | 0 / 240 | 2.93 ms | 58.43 | 57.68–58.82 |
| 960 × 540 | 7.36 ms | 9.86 ms | 0 / 240 | 3.47 ms | 58.60 | 58.32–58.95 |
| 1280 × 720 | 15.35 ms | 23.20 ms | 78 / 240 | 5.50 ms | 56.28 | 55.09–57.04 |
| 1920 × 1080 | 26.12 ms | 31.40 ms | 240 / 240 | 12.13 ms | 51.25 | 47.69–53.37 |

The left columns come from the release example, linked to the optimized
library. Each row samples 240 warm frames with no presentation. The
right columns use the launcher with the hardware compositor. The first
120 frames are excluded. The next 480 frames per windowed mode and 360
frames at Full HD are combined by elapsed time. CPU preparation covers
the base layer, water, boats, particles and command preparation. The FPS
measurement also includes GPU work, uploads, window events and pacing.
It counts host submissions. It does not certify individual scanout times.

Profiling the initial software scene at Full HD identified branch
deformation and lattice sampling as the most expensive layers. A first
end-to-end run took 37.17 ms of CPU paint at 23.52 FPS. Fixed-point
filtering and deferring the ordered foreground to GL improved throughput.
**Stable 60 FPS remains open**, especially at Full HD. The smaller
windowed modes came closest. The hardware path has a separate shader
and texture cache for these layers. It does not change Gold's indexed
or RGB drawing programs.

### Software repeat after review

The same release example ran for 240 warm frames per mode after the
edge and mask corrections. These CPU timings exclude presentation.
Desktop load varied between runs. The X11 rates above apply only to
the initial measurement.

| Framebuffer | Mean | p95 | Frames over 16.67 ms |
| --- | ---: | ---: | ---: |
| 640 × 480 | 6.57 ms | 11.13 ms | 0 / 240 |
| 854 × 480 | 5.63 ms | 7.06 ms | 0 / 240 |
| 960 × 540 | 6.73 ms | 7.64 ms | 0 / 240 |
| 1280 × 720 | 11.62 ms | 13.13 ms | 0 / 240 |
| 1920 × 1080 | 30.87 ms | 40.49 ms | 240 / 240 |

### Memory and inactive presentation

In a separate 854 × 480 X11 run the first ten one-second resident
memory samples ranged from 251,988 to 251,992 KiB, including the
installation and driver. After minimizing the client, all 120 samples
were 251,988 KiB. Complete 120-frame intervals ran at 8.95–9.30 FPS
while minimized. The window still processes input and uses elapsed
time for the next visible frame.

The headless soak used `S2_MENU_FRAMES=3000` for five successive
modes in one process. It verified framebuffer identity across 15,000
draws. Sampling `/proc/PID/status` at half-second intervals gave
stable resident sizes of 36,968, 40,176, 41,024, 48,984 and 64,360 KiB
respectively after each resize. The last 247 samples at 1920 × 1080
were identical. No sustained growth appeared within a mode. The
process paused during dedicated performance measurements, so the
soak's wall times are unsuitable for benchmarking. Neither memory
observation rules out leaks in other paths.

## Remaining visual limitations

* The obscured roofs, sky, foliage and narrow gaps at the docks are
  reconstructions. The mill has one moving lattice. Fine rails may
  shimmer at low resolutions. The tower shadow uses an offset mask
  and the highlights on the rails rotate with the painting.
* The flex model anchors each cutout and delays the tips. It does
  not model every twig separately. Watch the branch silhouettes,
  flower edges and fine mooring lines for small seams.
* Water motion is confined to selected strips. Highlights and existing
  painted foam shift locally. The illustration has no fluid simulation.
  The scene omits birds to leave the skyline quiet.
* The 4:3 crop favors the mill and loses open water. Chapter, world,
  roster and file controls use their installed art. On short displays
  a full setup page can cover most of the animated scene. Opening new
  resources, changing language or resizing may pause presentation.
* Visual acceptance, comparison to any separate HTML build and the
  pending provenance review remain open.
