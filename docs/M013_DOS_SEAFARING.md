# Roman IV in German DOSBox

## Comparison method, 26 December 2026

**Observed original behavior.** The installed German Gold 1.51 program
ran in DOSBox 0.74-3, dynamic core, initially 50,000 fixed cycles, 640 × 480
software surface, no scaler or aspect correction, private Xvfb display
and muted mixer. While waiting for deliveries I adjusted emulator cycles
and frame skipping and used DOSBox fast-forward (Alt+F12, including
2,794 cycles at frame skip 6 and 3,347 at frame skip 3). These
observations establish no timing or audio baseline.
The emulator mounted only a temporary full copy of the installation.
In that copy only, the fourth byte of `SAVE/MISSION.DAT` was set to ASCII
1 to make the chapter selectable. See `game/setupmenu.cpp:238–242` and
`game/events.cpp:317–324`. The script, executable,
map and economic inputs were unmodified. The original installation and
native profiles were never write targets. No in-game cheats were used.

Choose **Römische Kampagne**, **Kapitel auswählen**, **IV – Auf hoher See**,
then **Kapitel spielen**. Use **Fortfahren**, turn on construction aids with
Space and use V for double speed. Pan southwest from the HQ, place a
**Wachstube** at (11,32), start a road at its flag and click the HQ flag.
Split the road at (13,33) and (15,33). This is a new DOS settlement
following the same expansion as the supplied native save. The two
sessions have different inventories, ticks, road histories and cameras.
The measurements below compare eligibility and action results.

## Before occupation

* The medium tab on an owned large site near headquarters offered
  eleven choices without the shipyard.
* **Hauptauswahl** already exposed the ship register before either
  building was unlocked. Hovering the ship at the right of the third
  row displayed **Schiffsregister**. The 252 × 238 window opened in
  the screen center with its upper left corner at (194,121). It read
  **Keine Schiffe vorhanden.** on parchment. The information, first,
  previous, next, last and camera buttons were all visible. The window
  had no compass controls. Right-clicking returned to the main selection
  window. See `game/gamemenu.cpp:148,224–225` and
  `game/shipwin.cpp:99–147,374–395`.
* `DATA/MAPS/MISS203.WLD` contained 13 lower triangle markers on a
  128 × 128 map. Comparing bit 6 of the second WLD layer with the same
  layer in a new DOS save gave zero differences at all 16,384 vertices.
  At (8,36), the complete byte was 0x4e in both files.
* An ordinary F2 save made in an empty slot of the copy confirmed
  HQ (17,28), Wachstube (11,32), road flags at (11,33), (13,33),
  (15,33) and (17,29). The exposed shoreline at (8,36) had no player
  claim yet. The building vertex had a nonblocking decoration and
  six triangles of texture 14. It and all its immediate neighbors had
  elevation 0. The outer ring reached 2, the maximum difference for
  large sites. No road or flag occupied the west, northwest or
  northeast footprint. The entrance at (8,37) was empty with three
  consecutive water triangles (texture 5) and three land triangles.
  At (8,38) all six were water. The game's continent identifiers
  changed between (8,37) and (8,38). Triangle ordering follows
  `game/terrain.cpp:204–222`.
* The read-only probe used the packed layer lengths and run records of
  the newly generated DOS WORLD file. The stored site size is the low
  three bits of the site layer, and the marker is bit 6 of the lower
  triangle. The TRANS flag table begins after its dimensions and pool
  limits. Live records contain a type byte after the usage byte, followed
  by little-endian X and Y. See `game/world.cpp:190–218,249–282`,
  `game/trans.cpp:1030–1042`, `game/g_flag.cpp:200–203,419–438`,
  `include/g_flag.hpp:12–23`, `include/g_way.hpp:8–11`
  and `include/map.hpp:197–207,229–234`. No save or decoder from the
  private comparison is part of the project.
* A second save after the guardhouse finished but before the soldier
  arrived still showed no owner at (10,37) or (8,36). This agrees with
  `game/buildings.cpp:1492–1517`, which requests the garrison on
  completion, and `game/houseaimer.cpp:123–132`, which calls
  `Occupy` when the first ordered soldier enters.

## After occupation

