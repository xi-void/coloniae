# M016.1 · Return to the Roots AI

27 December 2026 · [Comparison](M016_1_AI_COMPARISON.md) · [Native design](M016_AI_ARCHITECTURE.md) · [Earlier engine investigation](RTTR_COMPARISON.md)

**Secondary-reference behavior, verified in local source.** RTTR has one
active controller, AIJH. Its strongest transferable idea is to turn a
shortfall into a series of ordinary commands and check what the world
actually built. Its economic model can request a complete industrial
chain, yet a mine site can count as supply before it produces anything.
Its mineral search also has access to hidden deposits. Those two facts
matter when interpreting apparent competence.

## Scope and evidence

| Read-only checkout | Revision | Notices inspected |
| --- | --- | --- |
| [s25client](https://github.com/Return-To-The-Roots/s25client/tree/ae98f3f488e688a8d0826e9306087fd374a3c23e) | `ae98f3f488e688a8d0826e9306087fd374a3c23e` | Settlers Freaks. The AI and battle harness carry GPL-2.0-or-later headers. `LICENSE` contains GPL v2. Individual dependencies have separate notices in `LICENSES/`. |
| [libsiedler2](https://github.com/Return-To-The-Roots/libsiedler2/tree/62d848dfcfc9d6be715953377b838ac24f995106) | `62d848dfcfc9d6be715953377b838ac24f995106` | `src/LoadMAP.cpp` and `src/ArchivItem_Map.cpp` carry GPL-2.0-or-later headers. `COPYING` contains GPL v3. |

The trees were clean at inspection. No code, data or runtime dependency
was imported. The second library reads map records. In the client,
`GameSetup.cpp:52–103` and `world/MapLoader.cpp:45–116` build the world,
set up resources and optionally load Lua. The controller belongs to the
client. Paths below start at `libs/s25main/` unless marked otherwise.
Paths under `data/`, `extras/`, `libs/` or `tests/` start at the client
root. Short AI filenames refer to [ai/aijh/](https://github.com/Return-To-The-Roots/s25client/tree/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/ai/aijh).
Engine building files such as `nobMilitary.cpp` are under `buildings/`.

This is a static trace through factory selection, every production AI
class, notifications, jobs, command execution, engine services and test
fixtures. I did not run RTTR matches or time the C++ implementation.
Costs below count operations or bound work from the source. Predicted
failure modes and proposed experiments are identified separately.
German Gold and agreed native changes determine the rules in settlers2-rs.

## Controllers, difficulty and scheduling

`gameTypes/AIInfo.{h,cpp}` stores type and level. The factory in
`factories/AIFactory.cpp:10–17` selects `ai/DummyAI.h` (empty frame and
chat callbacks at every level) or `AIJH::AIPlayerJH` (Default). The
`MockAI` in `tests/s25Main/integration/testAI.cpp:92` is a fixture.
`GameLobbyController.cpp:43–72` cycles through the three active levels
and Dummy. `lua/LuaServerPlayer.cpp:67–76` maps 0 to Dummy and 1–3 to
Easy through Hard. `QuickStartGame.cpp:35–51` accepts `aijh` and `dummy`
and always supplies Hard. A command-line AI battle therefore cannot
measure the three active levels just by varying the name.

| AIJH level | Build planning period | Land attack period | Optional sea attack period | Training optimization | Extra land-target test |
| --- | ---: | ---: | ---: | --- | --- |
| Easy | 1,000 | 2,500 | 2,500 | Off | None |
| Medium | 400 | 750 | 750 | Every 73 | None |
| Hard | 200 | 100 | 100 | Every 73 | Attackers must exceed the garrison’s rank-based strength and the garrison must be nonempty |

All periods use **RTTR game frames** (GF). Sources are
`AIPlayerJH.cpp:165–215,220–310,1580–1591`. The last column applies only
to ordinary military posts. Hard considers land attacks 25 times as
often as Easy and schedules five times as many periodic building passes.
Actual construction speed still depends on workers and materials.
Events, inventory formulas, tools, placement and the underlying
recruitment rules are shared. I found no extra stock or soldier grant
keyed to level in the controller, factory, HQ initialization or the
traced production handlers. `buildings/nobHQ.cpp:320–323` uses global
starting wares. Campaign grants and scenario orders are separate.

1. `network/GameClient.cpp:286–365,1407–1412` seeds the simulation and AI,
   creates AI players on the host after loading, then calls `runGF`
   before advancing the game. `ai/random.{h,cpp}` has a shared
   `minstd_rand` initialized with a random device and explicitly reseeded
   by the client. A change to one player's draw sequence can affect the
   next player. `GameSetup.cpp` restores a game snapshot while
   `gameLoaded` constructs fresh controllers. I found no serialization
   of pending JH jobs or its random stream in that path.
2. The constructor builds a `BuildingPlanner`, an `AIConstruction`, a
   node map and nine resource maps. The first call marks existing farm
   and charcoal production space, selects a training post and sets
   distributions. The first ten calls return before normal work. From
   then on, loss of all warehouses leads to surrender
   (`testDefeat`, lines 386–397).
3. `recordBQsToUpdate` enqueues affected positions within one step of
   building-quality changes and two of ownership changes. `runGF`
   deduplicates and refreshes these, recounts buildings, checks
   expansion, clears pending construction markers on a network frame
   and refreshes desired counts every 100 GF and on each planning pass.
   The common 100 GF work is synchronized.
4. For player index p, the build check tests GF plus 7p. Land attacks and
   training use GF plus 17p. Sea attacks add another 41 and require
   `SEA_ATTACK`. Tool and military settings plus sawmill cleanup use
   150 GF with offset 11p. Expeditions, the first forester and granite
   mines get 1,500 GF checks with offset 13p. A check runs when GF
   plus its offset is divisible by its period.
   Event work can start construction between these checks.

### From notification to an executed order

`AIPlayerJH.cpp:49–138,192–215,671–709`, `ai/AIEventManager.cpp`,
`Jobs.cpp:279–391` and `AIConstruction.cpp:46–114` show the order of work.

* Player-filtered building, road, expedition, ship and resource notices
  feed a FIFO. Up to ten event jobs run first. Completing a woodcutter
  triggers a sawmill request nearby (`figures/nofBuilder.cpp:153`,
  `AIPlayerJH.cpp:1168–1191`). First
  occupation and conquest both publish `Captured`
  (`buildings/nobMilitary.cpp:874,1176`) and can trigger local expansion,
  resource buildings, coin changes and network repair. I found dispatch
  cases for `TreeChopped` and `BorderChanged` but no producers of those
  events in this revision. A resource notification has the opposite
  gap, a producer with no specific action.
* The outer construction budget is warehouses plus military buildings,
  capped at 40. The inner loop visits at most five initial connect jobs
  and five initial build jobs, subject to that shared budget, with
  connections first. Unfinished work moves to the back. Connect jobs
  deduplicate by flag, civilian builds by type and center using linear
  scans. Military jobs can repeat. The limit covers visits, while one
  visit may perform many searches.
* `BuildJob::executeJob/tryToBuild` checks for orders within 12 of
  the search center since the last network frame, waits when there are
  **more than** 40 sites, rechecks need and tries a location.
  `AIConstruction::constructionOrdered` records a target and type count
  until `constructionsExecuted` resets them. This is short-lived
  collision avoidance. It does not reserve boards or workers.
* `ai/AIInterface.h:199–207` accepts a game command into a vector.
  `AIPlayer::fetchGameCommands` transfers it to the network layer.
  `network/GameClientGF_Game.cpp:13–52` executes previously received
  commands, records them for replay and sends fresh orders.
  `GameCommands.cpp:177–179` delegates to `GameWorld::SetBuildingSite`
  (`world/GameWorld.cpp:131–161`), which rechecks enabled type, building
  quality, military spacing and catapult permission.
* `Jobs.cpp:163–273` looks for the actual site. It waits if absent
  while quality is still sufficient, retries a changed site and fails on
  a mismatched type. An unconnectable site prompts demolition of house
  and flag, a new request, and a reachability penalty of 20 eligible
  checks. The penalty decreases on neighbor visits, so it has no fixed
  duration. Once connected or a road has been ordered, chain-specific
  follow-ups and a possible secondary road proceed. Road failure is also
  handled asynchronously. A job can finish long before staffing or
  first output.

**Inference.** The confirmation step is valuable for stale commands.
Waiting on an absent but still buildable site has no visible expiry in
this state. Repeated military jobs and connect-first scheduling can
delay other work. A Rust implementation should track command outcomes,
road reachability, staffing and actual production as distinct milestones.

## Economic decisions

`BuildingPlanner.cpp:26–104,106–391` maintains `buildingNums`,
`buildingsWanted` and `expansionRequired`. Its constructor immediately
updates the initial targets, so the initial list alone gives a
misleading opening. Most per-type counts include sites. The threshold
for leaving the opening uses registered military buildings and
warehouse count. `AIConstruction::wanted` also applies building
permission, special cases and outstanding orders. A demand is a target
count minus existing buildings and sites.

| Decision | Source-confirmed rule and consequence |
| --- | --- |
| Opening | With no registered military building and fewer than two warehouses, target one forester, two sawmills, two cutters and two quarries. Suppress farms, hunting, fishing, mines, charcoal and catapults. Maritime targets can already exist. |
| Order and location | `planNewBuildings` (lines 314–384) checks a fixed sequence of 24 types starting with harbor, shipyard, sawmill and forester. A random warehouse gets a radius-15 refresh, yet each wanted type is queued around **every** warehouse. The first 14 types, including sawmill, are also considered around every military post. Another random military post anchors expansion and possible demolition of a useless, demolishable post other than the training post. |
| Timber | After expansion, foresters scale roughly logarithmically with military count, plus charcoal burners and an increment if sites exceed twice boards plus logs. Foresters and cutters have labor/tool caps. Cutter demand is up to twice desired foresters plus one. Sawmill demand has a floor of three even when staffing or timber suggests fewer. Once two are present, further sawmills need at least 15 stored logs per existing sawmill site plus another 15. |
| Stone | Quarry targets account for miners competing for picks with stonemasons. A shortfall of at least two quarries and fewer than 100 stored stones can trigger granite mines. `checkGranitMine` stops them once storage reaches both 100 and 15 per warehouse. |
| Meals and agriculture | Fishing is bounded by rods plus fishers and military count plus one. Hunters are bounded by bows plus hunters and four. Farms target up to grain users plus three, limited by farmers and scythes. Mills use farms left after other grain users and stay at most one ahead of bakeries when adding capacity. Bakeries depend on mills and bakers/rolling pins with one extra allowance. Pig farms grow in steps with farms, at most one ahead of slaughterhouses. Butchers and cleavers constrain slaughterhouses. Well demand sums desired water users, but normal well jobs arise from other jobs. |
| Mine capacity | Below three miners plus picks, target one each of coal mine, iron mine, smelter and metalworks. Suppress gold, mint, armory and granite mining. Otherwise coal demand follows iron and gold mine counts, adjusted by farms and fisheries. Through seven farms, a second iron mine needs spare mining capacity and over four food producers. Gold normally requires over two miners. Larger systems scale iron with farms and smelters, gold with mints and smelters, and request a donkey breeder. Rank cap zero suppresses gold mining. |
| Industry | Smelters follow iron mines and iron founders plus crucibles. Mints follow gold mines. Metalworks demand is one with at least one smelter, despite a comment suggesting a second. A single smelter can support a request for both a metalworks and an armory. Above one, armory demand subtracts metalworks from smelters, floored at zero. Brewery demand requires both an armory and a farm. Inexhaustible ore settings change the scaling. |

`initDistribution` (lines 2016–2057) applies mostly equal weights to
competing mines, grain users, iron and coal consumers. It favors boards
for construction over toolmaking and shipyards. This is an initial
distribution decision. I found no ongoing throughput optimizer or
transport-priority adjustment in JH. `gameTypes/SettingsTypes.cpp`
identifies the distribution slots. `gameData/BuildingConsts.h:34–75`
describes actual inputs including alternative meals for mines.

### Tools, weapons and recovery

* `AIPlayerJH::adjustSettings` (2295–2370) runs tool planning if a
  metalworks or its site exists. For each tool, count buildings and
  sites by matching profession, subtract workers and use remaining
  tool stock across jobs. A shortfall gets weight 4 with no stock or
  2 with some. Axes, saws, picks and crucibles go first. Fewer than two
  combined saws/carpenters or axes/cutters forces weight 10. The
  corresponding pick/stonemason check gives 7. Other tools compete only
  when those basic priorities vanish. Hammers, shovels and tongs have a
  small reserve preference, with extra axes sought below 12 cutters.
  Only changed settings are sent.
* `figures/nofMetalworker.cpp:108–211` handles explicit orders before
  weighted selection. `buildings/nobBaseWarehouse.cpp:1186–1216`
  actually consumes a helper and the applicable tool when recruiting
  a worker. JH cannot solve a missing iron supply by setting priorities.
* `figures/nofArmorer.cpp:75–123` alternates swords with national
  shields. The half-cost equipment add-on changes consumption and doubles
  planner armory demand. Separate leather armor is an extension with
  its own building chain and `nobMilitary::searchArmor` and armor events.
  I found no automatic JH construction sequence for the leather chain.
* `checkForester` (1477–1491) pauses a lone forester below three posts
  and three sites. The 150 GF pass can remove staffed sawmills above
  three when productivity is below one and neither logs nor inbound
  orders exist. `handleNoMoreResourcesReachable` (1255–1314) can keep
  a cutter if a nearby forester lacks two comparably close alternatives.
  Otherwise it requests demolition, cleans roads, tries expansion, a
  replacement except for hunters, and a farm. A failed fishery position
  can be permanently excluded from its resource map.

There is a second recovery policy **shared by all players**.
`Game.cpp:73–86` calls `GamePlayer::testForEmergencyProgramm` after
the event manager advances. Emergency mode requires both a shortage
(at most ten stored boards or at most ten stones) and a missing
completed cutter or sawmill. `GamePlayer.cpp:891–939,2096–2158`
cancels conflicting wares still waiting in warehouses, restricts
warehouse-sourced orders of these materials to cutters and sawmills
and retries site supply when the emergency ends. Lost-ware recovery
follows a separate branch. Optional demolition refunds in
`buildings/noBaseBuilding.cpp:95–137` can further alter recovery.
For M016, reserve a feasible timber restart in the planner without
changing the engine's dispatch rules.

**Inference.** The emergency mining chain protects future toolmaking.
If every pick is gone and the economy has neither miners nor metal,
changing targets cannot restart the chain. A disconnected mine, an unstaffed site and an
operating mine contribute alike to several ratios. This can both
overcommit downstream production and hide a real shortage. Destruction
after a failed search can also discard a viable building during a
temporary disruption. Test matched cases with identical stock but
different access, queue age and delivered meals.

## Building sites, expansion and exploration

`AIMap.h::Node` stores quality, a resource tag, ownership, reachability,
failure penalty, border and farm use. `AIPlayerJH.cpp:508–669` initializes
the whole grid and floods from owned flags over potential land-road
nodes. Updates reset a neighborhood and repeat the flood. An isolated
flag can itself seed this test. Later road jobs must still prove that a
warehouse is reachable. The initialization resource tag can age,
and `getDensity` reads current resources again.

`AIResourceMap.cpp:39–205` initializes six depletable layers on eligible
terrain and updates resource scores around searches. It skips zeros on
depletable maps and skips updates for infinite supplies. Renewable maps
use moving neighborhood sums. `ai/AIInterface.cpp:130–262` scores the
newly entered and departed edges when the previous score is known. A
radius-r hex disk has 1 + 3r(r + 1) positions before wrapping. An
adjacent update reads 4r + 2 ratings. At radius eight that is 217 versus
34. **Open correctness question.** In the depletable update, some
incremental calls pass the current cell's stored value where the
calculation expects the previous center's fresh value. Verify against an
exhaustive oracle before using this pattern.

`PositionSearch.cpp` contains a separate 25-node-per-step search.
The global search branch in `Jobs.cpp:79–93` falls back to radius
search and the code that would enqueue a `SearchJob` is commented out.
The active controller therefore gets no 25-node bound from this class.

`findPositionForBuildingAround` and `simpleFindPosition`
(`AIPlayerJH.cpp:902–1012`) search within 11. Simple placement accepts
the first reachable, owned, unfarmed, suitable spot, protecting empty
usable harbor areas within two except for harbors. Scored placement
keeps the first strictly best eligible score. `gameTypes/BuildingQuality.h`
requires an exact mine site, otherwise a sufficiently large site.
A hut can consume a castle site. I found no general reservation of rare
large sites for later factories.

| Use | Effective tests |
| --- | --- |
| Wood | Trees, cutters and foresters affect a radius-eight score. Cutters need score 20. Foresters check separation from other foresters and more than 15% planting space within seven of the **anchor**, then use the wood score with minimum zero. The defined `validTreeinRange` path test has no caller in this placement path. |
| Food | Farms use a radius-three planting score of at least 85. Successful searches are repeated in the same branch. Farms and charcoal burners mark a radius-three boolean exclusion after the main-road stage. Clearing one overlapping mark can clear another. Fisheries avoid other fisheries within five and require a human path of at most ten to a neighbor of a fish deposit. Hunters require increasing animal counts and no nearby hunter within 14 of the anchor. |
| Stone and minerals | Quarry demand raises the score floor up to 40. `validStoneinRange` checks radius eight and a human path of at most 20. Mines score deposits of the requested type within two. RTTR's work-everywhere and S4-like depletion settings alter those scores. |
| Expansion | The border score counts walkable territory at the border or outside the player's interior within five. Military sites reject an existing road at the prospective flag and computer barriers. This rewards area gain without explicitly ranking mineral access, future haul cost or defensible passes. |
| Industry | Warehouse-centered planning plus local follow-ups form small clusters. The main-road job pairs forester with cutter, mill with bakery and pig farm with slaughterhouse. Bakery, slaughterhouse and brewery can trigger a well. It does not evaluate the resulting goods traffic across the cluster. |

**Information advantage.** `AIInterface::getSubsurfaceResource` reads
the real map node with no discovery check. Resource-map initialization
and placement use that data, including outside current sight.
`Jobs.cpp:236–240` calls a geologist at the mine's flag **after**
choosing the deposit and requesting the connection. A geologist
publishes `ResourceNote` in `figures/nofGeologist.cpp:448`, which
becomes `ResourceFound` in `AIPlayerJH.cpp:93–96`. The dispatch in
`Jobs.cpp:279–391` completes it without a matching action. This is
unsuitable for a fair prospecting planner.

### Escaping insufficient building space

`BuildingPlanner::calcIsExpansionRequired` probes on multiples of
500 GF strictly after 500, then rechecks an active need. A military
site or more than four military buildings suppresses this branch.
If a cutter, sawmill or quarry is missing, it tries placement around
posts and warehouses. Lack of a viable position can unlock expansion.
The ordinary warehouse expansion request waits for GF above 1,500 or
more than 11 boards. Occupation and other events can also request one.

`AIConstruction::chooseMilitaryBuilding` (452–552) starts small,
often chooses a guardhouse with stone supply, favors a tower near a
potential sea threat, and may build the largest allowed post to train
troops. A nearby foreign military object within 35 can favor larger
posts, a small fallback or a catapult. This foreign-owner test lacks the
attack planner's alliance and visibility filters. `Jobs.cpp:96–134`
can upsize a military choice in scarce space or retry smaller when
expansion is required. `bQsurroundcheck` (2132–2181) divides by 379
at radius six, where a full hex disk has 127 positions. Its threshold
is therefore unsuitable as a literal buildable percentage.

**Derived edge case.** `getNumMilitaryBlds` includes military sites.
Consequently the `wantMoreMilitaryBlds` guard comparing sites to that
count plus three cannot be reached at ordinary counts. A sawmill site
already satisfies the earlier positive sawmill test, making the later
board-rich sawmill-site check redundant. Do not copy these as expansion
limits.

## Roads, flags, warehouses and repair

1. `AIConstruction.cpp:196–352,705–722` chooses the geometrically
   nearest warehouse and evaluates owned flags within 14 (24 for a
   `ConnectJob`). It skips flags at ordinary military buildings. For
   each candidate it can run a new-road search, test an existing path
   to the chosen warehouse and reject a redundant connection to the
   source. It minimizes twice the new length plus existing distance
   plus ten times its recorded longest run of unflaggable points,
   rejecting recorded runs above two. The run is updated when a
   flaggable point ends it. `minorRoadImprovements` immediately returns
   `BuildRoad`, so the later code to preserve better sites by swapping
   directions is unreachable.
2. `ai/AIInterface.cpp:35–48,264–271` calls
   `FreePathFinder::findPathAlternatingConditions`
   (`pathfinding/FreePathFinder.cpp:62–255`). This is a FIFO search
   with separate even and odd visits, fixed starting direction, land
   checks and a maximum length of 100. Even interior steps require
   nonzero building quality and separation from previous even positions,
   the start and the goal. The checker backtracks along the partial
   path. **Derived consequence.** An odd route of length at least three
   has an even penultimate step adjacent to the goal. It fails the
   goal-distance check. A legal three-step direct link can be missed or
   lengthened. This is a reason to include odd lengths in native tests.
3. `GameWorld::BuildRoad` (189–277) checks the route and endpoints,
   informs the economy and publishes a road notice. On success
   `handleRoadConstructionComplete` (1122–1146) splits only segments
   of length four or more, starting at the warehouse end when the
   other flag serves one. `AIConstruction::setFlagsAlongRoad`
   (116–132) submits placements at **every** offset from 2 through
   length minus 2. `GameWorld::SetFlag` (72–89) rejects adjacent flags
   and invalid sites. On clear straight terrain the result tends
   toward two-step segments. Starting at the warehouse places any
   residual long stretch farther away. The `AUTOFLAGS` add-on branch
   applies separately to humans.
4. For nonmilitary builds, `buildAlternativeRoad` (570–667) considers
   connected flags within ten. It avoids crossing the planned main
   route and takes a feasible alternative if an old route is missing
   or exceeds five times the proposed length. The old route may
   include the pending main segment. This is a local detour test when
   building. It does not periodically measure traffic or optimize
   flow across headquarters.
5. On occupation, loss or harbor completion, `removeAllUnusedRoads`
   (`AIPlayerJH.cpp:1806–1946`) scans owned flags within 25, refreshes
   nodes and queues reconnection for attached buildings. The recursive
   cleanup prunes loose ends, preserves intersections and can test
   degree-two loops up to ten links when circle removal is enabled.
   The area pass disables that option at entry. Failed road notices
   also prompt cleanup. `checkForUnconnectedBuildingSites` runs only
   with empty construction queues and tests for an exit. A disconnected
   subnetwork with internal exits can pass. Military `ConnectJob` can
   similarly accept an existing connection without proving depot access.

### What the engine supplies

`AIInterface::findPathOnRoads` (288–295) uses non-ware paths. In
`pathfinding/RoadPathFinder.cpp:222–321` those exclude water roads,
can traverse ship connections and omit the cargo penalty. In ware mode
`nodeObjs/noFlag.cpp:225–261` charges for queued goods and carrier
availability. `figures/nofCarrier.cpp:33–35,722–751` measures work over
6,000 GF and at 80% utilization can trigger
`RoadSegment::upgradeDonkeyRoad/tryGetDonkey` (289–323).
The AI can request a breeder. The engine handles carrier utilization
and donkey orders. Neither these thresholds nor the cargo penalties
belong in native AI rules.

`handleNewMilitaryBuildingOccupied` avoids a new store request within
20 of an existing or planned warehouse. Placement checks 15 at the
anchor. `distributeGoodsByBlocking` (724–804) groups warehouses by
route reachability. Within each group, while any warehouse has at most
30 boards or 50 stones for the respective pass, better-stocked peers
stop accepting that good. If all exceed the threshold, all reopen.
When harbor count reaches half the warehouse count using integer
division it instead opens all stores. `setGatheringForUpgradeWarehouse`
(453–506) uses Collect settings. The warehouse's
`handleCollectEvent` (345–405) seeks real sources, tries wares before
people and orders transfers. Changing acceptance alone cannot move
existing stock.

**Inference.** The grouping idea avoids balancing disconnected stores
against a shared total. Rebuilding the grouping per good can cost
quadratic reachability checks for separated stores. Choosing one
warehouse by distance can hide a reachable alternative across a ridge.
For settlers2-rs, reuse the existing freight component lookup as a
filter, then validate actual cost, ownership, gates, reservations and
capacity. Measure delivery latency and sustained flow per staffed
segment alongside construction and labor costs.

## Soldiers, defense and attacks

### Recruiting, promotion and garrisons

`getUpgradeBuildingWarehouse` and `updateUpgradeBuilding`
(`AIPlayerJH.cpp:406–422,1986–2014`) look for a connected inland
watchtower or fortress, queue repairs if needed and seek a warehouse
by path, falling back to the first store. The chosen store collects
beer, swords, shields, privates if promotion exists and helpers below
50. Other stores lose Collect settings for those items. With several
stores, `distributeMaxRankSoldiersByBlocking` (806–901) directs
top ranks toward warehouses within 12 of an established frontier
post, balancing to five each. Without a front it favors stores other
than the training warehouse.

`adjustSettings/calcMilSettings` (2372–2445) seeks maximum recruitment,
stronger deployment when there is a frontier and weaker deployment
otherwise, defense setting 4 of 5, maximum attack allocation and full
frontline occupancy. It fills interior posts for a training center
with coin supply or plausible mint inputs, otherwise requests minimum
occupancy. Harbor exposure depends on the sea attack option. The
middle tier tests settings from 8 down to 4 against total soldiers and
fixed garrison commitments, leaving about a tenth in reserve before
increasing, with more tolerance for maintaining the current setting.
Only changes in slots 1, 4, 5 or 6 trigger submission of the whole
vector. `GamePlayer.cpp:1416–1439` regulates troops and refreshes the
defender selection list after changes.

`milUpgradeOptim` (1386–1443, Medium and Hard) concentrates coins in
the training post. It allows privates up to capacity, one of each
intermediate rank and zero maximum-rank occupants. Other frontier
posts get reconnect requests. It aims to keep at least six or one
fifth of military buildings connected inland, using list position.
At selected inland posts it temporarily reduces rank limits and
immediately restores them, or attempts road removal when few remain.
Each `SetTroopLimit` itself invokes regulation
(`buildings/nobMilitary.cpp:709–714`). Without a selected training
post the periodic pass instead enables coins at the front. Easy still
has settings, recruitment, occupation-time coin handling and normal
promotion.

Actual recruitment occurs through `nobBaseWarehouse::tryRecruiting`
and `handleRecrutingEvent` (1109–1127,501–549). A private consumes
a helper, sword, shield and beer at the warehouse. The military
building orders real coins, schedules upgrades for eligible soldiers
and consumes one coin when an upgrade succeeds
(`nobMilitary.cpp:314–376,1399–1426,1462–1491`). The normal branch
can upgrade one soldier per distinct eligible rank. The single-soldier
add-on changes that. JH can shape the rank mix and route supplies,
while the engine controls training.

### Selecting an attack

`AIPlayerJH::tryToAttack` (1506–1593) visits the military list.
Above 40 posts it samples each with probability 40 divided by the
count, then drops inland posts. The expected number of expensive lookups
is bounded, but a pass can still sample every post.
`world/MilitarySquares.cpp:33–83` indexes
buildings in wrapped squares of side 20
(`gameData/MilitaryConsts.h:13–30`). The radius of two in the lookup
means squares. The separate target distance test is strictly below
21 nodes.

* Candidates must be attackable, visible (possibly through team vision)
  and unique. Newly built ordinary posts are skipped. The AI reads
  `defendersAvailable` to move undefended headquarters and harbors to
  the front and shuffles the rest.
* It sums attackable soldiers and rank hit points from nearby own
  posts, skipping posts under attack. `nobMilitary.cpp:976–1050`
  reserves at least one, accounts for military settings and distance,
  and checks a walking route. Hard reads the ordinary target's **actual**
  troop count and summed rank hit points. Visibility of the location
  does not establish that a human knows these values.
* The first acceptable target gets one strong-first command for the
  summed count. `GameWorld::Attack` (720–801) revalidates the target,
  gathers soldiers independently in a wider square search and picks by
  rank and distance. `nobBaseMilitary::isAttackable` (327–338) checks
  peaceful mode, visibility and pacts. `nobMilitary::isAttackable`
  adds capture and occupation checks.

I found no persistent campaign of coordinated targets, predicted
relief forces or learned response to an unsuccessful attack. Losing a
post invokes land-loss road cleanup. New occupation can trigger fresh
construction. Reinforcement, local defense and coin delivery also rely
on engine regulation, including `GamePlayer::newRoadConnection`
(525–554). **Inference.** Frequent probes and coordinated use of nearby
strong soldiers can exploit a weak target. Hard can also pass over an
empty ordinary target and has no explicit estimate of counterattack
risk. Future native targeting should use only legitimately visible
evidence and record the outgoing force, remaining defense and eventual
result separately.

### Catapults

`BuildingPlanner.cpp:361–367` requires more than five registered
military buildings. The target count budgets four stones per catapult
above 50, capped at four beyond the present count. Thus the first
positive target needs 54 stones. `chooseMilitaryBuilding` (489–548)
can choose a catapult with a one-in-eight draw near a foreign post if
permitted and wanted. It excludes anchors within 16 of the first store
or an existing catapult. Its site loop compares against the tentative
building type before assigning Catapult, so that loop is unreliable
as a catapult-site spacing test. The actual location search separately
excludes another catapult or site within seven.
`GamePlayer::canBuildCatapult` (2190–2214) can impose add-on limits.

**Incompatible behavior.** The firing worker in
`figures/nofCatapultMan.cpp:97–145` considers visible, previously
occupied ordinary posts of attackable players within 13, consumes
wares and chooses randomly. This excludes allies. Keep M015's foreign
military eligibility, firing and impact rules intact. Neither bombardment
nor resulting territorial change authorizes a diplomatic change or a
conventional attack on an ally.

## Overseas decisions

* `world/MapLoader.cpp:536–588` records at most one coast per sea at
  each harbor point. `getNumAIRelevantSeaIds` (2267–2293) counts seas
  occurring at least twice. With any such sea the planner sets a high
  harbor target of 99. One relevant sea yields a single yard target,
  several yield 99. Placement remains constrained. A yard needs a usable
  harbor point within seven and no other yard within 19. Checks run at
  the center and after simple search. **Derived asymmetry.**
  `ai/AIInterface.cpp:59–83` populates usable harbor IDs by looking
  only at later IDs via `libs/common/include/helpers/IdRange.h`.
  The final harbor cannot qualify through this list even if another
  earlier harbor shares its sea. Expedition checks for a free destination
  instead search all other IDs.
* `handleBuildingFinished` (1168–1191) switches yards to ships.
  A completed harbor triggers a terrain update, network repair, one
  private in reserve and possible expedition preparation.
  `handleShipBuilt` (1316–1348) can stop the nearest yard within 12.
  With one relevant sea it continues while ships are at most the
  map's harbor-point count. With multiple seas it aims below the
  smaller of seven or three times the yard count. This uses total
  ships. I found no active JH rebalancing of ship shortages by sea.
* `harborPosRelevant` (2183–2210) scans same-sea free spots using
  `GameWorldBase::isHarborPointFree` (403–425), testing actual
  ownership and quality without a fog gate. `checkExpeditions`
  (1455–1475) revisits expedition orders and waiting ships. On a
  waiting notice `handleExpedition` (1198–1239) founds a colony if
  possible, else tests directions from a random start and takes a
  feasible one or cancels. I found no JH command starting the engine's
  separate scout exploration expedition. New colonies request flag
  connection. Harbor destruction can prompt clearing buildings within
  two for rebuilding.
* `buildings/nobHarborBuilding.cpp:287–344,437–498,529–564,727–769`
  obtains boards, stones and a builder and checks readiness before
  ordering a ship. Its `getShipConnections` (823–863) connects owned
  ports sharing a sea at twice sea distance plus ten. The engine
  handles freight. I found no JH island-specific production balance,
  voyage capacity forecast or ranked colony resource plan.
* `trySeaAttack` (1595–1752) requires the add-on, ships and harbors.
  It filters seas by available force, prioritizes undefended visible
  hostile harbors and also considers military targets near up to 15
  selected harbor spots. It asks for one strong soldier against an
  undefended target or all available against another feasible target.
  `world/GameWorldBase.cpp:512–570,595–652` checks coast access and
  attackability. The Hard land-strength test is absent.

For M016.8, validate each sea and landing against native visibility
and M014 voyage rules. Track island deficits, ships already committed,
construction cargo and a viable supply connection after landing. A
global ship count cannot tell whether an isolated harbor will receive
boards.

## Diplomacy and scripts

`GameSetup.cpp:52–61` restores saved pacts or initializes teams.
`GamePlayer.cpp:1293–1310,1665–1854,2160–2188` creates indefinite
alliance and nonaggression pacts within a team. Either accepted pact
blocks attacks. It also supports timed agreements, expiry, proposals
and cancellation. `ingameWindows/iwDiplomacy.cpp:152–184` blocks
the UI when teams are locked. A cancellation request to a computer
normally succeeds unless a Lua handler rejects it.

No strategic pact proposal or cancellation call appeared in JH or
Dummy. Independent script access exists in `lua/LuaPlayer.cpp:291–303`.
`lua/LuaInterfaceGame.cpp:398–423` allows cancellation by default
and can submit an AI response to a proposal via a callback. This is
distinct from a controller deciding to betray a partner. **Permanent
native policy.** Keep initialization and restoration separate from
commands. Only an explicit legal human action may end an alliance.
Never import finite expiry, scripted AI cancellation or a user-interface-only
permission check.

The client script `data/RTTR/campaigns/roman/MISS201.lua` selects
Hard, assigns teams and includes forced construction orders and
scenario inventories. `MISS202.lua` sets computer barriers.
`LuaPlayer::aIConstructionOrder` publishes a building note.
`Jobs.cpp:377–382` and `AIPlayerJH.cpp:2109–2129` submit an enabled
type at the requested coordinate and prioritize the road job. World
placement checks still run. These RTTR scripts provide examples of
separating scenario intent from ordinary AI. They establish no facts
about original mission permissions.

## Evaluation infrastructure and transfer to Rust

`extras/ai-battle/main.cpp` accepts a map, repeated AI choices, teams,
starting stock, objective, optional Lua and add-ons, maximum GF,
simulation and AI seeds, replay and save paths. Both seeds must be
specified for controlled runs since defaults derive from the clock
before argument parsing. `extras/ai-battle/HeadlessGame.cpp:29–106,146–196`
creates Roman players, executes command batches every 20 GF, runs
controllers and the game, and prints state on a wall-clock interval.
The final save disables exploration. The harness keeps controllers in
its own list, whereas some Lua diplomacy calls use `Game::getAIPlayer`.
Do not assume equivalence to the regular client for those calls or for
save continuation.

`tests/s25Main/integration/testAI.cpp` supplies useful examples of
resource-option tests, cached building-quality comparison with the
whole map, wood industry, expansion under hut-only constraints and
computer barriers. Its `playerHasBld` (47–57) accepts a construction
site. Passing `BuildWoodIndustry` therefore would not demonstrate even
one delivered board. `testPacts.cpp` separately covers establishment,
expiry and cancellation.

**Engineering proposals.** The costs below follow from the inspected
loops. Effort estimates describe future native work.

| Evidence and cost | Proposed test or design | Effort and benefit |
| --- | --- | --- |
| Nine integer score grids per player plus `AIMap` and scratch. At four bytes per score, a 512 × 512 map needs 9 MiB per AI for scores alone. Initial depletable scoring scans all points and neighborhoods on suitable terrain. | M016.2 should share immutable terrain geometry, keep observed resources private and recompute dirty neighborhoods. Compare to a full oracle after ownership, destruction and harvest changes. | Medium. Reduces repeated scans and catches stale scores. |
| A build pass may attempt up to 24 insertions per warehouse and 14 per post before extra military jobs. Deduplication scans a deque. `BuildingRegister.cpp:130–147` recounts warehouses, military buildings and sites each active frame. | Track stable pending intents by type, area and owner. Budget candidate evaluations and search expansions, record oldest waiting task, and preserve the cursor through restore. | Medium. Bounds spikes and exposes starvation. |
| Radius 14 and 24 cover up to 630 and 1,800 positions excluding the center before wrapping. Each flag can trigger several searches. The alternate-road crossing check nests both paths. | M016.3 should reuse native topology and path checks, compare the current multi-source search with a bounded candidate search and cache proven failures until relevant changes. Test direct three-step links, helper scarcity, damaged hubs and disconnected warehouses. | High. Avoids repeatedly exploring impossible paths and measures when extra segments actually help. |
| Counts react to workers and tools but can mistake sites for supply. Destruction and engine emergency rules can mask weak planning. | M016.4–5 should combine delivered rates, stock, committed inputs, idle causes and observed deposits. Compare matched zero-output runs under transport blockage, absent tools and exhausted resources. | High. Directs scarce construction goods to the actual constraint. |
| Friendly and foreign military queries are spatially indexed. Attack probes can still inspect the full list and many walks. Sea feasibility can rescan all harbor points per candidate. | M016.6–8 should maintain known frontier contacts, revalidate alliances at execution, cache legal approach data by topology and test indistinguishable hidden states. | High. Preserves fair play while reducing redundant searches. |
| A shared AI random stream and a host-generated command log make command replay easier than reproducing the controller's internal state. | Compare tick-aligned snapshots, decision traces, ordinary command outcomes and uninterrupted versus restored continuation. Keep host time out of decisions and use explicit workload counters for difficulty experiments. | Medium. Makes regressions attributable to a decision or a world change. |
