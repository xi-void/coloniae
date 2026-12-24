# M008 · Remaining Roman buildings

The German Gold catalogue has 32 building IDs. The HQ is founded separately.
All 31 others now go through the same activity window, validation, entrance,
construction and staffing path. The table covers the 16 additions since M007.
Use `--play` for an unplanned settlement. Use a yellow construction marker and
the indicated size tab, then connect the southeast flag to a staffed land route.

## What to expect

| Building | Tab | Conditions and observable result |
| --- | --- | --- |
| Förster · forester | Small | Needs a forester and plantable ground. The worker walks out to plant. Young trees change stages, eventually supplying the woodcutter. |
| Steinbruch · quarry | Small | A stonemason removes one unit per successful visit to a surface rock. The last visit clears it. This is separate from mining granite. |
| Jäger · hunter | Small | A hunter selects reachable game, approaches, shoots, dresses the carcass and brings back ham. Ducks are ineligible. |
| Eselzucht · donkey breeder | Large | Grain and water produce a donkey. The animal travels to a reachable store and becomes available there only on entry. |
| Waffenschmiede · armory | Medium | An armorer consumes iron and coal per batch. The first output is a shield, then a sword, alternating per workshop. |
| Münzprägerei · mint | Medium | A minter consumes gold and coal for one coin. Occupied garrisons can request coins. |
| Werft · shipyard | Medium | A shipwright uses one board per boat in the default mode. A boat is a ware. |
| Brauerei · brewery | Medium | Grain and water produce beer. A helper, beer, sword and shield in the same store permit one private to be trained. |
| Lagerhaus · storehouse | Medium | Opens without a grant of supplies. Its builder enters local inventory. It receives production and supplies workers and goods through its own gate. |
| Hafen · harbor | Large | Also requires a harbor marker on the lower triangle. Skips leveling. Functions as a land store. |
| Baracke · barracks | Small | Needs a private. Two soldier slots and one coin slot. |
| Wachstube · guardhouse | Small | Needs a private. Three soldier slots and two coin slots. |
| Wachturm · watchtower | Medium | Needs a private. Six soldier slots and four coin slots. |
| Festung · fortress | Large | Needs a private. Nine soldier slots and six coin slots. |
| Aussichtsturm · lookout | Small | A scout records sight to radius 20. The sandbox already displays the world. The scout does not claim ground. |
| Katapult · catapult | Medium | A helper stocks up to four stones. With no opposing garrison, the building waits without consuming ammunition. |

Soldier slots describe capacity. In this unthreatened settlement the default
request is one soldier at each garrison. Construction alone does not extend the
border. The first resident enters, claims uncontested ground and gains sight.
A private can be promoted four times using four coins. A general stops
requesting more. Recruitment, construction, transport and promotions all
advance on the 8 Hz simulation clock.

## Evidence and confidence

Paths below refer to the read-only reconstructed Blue Byte tree. File offsets
refer to the supplied German Gold V1.51 `S2.EXE`. They are specific to that
build. The native executable reads the user's installation at run time.
The tests use independently defined scenarios. No original file or extracted
data block is needed in the repository.

### Catalogue and construction · high confidence

- `include/building.hpp:11–42,171–196`, `include/game.hpp:25–92` and
  `game/gametabs.cpp` identify types, jobs, wares and record layout.
  `src/assets/stock.rs::validate_industries` checks the rules against the
  27-byte building records at `0x1cb60c` and 8-byte job records at
  `0x1cb96c`. Checks include group, worker, tool, steps, fixed output
  where applicable, ordered inputs and capacities, construction cost, size,
  radius, sight and occupancy. The installed picture word drives the icon.
  Type 24 remains reserved for HQ.
- `game/actwin.cpp:441–480`, `game/sites.cpp:615–641,704–753` and
  `game/buildings.cpp:239–298` separate size, harbor eligibility, leveling
  and military exclusion. `NoMilitaryNear` checks four rings for HQ and
  military neighbors, including friendly orders still under construction.
  `plan_site` serves both activity-window enablement and replay admission.
- `BUILDINGS::Build` and `MakeReady` in `game/buildings.cpp:1449–1532`
  distinguish workplaces, military sites and inventories. The store record
  has no permanent job. The builder stays at the new store. A later departure
  must withdraw that builder from the appropriate gate.

### Production and storage · high confidence in conversions

- `game/buildings.cpp:792–901,1167–1294` covers `Work`, `Finish`,
  `StartWork` and `Tick`. Special cases override a simple output lookup.
  The armory alternates. The donkey breeder creates a figure. The shipyard
  starts in boat mode. `src/logistics/industry.rs` advances the batch and
  hands finished goods to transport. `stores.rs` handles living arrivals.
