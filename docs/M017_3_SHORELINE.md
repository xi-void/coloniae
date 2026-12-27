# M017.3 · Cozy shoreline and surf

27 December 2026 · baseline `22e42b9` · [Map evidence](ARCHAEOLOGY.md#m0173--where-a-shore-is-drawn) · [Artist controls](M017_1_COZY_PROFILE.md#coastal-colors)

## Scope and method

This is the coastal part of M017.3. The starting Cozy pack used the
installed water, cycling indices and edge wedges. The supplied visual
study informed the mint shallows, blue distance, warm sand, broken wash
and moving light. No reference pixels, frames or map data enter the pack.
Gold stays the default. Lava, vegetation, ships and gameplay are outside
this change.

**Intentional presentation difference.** On Greenland with a `[coast]`
table, collect the incident wet/dry changes at each node. The picture
mask groups 05, 06 and 13 hex without merging their terrain records.
Use the same stagger, elevation and construction grades as the terrain
projection. Keep neighbouring coordinates unwrapped during fitting.
A regular turn joins the midpoints of its two boundary edges with a
cubic Bézier. The two handles point toward the old vertex, so adjacent
curves meet along their shared edge. Use six chords per bend. Retain
straight portions at single-face tips and within one node of a harbour.
At a junction with more than two legs all branches retain the map vertex.

The resulting curve has a signed distance field at four native pixels
per sample. A second grid at fourteen pixels per sample extends the
depth estimate to 168 pixels offshore. Both repeat exactly in both map
periods. Resolve the sign from the oriented coast within fifteen pixels
and use the painted face farther away. Interpolate distances before
color selection. The final shoreline is a pixel threshold. A small
world-anchored offset and a wash with four pixels of travel to either
side break the regular spacing. Bank colors extend inland past the
normal cut. Sand shows through the shallows, wet ground darkens behind
a departing crest, and cells of light fade with increasing depth.

**Cache and time.** Build the fields at first use. Check the coastal
vertices again when a grade or the explored count changes. Rebuild on
a changed coastal elevation or visibility. Corners outside the explored
area and its immediate fringe supply no depth cues. Pixels outside the
normal sight mask stay hidden. Panning reuses the terrain cache and
prepares only newly exposed or damaged samples. Each cached terrain
view adds eight bytes per logical pixel, about 3.13 MiB at 854 × 480.
For a 256-square map the two distance grids and the bank weights use
about 19.4 MiB plus a list of coastal vertices. No distance field is
built without the opt-in table.

`Renderer::ambient_time` takes an absolute duration, sampled at 30 Hz.
The host supplies unscaled elapsed time and caps a single visual advance
at 250 ms. Waves continue during pause. World ticks retain their own
accumulator. On a new visual frame the renderer restores the substrate,
applies wave colors, then paints roads, borders, objects and desktop.
The watch window shares the field and timestamp. Gold, the minimap,
cursor picking, build checks, territory, fishing, routes and save
encoding receive no fitted geometry or visual time.

## Repeat the comparison

Use the [installation variables](../README.md#verify) and an unused
directory outside the checkout. The review files contain installed
artwork. Keep them private. Build the new capture example against the
previous library first, omitting only the call to `ambient_time`, and
keep the matching baseline pack. Use the same camera arguments on both
builds. In each project root run the following with a distinct output
directory.

```sh
cargo build --release --locked --example shoreline
app=target/release/examples/shoreline
out=$(mktemp -d)
for view in 'roman-i 100' 'roman-i 200' 'islands 75' 'harbor 100' 'inlet 100' 'rocks 100' 'wrap 50'
do
    "$app" $view | convert ppm:- "$out/${view/ /-}.png"
    S2_GOLD=1 "$app" $view | convert ppm:- "$out/${view/ /-}-gold.png"
done
```

All inputs use German data, 854 × 480, seed 1234, tick 30, palette
step zero and the same frame and controls. The Roman I mission dismisses
the opening diary and frames the west beach using (33,39) plus a native
pan of (−369,36). That aligns the tent, border and palms with the supplied
desktop capture. The private pair uses the logical game image, without
the desktop pointer or external overlays. Roman IV uses the installed
MISS203 landscape with a headquarters and open visibility so the whole
coastline can be compared.

| Camera | Node | Zoom | Inspection |
| --- | --- | ---: | --- |
| roman-i | 33,39 plus pan | 100%, 200% | Repeated teeth, palms, fog fringe |
| islands | 18,65 | 75% | Small islands, sand spits and rocks |
| harbor | 39,39 | 100% | Narrow passage near the harbour marker at 39,35 |
| inlet | 24,82 | 100% | Curved bay and land connection |
| rocks | 63,34 | 100% | Snow, rock and sand |
| wrap | 0,35 | 50% | Wrapped western edge |

For an isolated animation recording, hold the simulation fixed, pass
the desired number of frames as the third argument and pipe the live
CPU output directly to ffmpeg. A 256-frame cycle lasts 8.53 seconds.
The twofold nearest enlargement preserves logical pixel boundaries.

```sh
"$app" roman-i 100 256 | ffmpeg -f image2pipe -framerate 30 -vcodec ppm -i pipe:0 \
    -an -vf 'scale=iw*2:ih*2:flags=neighbor' -c:v libx264 -preset veryfast \
    -crf 15 -pix_fmt yuv420p -threads 2 -movflags +faststart "$out/roman-i-100.mp4"
```

## Displacement check

Independently enumerated the installed face rings on the two original
maps with no grading, including areas outside the starting view. For
each ordinary two-leg corner take the shortest distance from its
projected node to the six fitted chords. With the old vertex as origin
and the two edge midpoints as vectors, multiply both by reach. Use
those points as the curve endpoints and multiply them by (1 − handle)
for the corresponding controls. Evaluate at sixths and project the
origin onto each clamped segment. Junction legs still meet at the
original vertex. The maxima below are native pixels **before** field
interpolation, irregularity, run-up or foam. They measure corner
movement. Individual pixels can move farther during a wave.

| Kind | Reach | Handle | Roman I count | Max | Roman IV count | Max |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ordinary bend or straight | 1 | 0.31 | 255 | 10.97 | 1,430 | 14.11 |
| Single-face tip | 0.72 | 0.60 | 23 | 9.13 | 307 | 10.11 |
| Harbour neighbourhood | 0.30 | 0.70 | 0 | – | 39 | 3.15 |
| Branch | – | – | 0 | – | 17 | 0 |

A harbour takes precedence over a single-face tip. A branch takes
precedence over both. Border markers may stand in the wash. An extreme
projected slope, a narrow gap or a site can retain a sharper corner
than the open beach. These are native comparisons. No new DOS pixel
match is claimed for a Cozy effect.

## Verification

* `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings`
  passed. `cargo test --locked` passed 418 library, 34 executable and one
  integration test. The four shoreline unit tests cover both face
  orientations, all three water selectors, single-face islands and pools,
  one-row land and water connections, a harbour, a four-way junction,
  two-axis wrap and an identical animated transect at all six zooms.
* With German Gold and the external soundfont,
  `cargo test --locked --test installation -- --ignored` passed 28 tests.
  `cargo test --locked --lib visual_shoreline_time_scroll_and_restore -- --ignored`
  passed. At a fixed game tick, advancing visual time changed Cozy and
  left Gold unchanged. Rewinding restored the first image. Panned frames
  matched cold renders after save restoration at every zoom. The saved
  bytes were identical before and after rendering. Two continuations
  matched after another 256 ticks.
* `cargo test --release --locked -- --include-ignored --nocapture`
  reported 531 library, 55 executable, 28 installation and one routing
  test passed. Tests conditional on private save paths or optional
  display and soak settings can return early. Those paths were unset.
  The three paired 100,000-tick Gold and Cozy runs compared events,
  checkpoints and exact save bytes every 5,000 ticks and swapped saves
  at 50,000. Final CRC32 values were `65d8f0a4` on the MISS200 timber
  control, `ebfa3606` on AKARTE07 and `16522e56` on KARTE01.
* Built the client and capture tool with
  `cargo build --release --locked --example shoreline --bin settlers2-rs`.
  Compared seven pairs of Gold images by decoded pixel value. All had
  zero differing pixels. Reviewed seven Cozy pairs, including the
  western edge of Roman IV. The first pass left pale triangles on
  snowy banks and too many equally spaced glints. Extending the bank
  color beyond the cut, carrying land type into the shallows and
  breaking up the glints addressed those cases. Decoded the four
  private H.264 recordings at 1708 × 960 and 30 fps. Each had 256
  distinct frames. The clips isolate one environmental loop at a fixed
  tick. They do not measure display throughput.
* Ran the native release with private XDG directories, Xvfb, X11 shared
  memory and silent audio. At 640 × 480, selected Grafikstil from its
  default Original, returned to the main menu, started Roman I, closed
  the diary, paused, panned west and switched coverage on, through
  Terrain to Water and off. The Water HUD reported two independent
  bindings and zero Gold, provisional or missing. Repeated the
  854 × 480 smoke test after `cargo build --release`. The client
  stayed at tick 21 while the water moved. Two captures 1.3 seconds
  apart differed at 91,509 pixels. Page Up magnified the same shore
  and 0 restored normal zoom. Headless inventory lists
  face.05, face.06, face.13 and greenland.shore for the Greenland
  water treatment. The adapter still lists the installed fallback
  edge. No other terrain set gained a new binding.
* Ran the release examples `baseline`, `routing`, `replay`, `viewport`,
  `delivery`, `timber`, `economy` and `campaign` with their default
  workloads. All completed. The replay processed 3,490,560 commands in
  1,163,520 ticks. The economy checkpoint at 10,000 was `e4140427`.

## Rendering cost

On the i5-6300U, used the release example with the same 854 × 480
inputs as the comparisons. The still and animated runs both use
the new coast. The first draw includes the field and the uncached
view. The remaining 120 draws reuse the same terrain with either a
fixed presentation time or a new phase every frame. Times in ms
cover `draw_live` through the final pixel buffer. They exclude loading,
simulation steps, presentation and video encoding.

| Scene at 100% | Time | First draw | Warm median | Warm p95 |
| --- | --- | ---: | ---: | ---: |
| Roman I beach | Fixed | 84.31 | 1.60 | 3.34 |
| Roman I beach | Moving | 68.81 | 6.79 | 9.23 |
| Roman IV passage | Fixed | 147.93 | 1.38 | 3.19 |
| Roman IV passage | Moving | 164.32 | 11.03 | 14.93 |

```sh
app=target/release/examples/shoreline
for view in roman-i harbor
do
    S2_BENCH=1 S2_STILL=1 "$app" "$view" 100 121
    S2_BENCH=1 "$app" "$view" 100 121
done
```

The moving pass includes recompositing roads, objects and UI over the
water. The cold cost can recur on a coastal reveal or grade change.
These two stationary views do not establish frame rates during a pan,
at Full HD or in a large settlement.
