# M015.6 · How Widelands draws a zoomed map

27 December 2026 · [Camera](M015_6_CAMERA_ZOOM.md) · [Native profile](M015_6_RENDERING_PROFILE.md)

## Scope and evidence

**Verified secondary-reference behavior** below comes from the local
Widelands checkout at `c5ceba048802cea09929a668f1750eca3ea051f9`
(24 December 2026). Paths are relative to its `src/` directory unless
marked otherwise. `COPYING` contains GPL v2 and the inspected source
headers, including `ui/wui/mapview.cc`, allow v2 or later. This is
independent analysis. No Widelands code, assets or library enter the
native game. Gold remains authoritative for what players see and do.

There is no matching Widelands binary or build directory here. The
checkout identifies 1.4 as the next stable release. The system package
candidate is 1.2.1. The development packages for SDL2_image, SDL2_mixer,
SDL2_ttf and GLEW required by the default build are missing
(`CMakeLists.txt:125–133`). I did not run a Widelands settlement.
Claims about latency or the size of its working set would need runtime
measurement. The physical numbers in the [benchmark](M015_6_RENDERING_BENCHMARKS.csv)
are from settlers2-rs only.

## From input to a field

1. `wlapplication.cc:1199–1204` passes SDL wheel axes and modifier state
   to the UI. `ui/basic/panel.cc:1391–1412,1714–1732` routes to the
   target panel and lets children consume the event. In
   `ui/wui/mapview.cc:602–629`, configured two-axis scroll gets first
   chance. A zoom event multiplies the current value by 0.98 raised to
   the signed step count. The wheel goes straight to Jump at the last
   mouse position. These gestures are consumed during an active view
   or mouse plan. I found no wheel texture prefetch or debounce queue
   in this handler.
2. `mapview.h:65–87` stores a floating upper-left map pixel, current
   zoom and saved zoom. Zoom measures **map pixels per panel pixel**.
   `mapview.cc:41–68,416–440,631–705` clamps to 0.25–4, so 4 means
   25% displayed scale and 0.25 means 400%. The visible rectangle is
   the panel extent times zoom. The jump subtracts the pointer times
   the change of pitch from the origin. A normalization step wraps
   the result. Near 1:1, rendering rounds the viewpoint to whole pixels.
   Reset, ±0.10 key steps and extrema use the center and can request
   smooth movement. This is a continuous range with discrete inputs.
3. `mapview.cc:77–225,368–416,631–674` builds timestamped view plans.
   Zoom-only plans use a 500 ms smoothstep and a 102-keyframe subdivision
   constant. Longer automated pans can zoom out then back over 1,500 ms.
   Drawing advances plans by time, interpolates between samples and
   clamps again. Smooth zoom plans use a fixed center. Repeated keys
   can target the last planned view. This is separate from the wheel path.
4. `mapview.cc:330–336,719–726` transforms the pointer back into map
   pixels. `ui/wui/mapviewpixelfunctions.cc:78–264,265ff` walks candidate
   rows accounting for maximum height, row parity, neighboring heights
   and wrapped columns to resolve both a node and triangle. Ordinary
   player selection is by node. See `interactive_player.cc:522–526,842ff`
   for the game selection path. I found no zoom-dependent aim assist.
5. The map is a clipped panel, with its own offset inside a render
   target. `ui/basic/panel.cc:1184–1241` draws the panel hierarchy.
   `ui/wui/interactive_player.cc:516–544` gives the map its reciprocal
   scale. The surrounding UI does not inherit that transform.

## Projection, surface and visibility

* `graphic/gl/fields_to_draw.cc:64–208` rebuilds a rectangular vector
  on reset. It projects the clipped lower right including panel offset,
  floors the near corner, rounds the far corner outward, pads two
  columns on each side and two rows above and ten below. It resizes on
  a dimension change. The vector can reuse capacity. Every entry gets
  neighbor indices and unwrapped geometry for the current view.
* `ui/wui/mapviewpixelconstants.h:27–29` uses 64 × 32 spacing and a
  height factor of five. Terrain UVs use the flat map position, including
  a vertical flip. Map coordinates are normalized before field lookup.
  Elevation moves screen Y. The pass calculates panel, surface and GL
  coordinates, light, owner, border and road data. A second walk marks
  positions hidden by slopes. Compare Gold's 56 × 28 spacing and the
  slope stencil in `src/render/mod.rs::terrain_light`.
