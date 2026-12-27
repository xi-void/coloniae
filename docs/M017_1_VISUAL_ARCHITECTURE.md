# M017.1 · Visual architecture

27 December 2026 · [Artist guide](M017_1_COZY_PROFILE.md) ·
[Remaining dependencies](M017_1_ASSET_INDEPENDENCE.md) ·
[Measurements and tests](M017_1_VERIFICATION.md)

## Choice and scope

Keep the simulation's view of an installed game unchanged. Select one
presentation on the host. A validated cosmetic override may supply the
pixels for a named role in a given state. The same object continues to
answer all queries about harvesting, blocking, selection and ownership.
Gold is the default even when the working directory contains a manifest.

M017.1b selects **C** for composition and **D** for loading. The initial
implementation of **A** proved the opt-in boundary. Its short palette
and one-bit coverage were poor choices for the higher-density master.
Gold retains its original indexed renderer. An empty pack and terrain
sets outside Greenland use the same path.

| Approach | Work, memory and bandwidth | Fidelity and maintenance |
| --- | --- | --- |
| A · independent indexed colors | One R8 plane per bank in the simple two-bank case. At HD 1080p the second adds 2.07 MB per surface and one fetch per displayed pixel. Fast LUT lighting, masks and palette cycling. | Exact for a compact ramp. Many independent banks or translucent layers require more addressing and explicit blend rules. Cheap to share clipping, geometry and zoom. |
| B · separate full-color renderer | RGBA8 takes 8.29 MB per 1080p surface and about 498 MB/s for one 60 Hz upload. CPU alpha needs a destination read and blended write. GPU composition needs separate resources, draw order and cache lifetime. | Arbitrary colors and alpha. Reimplementing palette cycling, shadow lookup, foreground interleaving and UI behavior risks divergence. Highest maintenance if both paths grow independently. |
| C · indexed base with true-color replacements | Dense R8 plus RGBA8 takes 10.37 MB per 1080p surface. Sparse tiles or runs could reduce this for a few sprites. Opaque terrain usually covers much of the frame. | Best long-term coverage of independent art, masks and tints. A final overlay alone breaks depth order. Translucency over a cycling destination may require late composition or a dirty-region redraw. |
| D · compile on load | Pay PNG decode and six exact size reductions once per input. Store resolution-specific premultiplied samples. Share identical terrain definitions. | Direct sampling at every zoom, including translucent edges. A larger start-up cost buys fixed memory and predictable draws. |

One 854 × 480, 800 × 600 or 1920 × 1080 RGBA plane takes 1,639,680,
1,920,000 or 8,294,400 bytes. A Full HD frame uploaded 60 times a second
requires 124.4 MB/s for Gold, 248.8 MB/s for restricted Cozy and
622.1 MB/s for the new layered path, before overhead. These are byte
counts. See [measurements](M017_1_VERIFICATION.md) for GPU and CPU time.

## From disk to the display

1. **Host.** `main.rs`, `startup.rs` and `display::Options` select
   `VisualProfile`. The process starts in Gold unless explicitly requested.
   Gold does no pack I/O. The localized launcher cycles styles. It swaps
   in a new `Visuals` only after a successful load. Language, nation,
   campaign and display preferences never select a style. During play
   the immutable result is shared by reference. Loading another game
   rebinds the snapshot to its terrain set and creates a new renderer.
2. **Installed adapter.** `assets/edition.rs` verifies the edition before
   reading records. `assets/terrain.rs` decodes WLD layers.
   `assets/graphics.rs` constructs the rules and separate material UVs,
   blend permissions, minimap colors, decoration lookup, texture page,
   palette and destination remaps, GOU, map, mission and boat lists.
   National Z lists provide flags, buildings and markers. `walkers.rs`
   combines profession, carried ware, rowing, work poses and national art.
   `interface.rs`, `interface/theme.rs` and `startup.rs` resolve bitmap
   glyphs, controls, ornament roles and screens. These existing loaders
   still run. Cozy cannot repair an incomplete installation.
