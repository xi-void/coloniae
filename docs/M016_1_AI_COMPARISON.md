# M016.1 · Comparing four computer players

27 December 2026 · [Proposed architecture](M016_AI_ARCHITECTURE.md) · [Baseline and experiments](M016_1_AI_BENCHMARKS.md)

**Recommendation.** Keep native command validation, physical transport,
the 8 Hz clock and campaign data. Start by measuring whether each project
can be reached, staffed and supplied. Give the next planner a reliable
record of that progress. Improving scoring alone would still leave the
first impossible project able to stop the settlement.

## Evidence map

The linked investigations give the precise files, line ranges, data
structures, licensing and uncertainties behind the matrix. Each project
uses its own time units. An interval is not a measure of processing time.

| Reference | Revision and evidence | Decision path to inspect |
|---|---|---|
| [Gold](M016_1_GOLD_AI.md) | German 1.51, reconstructed source manifest SHA-256 `09e384a823fefb2f0e73e6ce871111b6b769d4cf2b1a9f71b563a56c02e82e13`. Original source and installed-file evidence, no new DOS observation | `trans.cpp` → `BLACK_BOARD::Tick` → registered masters, notes and callbacks → `buildplan.cpp`, `houseground.cpp`, `transnet.cpp`, `attack_master.cpp` |
| [Native](M016_1_CURRENT_AI_AUDIT.md) | `685abb2cabc2fdfd49254a18565144a8eb667e53` plus documented treaty changes. Rust source and separate native runs | `Replay::step` → `Campaign::advance` → `Rival::on_map`, `Planner::think`, `war`, `marches/send`, `engagements`, `borders` |
| [Widelands](M016_1_WIDELANDS_AI.md) | `c5ceba048802cea09929a668f1750eca3ea051f9`. Primary engineering comparison. Runtime version identified separately | `DefaultAI::think` → `SchedulerTask`, building observers and `ManagementData` → `construct_building`, `create_shortcut_road`, `check_enemy_sites` → player commands → notifications |
| [RTTR](M016_1_RTTR_AI.md) | s25client `ae98f3f488e688a8d0826e9306087fd374a3c23e`, libsiedler2 `62d848dfcfc9d6be715953377b838ac24f995106`. Secondary source comparison | `AIFactory` → `AIPlayerJH::runGF`, `BuildingPlanner`, event and construction jobs → `AIInterface` → game commands and subsequent checks. Dummy does nothing |

## Decisions, limitations and transfer

Cells summarize **source-confirmed paths**. Gaps mean no such controller
was identified on those paths. The right column is an **engineering
proposal**, with estimated relative complexity and expected benefit.
No external implementation, balance table or trained parameters are
required.