**Observed original behavior.** The first soldier entered the
Wachstube. The border expanded and the diary opened to day 16, where
Erik is introduced and the player is asked to erect a shipyard and
harbor. After **Fortfahren** the construction aid at (8,36) was a
gold castle with an anchor. An F2 checkpoint showed player zero in
possession of (8,36), (8,37) and the event coordinate (10,37).
The empty entrance was still flag-sized and the building site large.

Left-clicking the marker opened **Aktionsfenster** with three size
tabs. There were nine small, thirteen medium and five large buttons.
Hovering row two, column four on the medium tab read **Werft**.
The large tab contained a farm, pig farm, donkey breeder, harbor and
fortress, in that order. Hovering the fourth icon read **Hafengebäude**.
On the unmarked large site (10,27), the fourth option was instead
**Festung**, with no fifth button. This comparison took place after
the same unlock. Individual choices were filtered before drawing.

The following branches used the same DOS settlement. F2 saves verified
the flag types for all three placements. The removal was checked visually.

| Action | Result at (8,36) | Flag at (8,37) |
|---|---|---|
| Click **Bauernhof** on the large tab | Farm construction site, confirmed by its order window | Ordinary, type 1 |
| Reload the post-diary checkpoint with F1, click the empty entrance and choose **Anlegerfahne bauen** | Size 0 despite the retained 0x4e triangle. A click at the former building site offered only view controls. | Landing, type 3 |
| Remove the landing flag | The anchored castle and all three building tabs returned. | Empty |
| Select **Hafengebäude** | Harbor construction site, confirmed by its order window | Ordinary, type 1 |

Both **Straße bauen** and **Wasserweg bauen** appeared on the new
harbor entrance. Road controls test the presence of a flag and the
swimmable edge independently of the flag type
(`game/actwin.cpp:266–291`). A land road from this entrance to
(11,33) succeeded. I split it at (10,36), ordered a Werft at (10,27)
and connected its flag (11,28) to (13,33), with a split at (12,30).
The next checkpoint retained both construction sites and all four
new road flags.

**Diagnosis.** A free coastal entrance may receive a manually ordered
landing flag. Treating every such entrance as if a landing flag were
already present rules out normal buildings and the harbor alike.
The check must distinguish an existing landing from empty mixed shore
and preserve the separate rules for manual placement and automatic
building entrances. The original validates the available footprint
again when a player acts on a construction choice
(`game/actwin.cpp:1003–1010`, `game/trans.cpp:702–745`).

## Shipyard and harbor

**Observed original behavior.** Builders worked on the two sites
concurrently. The completed Werft opened a 226 × 194 panel with a
productivity gauge, board slots and a rowboat selector between the
demolition and production controls. The gauge initially read 0%.
Clicking the selector once changed its rowboat to a sailing ship.
The output picture at upper right continued to show a rowboat.
The gauge later showed 12%.

**Unresolved uncertainty.** During fast-forward, with the Werft and
unfinished harbor windows open, DOSBox aborted after logging invalid
memory accesses. The cause was not established. A fresh DOSBox
instance with the default 16 MB of emulated memory loaded the last
F2 checkpoint via **Spiel laden**. This resumed ordinary construction
at both sites. The switch to ships was after that checkpoint.

**Observed original behavior after loading.** The harbor beacon lit
when the building opened. The finished **Hafengebäude** had the
167 × 416 warehouse panel with empty ware slots. **Nächste Seite**
showed the worker inventory, including one builder. Hovering the fourth
button in the row above the page control displayed **Starte Expedition**.
I clicked it before a single seagoing ship existed. The button became
gray and the available builder count changed from one to zero.
Construction supplies arrived over the road. I reopened the Werft,
switched to ships again and observed the first keel on the shore two
nodes west at (8,27). The next WORLD checkpoint had a hull object
there at stage zero with zero subsequent work steps (0xe400).
The gauge and the lit board slots changed as the shipwright worked.
The visible hull progressed through ribs, planking and a mast. The
shipwright returned from the shore and went back with boards. After
launch the yard began another hull while the first ship sailed to
the harbor. No player transport order was issued.

## First expedition

