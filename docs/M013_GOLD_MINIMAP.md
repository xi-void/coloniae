# Landkarte in German Gold

26 December 2026 · [Intermediate seafaring milestone](M013_SEAFARING.md)

## Controls and layout

**Verified original behavior.** `game/desktop.cpp:343–351,532–558,604–607,669–672,718–721,916–931,1594–1617`
ties the leftmost bottom button (`io032`, text 208) and **L** to the same
window. The focused control can consume keys first. The German Gold
keyboard handler checks for pause before toggling the map. **M** opens
Hauptauswahl. Keypad 5 targets the second desktop. The installed
`DATA/TXT2/KEYS.GER` confirms both players' bindings.

`game/minimap.cpp:462–494,512–560` creates a centered **Landkarte** (text
157). The picture starts at (19,29) within the window. It uses the map's
width and height, except that a width below 144 sets **both** dimensions
to 144. The frame adds 38 pixels horizontally and 88 vertically. The
buttons are 36 pixels square, 52 pixels above the window bottom.

| Button | Local left edge | Action |
|---|---:|---|
| `io067` | 19 | Toggle player colors over terrain |
| `io068` | 55 | Toggle buildings |
| `io069` | 91 | Toggle roads |
| `io090` | Width − 55 | Switch between the opening size and 262 × 312 |

The three filters start enabled and use red stone. The magnifier uses
gray stone and is absent in low-memory mode. All four are ordinary
press-and-release buttons without individual tip text or latched states.
The map window has no tip line. Desktop tips go to registered lines
(`game/controls.cpp:141–171,196–258`, `game/desktop.cpp:1139–1157`).
Resizing holds the upper left corner where space permits. The resize
event subtracts **87** from the outer height, including when restoring
the initial size. See `game/minimap.cpp:215–230` and
`game/winbase.cpp:506–520`.

## What a pixel means

**Verified original behavior.** The game branch of
`game/minimap.cpp:114–124,285–346,354–361,381–429` scales each axis
independently. Multiply the picture coordinate by the world dimension,
then divide by the picture dimension, truncating down. Rows have no
stagger in this view. The camera marker is a separate, clipped sprite.
The desktop idle handler refreshes four rows per pass. Filter changes
and resizes rebuild the picture (`game/desktop.cpp:1015–1028`).

1. With exploration enabled, neither local triangle seen means index
   160. The game tests the viewing player's two bits on that node before
   consulting any overlay. It uses persistent discovery. The main view
   can additionally see edges via neighboring triangles. Turning off
   exploration sets `MAPF_ALLSEEN` and bypasses this mask. No filter
   exposes sight bits or continent IDs. See `game/gamewin.cpp:120–124`,
   `game/owner.cpp:1254–1299`, `include/map.hpp:210–225` and
   `include/ground.hpp:25`.
2. On odd picture-coordinate sums, claimed land uses the owner's
   palette band starting at 128 with a stride of four. Else a grown,
   standing tree can supply a color. For terrain, the right triangle's
   texture determines the record. Zero selects its first UV sample
   (the lower face's top), 255 selects the water color and other indices
   are direct. Apply the node's light through the shade page unless flat.
   The game reads a single color byte across all three terrain sets.
   The editor indexes per set. See `game/owner.cpp:177–188`,
   `game/gametabs.cpp:593–621`, `game/groundtab.cpp:169–250` and
   `game/minimap.cpp:62–71,89–96`.
3. Any nonzero road byte overrides that result with 37. Both endpoints
   of a step count, including the building-to-flag stub. Building
   objects override roads with 255, including construction sites.
   There are no separate symbols for ships, traffic or isolated flags.
   See `game/maproad.cpp:77–154`, `game/trans.cpp:615–623,818` and
   `game/buildings.cpp:239–297`.

**Verified original behavior after leveling.** `game/terrain.cpp:722–757`
updates local light after changing elevation. `LightRect` writes the
result of `LightAt` into the layer read by the map. The native map now
shares the [landscape calculation](ARCHAEOLOGY.md) for affected nodes.
The regression raises the neighbor immediately west of (0,0) across
the seam. With all other heights zero, a rise of four changes light
from 64 to 40 and the test swatch from palette index 236 to 233.

**Verified original behavior.** Left-down sends the sampled node via
command 10000 after wrapping the local picture coordinates. Gold
subtracts terrain elevation and half the view size. Its horizontal
destination omits the half-cell shift on even rows and full-cell shift
on odd rows used by the landscape projection. The marker follows the
nearest projected node to the normalized camera center, scaled back
to the picture. Shape 23 supplies the four arrows. Right-down returns
to the enclosing window's close handler. The movement branch checks
for a drag flag but no activation was found in the game minimap.
See `game/minimap.cpp:141–214,396–409`, `game/gamewin.cpp:351–362`,
`game/mapview.cpp:964–1042,1884–1892`, `include/shapes.hpp:9` and
`game/controls.cpp:755–780`.

## DOSBox check on Auf hoher See

**Observed original behavior.** DOSBox 0.74-3 ran German Gold 1.51 on
a private Xvfb screen, 640 × 480, surface output, no scaling, dynamic
core, 50,000 fixed cycles, 16 MB and muted mixer. Only a disposable
copy was mounted. From **Spiel laden** I opened a copy of the earlier
[Roman IV DOS run](M013_DOS_SEAFARING.md), entry 28 at 0:53 with a
settled second island. The original installation and saves remained
read-only. No private captures or fixtures are included.

**L** opened a 182 × 232 window at (229,124). The magnifier kept that
corner fixed. Clicks on the second island, the undiscovered lower
right corner and the home coast moved the main view without closing
the map. Only one of the marker's four arrows fit at the far corner.
Right-clicking the picture dismissed it and exposed the lit home
harbor. The bottom button reopened the map with its original size
and filters. A title drag survived close and reopen. **L** restored
the rolled-up window. **Esc** and **Alt+W** both closed it. **L**
left the open and closed states unchanged during pause.

For the pixel comparison I moved the marker over unknown land, away
from the explored islands and the mouse. I read the checkpoint's
packed WORLD layers (`game/world.cpp:190–213`, `include/world.hpp`),
the installed executable's ground, tree and water records, and
`TEX5.LBM`, `GOU5.DAT` and `PAL5.BBM`. After six-bit DAC expansion,
the independent prediction matched every explored pixel.

| Picture | Explored samples | RGB mismatches |
|---|---:|---:|
| 144 × 144, defaults and each successive filter disabled | 1,198 in each of four captures | 0 |
| 224 × 225, all three disabled | 2,877 | 0 |
| 144 × 145, magnifier restored | 1,190 | 0 |
| 144 × 145, title restored via L | 1,190 | 0 |

Disabling ownership, buildings and roads in that order changed 280,
8 and 35 pixels respectively, exactly at the predicted positions.
The only colored pixels on unseen land in the centered-marker check
were the 76 arrow pixels. These observations cover the German DOS
game on this map. Other terrain sets, exploration off and second-player
controls have source evidence only in this comparison.