| Area | Gold | Native starting point | Widelands | RTTR | Proposed native change and benefit |
|---|---|---|---|---|---|
| Scheduling | Staggered board and master turns, rotating work notes, finite pools | Slot every 40, build retry every 240, expensive synchronous work | Events plus due jobs and lag correction, some broad inner scans | Staggered periods plus capped job counts, common refresh spikes | **Medium**. Meter expansions and rotate owners to bound individual spikes |
| Memory and replay | Saves board cursors, counters and region state | Two persistent planner counters, strong native continuation | Partial persistent state, reseeding and observer rebuild can vary decisions | Host commands, shared random stream and fresh controller on load | **High**. Version only decision-relevant memories and continuations. Test identical future commands |
| Strategic selection | Competing plan requests and hierarchical execution | List subtraction, no competing objectives | Modes for resources, space and economy, urgency and thresholds | Target counts and ordered job types | **Medium**. Allow recovery and blocked prerequisites to outrank discretionary projects, measure starvation |
| Knowledge | Hidden ore and garrison counts | Unexplored HQs, foreign buildings and reserves, no ore search | Raw resources, general statistics, actual supporters | Raw deposits, Hard checks exact rank strength | **High**. Per-owner sight and dated evidence. Hidden-input twins should agree |
| Materials and capacity | Local store conditions, surplus and plan ratios | Raw HQ boards and site cap, then ordinary supply | Stock, utilization, age, staff and supplier gates. Ware target update appears unconnected | Counts, ratios and emergency program, sites can look productive | **High**. Component forecasts and actual output, avoid duplicate idle shops |
| Timber, agriculture and food | Timber cluster and several meal plans | One fixed chain plus fish, no catchment test | Competition, supporters, field use and overlap penalties | Worker/tool ceilings, farms and chain follow-ups | **Medium**. Score reachable yield and free working area, keep at least one usable meal path |
| Tools, metals and weapons | Reweights tools and requests ore processing | Static weights, no request for industrial capacity | Critical material pressure, tribe-specific hints and inputs | Explicit shortages, pick and smelter recovery, some floors can overbuild | **High**. Diagnose labor, material, route and demand independently. Avoid consuming the last recovery kit |
| Siting | Spiral with per-turn limit, barriers, building and gate tests | One 9-ring anchor, 16 candidates and cloned preflights | Rotating detailed fields, site size cost, provisional blocks, potential staleness | Building-quality and resource maps, farm reservations, local refresh | **High**. Incremental masks plus live checks, protect scarce large plots without acquiring land |
| Expansion | Regional survey, military plans and occupation | Straight distance to HQ, no yield or cost | Space and military scores, mine, water, exposure and coverage proxies | Frontier search, expansion jobs and demolition | **High**. Price usable land gained against supply and garrison cost. Test passes explicitly |
| Mineral discovery | Looks below ground, mine replacement notes | Human field orders only | Reads iron beyond borders and exact nearby ore | Scans before geologist event | **Medium**. Real surveys and expiry, distinguish exhaustion from access failure |
| Road construction | New distance weighted twice plus store distance, nominal three steps | Shortest link to a seed, no planned split | Splits longer roads conditionally, values warehouse access | Favors flaggable paths, can exclude odd-length links | **High**. Admit legal residuals. Use measured demand to choose segments and labor |
| Congestion and repair | Detour checks, pruning, reconnection | Zero-exit retry, ordinary pack-animal upgrades | Waiting cargo, distance improvement, alternate-route pruning, abandonment risk | Detour relief, repeated per-flag searches | **High**. Detect disconnected components and old queues, compare useful parallel capacity without stranding freight |
| Warehouses | Regional meadow and separation conditions | No new stores or managed distribution | Size, distance and port demand. Global pooling masks local shortage | Warehouse policies and redistribution layered on engine | **Medium**. Evaluate actual component reach and gate loads, reduce HQ dependency |
| Recruiting and promotion | Local kits and coin progression | Same native mechanics, lacks replacement chains | Vacancy estimates, training material and admission controls | Soldier and coin settings, designated training post | **Medium**. Derive demand from real vacancies, kits, ranks and losses, protect workers |
| Defense | Occupation bands and local response | Automatic reinforcement. Field response favors home | Interior reduction, experienced frontier staffing | Frontier classification and post management | **High**. Protect exposed garrisons and measure arrivals. Review field asymmetry separately |
| Attacks and recovery | Scored posts and HQ cycling, hidden counts | Repeats probes, free profile versus campaign single dispatch | Scored concentration, health and previous attempts, privileged strength | Frequency and strength differ, first suitable target | **High**. Visible estimates, retained defense, measured outcomes and new evidence before retry |
| Siege and treaties | Independent fire, broad Unally side effects | M015 automatic fire, no planned guns | Can leave teams. No transferable Gold siege rule identified | Attackable-only catapult and possible pact expiry | **Low** for authority, **medium** for later construction. Preserve M015 and permanent AI alliances |
| Shipping | No autonomous expedition chain established | Home maritime operations, no rival controller | Fleet demand, exploration and founding, single-fleet bias | Yard and expedition orders, separate optional sea attacks | **High**. Balance each island and sea using physical M014 cargo and service plans |
| Difficulty and tuning | Four profiles tied to cast | Free-play subset only | Mutated weights, caps, attack thresholds and optional training logs | Easy, Medium, Hard schedules and distinct checks | **Medium**. Offline paired comparisons, adjust planning quality without grants or hidden knowledge |
| Campaign integration | Directed scenario rows, blocked areas, starting conditions | Roman event interpreter and World HQ victory | Tribe and scenario rules differ | Lua can drive grants and alliances | **Medium**. Keep the existing mission adapter. Verify each chapter and locked relationship before enabling a new controller |

## Cost and interpretation

Gold refreshes four 8×8 regions per tick. Its 40-tick master period
does not bound the flood or child work. Widelands can schedule at most
four jobs in a delayed turn yet still scan buildable fields and types or
try numerous failing paths. RTTR limits event and construction jobs but
can evaluate a separate route for each nearby flag. Its Hard build and
land-attack periods are 200 and 100 game frames against Easy's 1,000
and 2,500. None of these counts establishes a CPU ranking. No comparable
same-world, same-build CPU samples exist across the four engines.

Native construction can scan 270 positions and try 16 breadth-first
searches per due choice, in addition to the prior isolated entrances.
Each search uses an ordered visited set and copies growing paths. Legal
proposals can clone both an economy and more than one topology. Repeated
attack availability and dispatch walks add independent work. The
[previous measurements](M015_5_PATHFINDING_AUDIT.md) and
[new per-seat timings](M016_1_AI_BENCHMARKS.md) motivate incremental
state and bounded failed searches. Avoid changing routing on the basis
of a launch-frequency comparison.

**Inference about competence.** Widelands can translate builder and
worker availability into an economic base, turn space and ore pressure
into expansion, then concentrate trained troops against a visible
weak point. It also has privileged information. No controlled human
tournament or component ablation establishes the relative contribution
of those effects. RTTR is especially useful for investigating the real
competition between tools, construction and soldier supply in a similar
economy. Its emergency restrictions, add-ons and attack rules must not
silently become native game rules. Prefer paired native runs with the
same starts, swapped seats, unchanged visibility and every failed run
retained. A gain in building count alone is insufficient evidence.

## What the measurements change

In the [native tournament](M016_1_AI_BENCHMARKS.md#results-on-the-x270)
all 93 automated seats established fresh timber production. Yet 49 had
uncovered stone bills at 100k. All eight long-stalled seats had lost
their only store. No new recruiting kit was produced. Give completion
checks and source reachability priority over a more elaborate opening
list. In the [Widelands runtime sample](M016_1_WIDELANDS_AI.md#4-follow-up)
19 and 13 buildings corresponded to exactly 35 recorded wares per
player at minute ten. This is separate evidence for measuring effective
throughput. The games' output counters and time scales are different.

The most expensive native free-for-all seat visited another 151.6 million
nodes after 100k without sending another attack. A job-count ceiling
would still permit one costly turn. Begin bounded search accounting with
siting and keep it through the later military work. In the road tests,
three two-step legs won bulk delivery over six steps but lost single-item
latency to two three-step legs. Retain the demand and staffing comparison
in the roadmap.