**Observed original behavior.** With the ship alongside the harbor,
**Hauptauswahl → Schiffsregister** showed **Neptun**, 1/1. Four boards,
six stones and one builder were visible in the cargo row. Only the
northeast, southeast and south arrows were present. There was a
cancel control and no founding anchor. A click on southeast hid the
arrows during travel, leaving the cargo and cancel control in place.
The camera button moved the view to the ship. The separate diary
entry for discovery of the whale cemetery appeared.

On arrival a left click on Neptun opened the register. North,
northeast, southeast, south and a central anchor were now visible.
Clicking the anchor cleared the cargo row and course controls and
started a second harbor with a builder, supplies, a flag and a new
territorial border. The next F2 checkpoint confirmed player-owned
buildings on both (8,36) and (40,46). The ship left the site. The
builder finished the second harbor without a road to any other
building. The beacon lit and I opened its working warehouse panel.
The DOS run establishes a working first expedition through completion
of the overseas harbor. It does not measure a mature overseas freight
economy or verify the gateway and victory sequence.

The corresponding handlers are `game/harbors.cpp:605–638`,
`game/shipwin.cpp:75–82,145–174,203–241,395–429` and
`game/ships.cpp:368–415,768–821`. In particular, a direction
is a side of the search ring. The southeast control here reached
(40,46). This one observation does not resolve every ambiguity
in the original search's cursor movement.

## What the sources establish

**Verified original behavior.** The mission starts with houses 23 and 16
disabled. Event 1 tests ownership of (10,37), then enables those two
houses and delivers its diary entry. Exploring that location alone cannot
trigger this event. Event 2 separately checks sight at (36,47).
The win counter uses event 30 for occupation of (97,68), followed
by the map change and chapter unlock. See
`DATA/MISSIONS/MIS_0003.RTX:18–21,228–242`,
`game/missions.cpp:285–304,536–548` and
`game/events.cpp:236–251,297–324`. Only the first expansion was
used for the DOS eligibility comparison.
`game/actwin.cpp:134–215` checks ownership and available site sizes.
`game/actwin.cpp:443–481` independently filters the selected size,
locked kinds, the HQ, campaign permissions, military proximity and
the harbor marker. `game/sites.cpp:704–730` tests four rings for
military exclusion. It counts the player's military construction
sites, completed enemy military buildings and headquarters.
`game/sites.cpp:321–415,740–753` accepts space for
a flag on a mixed shore but rejects an existing landing flag.
`game/trans.cpp:702–745` requests an ordinary entrance for a new
building. This rule also applies to ordinary houses. Manual flag placement
uses `AnySwim` to choose between a plain flag and a landing flag. A single
edge with swimmable terrain on both sides is sufficient for the latter.
See `game/sites.cpp:159–181`, `game/actwin.cpp:221–253,1044–1049`
and `game/cursorpanel.cpp:139–155`.

The map marker and the availability of water for ships have different
callers. `CanHarbor` reads the stored marker. `MarkHarbors` in
`game/terrain.cpp:543–590` describes how a large site can be marked
using sea two steps away. No call to `MarkAllHarbors` was found in the
reconstructed game startup path. `game/continent.cpp:31–99` connects
all-water vertices, and `game/harbors.cpp:190–235` looks up adjacent
seas when registering a harbor. Neither the construction menu nor
building creation tests for a river landing at a vacant entrance.

The yard costs two boards and three stones. The harbor costs four
boards and six stones. The completed harbor receives its builder
and inventory. Expedition preparation sets aside another harbor's
construction materials plus one builder, ordering missing inputs.
See `game/gametabs.cpp:238–240,259–261`,
`game/buildings.cpp:1492–1526`, `game/harbors.cpp:807–844` and
`game/bldwin.cpp:371–420,612–621,647–654,1031–1053`.

The yard starts in boat mode. The campaign window exposes the mode
selector. In ship mode the worker seeks passable shore without a flag,
adjacent to all-water terrain. One board is debited from the yard
per dispatch, and its player-level accounting changes at the work
site. The first work action sets a hull. Four further actions per stage
through three stages bring the total to thirteen board trips. This
count follows the handlers, independently of how often the screen is
sampled. See `game/buildings.cpp:146,1597–1619,2243–2277`,
`game/mapaimer.cpp:386–390`, `game/aimer.cpp:427–441`,
`game/owner.cpp:1636–1659` and `game/ships.cpp:715–739`.
