# M014 · Widelands engineering comparison

26 December 2026 · [Design](PATHFINDING_AND_MOVEMENT.md) ·
[Measurements and reproduction](M014_VERIFICATION.md) · [Gold evidence](ARCHAEOLOGY.md#m014--routing-and-motion)

For a loaded worker, separate three questions. Who owns this item, which
leg may be walked next, and where does the visible worker stand between
two decisions? Widelands answers them with a transfer, a stack of tasks
and a timed walk. Native Rust can keep its own reservation and actor
model, reuse search memory and sample an already committed step.

## Scope and provenance

**Secondary-reference behavior.** I inspected the local Widelands source
at `c5ceba048802cea09929a668f1750eca3ea051f9`. Paths below start at
`widelands/src`. Root COPYING contains GPL v2 and the examined source
headers say GPL v2 or later. Asset licensing is separate. This is source
analysis without running Widelands or importing its code, assets, tables
or timing constants. German Gold defines gameplay and presentation.

For the complementary Settlers comparison I checked
`s25client` at `ae98f3f488e688a8d0826e9306087fd374a3c23e` and
`libsiedler2` at `62d848dfcfc9d6be715953377b838ac24f995106`.
See [license notices and scope](RTTR_COMPARISON.md#scope-and-provenance).
The former's `libs/s25main/pathfinding/RoadPathFinder.cpp` uses estimated
distance, route length, conditional penalties and ship connections.
The latter handles data adapters. Neither determines the native tie rule
or provides a substitute for missing DOS observations.

## Two different graphs

### Walking over fields

* `logic/map_objects/tribes/worker_programs/findobject.cc`, `findspace.cc`
  and `walk.cc` separate finding reachable work from reaching a chosen
  coordinate or object. A building departure can interrupt the program
  before the first field step. A moving target may require reconsideration.
* `logic/map_objects/bob.cc` around 420–640 composes movement capabilities,
  last-step exceptions and a per-attempt blockage tracker. A failed
  search with temporarily blocked fields can be retried after probabilistic
  unblocking and then with dynamic blocking disabled. The destination
  gets its own check. Actual entry still consults the moving object's
  blocking handler. Battle occupancy can therefore change the outcome.
  The known-road overload can trim or reverse a coordinate path instead
  of running a new field search.
* `logic/map.cc` 1967–2149 and 2254–2394 normalizes endpoints, checks
  the destination and treats a zero-length walk specially. A* uses
  wrapped distance times a low step cost for the remaining estimate.
  The optional persistence budget uses a flat estimate. Directional slope
  cost, bidirectional cost and optional building-space sensitivity are
  distinct inputs. Parity changes neighbor order. CheckStep distinguishes
  the first, intermediate and last transitions. Strict improvement
  changes an open predecessor. Exhaustion returns failure. A cost abort
  can leave a partial path with a negative result, so callers must check
  success.
* `logic/pathfield.{h,cc}` and `logic/cookie_priority_queue.h` keep an
  indexed heap position, costs, backward direction and a 16-bit search
  cycle per field. An inactive heap entry from the current cycle is closed.
  The manager lends an unshared array or allocates another for nesting,
  with a guard at eight. Wrap clears the marks. A mutex surrounds the
  field search. A task may still allocate a Path and copy its steps.
  Pooling marks does not remove all per-search work.

**Native assessment.** For V reached fields, E accepted or tested edges
and a frontier of size F, heap search costs roughly O((V + E) log F) plus
passability, with storage proportional to map area per field array.
For the native equal-step outdoor walk, FIFO gives O(V + E) after preparing
the sheet. M013 also paid ordered-map lookup per neighbor and computed
construction permissions at expansion. M014 retains the original
clockwise FIFO and destination-before-passability checks, reuses the
fringe and stores one incoming direction per sheet cell. It clears that
array once per walk, an O(area) cost even for a short trail. The occupancy
query skips unrelated building calculations. Parent reconstruction uses
the opposite wrapped neighbor. A cycle tag on every field could reduce
initialization on much larger sheets at a memory cost.

The separate `campaign/field.rs::path_avoiding` still checks edges,
occupation and water explicitly. The construction cursor still uses its
bounded reverse flood with all shortest successors and gameplay RNG.
Replacing these with a common weighted A* or relaxing a blocked entry
would change paths, timing or draws. Sea navigation uses its existing
immutable sea chart and separate multi-berth BFS.

### Routing between flags

`economy/router.cc` assigns a 32-bit cycle and resets marks on wrap.
`routeastar.h`, `routing_node.h` and `flag.cc` 282–316 show what a queue
entry means. Worker and ware costs, links and heap cookies are separate.
Directional road cost is augmented for wares using occupancy at both
endpoints. Workers exclude waterways. Ports can supply more neighbors.
The queue compares estimated totals. Unlike the field search, an equal
real cost can replace an open backlink. Consequently matching the final
cost alone cannot establish compatible path choice.

`Router::find_route` seeds one start, checks a real-cost cutoff and
optionally reconstructs a route. `find_nearest` seeds multiple suppliers
in one run toward the request. The map estimator here is the flat
distance estimate. It is distinct from the terrain lower bound. I did
not assume admissibility across all road and ship links.
`Economy::find_closest_warehouse` uses a zero estimate, a cost budget
and a warehouse predicate. That is a different query from matching
one open request against available supplies.

`economy/economy.cc` 123–222 and 663–729 merges economies at connections,
defers split checks to balancing and uses endpoint reachability when a
road disappears. Failure identifies a reachable subset to split.
Missing endpoints require separate handling. A component says nothing
about available tools, admission, congestion or departure capacity.
`economy/transfer.cc::get_next_step` obtains a route from the current
location and checks the economies. `ware_instance.cc::update` passes
the new next step to the flag. Stored transfer state is not a permanent
shortest-path guarantee.

**Native assessment.** M013 did a bounded backward search per stocked
depot with three ordered containers and repeated tree lookups for each
exit. M014 compresses only live adjacency. Structural changes update
the two incident exit arrays. Land and water-inclusive component labels
are lazy, separately invalidated and rebuilt in O(V + E) over the graph
for the next query of that mode. This deliberately pays for whole-mode
relabeling after a cut. It avoids stale negative results after reconnect.
A new shortcut can change any waiting hop, so M013's freight reconsideration
on edits remains. Cargo already moving keeps its physical leg.

One backward cost frontier starts at the receiver. It evaluates every
eligible source at the winning distance and selects the smallest permanent
flag ID. Search from a supplier would reverse the asymmetric penalty.
For k candidates this removes up to k−1 searches. Candidate eligibility
and queued reservations still cost work. The queue key is actual cost and
the lowest available temporary discovery slot. A strict improvement retains
the slot. Stale heap entries never release slots, and equal cost never
changes the predecessor. The separate customer search still scores the
first ten eligible hits. Route reconstruction is unnecessary for both
scoring queries. Loading is read on each relaxation. No cache claims
that equal topology implies equal freight cost.

## From work order to pixels and back

1. **Scheduling.** In `logic/map_objects/bob.cc` 151–359 an act carries
   an identity. A stale act returns before running the stack. The top
   task may push a child, pop, schedule another callback or sleep until
   signaled. `send_signal` schedules reconsideration. An empty stack
   re-enters automatic task selection. This scales with due callbacks,
   but introduces queue entries, object lifetime checks and ordering
   requirements. A burst of many simultaneously due walks can still be
   expensive.
2. **Choose and start.** `movepath_update` checks signals, completion
   and the optional step limit before choosing the next direction.
   `start_task_move` calls `start_walk`. That checks capabilities and
   blocking, obtains the directional cost in game milliseconds, records
   the time interval and sets the logical position to the destination.
   A refused move signals failure or blockage. A committed step does
   not need another path search at every display refresh.
3. **Choose the pose.** The worker selects directional animations for its
   current load. `Bob::set_animation` changes the time origin only when
   the animation ID changes. A straight walk can cross several nodes
   continuously. A turn or change of load can change IDs. This does
   not guarantee the same phase across different animations.
4. **Sample.** `Bob::calc_drawpos` 729–807 takes the already projected
   destination copy and reconstructs the adjacent start by direction.
   It applies the scaled height difference and a clamped elapsed fraction.
   Bridges add a separate vertical arc. Reconstructing the local step
   avoids interpolating a whole wrapped map or the movement of a camera.
   `Worker::draw` and `draw_inner` 430–465 use that position for the
   colored animation and offset a carried ware by its hotspot. There is
   no independent shadow trajectory in this path. This observation does
   not establish how every Widelands animation asset encodes a shadow.
5. **Time and arrival.** `logic/single_player_game_controller.cc` 49–64,
   86–111 uses a limited SDL time delta, scaled by real speed, zero
   during pause. `logic/game.cc` around 887 runs the command queue for
   the controller interval. Drawing reads game time. There is no separate
   8 Hz remainder in this chain. `move_update` ends a due walk or
   reschedules the outstanding interval. The parent path can then
   process a signal or start another step. A blocked road task can
   schedule a retry. The handoff changes the carried instance through
   the worker and flag logic, independently of draw calls.

**Intentional native adaptation.** `Logistics::walk` establishes a
destination and an unsigned residual byte. `advance_worker` subtracts
the chosen speed, clears motion at zero and lets idle logic decide what
happens on the next tick. The display samples from that byte to the
next saturating decrement. Both endpoints include the original shifts
for stagger, slope and doors. Interpolate the projected endpoints once,
using the bounded host sixteenth, so opposing vertical terms cannot
round in opposite directions on intervening frames. At substep zero
the old integer result is exact. A new leg still starts with Gold's
initial speed debit. The display never invents a departure or fills an
idle tick by guessing the next command.

`Renderer::draw_live` includes the substep when the previous visible
object pass encountered motion. Both home and opponent workers opt in.
A static scene continues to reuse its object layer. A moving scene pays
for more redraws. Shared drawing of the body, carried pose, shadow and
donkey load retains Gold offsets and tick phase. Scripted work and combat
keep their discrete poses. The existing ship and military sampling paths
keep their separate Journey timing. The Widelands bridge curve, hotspot,
elapsed-millisecond frames, time clamp and speed policies are unsuitable
here. Pacer retains every due tick and clamps only the sample. Pause
holds that remainder and a new scene starts without temporal history.

## Six journeys

### A. Warehouse to construction site

Widelands creates an input request and pairs it during economic balance.
`economy/request.cc::start_transfer` dispatches through the supply.
`warehouse.cc` 303–311 and 1264–1287 launch a ware with a worker's
drop-off task. `worker_tasks/leavebuilding.cc` waits for leave permission
and crosses to the flag. `dropoff.cc` checks capacity. A deposited ware's
update and next-step calculation lead to `Flag::call_carrier`.
At the destination a carrier can enter the building directly, or
`constructionsite.cc` around 638 can start a fetch task. Request
completion retires the transfer and invokes its callback.

Rust merges construction demand by flag ID and material in
`industry.rs::order_materials`. A reservation records a source without
debiting physical stock. `send_freight` checks the exit, slot and route.
The porter departs with the actual consignment. `put` resolves the
next road. A serving carrier takes the same ID through the final door.
`receive` updates stock, inbound units and indexed demand. Preserve
the seven-turn gate schedule and reservation lifetime. Widelands'
request pairing cannot choose the dispatch tick here.

### B. Producer through several flags to a consumer

Widelands `productionsite.cc` around 1004 starts drop-off or fetch.
`WareInstance::update` asks the transfer for its next step from the
current location. A flag can notify a building or a road. A changed
destination can cancel a promise. Road carriers follow a stored road
slice, collect the pending load and deposit or enter the building.
Each handoff can reconsider routing.

Native `make_cargo`, `destination`, `put`, `route_at_flag`,
`service`, `take` and `receive` form the corresponding chain.
Consumer ranking includes priorities and demand, while a later
hop uses current road load and flag occupancy. Retain the source ID
even if its building disappears. An interruption can revoke the order
and release the inbound unit while the item remains in hand or on its
original slot. One transfer cannot reserve a series of future slots.

### C. Two full flags and opposing traffic

Widelands `economy/flag.cc` 428–620, 711 onward and
`economy/road.cc::notify_ware` distinguish pending, acknowledged and
physically fetched wares. `ack_pickup` marks a priority candidate.
The carrier's promise names an endpoint and fetch can return a different
available ware or fail. `carrier.cc` 83–320 and
`worker_tasks/carrier_{road,transport}.cc` handle selection, a return
load and the one-node wait. `swap_or_wait` probes the reverse direction.
`drop_ware` checks that the return load still exists before relying on
its slot. `waitforcapacity.cc` registers the waiter and removes it on
task exit. A released slot wakes one valid waiter. A notification can
also interrupt sleep. Idle ordinary roads can sleep, promoted roads
schedule wallet checks and blocked tasks retry.

Native flags have eight slots. A claim binds both the worker and the
specific WareId. Eligible reverse traffic must belong to this road.
The carrier checks one step out and rechecks at the endpoint before
exchanging. It cannot consume another worker's claim. M014 skips road
and offset lookups on the two empty, unclaimed passes that have no
service decision. Every third-phase selection, usage decay, claimed
approach and loaded check still runs in worker-ID order. A wholesale
sleep queue would have to reproduce all these effects, including
priority edits, a second carrier, failed exchanges and same-tick wake
ordering. The measurements do not justify that extra state.

### D. Demolition during transport

Widelands `Road::cleanup` requests economy splits for both types.
Player-immovable cleanup releases the worker. `Worker::set_location`
handles the loss signal. A transport task can pop and
`Worker::init_auto_task` can start `worker_tasks/fugitive.cc`. An
owned flag with warehouse access and capacity can accept the carried
ware. A full flag has a separate branch. The search for shelter can
replan after a few steps, wander and eventually expire. Worker cleanup
can destroy cargo. A split instead uses `Road::postsplit` to reassign
staff and update wares at both ends.

Rust retires precisely the affected segment assignments and releases
pickup links. A loaded interior worker finishes the step and can reclaim
a rebuilt road through the original 240-tick boundary. Otherwise recovery
walks toward a depot. The saturated-home regression covers a case where
the old code kept checking the same eight occupied slots forever.
The fallback searches the home land network for a usable free flag and
walks the route physically. It holds no speculative slot. Recheck
capacity and custody on arrival. A full home with no such route retains
the load. See [deviation and limits](DEVIATIONS.md#m014--display-sampling-and-recovery).
Neither reference's destructive fallback is suitable for a native load.

### E. Competing suppliers

Widelands `economy.cc` 737–987 screens supplies, skips ship providers,
deduplicates flags and considers local districts and possible imports
with a geometric filter. Shortlisting can omit candidates. The paired
request queue uses a pair ID for equal priority. Execution rechecks
supply. Explicit pair ordering does not imply the same predecessor
as Gold routing. Native hiring looks for a professional or permitted
conversion, checks reservations, ranks cost then permanent ID, then
tests the chosen exit. A busy nearest depot still wins. The reverse
scan shares topology work only. Every new order sees earlier reservations.
No district filter, cross-tick eligibility memo or free-door preference
was introduced.

### F. Workplace and outdoor target

Widelands program search, leave, walk, action and return are separate
tasks. `worker_tasks/return.cc` can bring a load to the flag on the
way back. Repeated work may re-evaluate the target or take a short
path prefix. Native forestry selects within Gold's rings and continent,
retains claims, follows direction steps, runs the installed work script
and returns with a physical load. A nearby building may be an allowed
endpoint even when its tile cannot be crossed. The new predecessor
array changes neither that order nor the number of gameplay draws.
Scouts, prospectors, deployment and combat keep their own target rules.

## Decision limits

The [performance report](M014_VERIFICATION.md) separates startup, warm
queries, normal production and synthetic peaks. All A/B times concern
the Rust builds. Widelands provides engineering evidence only. Future
experiments should compare the cost of lazy component relabeling on
edit-heavy maps and the cost of repainting a moving object layer at
full HD. Any event queue must first reproduce the same worker order,
claims, receipts, capacity releases and checkpoint bytes.

## What the experiments changed

These are paired native results. Full fixtures, command lines, outliers
and limits are in the [verification report](M014_VERIFICATION.md).

| Question from the source review | Measured result | Engineering decision |
|---|---|---|
| Can eligible stores share one search? | 256 reservations plus 256 hiring probes, 16 stores. Scans fell from 8,192 to 512 and expansions from 1,047,529 to 7,676. The source-pair checksum stayed `1f1e9103`. | Use a single backward scan. Keep the native score and busy-door rule. Recheck stock at every request. |
| Is the workspace worth retaining? | In the split grid, 512 queries plus setup took 180,225 → 23,627 libc allocation calls. Median peak memory rose by 596 KiB. Median successful Walk and Ware searches fell from 1,098 and 815 µs to 87 and 254 µs. | Keep reusable heaps and adjacency, with cold reconstruction on load. The first graph build can still cost more than an isolated query. |
| Do field tasks need weighted A*? | The same 32 probes returned 432 steps in both runs. Time fell from 113.1 to 9.6 ms using a reusable FIFO and a direct passability query. | Preserve the shortest equal-step walk and direction order. No heuristic or relaxed obstruction rule is needed. |
| Does less polling change traffic? | Small mills still had 7,199 road scans and 518 receipts. Worker-pass time including nested work fell from 726 to 442 ms. A saturated gate required a separate recovery fix. | Retain periodic load decay and the ID phase. This comparison combines optimizations and cannot isolate the contribution of the early return. |
| Can the display reduce stepping without changing a transfer? | At 60 simulated FPS the level-step mean error was 1.81 px with a held pose, 3.83 with delayed history and 0.31 with the bounded sample. On the loaded first mission 13 of 52 same-tick pairs changed at 1× against zero before. | Sample displacement at display time with the original pose and relative load offsets. Accept repeated pixels. Keep physical checks separate. |
| Should the sea scheduler change? | The two 100,000-tick transport fixtures retained 794 and 616 water route calls and the same output. Land-side searches in the combined fixture fell from 91,159 to 23,552. | Preserve the chart, freight scheduler, trade orders and vessel wake rules. |

The most useful Widelands technique here was separating the lifetime of
a search from the lifetime of its storage. The next limitation is the
cost of traversing *all* active actors even on quiet turns. A sleeping
carrier prototype would need to wake for a new claim, road retirement,
promotion, return load or capacity release in the same phase and order.
It would also need to account for every skipped load-decay turn before
a search reads the segment. An event queue without these guarantees
would make a fast demo a poor predictor of an ordinary campaign.

At 854×480 sharp on the X270, the ordinary economy stayed near 59 FPS.
The first 1× run's median draw cost increased from 1.51 to 3.58 ms.
The extra work is visible even though average FPS is stable. At 16× the
pooled combat low fell from 24 to 21 FPS, with spikes at ownership
changes. These [physical results](M014_VERIFICATION.md#physical-x11-results)
favor profiling the object pass and conquest frames independently before
changing either movement timing or scheduler policy.

## Production input queues

**Secondary-reference behavior.** Same Widelands revision and licensing as
above. `economy/input_queue.cc:49–64,123–130` maintains a request per
input, subtracts filled stock from the target and accounts for transfers
already underway. `economy/request.cc:274–324,380–421` separates timing
and priority from the count of active transfers. The economy looks for
available suppliers, groups equivalent flags and compares transport
costs. It rechecks supply when accepting a match
(`economy/economy.cc:739–849,899–980`). This allows replenishment while an
earlier delivery is moving. Its districts, preference weights, timing
and eligibility rules belong to Widelands.

At the pinned RttR revision `libs/s25main/buildings/nobUsual.cpp:260–298,
318–329,389–429` also tracks ordered shipments by ware, rotates the
input considered for an order and requests supplies after consumption.
See the [RttR license notes](RTTR_COMPARISON.md#scope-and-provenance).
No external code, thresholds or timing constants were imported.

**Native decision.** Use the existing per-material consumer index and
warehouse exit phase. The missing quantity already excludes every live
delivery. Limit queued orders at the supplying end and let different
materials and previous departures proceed independently. This avoids
serializing a long ore journey behind an unrelated coal delivery and
avoids materializing every empty slot as a warehouse reservation. See
[measurements and limitations](M014_REPLENISHMENT.md).

## Continuous production supply

**Secondary-reference behavior, 26 December 2026.** Rechecked the local
trees at the revisions and licenses in [Scope and provenance](#scope-and-provenance).
This is a source comparison. No Widelands timings were measured.

* **Demand lifetime.** In Widelands, `logic/map_objects/tribes/productionsite.cc`
  (453, 527) installs a queue per described input. In
  `production_program.cc` (1232–1341) the program plans consumption before
  debiting the queues. `economy/wares_queue.cc` (38–109) accounts for
  entries, changes to filled quantity, teardown and economy membership.
  Each fill change can update the request. `input_queue.cc` (35–130)
  distinguishes capacity, desired fill, physical fill and a consumption
  interval. Reaching the target retires the request. The request count
  includes active transfers. Only the difference is open
  (`request.h` 74–99). Subtracting those transfers again from the
  open count would under-order.
* **Matching.** Registration changes and splits schedule a game-time
  balance. Timer IDs discard stale work. The default 200 ms delay in
  `economy.h` (243, 294–297) is also used to revisit failed pairs and
  remaining units after a successful match in `economy.cc` (723–730,
  894–987, 1370–1391). This is conditional work. Inactive supply can
  wait for a predicted need. Each open request proposes one pair in a
  pass. Explicit pair IDs break ties. Execution checks that both objects,
  the request and actual stock still qualify. `request.cc` (282–324)
  combines user priority, elapsed time and a decreasing function of
  route cost, with special treatment of the priority extremes.
* **Cost and scale.** `economy.cc` (739–849) scans providers per request,
  excludes ship providers, collapses equivalent source flags and uses
  district and map distance to shortlist imports. Reusable candidate
  arrays feed a route or nearest-source query. This reduces graph work
  but can miss a good route across district lines. `flag.cc` (302,
  428–455) prices endpoint waiting and maintains physical capacity
  waiters. `logic/map_objects/tribes/warehouse.cc` (285–311, 1264ff)
  separates availability from launching an actual ware.
* **Ownership.** `request.cc` (374–385, 412–510) can shrink the transfer
  list, launch several transfers, complete one and decrease the count,
  or drop a failed transfer without satisfying demand. `transfer.cc`
  (120–176, 237–266) checks the economy and destination again and
  reroutes from the holder. `ware_instance.cc` (311–378, 464–510)
  withdraws idle supply on assignment, fails a replaced transfer and
  can expose a stranded ware as supply again. A carrier can be between
  routing decisions when demand changes.

**Applicability.** Keep the native integer clock, exact land component
filter, weighted backward search and stable IDs. Use two 125 ms ticks
to coalesce changes before the next physical order pass. Count actual
slots and deliveries, allow overlapping journeys and revalidate at
handoff. Preserve the existing save ledger and cancellation paths.
Widelands district heuristics, configurable targets, predicted idling,
worker rules and priority constants would change other parts of this
economy. The RttR source above rotates a single input on its own event
and can consume the most abundant alternative. Neither policy defines
native mine food selection.

## Short water crossings

**Secondary-reference behavior.** Rechecked the revisions and licenses
in [Scope and provenance](#scope-and-provenance). Widelands
`economy/waterway.cc:80–92,208–210` handles ferry availability and
refreshes flag work after changes. `logic/map_objects/tribes/ferry.cc:72–101`
assigns ferries through fleets. Invalidating affected work is useful here.
Fleet allocation would change the Gold warehouse and walking rules.
RttR `GamePlayer.cpp:662–694` compares both shores and excludes the
new segment. `figures/nofCarrier.cpp:258–291,618–650,914ff` separates
walking and rowing and seeks a coast after removal. Rust keeps Gold's
origin preference and uses the removed crossing's known leg for recovery.
The `libsiedler2/src/LoadLST.cpp` archive reader provided a format cross-check.
The Rust reader already supported the needed list and player colors.
No source, sprite data or timing constants were imported.
