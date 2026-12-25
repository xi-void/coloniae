# M013 · Pack donkey cargo

**25 December 2026.** The large object on the animal was the same picture
used for a ware waiting at a flag. Gold has separate, smaller cargo sprites.
The native renderer already used Gold's walking bodies, directional
shadow masks and attachment coordinates.

## Verified original behaviour

The references below use the reconstruction and the [German Gold build
identified in M013](M013_VERIFICATION.md). All file offsets refer to the
installed `S2.EXE`. The external files were read only.

* `game/road_carrier.cpp:269–288,350–380` links pickup, exchange and final
  delivery to a transport. `game/mapdraw.cpp:819,985–1051,1153–1169`
  resolves the carried ware from that transport for a loaded road donkey
  or a road carrier taking the load to the door. A reserved pickup does
  not draw cargo. Native rendering uses the worker's actual cargo ID.
* `game/mapdraw.cpp:1052–1113,1135–1152` projects the step before drawing.
  Gold uses the global phase for a moving, unblocked figure and frame 6
  when standing. Full detail selects one of eight frames for each of the
  six directions. The low-memory Y lists halve the phase choices through
  a mask. This check uses the normal Z lists from `game/gamectl.cpp:538`.
* `include/shapes.hpp:44–46,52–56` and `game/mapdraw.cpp:94–115,1140–1169`
  establish the draw order. Remap the ground under the directional shadow,
  then draw the ordinary donkey at slot `2000 + direction × 8 + frame`.
  Empty and loaded poses use that same body. The six shadow indices at
  file offset `0x1c864c` use the three masks beginning at 2048 twice.
  The type 7 shadow uses shade 0, scaling RGB by 192/256 and remapping
  to the palette (`game/gamectl.cpp:211–220`, `game/palette.cpp:109–125,418–430`).
* `game/gametabs.cpp:129–162` and the 31 five-byte records at `0x1cb4b8`
  map each material to a carry picture. The last layer is a type 2 cargo
  sprite from `2350 + carryPic`. The flag in `game/mapdraw.cpp:784–813`
  uses `2200 + carryPic`. Boats also use the cargo bank at line 1126.
  None of these donkey layers uses a player colour remap. There is no
  second body pass, cargo shadow, scale operation or cargo occlusion mask.
* The two signed 16-bit tables at `0x1c8658` and `0x1c86b8` give the
  cargo anchor for a body at (140, 80). Subtract that origin and add
  the projected figure position. The archive's own hotspot then places
  the top left of each picture, including the cargo. Only opaque runs
  replace earlier pixels. See `game/bob.cpp:236–269,325–327,686–688`.
  The Z lists for all three terrain sets contain every selected picture.

## Native comparison

The map reader now decodes the cargo slots through the highest carry picture
used by the supported German installation. Worker loading validates both
sprite banks. The donkey painter uses the cargo bank and hides the
animal inside a building at the end of the entry step.
No worker, route, promotion, stock, timing or save logic changed.

The table reports opaque logical pixels from the Z list, before any
overlap. The same counts occurred on all three sets. A separate local
reader counted coverage directly from the packed sprite rows.

| Ware | Flag sprite previously used | Cargo sprite | Pixels before | Pixels after |
| --- | ---: | ---: | ---: | ---: |
| Log | 2222 | 2372 | 127 | 31 |
| Boards | 2223 | 2373 | 134 | 30 |
| Stone | 2224 | 2374 | 72 | 26 |
| Bread | 2220 | 2370 | 64 | 20 |
| Beer | 2200 | 2350 | 80 | 38 |
| Hammer | 2202 | 2352 | 69 | 32 |
| Sword | 2216 | 2366 | 32 | 17 |
| Boat | 2215 | 2365 | 191 | 32 |

Across all 31 wares weighted equally, the mean footprint fell from 80.19
to 27.10 pixels. Across all six directions and eight phases, the mean
number of body pixels covered by cargo fell from 49.23 to 9.19. These
are mask intersections, including equal-colour overlaps.

### Six directions and all eight phases

A local reader used each Z record's type, hotspot, row offsets and runs,
the executable's material and anchor records, and the shade 0 remap on
index 64. I compared the complete indexed result with the original native
painter using the flag bank, then the corrected painter using the cargo
bank. Both passed against their respective expectations. The installed
regression checks the latter with CRC32, one checksum per direction.
For each phase 0 through 7, clear a 56 × 44 surface to 64 and draw at
(28, 32) with player colour slot 4, first empty then in material ID order
0 through 30. Feed each whole row-major surface to the checksum in that
order. This also covers literal palette indices 129–131 in the shield.

