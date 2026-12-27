# M017.3 · Optimizing downhill lava

27 December 2026 · [Slope and projection](M017_3_DOWNHILL.md) · [Raw timings](M017_3_LAVA_RENDERING.csv)

## Matched release draws

This comparison starts from the downhill renderer in `6b51bdc`. Both
versions use the same Cozy Greenland pack, German Abenteuerland
(`DATA/MAPS4/KARTE12.WLD`), camera (73,72), 854 × 480 desktop, open
visibility, seed 1234, game tick 30 and palette step zero. The only
clock advancing is the 30 Hz presentation clock.

The i5-6300U ran four pairs at each zoom. The starting version
alternated each round. Each process measured one cold draw, then
240 consecutive warm calls to `draw_live`. The table shows the
median of the four reported values for each metric, in milliseconds.
Timing ends at the final pixel buffer. Loading, output, encoding and
display are outside the measurement.

| Zoom | Cold before | Cold after | Median before | Median after | p95 before | p95 after | Median reduction |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 100% | 164.81 | 139.51 | 7.07 | 6.97 | 11.80 | 11.49 | 1.4% |
| 150% | 229.21 | 143.25 | 10.56 | 7.50 | 14.80 | 11.33 | 29.0% |
| 200% | 251.42 | 175.09 | 15.42 | 8.55 | 22.61 | 13.51 | 44.5% |

At 200% every pair improved the warm median. The p95 reduction was
40.2% across rounds, with a large exception in round three. The new
renderer recorded a 44.26 ms p95 and a 484.02 ms first draw in that
round. All runs are included. Hardware load and scheduling vary.
At 100% the small difference is within run-to-run variation. A
fixed view gives no guarantee of live frame rate while scrolling.

## What changed

The [Gold terrain projection](ARCHAEOLOGY.md#m0173--greenland-lava)
and the artistic gradient remain unchanged. At 200%, four display
pixels often share a native molten sample. Preparing the same melt
four times and evaluating two moving layers per copy was redundant.

* On a repaint, propagate only a fully opaque molten sample to the
  right, below or diagonally below if the native coordinate and
  original face record match. Keep writes inside the damage clip.
  Preparation leaves melted ground independent of the underlying
  painted art. Rock edges and surf still use the full detail.
* On an animated draw, reuse a completed colour only for equal
  molten records at magnified zoom. Equality includes both velocity
  components encoded as angle and speed, heat coordinates, base
  temperature, vent, seed and sight fringe. This works at partial
  blocks after scrolling. No pointers to neighbouring pixels survive
  a repaint.
* Compute the palette ramp, two phase origins, blend and gain once
  per frame on the first visible melt. The two samples still use
  integer bilinear interpolation and the same orientation blend.
  A bubble shares its velocity with its molten sample.
* Build the oriented heat table one scanline at a time. Extend the
  source rows by the filter radius so each tap reads a contiguous
  slice. Duplicate the first row and column of each finished
  orientation for interpolation across the wrap. This adds 3,592
  bytes to the single shared table (405,000 bytes in total). The
  terrain cache still uses eight bytes per logical pixel.

## Repeat the comparison

Use the [German installation variables](../README.md#verify).
Build the baseline and the optimization in separate checkouts with
`cargo build --release --locked --example shoreline`. Set `before`
and `after` to the absolute paths
of the two release examples, and run from the same project root.

```sh
unset S2_STILL S2_GOLD S2_BENCH
for round in 1 2 3 4
do
    if [ $((round % 2)) -eq 1 ]
    then
        set -- "$before" "$after"
    else
        set -- "$after" "$before"
    fi
    for zoom in 200 150 100
    do
        for app in "$@"
        do
            echo "$round $zoom $app"
            S2_BENCH=1 "$app" slope "$zoom" 241
        done
    done
done
```

For the two recordings, use the [lossless capture command](M017_3_DOWNHILL.md#matched-review)
with each binary and distinct paths. All 512 corresponding RGB
frames matched and every frame within each loop was unique. The
silent, individually encoded MP4s were also byte-identical. The
side-by-side recording labels each view with its separate benchmark
results. Playback is fixed at 30 fps. Captures stay outside Git.

## Code review and checks

* Reviewed the material and visibility checks, the scroll and zoom
  cache, the phase handover, bounds on the last row and column of
  the final orientation, and the rendering boundary with simulation.
  The original test varied its direction every row, so it only
  exercised horizontal reuse. Changed it to build coherent patches
  and require a matching 2 × 2 group. It compares a full repaint and
  overlapping clips to individual pixel preparation and scalar
  recolouring at both magnified zooms.
* The table test compares each direction against direct wrapped
  convolution at interior and edge points. The existing tests still
  check reversed gradients, grade changes, the sight fringe, all
  six zooms and the full clock period. Formatting, strict Clippy and
  `cargo test --locked` passed again after the test adjustment
  (427 library, 34 client and one routing test).
* In addition to the 512-frame comparison, checked 65 uncompressed
  frame pairs per other slope zoom, 129 each at `basin 200` and
  `island 200`, and 65 each at `vent 150`, `roman-i 100`, `harbor 200`
  and Gold `slope 200`. All 843 additional pairs matched. The next
  optimized slope frame after the loop matched frame zero exactly.
* `cargo test --release --locked -- --include-ignored --nocapture`
  reported 541 library, 55 client, 28 installation and one routing
  test passed with German Gold and the external soundfont. The release
  build started before the test-only patch described above. No
  production source changed during the run. Optional private saves,
  extended soaks and physical display settings were absent. Some
  conditional tests return early without them.
* Restored and freshly drawn views agreed across the six zoom levels
  on the slope and basin. The 256-tick save continuations and the
  three 100,000-tick Gold and Cozy comparisons agreed. Final checksums
  remained `65d8f0a4` (MISS200), `ebfa3606` (AKARTE07) and
  `16522e56` (KARTE01). The release examples `baseline`, `routing`,
  `replay`, `viewport`, `delivery`, `timber`, `economy` and `campaign`
  completed. The economy checkpoint at 10,000 remained `e4140427`.
* Built with `cargo build --release` and launched the native client
  at 640 × 480 with Xvfb, private settings and silent audio. Selected
  **Optionen → Grafikstil → Cozy**, **Freies Spiel → karte12** and
  **Aufklärung → Aus**. Started the game, paused at tick 49 and
  panned to the slope near (72,71). After two Page Up presses the
  lava moved while the simulation stayed paused. Two captures
  1.6 seconds apart differed at 117,599 pixels. Reset zoom and exited.
