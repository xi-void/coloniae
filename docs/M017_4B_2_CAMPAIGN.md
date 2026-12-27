# M017.4b.2 · Campaign objects and wildlife

27 December 2026 · [Working checklist](M017.4b.2-Campaign-Inventory.md) ·
[Xaser's WLD notes](Xaser-WLD-reference.md) · [Decoration experiments](Decorative-landscape-objects.md)

**Roman IV, Auf hoher See.** The installed script already ordered six polar
bears. The native campaign constructor dropped every kind-zero order before
the world population was built. The six are back in both profiles. Gold
supplies the pictures in both. No replacement artwork or new profile role
was added. The WLD loader now restores wrapped starts and rabbit coats. The object audit also
found three readable German maps on which play drew mission art that Gold
does not select.

## What to inspect

Start the release from the project root with the installed data path set.

```sh
export S2_DATA="$HOME/Games/siedler2"
./target/release/settlers2-rs --campaign 4
./target/release/settlers2-rs --visual-profile cozy --campaign 4
```

The six RTX starts in file order are **(8,17), (16,11), (24,7), (40,7),
(45,14), (43,13)**. Coordinates are zero-based. The animals move behind
the fog. The review camera uses revealed terrain to inspect the northern
snowfield independently of normal exploration. The opening diary, HQ and
mission objective have their normal behavior. An older Roman IV save with
the omitted orders gains those bears at the six starts on load. The
[compatibility rule](NATIVE_SAVES.md#traffic-and-wildlife-v6) preserves
the existing clock, generator and actor IDs. Future turns can diverge.

## Verified original behavior

Paths below refer to the reconstructed Gold sources and installed data.
The review covers full-memory German Gold and compares English GOG 1.51.
The low-memory substitutions are a different presentation path.

### Two animal number spaces

* `game/gamefile.cpp:71,147–181` clears the map's figure plane before
  reading the animal trailer. Xaser's blocks 5 and 6 supply the low and
  high object bytes. Block 7 alone cannot reconstruct the population.
  Each trailer record contains one species byte and two little-endian
  coordinates. FF ends the list. Codes 1 through 6 mean rabbit, fox,
  stag, roe deer, duck and sheep. They map to figure kinds 1 or 2, 3,
  4, 5, 6 and 8. Duplicate records can occupy one node.
* `game/animals.cpp:263–266` and `game/figures.cpp:362–377` pass the
  coordinates to the figure layer. The decisive evidence is in
  `asm/s2asm_obj04.asm:369–442`. Both GetFigure and PutFigure reduce
  **signed 16-bit** x and y independently modulo map width and height.
  Native actors keep the resulting canonical node. For example, (7,80)
  becomes (7,16) on GREEN and (115,220) becomes (115,44) on SASIA.
  This wraps 42 records on World V (19 rabbits, nine foxes and 14
  stags) and 30 on World VIII (22 rabbits and eight foxes). The two
  fresh populations increase from 92 to 134 and from 107 to 137.
  Unknown species remain excluded. All accepted records count toward
  the existing reader bound.
* For **each valid WLD rabbit** Gold calls `Chance(1)` once. The even
  result selects the dark coat (`game/random.cpp:76`). Native play now
  makes that draw in file order from the simulation generator, before
  the first tick. It leaves the raw map intact for deltas. Explicit RTX
  kinds 1 and 2 already specify the coat. A load restores the saved
  generator and species, including the old all-light WLD population.
* `game/missions.cpp:272–282` uses direct figure IDs. The order fields
  are kind, count, x and y. `DATA/MISSIONS/MIS_0003.RTX:207–227` supplies
  21 starts, previously 15. The other animals are four light and two dark
  rabbits, one fox, one stag, one roe deer, four ducks and two sheep.
  All 127 Roman starts are accounted for. Zero is the only silently
  filtered installed kind. The RTX reader also accepts figure 7, a pack
  donkey with no installed wildlife order. Road donkeys keep their own
  dispatch logic. No kind 9 is accepted as a full-memory RTX species.
* `game/animals.cpp:44–104` selects a reduced roster when low on memory.
  This can suppress bears and foxes and substitute a four-frame deer.
  The installed full lists resolve all nine regular species in all
  three landscapes, including sheep despite a contrary source comment.
  The native adapter checks the swimming, snow, walking and standing
  records. It does not impose DOS memory limits.

### Polar bears from start to rest

The installed animal records start at file offset `0x1cc6fc`, stride 56.
The first three words identify hunting, swimming and snow behavior. The
next bytes give tree preference and the speed divisor. The remaining
fields select pictures, lengths and direction-specific shadow offsets.

| Decision | Evidence and native result |
| --- | --- |
| Spawn | `NewAnimal` places one animal per order repetition, initially facing east with zero phase. The human settlement owns the world population once, including on maps with rivals. |
| Habitat | `RunAnimal` in `game/animals.cpp:121–258` checks the six incident triangles at the **destination**. One snow triangle suffices. Pure non-snow destinations fail. The snow branch precedes flags, walkers' obstacles, road, occupancy, meadow and shared-edge tests. |
| Choice | The two adjacent turns get seven chances each, other eligible directions one each. Bears have no tree bonus. An animal with no eligible move is deleted when it tries to walk. |
| Speed | Slope speed divided by two. The actor belongs to its destination while the byte countdown projects it back toward its source. In the flat speed-16 fixture the initial remaining distance is 248, then 31 walking updates complete the step. |
| Rest | At a movement decision the low three RNG bits give a one-in-eight rest chance. The duration is 10–100 ticks. Rest displays the first frame for the retained facing. Walking phase advances with movement updates. |
| Hunting | The huntable flag is clear. No hunter claim, no forest replacement, no charge against the huntable population limit. The carcass drawing exists but normal hunting cannot reach it. See `game/animals.cpp:280–383`. |
| Projection | `game/figures.cpp:101,454,483–503` and `game/mapdraw.cpp:841–910` establish travel, elevation adjustment and shadow-first drawing. The renderer uses the existing signed walker interpolation for both animal layers. Render substeps do not advance the sprite clock or gameplay. |

The supplied [RTX reference](https://v5.settlers2.net/reference/campaign/rtx-files/)
identifies the editor range in `MAP00.LST`. `game/gamectl.cpp:529–540`
selects `MAP_n_Z.LST` for full-memory play. All 50 decoded bear entries
matched the corresponding editor list in each landscape, including
signed anchors. The six consecutive eight-frame strips run east,
south-east, south-west, west, north-west and north-east, starting at
1600, 1608, 1616, 1624, 1632 and 1640. Slot 1648 is the unused carcass.
Slot 1649 is the shared 13 × 3 mask at (6,2). There is no separate idle
strip. [D63](DEVIATIONS.md) still governs stable actor order and the
native 8 Hz simulation. No claim of identical DOS tick scheduling is made.

### Which objects the game draws

The executable has 55 nine-byte decoration positions from `0x1cc4cc`,
51 initialized. `game/owner.cpp:51–104,135` and `game/sites.cpp:259`
distinguish blocking and removal. `game/objpics.cpp:63–71,124–131`
distinguishes the shared bank (file FF, picture and shadow relative to
500) from the **currently loaded mission list**. The archive number in
a descriptor is useful for inventory. During gameplay Gold tests only
whether it is a mission record. It then uses the corresponding physical
slots in the active list. A missing list supplies neither layer.

* Roman scripts choose MIS **0, 2, 0, 3, 1, 1, 0, 0, 1, 0** in chapter
  order. The three HQ override arguments are picture, shadow and door.
  The separate map-bobs directive has no loader effect here. See
  `game/missions.cpp:565–589`, `game/gamectl.cpp:627–641` and
  `game/mapdraw.cpp:610–621`. The 20 other RTX files in the installation
  do not select the nine World Campaign maps. Those come from the World
  records at `0x1ca1f4`. In `game/setupmenu.cpp:495–499` the free
  selectors load the settings section. In `game/main.cpp:305–306`
  only campaign mode executes MAPCOMMANDS. MIS_1015, 1016, 1017 and
  1019 contain 226 animal starts in total. Keep these out of live
  counts. Loading them in free play would introduce spurious animals.
* `game/setupmenu.cpp:652,693–700` selects **no mission list** for
  World, and MIS1 only on Wasteland for free play. Native play used to
  look up each nominal archive independently. It now honors the active
  list. Unbound graphics inspection still resolves nominal artwork.
  No collision rule, saved object word, placement or event changed.
* On JAPAN this prevents 13 C81F, eight C820 and 15 C821 pictures from
  appearing. On AKARTE04 the counts are three, one and three. AKARTE09
  has 15 C815 placements. The 58 words in these maps still block as
  before. English OMAP08 contributes two further C815 words separately.
* The [supplied landscape table](Decorative-landscape-objects.md) shows
  why forcing an archive can return the same slot-zero illustration for
  several IDs. Its names identify thumbnails. For example, MIS1's sparse
  dead tree is thumbnail 07 but physical slots 20/21. C833–C836 are
  uninitialized positions, while C837 and C838 exceed the table.
  Experimental aliases and crash cases do not establish additional
  campaign identities. Native bounds remain in force.

## Artist inventory

The private inventory carries per-frame source, size, signed hotspots,
separate mask geometry, standing slot, facing, terrain, editor exposure,
gameplay flags, profile role, counts, examples and open identifications.
The following is the semantic index. Names inferred from appearance are
descriptions for review. No executable data table or picture is bundled.

| Identity | Source and occurrence | Coverage and disposition |
| --- | --- | --- |
| C815 and HQ | MIS0 0/1 wreck at (32,51), 6/7 fenced HQ at (33,38) in I. The door argument is zero. VII and VIII each have three further wrecks. | Gold in both. HQ remains a building. The two adjacent shore rocks in I are C80B. |
| C816 → C817 | Shared 560/660 → 561/661 in all ten Roman maps. | Two static states, both blocking and persistent. Event 98 changes the word. The existing IX repair interprets the transposed arguments as (127,48) → 23. |
| C818–C81E | MIS1 0–13 in picture/mask pairs. Seven stalagmite silhouettes, notably V and IX. | Wasteland brush objects. No stone yield. Gold fallback. |
| C81F, C820, C821 | MIS1 20/21, 22/23, 30/31. Two dead trees and a rib cage. | Distinct from ordinary dead trees and Gerippe. Active in V, IX and matching free maps. |
| C82B | Shared 559/659. II (45,73), III (72,84), AKARTE02 (96,65), AKARTE09 (47,77). | All four are on Greenland. One static snowman, blocking and non-removable. No dedicated editor brush. Gold fallback. |
| C82C–C830 | MIS2 0–9 in pairs. II tent (20,63), guardhouse (18,56), watchtower (31,61), fortress (33,73), hide and crossed sticks (19,43). | All five are blocking landmarks. No new building or production semantics. |
| C831 | MIS3 0/1. IV Viking and boat (10,37). | One placed landmark. The archive duplicate stays unbound. |
| C832 | MIS4 0/1. No placement or active chapter. | Unused. The reconstruction calls the pale pile skulls by appearance. Its exact subject remains uncertain. |
| C807, C808 | Shared 507/607, 508/608. IV has 42 and 36, including (36,47) and (36,48). | Ordinary editor-placeable Gerippe. Retain all placements and [M017.4b.1](M017_4B_1_SCENERY.md) coverage. |
| C80B | Shared 511/611. Body 67 × 34 at (31,21). 579 readable German Greenland placements, 36 in IV. I includes (31,50) and (33,52). | Solid mossy shore rock. Blocking and flagged removable. No quarry resource or cave. Existing Greenland role `stone.coastal`. |
| C809, C823, C824, C828–C82A | Wildflowers, mossy and flowering stones, alpine grass, blue flowers and dry grass. | Shared objects beyond the shortened WLD reference list. C823's mask 651 is empty. Preserve the existing Greenland roles. |
| D42F and D430 after masking age | Temporary casualties, 547 and 548, no mask. | Separate from C8 skeletons and the MIS4 pile. See `game/owner.cpp:380–381,1671`. |

`terrain.cpp:131–194,1375` distinguishes the editor brushes from
scatter. Lack of a direct brush does not establish that an object is
unused. On the 48 readable German maps the nominal MIS0–4 counts are
22, 2059, 5, 1 and 0. After archive selection they are 7, 2016, 5, 1
and 0, excluding the HQ. All 18 initialized mission decorations are
blocking and non-removable. Seventeen are placed. The HQ makes **18
used pictures** across the first five archives. The Greenland pack has
independent roles for 30 of the 33 shared C8 identities. Only the two
gateway states and snowman still use Gold there. The additional
Greenland roles `dead_tree` and `twisted_tree` cover C81F and C820
in the catalogue. Their only Greenland placements are on AKARTE04,
which selects no mission art. Wasteland still uses the installed
trees. See the [coverage report](M017_1_ASSET_INDEPENDENCE.md).

### MIS5 · separate editor reference

No shipped selector, HQ override or initialized descriptor binds MIS5.
This explains the native MIS0–4 range. Keep the two separate whale
orientations at 0/1 and 2/3, the mossy cave at 4/5 and the Viking at
6/7 outside the campaign inventory. The Viking and its shadow match
MIS3 0/1 including registration and image bytes. No ID was assigned.
[RttR comparisons](RTTR_COMPARISON.md) are secondary evidence only.

### Scope and remaining uncertainty

The scan covers ten Roman and nine World maps and 29 readable German
standalone maps. The 30th standalone map, German AKARTE08, still fails
its shifted header guard. Its tail from byte 20800 matches English
OMAP08. The comparison row uses the valid English file and is excluded
from readable German counts. The German GOG copy agrees with the German
installation. Logical placements, valid animal records and mission
commands were also compared with English GOG.

WLD kind 1 occurrences count source records before coat
selection. Counts on carcass rows refer to their parent species. The
unassigned pictures at 2051–2056 have no verified wildlife action.
Stable donkeys are separate from roaming figures. Gold also draws pigs
and piglets in the pig farm building pass (`game/mapdraw.cpp:705–728`).
No corresponding native farm overlay was found. These are building
animations outside the campaign roster. Their frames and masks are
listed separately for review. M017.4c has not started.

**Observed original behavior.** In a disposable German DOSBox copy,
Roman IV showed a bear moving in the snow. Inspection used revealed
visibility. The saved DOS views are qualitative references. They are
not synchronized frames from the native test. Exact DOS turn times,
hunter pursuit and the previously recorded rival limitations remain
open. See [W01](KNOWN_ISSUES.md#w01--animals-spawn-but-stay-in-place).

## Reproduction and evidence

The private review directory under
`~/.local/share/settlers2-rs/review/M017.4b.2-*/` contains an offline
`index.html`. Use the profile controls and divider to inspect matched
captures, or search for an ID, physical slot or name. Select **All
landscapes** to include the unbound editor entries. The reference links
in the two preserved documents point to their original destinations.
The review gallery itself uses only local resources.

| Private file | Scope |
| --- | --- |
| `inventory.csv` | 1,190 frame or state rows including 954 walking frames, 66 carcass and mask combinations, 128 object and HQ entries and 42 related animal slots. Rows repeat shared source counts. |
| `occurrences.csv`, `maps.csv` | 1,147 map, source and identity entries and 49 map summaries. Use these for counts, coordinate samples, inactive bindings and the separate English comparison. |
| `scripts.csv`, `wrapped.csv` | Selectors and explicit species in all 30 RTX files, plus a separate list of the 72 original and wrapped WLD positions. |
| `mis5-editor-reference.csv` | Four unassigned picture/mask pairs. No campaign IDs. |
| `related.csv` | 186 supplementary rows for aging bones and the farm overlay, separate from campaign totals. |
| `sheets/` | 20 labelled plates each at native and double size. Composites honor the signed anchors. Neutral mask ink makes the shadow shapes visible. In-game frames use the real shade table. |
| `before/`, `after/`, `comparisons.csv` | 18 camera positions × two profiles. Each pair uses the same fixed map, camera, scale, phase zero, tick zero, seed 1234 and 1280 × 720 output. The private test reveals the terrain for drawing. |
| `after/Roman-IV.mp4`, `bear-trace.csv` | Silent 18-second native recording at 24 fps. One tick and two interpolated samples per 125 ms. Three eastern animals in view. The trace samples all six assigned nodes every 24 ticks. |
| `bear-steps.csv` | Every bear on every tick from 0 through 2048. Stable ID, start, step endpoints, snow triangle count, facing, speed, remaining distance, rest, picture and shadow. |
| `baselines.csv` | All 19 initial checksums and four later Roman IV samples. |
| `continuations.csv` | 27 paired checkpoints from three older Roman IV saves. Includes full-file checksums, bear counts, side 1 losses and the object under the pennant. |
| `gold.csv`, `cozy.csv` | Renderer coverage by profile. These measure available bindings, including nominal mission slots. Use the map report to determine actual placements. |

The old renderer and simulator came from the working tree at `cd69082`
before the code edits. The after harness uses the updated sources with
a private test entry point. The final wrap check repeated all 23
simulation samples and verified that only the Greenland and Southern
Asia starts changed relative to the first restoration pass. All five
Roman IV sample saves were identical to the first pass. The wreck, HQ, tent, fortress, snowman,
Viking, graveyard and crags were pixel-identical in both profiles.
In IV, the two eastern comparisons changed 573 Gold and 666 Cozy pixels.
The western comparisons changed 450 and 502. The two Japan views and
two free-map views also changed in each profile. The remaining World
cameras cover North America, South America, Greenland and Southern Asia. The WebKit review
checked the profile switch, divider, sheet scale, search and map list.

The video markers follow bear 17, just below the centre at (43,13).
It takes a south-west step to (43,14) and starts a 29-tick rest at
tick 25 (3.125 s). At tick 54 (6.75 s) it heads south-east to (43,15),
where four of six triangles are snow. At tick 118 (14.75 s) it turns
east toward (44,15). The assignment changes when the step starts.
The picture travels between those nodes as the countdown decreases.
The release trace matches all 36 position samples from the recording.
Across the full 2048 ticks it records 254 step starts, 89 onto mixed
terrain, and 30 rests. Each of the six bears took all six directions.
All 48 walking pictures occurred.

### Simulation baselines

Use normal stock, seed 1234 and Continue on the next tick for each
pending diary. Capture the canonical settlement save after the given
number of ticks. CRC32 covers the payload after the 18-byte header.
All counts below are local regression evidence.

| Roman IV tick | Before | Restored |
| ---: | --- | --- |
| 0 | `61d27510` | `386551be` |
| 1 | `a54f0784` | `79b8e320` |
| 16 | `e9511b94` | `f22ab416` |
| 128 | `3895141c` | `8270de4f` |
| 4096 | `d74436df` | `ebb6cf4f` |

The first difference is the missing population and landscape signature.
Once play starts the extra actors participate in the ordinary RNG sequence.
At tick 4096 there are still six bears. The light/dark rabbit split moves
from 6/5 to 7/4, foxes from two to four and stags from five to three.
The combined non-bear count is still 27. This is a downstream change in
replenishment, independent of the WLD coat correction. IV has no WLD
animals. No historical fixture has been replaced.

The other nine Roman initial checksums match. World I, II, VI and VII
also match. The WLD change affects World III, IV, V, VIII and IX. With
this seed, 32, 5, 34, 31 and 9 of their respective rabbits start dark.
The same input rule affects free starts on KARTE02, 05, 06, 08, 09,
10 and 12. Old saves retain their saved coats and RNG state.

### Save, progression and installation checks

* A mixed-terrain test moves a bear to a normally impassable node with
  one snow triangle and a bare shared edge, then resumes mid-step.
  A second test excludes a completely snowless fallback. A duplicated,
  out-of-order rabbit fixture checks selection and reloading.
* The installed IV test checks all starts and the 21-animal world once.
  A save taken during movement continues to tick 2048 with repeated
  restores, all six directions, resting behavior, six surviving bears
  and identical final save bytes.
* Fifteen private pre-fix saves resumed with six bears. Five baseline
  captures cover ticks 0, 1, 16, 128 and 4096. Ten existing saves
  cover v8 (1694 and 6733), v11 (21629), v12 (36363), v14 (66870,
  69972, 81210 and 83561) and v15 (112386 and 117754). Each matched
  a second snapshot and continued identically for 128 steps. Input
  files were read only and compared again after the run.
* WLD snapshots with the earlier landscape fingerprint rebind against
  the original in-bounds records, including rival deltas. Existing
  huntable populations and RNG state survive unchanged. Only a fresh
  start places the additional 72 animals. This avoids creating prey
  midway through a settlement or rerolling old coats.
* The private comparison also loaded pre-fix saves from World III, IV,
  V and VIII. After a second save and reload, each pair agreed through
  128 ticks. North and South America round-tripped byte for byte.
  Greenland and Southern Asia used the full map fingerprint on resave
  while retaining 92 and 107 actors. Fresh tick-zero CRCs changed from
  `74c250be` to `2425e55b` and `05510dfa` to `651ffab0` respectively.
* All 19 campaigns round-trip at tick 481 and match through 540.
  The ten installed Roman gate graphs activate the original objects
  exactly once. Nine World survival and successor checks passed.
  These isolate the event conditions. They do not play through
  nineteen complete campaigns. The private tick-6733 harbor entrance
  check also passed.

### Longer Roman IV continuations

The six extra actors enter the same gameplay RNG sequence as other
wildlife. This affects both the selection of military targets and
the order in which the economy requests and moves goods. No combat,
recruitment, routing or supply rules changed. A private driver ran the
same saves against the previous and current local release libraries.
The old library reproduced all three recorded service checksums and
all seven published landing checksums. At each of 27 checkpoints per
build, a repeatedly reloaded run agreed with its uninterrupted control.
The historical reports retain the measurements for the builds they
covered.

* **Service at 36363.** The periodic checkpoints cover the complete
  encoded file, including its header. At 36477, 36621 and 37163 the
  old CRC32 values were `be0f9953`, `15b27641` and `2ff99578`.
  The new values are `d727599a`, `cee76fa4` and `1520d990`.
  All three resumed checkpoints match uninterrupted play.
* **[Waterways at 83561](M014_VERIFICATION.md).** Both boatmen still
  leave with the same equipment at 83567. The second road opens at
  84030 instead of 84026. Ware 6887, formerly fish, now carries flour.
  The first fish taken by boat to a gold mine is 6897. It crosses
  starting at 85492 and reaches the same mine at flag 155 at 86034.
  Stock goes from zero to one and inbound from one to zero.
  The check follows the physical ware through the door, checks the
  stock and inbound changes and requires traffic in both directions.
* **[Siege at 112386](M015_VERIFICATION.md).** Both runs spend all
  31 stone deliveries on 31 shots and remove one guardhouse in 5000
  ticks. Hits change from 21 to 16. The restored run loses 15 privates
  and one private first class. Worker 282 is retired at 112962, formerly
  113538. Of the 15 misses, 14 fall on four distinct debris sites.
  One miss hits the entrance flag at (89,35) at 115698. It leaves
  the flag intact and no stones. The test checks the live flag and
  object layers separately.
* **[Landing redraw](M017_4B_1_SCENERY.md).** The first stone now hits
  the post at (90,43). The same pennant at (89,33) can still exercise
  occlusion on a later miss. The projectile test follows it from
  113646 through impact at 113682 and dust clearance at 113686.
  At 113728 the map layer contains the full C803 picture. The live
  view exposes 56 of its 60 pixels. Fresh redraws match after restore.

| Complete save at tick | Earlier CRC32 | Restored CRC32 |
| --- | --- | --- |
| 88561 · waterway endpoint | `f22f0e2f` | `a420a3c9` |
| 112674 · former first miss | `933e7051` | `89ec04de` |
| 113682 · new pennant impact | `c1369796` | `43eca752` |
| 117386 · siege endpoint | `2fc630b4` | `46fee870` |

### Local verification

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
export S2_DATA="$HOME/Games/siedler2"
cargo test --locked --lib -- --ignored all_roman_gate_graphs world_checks_require \
  all_campaigns_resume roman_iv_bears world_animal_trailers campaign_scenery_respects
cargo test --locked --test installation -- --ignored mission_lists_match_scripts \
  visual_scenery_coverage_tracks
cargo build --release --locked
cargo test --release --locked -- --include-ignored --nocapture
# Optional Roman IV traces with matching private save copies
cargo test --locked --lib -- --ignored --nocapture service_ticks \
  roman_iv_waterway_trace roman_iv_siege_trace catapult_live_substeps
S2_SESSION=4 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign
S2_SESSION_TICKS=540 cargo run --release --locked --example campaign
S2_DATA="$HOME/Games/settlers2" cargo test --release --locked --test installation \
  installed_maps_and_terrain_pages -- --ignored --nocapture
S2_DATA="$HOME/Games/settlers2" cargo test --release --locked --lib roman_iv_bears -- --ignored
```

Formatting and strict Clippy passed. The ordinary suite passed 468
tests with 172 ignored. The focused German tests above passed, as did
the German harbor check with a private copy and the English bear test.
Development and test builds disabled both debug info and incremental
compilation to limit local disk usage.

The German installation run reported 640 passes (553 library, 55 binary,
31 installation and one routing). This run included the private v8
harbor and four-port checks. Some optional tests return early without
their specific private inputs or real display setup. The SC-55
FluidSynth branch passed a separate focused run. German map rendering
covered 35 Greenland, seven Wasteland and six Winter maps. Only the
known shifted header on AKARTE08 failed the reader. English GOG
rendered 36, seven and six maps respectively.

The installation run preceded the extra private save comparisons.
With the matching fixtures supplied, three tests exposed differences
in the historical targets, debris and cargo, and three expected service
checksums also needed updating. The changes from that investigation
are confined to test code. The revised 5000-tick siege and waterway
assertions passed with 18 and nine restores respectively. The airborne
redraw, 10,000-tick production input trace, two ship minimap checks
and rendered continuations for all three developed settlements passed.
The final rerun passed formatting, strict Clippy, all 468 ordinary
tests, the bear continuation and all three service checkpoints.

| Private input | Original tick | Payload CRC32 |
| --- | ---: | --- |
| `S2_SEAFARING_SAVE` | 6733 | `b4776bde` |
| `S2_EXPEDITION_SAVE` | 21629 | `96d879d2` |
| `S2_SERVICE_SAVE` | 36363 | `4c74b2bc` |
| `S2_INPUT_SAVE` | 69972 | `ab58276d` |
| `S2_WATER_SAVE` | 83561 | `a9933438` |
| `S2_SIEGE_SAVE` | 112386 | `8c2b15dd` |

The 100,000-tick cross-profile controls, exchanging saves at 50,000,
retained the M017.4b.1 checksums for MISS200 (`65d8f0a4`), AKARTE07
(`ebfa3606`) and KARTE01 (`16522e56`). The campaign example ran
all 19 missions to tick 540 and IV to tick 100,000 with no rejected
sites. IV was still playing. It checked save restoration at tick 13,
every 5000 ticks and at the end. On this shared host the long run took
8.57 s, with median and 95th-percentile step times of 33,804 and
162,725 ns. These are local observations.

The native release at `target/release/settlers2-rs` is 8,719,560 bytes.
SHA-256 `86ff38676189526115c073f137bc1faa5fa77795db2b79bfa22755506250c54f`.
The release smoke ran in an isolated 640 × 480 Xvfb window with
`--silent` and disposable settings. The virtual display had no IBus
server. Setting `XMODIFIERS=@im=none` for this check allowed window
creation. The launcher, Roman IV Gold, Roman IV Cozy and a copy of the
tick-6733 save all opened and exited with status zero. Responding to
the opening diary reached live play in each profile. The older save
reached tick 6760. A fresh release build after the fixture updates had
the same hash. It also loaded the v15 siege save at 112386, advanced
to 112407 and exited normally. All ten Roman IV originals matched the
private copies byte for byte after the checks. No installed file or
user slot was rewritten.
