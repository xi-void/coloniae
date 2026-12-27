# M014 — Pathfinding, Worker Movement and Logistics Optimization

**Native release under review, 26 December 2026.** The control is
`89d730f06a55119b7f31518e893357f37feb35f9`, including the toolbar
correction and intermediate shipping. [M013 campaign acceptance](MILESTONES.md#m013--vanilla-fidelity-stability-and-refinement)
continues separately. See the [measurements and remaining checks](M014_VERIFICATION.md)
and the [source-level comparison](M014_WIDELANDS_COMPARISON.md).
Later comparisons use successive working M014 builds for
[combat and interpolation](M014_FRAME_COSTS.md) and
[Full HD and Roman IV pacing](M014_PACING.md).

See [maritime verification](M014_MARITIME_VERIFICATION.md) for the
subsequent player-authorized multi-stop extension and cross-map loads.
The [Roman IV warehouse trace](M014_REPLENISHMENT.md) follows the
later manual ship build. It separates time waiting for a warehouse
request, an open gate and physical travel from the effects of running
out of ore. The [continuous supply follow-up](M014_CONTINUOUS_SUPPLY.md)
compares that build with a two-tick opportunity for changed inputs and
independent porter departures.

### Matching and movement

A warehouse offer is specific to a material and a connected freight
component. [Ordinary water roads](ARCHITECTURE.md#waterway-service)
join these components only after a boatman arrives. A walking search
must still reach a shore without using a water road. The graph supplies component labels lazily. Use those labels
only to exclude disconnected sources within the current revision.
A reverse freight search still chooses the supplier by current cost,
including road usage and waiting goods. A failed search within one
component can become affordable when a carrier arrives or congestion
drops. Coalesce such retries with the next matching opportunity. Discard
derived work on a topology change. No route survives as a supplier promise.

The order queue and transport graph have different jobs. A reservation
claims inventory and a place at the receiver. On a 16-frame turn, each
store can send its own porter once, subject to the existing class order,
gate occupation, flag capacity and a fresh route check. Waiting loads
retain relative order. Only the normal carrier, exchange and building
entry paths move the ware. The worker pass and rendering remain separate.

## Scope and dependencies

The baseline already has donkey service, congestion exchange, scheduled gate
turns, explicit pickup claims, interrupted order redistribution, shared
military approaches, sea components, sleeping vessels, automatic freight and
player-defined trade. Preserve those systems. The inventory below describes
the M013 control before the M014 changes. Downstream users are
[M015 and M016.1](MILESTONES.md#upcoming-vanilla-work), [M017 visuals](MILESTONES.md#visual-overhaul),
M016.2–M016.9 and then [M018–M021](MODDING_ARCHITECTURE.md#extension-milestones).

M014 uses a derived graph, reusable search storage, separate connectivity
by mode and one reverse search per supplier decision. Outdoor walks avoid
construction eligibility checks. Only the current physical worker step is
sampled at display time. See [architecture](ARCHITECTURE.md#m014--pathfinding-movement-and-logistics-optimization).
The remaining candidate and acceptance sections describe evaluation criteria.
No performance target or gameplay change follows from a benchmark alone.

## Control implementation and audit starting points

| Concern | Current path | What to measure or verify |
|---|---|---|
| Terrain construction | `src/roads/construction.rs` builds a bounded reverse search over legal hex steps. Automatic choices can use gameplay RNG. | Keep terrain construction independent from routing across existing flags. Protect draft behavior, slot order, legal water limits and RNG draws. |
| Road network | `src/roads/mod.rs` indexes flag exits, interiors and stable IDs. `routing.rs` searches backwards using ordered sets, recycled frontier slots and a cost cutoff of 250. Freight adds load penalties. Equal-cost arrivals retain the first predecessor. | Compare modes, cost limits, tie order, direction, frontier work and memory. A path with the right cost can still deliver through the wrong flag. |
| Storage and distribution | `src/logistics/stores.rs` ranks eligible depots, potentially searching once per candidate. Available stock accounts for outstanding requests. `mod.rs` handles staffing, cargo and rerouting. | Count repeated searches, reservation scans, supplier changes, queue age and throughput. Distinguish a free exit from a stocked store and a free ware slot. |
| Workers, construction and recovery | `travel.rs` advances physical steps and carrier service. `industry.rs` assigns builders. `forestry.rs` handles workplace approaches and off-road paths. `recovery.rs` keeps identity and cargo during interruption. | Trace handoffs, bounded detours, repeated searches during evacuation, retries after edits and any needless reversals. Check approach, work, dismissal and return separately. |
| Scouts and geologists | `src/logistics/campaign/field.rs` resolves requests, routes to a flag, chooses reachable field sites and schedules exploration or digging. | Count candidate probes, repeated reachability work, RNG calls and target conflicts. Preserve sight, survey results and actual visit order. |
| Troops, ports and ships | `campaign/army.rs`, `ships.rs` and `field.rs` use road approaches, terrain paths and separate timed journeys. | Check ownership, marches, canceled objectives, boarding, berth selection, water connectivity and landing. Verify each travel mode's passability and timing. |
| Simulation and display | `src/sim.rs` retains elapsed time. `src/sim/replay.rs` applies ordered commands. `src/render/settlement.rs` projects integer-tick worker progress and samples military and ship substeps, including door shifts, signed height differences and seam-local offsets. | Compare discrete poses with display-time samples. Measure tick boundaries, stalls and frame pacing. Preserve installed animation frames and Gold projection at exact tick boundaries. |

The [M003 routing report](M003_VERIFICATION.md), [M004 transport report](M004_VERIFICATION.md)
and [M005 cancellation checks](M005_VERIFICATION.md) provide small controls.
The [M007](M007_VERIFICATION.md) and [M008](M008_VERIFICATION.md) grids
exercise congestion. The [M009 report](M009_VERIFICATION.md), [Roman
progression](M010_ROMAN_VERIFICATION.md), [audio checks](M011_VERIFICATION.md),
[M012 dispatch](M012_DISPATCH_EVIDENCE.md) and [native saves](NATIVE_SAVES_VERIFICATION.md)
supply campaign and continuation cases. Historical timings and peak counts
are context only. A 576-flag grid with one warehouse does not establish
performance with many warehouses or thousands of simultaneous movers.

## How to use the references

Follow the [reference hierarchy](ARCHITECTURE.md#reference-hierarchy).
The German Gold reconstruction and installed game define the economic
rules, movement timing, visual effects and interaction to protect. Compare
against DOS at matched map, camera, grade, direction, load, phase and palette.
Keep private assets, captures and saves outside the repository.

Use [pinned RttR sources](RTTR_COMPARISON.md#scope-and-provenance) for
graph layout, route selection, logistics, synchronization and infrastructure
edits. Compare invalidation cost and determinism independently. Its road
promotion threshold, optional mechanics and visuals cannot establish Gold
behavior. See [the road use trace](M012_ROAD_USAGE.md).

### Widelands engineering review

The [complete investigation](M014_WIDELANDS_COMPARISON.md) supersedes
the initial hypotheses below. For M014, Widelands is the primary external
engineering comparison and RttR complements it on Settlers-specific issues.

**Secondary engineering evidence only.** Reviewed the local checkout at
`/home/anon/Work/widelands/`, revision
`c5ceba048802cea09929a668f1750eca3ea051f9`. The table records source
observations, independent hypotheses and tests to decide applicability.
No runtime performance or visual comparison with Widelands is claimed.

| Source observation at that revision | Potential benefit to measure | Risk and applicability to Gold |
|---|---|---|
| `src/logic/map_objects/bob.cc` 702–721, 729–878, `start_walk`, `move_update`, `calc_drawpos`, `draw` and `set_animation` | A step has a destination and game-time interval. Drawing reconstructs the adjacent start, includes the height difference and bounds the elapsed fraction. Reusing the same animation preserves its origin time. This can prevent phase restarts at each node. | A game-time fraction alone cannot guarantee motion between native 8 Hz ticks. Compare bounded display sampling with the existing integer origin and grade shifts. Keep Gold's cadence and projection. Never inherit bridge offsets, float rounding or Widelands walking costs. |
| `src/logic/map_objects/tribes/worker.cc` 117 onward, 259–275 and 430–465, `set_location`, `set_carried_ware`, `draw_inner` and `draw` | One calculated worker position feeds both the walking animation and the carried ware's relative origin. Test a shared anchor for body, load and shadow through turns, slopes and seams. | Reuse installed Gold pose offsets and drawing order. A fixed ware offset can slip against moving hands. Moving an image cannot change logical location or ownership. |
| `src/logic/map_objects/tribes/carrier.cc` 115–151 and 214–320, `drop_ware`, `notify_ware`, `find_pending_ware` and `find_closest_flag` | Pickup promises and wake signals can reduce idle polling. The drop path rechecks a promised return load when the flag is full. Compare wake counts and claim turnover under contention. | A stale promise after a split can lose a wake or cause oscillation. Revalidate claims and retain Gold's priorities, carrier checks, capacity and exchange rules. Do not substitute nearest-end preference. |
| `src/logic/map_objects/bob.cc` 527–577 and 640–721, plus `src/logic/map.cc` 2254–2370, `Map::findpath` | Separate movement tasks, transient blockage tracking, lower-bound search and cycle-tagged search storage suggest ways to limit repeated terrain work. Profile expansions and memory with moving obstructions. | Retrying with relaxed obstruction checks can change a route or allow an illegal step. Preserve permission and occupancy. Reused storage needs explicit reset and wrap tests. |
| `src/economy/router.cc` 65–139, `Router::find_route` and `find_nearest` | Separating worker and ware search costs and seeding one A* frontier with multiple origins may reduce per-depot searches. Measure against native reverse search, especially with many stores. | An asymmetric penalty or a different equal-cost winner changes the supplier. Compare exact choices and delivery times, including ties and unreachable depots. |

The Widelands root `COPYING` contains GPL version 2. The reviewed source
headers give GPL version 2 or later. Its README identifies separate asset
licensing. This review imports no code, tables, assets or dependencies.
Keep provenance per file and review licensing and attribution independently
before contemplating any reuse. German Gold alone defines the expected
presentation and behavior. Future verification can run without Widelands.

## Candidate searches and invalidation

Keep a fresh reference search for every mode. Compare ordered paths, chosen
depot, unreachable result, cost, expansions, allocation and downstream
economic effects. Profile representative bottlenecks before selecting a
candidate. Reject speedups that change verified tie-breaking or priorities.

| Candidate | Worth testing when | Main risk and deciding check |
|---|---|---|
| Dijkstra variants, integer buckets or a reusable search workspace | Many short or many-destination searches dominate. | Ordering and reset costs. Preserve frontier slot reuse, first predecessor and grade or load costs. Measure allocations per query. |
| A* with an admissible wrapped hex lower bound | Long point-to-point approaches expand many nodes. | Seams, nonuniform edges and equal-cost choices. Prove the bound for each mode and compare the entire path with the reference. |
| One reverse search for many suppliers | A job probes many reachable warehouses. | Asymmetric penalties and changing worker or tool availability. Recheck eligibility at launch and compare every selected source. |
| Spatial partitioning and connected components by mode | Many candidates are remote or disconnected. | Deletions can split components. Use reachability as a filter, then run the cost and ownership checks. Measure maintenance after cuts. |
| Hierarchical routing across regions | Long routes dominate future large maps. | Approximate shortcuts may change costs or omit a tie. Refine exact crossings and fall back when equivalence is unproven. |
| Incremental repair and caching | Repeated queries share topology, policy and costs. | Stale routes, memory growth and invalidation storms. Test hot, cold, disabled and rebuilt caches, including newly cheaper paths outside the old route. |

Separate structural changes from load, priority, reservations, accessibility
and supply changes. Consider a reverse index from dependencies to routes and
waiting jobs. Removing an edge affects its users. Adding a shortcut can
improve paths that never touched it. A cache key needs the relevant owner,
mode, endpoints, cost model, limit and policy context. Invalidate affected
dependencies in a stable order. Where coverage is uncertain, perform a fresh
search. Measure the affected fraction, rebuild cost and false invalidations.
Avoid global rescans on every tick. Use profiling before considering any
concurrency.

## Display-time movement experiment

1. Preserve all authoritative 125 ms ticks, integer steps, directions,
   occupancy, cargo, animation events and remaining movement. Keep timing
   debt. Rendering may skip samples and must never skip simulation work.
2. Compare the current renderer with interpolation between two completed
   motion samples keyed by worker ID. Test the latency cost of one tick of
   history. Derive a bounded presentation fraction from the host remainder,
   handling whole-tick debt separately. Never predict a future transfer,
   sight change or work event. Freeze on pause and reinitialize history on
   load, seek, spawn, despawn or discontinuous replacement.
3. Interpolate the local wrapped step. Check signed rounding, elevation
   changes, both slope directions, door offsets, flag centers and junction
   turns. Keep body, load and shadow on one projected origin. Preserve
   clipping, depth order, walk phase and original work poses. Review
   direction transitions and ensure idle actors stop walking.
4. Capture repeated passes at 30, 60 and 120 FPS plus irregular delivery
   and dropped display frames, at 1×, 2×, 4×, 8× and 16×. Include speed
   changes during a step and pause/resume during a handoff. Separate
   synthetic render schedules from actual display measurements. Check
   position deltas, jumps, reversals, jitter, foot sliding, stationary
   walking and sprite/shadow separation against annotated traces.
5. The renderer cannot mutate state, draw gameplay randomness, determine
   when a sound or delivery occurs, or put visual history in a save.
   Match the headless checkpoint at the same tick after every experiment.

## Traffic and dynamic infrastructure

Keep one human per staffed land segment, a distinct donkey role for eligible
upgraded roads, eight ware slots per flag, real consignments and physical
worker steps. M013 added [automatic donkey service](M013_DONKEYS.md). Never add helpers to the
same segment to hide congestion. Do not teleport workers or wares.

Drive empty, partial, fully occupied and reserved entrances with simultaneous
arrivals, export, recruitment and competing deliveries. Measure backpressure
propagation, priority order, claim lifetime, exchanges and delivery latency
across a chain and a loop. Tag a wait by its actual cause. Separate legitimate
scarcity, admission policy and isolation from an orphaned assignment or a
stale route. A diagnostic age threshold must never discard work.

During a step, a pickup and a handoff, construct, split and demolish roads,
remove a flag, build and demolish workplaces, open and destroy warehouses,
expand and contract territory, change military occupation and interrupt a
transport. Isolate and reconnect one region. Include replacement at the same
coordinate with a new ID, a cheaper alternate route and a change to an
unrelated component. Compare affected routes with fresh searches and count
unchanged jobs needlessly revisited. Verify lawful recovery, identity,
profession, stock, cargo, outstanding orders, claims and reservations.

## Reproducible benchmark plan

The physical reference is the ThinkPad X270 with an Intel i5-6300U, Intel
HD 520 and 16 GB RAM. Record OS, kernel, graphics stack, power profile,
thermal state, toolchain, build flags, resolution and background load.
Separate physical X11 measurements from Xvfb and headless simulation.
Use identical release builds apart from the candidate change. Record map
identity, seed, topology, stock, worker mix, command stamps, warm-up, sample
window, repetitions and any instrumentation overhead. Use fixed seeds
including 1234. Retain per-run distributions and raw outliers privately.
Establish representative control runs before proposing binding targets.

| Scenario | Control or proposed fixture | Question |
|---|---|---|
| Small | M004 single delivery and M005 15-flag, 22-road cut and repair | Do arrival ticks and exact custody still match? |
| Medium | Installed AKARTE07 for 50,000 ticks with mine, food, metal and tool traffic | Do production, consumption, order choice and exhaustion stay identical? |
| Industrial | Linked mills, 576 flags and 1,104 roads for 100,000 ticks | How much time goes to searches, staffing and congestion? |
| Saturated and many-store | Proposed merge, loop and bridge layouts with several independently stocked warehouses, eight-slot queues, reservations and competing priorities | Can an unaffected supplier keep working? Do waiting jobs resume after capacity returns? |
| Large active populations | Proposed staged runs with thousands moving concurrently, including 5,000 and 10,000 workers where feasible | Measure active movers separately from idle residents. Report the first limiting resource and largest completed case. |
| Edit stress | Proposed scripted cuts, splits, ownership changes, evacuations and reconnections at fixed ticks, including a wrapped seam | How local is recovery? Which events cause worst-case delays? |
| Extended and campaign | Repeated long production cycles, frame wraps, snapshot reloads, Roman II and the M013 campaign suite | Are queues, memory, jobs and progression stable? |

Start with [existing release commands](../README.md#verify). Compare the synthetic active populations with ordinary recruitment separately. Report mean, p95, p99 and worst simulation
tick times, route requests per tick, cost and nodes visited by query type,
cache hits, misses, invalidations and rebuilds, peak RSS and retained memory.
Measure worker trips and delivered wares per simulated minute, latency,
stalled workers and resources by cause and age, frame-time distribution and
jitter, requested versus achieved ticks per second and outstanding timing
debt. Record both peak debt and time to drain after a burst. Include memory
and maintenance costs when comparing an index to a fresh search.

## Release decision

- Run the same stamped inputs and seeds headlessly and under every render
  schedule and playback speed. Compare exact routes, ordered events, RNG,
  worker identities, stock, output, receipts and canonical checkpoints at
  the same logical ticks. Locate the first divergent decision. An equal
  final total alone cannot establish equal economic outcomes.
- Save and restore during a step, entry, congestion, reservation, reroute,
  pending departure and reconnection. Compare continuous and restored play
  with empty derived caches and fresh display history. Preserve command
  sequence, pending movement and transportation orders. Review any schema
  change under the [native save contract](NATIVE_SAVES.md).
- Require profiling evidence for each chosen change, reliable recovery
  and demonstrated scalable logistics. Retain automated route, timing,
  conservation, replay and campaign regressions. Recheck Roman and World
  Campaign progress, military and maritime outcomes against M013. Resolve
  unexplained regressions before acceptance.
- Require graphical comparisons and interactive X11 verification of smooth
  movement, entry, turns, slopes, carrying, shadows, pause and acceleration.
  Record open differences, their impact and the evidence for any deliberate
  deviation. Preserve default vanilla rules.
- Follow the [milestone checklist](../AGENTS.md#milestone-verification-and-git).
  Include formatting, strict Clippy, regular and installation tests, a
  native release build, smoke test and dated verification report. The plan
  alone completes none of these implementation checks.