* `graphic/game_renderer.cc:53–105` queues terrain, dithering or height
  visualization, optional workareas and grid, then roads. The queue
  holds the field list by reference. In `interactive_player.cc:65ff,544–585`
  player vision subsequently supplies brightness, remembered roads,
  owner and border data before queue execution. Unexplored fields
  suppress objects. Previously seen fields can render remembered
  immovables. A deferred coordinate set handles partly visible buildings.
* `graphic/gl/terrain_program.cc:45–138` clears the vertex vector,
  requests three vertices per field of reserve and emits up to two
  unindexed triangles per field with valid neighbors. Texture selection
  uses the player's remembered terrain when appropriate.
  `logic/map_objects/world/terrain_description.cc:237–239` picks the
  animation frame by game time, frame length and frame count. Water
  can change its atlas offset without rebuilding a texture for the zoom.
  `graphic/gl/utils.h:88` streams the array with dynamic buffer data.
  One triangle-array draw handles the base batch. Dithering and roads
  have separate programs. `graphic/gl/road_program.cc:140–206` checks
  three edge directions and generates scaled strips for present roads.
* `graphic/build_texture_atlas.cc:90–138` prioritizes terrain, tribe
  initialization graphics including roads and flags, and image resources.
  It does not imply that every worker sheet shares one texture.
  `graphic/texture.cc:105,140,197–198` defines level zero with linear
  minification and magnification. `data/shaders/terrain.fp` clamps
  fractional coordinates inward by a small margin, samples the atlas
  and applies brightness. No GL mip chain, persistent static terrain
  chunks, per-zoom mesh cache, geometry decimation or enlarged native
  world framebuffer appeared in this draw path. Rebuilding projected
  geometry makes changed terrain visible without tracking dirty chunks.

## What happens to objects as the field count grows

The primary spatial index is the field itself.
`ui/wui/interactive_player.cc:101–135,418–445,544–585,628–727` visits
visible fields in row order, draws bridges and borders, resolves a
field's immovable and follows its linked list of moving objects (Bobs).
Workareas, build help, road hints and selection markers use scaled
overlays. `ui/wui/interactive_base.cc:432ff` selects overlay art by
scale. The code can omit information overlays during camera animation.
The field pass limits map traversal but cannot bound the number of
figures on one field.

| Object | Verified source behavior |
| --- | --- |
| Trees and decorations | `logic/map_objects/immovable.cc:421–448` uses the current animation and hotspot. Border art uses owner-colored animations between adjacent fields in `graphic/game_renderer.cc:26–51`. |
| Buildings and sites | `logic/map_objects/tribes/building.cc:735–771` separates animation from information. `tribes/constructionsite.cc:49–126,730ff` selects a build frame and reveals a bottom portion as construction advances. |
| Workers, animals, ships | `logic/map_objects/bob.cc:729–825` computes a scale-aware walking offset and draws an animation. Animals use the Bob path. `tribes/worker.cc:430–464` adds a carried ware at a scaled hotspot. `tribes/ship/draw.cc:30–36,130ff` delegates the hull to Bob and has its own overlays. |
| Flags and cargo | `economy/flag.cc:866–895` uses an animated player-colored flag and individual idle ware pictures with scaled offsets. |
| Labels | `logic/map_objects/map_object.cc:482–520` gates small text on a rounded, nonlinear scale and separately tests scale for statistics. This is a genuine detail reduction. No analogous projected-size cutoff for workers or buildings appeared in the inspected player loop. |
| Shadows and effects | The inspected animation path blends image and mask data. I found no separate distance-dependent shadow pass, particle budget or small-object substitute in the map queue. This does not establish how every data-defined effect is authored. |

`graphic/rendertarget.cc:307–326,397ff` computes scaled source and
destination rectangles, clips both and submits surviving animation
regions. `graphic/animation/animation.cc:32–33,68–88,122–135,168–193`
supports file scales 0.5, 1, 2 and 4. Neutral art is required. The
reverse-sorted lookup chooses the smallest available scale at least as
large as requested, falling back to the largest. A 25% display can
sample a half-size sheet or a full-size sheet if no half-size exists.
These are separately supplied images. The check of the local barbarian
carrier directory found four idle scales with corresponding color masks.
`spritesheet_animation.cc:59–75,243ff` loads sheets through the image
cache on demand. New scale choices can trigger work on first use.

## Submission, synchronization and frame time

