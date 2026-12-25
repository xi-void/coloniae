# M013 · Territorial border stones

**25 December 2026.** A Roman player saw Roman stones in the home color
around every opponent. A Nubian player in Freies Spiel saw Nubian stones
everywhere. Two lookups needed correcting.

* The renderer used the **local** national list and always drew shade
  group zero. The new path looks up slot zero in the **territorial
  owner's** list and applies that player's color. It reads the live
  ownership overlay, including claims changed since the map loaded.
  A captured building can retain its original national architecture
  while the surrounding stones change hands.
* The nine World maps defaulted every leader to zero. The loader now
  validates the active leader IDs from the map header against the
  installed cast records. The same presentation inputs also supply
  World portraits, national buildings, flags and uniforms. Roman campaign
  scripts and Freies Spiel already supplied their own rosters. No change
  to AI policy, land claims, occupation, alliance rules or save encoding.

## Verified original behavior

* `game/owner.cpp:544–546,574–576,1075–1175` and `include/map.hpp:245–248`
  distinguish the edge mask from the masked territorial owner. A border
  connects same-owner nodes with a differently owned or neutral third
  vertex on either side. Each territory draws its own side of a frontier.
* `game/mapview.cpp:19–30,505–565,898–930,1624–1650` and
  `include/gamectl.hpp:73,84–96` identify the player-indexed national
  lists at GAMECTL offset 0x40. DrawTile takes the current owner's slot
  zero after the tile's roads. The object pass follows. East, southeast
  and southwest bits select the two projected endpoints and the midpoint
  of each edge. Add half the signed displacement to the start, truncating
  toward zero, including the height term of five pixels per elevation unit.
  There is no separate shadow call or animation phase for a stone.
* `game/gamectl.cpp:482–523` and `game/settings.cpp:37–66,136–143` trace
  leader to nation, then nation to one shared installed list per terrain.
  The Z lists in `DATA/MBOB` use the ordinary files on green and wasteland
  terrain and W-prefixed files in winter. The color argument to
  `SHADEBOB::Draw` (`game/bob.cpp:499–512`) is 128 plus four times
  the Gold player slot. Native Freies Spiel keeps that slot even when
  disabled rows leave gaps between players.
* `game/setupmenu.cpp:644–679,716–741`, `game/gamefile.cpp:706–740`,
  `include/cntrl.hpp:61–72` and `game/missions.cpp:558–564` separate
  World header leaders from scripted computer players. The seven
  MAPHEADER.nations bytes at WLD offsets 85–91 hold **cast IDs**.
  AFRICA.WLD assigns three different Nubian leaders to the opposition.
  Roman II instead assigns its Nubian opponent through the mission script.

**Installed file evidence.** Slot zero is a type 4 SHADEBOB in all eight
lists. The winter and ordinary slot-zero payloads are byte-identical
within each nation. All literal pixels lie outside 128–131. Only the
shade runs use those four indices, so the existing player-color blitter
preserves the literal stone and base pixels.

| Nation | List stem | Size | Hotspot | Opaque pixels | Player-color pixels |
|---|---|---:|---:|---:|---:|
| Roman | ROM | 11 × 11 | 3, 10 | 62 | 13 |
| Viking | VIK | 12 × 13 | 4, 12 | 94 | 14 |
| Japanese | JAP | 13 × 14 | 4, 13 | 92 | 13 |
| Nubian | AFR | 12 × 19 | 4, 18 | 118 | 13 |

## Observed original behavior

In a disposable copy of German Gold, launch S2.EXE under DOSBox 0.74-3
with dynamic core, 50,000 fixed cycles, sound off and no scaler. Select
**Freies Spiel**, **Tor an Tor**, **Aufklärung aus** and fixed starts.
Use Octavianus, Knut, Mnga Tscha and Yamauchi in that order. From the
HQ move five steps right and two down. Compare the 640 × 480 view with
the native KARTE10 start at seed 1234, camera on (32,34), tick and palette
step zero. A disposable native build allowed replaying the previous
local-list draw call at its original place in the object loop with the
same inputs.

