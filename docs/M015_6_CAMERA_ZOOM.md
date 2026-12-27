# M015.6 · Independent camera zoom

27 December 2026 · [Verification](M015_6_VERIFICATION.md) · [Initial frame times](M015_6_FRAME_TIMES.csv) · [Rendering profile](M015_6_RENDERING_PROFILE.md) · [Widelands](M015_6_WIDELANDS_COMPARISON.md)

## Using the camera

Scroll up over a flag to move closer, or down to see the surrounding
network. The same point stays under the pointer to pixel precision.
**Page Up** and **Page Down** change the scale around the middle of
the viewport. Press **0** on the number row for the original scale.
**Home** still returns to the start position. H, B, ship and message
destinations retain the current zoom. No zoom action submits a command,
closes an inspection or ends a road draft.

| World scale | Intended use | Width and height seen relative to 100% | Projected area |
|---:|---|---:|---:|
| 25% | Strategic overview | 4× | 16× |
| 50% | Regional logistics | 2× | 4× |
| 75% | Settlement management | 4/3× | 16/9× |
| 100% | Original scale, default | 1× | 1× |
| 150% | Detail | 2/3× | 4/9× |
| 200% | Close view | 1/2× | 1/4× |

Area refers to the projected landscape. Small maps repeat. Relief,
unexplored regions and desktop coverage affect the number of distinct
visible sites. **F12** still sets the interface size. To keep a large UI
over a regional view, choose the desired interface scale there, then
zoom the landscape to 50%. The display preferences are independent.

```toml
[display]
camera_zoom = 50
ui_scale = "125%"
```

The camera setting is a whole percentage from the table. Older files
default to 100%. The existing configuration writer saves a changed
choice. An invalid configuration follows the existing error path, which
preserves the file. No camera data enters a native save or replay.

## Coordinate spaces

1. The host [viewport](../src/display/viewport.rs) removes physical
   scaling and letterboxing. Points outside the game image cannot zoom.
2. [Desktop layout](../src/render/interface/layout.rs) maps the logical
   pointer to the reference canvas for hit tests and maps warps back.
   Toolbar, border, mouse gestures, windows, naming, files and modal
   interactions take precedence. An open document keeps page navigation.
   The X11 backend of minifb 0.28 reports both wheel edges. The host
   accumulates pairs and partial deltas, clears a remainder on reversal
   or UI capture and applies at most one step per poll.
3. [Camera](../src/render/camera.rs) represents the projected center in
   sixths of one native world pixel. In zoom order the pitches are 24,
   12, 8, 6, 4 and 3 sixths per logical pixel. For a pointer displacement
   `d` from the logical center, add `d × (old_pitch − new_pitch)` to
   the camera. This preserves `center + d × pitch` exactly, including
   through a wrap. Keyboard zoom uses zero displacement. Drag and arrow
   motion use screen pixels. Gold's goto offset remains in map pixels.
4. Picking inverts that transform and applies the original height-aware
   nearest-node search. Foreground building and flag hits use the actual
   scaled opaque runs with the shortest periodic displacement. Exact
   entrances, draft steps, ship-ring ordering and existing priorities
   still go through the same command dispatcher. Road join and split
   arrows use the midpoint of the short wrapped edge, even when the
   nearest copies of its nodes are on opposite sides of the viewport.

The Landkarte scales its footprint separately along the two node axes,
using periods of 56 times the map width and 28 times its height. It
centers on the same height-aware node as the original orange marker.
The outline wraps at the chart edges. If a whole axis fits, its extent
stops at the chart border. The outline appears at every changed scale
and on hover at 100%, preserving the idle Gold marker at default scale.
It describes the entire rectangular viewport before UI occlusion.
Minimap clicks, the trade manager's regional chart and the watch
window's private camera retain their own projections.

## Raster and caches

The projection and [terrain raster](../src/render/raster.rs) use a shared
native lattice. Round the camera once in output pixels. Split its top
left into an aligned native origin and a small output remainder. This
keeps point samples fixed to the map across pans and wraps. Vertices,
UV weights, lighting, road widths, sprite offsets, motion substeps and
projectile arcs stay in native coordinates until sampling. Adjacent
triangles use the same integer source pixel. Integer reduction advances
edge weights by two or four source pixels per output pixel. Fractional
scales carry a sampling remainder. Magnification repeats existing pixels.