3. **Private role mapping.** `assets/visual.rs` validates the manifest and
   resolves opaque logical roles. The installed adapter maps existing
   terrain and object bits. Separate resources may have completely
   different palettes. `assets/visual/pixels.rs` expands each to 8-bit
   channels. Omitted roles fall back individually. The pack cannot
   supply geometry, collision data, work events, RNG or save fields.
4. **Sampling.** Build six levels straight from each source cell.
   Integer rectangle intersection gives exact box weights, including
   fractional ratios such as a 1254-square master mapped to 54 × 57.
   Multiply each source component by alpha before averaging, round
   once into premultiplied AARRGGBB and drop the master. Empty pixels
   cannot tint a neighboring blossom. Integer enlargement repeats
   native pixels. Fractional enlargement shares covered area. The six
   levels use the projected logical pixel size. A larger logical
   framebuffer shows more world. Stretching a small desktop to a large
   monitor does not resample the source again. UI scale only controls
   UI coordinates. This preserves the renderer's pixel grid and input.
5. **Ground.** Keep the same wrapped triangle pairs, elevation, sight,
   dirty strips and depth order. At each corner count the six incident
   painted roles. Normalize their shares to 60, divisible by 1 through
   6. Interpolate the three vectors at the existing barycentric sample.
   Blend the lit premultiplied materials with these weights. The two
   orientations share a projected screen lattice anchored at the map
   origin. Independent `span` and `density` control geographical coverage
   and source detail. Spans 1, 2 and 4 cover 4, 8 and 16 columns and
   rows. Per axis, divide the map extent by powers of two to find the
   largest supported repeat dividing the extent. Shorten only if
   necessary. Wrapped copies therefore meet at every supported zoom.
   Identical definitions share one texture. A uniform, single-layer
   face costs one replacement fetch. Static periodic waves mix optional artist
   variations once per level. Fallback edges use Gold's strip masks.
   The [optional coast](M017_3_SHORELINE.md) replaces the water edge.
   An earlier half-weight wedge experiment left sawteeth at the
   coast and was discarded. This projection does
   not stretch strokes along slopes. Sharp installed edges and some
   small raster discontinuities remain possible.
6. **Lighting and coverage.** Brightness uses the existing vertex light,
   clamped at 128, neutral 64. Add (light − 64) × channel gain × alpha
   divided by (64 × 255), truncating toward zero and clamping to alpha.
   Flat faces retain their native light. Fringe faces also receive
   the pack shadow tint. A masked shadow lerps covered RGB toward the
   tint at unchanged coverage, while the indexed background receives
   the installed remap. A sprite can include its own translucent
   shadow and suppress its installed mask. Areas painted by opaque
   Gold artwork clear artist coverage. Gaps preserve it. Partial
   coverage uses source over destination in encoded display RGB with
   rounded integer operations. Repeated blends have 8-bit rounding.
7. **Sprite order.** The object pass chooses a cell from the existing
   growth, standing, fall or depletion state. A hash of the canonical
   node selects a variant and offsets the mature phase without mutable
   state. Per-cell anchors scale independently of the bitmap resolution.
   Optional coverage masks tint toward the owner's installed team shade.
   Clip to visible rows and columns. Keep workers, buildings, flags,
   overlays and cues in their existing order. Scaled UI copies both
   planes at covered coordinates, including watch windows. Keep the
   installed minimap.
8. **Presentation.** `IndexedFrame` rotates Gold entries 240–247 and
   248–251 at presentation. The fragment program samples the existing
   R8 texture and, only in layered mode, a reusable RGBA8 texture at
   the same nearest coordinate. A single full-screen triangle resolves
   the premultiplied result over the current palette, so water under a
   transparent edge can still cycle. RGB-only screens remain available.
   If GL is absent the CPU resolves the same integer blend before X11
   scaling. No new graphics API or per-frame PNG conversion is required.

## Work and memory

A local 100-iteration probe measured three complete 1080p copies across
four preallocated buffers. Two passes through the experiment gave
1.11–1.29 ms for one byte per pixel, 2.25–2.53 ms for two and
5.67–5.96 ms for five. These are isolated contiguous-copy measurements,
not an attribution of every lost frame. In a moving Cozy view the terrain
cache now feeds the road target once. Exchange road and world buffers,
paint objects and UI directly, and invalidate the transient road and
world caches. The next stationary draw rebuilds clean caches. Stationary
frames still reuse the world for pointer and UI changes. No change to
the Gold cache protocol.