| Direction | Anchor x range | Anchor y range | Empty poses unchanged | Loaded poses changed | CRC32 before | CRC32 after |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| East | −3…1 | −8…−7 | 8 | 248 | `3ae2b205` | `37c018b8` |
| Southeast | −4…−1 | −8…−7 | 8 | 248 | `c15aeb0c` | `d4398be3` |
| Southwest | −3…−1 | −11…−10 | 8 | 248 | `f7b6c766` | `e3a54164` |
| West | 0…2 | −13…−12 | 8 | 248 | `92ba0ad4` | `fdbf902c` |
| Northwest | 2…4 | −13…−12 | 8 | 248 | `b7227e4a` | `f0729b3a` |
| Northeast | 0…4 | −10…−8 | 8 | 248 | `d803ac49` | `48cebbb6` |

The ranges are relative to the projected animal before the cargo hotspot.
The same indexed results held on each terrain set, covering 4,608
composites in total. The counts above apply per set.

### A delivery from the normal-stock economy

Repeat the [AKARTE07 export](M013_VERIFICATION.md#reproduce-a-normal-stock-road)
with the current dispatch corrections. The road still improves at 20,683.
The first moving load now occurs at 20,742, as recorded in
[the dispatch report](M013_DISPATCH.md). Compare `draw_settlement` at
1024 × 768 with the camera at (14, 52), palette step 0 and simulation
phase `tick & 7`. CRC32 covers RGB in row order, x 408–615 and y 320–431
inclusive. These native captures used a private copy of the current
working tree before and after the donkey corrections.

| Tick | Observation | CRC32 before | CRC32 after | RGB pixels changed |
| ---: | --- | --- | --- | ---: |
| 20,740 | Empty at flag | `c64727f4` | `c64727f4` | 0 |
| 20,741 | Standing with a stone | `5e64119f` | `f91639c8` | 80 |
| 20,742 | Eastbound with stone | `701651a5` | `2e5fdc16` | 80 |
| 20,795 | Entering store northwest | `55d226c1` | `6cf60323` | 78 |
| 20,796 | Inside with stone still assigned | `c9d797ff` | `46153c4c` | 264 |
| 20,797 | Leaving empty | `4f6709cd` | `4f6709cd` | 0 |

**Verified original behaviour.** `game/figures.cpp:497–505` clears motion
when the step reaches zero. `game/mapview.cpp:1243–1259` draws figures
after map objects and labels. `game/mapdraw.cpp:961–962` omits a figure
at rest on a building. The native donkey previously appeared over the
building centre for one tick between steps. Its painter now hides the
entire stationary animal on a building node. This leaves the actual cargo
transfer on the next service tick intact. Other occupations were outside
this correction.

The installation test checks all six crops and verifies that drawing
preserves the checkpoint. It resumes both before promotion and with a
moving load and checks deterministic continuation through tick 21,000.
Run these commands from the repository with the external installation
configured as in [Verify](../README.md#verify).

```sh
cargo test --release --locked --lib donkey_loads_match_gold -- --ignored
cargo test --release --locked --test installation akarte07_ordinary_store -- --ignored
```

## Observed original behaviour under DOSBox

German Gold ran from a disposable copy under DOSBox 0.74-3, dynamic core,
50,000 fixed cycles, Xvfb, unscaled 640 × 480 surface. On *Der Fladen*
the desert view used PAL6. The 169 gameplay captures span about 95
seconds. For each of 48 poses, find possible anchors by exact RGB match
on body pixels outside the union of possible cargo footprints. Then check
the complete opaque composite against the empty body and each of the 31
materials from each bank. Ignore transparent background and test shadow
separately. Matches count sightings, including repeated figures.

| Direction | Empty matches | Exact loaded matches by ware |
| --- | ---: | --- |
| East | 0 | 5 boards |
| Southeast | 36 | None sampled |
| Southwest | 38 | 18 logs, 1 stone, 1 gold |
| West | 0 | 4 logs |
| Northwest | 0 | 9 logs, 9 boards |
| Northeast | 192 | 9 stones |

All 56 loaded sightings matched the cargo bank. No flag ware matched the
same anchored pose, even when trying every material. There were 266
empty sightings. For example, the first capture has a southwest frame 0
donkey at (381, 260) with gold. Capture 74 has an eastbound frame 3
donkey at (344, 268) with boards.

**Partial shadow check.** At the boards sighting, all 54 shadow pixels
outside the opaque composite matched the shade 0 remap. For a broader
comparison take sightings in captures 21 through 149, excluding frame 6
which can be stationary. Estimate the background at each exposed mask
pixel only where captures 5, 10 and 20 samples earlier and later all agree.
Exclude cycling, ambiguous or unchanged remap colours. Native remapping
matched 428 of 496 eligible loaded samples and 330 of 382 empty samples.
These are pixels in a busy scene. Other actors and later objects can
overlap and the inferred background may differ from the actual source
pixel at draw time. The 120 discrepancies remain unresolved.

**Unresolved uncertainty.** The DOS sample lacks loaded southeast traffic
and empty east, west and northwest poses. It cannot establish exact
whole-scene overlap order or the delivery tick at a matched DOS doorway.
The complete pose checks use original files and native draws. Captures,
private saves and all external artwork remain outside this repository.
