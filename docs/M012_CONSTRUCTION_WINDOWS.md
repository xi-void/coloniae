# M012 · Construction orders

The order window shows the building being commissioned. Look at the site
on the map for material deliveries and the builder's progress. The German
caption is **Auftrag der Baustelle**. Moving the hand over the picture
leaves this view intact. This correction supersedes the earlier M012
hover description.

## Verified original behavior

* `game/bldwin.cpp:309–372` selects a 226 × 194 plain window for
  unfinished buildings. `DESKTOP::PlaceAtMouse` in `game/desktop.cpp`
  places it 40 pixels to one side of the pointer, vertically offset by
  −107, then fits it to the desktop. The heading uses the German
  building name. The original bitmap lettering, frame and patterned
  background use the same alignment as the [other Gold windows](ARCHAEOLOGY.md).
* `BLDPIC::Draw` in `game/bldwin.cpp:808–831` handles both site flags
  together. It centers the order text (505) at line offset 22 within
  the canvas and draws the **complete** commissioned building at local
  (119,131). The picture starts at 250 plus five times its picture
  number. `game/mapdraw.cpp:460–475` draws its national shadow first.
  Material icons, worker status and the productivity gauge belong to
  different drawing paths.
* German help, demolition and go-to controls occupy (16,147,30,32),
  (50,147,34,32) and (179,147,30,32), respectively, with images
  `io003`, `io005` and `io089`. See also `BLDWIN::Event` and
  `BLDWIN::Command`. In DOS, help opened **Was ist das?**, the fire
  icon opened **Abreißen?** and go-to centered the entrance while
  retaining the order. The native simulation still validates any
  demolition request.
* On the map, `game/mapdraw.cpp:519–607` and
  `game/buildings.cpp:1449–1486` distinguish preparation, foundation,
  framework, building and completion. Available boards and stones stack
  at the national door offset, eight pixels between columns and four
  pixels upward per item. No stock means no stack. Materials already
  incorporated are absent from these piles. Slots 2223 and 2224 follow
  the material picture numbers and ware base. The popup has no matching
  requirement slots or silhouettes.
* The completion path closes the building window before making it ready
  (see also `game/display.cpp:319` and `game/desktop.cpp:1446`).
  Native input now releases a captured site button and closes the
  order on completion. Click again to open the appropriate completed
  window. A final construction animation at 100% remains a site.

## Observations and regression checks

The reference was the user's German 1.51 installation in a disposable
DOSBox 0.74-3 session at 640 × 480, dynamic core, 50,000 cycles. In Roman II
a sawmill connected to HQ progressed through deliveries and construction
while the order stayed open. All 157 sampled order rectangles matched the
initial one until closure. The newly opened workplace had a productivity
gauge. No simulation timing is inferred from this sampling.

Compare the following complete, unscaled 226 × 194 RGB rectangles using
the installation test's word-wise FNV hash. The cursor offsets are local
to the rectangle. No proprietary fixture goes into the project.

| Scene | DOS origin | Hand offset | Resting hash | Hover hash |
|---|---|---|---|---|
| Jagdhaus | 361,192 | 114,119 | `485aa3c236363c96` | `10c16e571e9a2002` |
| Sägewerk | 219,189 | 102,110 | `cc7d80ec1dc16c78` | `81dfb046a4f75986` |
| Holzfäller | 250,95 | 110,109 | `ce9af407cbd5992d` | `49534643dbc75a91` |
| Wachturm, Der Fladen | 195,0 | 130,108 | `16d33cd8d71cf938` | `9a18ff6ed52663f3` |

Before the correction the hovering Jagdhaus and Sägewerk differed by
2,333 and 2,669 pixels. The corrected Roman panels matched at rest and
on hover. The Wachturm capture required the Japanese art and wasteland
palette. A separate local comparison with that combination matched both
crops. This verifies the drawing path with the matching resources.
Ordinary player starts still use Roman art.

`construction_orders_match_dos_through_supply_building_and_hover` runs
the first three buildings from empty through partial supply, all materials
delivered, final material consumed, final animation and completion. It
compares help hover and press, closes the captured window, checks the
reopened sawmill against DOS and compares checkpoints before and after UI
work. The warehouse and harbor full-frame checks now use the placement
of a newly opened 167 × 416 store. A separate before/after trace of four
construction runs matched for stage, stock, consumed material and progress.

**Remaining scope.** The renderer still overlays stacks after the map
building. Gold can draw piles before the structure with a builder present.
Exact on-map occlusion and phase cropping are outside the window correction.
No change to the work schedule, inventory, simulation or persistence was made.
