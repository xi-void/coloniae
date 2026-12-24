# M010 · German Gold startup source map

The reference is the installed German V1.51 build. Paths under `game/`
and `include/` refer to the read-only reconstruction. Numeric text IDs
refer to the installed `DATA/TXT/ONGAME.GER`. Pictures are PBM pages
`GFX/PICS/SETUPnnn.LBM` with their own palettes unless indicated.
Coordinates below are top-left pixels in the 640 × 480 menu.

## Baseline before implementation

An isolated copy of the installation ran under DOSBox 0.74-3, 55,000
fixed cycles, sound disabled, unscaled Xvfb display. Captures of the
title, main, Roman, chapter selection, World, free-play, map picker,
options, resolution and load screens stay outside the project. The DOS
profile has two Roman chapters open. Native progress is independent.

`game/main.cpp:231–257,347–353` distinguishes first entry, mission end
and ordinary return. `game/runmenu.cpp:38–80` selects the page before
polling. `game/setupmenu.cpp` defines `MENU::Open` (205), mouse events
(323), commands (400), key handling (750), page construction (829) and
picture selection (1281). A key or left press advances the title and
mission-end screens. Escape walks up a page, then quits at main.

| Page | Resource and control evidence | Result |
|---|---|---|
| German title | 997 | Advance to main |
| Main | 010, nine 200 × 20 controls at x=60, y=140 through 380 by 30. Labels 341, 573, 342–344, 389, 345–347. Footer 355–356 | Roman, World, resume, load, free play, options, intro, credits, exit |
| Roman | 010. Title 394, current label 400–409. Buttons 395 at y=150, 396 at 260 and 397 at 440 | Choose a chapter, play it or return |
| Chapters | 010, title 398, ten rows at (170,125) by 25, back 399 | Select an unlocked chapter and return to Roman setup |
| World | 990 plus WORLD and WORLDMSK at (64,30). Buttons 574 and 354 at y=380 and 410 | Select by mask ID and unlock bit. Start or return |
| Free play | 015, title 348, player rows from y=90, scenario at (40,340), stock at (230,380), start 353 and back 354 at y=414 | Select a scenario and enter a settlement |
| Map picker | 015, 213 × 278 window, title 359, categories 575–577, actions 382–383 | Browse local SWD, old WLD or new WLD maps. Confirm or cancel |
| Options and resolution | 013, 390–391, current resolution 212–214, back 393 | Enter display settings, select a size or go back |
| Load and resume | 010 plus [load window](GOLD_SAVE_INTERFACE.md) or newest occupied entry by running number | Start an existing session |
| Loading picture | 801–803 or 805–806 for green, 804 for wasteland, 810–811 for winter, mission-specific LBM for World | Separate interstitial before play |
| Mission end | Roman 896 or final 895, World 667 or final 666. Text 422, 581 or 582 | Acknowledge and return to main |

See also `game/setupmenu.cpp:644–740,1815–1881` for starting modes and
world masks, `game/controls.cpp:2588–2664,2734–2776,2845–2946` for map
selection, `game/gamemenu.cpp` (`NewestSave`), `game/helpers.cpp:157–211`
for loading art and `include/gametext.hpp` for German text identifiers.
The loading and victory choices are source evidence. The captures above
do not establish their timing.

## Rendering and input evidence

- `MENU::LoadPicture` in `game/setupmenu.cpp:1281–1353` chooses the
  German title and per-page palette. Read the bounded PBM dimensions,
  plane count and row runs. Convert through the existing six-bit DAC path.
  Preserve the German font byte codes and the verified build date. The
  640 × 480 menus never use the terrain palette for RGB output.
- The look definitions in `game/controls.cpp` map the dark-green style
  to IO textures 07 and 06 with edge 03. `CONTROL::Grey` at 179 and
  `RGB::Filter` in `game/palette.cpp:109–124` establish the disabled
  treatment. Average the channels, multiply by 224 and shift by eight,
  find the closest page color and apply the resulting remap twice.
  In-game controls use a different sequence.
- `game/setupmenu.cpp:1815–1876` draws a transparent World sprite.
  Mask zero is outside the regions. A region ID from 1 through 9 selects
  the corresponding open bit. Apply the PAL5 half-intensity filter only
  to locked regions with a nonzero remap. Preserve transparent index zero.
  Read selection and completion anchors from the same verified 63-byte
  mission records as M009. IO bobs 04 and 03 mark victories and selection,
  in that order. `game/settings.cpp:274` makes Europe available initially
  and opens successors of completed regions.
- `game/controls.cpp:2588–2664,3099–3112,3213–3254,3425–3471` and
  `game/textout.cpp:166–174` give an eight-pixel cell with a centered
  glyph for filenames. Fifteen names fit the list. The scrollbar uses
  a twelve-row page, an eight-pixel thumb and a 132-pixel track. Keep
  the page distinction and clamp at the last page. A flag value of zero
  in `MAPSEL::Open` selects four inactive corners via
  `game/frame.cpp:72–86`. Confirm the highlighted row with **Ok**.
  **Zurück** and Escape discard the tentative selection.