An independent reader expanded the four slot-zero run streams using
the six-bit DAC colors of PAL5.BBM. Search the DOS capture for complete
nontransparent masks in the specified colors. One viewport translation
of (+60,−20) places 49 of 50 complete DOS markers inside the native
frame. The remaining Japanese marker would be at x=656. Before the
correction all 35 opponent stones differed, with 2,280 mismatches in
4,370 opaque RGB samples. All 49 shared markers now match exactly.

| Player and nation | Color | Example DOS anchor | Native anchor | Markers | Wrong pixels before | After |
|---|---|---|---|---:|---:|---:|
| 1 Roman | Blue | 302,42 | 362,22 | 14 | 0 / 868 | 0 |
| 2 Viking | Yellow | 484,265 | 544,245 | 11 | 671 / 1,034 | 0 |
| 3 Nubian | Red | 92,288 | 152,268 | 10 | 839 / 1,180 | 0 |
| 4 Japanese | Purple | 344,89 | 404,69 | 14 | 770 / 1,288 | 0 |

This comparison covers complete markers detected in the DOS capture.
It excludes partially covered stones, transparent background, frame,
cursor and other map pixels. The native frame contained additional
complete markers. For instance, at DOS (148,260) and native (208,240)
all 13 blue pixels agree but three pixels at the base are brown in DOS
and green in the native render. This partially covered marker is outside
the table. Later terrain draws in Gold are a possible cause. The sample
does not establish a whole-frame match.

## Native regressions

```sh
S2_DATA=/home/anon/Games/siedler2 cargo test --release --locked --lib border_tests -- --ignored --nocapture --test-threads=1
```

The Tor an Tor regression uses the four anchor examples above. The
controlled two-settlement fixture fixes the VGA camera on (34,5),
east edge midpoint (348,240), seed 1234, tick and palette step zero.
It checks each opaque pixel of the installed stone independently of
the rendered player's roster entry. A second setup puts a Roman
opponent in color slot six opposite a Nubian human in slot zero.
The three terrain sets exercise all eight list files. These are CRC32
values for the controlled rival crop at slot one, 16 × 22 pixels from
(341,220), row-major little-endian u32 RGB values.

| Terrain | Before, any rival | Roman | Viking | Japanese | Nubian |
|---|---|---|---|---|---|
| Green | 2a9f895f | 2fe2efe8 | 431e41b5 | 8400c8b3 | 26a43838 |
| Wasteland | 02a432c9 | 52c0a402 | 4d0c2959 | a75546e6 | 2b309ddf |
| Winter | cff4bef3 | d781a9bb | 31821c04 | 8f694490 | dccc32a3 |

The guardhouse check occupies (19,14), observes the new Roman border
at (19,5), then calls the same post-transfer handler used after a
military victory. It checks the Nubian stone there while the building
retains a Roman builder, repeats with a second Roman leader, and checks
the cropped pixels and complete checkpoint across native save/load.
After destruction of the rival HQ the original HQ border vanishes at
(34,5) and the captured post still carries its own territory. The
fixture isolates those transitions from AI decisions and combat timing.

All nine World maps compare the active cast IDs to the installed headers.
Two starts per map, with corrected leaders and with the old all-zero
leaders, produce identical encoded saves at tick 256. Restoring the
old bytes against the new mission agrees immediately and again after
64 more ticks.

**Unresolved uncertainty.** The DOS comparison used green terrain with
exploration disabled. Winter and wasteland, sparse colors, capture and
HQ loss have native checks only. Gold gates each edge on the sight of
an adjoining triangle (`game/owner.cpp:1254–1364,1373–1420`). Native
visibility remains node-based. The ground cache is separate from the
road and marker pass, so steep terrain overlap and individual fog-edge
stones still need controlled comparisons. Captures and game data stay
outside the repository.
