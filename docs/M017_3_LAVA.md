# M017.3 · Animated lava in Cozy Greenland

27 December 2026 · [Drawing evidence](ARCHAEOLOGY.md#m0173--greenland-lava) · [Artist controls](M017_1_COZY_PROFILE.md#lava-colors) · [Ambient clock](M017_3_SHORELINE.md#scope-and-method)

This report records the first, diagonal current and its static
baseline. The [downhill refinement](M017_3_DOWNHILL.md) supersedes
the direction, heat animation, cached current and timing measurements
for the Abenteuerland slope.

## Appearance and scope

The private Cozy Lava still and eight-second clip show a bright,
slow current passing stationary rocks, darker ledges, hairline
glow and scattered bubbles. The implementation uses original
procedural drawing and the existing Cozy materials. No pixels or
frames from either reference are bundled.

**Intentional presentation difference.** The opt-in Greenland
pack enables the effect with `[lava]`. The existing 0x10, 0x14,
0x15 and 0x16 bindings retain distinct base images. Only bound
volcanic selectors contribute heat. The last three have a cooler
basalt, cinder or hotter magma treatment. Their appearance is an
artist choice. Only 0x10 occurred on the ordinary installed Greenland
landscapes. The unnamed 0x11 has its own role. Gold, the other
landscape sets and packs without the table keep their previous
materials and palette handling.

At each projected vertex, each of six incident volcanic faces
contributes 40 to a visual weight. Interpolation gives a smooth
transition into nearby terrain. A lower bound proportional to the
smallest barycentric coordinate keeps the centre of an isolated
volcanic face hot. The contribution falls to zero on its edges.
The sight mask, coast and existing sprite ordering still apply.
The bank may tint neighbouring ground. Terrain selectors, elevation,
sites, roads, navigation, resources and saved state never read this
weight. No new object or particle enters the simulation.

The crust uses the difference between squared distances to two
nearby points on a staggered, perturbed lattice. This follows the
cellular texturing principle in Steven Worley's
[A Cellular Texture Basis Function](https://cedric.cnam.fr/~cubaud/PROCEDURAL/worley.pdf).
A local height and a warm lower rim suggest rock thickness. A subset
of centres forms outcrops in the pool. The transverse current bends
around them. Two phase speeds carry amber and gold highlights
through the red-orange gradient. Seams heat up at different times.
Each 56 × 28 native-pixel region has its own vent phase. A bubble
grows for 33 frames, then its ring expands and fades for 19 frames.
The diagonal direction is artistic. A steep slope can appear to
flow uphill, and very small pools can have little exposed melt.

## Cache and playback

The terrain cache retains one eight-byte slot per logical pixel,
shared with the shore. There is no extra full-size lava surface.
The rasterizer records a face only when it paints a pixel. Preparation
replaces that record with empty space, a wave, rock or molten flow.
A second overlapping damage strip skips prepared records. Panning,
reveals and zoom changes use the same path as terrain. Only the coast
requires a distance field. The cached flow holds two coordinates,
local heat, two offsets to a vent and its phase.

The host passes the same 30 Hz presentation time to the main view
and watch window. Advancing visual time recolors the cached ground
before roads and objects. Pause and speed controls affect the game
clock independently. The 512-frame cycle lasts about 17.07 seconds.
Visual coordinates are canonical map pixels. Integer cycle counts
and lattice periods close over both map axes. No gameplay RNG is
consulted. Restoring a game can start the visual clock at zero.

## Repeat the captures

Set the [installation variables](../README.md#verify). The baseline
was the working tree with the M017.3 shore over `22e42b9`, before
the lava changes. The extra cameras in `examples/shoreline.rs` were
built against that renderer and its untouched pack first. Use the
same example against both trees. To check the static fallback in
the current tree, copy the pack outside the checkout and omit just
the `[lava]` table in that copy. Launch the client with the copied
pack using `--visual-profile cozy --visual-pack DIR`.

The examples use the actual German maps, a headquarters with open
visibility, seed 1234, game tick 30, palette step 0, the German desktop
and 854 × 480 logical pixels. Roman X is a landscape inspection with
the campaign script and fog absent. All coordinates refer to the
original map. The recordings hold game time fixed to isolate the
environment. The Island of Hills recording also shows moving surf.

| View | Map | Centre | Zoom | Inspection |
| --- | --- | --- | ---: | --- |
| basin | MAPS4/KARTE12 | 83,66 | 100%, 200% | Large pool and foreground granite |
| slope | MAPS4/KARTE12 | 73,72 | 200% | Elevation variation and hot channels |
| vent | MAPS4/KARTE12 | 77,45 | 200% | Steep sides and exposed ledges |
| island | MAPS3/AKARTE00 | 113,113 | 200% | 19 volcanic faces close to surf |
| roman-x | MAPS/MISS209 | 82,69 | 200% | Six volcanic faces in snow |

The three Abenteuerland sites account for 127 faces. The remaining
six of the 158 are on MAPS3/AKARTE01. The comparison also includes
nonvolcanic controls on Roman I and IV.

Run in Bash with an unused private directory per build. Keep all
PNG and movie files outside the repository.

```sh
cargo build --release --locked --example shoreline
app=target/release/examples/shoreline
out=$(mktemp -d)
for view in 'basin 200' 'basin 100' 'slope 200' 'vent 200' 'island 200' 'roman-x 200' 'roman-i 100' 'harbor 100'
do
    "$app" $view | convert ppm:- "$out/${view/ /-}.png"
    S2_GOLD=1 "$app" $view | convert ppm:- "$out/${view/ /-}-gold.png"
done
for view in basin island
do
    "$app" "$view" 200 512 | ffmpeg -f image2pipe -framerate 30 -vcodec ppm -i pipe:0 \
        -an -vf 'scale=iw*2:ih*2:flags=neighbor' -c:v libx264 -preset veryfast \
        -crf 14 -pix_fmt yuv420p -threads 2 -movflags +faststart "$out/$view-200.mp4"
done
```

## Verification

* `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings`
  passed. `cargo test --locked` passed 421 library, 34 client and one
  routing test. Synthetic checks cover the four volcanic roles, the
  excluded 0x11, both map periods, a sheet with odd width, sight
  fringe, all six zooms and the full 512-frame cycle. Pack tests
  exercise missing bindings, unsupported settings, out-of-range
  colors and exclusion from other terrain sets.
* Built with `cargo build --release --locked --example shoreline --bin settlers2-rs`
  and `cargo build --release`. Compared eight pairs of Gold images
  by decoded pixel value. Each pair matched. Repeated the basin
  with the pre-lava Cozy pack and obtained the old static pixels.
  Removing just the coast table from the new pack left the new basin
  unchanged. The asset inventory associates the four Greenland
  volcanic roles with their PNG and lava colors. The other sets
  retain installed pages.
* Compared each of 257 consecutive uncompressed frames on the
  Roman I beach and Roman IV harbour to the previous shoreline
  renderer at matching timestamps. All 514 pairs matched. The
  basin and island each had 512 unique images followed by an exact
  repeat of frame zero. Reviewed six Cozy before-and-after pairs and
  sampled the two decoded H.264 recordings. Both have 512 distinct
  frames at 1708 × 960 and 30 fps. Encoding uses a twofold nearest
  enlargement. The PNGs are the lossless references.
* Ran the standalone release using a private XDG environment,
  Xvfb, X11 shared memory and silent audio. At 640 × 480, chose
  **Optionen → Grafikstil → Cozy** from Original, returned to
  **Freies Spiel**, selected **karte12** (Abenteuerland), set
  **Aufklärung** to **Aus**, kept the ordered starts and clicked
  **Spiel starten**. Paused with P, panned northwest from the first
  headquarters to (83,67), magnified twice with Page Up and reset
  with 0. Captures 1.6 seconds apart at tick 50 differed at 166,907
  pixels. The molten surface moved while granite and ledges stayed
  fixed. In a separate 854 × 480 launch with `--play`, the terrain
  inspection label identified `greenland.lava.10` as independent.
  The HUD reported two independent terrain bindings and zero Gold,
  provisional or missing. Disabled coverage and exited at tick 18.
* `cargo test --release --locked -- --include-ignored --nocapture`
  reported 535 library, 55 client, 28 installation and one routing
  test passed. The external soundfont and German installation were
  available. Private-save, display and extended soak options were
  unset. Tests that require those inputs can return early.
  `visual_lava_time_scroll_and_restore` and the matching shoreline
  check changed visual time, rewound it, compared scrolled and cold
  views after save restoration at each zoom, checked identical save
  bytes and continued both games for 256 ticks. Three paired Gold
  and Cozy continuations compared exact saves every 5,000 ticks,
  swapped saves at 50,000 and ended at 100,000 with CRC32 values
  `65d8f0a4` (MISS200), `ebfa3606` (AKARTE07) and `16522e56`
  (KARTE01). These are the same values as the shoreline pass.
* The release examples `baseline`, `routing`, `replay`, `viewport`,
  `delivery`, `timber`, `economy` and `campaign` completed with
  their default inputs. The economy checkpoint at 10,000 remained
  `e4140427`.

## Rendering cost

On the i5-6300U, measured `draw_live` through the final pixel buffer
with the camera and game tick fixed at the comparison inputs. One
cold draw precedes 120 warm draws per run. Both runs use Cozy lava.
Only the presentation clock changes in the moving run. Times in ms
exclude loading, simulation, display and recording. The island also
draws waves. These measurements do not establish live frame rates
while scrolling or playing a developed settlement.

| View | Zoom | Fixed median | Fixed p95 | Moving first draw | Moving median | Moving p95 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Basin | 100% | 1.08 | 1.83 | 108.38 | 5.20 | 7.71 |
| Basin | 200% | 1.06 | 1.49 | 170.51 | 9.04 | 11.31 |
| Island | 100% | 1.05 | 1.57 | 124.43 | 12.61 | 15.03 |
| Island | 200% | 1.03 | 1.47 | 149.09 | 11.67 | 14.77 |

```sh
app=target/release/examples/shoreline
for view in basin island
do
    for zoom in 100 200
    do
        S2_BENCH=1 S2_STILL=1 "$app" "$view" "$zoom" 121
        S2_BENCH=1 "$app" "$view" "$zoom" 121
    done
done
```