- `game/gamefile.cpp:707–733` supplies the map title. The installed
  `DATA/IO/FONT14.FNT` is byte-identical to the record in
  `DATA/RESOURCE.DAT`. `game/helpers.cpp:140–147` centers the banner at
  half screen width minus half the measured string width. Keep those
  integer divisions separate. At 640 × 480 its origin is y=430.
- `MENU::Command` at 524–546, 588–592 and 605–630 opens the newest
  entry, load dialog, free game, stock cycle, display size and chapters.
  `game/gamemenu.cpp:1025–1045` compares used save numbers with a strict
  greater-than test. The first highest number wins. The native index
  already orders legacy unnumbered snapshots by time and slot. The
  gameplay validation path checks the selected snapshot again on launch.
- `game/settings.cpp:179,248–284` distinguishes campaign end, completed
  regions and availability. World selection still suggests the first
  open unfinished region. Its nine-bit profile is independent of Rome.

## Roman chapter availability

**Installed data and direct observation.** The supplied 13-byte
`SAVE/MISSION.DAT` has ASCII 1 at the first two positions and 0 at the
other eight chapter positions, followed by DOS line and file terminators.
With only that file in the isolated DOS save directory, Gold showed I
initially. III did nothing. Selecting II returned to the Roman page with
**Erster Kontakt** selected. Play opened the second mission and its
diary. This verifies the supplied V1.51 installation. Behavior if the DOS
file is deleted or replaced by another edition remains unverified.

**Reconstruction.** `game/setupmenu.cpp:205,236–242` reads this file in
`MENU::Open` into the buffer declared at `include/menu.hpp:142`. The
30-byte buffer exceeds the installed file length. Only the ten chapter
positions matter for these rows. At `setupmenu.cpp:1205–1210` each
text button is disabled unless its position contains ASCII 1.
`MENU::Command` at 620–633 records the zero-based choice. At 715–727
`StartCampaign` uses that index plus 200 for the map. Roman II thus
pairs `DATA/MAPS/MISS201.WLD` with `DATA/MISSIONS/MIS_0001.RTX` and
the opening pair of entries in `DATA/TXT/MISS_002.GER`.

`game/missions.cpp:525–535` parses the final event. On victory
`game/events.cpp:311–325` adds valid target positions to the existing
availability flags. The terminal events in the ten installed Roman
missions target the next chapter through IX. X has no successor. Winning
I targets II again. Winning II grants III even if I was skipped.

**Native decisions.** Keep I and II selectable independently of history.
Choose I initially and use the highest recorded progression for later
suggestions. Keep numbered CLI starts for inspection. Never read a
player's DOS profile into native progress. The chapter screen has no
additional victory badges. Mouse and keyboard share the same enabled
controls and Gold hover art. The arrow and Enter path is a native
convenience. `game/setupmenu.cpp:750–821` supports Escape, and the focus
dispatch at `game/setupdsk.cpp:118` and `game/winbase.cpp:1137` did not
establish arrow selection. Down and Enter had no visible effect on the
chapter list in the isolated DOS run. See the [Roman verification](M010_ROMAN_VERIFICATION.md).

## Native scope and unresolved questions

**Player setup.** The German free-game entry defaults to
`DATA/MAPS4/KARTE01.WLD`. Read the `WORLD_V1.0` header for display
and sort normal files by lowercase stem with a path tie-breaker.
`WORLDS`, `DATA/MAPS3` and `DATA/MAPS4` are the original categories.
The installation contains no SWD sample. The reader accepts plain
compatible layouts. A recognized header alone cannot guarantee a
playable map. The original shifted AKARTE08 remains explicitly rejected.
A subsequent valid selection can be launched immediately. M009 campaign
actors retain their own setup. Free play uses one Roman HQ, fixed starts,
normal visibility and no victory objective. The stock button rotates
the existing Low, Normal and High records.

**Presentation.** `MENU_INTRO` leaves the DOS setup loop for an external
player. `PAGE_CREDITS` uses its own walkers, text and credit pictures.
The local installation includes credits text and `CREDITS.LST`, but no
`GFX/PICS2` picture directory or intro movie was found. Both controls
are disabled. The native host omits the DOS memory estimate and serial
mouse driver descriptions. It shows X11 and the active logical size. The [display milestone](DISPLAY_VERIFICATION.md)
now persists size selections and scales the complete framebuffer.
The native load illustration uses a 640 × 480 interstitial and a rotating
host index. DOS uses timer ticks and scales the image to the game mode
before printing the banner. Fade duration, presentation on larger
displays, held-button artwork, title dragging in the map picker and
the complete victory sequence still need matching DOS runs.

**Recovery.** No-save resume and failed loads display a short native
German notice with details in the terminal. The original simply ignores
resume when no slot exists. Arrow keys and Enter also operate the native
map list. Error recovery, profile selection, scaling and setup limitations
are recorded in [D48–D50](DEVIATIONS.md). See the
[verification report](M010_VERIFICATION.md) for what was compared.
