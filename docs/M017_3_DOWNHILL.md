# M017.3 · Downhill currents on Abenteuerland

27 December 2026 · [Original projection](ARCHAEOLOGY.md#m0173--greenland-lava) · [Initial lava pass](M017_3_LAVA.md) · [Artist controls](M017_1_COZY_PROFILE.md#lava-colors)

## What moves

The previous current crossed the whole pool in one direction. On the
western side of the Abenteuerland slope there is a hollow near (72,72).
Look for bright strands approaching from different sides, especially
above and below the ledge just east of the hollow. The rock silhouettes
stay fixed. Dark seams still pulse and bubbles drift with the melt.

This is an intentional Cozy Greenland rendering change. The existing
`[lava]` colors, material bindings, sight treatment and shared 30 Hz
clock still apply. The gradient is read from the same heights used to
draw terrain. There is no fluid state, erosion, new resource, gameplay
randomness or change to the map. A pool cannot fill, breach a bank or
carry an object. Hot streaks fade where currents converge. Level areas
with level neighbours have changing heat without a preferred drift.

## Mapping the slope to pixels

* For each painted triangle with volcanic weight, use the three masked
  elevations with the renderer's construction grade overrides. Fit a
  tangent at each corner from its six neighbours using wrapped heights
  and local offsets. A column is one unit and the row spacing is
  √3/2 on the staggered triangular lattice.
* Interpolate the corner gradients with the terrain's barycentric
  weights. Increase the contribution from the exact plane toward the
  centre, up to 50%. Descend in the map plane, correcting the row
  derivative by 4/3 for the squared spacing. At a ridge, remove the
  uphill component and allow a small bias down the local face.
* Project the resulting step with the existing column, row and
  elevation scales. A fall adds five vertical pixels per unit. On a
  northward descent the row offset can outweigh this shift, so the
  melt travels up the image. Speed depends on projected length and saturates
  below 13 native pixels per second. Check the packed step against
  the projected height gradient. Suppress a step if rounding would
  take it uphill on an almost edge-on face.
* Cache angle and speed in two bytes. Packing the vent offsets together
  and moving the fringe to the tag preserves the shared eight-byte
  terrain sample. A change to a grade within two edges of a volcanic
  corner can change a neighbouring tangent. Repaint the view in that
  case. Ordinary animation reads the cache without resampling terrain.
* A lazy, shared table of eight oriented 224 × 224 heat patterns costs
  401,408 bytes. The patterns average the same periodic noise along
  short lines. Interpolate adjacent orientations, warp around ledges,
  and transport two overlapping phases with the local velocity. A
  smooth handover every 64 frames limits stretching. Eight handovers
  close the loop exactly. Subpixel texture lookup leaves the native
  pixel grid and camera sampling intact.

For background on driving moving textures with a vector field see
Alex Vlachos, [Water Flow in Portal 2, SIGGRAPH 2010](https://www.advances.realtimerendering.com/s2010/index.html).
Here the renderer derives directions from local elevations, and builds
the heat patterns procedurally. No third-party artwork or code is used.

## Matched review

The baseline is the earlier animated Cozy lava working tree over
`22e42b9`, captured before editing the renderer. Both runs use the
same visual pack, installed `DATA/MAPS4/KARTE12.WLD`, seed 1234,
headquarters, open visibility, tick 30, palette step 0, German desktop,
camera (73,72), 200% zoom and 854 × 480 pixels. Only presentation time
advances. The comparison puts the full two views next to each other
with labels above them. Both start at frame zero and end at frame 511.
All captures and installed data stay outside the checkout.

With the [installation variables](../README.md#verify), run this once
per renderer and give each lossless stream a separate output path.

```sh
cargo build --release --locked --example shoreline
target/release/examples/shoreline slope 200 512 |
    ffmpeg -f image2pipe -framerate 30 -vcodec ppm -i pipe:0 \
        -an -c:v libx264rgb -preset ultrafast -qp 0 "$output"
```

To check direction independently of the cached angles, project the
non-level 0x10 lower and right faces anchored in columns 71–75, rows
69–74. At each rounded centroid use a 9 × 9 patch spaced two output
pixels apart. Sample the lossless green channel every fourth frame
and subtract each pixel's temporal mean to remove stationary features.
Use pixels with temporal standard deviation at least 12 and require
25 active samples. Fit one least-squares translation per patch from
centred spatial differences (±2 pixels) and time differences (±4
frames, wrapping). The sign of its dot product with the screen-space
height gradient from the three projected vertices gives the direction.
This measures apparent motion across the loop. A patch can include a
ledge or part of another face, especially on compressed slopes.

A second measurement uses the full interior of each projected
triangle. Keep one sample per native pixel only when its entire
difference stencil lies strictly inside the vertices and all five
spatial samples pass the same activity threshold. This avoids
averaging across nearby faces or fixed rock edges. Both methods
retained all 42 sloped faces. Cosine 1 means directly along the
steepest projected descent, 0 means along a contour.

| Region | Before downhill | After downhill | Before median cosine | After median cosine |
| --- | ---: | ---: | ---: | ---: |
| Centroid patch | 26/42 | 39/42 | 0.344 | 0.824 |
| Active face interior | 24/42 | 41/42 | 0.217 | 0.757 |

The three centre exceptions on right faces (73,70), (73,72) and
(73,73) all had downhill interior estimates. The first two patches
overlap ledges. The third crosses the edge of a steep face. The one
interior exception is the lower face at (74,73). Its projected
altitude at 200% is about 11 pixels with only 57 qualifying samples.
The estimated motion there was small and almost tangential (cosine
−0.054). The scene is an artistic cue. These measurements do not
guarantee that each bright pixel moves downhill in every frame.

The two individual silent H.264 recordings are nearest-neighbour
enlargements to 1708 × 960. The labelled comparison is 1708 × 560.
All three decode to 512 distinct frames at 30 fps (17.07 seconds).

## Verification

* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `cargo test --locked` passed. The default tests ran 425 library,
  34 client and one routing test. The synthetic checks cover the two
  triangle orientations, wrapped planes, masked heights, reversals,
  foreshortening, construction grades and all six zoom levels. A
  separate check compares forward and backward translations of the
  shaded pixels in four directions.
* Compared uncompressed frames at identical timestamps from the
  previous and current release examples. All 257 Roman I shore frames,
  257 Roman IV harbour frames and 64 Gold slope frames matched. For
  Cozy `slope`, `basin` and `island` at 200%, each of the first 512
  images was unique and frame 512 matched frame zero exactly.
* Launched the release client at 854 × 480 with the real map, Cozy,
  silent audio, private XDG directories and Xvfb. Paused with P,
  dragged northwest, zoomed twice with Page Up and inspected the
  slope. At tick 18, two frames 1.4 seconds apart differed at 120,808
  pixels. The camera returned to 100% and the client exited at the
  same tick.
* `cargo test --release --locked -- --include-ignored --nocapture`
  reported 539 library, 55 client, 28 installation and one routing
  test passed. The German installation and external soundfont were
  available. Optional private saves, physical display profiling and
  extended soak variables were unset. Some conditional tests return
  early without those inputs.
* `visual_lava_time_scroll_and_restore` exercised both (83,66) and
  (73,72). After changing the visual clock, zooming and panning, warm
  renders agreed with fresh views after restore. The saves matched
  byte for byte before and after 256 more simulation ticks. The three
  100,000-tick Gold and Cozy comparisons retained the earlier save
  checksums of `65d8f0a4` (MISS200), `ebfa3606` (AKARTE07) and
  `16522e56` (KARTE01).
* The release examples `baseline`, `routing`, `replay`, `viewport`,
  `delivery`, `timber`, `economy` and `campaign` ran successfully with
  their default inputs. The economy checkpoint at 10,000 remained
  `e4140427`.
* Built the standalone client with `cargo build --release`. In a clean
  640 × 480 Xvfb session, used **Optionen → Grafikstil → Cozy**,
  **Freies Spiel → karte12**, **Aufklärung → Aus** and **Spiel
  starten**. Paused at tick 49, used the arrow keys to reach the
  slope near (72,71), zoomed in twice and reset with 0. Frames
  captured 1.6 seconds apart at 200% differed at 117,839 pixels.
  The surroundings and basalt remained in place.

## Slope rendering cost

The i5-6300U measurements use the matched slope inputs on the same
host. Each run starts a new process and times one cold draw followed
by 120 warm calls to `draw_live`, excluding map loading, simulation,
presentation and encoding. The cold draw includes the initial table
build in the new renderer. The camera, game clock and palette are
fixed. The still control also freezes presentation time.

| Zoom | Current | Cold ms | Warm median ms | Warm p95 ms |
| --- | --- | ---: | ---: | ---: |
| 100% | Diagonal | 112.86 | 5.89 | 11.14 |
| 100% | Downhill | 174.51 | 7.59 | 12.02 |
| 100% | Downhill, still | 166.75 | 1.16 | 3.19 |
| 200% | Diagonal | 171.91 | 8.96 | 12.06 |
| 200% | Downhill | 385.56 | 15.99 | 22.42 |
| 200% | Downhill, still | 239.25 | 1.21 | 3.21 |

In this run, moving heat added about 1.7 ms at 100% and 7 ms at
200% relative to the diagonal renderer. The first draw can hitch.
The figures include other terrain work and host scheduling noise.
They do not measure live scrolling or a developed settlement.

```sh
app=target/release/examples/shoreline
for zoom in 200 100
do
    S2_BENCH=1 "$app" slope "$zoom" 121
    S2_BENCH=1 S2_STILL=1 "$app" slope "$zoom" 121
done
```