Full HD active buffers including RGB fallback take 16,588,800 bytes
in Gold and 49,766,400 in active Cozy. Up to three inactive terrain
images add 6,220,800 or 31,104,000 respectively. A scaled UI adds
four bytes per reference pixel in Cozy. The M017.1b pack’s six levels
contained 1,160,640 sprite pixels plus 6,319,040 terrain pixels, 29,918,720
bytes before vector headers. See [current memory use](#m0172--land-transitions-and-resource-tracing)
for the expanded pack. Artist masks, when declared, add four
bytes per compiled sprite pixel. Each filtered pixel stores the team
coverage and the premultiplied RGB contribution from unmarked samples.
Applying the owner's color after lookup then preserves unmarked edges.
Earlier sprite variant counters measure
the installed span caches only. RSS includes the host and driver.

Horizontal frame strips and vertical variant rows are small offline
atlases. CPU composition preserves exact occlusion with installed spans.
A GPU-only sprite batch would need intervening Gold layers or an ordered
mixed draw list, equivalent clipping and a second CPU implementation.
Hardware filtering of straight RGBA would leak hidden color. Precomputed
levels and one hardware blend pass avoid both problems. The CPU still
pays for visible alpha blending, cache shifts and exposed strips. The
existing terrain cache bounds memory to four viewports rather than
retaining a chunk atlas for the entire world. Measure sparse updates,
chunk reuse and mixed draw batches before adopting them.

## Raw materials and layered terrain

Resolve the texture set before indexing either WLD plane. Each face
uses its own six low bits. The two high bits retain their existing map
functions. Never index a visual replacement by the collision category,
the common texture-page record, the most frequent neighbor or the
node's other face. The [mapping audit](M017_1_VERIFICATION.md#greenland-material-audit)
covers all three sets. Both the registry and the fixed-size mix buffer
derive their capacity from the supported identities. Omitted entries
take the normal per-face, per-orientation path.

An optional `underlay` references one declared, unlayered terrain role
in the same biome. Resolve references after loading so order is irrelevant.
Use that base for all neighboring weights and external strip masks.
Inside the original face composite its detail over the lit blend in
premultiplied color. The flower layer is never an edge contribution,
including in a partial pack that supplies a standalone flower tile.
No new object list, sprite draw, terrain pass or per-frame allocation.

The first meadow study kept all four images separate even at edges.
Roman I and the controlled four-way junction showed sharp diagonal
steps, especially between spring and lush. Averaging flower pixels into
the corners would also bleach small blooms and put them on other faces.
The chosen two-layer path blends only substrates. It pays an additional
sample and source-over on detailed faces and reuses the ordinary
terrain cache for the composed result. Grass strokes, clover and flower
groups are baked offline. A per-frame botanical scatter pass would need
placement, clipping, culling and repeatable ordering at every zoom.

## Admission limits

Use strict typed TOML with unknown fields denied, explicit schema and
pack identity, unique role IDs and no dependencies or search order.
A file omitted from a manifest is never probed. A declared invalid file
rejects the entire selection. The pack directory is chosen by the user.
All descendants including the manifest open relative to its handle
with Linux `openat2`, `BENEATH`, `NO_SYMLINKS` and nonblocking reads.
Require regular files, bounded reads, lowercase relative paths of at
most 180 bytes and no hidden components. Fail closed if resolution is
unavailable. The Gold path does not need this system call.

Budget 16 KiB for the manifest, 16 MiB per encoded PNG and 48 MiB for
the decoder's internal limit per image. Reject APNG, dimensions above
16,384 × 8,192, and more than 16,777,216 decoded source pixels across
bindings and masks. Identical terrain definitions are charged once.
Reject zero or excessive counts, incompatible mask dimensions, empty
sprite cells at native zoom, out-of-bounds anchors and malformed formats.
Since [M017.4](M017_4_VEGETATION.md) the sprite cache has a second
limit of 16,777,216 four-byte samples including team planes and all six
levels, checked before each allocation. Terrain retains its fixed roles,
span, density and variant limits. See the [authoring contract](M017_1_COZY_PROFILE.md#authoring-contract).

## M017.2 · Land transitions and resource tracing

The [land pass](M017_2_GREENLAND.md) uses 23 addressable face slots and
20 paintable roles. A separate raw ID accompanies each distinct
substrate in the corner mix. At junctions with stone, marsh, snow or
volcanic ground, increase the weight of large shares. Modulate these
weights locally using the painted red channel. Cream snow projects
further over the rock, darker pools into turf and exposed stone out
of soil. The hue calculation precedes diagnostic tinting. The earlier
grass and beach weighting stays intact away from these contacts.
Without a coast declaration a second corner count records water
incidence for damp sand and wetland fringes. Installed masks and
palette rotation continue to provide water in that case.

## M017.3 · Animated coast and lava

The [coast renderer](M017_3_SHORELINE.md) skips water wedges and
the old damp tint when the Greenland pack supplies coastal colors.
The rasterizer marks the exact covered samples, including sight and
fringe. Only damaged strips need distance and phase sampling. The
terrain cache shifts these records with the image and retains them
on zoom switches. A new visual frame invalidates the composed ground
and objects while retaining the static terrain. Watch windows borrow
the same field and clock. Both RGB and layered output resolve the
same premultiplied samples.

[Lava](M017_3_LAVA.md) and surf share one eight-byte tagged sample
per cached logical pixel. A temporary face records sight and the
interpolated volcanic share. Preparation replaces the face with
water, molten flow, rock or an empty slot. The shoreline takes
precedence in its band. Both effects draw before the existing roads,
sprites and desktop. Only the coast needs the map distance grids.
The [magnified lava measurements](M017_3_LAVA_PERFORMANCE.md) cover
the shared heat table, repeated samples and frame equivalence.

The M017.2 pack read 8,206,336 source pixels within the unchanged
8,388,608 limit. The compiled terrain uses 16,918,720 pixels across
six levels. With 1,160,640 sprite pixels that is 72,317,440 bytes
before headers. The smaller native-grid studies control this cost.
The earlier measurements above describe M017.1b.

[Coverage](../src/render/coverage.rs) is opt-in. The catalog pairs
immutable span and level allocations with named source records when
the diagnostic is enabled. Keys are process-local lookup identities.
Reports use deterministic logical names. The selection binds the
installed adapter, national and worker sheets and current desktop.
Rebind on language or replay changes. Filter cycling reuses the loaded
catalog and its encounter history. A resized desktop mask resolves
the same underlying frame role. Bypass the indexed settings cache
while tracing. Carry tags through region copies, scrolls, zoom images,
scaled UI and nested watch views. Selection changes discard live,
terrain, road and zoom caches. Ordinary frames allocate no ID planes.
Active tracing costs four bytes per logical pixel per tagged surface
plus any required RGBA planes on indexed-only views. The diagnostic
scans a frame for surviving IDs and uses the existing display path.
The hand retains the hit beneath it. On a scaled desktop, hit testing
distinguishes transparent space, a generated solid fill and a picture
independently of the cursor's visible pixels. The scene and pack remain
outside replay, saved commands and RNG state.

## Next steps

Review repetition at low zoom, fog and the cost of rebuilding coastal
views. [M017.4](M017_4_VEGETATION.md) covers Greenland vegetation. Deposits follow in M017.4b. M017.4c needs
a semantic pose/event boundary, profession and carried-ware masks,
entrances and team cues. M017.5 extends civilization-specific themes.

The [Widelands comparison](M015_6_WIDELANDS_COMPARISON.md) records
revision, license and trade-offs for GPU terrain and zoom. The
[secondary reference review](RTTR_COMPARISON.md) has no authority over
these palettes, artwork or interactions. No external implementation was
ported. The new pack and host option are intentional presentation
deviations. No gameplay or AI phase is advanced by a render call.
