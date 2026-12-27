# M017.4 · Complete Cozy Greenland Vegetation

27 December 2026 · [Roadmap](MILESTONES.md#visual-overhaul) ·
[Artist guide](M017_1_COZY_PROFILE.md) · [Source audit](ARCHAEOLOGY.md#m0174--greenland-vegetation)

Select **Optionen → Grafikstil → Cozy**, return to the menu, start
**Römische Kampagne** and dismiss the diary. Look west of the first
camp for the two green oaks. Pause with **P** to isolate the wind. The
pink sakura appears on cherry nodes only. **0** restores native zoom.
Original remains the default. No installed graphics are redistributed.

## Identity audit

**Verified original behavior.** The installed German 1.51 editor's
placement entries, decoded EDITIO icons, MAP_0_Z pictures and reconstructed
`toolTrees` agree. Kind order differs from icon order. The mixed-forest
and mixed-palm choices are placement tools. They do not add species.

| Kind | Editor | Tree | Base | Standing words | Planted by forester | Cut for wood |
|---:|---|---|---|---|---|---|
| 0 | io301 | Pine | C400 | C430–C437 | Yes | Yes |
| 1 | io306 | Birch | C440 | C470–C477 | Yes | Yes |
| 2 | io305 | Oak | C480 | C4B0–C4B7 | Yes | Yes |
| 3 | io308 | Palm 1 | C4C0 | C4F0–C4F7 | No | Yes |
| 4 | io302 | Palm 2 | C500 | C530–C537 | No | Yes |
| 5 | io303 | Pineapple | C540 | C570–C577 | No | No |
| 6 | io300 | Cypress | C580 | C5B0–C5B7 | Yes | Yes |
| 7 | io307 | Cherry | C5C0 | C5F0–C5F7 | Yes | Yes |
| 8 | io304 | Fir | C600 | C630–C637 | Yes | Yes |

**Observed original behavior.** On a disposable copy under DOSBox
Staging 0.83.0, the German editor showed “Palme” for each of the two
icons. Their order was confirmed by selecting the rightmost icon in
the first row and then the leftmost in the second row. The placement
words above follow the handlers and file data. No map was written back.

**Verified file evidence.** The low three tree bits give the phase.
The next bit marks felling. Bits 4 and 5 give the stage. Gold draws
eight standing pictures, three growth pictures and four felling pictures
per timber species. Both palms have growth pictures despite their exclusion
from planting. The pineapple slots after the standing loop are empty.
The installed tree table supplies forester candidates. The existing
worker selects among them and places the object. No decoration joins
that candidate set.

The [logical registry](../src/world/vegetation.rs) also covers all 21
plant decorations, both kinds of grain and the three fading pictures.
A scan of the 35 readable Greenland WORLD_V1.0 files found all nine
kinds, including 214 cherries. It found three instances of decoration
31 and one of 32. The native mission-list adapter resolves these dead
trees on set zero. No other texture set takes a replacement.

| Object words | Interpretation |
|---|---|
| C800, C801, C822 | Brown, red and smaller brown fungi |
| C805, C806, C81F, C820 | Fallen timber, standing snag and two mission dead trees |
| C809, C829 | Warm wildflowers and blue flowers |
| C80A, C810–C812 | Four bush sizes and forms, including berries and pink blossoms |
| C80C, C80D | Two cactus forms |
| C80E, C813, C814 | Tall, medium and small reeds |
| C80F, C828, C82A | Leafy grass, alpine grass and dry grass |
| D000–D003, D100–D103 | Two field strips from sowing to ripeness |
| D41F, D424, D429 | Stump and two stubbles after clearing timer bits 7–9 |

**Inferred behavior and art choices.** Editor groups and pictures
distinguish the undergrowth. Fine botanical names are descriptive.
Neither the editor nor the economic system specifies a collectible
berry. The feather and fan shapes follow the supplied direction.
A fern-like tuft represents the leafy grass. No independent bamboo,
agave, berry-yield or additional crop object was found. Terrain flowers
and marsh reeds already painted into M017.2 materials stay there.
Granite, pebbles, stones, skeletons, gates, wrecks, other mission props
and bones 47 and 48 keep their installed pictures.

## Artwork and runtime

The ZIP supplied the visual direction. Its pictures, web page and data
are not runtime inputs. Two text-only, transparent ImageGen studies
provided the new high-resolution botanical material. The [offline
compiler](../examples/flora.rs) samples individual crowns, holds roots
at the node, varies bough and frond motion, projects each of four
fall angles and adds a violet ground shadow. A separate pixel brush
sows two irregular arrangements of grain and redraws their stems,
heads and cut stalks through the same footprints. The original 4×
blossom, sapling and felling PNGs are byte-identical to M017.3, now
bound to cherry. The new sheets have 2× density. See the
[authoring prompts](M017_4_ART.md). Masters stay outside the checkout.

The host samples one standing pose every eight 30 Hz presentation
frames. The original phase and a stable node offset stagger the cycle.
The same wrapped tree has the same row. The original sakura sheet
includes the pink highlights, scattered petals and one intermittent
falling petal. No gameplay clock, RNG draw, worker script, occupancy
or save field changes. Growth, chop instructions, stump creation,
grain stages and harvest still come from the authoritative object word.

The manifest measures 12,107 bytes under the existing 16 KiB limit.
The old 8,388,608 source-pixel ceiling cannot fit the 14,298,280
decoded pixels. The new ceiling is 16,777,216. A separate 16,777,216
four-byte sample allowance checks every sprite level and optional
mask before allocation. The shipped pack uses 13,544,856 sprite samples
and 16,918,720 terrain samples. That is 121,854,304 bytes of level
payload before headers, decoder scratch space and runtime surfaces.
Per-file byte limits, dimensions, path restrictions, provenance checks,
cell visibility and hotspot bounds remain in force.

## Coverage

**Shift+F3** toggles the diagnostic. From All, three **Shift+F4**
presses reach Vegetation, the next reaches Trees. Further presses
isolate fungi, deadwood, flowers, bushes, cacti, reeds, grasses and grain.
Hover for the exact species, stage, row, cell and source. An omitted
stage exposes its named Gold pictures and shadows. Invalid declarations
still fail selection. The summary includes subgroups, so count individual
resource rows once. Suppressed Gold reserves do not count as fallbacks.

| Family | Independent cells including variants |
|---|---:|
| Trees | 253 |
| Fungi | 3 |
| Deadwood | 5 |
| Flowers | 2 |
| Bushes | 4 |
| Cacti | 2 |
| Reeds | 3 |
| Grasses | 3 |
| Grain and stubble | 10 |
| Total | 285 |

## Review and reproduction

Open `index.html` in the private review directory with a WebM-capable
browser. All requests are local. **Woodland** switches between an
in-memory grove, dense woodland and a coastal stand. **Trees** shows
both appearance rows. Select a frame to hold that pose while switching
variants. Omitted sheets are labelled as Gold fallbacks. **Understory
& grain** includes mission deadwood and both field types. **Before &
after** has a draggable divider and a Gold control. **Workers** seeks to
individual object changes. **Coverage** distinguishes bindings from
ones actually encountered by the camera runs. The gallery enlarges
the authored cells directly. Use the native captures to judge filtering,
terrain contact, overlap, lighting and scale.

Keep captures, CSV exports, recordings, the assembled gallery and any
installed reference material outside the checkout. The gallery template
has no bundled art. Reproduction requires the German installation,
Python 3.11 or later, ImageMagick and FFmpeg with libvpx.

First collect the old matrix from the unmodified M017.3 source and pack
at `7aac93b0981c8aa5bbafb1e4011576b325a2e917`. Use a fresh directory
for each review. The matrix creates its own destination. Retain the
previous pack separately for a same-binary timing control.

```sh
export S2_DATA="$HOME/Games/siedler2"
out=$(mktemp -d "$HOME/Pictures/greenland-XXXXXXXX")
mkdir -p "$out/work" "$out/media"
cp -R visuals/cozy "$out/work/previous-pack"
cargo run --release --locked --example visual_matrix -- "$out/work/base"
```

From M017.4 with the same environment and output directory, run the
following under Bash.

```sh
set -eo pipefail
cargo build --release --locked
cargo build --release --locked --example vegetation --example visual_matrix
target/release/examples/visual_matrix "$out/work/review"
app=target/release/settlers2-rs
"$app" --visual-profile cozy --asset-inventory "$out/inventory.csv"
"$app" --visual-profile gold --asset-inventory "$out/gold.csv"
capture=target/release/examples/vegetation
"$capture" registry > "$out/registry.csv"
for scene in mixed forest palms forestry harvest
do
    "$capture" "$scene" 2>"$out/$scene.log" |
        ffmpeg -loglevel error -nostdin -f rawvideo -pixel_format rgb24 \
        -video_size 854x480 -framerate 16 -i - -c:v libvpx-vp9 -b:v 0 \
        -crf 13 -row-mt 1 -threads 2 -speed 5 -pix_fmt yuv444p -an \
        "$out/media/$scene.webm"
    ffmpeg -loglevel error -i "$out/media/$scene.webm" -frames:v 1 \
        "$out/media/$scene.png"
done
python3 tools/vegetation_gallery.py "$out/work/base" "$out/work/review" "$out"
for image in "$out"/work/base/*gold*.ppm
do
    cmp "$image" "$out/work/review/${image##*/}"
done
```

**Native regression evidence.** The matrices use 854 × 480, seed 1234,
a fixed palette and initial ambient sample. The matched Roman I view
uses (33,39) at tick 30. Roman IV uses (91,54) and (105,66) at tick 30
in the settlement harness on MISS203. The industry control uses (9,51)
on AKARTE07 at tick 30,000. The separate coastal video centres on
(45,99) on MISS203. All 118 original-profile PPMs matched the pre-change
matrix byte for byte. These comparisons test the native Gold renderer.
The DOSBox observation above covers editor selections.

**Worker evidence.** The [capture example](../examples/vegetation.rs)
starts a 32 × 32 empty meadow with normal stock and seed 1234. It
issues road and founding commands for a forester and woodcutter or
a farm, detects the first completed harvest, then reruns the same
commands with the camera fixed at that node. Each run chose (19,14).
The recordings retain every object transition, accelerate long waits
and use two frames per tick around planting and cutting. Worker views
are at 200% for inspection. The three woodland videos use 100%.

| Replay | Object transitions by tick |
|---|---|
| Pine | 1308 C407, 1566 C417, 2078 C427, 2590 C437 |
| Woodcutting | 2828 C40F, 2829 C41F, 2830 C42F, 2831 C43F, 2843 D79F |
| Grain | 3081 D100, 3116 D101, 3884 D102, 4652 D103 |
| Harvest | 4846 D6A9, 4879 D629, same stubble with less time remaining |

The worker recordings cover one naturally selected tree and field.
The gallery shows the remaining species and stages in isolation.
The mixed grove layout exists only in the capture example.

## Normal zoom on the X270

Use the same release executable for both packs. The previous pack
therefore also runs on the current presentation clock. This isolates
the cost of resolving and painting the larger set of sprites. The
benchmark excludes installation and pack loading from draw times.
Maximum resident size includes them.

```sh
for pack in "$out/work/previous-pack" visuals/cozy visuals/cozy "$out/work/previous-pack"
do
    S2_PACK="$pack" /usr/bin/time -f 'peak KiB %M' "$capture" bench
done
```

The headless world renderer uses the dense Roman IV view at (91,54),
854 × 480 at 100%, 256 draws, 16 warmups and one sixteenth of a second
of presentation time between samples. Record median and 95th percentile
draw time from the remaining 240 observations. Keep both the simulation
phase and the palette fixed. The benchmark includes neither compositing
the game desktop nor presenting to a physical display.

Measured on the ThinkPad X270, Core i5-6300U, after compilation,
recording and the test suite had finished. The two ranges overlap.
The median stayed close to 4.9 ms. Peak resident memory rose by about
47 MiB, consistent with the increase in cached levels. These short
samples cannot establish a speedup or predict fullscreen frame rates.

| In order | Median ms | P95 ms | Peak KiB |
|---|---:|---:|---:|
| M017.3 pack | 4.879 | 8.015 | 99,408 |
| M017.4 pack | 4.672 | 7.376 | 147,668 |
| M017.4 pack | 5.086 | 9.823 | 147,576 |
| M017.3 pack | 4.894 | 9.517 | 99,252 |

## Verification · 27 December 2026

* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `cargo test --locked` passed. The default run reported 464 passes.
  New checks cover stage decoding, fade timers, mapping, role admission
  and rejection before a compiled sprite would exceed its allowance.
* With German Gold and the external SC-55 soundfont,
  `cargo test --release --locked -- --include-ignored --nocapture`
  reported 544 library, 55 client, 29 installation and one routing test
  passed. The FluidSynth control ran. Conditional private-save,
  source-master and physical display probes can return early without
  their individual settings. Those inputs were not supplied.
* A [partial-pack installation test](../tests/installation.rs) loads only
  the mature oak strip. Without either ambient terrain effect the
  paused frame remained unchanged at 266 ms, advanced at 267 ms and
  returned to its original pixels at 2,134 ms. The tree filter reported
  16 independent oak cells. Growth, felling and stubble still had their
  original picture and shadow bindings.
* The artwork check decoded all 51 strips. It verified the selected
  pictures at every zoom, distinct poses at native scale and fixed
  root pixels in the standing loops. All 48 generated sheets matched
  a rebuild from the two recorded studies. The previous pack supplied
  the byte comparison for the three cherry sheets.
* An inland control removed water and lava from an in-memory copy.
  Varying presentation time changed stationary Cozy foliage and left
  Gold unchanged. Moving the camera, restoring from save and rebuilding
  cold agreed at all six zooms. The 256 subsequent simulation steps,
  checkpoints and encoded saves matched. The paired 100,000-tick
  profile runs preserved CRC32 `65d8f0a4` on MISS200, `ebfa3606` on
  AKARTE07 and `16522e56` on KARTE01. The first run felled 12 trees.
* Ran the [extended installation checks](../README.md#verify) with
  `S2_MARITIME_SOAK=1` for sustained iron ore, inland orders and trade
  cycles, `S2_LARGE_SOAK=1` for congestion, repeated freight cuts and
  linked mills, and `S2_FREE_TICKS=100000` for the free settlements
  continuation. All passed. The 100-mill case finished 100,000 ticks,
  1,104 staffed roads and 1,299 deliveries with no 2,400-tick stalls
  remaining. Campaign session 2 reached tick 100,000 without a rejected
  command.
* Tested the launcher in a private 640 × 480 Xvfb window with silent
  audio. Chose Cozy through **Optionen**, launched Roman I, dismissed
  the diary, paused at tick 22 and toggled coverage. The hover over
  the western oak reported `oak.mature.v0.f2`. The Trees HUD showed
  20 independent visible bindings, zero Gold, zero temporary and zero
  missing. While paused, two samples of the crown differed in 1,811
  pixels of a 64 × 70 crop. Turned coverage off, zoomed and reset.
* In a fresh private state directory, opened **Spiel speichern?** with
  Ctrl+S while paused and clicked the first slot. Both a default-profile
  launch and an explicit Cozy launch with `--load` resumed that file
  at tick 28 on MISS200. Repeated with the final release using **1**
  followed by **Enter**. Both methods wrote the same save with payload
  CRC32 `ec45fa6e`. Both profile loads preserved the file and advanced
  to tick 52 before the final pause.
* The worker captures show the cutter at the trunk and the farmer on
  the field. The painter still composites each replacement at its
  original node in the existing projected pass. The forest, field and
  roadside comparisons exercise overlap. They do not exhaust every
  slope, occlusion or possible map placement.
* Repeated the full 472-image capture matrix with the release example.
  The four sets of 118 matched the review build byte for byte. All 118
  Gold views also matched the M017.3 control. No physical fullscreen or
  high-zoom timing run was made.
* The final inventory showed 285 independent set-zero vegetation cells
  and no active Gold dependency in that group. The Gold control resolved
  160 pictures and 160 shadows. Inventories for sets one and two matched
  across both profiles. The camera reports encountered 128 distinct
  vegetation cells. In a separate partial pack, omitting `fir.growing`
  and `stubble2` exposed exactly the three named growth pictures and one
  stubble picture with their four Gold shadows. In Firefox, 27 checks
  covered species and frame selection, switching variants on a held
  pose, the comparison divider, worker seeking, the crop list and
  coverage filters. Nine additional checks used only the oak sheet
  to verify that omitted roles remain visible as Gold fallbacks.
  The large preview repaints when a selected sheet finishes loading.
* The [standard release examples](../README.md#verify) `baseline`,
  `routing`, `replay`, `viewport`, `delivery`, `timber`, `economy` and
  `campaign` all completed. The economy checkpoint at 10,000 remained
  `e4140427`. Built the native client with `cargo build --release`.
  The resulting `target/release/settlers2-rs` had SHA-256
  `1c8608740645d5c1bd30340c3e5435f26e48faa1d8356e35064ee8e7e2f742df`.