`graphic/render_queue.cc:45–78,155–211,224–261` separates opaque and
blended items. Copy items sort by program, extra key (texture for blits)
and reverse depth. Blended items prioritize compositing order. The
renderer clears color/depth, draws opaque and then blended lists, and
clears them. `graphic/gl/blit_program.cc:81–167` groups adjacent
compatible texture, mask and blend state, expands rectangles into
triangles and issues a draw per batch. The inspected path uses streamed
vertices rather than instancing. Reusing the program and vector does
not cache the previous display list.

The queue constructs the terrain programs once. The blitter uses a
shared instance (`blit_program.cc:194ff`). Shader compile/link lives in
`graphic/gl/utils.cc:115,158`. I found no zoom-keyed shader build.
The GL state helper avoids redundant binds and flushes **on framebuffer
switch** for a driver workaround (`utils.cc:198,224–239`). It does
not call a completion fence for every zoom. `graphic/graphic.cc:354–383`
draws the queue into the screen, handles optional screenshots and
swaps the SDL window. Resolution changes have their own path.
`graphic/gl/initialize.cc:52` requests swap interval zero.
`ui/basic/panel.cc:374–375,416–450` uses a 30 FPS limit in that loop,
an object lock around thinking, initializer-thread redraw and a delay
to the next deadline. This source evidence cannot establish stutter-free
zoom or predict 60 Hz behavior on the X270.

## Engineering decisions

**Inferences for settlers2-rs** are separated from the source findings.
The native engine already samples directly into the target raster.
At Full HD a hypothetical 7680 × 4320 byte image alone would occupy
33,177,600 bytes. Here all four indexed layers and the RGB fallback
together use 16,588,800 bytes. The [paired results](M015_6_RENDERING_PROFILE.md#physical-results)
show an 11.51 ms draw CPU cost and 1.64 ms GPU cost in the optimized
1,200-frame mill run. This favors keeping the indexed single-upload
path. The two games differ in source artwork,
projection, scheduling, simulation populations, blending and display cap.
A cross-game FPS comparison would not isolate any one technique.

| Technique | Native comparison and likely benefit | Cost, fidelity and decision |
| --- | --- | --- |
| Floating zoom and animated plans | Sixth-pixel centers represent the six inverse pitches exactly. Wheel and keys are already immediate. Animation would spread movement across frames without reducing the cost of each distinct scale. | Medium complexity, many new sampling phases and added latency. Keep the existing controls. |
| Visible field indexing | The initial Rust pass queried multiple ordered maps even for empty nodes. Cheap candidate tests can reduce these lookups while retaining row order. | Moderate complexity. Every positive must still resolve the actual object. Adopt the bounded filter. Mill object time fell from 13.91 to 4.90 ms at 25%. |
| Retained vector capacity | Rust already reuses projected and visible arrays. Temporary actor maps and repeated projection are additional CPU work. | Small to moderate complexity. Reuse bounded scratch where measured. Preserve per-node actor order and all seam copies. |
| Direct GL meshes | Widelands evaluates lighting and texture sampling in shaders. Rust streams one composed index texture and a palette. GPU meshes could reduce CPU face work on misses. | High complexity. Matching exact barycentrics, transparent roads, shadows, player ramps, palette rotation and the CPU path requires two equivalent renderers. Defer. |
| Atlas and blit batching | A single GL triangle already presents the composed view. Batching separate GL sprites cannot reduce that draw count. | High complexity with ordering risk. Keep indexed span compositing. |
| Multiple source scales | Rust derives lazy indexed runs from the installed original and gives owner colors priority. The stored variants already avoid repeating the filter. | Linear interpolation could mix ramps and transparent borders. Keep current coverage and crisp replication. |
| Reduced text or effects | Widelands can avoid drawing tiny labels. The existing Gold label toggles and aid markers carry player information. | Low coding cost but visible information loss. No automatic hiding or changes to animation rate. |
| Retain recent raster results | Widelands regenerates terrain geometry. Native terrain rasterization is expensive when zoom returns to a previous scale. | Adopt three lazy inactive surfaces with explicit sight and grade invalidation. Full HD warm sweep p95 fell from 55.71 to 22.07 ms. Cold visits still require rasterization. |
| Swap and pacing | A lower cap or asynchronous swap can change measured waiting. Neither reduces the work of projecting the world. | Keep the synchronized native path and separate driver time, GPU work and draw CPU. No change to scheduling. |