The [renderer](../src/render/mod.rs) keeps four single-byte surfaces and
an RGB fallback at logical size. Full HD uses 16,588,800 bytes for these
five buffers, including at 25%. The indexed GL path uploads 2,073,600
texels of one byte and a 1,024-byte palette per Full HD submission.
There is no intermediate 7680 × 4320 world texture. The CPU fallback
expands the same composed indices. The optional GL timer measures
upload and draw work separately from the wall time of submission.

* The visible tile list grows with the inverse area factor. Keep the
  sprite overhang and maximum lift when culling. Project each shared
  vertex once. Reuse the indexed terrain and shift overlapping rows on
  a pan. Repaint exposed strips and the old and new footprints of changes
  in grade or exploration.
* The [recent terrain cache](../src/render/terrain_cache.rs) lazily keeps
  up to three inactive logical images, enough for a round trip through
  100%, 75%, 50% and 25%. A hit requires the exact camera, including the
  fractional center, resolution and scale. On a hit, swap surfaces and
  project tile coordinates again. On a different position at the same
  inactive scale, reuse its storage. On a fourth miss, recycle the oldest
  image. A change to the grade map or explored count clears inactive
  views. Exploration is monotone within a live session. This contract
  depends on replacing the renderer on load. The independent snapshot
  path (`draw_play`) also rechecks visible terrain and discards inactive
  images when two campaigns have equally many explored fields.
* The [candidate filter](../src/render/occupancy.rs) records possible
  changes to the map's original roads, territorial edges and objects,
  plus building and worker occupancy. It stores one byte per bucket,
  up to 64 KiB. Wrapped node collisions set extra bits. If the work
  would exceed the number of projected entries the affected class
  uses the normal query everywhere. An absent bit can skip a lookup.
  A present bit never supplies a value. Road previews still ask the
  draft and every projected copy stays in its original drawing order.
* Compare visible road bytes, preview geometry, mountain material, border
  ownership and styles before restoring the ground layer. Rebuild object
  order on tick, view or overlay changes. Fractional motion reuses occupied
  tile indices, repainting in row order for occlusion. Growth, felling,
  construction, demolition and effects remain live. A replacement session
  owns a new renderer. The immutable world and decoded artwork bound the
  lifetimes of the associated caches.
* [Sprite variants](../src/render/sprites.rs) belong to each decoded
  shape. Build only the requested scales. The default uses the original
  spans. Reduction chooses a covered sample nearest the footprint center
  with priority for player colors. Remap shadows only once per footprint.
  This preserves isolated details that a fixed point sample can miss.
  The cost is a slightly thicker silhouette. At 150% and 200% copy runs
  with nearest-neighbor repetition. Apply owner ramps, shadow remaps and
  partial construction at draw time. If a reduced building, shadow or
  hull row straddles the construction boundary, resample that row using
  only the visible source rows. Palette rotation remains a final lookup.
  UI text and button glyphs never enter the zoom cache.

## Alternatives and limits

A full-resolution world followed by a GPU shrink would increase the
number of terrain samples and the upload size by up to sixteen times.
The existing GL path already handles physical scaling and palette lookup.
Keeping one indexed raster lets software and GL share exact outputs.
A GPU world renderer would also have to reproduce destination-dependent
shadows, ordered transparent spans and the software fallback. No such
second renderer was built. Linear filtering or averaging index values
would lose the meaning of player ramps and animated palette entries.

A larger chunk cache could help on visits to new positions, but would
need keys for sample phase, sight and neighboring lighting damage. The
current bound adds at most 6,220,800 bytes of indexed terrain at Full HD.
It leaves ground and animation live. Source spans already batch adjacent
pixels. Reordering sprites by texture would change overlap. No actor class
is hidden at low zoom. Individual subpixel detail remains limited by the
output grid. See the [measurements and remaining costs](M015_6_RENDERING_PROFILE.md).
