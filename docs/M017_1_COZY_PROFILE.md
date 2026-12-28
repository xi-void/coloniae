# Cozy · painting Greenland

Cozy is an optional presentation for the same settlement. The first Roman
camp is the main review scene. The supplied Sakura Meadow Strategy Outpost
concept guides the broad pools of green, sandy margins, blossom clusters
and quiet space around the tent. The [Sakura frame and toolbar](M017_5A_SAKURA_HUD.md)
use the optional `[hud]` group. The tent, roads and workers still come from the
installation. [M017.4b](M017_4B_GRANITE.md) adds the two families of
surface granite southeast of the camp. [M017.4](M017_4_VEGETATION.md) gives the two oaks west of
the tent green crowns. The existing pink art belongs to kind 7, cherry.
All replacements use the existing world objects.

## Launch and review

Use the [normal build and installation](../README.md#build-on-debian-linux).
In the main menu open **Optionen → Grafikstil → Cozy** or **Options →
Visual style → Cozy**. Leave Options and start Roman I. Dismiss the opening
diary. Use **0** for native zoom. Language, interface size and camera
preferences remain independent. Choose **Original** to go back. The
selection lasts until process exit. The in-game F12 menu keeps its existing
controls. Save and return to the launcher or relaunch to switch a game.

From the project directory these commands work without changing a config.

```sh
./target/release/settlers2-rs --visual-profile cozy --campaign 1 --windowed --resolution 854x480
./target/release/settlers2-rs --visual-profile gold --campaign 1 --windowed --resolution 854x480
```

A fresh process defaults to Gold even with a pack present. The normal
debug/release executables look for `visuals/cozy` under the project root
relative to the executable. With a relocated executable, custom target
directory or private art, pass the directory that **contains** the manifest.

```sh
work=$(mktemp -d)
cp -R visuals/cozy "$work/art"
./target/release/settlers2-rs --visual-profile cozy --visual-pack "$work/art" --campaign 1
```

Open a PNG in a pixel editor, save over the working copy and run the same
command. No build step. For a launcher preview, pass the pack flag alone,
then select Cozy. Switching through Original and back reads a new snapshot.
A bad declaration aborts CLI selection with a diagnostic. In Options the
previous selection survives and the terminal reports the error. No file
watcher or live mutation of a running renderer. For fast validation without
a display, replace `--campaign 1` with `--inspect 33 38`.

## Coastal colors

Pan west from the Roman I tent. Pause with P to watch one wash clear
and the wet strip recede. For a fixed view or a movie, use the
[shoreline example](M017_3_SHORELINE.md#repeat-the-comparison).

The optional `[coast]` table in `profile.toml` supplies eight opaque
RGB triplets with components from 0 to 255 and an `origin` declaration.
Edit `sand`, `stone` and `ice` for the exposed bank, then `shallows`,
`lagoon`, `sea` and `deep` for the color progression out to sea.
`foam` sets the brightest wash and glints. Remove the entire table for
the installed water, original edge wedges and M017.2 damp margins.
No table entry changes a face, height, port marker or timing rule.

## Lava colors

The optional `[lava]` table supplies seven RGB triplets and an
`origin` declaration. Use components from 0 to 255. Set `shadow`,
`basalt` and `rim` for the exposed ledges. The gradient from `ember`
through `molten` and `amber` to `gold` controls the current and bubble
highlights. At least one of the four volcanic PNG bindings must be
present. Unbound faces keep the installed fallback. Remove this table
to restore the static artwork. The coast table is independent.

For the [comparison cameras](M017_3_LAVA.md#repeat-the-captures), try
`basin 200` for the pool, `slope 200` for [downhill currents](M017_3_DOWNHILL.md)
and `island 200` for lava alongside surf. The map heights supply the
direction. Recoloring a binding keeps its flow unchanged.

## Coverage and inspection

In a running game or map viewer **Shift+F3** switches asset coverage
on or off. **Shift+F4** advances the filter. From All, one step selects
Terrain, which includes water and shore strips. Plain F3 and F4 retain
their game bindings. The launcher does not draw the diagnostic. Start
a new game to use the command-line selection again. No preference or
save field stores these controls.

```sh
app=target/release/settlers2-rs
"$app" --visual-profile cozy --campaign 1 --asset-coverage
"$app" --visual-profile cozy --campaign 1 --asset-filter terrain
out=$(mktemp -d)
"$app" --visual-profile cozy --asset-inventory "$out/known.csv"
"$app" --visual-profile cozy --campaign 1 --asset-report "$out/roman.csv"
```

Run the headless inventory separately from a map, game mode, coverage
filter or session report. The second CSV command enables coverage and
records the first played scene until exit, return to menu or loading a
different save. Use an unused filename and close normally to flush.
Toggling off suspends collection. Changing filters retains encounter
history. The report includes all categories regardless of the visible
filter. See [inventory semantics](M017_1_ASSET_INDEPENDENCE.md#coverage-reports).

Filter names are `all`, `terrain`, `water`, `vegetation`, `granite`,
`scenery`, `buildings`, `workers`, `soldiers`, `animals`, `ships`,
`infrastructure`, `effects`, `interface`, `fonts`, `icons` and `cursors`.
Within `vegetation`, choose `trees`, `fungi`, `deadwood`, `flowers`, `bushes`,
`cacti`, `reeds`, `grasses` or `grain` for one family. The CSV vegetation
summary includes the subgroups. Each resource has one detail row.
The HUD counts distinct visible top-layer IDs for the current filter.
Hover in play or in the viewer to read the category, ID, origin and source
under the pointer. The small label can truncate a long source. Use the CSV for
the full name. A marker or shadow drawn above a figure can win the hit.

| Appearance | Meaning |
|---|---|
| Original color | Independent artwork or outside the active filter |
| Magenta | Gold image, mask, palette contribution or explicitly Gold-derived file |
| Orange | Temporary or unverified file |
| Red checks | Unresolved runtime picture or unregistered binding |

A misspelled declaration or missing file still fails validation. To
review a partial pack, omit an entire binding to expose Gold.

## Authoring contract

The [HUD contract](M017_5A_SAKURA_HUD.md#pack-contract) gives the thirteen
canvas sizes and font binding for the in-game Sakura theme. Omit the
whole group to keep the Gold desktop around a custom landscape.
Inside it, `windows = "windows"` selects the optional
[27 PNG window set](M017_5B_SAKURA_WINDOWS.md). Omit `windows`,
`inventory`, `window_icons` and `construction` for the earlier HUD with Gold windows
and scrolling.

With windows enabled, `inventory = "inventory"` selects the optional
[stock pictures](M017_5C_COZY_INVENTORY.md). Supply `stock-1x.png`,
`stock-2x.png` and `stock-3x.png` in that directory. The square RGBA
canvases measure 192, 384 and 576 pixels. Each holds eight rows of
eight cells, numbered from zero in reading order. Material IDs occupy
0–30. Leave 31 blank. Job IDs start at 32. Stop and Export occupy the
middle half of cells 62 and 63 respectively. Keep the same transparent
padding at each density. Omit `inventory` and `window_icons` for installed
stock art.

With inventory enabled, `window_icons = "window-icons"` adds the
[window actions](M017_5C_1_WINDOW_ICONS.md). Supply `window-1x.png`,
`window-2x.png` and `window-3x.png` at 192 × 144, 384 × 288 and
576 × 432 respectively. Each sheet holds eight columns and six rows.
Keep the centered glyph padding and the [cell order](../src/render/interface/paint/icons.rs).
The [production control](M017_5D_1_PRODUCTION.md) shares window cell 22
with the productivity metric. When stopped it also uses the Stop cross
from inventory cell 62. The shipyard uses inventory cell 30 for a boat
and window cell 15 for a ship. Coin delivery uses inventory cell 15,
with the same cross when disabled. Omit `window_icons` for the installed
controls and earlier pictograms. A declared set must be complete.

With windows enabled, the optional
`reading_font = "fonts/nunito-bold.ttf"` entry in `[hud]`
selects the [reading face](M017_5D_2_E_CONTROLS_AND_TYPE.md) for Sakura
windows and building labels. The existing `font` entry supplies the
display face. Each path is relative to the pack and each file has a
512 KiB limit. Omit `reading_font` for the previous type. A declared
font must exist and parse. A HUD without windows keeps the installed
glyphs and omits the unused reading face from the asset inventory.
Keep the [Nunito licence](../visuals/cozy/fonts/OFL-Nunito.txt)
with the supplied font.

With windows enabled, `construction = "construction"` in `[hud]` selects
[map controls and contextual hands](M017_5D_ROADS_AND_HELPERS.md). The
independent `[roads]` section takes `greenland = "construction"`. Both
entries name pack directories. Supply `map-1x.png` (240 × 160) and
`interface-1x.png` (128 × 128) for the first binding, `roads-1x.png`
(64 × 64) for the second. Each requires corresponding `-2x.png` and
`-3x.png` files at double and triple dimensions. These nine sheets
require static 8-bit straight RGBA. Keep all padding and cell origins.
Omit either binding for its installed fallback.

Start with [profile.toml](../visuals/cozy/profile.toml). The complete
tree-only example below leaves the rest of the scene on Gold.

```toml
schema = 1
id = "cozy"
shadow = [63, 48, 96, 93]

[[resource]]
id = "greenland.cherry.mature"
origin = "independent"
image = "vegetation/blossom.png"
anchor = [31, 55]
density = 4
frames = 8
variants = 2
embedded_shadow = true
```

Omit a resource to use its installed picture. Declared images are
required. Each role appears at most once. Paths are relative to the pack,
using lowercase ASCII letters, digits, hyphens, underscores and interior
periods with slash separators. Never use links, absolute paths or dot
components. Save a static `.png` in 24-bit RGB, 32-bit straight RGBA or
indexed PNG with its own palette and optional transparency. The decoder
expands indexed color, honors every alpha byte and rejects 16-bit channels,
APNG and grayscale input. Supply display-ready values. No ICC transform,
color key or common palette. See [bounds](M017_1_VISUAL_ARCHITECTURE.md#admission-limits).

| Role | Frames per row | Sample content |
| --- | ---: | --- |
| `greenland.savannah` | 1 | 0x00 · original quieter `grass.png` study. |
| `greenland.bedrock` | 1 | 0x01 · warm ledges and cracks. |
| `greenland.snow` | 1 | 0x02 · cream and periwinkle drifts. |
| `greenland.marsh` | 1 | 0x03 · moss, still pools, reeds and lilies. |
| `greenland.desert` | 1 | 0x04 · windblown apricot sand. |
| `greenland.sand` | 1 | 0x07 · the unnamed sandy material, independently replaceable. |
| `greenland.meadow1` | 1 | 0x08 · Frühlingswiese. Warm sage ground, low broken strokes and occasional tufts. |
| `greenland.meadow2` | 1 | 0x09 · Saftige Wiese. Cooler foliage, thicker leaves and small clover. |
| `greenland.meadow3` | 1 | 0x0A · Sommerwiese. More open olive-yellow grass with gold tips. |
| `greenland.scree`, `greenland.slate`, `greenland.terrace` | 1 each | 0x0B–0x0D · rubble, cool bedding and ochre outcrops. |
| `greenland.steppe` | 1 | 0x0E · warmer, drier margin. |
| `greenland.flower_meadow` | 1 | 0x0F · Blumenwiese. Painted RGBA groups over spring grass. |
| `greenland.lava` | 1 | 0x10 · hot rock. |
| `greenland.void` | 1 | 0x11 · unresolved identity, explicitly temporary. |
| `greenland.upland` | 1 | 0x12 · mountain meadow. |
| `greenland.basalt`, `greenland.cinder`, `greenland.magma` | 1 each | 0x14–0x16 · three distinct lava studies. |
| `greenland.cherry.mature` | 1–8 | Standing animation. Use eight for the full loop. |
| `greenland.cherry.growing` | 3 | First growth stage through last sapling. |
| `greenland.cherry.falling` | 4 | Four events of the existing chopping program, in order. |
| `greenland.granite.single` | 6 | CC01–06. Low boulders through one full peak. |
| `greenland.granite.spire` | 6 | CD01–06. Low boulders through twin peaks. |
| `greenland.pebbles.{large,medium,small}` | 1 each | Two rows per type. |
| `greenland.stone.{small,chips,pair,moss,flowers,coastal}` | 1 each | One row per stone. |
| `greenland.skeleton.{large,small}` | 1 each | Two rows per static skeleton. |

For [small scenery](M017_4B_1_SCENERY.md) choose one suffix from the
braces. The `stone.chips` role requires exactly one row. Map placement
and a missed shot select the same cell. The `scenery` coverage filter
identifies the active role and row. The same suffixes are available
independently under `wasteland.` and `winterland.`.

Granite columns run from one remaining stone to six, left to right.
Use a common anchor and keep the surviving stones in the same position
in every column of a variant row. The shipped strips each have four
rows and include the corresponding shadow in each cell. Omitting
`embedded_shadow` keeps the installed shadow. The same two granite
suffixes are available separately under `wasteland.` and `winterland.`.
Neither set has artwork in this pack. All resources share one budget.

The same tree suffixes apply to `pine`, `birch`, `oak`, `palm1`, `palm2`,
`cypress` and `fir`. Only `pineapple.mature` exists for kind 5. Use one
frame for each decoration, stump or stubble role and four for each
grain strip. The [registry and inventory](M017_4_VEGETATION.md) explain
how to find every ID. Missing roles fall back independently.

**Register provenance.** Set `origin = "independent"` only after
checking authorship of the entire sheet, including every frame and
mask. Set `"placeholder"` for temporary artwork and `"gold"` for an
installed derivative in a private study. Omission means unverified.
The loader rejects conflicting claims for the same path. Split a mixed
sheet into separate bindings where supported. Until then use the least
independent status for the sheet. Keep external source notes with your
work. An origin declaration records the artist’s attestation. Verify authorship separately.

**Terrain.** Each row covers 224 × 112 logical pixels multiplied on
both axes by `span` (1, 2 or 4). Multiply both dimensions again by
`density` (1–8) to obtain the PNG cell size. Both values default to 1.
Stack 1–4 equal variant rows and declare `variants`. Match all four
tile edges. For example, the three ordinary meadows each have two
896 × 448 source rows at density 2, span 2. At native zoom the loader
mixes each pair in broad patches on a 448 × 224 surface.

```toml
[[resource]]
id = "greenland.flower_meadow"
origin = "independent"
image = "terrain/flowers.png"
underlay = "greenland.meadow1"
density = 2
span = 4
light = [32, 27, 15]
```

This example requires a separate declaration of `greenland.meadow1`.
The transparent 1792 × 896 sheet adds petals, stems, leaves and contact
shadows across 896 × 448 world pixels. Only the underlay contributes to
the color of adjoining materials. For a self-contained picture, omit
`underlay`. Chained, cyclic and missing references are rejected.
The loader also rejects `greenland.flower_meadow` as an underlay
to keep its flowers inside the faces selected by the map author.
The original `greenland.meadow` spelling remains an alias for 0x08
in declarations and underlay references.
It no longer claims the other three meadows. Declare the additional
IDs explicitly. Likewise `greenland.sand` no longer replaces 0x04.
An omitted role retains the installed artwork. You may intentionally
reuse one file by naming it in multiple entries.

Set `light = [32, 27, 15]` to limit slope effects to these RGB
increments in either direction. Default gains are [40, 34, 14]. Use zeros
for invariant painted light. The top-level `shadow` is a separate RGB
tint and opacity, default [58, 49, 88, 98]. Transparent terrain shows
the indexed texture underneath.

The map projects nodes 56 pixels apart, staggers rows by 28 pixels and
advances 28 pixels per row. Height raises vertices by five pixels per
step. Repeats cover 4, 8 or 16 columns and flat rows. Each axis shortens
independently when necessary for wrapped maps. Check a 3 × 3 repeat and pan over
slopes and roads at all six zooms. Neighboring painted materials mix at
shared vertices. Edges against installed art retain the strip masks.

### Painting for the camera

Use the opening Roman I view to judge density. The three quiet meadow
swatches guide shape and scale. The full landscape is the color and
spacing reference. Keep the undergrowth quiet enough for a road or a
moving carrier to be legible. These images are guides, separate from the
independently authored source artwork.

* **Spring.** Break short blade groups with longer runs of plain grass.
  Use paired cream buds sparingly. Check the area between the oaks
  and the tent.
* **Lush.** Round each clover leaflet with a cool lower corner and a
  pale upper rim. Use different spreads for mature and small leaves.
  Only a few clumps carry a pink head.
* **Summer.** Bend fine seed stalks in groups, leaving green between
  short yellow tips. Check the isolated view since Roman I has only ten
  of these triangles.
* **Flowers.** Keep rich pink and peach beside cream, yellow and lilac.
  The example draws fifteen group layouts, including single stems.
  Vary width, lean, color combinations, spacing and the gaps between
  drifts. Paint on the transparent sheet. Keep the separate spring
  base seamless.

At double density, use aligned 2 × 2 source blocks for the important
tips and leaf edges. One isolated source pixel fills just a quarter of
a native pixel. Split the larger marks with individual source pixels
where they add detail at 200%. Keep a plant at the same place in both
variant rows to avoid translucent duplicates. Avoid adding contrast to
the entire tile to compensate for a few weak stems.

### Sprites

Give the per-cell signed hotspot in logical pixels from
the top left, positive right and down. This point lands on the existing
node. Equal horizontal cells represent successive frames. Equal vertical
rows represent one to four appearance variants. Keep the same anchor and
logical size throughout a sheet. The cherry art retains a 54 × 57 logical
drawing with transparent space for motion, petals and shadow. The standing
cell is 64 × 72 at (31,55). Its 4× source cell is 256 × 288. The active
sheet measures 2048 × 576. The falling sheet uses 96 × 72 logical cells
to accommodate the falling crown. A node hash chooses the variant. Keep
variant rows aligned between standing and falling. One shared sapling
row suffices.

* Omit `density` and `size` to use the cell's actual pixel dimensions.
  The original `vegetation/sakura.png` works with `anchor = [25, 53]`
  and no other sprite fields.
* Set an integer `density` for exactly divisible 2×, 4× or larger cells.
  Alternatively use `size = [54, 57]` on a single 1254 × 1254 master
  with `anchor = [25, 53]`. Explicit size maps the entire rectangle
  to that aspect ratio. Crop or pad to the intended proportions first.
* Each logical cell must be visible at native size and fit within
  96 × 96. For width w and height h the horizontal anchor x is in
  −16…96, vertical y in −16…112, w − x ≤ 96 and h − y ≤ 56.
  These limits bound overhang when culling. They never reserve land.
* Alpha zero leaves the underlying scene unchanged. Alpha 255 paints the
  exact color at native density, including black. Intermediate coverage
  blends over earlier layers. Set `embedded_shadow = true` when painting
  a translucent shadow into the cell. Otherwise the installed cast
  shadow draws first.
* Optional `player_mask = "vegetation/team.png"` names a separate RGB
  or RGBA sheet of the same dimensions. Red times alpha controls the
  blend toward the territorial owner's team shade. Black leaves the
  original color. Opaque red or white requests the team color. The
  mask never changes shape coverage. Each zoom level filters the
  marked and unmarked parts separately so a dyed edge retains adjacent
  details. Unowned scenery keeps its normal colors. The sample trees
  do not use team dye.
* The mature pose is floor(phase × frames / 8). The phase combines the
  host clock at 30 Hz divided by eight, tree phase and stable node
  offset. Use 1, 2, 4 or 8 cells for even cadence. Growth and falling
  use explicit stages. The painter never advances an animation clock.

At 200% zoom a 54-pixel crown has 108 pixels of drawing width. Both
come directly from the high-density source. At 25% the same width is
about 14 pixels. No filter can retain every twig there. Set a larger
logical desktop for more visible space in fullscreen. Changing only
the output window scales the completed desktop. UI scale stays separate.

## Templates and origin

[meadow.rs](../examples/meadow.rs) draws periodic fields of color, horizontal
brush marks and small tufts with a fixed local seed. To make new templates
give it unused filenames. The tool has no game data input.

```sh
work=$(mktemp -d)
cargo run --release --locked --example meadow -- "$work/meadow.png"
cargo run --release --locked --example meadow -- "$work/dry.png" dry
```

The independent [original tree](../visuals/cozy/vegetation/sakura.png)
began as a text-only ImageGen generation with transparent output and no
reference pixels. The initial prototype used a 54 × 57 box reduction,
52% coverage threshold and 15 visible colors. The supplied scene informed
the art direction. No part of that scene was cropped into this pack.

M017.1b uses the same independent 1254 × 1254 RGBA master, SHA-256
`d315d45be054510c2027aaebc59c7678d2a3fa98c2a276d09deb71131bbe596f`.
The original master stays in the private review directory. The offline
[sheet compiler](../examples/sakura.rs) supersamples it directly, keeps
the rose pink highlight family, animates boughs and blossom clusters
relative to a fixed trunk, and paints a lavender shadow, fallen petals
and a drifting petal. The second crown has a different profile.
The [terrain study](../examples/greenland.rs) and [meadow brushes](../examples/greenland/meadows.rs)
use original periodic marks. The close-up reference guides small coral
and apricot flowers, buttercups, white daisies, purple spikes and open
grass between groups. Keep larger stems behind the low blooms. A soft
violet contact shadow belongs in the transparent detail layer. Inspect
each tile, a repeated field and the authored patches just north and west
of the Roman I tent. Check both zoomed-in petal shapes and the normal
play view before adjusting density. These programs
are optional. Artists can paint the declared PNGs directly.

```sh
cargo run --release --locked --example sakura -- "$master" "$work/sheets"
for study in grass margin sand spring lush summer flowers \
    bedrock snow marsh desert scree slate terrace upland lava void basalt cinder magma
do
    cargo run --release --locked --example greenland -- "$work/$study.png" "$study"
done
```

Keep the soft sage meadow, warm soil, honey beach and dusty lavender
shadows. The mossy rose-grey granite uses the supplied rock sprites
at miniature scale. See the [packing guide](M017_4B_GRANITE.md).
The [land brushes](../examples/greenland/land.rs) work at native
density, using wrapped marks and separate colors for lit lips, cracks
and shadows. The four supplied terrain illustrations guided spacing
and hue. The generator reads no reference pixels. Judge the fields at
100% first and use [matched scenes](M017_2_GREENLAND.md#reproduce-the-review)
to check repetition, contact with water, isolated material identity
and slopes. Keep all botanical details inside the terrain PNG.

<details>
<summary>Original tree prompt</summary>

One independently designed, production-ready tiny pixel-art sprite for a cozy miniature isometric strategy game. Single Japanese sakura tree in full bloom on transparent background. No grass pad, ground, horizon, shadow, label or surrounding objects. Full tree centered, fills square canvas, canopy nearly full width, visible roots. Authentic hand-placed square pixel clusters as if a 60x60 sprite displayed at 16x nearest neighbor, crisp hard pixel edges, absolutely no smoothing. View looking down from 30 degrees. A beautifully sculpted, asymmetric spreading crown of billowing, scalloped blossom clusters, dark dusty mauve and cranberry undersides, muted rose-pink midtones, blush peach tops and a few pale cream flower flecks lit from upper left. Small hints of jade leaves. A visible twisting dark plum-brown trunk forked into sturdy elegant branches, warm bark highlights and spreading roots, trunk lower third visible. Strong readable silhouette with small sky holes between boughs, very few stray petals. Restrained 12-color pixel art, late 1990s game sprite, no gradients. Keep the whole subject uncropped.

</details>

See [validation and design](M017_1_VISUAL_ARCHITECTURE.md) and
[scene comparisons](M017_1_VERIFICATION.md). Keep comparison captures
outside the repository and review art provenance before publication.