- `game/trans.cpp:1096–1181,1190–1260` separates update phases and local
  recruitment. At default recruitment, stock of all three goods and available
  helpers bound the number of privates. Replenishment shares the land allowance
  between stores with a minimum of one helper subject to capacity.
  `game/houseaimer.cpp:367–468` documents door occupancy and departures.
- The [native source-selection policy](ARCHITECTURE.md#m008-logistics)
  is an engineering choice. Exact multi-store tie order, queue age and
  throughputs are unverified. A worker or ware cannot use a broken route.
  A completed donkey batch waits for a route when isolated. This avoids
  creating a wandering or missing worker on the Gold fallback path.

### Outdoor work · high confidence in objects, partial behavioral match

- `game/buildings.cpp:130–145,1780–1800,1849–1879,1938–1959,1987–2058`
  leads to `StartForester`, `StartQuarry` and `StartHunter`. Native search
  considers up to eight plantable sites within six rings, two rocks within
  eight and one game target within 21. A claim prevents double use.
  `game/mapaimer.cpp:312–348,391–446`, `game/aimer.cpp:307–326,403–416`
  and `include/romanim.hpp` connect off-road movement to work sequences.
  Script indices come from the installed work data and the animation
  directory at `0x1cb380`.
- `game/owner.cpp:116–129,177–233,363–427` covers tree stages and
  stone depletion. Plantable species are filtered through the installed
  tree records at `0x1cc26c`. Each eligible tree type gets a gameplay draw.
  The highest score wins. The native event for row y begins at tick
  2 + 2y and recurs every 512 ticks. An obsolete visit cannot grow an
  unrelated object. The stone count occupies three low bits.
- `game/gamefile.cpp:151–182` reads species and two little-endian coordinates
  per animal after the WLD planes. The editor numbering differs from
  `include/animal.hpp`. The loader retains valid duplicates in order, rejects
  malformed framing and bounds the retained records at 65,536. It skips
  unknown or off-sheet entries. The latter occur in installed maps.
- `game/animals.cpp:121–194,276–384` distinguishes movement, claims and
  `Repopulate`. Once hunting is active, each eight-tick visit advances one
  16 × 16 square on the 256 × 256 scan grid. More than 64 mature trees
  and fewer than four **huntable** animals permit an addition at the first
  mature tree. Read the species selection at `0x1cc6ec` and the hunting
  field of each 56-byte animal record at `0x1cc6fc`. This includes the
  distinction between ducks and game even when they share a node.

### Occupation and training · high confidence in defaults, partial land model

- `game/playerst.cpp:30` and `GARRISONS::Adjust` in
  `game/garrison.cpp:331–359` give 10% interior occupancy, rounded down
  with a minimum of one. `game/houseaimer.cpp:124–154` links entry with
  occupation and sight. `game/owner.cpp:634–747,1470 onward` describes
  territory spread. Native expansion is clipped to the physical sheet,
  limited to unopposed ground and updates local borders and build queries.
- `game/garrison.cpp:379–438,498–526` distinguishes training, coin requests
  and rank changes. Training advances on the 48-frame building phase at
  offset +2. Promotion checks run on the 32-frame phase at +4 and require
  training above 20. A coin advances the existing resident by one rank.
  `game/buildings.cpp:1622–1713` requires a hostile military target
  for catapult use. No such target exists in this settlement.

### Presentation · checked against files and native regression frames

- `game/bldwin.cpp:330–352,435–451,974–1024` covers local inventories,
  military windows and slots. The 167 × 416 store and 226 × 194 garrison
  windows use installed artwork, fonts and live counts. Unsupported controls
  remain inactive. The book toggles the selected store's wares and workers.
- `game/mapdraw.cpp:647–706,733–770,886–910,1140–1150` provides anchors
  and frame references for military flags, the stable, donkey, resting
  catapult and harbor beacon. `src/assets/walkers.rs` reads building metadata
  at `0x1c8718`, Roman stable positions and frames at `0x1c9958` and
  `0x1c9970`, and flag offsets at `0x1c9998`. `src/render/settlement.rs`
  and the interface read immutable state. Fixed native frames catch drift.
  The supplied DOS screenshots cover earlier windows. Matching DOS frames
  for the additions are still needed to verify offsets, clipping and phase.

## Open limits

Animals stay in place between spawns. Pursuit, flight, misses, dark-rabbit
variation and wildlife activity before the first hunter order are deferred.
The hunter reserves a node early. Native trip timing and yield can differ.
The off-road search and planting tie order also need paired DOS traces.

Donkeys reach storage. Pack service on upgraded roads is absent. The
shipyard produces boats only. Harbor expeditions, ship traffic, harbor
territory, competing owners, hostile targeting, combat, reserves, variable
occupation, fog, campaign locks and AI are outside this building pass.
No new save format or additional milestone is included. See
[decisions D35–D37](DEVIATIONS.md) and [verification](M008_VERIFICATION.md).
