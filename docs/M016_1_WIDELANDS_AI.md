# M016.1 · Widelands computer players

27 December 2026 · [Comparison](M016_1_AI_COMPARISON.md) · [Native design](M016_AI_ARCHITECTURE.md)

The strongest idea to take from Widelands is **feedback between decisions**. A new
construction site makes roads due, worker connectivity affects the productivity
sample, the sample affects the next build decision, and a shortage of buildable
land can change both expansion and road policy. The most serious transfer risks
are access to undiscovered resources, pooled inventories across islands, command
ordering, and the cost of a single spatial search.

In the [earlier-version game](#independent-runtime-sample-on-an-earlier-version),
the side leading in recorded production at 30 minutes finished the hour
well behind. Only one side established iron mining. Both smelted iron.
These results illustrate why M016 needs checkpoints and evidence of a
renewed supply chain, including raw materials and delivered goods.

## Evidence boundary

**Secondary-reference behavior** throughout the source sections below. I inspected
`/home/anon/Work/widelands` at `c5ceba048802cea09929a668f1750eca3ea051f9`
(24 December 2026). `COPYING` contains the GPL v2 text. The inspected AI source
headers allow v2 or later. This report describes mechanisms independently.
No reference code, tuned weights, assets or runtime dependency enter the project.
The revision is an engineering reference only. Gold and the native systems
govern rules, knowledge, territory, presentation and logistics.

Paths below are relative to Widelands `src/` unless marked `data/`. In the
discussion, `defaultai.cc`, `defaultai_warfare.cc`, `defaultai_seafaring.cc`,
`ai_help_structs.cc` and their headers are under `ai/`. Line numbers identify
the inspected revision. Runtime observations and design hypotheses are marked
separately. Durations in the source are game milliseconds.

## From player selection to a completed building

1. `ai/computer_player.cc:25–79` registers normal, weak and very weak variants
   of `DefaultAI` and `EmptyAI`. Empty does nothing. An unknown implementation
   falls back to the first. `logic/single_player_game_controller.cc:49–84`
   instantiates a controller lazily per non-local participant once the game
   is loaded. `network/gamehost.cc:662–711` runs the computer players on
   the host and queues player commands for ordering.
2. `DefaultAI` subscribes to ownership, immovables, exhausted production,
   trained soldiers and ship events (`defaultai.cc:64–204`). Gains append
   candidate fields or update typed queues. Losses remove observers. A ship
   waiting for orders sets a bit. A training notification can issue a capacity
   change immediately. The first think is delayed past time zero for scenario
   definitions. `late_initialization` (582–1336) reads player state, scans
   tribe definitions, registers jobs and inspects the map for ships and
   owned objects. Rebuilding these indexes has a map-size cost.
3. `construct_building` (2424–3355) updates site scarcity, expansion and
   military thresholds, forest policy, material pressure and building
   necessities. It tests many building/field combinations against a single
   best positive score. Mines compete in the same choice. A winner issues
   `Game::send_player_build_building`, resets its overdue counter and blocks
   positions provisionally. At this point no completion is guaranteed.
4. `logic/game.cc:1039–1088` sends a `CmdBuildBuilding` through the controller.
   Enqueue can record it for replay. `commands/cmd_build_building.cc::execute`
   calls `Player::build` with a construction-site request. `logic/player.cc:850–870`
   checks tribe membership and `check_can_build`. An illegal attempt can
   return null. The normal route creates a construction site.
5. `gain_immovable`, `gain_building` and their loss counterparts
   (6830–6864, 6968–7230) classify sites by **future** type, increment the
   pending counts and advance the road check to now. Actual gains of finished
   buildings update counts, the remaining basic list, site observers, and
   first iron time where applicable. A warehouse can bring forward distance
   refresh. Periodic occupancy, productivity and stock checks influence
   subsequent capacity and removal decisions. This is a closed loop with
   indirect feedback. I found no general command-rejection ledger in this path.

### Scheduling, memory and reproducibility

`DefaultAI::think` (232–576), `late_initialization` (approximately 1110–1191),
`sort_task_pool` (7679) and `defaultai.h:145–198,380–381` define the scheduler.

| Work | Nominal repeat or limit |
| --- | --- |
| Think | Next opportunity at current time + 500 ms. No catch-up replay of all missed calls. |
| Roads, economies, flag distances | 1 s, 8 s, 15 s. Each road job tries at most floor(road count / 30) + 1 iterations, stopping on significant work. |
| Non-buildable, buildable, mineable fields | 4 s, 5 s, 19 s. Different work limits and information expiry. |
| Construction | Every 2 s when rescheduled before 15 s, then 6 s. At most one winner per call. |
| Production statistics, site and mine management | 10 s for all statistics, 15 s per management job, each handling up to five sites, with early exits. |
| Garrison, vacancies, training, enemy targets | 4 or 15 s depending on change, 25 s, nominal 15 s, 19 s respectively. Enemy check first due no earlier than minute 10. |
| Ship control and fleet strategy | 5 s and 20 s respectively, with tenfold postponement if the handler reports no work. |
| General statistics, ware targets, training feedback | 15 s, 15 min and 10 min respectively. The training review exists only in training mode. |
| Trading and optional diplomacy | 90 s plus an independent draw of 0–29 s each. |

Actual service can be later than the nominal due time. A backward adjacent-swap pass
brings the earliest task to the front. Delay above 2 s raises the budget
using the square root of the number of 400 ms periods, capped at **four**
(contrary to a five-job comment). The pending subset can be cut short, for
example when reconciling economies invalidates traversal. Optional auto
speed lowers desired speed above 4.5 s delay and raises it below 2 s.
Optional high-resolution timings are disabled by `kCollectPerfData`.
The timer records microseconds in fields named with `ms`.

Two implementation details matter to M016.

* `current_task_queue` holds `shared_ptr<SchedulerTask>`. The unqualified
  comparison used by `std::sort` on its elements orders pointers. It does
  not invoke `SchedulerTask::operator<` on the underlying objects
  (`ai_help_structs.cc:924–937`). The latter itself compares larger
  priorities first despite the scheduling comment. A declared priority
  field alone provides no portable tie-break.
* `base/random.cc:99–104` seeds the global `RNG::static_rand` stream from
  a high-resolution clock. The AI calls it when choosing parameters,
  skipping candidates, selecting attack size and deciding where to sail.
  `wlapplication.cc:801–933` applies a template seed to the single-player
  logic RNG. The all-AI multiplayer branch calls `GameHost::run_direct`
  first, whose callback chooses a fresh logic seed (`network/gamehost.cc:480–506,564`).
  Replaying recorded player commands is a different guarantee from
  rerunning this planner from a map and seed.

`logic/player.h:170–205` and `game_io/game_player_ai_persistent_packet.cc`
store basic building counts, expedition flags, utilization, military thresholds,
last attacked player and parameter arrays. On ordinary reload the weights are
restored. Before minute one the basic list may be rebuilt. Several site ages
are approximated on load, e.g. an old production site can be initialized as
five minutes old. Jobs and observers are rebuilt. These files supply no
basis for promising identical future AI commands after reload.

### What the genetic system actually does

`logic/ai_dna_handler.cc:35–124`, `ai_help_structs.h:116–136,668–799`,
`ai_help_structs.cc:431–519,525–916` and `defaultai.cc:584–667` define the tuning and training path.

* Two draws among four `data/ai/ai_input_*.wai` files choose parents, possibly
  the same one. Each scalar, weight/curve pair or bit set takes the secondary
  donor only on a zero draw out of 500. There are 200 signed parameters,
  80 response curves with weights, and 60 32-bit masks. The curves cache
  21 scaled outputs. A mask can implement a five-boolean truth table or
  enable individual contributions from a hand-authored input vector.
* Even a fresh normal game calls `mutate`. The base mutation denominator
  for ordinary scalar/curve decisions is 500, versus 200 for training.
  Weak and very weak divide the denominator by 15 and 40 respectively
  and draw 25 and 50 preferred indexes for more aggressive perturbation.
  Mask bits have separate probabilities. A one-in-eight training wildcard
  further alters normal settings. The number of parameters actually changed
  varies with the draws.
* `--ai_training` enables profile dumps and periodically calls
  `ManagementData::review`. Its score combines land and growth, relative
  lead, iron timing, mine diversity, strength, attackers, training, ships
  and a cubic production-site count. The first-iron bonus tests whether
  the mine existed before two hours. It never checks a first ore delivery.
  The attacker component counts attempts that can include the same soldier
  several times. Both the strength and attacker contributions saturate at
  an input of 200. The review emits `AIPARSE` through verbose debug logging.
  Training mode can regenerate parameters on load. The inspected review
  does not update weights from the current score or select a future
  population inside a running match. I found no backpropagation or
  runtime model service. The local `ai/test/test_ga.cc` checks curve
  outputs, changed weights and bit positions. End-to-end performance
  and delivery reliability require separate tests.
* Difficulty also changes explicit building caps (`ai/ai_hints.cc:235–299`)
  and attack willingness. No direct resource grant appeared in the
  difficulty dispatch, mutation, build or attack paths inspected. The AI
  does enjoy information access that would violate the native design.

## Production decisions and stalled economies

### How the opening transitions into adaptive construction

`late_initialization` creates a `BuildingObserver` per relevant type,
connects wares to producers and records input wares, worker positions, support
relationships, outputs, build materials, possible upgrades and special roles.
Some classifications follow descriptors, others rely on names or attributes
such as iron, water, tree and rock. Multi-resource mines take the first
resource. The economic model is partly data-driven and partly tribe-specific.

For example, under `data/tribes/buildings/productionsites/barbarians/` the
`init.lua` files for `lumberjacks_hut`, `rangers_hut` and `wood_hardener`
identify basic capacity. The metal workshop asks for two and is delayed
until 400 s. Its very weak cap is one. Smelting has a separate 700 s
gate, and the iron mine a 1,000 s gate. Farming is space-consuming with
difficulty limits. This explains how the opening can favor construction
materials and tools without replaying a fixed sequence of coordinates.
It also reveals a possible mismatch between a basic target and a difficulty cap.

`pre_calculating_needness_of_buildings` (8283–8410) rechecks type
permissions, removes prohibited basic requirements and can reinsert newly
allowed ones. `check_building_necessity` (5445–6470) gives extra weight
to remaining basics between minutes 2 and 120 when no copy is in progress,
with an exception for scarce space. Other types can be discouraged.
`construct_building` considers the basic mode complete when the list
empties, or can abandon it in response to recent enemies and an enabled
parameter bit. Passing minute 120 alone removes that weighting window.
The completion test counts buildings. Staffing and actual output are
separate evidence.

For a general processor the evaluation proceeds in stages.

1. Gate by buildability, permissions, AI cap and seafaring. Recognize an
   enhanced substitute before forcing a missing type after its configured
   time. Detect upgrades that would lose a product and encourage another
   base building. A normal candidate of the same type usually waits 25 s
   after a decision. Lumberjacks have an exception. Two concurrent
   construction sites normally bar another nonmilitary one.
2. Take the greatest relevant output value (tribal `preciousness`) among
   understocked outputs. The warehouse trigger is one third of the default
   target with a floor of one, substituting 30 for a missing target. Worker
   outputs have an initial value of their own. Check each required input
   for at least two on hand and each listed worker type for at least one.
   `check_supply` (7234–7257) separately asks whether every input has at
   least one built producer with average statistics **above 10%**.
3. `update_productionsite_stats` (2314–2382) sums connected site percentages
   by type and divides by built count less disconnected count. A worker
   economy with no warehouse counts as disconnected. `can_start_working`
   distinguishes unoccupied sites. In `logic/map_objects/tribes/productionsite.cc`,
   `program_end` records durations of completed versus skipped or failed
   programs. This utilization signal differs from goods delivered per minute.
   `calculate_stocklevel` and `get_stocklevel` (6473–6531) aggregate across
   warehouses. The latter caches the lowest of multiple or supported outputs,
   or workers, for about five seconds. The cache uses a single time/count
   pair per observer even though the query kind can differ.
4. General production combines up to four groups of 32 masked terms
   (6141–6429). Examples include shortage of building materials, missing
   staff, utilization below 15 or 20%, construction already under way,
   supplier existence, current strategic mode and age. There are explicit
   inventory adjustments below 40 and above 50. Two thresholds yield
   forbidden, pending or needed. A pending regular building cannot win
   placement yet. Overdue need increases priority and an allowed type can
   compete without the same waiting bonus.
5. Special cases vary. The lumberjack target begins at two, clipped by
   difficulty. Several gatherers use a target of one plus the integer
   quotient of production count plus twice mines and training sites,
   divided by 40. Supporters respond to supported stock. A first mine of
   a resource or an already very busy type can be needed ahead of the
   regular score. In the subsequent discretionary branch current construction,
   productivity below 50% in an established type and a recent completion
   can defer additions (6055–6140). These local policies can leave
   competing recipes under-supplied.

`check_critical_material_of_ms` (8238–8282) flags low stocks of critical
refined materials at or below seven for larger military sites, four for
training and two for production. Small military sites are skipped.
This affects scores without reserving inventory. The periodic
`review_wares_targets` (7613–7654) contains a formula scaling target levels
by economy size and ports. **Observer type matters here.** The review skips all but
`wwWARE` observers. The callers of `get_economy_observer` at 4198, 4556
and 4568 only supply `wwWORKER`. I found no other insertion path into
`economies`. Do not credit working economy-wide target tuning on that
basis.

### Recovery paths and blind spots

* `check_productionsites` (4597–5162) rotates sites. It can release an
  experienced worker when none is in stock, require staff for an upgrade,
  reduce inputs to drain queues before conversion, then after draining or
  a four-minute wait send an enhancement command. It repairs stale zero
  limits after reload. Productivity, age, alternative capacity and inventory
  gate removal. Examples include an empty quarry, a surplus lumberjack
  with few trees and low output, or a redundant input-consuming site.
  Connection to a warehouse can determine dismantling versus bulldozing.
* The forest policy (8209–8237, 5103–5159) compares the lowest supported
  stock with twice the number of production sites plus unfinished sites
  and a tunable offset. After 15 minutes a margin above 25 can stop
  planting, above 80 can prompt removal. Local tree density and a minimum
  count constrain action. This can release land while preserving a way
  to rebuild timber production.
* At mine registration (7054), input targets go to zero. On later visits
  `check_mines_` restores full targets when `can_start_working` is true
  and restricts them again if staff are missing. This can prevent a mine
  from tying up scarce food. A pending removal first waits for inputs to
  drain, stops the site after three minutes and can force removal after
  five. `set_inputs_to_zero` (7921–7933) both issues commands and reports
  whether existing stock has drained. This is a useful diagnostic pattern.
  M014's existing demand and delivery rules continue to govern native mines.
* An exhaustion notification records the first time for a matching mine
  (6865–6878). `check_mines_` (5163–5350) waits at least five minutes
  after the report, distinguishes non-mining users of mine plots, checks
  enhancement permissions, workers and concurrent builds, and can drain
  and dismantle. Forcing an available upgrade protects the last two
  construction-material mines of a type or one of other types. An
  unstaffed critical type (`critical_mine_unoccupied`, 7890–7920) can
  cause eviction of a miner from an older noncritical mine. It is an
  explicit way to break labor starvation.
* Tool recovery also depends on the **engine**. In `economy/economy.cc`
  (949–1147), `balance_requestsupply` and `create_requested_worker[s]`
  match requests, try warehouse production and schedule worker plans
  requiring input wares. A zero-target ware can induce a plan to trigger
  tool production. The AI's basic metal workshops, stock tests and worker
  checks complement this mechanism. I found no general AI diagnosis that
  walks from every idle site to a missing tool and prices competing orders.
* A positive global stock can sit across water, behind a queue or in another
  component. The checks do not prove timely deliverability. They also
  cannot reliably distinguish a deliberately skipped program due to lack
  of demand from a breakdown. An AI can still stall despite these safeguards.

## Land, placement and expansion

### Spatial memory and site scarcity

`update_all_not_buildable_fields` (1515–1564) rotates unusable owned
fields, examining at most 400 in a pass, immediately populating detailed
features for up to 20 promotions. `update_all_buildable_fields`
(1337–1453) first checks capabilities and ownership over the whole list,
removes invalid entries and rotates it. Up to 30 expensive refreshes include
preferential opportunities for medium, large and special locations.
`update_all_mineable_fields` (1455–1512) refreshes at most 30 retained
mine fields, then scans the list to count unblocked deposits. Normal
and mine field data expire after 14 and 20 s respectively. Expired entries
can be skipped by placement. This saves feature computation but can delay
the best option in a large settlement.

`update_buildable_field` (1566–2263) and `consider_*` (6573–6715)
build overlapping neighborhoods. Radius 6 helps count nearby mining
opportunities, 10 potential building land, normally 16 hostile or neutral
terrain, 20 distant resources. Values change by use case, e.g. an existing
military site can examine farther. The inner building scan extends to 8.
A serial set prevents counting one multi-field building multiple times.
There are counters for actual and pending buildings, consumers, supporters,
competitors, military influence and connected flag distances. Some natural
resources are recounted after about a minute. Water terrain can be cached
indefinitely, which risks stale data after scripted terrain changes.

| Decision in `construct_building` | Evidence and consequence |
| --- | --- |
| Protect usable space (2490–2567, 3090–3138) | Reject blocked, too-small and stale sites. The repeated-type random skip has probability 1/3. Penalize the difference between the best nearby capacity and required size, especially below five medium or large plots. A roadside preference is worth five points in the regular pass. |
| Extract from a viable catchment (2607–2725, 2265–2312, 3150–3270) | Wells check groundwater. Hunters require at least five nearby critters and fishers more than 15 fish. Quarry score also reflects removal of rocks obstructing growth. A mining pass requires more than eight production sites. It sums matching ore within two, favors matching mine fields within four and penalizes nearby same-resource mines or projects within five. Actual remaining quantities are read directly. |
| Protect agriculture and forestry (2725–2975, 3298–3336) | Ranger placement considers woodcutters and other foresters. Farms and other space users react to trees, rangers, crowding, water and mine land. Nonmilitary candidates lose points near space users. New non-ranger space consumers temporarily block radius five for 15 minutes or 45 if there are more than 25 spots. A military project normally blocks radius six for 25 s. A selected location itself gets a two-minute block. |
| Reduce transport distance (2597–2606, 2969–2980, 3030–3087) | Average distance from nearby connected flags to a warehouse is a proxy. The score pulls many input-using processors and training sites closer, pushes wells, hunters, rangers and space users outward, and rewards nearby consumers of outputs. It does not evaluate every proposed delivery route. |
| Keep a coastal option (2556–2567, 2759–2766, 3033–3040) | Most ordinary candidates near reserved port space are skipped until there is a port, then penalized. Tree planting and some other uses also lose points near prospective port areas. Actual ports require a port space. |

Thus Widelands does reserve some land. It uses both hard temporary exclusions
and softer opportunity costs. I found no general long-term reservation of
all parcels for a future production district, exact harvest allocations or
calculation of every worker's reachable yield. For an existing extractor,
`find_immovables_nearby` (2384–2409) can use its descriptor's maximum work
radius, again distinct from a navigable route.

### Why it sometimes expands instead of adding another producer

`calculate_target_m_score` (7980–8208) compares site availability with
economy size, unfinished military projects, prior nonmilitary priority,
enemy power and other signals. Missing critical ore fields, no iron mine
counted, or an unmet fishing need can force the resources mode. Otherwise
a masked score selects economy, combined or space emphasis. The military
acceptance floor can rise under competing demands or decay at a rate
linked to settlement size and mode. A separate target falls to 90% of
its previous value, bounded by the floor. A successful military selection
sets the next target to its score.

The military overload of `check_building_necessity`
(`defaultai_warfare.cc:1188–1528`) evaluates type and size separately.
It weighs material pressure, existing and proposed capacity, stock of logs,
mine coverage, soldier supply and recent contact. `update_buildable_field`
combines spatial terms including coverage by existing and future own sites,
enemy and allied presence, mine and port potential, water needs and space.
The placement pass (2988–3026) compares conquest radius with reachable-value
proxies, favors mountain-capable sites near mines and distinguishes gaining
space from filling a defensive deficit. It permits less local concurrent
military work for expansion than for defense. Ports can double military
placement priority. Some seemingly buildable counts include hostile
walkable tiles, so they are optimistic.

`other_player_accessible` (6883–6966) explores in two-field strides. It can
skip a narrow barrier or miss a small opening. This and the radius scores
are coarse tests of exposure and overlap. I found no explicit identification
of bridge cuts, passes or defensive bottlenecks, no simulated enemy plan
and no guaranteed agricultural yield after conquest. Enemy land statistics
and local occupation are indicators of opponent growth. Forests matter
directly to economic placement and colony selection. I did not establish
a separate mainland forest-acquisition objective.

**Knowledge boundary.** `FindNodeUnownedMineable::accept`
(`ai_help_structs.cc:203–218`) directly tests resources on unowned fields.
`update_buildable_field` looks specifically for unowned iron while the
AI has at most one iron mine. The mining pass asks the map for type and
amount. `consider_enemy_sites` reads actual stationed soldiers. These
are substantial information advantages from a Settlers II perspective.
Geologist observations, legal vision and remembered reports must replace
such reads. Successful Widelands expansion alone would give an unfair
baseline for a fair native planner.

## Roads, warehouses and repair

Widelands keeps changing an established network. The following trace
connects a new construction site or a cut road to a possible new link.

1. `check_economies` (4550–4593) groups new flags by **worker** economy,
   migrates changed memberships, removes empty groups and signals when
   traversal needs restarting. `lose_immovable` also removes tracked flags
   and roads. `check_flag_distances` (3357–3414) walks from each warehouse,
   propagating road-step distances via queues. `FlagWarehouseDistances`
   (`ai_help_structs.cc:1511–1621`) handles improvements, a soft expiry,
   a two-minute lifetime, a one-minute new-link inhibition and lazy deletion.
   Time-based expiry can retain outdated distances after a cut.
2. `improve_roads` (3890–4022) rotates roads, then economies and flags.
   If a segment exceeds three steps and there are more than 25 spots, it
   scans inward from the ends for the first place with flag capability.
   `logic/map.cc:1613–1624` excludes fields adjacent to a flag, so two-edge
   pieces are common candidates. There is no universal two-step rule. If
   no split is legal the branch can bulldoze that road. A separate dead-end
   pass samples roads and removes dangling flags.
3. For a shortcut the score for attempting work rises with a single road,
   a lightly connected warehouse, waiting wares (five per item) and
   occasionally warehouse distance. Absence of a warehouse in the worker
   economy contributes 500 against a draw below 200. This makes a
   disconnected origin urgent once selected and eligible. Rotation and
   temporary suppression still matter. Queue occupancy measures backlog
   at an instant. I found no continuous carrier throughput or per-delivery
   latency estimator in this decision.
4. `create_shortcut_road` (4190–4468) gathers reachable flags and road
   intersections within a starting radius of 14, extended for isolated
   buildings. `CheckStepRoadAI` (`ai_help_structs.cc:42–98`) checks player
   build capabilities, walkability and obstacles. A suitable existing road
   can receive a new flag. Candidate target flags must have a warehouse
   in their worker economy. `collect_nearflags` (4470–4543) measures the
   current road distance locally. Straight-line proximity orders path
   attempts. The loop breaks after **more than ten successes**, so eleven
   successful searches and many more failures are possible. Space scarcity
   raises the cost of consuming fields.
5. `FlagCandidates::Candidate::score` (`ai_help_structs.cc:1623–1698`)
   heavily rewards joining distinct economies, adds the improvement in
   warehouse distance and the existing road distance, and charges twice
   the proposed road length. The winner must reach 50 under severe land
   pressure, otherwise 25. The route is searched again and a road command
   sent. The distance cache is speculatively updated.
6. If isolated, the economy may temporarily block local development.
   Grace depends on the type of site, number of flags and military
   occupation. A port project can get an hour where an ordinary
   construction site gets 30 s plus 30 s per flag. The last unsuccessful
   retry can remove the flag. This is a recovery policy with real risk
   of abandoning an economically valuable outpost.

`dispensable_road_test` (4029–4174) extends a segment through simple
degree-two chains. Warehouse endpoints and larger item counts are
protected. It uses a priority queue for a bounded alternate path that
excludes the candidate segment. A route is dispensable only if the
detour plus queued wares is no greater than the original length plus
12. This is a tangible trade between redundancy and land use. The
alternative need not offer equivalent long-run capacity.

**Engine support for load balancing.** Route choice and extra carriers
can improve traffic independently of a new AI link. In
`economy/flag.cc:280–307`, `Flag::get_neighbours` takes the directional
road cost, adding for wares half the product of that cost and the sum of
both flags' occupancy counts (`flag.h:105–107`). Worker routes omit this
load term and cannot use ferries. The result can favor a less crowded
parallel path even when the planner never assigns cargo to it.

`logic/map_objects/tribes/carrier.cc:97,146` credits road use on pickups,
including the queue for that direction. `economy/road.cc:457–530` also
accounts for segment length, carriers and elapsed maintenance. With the
constants in `road.h:43–44`, credit above 900 can make a road busy,
charge 600 and request additional carriers. Promotion can accelerate
neighboring segments at flags without buildings (`flag.cc:620–645`).
Idle checks (`logic/map_objects/tribes/worker_tasks/carrier_road.cc:94–105`)
can lead to demotion and release of the second carrier. The second slot
is a Barbarian ox or an Empire donkey in their respective
`data/tribes/initialization/*/units.lua` definitions at 2653 and 2826.
I found no direct animal assignment in the AI road pass. A topology
comparison for M016 should track actual donkey availability, occupied
segments, flag waits and completed deliveries under the native rules.

`check_warehouse_necessity` (5351–5440) uses production and mine count,
a tuned divisor near 50, current projects, space pressure and a first-port
exception. Ordinary warehouses require a non-border field with average
flag distance above 15, with extra credit near existing nonmilitary
activity and penalties for danger. This can decentralize long routes.
I found no direct minimization of total delivered ton-distance.

**Engineering hazards inferred from source.** `collect_nearflags` scans
its map for the nearest remaining entry repeatedly, a potential quadratic
cost in the number of nearby flags. Candidate membership and updates
include linear searches. The priority queue in the pruning test still
uses a linear visited check. In `ai_help_structs.h:1016–1036` the
candidate's buildability check accepts a positive possible distance.
The untested sentinel is itself positive (250), and a cross-economy
bonus is 2,000. A failed or untested candidate can therefore look viable
on paper. I have not reproduced that edge case at runtime. Native
alternatives should carry explicit feasible, failed and deferred states,
and preserve the winning path for revalidation.

## Military decisions and diplomacy

### Connecting recruitment to pressure on the border

`count_military_vacant_positions` (`defaultai_warfare.cc:645–741`) counts
missing soldiers in garrisons, training sites and warehouses. It weights up
to two open training slots by five each. Unassociated soldiers, including
some who may be en route, are treated as stock. Port targets enter the same
balance. A net deficit at most one or stock above four means full. A deficit
at most a quarter of garrisons or stock above two can mean enough. A deficit
above garrison count after those tests means bad shortage. The remaining
case means shortage. This is a demand signal with imperfect accounting,
especially for soldiers away fighting.

* In the ordinary barracks branch (`defaultai.cc:6035–6054`), after
  30 minutes the first such site can be needed with priority influenced
  by iron mining, shortage and elapsed time. Earlier forcing and basic
  economy rules also matter. `check_productionsites` (4809–4894)
  can remove duplicate barracks, adjust input caps and stop or restart
  recruitment based on vacancies, strength trends, trainer availability
  and strategic mode.
* `check_trainingsites` (`defaultai_warfare.cc:744–987`) checks material
  and trainer constraints on upgrades. It limits some armor and weapon
  queues to one by **name pattern**, pools substitutable supplies and
  counts other deficits. With shortage at most three a masked score
  can authorize one soldier. `soldier_trained` (1532–1553) records
  the event and closes admission again. `EventTimeQueue`
  (`ai_help_structs.h:320–332`) retains 20 minutes of events. Counts
  influence further site construction and attacks. This gate keeps
  trainees from tying up scarce soldiers indefinitely while awaiting
  equipment. Native promotions instead consume actual gold under the
  existing rank and garrison rules.
* `check_militarysites` (992–1140) rotates one garrison, skipping a
  recently changed one for two minutes. It recomputes exposure and local
  redundancy. An accessible enemy and a nonpositive dismantling score
  favor experienced soldiers and one-step capacity adjustments toward
  full, two-thirds plus one or one-third plus one depending on shortage.
  Interior sites can shrink toward one and prefer rookies. Dismantling
  requires sufficient age, other coverage, spacing from the previous
  removal and a positive score. This reallocates strength through the
  normal capacity and preference commands. It does not teleport a reserve.

### From potential targets to soldiers marching

The central path is `defaultai_warfare.cc::check_enemy_sites` (29–643).

1. Inspect attack targets around a rotating subset of garrisons. The
   first 20 positions excluding every fourth are sampled within at least
   13 fields or vision plus three. Military buildings and warehouses
   enter `enemy_sites` keyed by coordinate. Old entries are dropped after
   20 minutes. At most 12 pass the count gate for detailed checking,
   with additional recency filtering after the first four. A repeated
   attempt waits 20 s per counted attempt up to 200 s.
2. Check hostility, target capability and player visibility.
   `logic/player.cc::find_attack_soldiers` (1263–1304) examines reachable
   military flags in radius 25, leaving each site's minimum behind.
   `calculate_strength` (1144–1180) combines current health, level-adjusted
   attack, defense and evade, normalized to an approximate unpromoted
   soldier. It uses floating point. Defenders are queried directly.
3. `update_player_stat` (`defaultai.cc:7259–7609`) samples the general
   statistics for participants, including land, soldiers' aggregate
   strength, casualties, building totals, teams and historical values.
   `PlayersStrengths::get_modified_player_power` adds one third of the
   rest of a team's strength. The attacker's power ratio in percent
   must exceed a base of 90 plus a tunable adjustment, reduced by 15
   on normal and raised by 20 on very weak. Same-team targets are
   excluded. Nearby enemy reinforcement potential includes actual
   garrison counts less one per military site plus warehouse soldiers
   within ten fields. There is no equivalent visibility guard on each
   supporting garrison read. The target's own visibility check alone
   is insufficient as a fair knowledge policy.
4. With no recent training, `general_score` is +1 on normal, 0 on weak,
   −1 on very weak. Three masked terms can apply this signal at different
   weights (112–128, 383–395). Other contributions include local strength
   difference, competency,
   nearby mines, warehouse value, shortages, training, current and
   historical power, the last opponent and a 15-minute campaign
   period. Some inputs called growth divide current power by old
   **land**, so interpreting them as a true strength trend would be
   misleading. General samples are nominally 30 s apart
   (`logic/game.h::kStatisticsSampleTime`). The historical indices use
   vector size minus 20 and minus 90, regardless of `old60` naming.
5. The highest positive score wins. Recompute available soldiers,
   randomly limit surplus above a tuned group size, then filter on
   current health. Send serials with conquest allowed.
   `commands/cmd_attack.cc:42–69` resolves the flag and rechecks
   hostility and sight. `Player::attack` (1306 onward) checks sender,
   hostility and attackability before asking sites to dispatch.
   The planner increments attempt history using the requested count,
   which may exceed the post-health-filter group.

A loss changes ownership queues, site counts, vacancy estimates and
subsequent strength samples. Captured or vanished target entries are
eventually culled. Renewed attacks can concentrate on a previous opponent
but hit the repeat delay. I did not identify an explicit after-action
classifier, reserve route optimizer or coordinated multi-target assault
plan. This finding applies to the controller. The combat engine has
independent interception logic.

`diplomacy_actions` (`defaultai.cc:3630–3866`) scores teams and the worst
ally, considers departure and invitation responses, and can send a command
that changes membership. `trading_actions`, `evaluate_trade` and
`trade_preciousness` (3416–3628) separately evaluate finite batches by
shortage-adjusted value and can penalize giving away all stock. **Neither
policy transfers to M016.** AI players may never end an established
alliance. Conventional planning and execution must honor it, including
after loss of territory. I found no Gold-style automatic catapult
controller in `src/ai/`. M015 catapult eligibility stays independent of
diplomacy and cannot justify ending an alliance or retaliating against an ally.

## Maritime strategy and freight

`defaultai_seafaring.cc` separates higher-level capacity choices from
ship reactions. `defaultai.cc:1249–1305` builds a port vicinity set and
a surrounding shipyard region from map port spaces. Its map-size formula
bounds expedition time between 60 and 210 game minutes. `construct_building`
(2942–2952) checks open water and location for shipyards. Ships, ports and
shipyards have their own observer collections.

| Stage | Source-confirmed decisions |
| --- | --- |
| Review fleet (112–234) | Count completed and pending ports and expedition preparations. The minimum transport count is the integer quotient of ports plus one divided by three, the usual target one per port. Utilization above 5,000 on a 10,000 scale can motivate another ship. Once the AI marks its basic economy established, a free ship with no expedition outstanding can leave the first port. From two ports onward, guard demand takes precedence. A new expedition then also needs the transport target met or utilization below 2,000. |
| Supply shipyards (235–334) | Pick a main fleet, update the ship target and adjust input priority and maximum fills. Stop a poorly supported yard and suppress inputs before the basic economy. Production requires normal workers and supplies. |
| Manage ports (336–426) | Start preparation at one port if authorized. Change desired garrison by one in response to military supply, with thresholds of 2, 5, 10 and 15 and a preference for experienced soldiers on changes. |
| Ship control (429–711) | Process waiting states, refit requests and stalled commands. For transports, cap the utilization sample at ten items and blend each sample at 1/20 with 19/20 of the prior value. A single expedition is tracked. A duplicate can be canceled. Overdue expeditions can suppress future attempts, with special handling when no home port remains. |
| Explore and found (29–109, 718–809, 919–989) | Track visited positions, circle an island or seek an escape across open sea, favoring directions toward unexplored water. Test access to other owners, sampled land size, mineable terrain, rocks and trees. Relax the scan area toward 12 from 35 over time. An accepted port space has a stochastic founding test, with better resources raising the probability. Another port before basic establishment can cause cancellation. |
| Defend by sea (811–917) | When naval warfare is allowed, consider two guard ships per completed port. Assign a ship to a lightly covered port, reassign after destination loss or convert an idle ship back to trade. The AI sets warship soldier capacity to zero. I found no offensive amphibious invasion plan in these handlers. |

There is a major limit on handling multiple seas. `get_main_fleet` uses
the first port as a reference. Other fleets can have yards and ports
dismantled and ships sunk. Newly gained colonial buildings flow into
the normal observer lists and construction competition. Aggregate stock
and one principal fleet conceal shortages on an individual island.
A successful port command alone proves little about independent overseas
economic development.

Actual freight planning belongs largely to the shared game engine.
`economy/ship_fleet.cc::ShipFleet::act` calls `ShippingSchedule::update`
(`economy/shipping_schedule.cc:692–1644`). Successive passes refresh
arrival estimates, inspect waiting cargo against promised capacity, trim
canceled stops, assign ready expeditions, prioritize uncovered port pairs
and redistribute idle ships. `ship_arrived` (121–168) loads actual available
items and can load less following a cancellation. A costly full route-time
refresh is restricted to one ship per update, while the port and fleet
passes still scale with traffic.

For the native system, `src/logistics/campaign/ships/freight.rs` already
keeps cargo identity, reservations, target, request age and lane, and
`dispatch` protects `expedition_hulls` before assigning free ships.
M016.8 should read local unmet demand, trips already covering it, port
admission, hull utilization and failure reasons by reachable sea and
land component. Use the existing construction, shipyard and expedition
interfaces. Do not copy the single-fleet deletion rule, raw terrain reads
or a second freight dispatcher. Verify that a delayed shipment cannot
cause duplicate provisioning and that an isolated colony can restart its
tool and food chains after a route loss.

## What might trouble an experienced opponent

**Engineering inference.** A plausible source of sustained pressure is
the combination of three feedback loops.

1. An opening that values several suppliers of building materials and
   tools can keep construction moving when another chain stalls. Worker
   and connected-site checks can keep a missing miner from being
   misdiagnosed as a need for more mines.
2. A shortage of good land or ore can make an additional garrison more
   valuable than another industry. The controller can protect large sites
   and adjust the supporting roads after making the choice. This makes
   early gains useful for the next round of construction.
3. Cutting interior garrisons, selectively training soldiers and concentrating
   healthy attackers against an exposed site can exploit a short-lived
   local advantage. Vacancy and stock feedback can turn recruitment back
   on after losses.

Each can also fail. An empty basic list can coexist with idle production.
An uncertain road can be overvalued, a project can lose its block before
it works, and an unsuccessful attack can consume replacements faster than
they arrive. The evidence supports a combination of economic, territorial
and military decisions. It does not rank their causal contributions against
human experts. Difficulty affects the decisions themselves. Privileged
map and enemy reads are an additional confounder even with equal starting
resources. A fair comparison would hold visibility, starts, map and rules
fixed and remove one planning component at a time, swapping player positions
and reporting failed starts, losses and unresolved games.

### Native experiments to prioritize

These are proposals. Costs describe loops in the inspected source or
units to measure. There is no isolated AI CPU profile here.

| Area | Work at risk | Rust experiment and expected benefit | Complexity |
| --- | --- | --- | --- |
| Scheduling and memory | Full map at initialization, task scans, variable inner loops | Persist a stable due queue and resumable search cursors. Compare command traces across save boundaries and alternate host pacing. Limit candidate and path expansions so a late job cannot monopolize a tick. | Medium |
| Economy and recovery | Periodic pass over producers, repeated type and warehouse queries | Count reachable stock, cargo already promised, staffed output and explicit idle reasons. Cut a road with tools across it, then measure restored deliveries and duplicate commitments. | High |
| Land and expansion | Eligible plots × candidate types plus repeated radius scans | Dirty nearby fields on change, score a bounded list and charge for scarce large plots. Count viable work areas remaining and time to useful expansion on a cramped map. | High |
| Prospecting | Direct hidden reads avoid the cost of discovery | Admit reported deposits only. Swap hidden ore while holding observations fixed. Commands must agree until prospecting reports differ. | Medium |
| Roads and depots | Several path searches per origin, repeated distance scans | Track flag backlog age and completed deliveries, compare legal alternatives and revalidate the route. Remove a bridge and verify transport recovery with every ware accounted for. | High |
| Recruitment and defense | Vacancy pass plus local coverage refresh | Compare arrival of real reinforcements, new recruits and promotions before and after a loss. Preserve minimum garrisons and measure any production sacrificed for military orders. | Medium |
| Offense | Candidate scans plus searches for attackable soldiers and defenders | Estimate from visible and remembered contacts, recheck diplomacy and dispatch legality. Measure actual participants, losses and retained captures. Test a newly allied target between selection and execution. | High |
| Maritime | Fleet and port scans plus arrival estimates for cargo | Evaluate the existing shipping schedule per reachable component. Measure first delivered tools and sustained local food production on a second island after interruption. | High |
| Tuning | Many coupled weights, stochastic variation within each difficulty | Begin with named integer terms and log each winning reason. Compare paired runs and held-out maps before tuning. Defer evolutionary search and keep difficulty independent of vision and economy rules. | Low initially |

## Runtime investigation · 27 December 2026

### Building the inspected revision

**Build evidence.** The default configure stopped at
`CMakeLists.txt:125`, missing SDL2_image. The required checks at 124–146,
package inventory and isolated build exposed the following gaps on this
Debian 13 amd64 host.

| Dependency | Privately extracted development package |
| --- | --- |
| SDL image, mixer and text | `libsdl2-image-dev` 2.8.8, `libsdl2-mixer-dev` 2.8.1, `libsdl2-ttf-dev` 2.24.0 |
| OpenGL loader and GLU headers used with GLEW | `libglew-dev` 2.2.0, `libglu1-mesa-dev` 9.0.2 |
| ICU and standalone Asio | `libicu-dev` 76.1 and `libasio-dev` 1.30.2 |
| Optional system minizip | `libminizip-dev`, Debian's 1.3.1 packaging. An embedded alternative exists. |

The configure succeeded on a disposable source copy with CMake 3.31,
Clang 19.1.7 and Ninja. Packages came from `apt-get download` and
`dpkg-deb -x` into a private prefix, including the SDL add-on, GLEW
and minizip runtime libraries and Xvfb. The private include, library
and package search paths also exposed the existing system ICU libraries.
No package was installed system-wide. All generated files, data,
configuration and replay writes stayed outside the repositories.

A single low-priority C++ job used unoptimized compilation with tests,
website tools, code checks and LTO disabled. Experimental unity batches
collided on translation-unit-local names such as `kCurrentPacketVersion`.
Only the private generated build wrappers and build rules were adjusted
to separate those names and use a precompiled header. For a conventional
rebuild, leave unity off and compile in a disposable copy. The job was
stopped to free capacity for native builds and trials, with 169 Ninja
steps outstanding according to `ninja -C wl -n widelands`. Compilation
and linking of `c5ceba0` remain unverified.

### Independent runtime sample on an earlier version

**Observed secondary-reference behavior.** I ran the Debian amd64
`widelands` binary `2:1.2.1-3` (RelWithDebInfo), also extracted privately.
Its data came from the local Widelands `v1.2.1` tag,
`63c0e5c1246cc39a6b48189c1b18731ba23b9741`. The distribution binary
may include packaging changes. The three main AI source files differ
between that tag and `c5ceba0`. These observations cannot validate
individual weights or handlers in the newer revision.

The setup used an isolated user and network namespace with loopback only,
Xvfb at 1024 × 768, software OpenGL, a fresh home and no sound. The LAN
advertisement reported an unreachable IPv6 network as expected. No other
clients were needed. The unbuilt tag data lacked a generated matching
version marker, so the launch used `--skip_check_datadir_version`.
Relevant options, with private paths supplied by the caller, were

```sh
xvfb-run -a -s '-screen 0 1024x768x24 -nolisten tcp' "$binary" \
  --nosound --skip_check_datadir_version --homedir="$private_home" \
  --datadir="$tag_data" --new_game_from_template=m016.wgt \
  --script=m016.lua --language=en
```

The local template selected `maps/Lake_of_Tranquility.wmf` (64 × 64),
`multiplayer=true`, `interactive_player=0`, `forbid_diplomacy=true`,
`endless_game.lua` and two `normal` Barbarian computer players. Both
used the default headquarters start. Fog was enabled and teams were
unset. The monitor requested a speed of 18,000 (18×) and sampled at
absolute game times using a Lua coroutine. It issued no player orders.

In the tag, `wlapplication.cc:595–777` sets up this type of game and
`network/gamehost.cc:474–620` runs both computers as host with the user
spectating. The host chooses the seed. Repeat the setup to collect another
sample, without expecting identical choices. At each checkpoint the monitor
summed each player's `get_buildings("all")` and `get_constructionsites("all")`
array lengths separately, and summed `get_produced_wares_count("all")`
values. See `scripting/lua_game.cc:952–973,1089–1115,1211–1258` and
`logic/player.cc:1783–1790`. Buildings include headquarters. Output
counts accumulate recorded production across the current and prior
statistics periods. This counter also receives salvaged materials from
`logic/map_objects/tribes/dismantlesite.cc:239`, alongside production
site and worker outputs (`productionsite.cc:1021`, `worker.cc:89` in
that directory). It measures neither starting stock nor deliveries to
final consumers. The timber count can therefore include salvaged logs.

### 18× request under concurrent build load

Pairs below are player 1 / player 2. Objects use the API's
non-construction category, which **includes a dismantling site** for both
players at 15 min, player 1 at 30 min and player 2 at 45 and 60 min.
A count does not establish staffing, output or successful transport.
Ore and metal are the
`iron_ore` and `iron` output counters.

| Game time | Objects | Open projects | All wares | Logs | Ore | Metal |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 s | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| 1 min | 1 / 1 | 2 / 3 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| 5 min | 4 / 4 | 5 / 3 | 3 / 3 | 2 / 3 | 0 / 0 | 0 / 0 |
| 10 min | 9 / 9 | 4 / 3 | 19 / 21 | 7 / 12 | 0 / 0 | 0 / 0 |
| 15 min | 13 / 12 | 5 / 5 | 40 / 43 | 12 / 25 | 0 / 0 | 0 / 0 |
| 20 min | 14 / 15 | 4 / 2 | 74 / 66 | 16 / 36 | 0 / 0 | 0 / 0 |
| 30 min | 19 / 18 | 5 / 4 | 139 / 107 | 23 / 42 | 0 / 0 | 5 / 4 |
| 45 min | 18 / 30 | 4 / 7 | 200 / 239 | 29 / 64 | 0 / 4 | 5 / 7 |
| 60 min | 18 / 35 | 3 / 6 | 261 / 450 | 46 / 116 | 0 / 6 | 5 / 9 |

Both sides had a lumberjack and sentry at five minutes. By minute 20,
player 1 had two sentries, charcoal and lime kilns, a wood hardener and
a metal workshop. Player 2 had five sentries, three ranger huts and no
metal workshop. The early lead in total production changed hands. In the
last half hour player 1 added **122** wares, player 2 **343**. The first
side continued making goods while its non-construction count was almost
flat. Counting new buildings alone would have missed that distinction.

By minute 45 player 2 had iron, coal and granite mines, a farm, two
fishers, four sentries and a tower. At an hour it had six sentries, a
barracks and a training camp. Player 1 had three sentries and two metal
workshops but still no mine. Neither side had recorded a new `ax`. These
observations cannot establish successful recruitment or promotion.
An additional trap is to infer a functioning iron chain from smelting
alone. In the tag, `data/tribes/initialization/barbarians/starting_conditions/headquarters.lua:25–39`
starts each economy with five iron ore, twelve iron and five axes.
The Barbarian smelting works consumes coal and iron ore. Player 1's
five iron outputs are consistent with exhaustible starting supplies.
Only player 2 recorded iron ore production in this hour.

The host reported two kinds of execution warnings.

* At 40 min 26.873 s, player 1 attempted a road with no flag at the
  endpoint. In the tag, `logic/player.cc:630–661` returns null in this
  case. The log does not say why the endpoint was missing or whether
  the AI recovered this particular connection.
* Through the 60-minute sample the host logged 33 and 34 late-job
  warnings respectively, with reported delays reaching **54 game
  seconds** on both sides. A further pair after the sample, before
  exit, reached 61 and 54 s. In the tag's `ai/defaultai.cc:254–309`
  the warning requires over ten consecutive checks with the earliest
  job over five seconds late. Warning count is therefore a lower bound
  on late scheduling checks. Acceleration and concurrent compiler load
  confound the outcome. The result illustrates the need to measure
  scheduler debt alongside economic progress.

### 4× follow-up

A separate run used the same map, starting settings and AI types, a fresh
home, a new host seed and a requested speed of 4,000. The second Lua
monitor (`--script=m016low.lua`) also
counted fields by current owner, including occupied land and any owned
water, by visiting the 64 × 64 map at checkpoints only. It queried
`field.owner.number` when an owner existed. See the tag's
`scripting/lua_map.cc:1507–1518,1723–1735,8455–8467`. These are observer
measurements. The controller received none of the observer's data.

| Game time | Objects | Open projects | All wares | Logs | Owned fields |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 s | 1 / 1 | 0 / 0 | 0 / 0 | 0 / 0 | 271 / 271 |
| 1 min | 1 / 1 | 5 / 5 | 0 / 0 | 0 / 0 | 271 / 271 |
| 5 min | 9 / 7 | 5 / 3 | 7 / 7 | 6 / 5 | 366 / 323 |
| 10 min | 19 / 13 | 3 / 2 | 35 / 35 | 19 / 21 | 421 / 366 |
| 15 min | 26 / 15 | 6 / 3 | 87 / 54 | 41 / 26 | 482 / 400 |

At ten minutes, territory and building counts differed while both players
had recorded **35 wares**. By minute 15 player 1 had five sentries, six
ranger huts and a metal workshop, with two `felling_ax` outputs. Player 2
had three sentries and four ranger huts. Both had recorded a first fish.
A felling axe is a tool, distinct from the `ax` weapon. Neither player
had recorded iron ore, iron or that weapon. The only late-job warning
reported nine seconds for player 2 at 10 min 6.221 s.

The two runs differ in host scheduling, speed, random choices and observer
work. They illustrate divergence even with the same tribe and difficulty.
They cannot isolate a speed effect, establish victory rates, measure
isolated AI CPU cost or demonstrate combat, maritime competence or
recovery from a controlled loss. For native comparisons, keep the same
seed and observation schedule, vary host pacing independently and verify
command traces as well as economic checkpoints.
