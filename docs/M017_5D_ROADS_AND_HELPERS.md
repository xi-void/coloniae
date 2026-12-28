# M017.5d · Cozy roads and construction

Select `--visual-profile cozy`. Press Space for site assistance. A single
highlight still follows the pointer with Space off. Click a flag to open
the activity window, select the trail or boat and point at a destination.
The chevrons describe elevation. The arrow takes a step back. The ring
identifies a legal endpoint. The original origin click cancels the draft.

This is an opt-in presentation change. German Gold remains the default.
M016.2–M016.9 remain paused. No simulation, AI, logistics, movement,
terrain resource, building sprite or save-format changes are included.

## Sources and scope

The local base was `f32c0c7`. The rendering paths in the kit's `0076326`
reference were still present. See the [German Gold handler findings](ARCHAEOLOGY.md#m0175d--construction-and-roads)
and [presentation deviation](DEVIATIONS.md#m0175d--cozy-roads-and-construction).
Reference evidence comes from the reconstructed handlers and the German
installation. The matched captures compare two native builds.

The supplied `M017.5d-Cozy-Roads.zip` had SHA-256
`fcddee5d489bd06178c7884de9b62d08a1c2a9b7de142afb3bfcba55989488c6`.
The supplied checksums passed. The nine PNGs in
[construction](../visuals/cozy/construction) match the archive's
`Atlases` directory byte for byte. The pack's author reports generated
illustrations and two reused Cozy glyphs. Provenance remains **Unverified**.
Masters, loose sprites, saves and review images stay outside the repository.

The [optional pack bindings](M017_1_COZY_PROFILE.md) are independent.
The shared HUD construction set uses the Sakura windows. A declared
set must supply every density at the expected dimensions as static
8-bit RGBA. The existing bounded reader checks each file before pixel
allocation. Omitting both entries retained installed markers, contextual
hands, icons and roads in the compatibility inventory. Substituting
the 1× map for the declared 2× sheet failed with the path and required
480 × 320 size. Gold ignored that malformed external pack. The coverage
catalogue uses the paths opened by the loader. If a sheet is also used
as a sprite, player mask or terrain texture, the two declarations must
agree on its origin. The roads-only regression checks a valid pack,
conflicting origins for the same file and an invalid 2× road sheet.

## Sites and signs

| Site | Passive slot | Hover slot | Passive body opacity |
| --- | ---: | ---: | ---: |
| Flag | 50 | 40 | 65% |
| Small | 51 | 42 | 75% |
| Medium | 52 | 43 | 75% |
| Large | 53 | 44 | 75% |
| Mine | 54 | 41 | 75% |
| Harbor | 55 | 45 | 75% |

The existing `Aid::at` query controls owner, site and harbor eligibility.
The complete 40 × 40 cells anchor at (20, 28). The renderer caches each
camera size independently of the desktop scale. Passive cells stay in
the object pass before labels and figures. The world cache includes the
eligible hovered node, so a change of hover restores the old cell and
omits the new one beneath its complete highlight. The selected node and
all of its wrapped copies share this decision.

[Renderer constants](../src/render/mod.rs) `FLAG_HELPER_PERCENT` and
`BUILDING_HELPER_PERCENT` specify the desired effective body opacity.
The source body alpha is `BAKED_HELPER_ALPHA = 232` out of 255 across
the three sheets. The renderer scales premultiplied RGB and alpha together
by the requested fraction divided by 232/255, capped at unity. With
8-bit rounding the body reaches 166/255 and 191/255 respectively.
Feathered edges keep their relative coverage. Full-strength highlights,
road indicators, hands and actual player flags bypass this attenuation.
Only the test renderer can temporarily override the two percentages.

The existing draft preview skips illegal steps. Level uses 60, rises use
61–63 and falls use 64–66, saturating at three steps. A plain extension
marks the destination. Joins and splits put the grade at the wrapped
midpoint and ring 20 at the destination. The tip is 21, the open brackets
are 22 and undo is 67. Activity selection shares 20. The minimap retains
installed marker 23.

## Activity and cursors

The [activity painter](../src/render/interface/paint/icons.rs) distinguishes
page, action and icon family. Tab 52 opens roads. IO 52 places or finishes
a flag. Other bindings cover building sizes, mines, landings, boats,
demolition, cancellation, display and observation. The existing house
button, geologist and scout illustrate their original actions. The harbor
cell is reserved because the building choice uses national building
art and has no separate tab. Pressed translation, selection, clipping,
disabled tint, labels, hit areas and confirmations stay with the desktop.

The final hand is chosen in order of file wait, captured scrolling,
visible draft and ordinary glove. The pin's full-cell hotspots are
(10, 7) released and (10, 6) pressed. The hourglass uses (16, 16).
Each is scaled once with the cell and subtracted from the physical
framebuffer point. The pressed glove shares the original full-colour
image. During a draft the final position sample determines both the
pin location and whether the pointer is over a window. This avoids
showing the previous hand for a frame when crossing a window edge.
The late sample cannot affect input capture or commands.
Right-drag uses the captured flower position. The launcher
keeps the host cursor hidden during screen changes and can restore it
for a pack without a hand. Installed hands retain logical offsets.

## Greenland surfaces

| Surface | Material | Atlas row from zero |
| ---: | --- | ---: |
| 1 | Warm packed earth | 0 |
| 2 | Honey sandstone paving | 1 |
| 3 | Transparent turquoise waterway markers | 2 |
| 11 | Weathered mountain trail | 3 |

The [road pass](../src/render/roads.rs) reads the same four packed fields
for completed and preview roads. The network still supplies promotion,
the southeast building entrance and node ownership. The mountain override
selects 11. The shared unwrapped E, SE and SW quads use the endpoint
heights. Each strip spans 48 × 16 texels, with a separate 15 × 15 node
patch starting at x = 48. Multiplying the rectangle by the source density
keeps samples clear of padding and adjacent materials. World art uses
1× through 100% zoom, 3× at 150% and 2× at 200%.

The [rasterizer](../src/render/raster.rs) clips at framebuffer resolution.
It keeps quarter-pixel positions, interpolates texel-centred coordinates
and land light with integer barycentric weights, and gives the shared
diagonal to one triangle. Land uses the Cozy light response around 64.
Water stays flat lit. Transparent samples preserve the current ground
and cycling water. The indexed road page is bypassed for these surfaces.
The existing road tile and terrain caches own redraws. Winterland and
Wasteland retain their installed materials and can bind separate sets
in a future pass.

The first 200% fork capture showed a sandstone corner protruding at the
mountain transition. A diagonal end reaches five native pixels beyond
its node while the patch extends three. The Cozy pass now clips the
overhang to the combined bounds of the two endpoint squares, keeping
the original vertices, interpolation and texture scale. Patch courses
also run horizontally to meet eastbound strips. A regression checks
both diagonals at every zoom for stray end pixels and an unbroken centre.

The inventory lists 375 new rows across all landscapes. Each has 23 map
slots and 16 controls at three densities. Greenland additionally has
four strips and four junctions at three densities. The coverage probe
records the selected sources at draw time. A listed resource can remain
unseen, including the reserved harbor cell.

## Reproducing the checks

Use the [installation variables](../README.md#verify) and an optional
private copy of the developed Roman IV save in `S2_SIEGE_SAVE`.
The capture target must be an empty directory under the system temp
directory. Omit `S2_UI_FRAMES` to skip writing pictures.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
frames=$(mktemp -d)
S2_UI_FRAMES="$frames" cargo test --release --locked --lib -- --ignored --nocapture --test-threads=1 visual_construction visual_sakura_cursor_roles visual_coverage_filters visual_sakura_watch_on_indexed_landscape
cargo test --release --locked -- --include-ignored --nocapture --test-threads=2
cargo build --release --locked
target/release/settlers2-rs --visual-profile cozy --asset-inventory "$frames/cozy.csv"
target/release/settlers2-rs --visual-profile cozy --windowed --resolution 854x480 --silent
```

The [matched test](../src/render/interface/acceptance/visual/construction.rs)
uses 854 × 480, phase zero, a fixed pointer, assistance off and on and
camera zooms of 25, 50, 75, 100, 150 and 200 percent. Adventure Island
is the [previously tested map](M017_4B_GRANITE.md) listed as Adventure
Land in the English launcher and Abenteuerland in German.
It uses `DATA/MAPS4/KARTE12.WLD`, seed 1234 and a Japanese HQ at
(100, 92) and an eastward draft at tick 2. Roman IV (`MISS203.WLD`)
uses a private copy at tick 112386, payload CRC32 `8c2b15dd`, with the
HQ at (17, 28) and the existing Harbor at (8, 36). The test checks each
live frame against a cold render and compares the simulation checkpoint
before and after painting. The English and German activity views use the
Smaller and Largest interface settings with released and held buttons.

The private comparison sheets use unscaled crops. Both 100% and 200%
pair the previous Cozy build with this change. The opacity sheet fixes
the camera at 100% and compares 50% for every passive site, the shipping
75% building and 65% flag settings, and the original source alpha. The
Roman comparison pans 220 pixels west and 158 north of the HQ so that
the busy settlement and buildable sites share one frame.

## Results

Formatting and strict all-target Clippy passed. The standard test
run passed 493 checks, with 190 ignored. Incremental compilation and
development and test debug information were off to limit disk usage.
The tests include 24 road-network cases, both marker orders, source
alpha, clipping, light, water, texture bounds and single blending.
The controlled 16 × 16 fixture puts a mixed fork on both map seams and
a four-step water route across open water. The test compares pan and
return against a fresh frame at all six zooms and checks restoration
after cancelling a preview and deleting a finished route.

The five focused release checks passed, including cursor capture,
coverage and the first RGBA layer on an indexed landscape. All 48 Gold
frame CRC32s matched the native baseline. A repeat with the full pack
reproduced all 96 Gold and Cozy checksums. These examples use 100%
camera zoom with assistance on.

| Scene | Gold before and after | Cozy before | Cozy after |
| --- | --- | --- | --- |
| Japanese HQ | `26a1da53` | `9754c0ab` | `21f1a001` |
| First draft | `e1f5ad20` | `5ed8731a` | `f7066e9b` |
| Roman IV HQ | `329620d7` | `84b89c98` | `9b20f530` |
| Harbor | `1e5a0a62` | `02916a2d` | `a2cdea62` |

The release suite with ignored checks enabled reported 683 passes
(593 library, 58 binary and 32 integration). All 17 README example and
soak commands completed. The three paired 100,000-tick visual runs
retained save CRC32s `65d8f0a4`, `ebfa3606` and `16522e56`. The two
Roman IV expedition and service checks were repeated separately with
their matching copies. SHA-256 confirmed all twenty original saves
unchanged. Optional soldier, dispatch, trade, archipelago and direct
service fixtures were unavailable. Tests gated on these returned early.

### Rendering cost

The release capture test also times 51 alternating three-pixel pans at
the developed Roman HQ, assistance off, 100% camera. These are CPU
`draw_play` times including world redraw and RGB composition. For the
first run use an external copy of the pack with just the `[roads]`
section omitted, keeping the new controls. Run the same release test
from the directory containing that copy's `visuals/cozy` tree and then
from the repository root. Leave `S2_UI_FRAMES` unset for timing.

| Local X270 run | Median | p95 |
| --- | ---: | ---: |
| Cozy with installed roads | 10.84 ms | 23.28 ms |
| Cozy with supplied roads | 9.97 ms | 14.60 ms |
| Gold in the second run | 4.50 ms | 5.54 ms |

These are short sequential samples subject to host load. They do not
establish a speedup or measure presentation latency.

### Native walkthrough and limits

The initial walkthrough used `target/release/settlers2-rs`, SHA-256
`c901d98b6b548454bec1523a28f5c2be7f0cdce98b8abffeca32fd4a03738520`.
On a private Xvfb screen with CPU presentation and isolated settings
and saves, Continue and F1 both loaded Roman IV. The hourglass appeared
over the selected slot. The walkthrough opened the minimap, panned to
Harbor (8, 36), opened its inventory, traversed all six camera levels,
lost focus during captured scrolling and returned to the launcher.
XFixes reported zero visible system cursor pixels at the sampled
launcher, load, play, drag and focus transitions.

Free Play at 125% interface scale exercised the Japanese HQ entrance.
The trail action started a manual step, a distant click extended the
draft and the flag action completed it. A midpoint flag split the road.
Another route joined the eastern flag. Undo reduced a two-step preview
to one step. A separate double-click on the origin cancelled the draft
without opening another window. Three flags and three roads remained.

The final native release after review had SHA-256
`416a14e63259ce59afb1aa6b09ba46f864b2467dc2dea7bb0ee9eb7bceed9190`.
In Roman IV at 125% interface scale, the pointer crossed the Main
selection window in both directions during a draft. The glove appeared
over the window and the pin returned on the map. A blocked click showed
the pressed hand. Cancelling at the origin left 202 flags and 234 roads.
All 96 frame checksums matched the pre-review run. Four asset inventories
were also byte-identical across the review builds. These covered Gold,
Cozy, a legacy pack and a pack with construction controls but no custom
roads, inventory or window icons.

The final fork capture showed the trimmed transition and the water
fixture retained moving-water visibility between markers. The controlled
seam fixture and the live harbor cover different situations. The checks
do not exhaust every slope or traffic arrangement. Physical display
flicker, fractional desktop scaling outside the game, direct DOS pixel
comparisons and artwork licensing remain open. No review captures or
private fixtures are included here.
