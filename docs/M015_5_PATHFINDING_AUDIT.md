# M015.5 worker reachability and fullscreen acceptance

27 December 2026 · ThinkPad X270 · Intel HD Graphics 520 · Mesa · X11

## Findings at a glance

* With both management windows open at 854 × 480, the [alternating
  comparisons](#alternating-management-window-check) reduced intervals
  over 25 ms from 34 to 16 per 2,400. The full five-speed run also
  improved. Occasional hitches remain.
* Across the three private saves [simulation CPU](#replay) fell 36.7%
  for 20,000 steps. All [182 checkpoints](#long-simulations) matched
  exactly. Fullscreen CPU use varied by resolution and run.
* Full HD p95 improved in the repeat and the alternating comparison.
  The first updated Full HD pass encountered a [51-second interruption](#full-hd-interruption)
  inside the host and GL presentation path. Its cause is still open.
* [Profession counters](#profession-coverage), [physical traces](#x270-fullscreen-results)
  and the [acceptance review](#acceptance-review) give the supporting
  measurements and limits.

## Scope and evidence

This continues the [fullscreen investigation](M015_5_FRAME_PACING.md).
The new control already includes the optimized UI compositor, fullscreen
swap interval one and the first terrain component check. Comparing against
the original M015.5 commit alone would credit the same improvements twice.
The installation and all three private saves stayed read-only. Slot 7
identifies itself as `DATA/MAPS/MISS203.WLD` at tick 112386, Roman IV,
despite the Roman V description in the brief. Slots 4 and 6 use the same
map at ticks 69972 and 83561.

**Verified original behavior.** The [handler inventory](ARCHAEOLOGY.md#m0155-worker-and-management-window-audit)
covers local selection, road searches, movement, production and painting.
Selection precedes the attempt to walk. Failure to find a resource can
mark a site exhausted. Failure to reach a selected resource must not do so.

**Native measurements and engineering decisions.** All timings and
equivalence checks below are native. No DOS timing or exact DOS route tie
equivalence is inferred. No alternative art, interface conventions,
external implementation code or AI policy entered this work.

## Work and destination inventory

`src/logistics/economy.rs` defines 30 jobs. The table covers each once.
The same job can have several duties. `industry.rs` orders a worker,
`stores.rs` chooses an eligible source and tests its exit, and
`travel.rs` takes the next physical step. Indoor jobs can still have
expensive recruitment, travel, supply and return journeys.

| Job in the native enumeration | Selection, travel and failure paths |
|---|---|
| Helper | Warehouse porters, road carriers, boatmen, well and catapult duties. A boatman needs a helper and boat at one depot, then a land approach to an eligible end. Well extraction uses the center and two rings. Catapult target and ammunition checks stay in the siege subsystem. |
| Donkey | A separate recruit on an eligible improved land road. Uses the same two-end service, claim, congestion and recovery logic as the first carrier. |
| Woodcutter | `forestry::start_chop` looks for up to five harvestable, unclaimed trees within six rings on the same continent. It distinguishes busy trees, no trees and a failed path. |
| Fisher | `fields::start_outside` tests resource bits and all six water faces. Three candidates at most in eight rings. The final direction determines the bank and pose. |
| Stonemason | Same outdoor dispatcher, two granite candidates within eight rings. The destination itself may be closed. Quarry depletion and a failed walk are distinct. |
| Forester | Up to eight planting positions within six rings, with a live growth check at work time. |
| Farmer | Up to three ripe fields within two rings, then up to four sowing spots only when the harvest list was empty. Existing claim filtering still follows the candidate cap. |
| Hunter | First huntable animal position within 21 rings, then a firing position. `wildlife.rs` handles motion, reservations and carcasses. Local forest repopulation remains independent. |
| Miner | Coal, iron, gold and granite extraction tests the center and the first match in two rings. Existing meal, chance and depletion rules still apply. |
| Builder | Land approach, construction and delivery gates, including store and harbor construction. Demolition can force a return or evacuation. |
| Leveler | The planer follows the site approach and fixed leveling sequence. It still changes the same grades at the same steps. |
| Geologist | Pending flag order, source and tool check, road approach, up to 20 local sign candidates within 12 rings, surveys, rechecks and return. |
| Scout | Lookout assignment or flag expedition. Up to three unseen positions within 15 rings. Sight and other explorers' reservations affect choice. |
| Shipwright | Boat production or shipyard shore choice, checks for a launch, paid hull, claim and walk. `campaign/shipyard.rs` rechecks the route on delivery. |
| Private, PrivateFirstClass, Sergeant, Officer, General | Rank, reserve and military controls precede dispatch. Reinforcements follow land roads. Sorties, sieges, fights, occupation and evacuation have separate targets, limits and occupancy checks. |
| Carpenter, Miller, Baker, Butcher, Brewer, PigBreeder, DonkeyBreeder, Founder, Minter, Metalworker, Armorer | Sawmill, mill, bakery, slaughterhouse, brewery, livestock, smelter, mint, metalworks and armory. They use the common source and road approach, indoor scripts, output and return paths. Donkey breeding is distinct from assigning a donkey. |

### Shared subsystems and negative results

* **Roads and warehouses.** `roads/index.rs` maintains dense graph slots
  and separate connectivity for walking, planned and staffed waterways.
  `roads/routing.rs` still expands by cost and recycled discovery slot.
  `stores.rs`, `management.rs` and `industry/inputs.rs` check stock,
  worker conversion, local alternatives, imports, policy and gate state.
  A door can be busy even after its source won the route search.
  `industry::destination` still scores the first ten eligible destinations.
  Supplier ties still use the persistent flag ID.
* **Physical delivery.** `travel::service` probes the endpoints of its
  assigned segment, uses the current transport order, honors existing
  claims and can exchange cargo at full flags. The midpoint shortcut
  compares the actual current node with the current segment. A moving or
  displaced carrier still resolves its real offset. No new polling cadence
  or approximate congestion cache was introduced.
* **Disconnection.** `recovery.rs` handles cuts, interrupted recruitment,
  unassigned goods, depot refusal, overflow, stranded boats and shelter.
  The existing revision and retry checks remain. Multiple possible rescue
  flags still share an ordered traversal. Unbounded recovery must be able
  to find a distant depot. A long successful rescue is not an error.
* **Expeditions and the army.** `campaign/field.rs` uses a multi-goal
  search for specialists. `army.rs`, `army/combat.rs` and the siege and
  occupation modules use roads, separate field edge rules, ordered combat
  positions and live occupation checks. Applying ordinary worker component
  exclusions to every military step would be unsound.
* **Maritime transport.** The carrier service for a short water road is
  independent of `campaign/ships/navigation.rs` sea components, dock
  filtering and the ship FIFO. Freight, trade, port staging and expeditions
  also query land-side workers, stock, costs and manifests. The land
  component cannot answer a vessel's course request.
* **Computer settlements.** Ordinary opponent jobs use the same logistics.
  `campaign/computer.rs` separately scores nearby sites, tries a multi-source
  road from eligible flags and validates on a trial topology. Its road
  search can clone candidate paths and the trial can clone state. This is
  a distinct planning cost. The 240-tick reconsideration, trials, choices
  and ordering are unchanged.

## Optimizations and safety boundaries

1. **Use only the site facts requested.** Walking skips flag spacing,
   entrance, slope and house-size evaluation. A matching static label can
   answer permanent terrain exclusion. Object, flag, mark and footprint
   checks remain live. A border can limit building while allowing passage.
   The planting predicate shares the full site's neighbor test, occupancy,
   fertility and road exclusions. Wildlife, shipwrights and off-road
   replanning use the narrow query. Indoor idle workers avoid looking up a
   workplace and gate solely to do nothing.
2. **Apply the component proof to the right endpoint.** The six-neighbor
   graph wraps both axes. It ignores removable obstacles. A long outdoor
   trail needs a passable approach to its selected target, with exceptions
   for a zero-length or direct step. A surveying specialist must enter the
   target itself. Remove only provably impossible goals from the survey
   queue's stopping condition. Keep ordered filtering, live edge tests,
   temporary occupancy, the existing bounds and the parent chain.
   An excluded start cannot prove disconnection. Triangle edits clear the
   labels and a changed ground table bypasses them. Objects and road
   edits cannot create a path through permanently excluded terrain.
3. **Prove absence cheaply for hunters.** In sparse populations inspect up
   to one search radius worth of species records. Reject only after
   exhausting the live index without any huntable species. An incomplete
   probe, a larger index or a possible prey animal always uses the complete
   original ring search. The probe neither reserves an animal nor draws
   from the RNG. It retains no negative result across movement or spawning.
4. **Avoid unused freight paths.** When the backward search settles the
   sender, its parent already identifies the first road. Return that road
   and the exact cost, including the zero-step case. Staffed reachability
   checks can stop there as well. This removes the flags and roads result
   vectors from these requests. Preserve the heap, cost ceiling, water
   checks, tie order, live loads and all public full-route queries.
5. **Leave the production pulse in place.** The native order uses
   `(frame + 2) % 48 == 0`. It can coincide with transfers, input matching,
   growth checks and multiple outdoor attempts. The original slot 7
   reproducer has its production pulse at absolute tick 45 modulo 48.
   This phase is a property of that replay. Existing input wakeups,
   productivity accounting, work steps and retry gates remain unchanged.

A repeated endpoint pair alone never establishes that an old answer is
still valid. A different tool, claim, cargo, troop, flag slot, boatman or
road load can change the outcome. The dense terrain FIFO and road heap
already reuse scratch. Further negative caching, persistent resource
indices, arbitrary search limits and redistributing work across ticks were
not justified by the evidence.

## Rendering and presentation

The small sharp buffer fits the original desk. Full HD Automatic also
uses the proportional compositor. The windows case opens Main and Goods
over the same economy, camera and paletted terrain as medium. Neither
window requires rebuilding the same opaque frame and fixed buttons on
every repaint.

* Each Main, Goods, Tools or Military window keeps its own indexed
  background and controls. The key includes view, location, dimensions,
  page, stack focus, hover, press and passive state. Replacing the art
  clears these layers. Folding bypasses them. Other windows use the
  original paint path. On a hit, copy the rows and mark their coverage
  before drawing live values, bars, tips and the hand. Window obscuration
  still follows the desktop stack. The existing 32-pixel block compositor
  still maps the reference layer to the game buffer.
* Resolve the road slot once per node when painting the map. Leave
  direction shifts, static roads and the dynamic overlay in the same
  order. The CPU and GL presenters use the same indexed scene.
* The synchronized fullscreen client previously waited at the beginning
  of the frame, leaving polling, simulation and paint after that wait.
  A late wakeup or a slow paint could then miss a swap. Move the software
  deadline to the point just before GL submission. This lets drawing use
  the remaining interval. Keep the bounded three-interval lead to absorb
  early returns, the driver swap interval, the cap for nonblocking swaps,
  and the reset after a stall. A drain without a submission still waits.
  Windowed presentation and the CPU fallback keep their original clock.
  No spin loop was added. The simulation keeps all elapsed time.

An isolated pilot held the old renderer fixed, measuring 1× and 16× with
300 intervals each at 854 × 480. The pre-poll control recorded 12 of 600
intervals over 25 ms and a 20.28 ms p95. Two submission-gated runs recorded
11 of 1,200 and a 19.72 ms p95. A control overlapping compilation was
excluded. These short trials informed the choice of placement. The
full measurements below include the rendering changes too. Input is
sampled earlier relative to a blocked submission. End-to-end input latency
and physical scanout require separate measurement.

### Memory and allocation costs

* Main holds 190 × 238 bytes and Goods holds 226 × 256, or 103,076 bytes
  together. Tools adds 166 × 432 and Military 168 × 298. The four views
  together retain 224,852 pixel bytes plus keys and allocator overhead.
  One vector per open eligible view is reused when its state changes.
  There is no separate scaled copy at Full HD.
* The existing walk index uses four bytes per node plus the rule
  signature, or 64 KiB of labels for 128 × 128 and 256 KiB for 256 × 256.
  Its temporary flood stack is released after preparation. In the terrain
  workspace the predecessor array uses one optional direction per node
  plus FIFO storage. The new queries reuse the existing index.
* A successful nonempty freight or reservation path previously materialized
  two result vectors. The new return value has a cost and optional road,
  with no heap allocation for either result. The reusable frontier and
  candidate vectors remain. The [allocation check](#allocation-check)
  measures the effect on allocator calls. Peak resident memory in the
  matrix includes the game, driver and test harness.
* The test profiler keeps a set of distinct formatted keys for each
  role and query kind and has its own costs. Both the profiler and those
  sets are compiled out of the release game. Never use its peak memory
  as player memory.

## How to read the measurements

Build the library tests in release mode. Use the German installation and
private **copies** of the saves described in [Verify](../README.md#verify).
The control for this report is the working tree at the end of the earlier
[frame-pacing pass](M015_5_FRAME_PACING.md), before this audit. Preserve
each executable separately when comparing builds. No branch or intermediate
commit is required. Search comparisons use that control with the same
test-only counters backported. The physical control and the ordinary
release-library timings have no search tracing enabled.

```sh
cargo test --release --locked --lib --no-run
# Set exe to the printed library test executable.
for test in roman_iv_input_trace roman_iv_waterway_trace roman_iv_siege_trace \
            linked_mills dense_carriers supplier_grid congestion_soak
do
  S2_SEARCH_AUDIT=1 S2_PROFILE=1 "$exe" --include-ignored \
    --test-threads=1 --nocapture "$test"
done
for test in dense_carriers supplier_grid congestion_soak linked_mills repeated_freight_cuts
do
  S2_LARGE_SOAK=1 "$exe" --include-ignored --test-threads=1 --nocapture "$test"
done
S2_FREE_TICKS=100000 "$exe" --ignored --nocapture free_settlements_resume_and_develop
```

`S2_SEARCH_AUDIT=1` prints one `SEARCH` record per test thread, search
kind and job. The columns after those labels are calls, successes, early
failures, repeated keys, total and maximum visits, total and maximum
thread CPU nanoseconds. The CSV also computes failures and mean visits.
A visit means a position evaluated during a ring search, a node removed
from a traversal queue, a settled flag in a road scan or a planning
candidate. A successful selection need not lead to a successful path.
A successful multi-goal survey has at least one reachable requested goal.
Zero-visit failures include ineligible suppliers and invalid endpoints
as well as proven disconnections. A species probe can inspect animal
records without visiting map nodes.

The role follows the active job or recruitment request. Unattributed
work, including much of military routing and shared ware movement, is
reported as `shared`. One person may trigger several queries. Equivalent
keys mean the same kind, role and recorded origin, pair or target list
earlier in that test. Keys do not include every live condition or owner.
Twin replays also repeat queries. These counts flag possible reuse.
They cannot establish cache safety.

`S2_PROFILE=1` gives inclusive phase elapsed times. Search CPU uses
the thread clock and excludes final key insertion. Timing calls still
cost time, especially on cheap failures. Avoid summing nested scopes.
Plain release replay costs below provide a separate check on savings.

## Profession and subsystem results

The [raw search measurements](M015_5_AUDIT_SEARCH.csv) include individual
test names, successful and failed counts, repeated requests, rejections,
means and maxima for each job and search kind. The [phase measurements](M015_5_AUDIT_PHASES.csv)
are inclusive elapsed microseconds. The order in each comparison is
before 1, after 1, after 2, before 2. Compare per-run counts, mean CPU
totals over two runs and the largest individual CPU duration across
the two. An arrow in a count column gives both values when different.

### Profession coverage

The roles runs use the same 262 tests per build. To reproduce them pass
each row of filters once to the test executable with both profile flags,
`--include-ignored --test-threads=1 --nocapture`. Exclude the new synthetic
cases measured separately and the two earlier outdoor path oracle tests
from these totals. To match the corpus, use `--skip` with each of
`outdoor_selection_keeps`, `growth_and_passage`,
`simultaneous_disconnected_trails`, `survey_on_opposite`,
`outdoor_trails_match_fifo` and `outdoor_walk_regions_reject`.

| Suite | Filters | Tests |
|---|---|---:|
| Buildings | `logistics::tests::buildings::` and `logistics::tests::economy::` | 101 |
| Army | `logistics::campaign::army::` excluding `roman_iv_siege_trace` and `siege_volley_cost` | 61 |
| Fleet | `logistics::campaign::ships::` and `logistics::campaign::shipyard::` | 73 |
| AI | `free_settlements_resume_and_develop` at default duration | 1 |
| Movement | `logistics::campaign::field::`, `logistics::tests::dispatch::` and `logistics::tests::waterways::` excluding `roman_iv_waterway_trace` | 26 |

The table includes recruitment as well as duty-specific work. For a
farmer with only two recorded requests here, use the separate field
fixtures to examine selection failures. Do not rank such small samples
as a representative economy. The planning-only AI counters were added
after the control capture and are excluded from paired totals.

| Job | Calls | Hits | Failures | Early | Repeats | Visits | Largest | Before ms | After ms | Worst before µs | Worst after µs |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Helper | 2668 | 942 | 1726 | 1724 | 2293 | 11648 | 428 | 13.869 | 11.812 | 227.3 | 187.2 |
| Woodcutter | 177 | 156 | 21 | 11 | 82 | 13323 | 337 | 4.422 | 3.02 | 208.4 | 118.1 |
| Fisher | 8 | 6 | 2 | 1 | 2 | 474 | 216 | 0.07 | 0.055 | 26.1 | 18.6 |
| Forester | 137 | 136 | 1 | 1 | 51 | 4291 | 112 | 2.86 | 2.074 | 127.2 | 79.2 |
| Carpenter | 521 | 37 | 484 | 484 | 502 | 101 | 15 | 1.487 | 1.495 | 26.5 | 39.6 |
| Stonemason | 104 | 99 | 5 | 1 | 63 | 7698 | 222 | 2.124 | 1.636 | 155.4 | 132.5 |
| Hunter | 415 | 34 | 381 | 1 → 381 | 398 | 547765 → 21085 | 1386 → 969 | 23.062 | 2.866 | 359.3 | 182.6 |
| Farmer | 2 | 1 | 1 | 1 | 1 | 2 | 2 | 0.008 | 0.004 | 9.0 | 2.3 |
| Miller | 23 | 22 | 1 | 1 | 5 | 51 | 3 | 0.13 | 0.083 | 33.3 | 15.7 |
| Baker | 32 | 26 | 6 | 6 | 17 | 3528 | 474 | 1.305 | 0.813 | 177.8 | 128.0 |
| Butcher | 2 | 1 | 1 | 1 | 1 | 2 | 2 | 0.004 | 0.004 | 2.1 | 2.2 |
| Miner | 294 | 37 | 257 | 253 | 280 | 254 | 19 | 0.953 | 0.802 | 57.3 | 90.3 |
| Brewer | 13 | 12 | 1 | 1 | 1 | 28 | 3 | 0.054 | 0.052 | 14.1 | 10.8 |
| PigBreeder | 2 | 1 | 1 | 1 | 1 | 2 | 2 | 0.015 | 0.004 | 14.0 | 2.3 |
| DonkeyBreeder | 4 | 3 | 1 | 1 | 1 | 6 | 2 | 0.017 | 0.008 | 11.4 | 2.3 |
| Founder | 53 | 26 | 27 | 27 | 36 | 84 | 15 | 0.255 | 0.139 | 76.0 | 28.2 |
| Minter | 8 | 7 | 1 | 1 | 1 | 14 | 2 | 0.043 | 0.018 | 17.0 | 4.0 |
| Metalworker | 6 | 5 | 1 | 1 | 1 | 10 | 2 | 0.025 | 0.026 | 7.7 | 14.2 |
| Armorer | 7 | 6 | 1 | 1 | 1 | 14 | 3 | 0.026 | 0.019 | 9.8 | 11.9 |
| Builder | 14429 | 731 | 13698 | 13698 | 14041 | 11077 | 5137 | 38.626 | 42.736 | 1244.6 | 698.6 |
| Leveler | 152 | 151 | 1 | 1 | 118 | 408 | 9 | 0.493 | 0.43 | 28.7 | 24.8 |
| Geologist | 358 | 352 | 6 | 5 | 211 | 8283 | 124 | 9.252 | 9.225 | 247.4 | 197.5 |
| Private | 2023 | 835 | 1188 | 1188 | 1930 | 3869 | 204 | 6.584 | 5.731 | 120.3 | 191.6 |
| PrivateFirstClass | 15 | 10 | 5 | 5 | 6 | 900 | 319 | 0.404 | 0.193 | 163.7 | 73.1 |
| Sergeant | 22 | 15 | 7 | 7 | 12 | 1415 | 300 | 0.781 | 0.286 | 183.8 | 80.4 |
| Officer | 17 | 12 | 5 | 5 | 7 | 982 | 348 | 0.414 | 0.232 | 174.3 | 73.1 |
| General | 2949 | 2926 | 23 | 23 | 2827 | 41192 | 1098 | 9.742 | 9.253 | 530.4 | 156.3 |
| Scout | 259 | 257 | 2 | 2 | 193 | 38949 | 1001 | 34.839 | 36.334 | 1391.2 | 1476.2 |
| Shipwright | 429 | 207 | 222 | 222 | 376 | 7137 | 85 | 3.304 | 2.866 | 65.0 | 112.7 |
| Donkey | 9 | 7 | 2 | 2 | 3 | 13 | 5 | 0.034 | 0.028 | 12.0 | 8.9 |
| shared | 69971 | 34200 | 35771 | 35480 | 68823 → 68822 | 961516 | 3616 | 278.018 | 295.252 | 1340.4 | 1185.0 |

The hunter avoided 380 exhaustive empty-prey searches across two tests.
That saved 526,680 position checks, exactly 380 × 1,386. Other
professions retained their visit counts. A waterway test asks for the
last road twice using the full-route oracle. Those two successful calls
move from the freight label to the generic planned-route counter, with
six visits in either case. This changes one repeated-key classification
in shared work. The oracle still requires a staffed boatman. These are
the only non-timing differences in the common role counters.

### Paired workloads

The following totals combine the seven individual test filters from
the first command loop. These include twin replays where the scenario
uses them. Detailed results by profession and workload are in the raw
table. Search volumes should not be extrapolated from the small-town
roles suite to the large saves.

| Query | Calls | Hits | Failures | Early | Repeats | Visits | Largest | Before ms | After ms | Worst before µs | Worst after µs |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| customer | 5037 | 5037 | 0 | 0 | 4847 | 569082 | 173 | 246.681 | 231.274 | 351.0 | 390.4 |
| extract | 1402 | 1400 | 2 | 0 | 1351 | 3974 | 19 | 4.446 | 4.158 | 41.6 | 41.6 |
| freight | 55861 | 55857 | 4 | 4 | 52053 | 1972967 | 173 | 1080.683 | 928.457 | 393.6 | 319.9 |
| planned | 128 | 128 | 0 | 0 | 64 | 8054 | 64 | 3.109 | 2.249 | 93.9 | 34.9 |
| reservation | 39 | 39 | 0 | 0 | 10 | 2029 | 173 | 2.712 | 2.747 | 254.5 | 417.7 |
| resource | 6792 | 3968 | 2824 | 0 | 6687 | 628266 | 216 | 230.683 | 178.116 | 705.2 | 325.3 |
| staff | 28132 | 702 | 27430 | 27430 | 27673 | 17055 | 134 | 89.27 | 84.91 | 227.6 | 145.0 |
| supply | 7688 | 2302 | 5386 | 5386 | 7300 | 109434 | 173 | 73.627 | 68.362 | 345.6 | 384.3 |
| survey | 100 | 100 | 0 | 0 | 50 | 20394 | 988 | 20.525 | 17.447 | 1442.7 | 1052.2 |
| trail | 7410 | 6106 | 1304 | 1304 | 5877 | 276438 | 1677 | 216.936 | 151.146 | 1373.7 | 1044.3 |
| walk | 2567 | 2471 | 96 | 96 | 1516 | 67200 | 136 | 23.275 | 23.639 | 168.0 | 265.5 |

The seven workloads made 115,156 requests, with 78,110 successes,
37,046 failures, 34,220 zero-visit failures and 3,674,893 visits in
**each** paired run. There were 107,428 repeated keys. Job, result,
visits and peak visits agreed per test, not just in aggregate. The
hunter change is exercised by the roles suite. The survey rejection is
exercised by the separated-shores regression.

Freight was the largest measured query cost. It accounted for 1,972,967
settled flags, with 55,857 successes and four rejections. Mean search
CPU fell from 1,080.7 to 928.5 ms. The high success rate is why it helps
to avoid constructing the discarded route suffix. Customer scoring
visited 569,082 flags. In contrast, 27,430 unsuccessful worker-source
requests and 5,386 unsuccessful ware-source requests never entered the
priority queue. They still check eligibility. A repeated request does
not imply a repeated full traversal.

These are the roles active in the seven workloads, ordered by search CPU
in the first control. Shared work remains in the subsystem table. The
262-test suite above covers occupations absent from these runs.

| Job | Calls | Failed | Early | Repeats | Visits | Mean | Largest | Before ms | After ms |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Farmer | 6566 | 1740 | 624 | 5887 | 162046 | 24.68 | 226 | 149.93 | 108.431 |
| Woodcutter | 3298 | 1696 | 0 | 2848 | 360052 | 109.17 | 248 | 116.291 | 94.618 |
| Forester | 1530 | 0 | 0 | 1180 | 91154 | 59.58 | 203 | 104.082 | 61.424 |
| Fisher | 6350 | 4440 | 4428 | 6224 | 253258 | 39.88 | 250 | 70.024 | 60.641 |
| Private | 11346 | 11250 | 11250 | 11305 | 1168 | 0.1 | 53 | 36.761 | 35.034 |
| Donkey | 10338 | 9310 | 9310 | 10117 | 25170 | 2.43 | 93 | 33.287 | 32.794 |
| Stonemason | 2090 | 1872 | 1872 | 2059 | 18522 | 8.86 | 188 | 16.519 | 12.568 |
| Scout | 64 | 0 | 0 | 43 | 16764 | 261.94 | 988 | 16.631 | 14.008 |
| Helper | 2289 | 0 | 0 | 1484 | 33726 | 14.73 | 73 | 11.973 | 11.908 |
| General | 1250 | 1250 | 1250 | 1249 | 0 | 0.0 | 0 | 8.357 | 7.638 |
| Builder | 435 | 0 | 0 | 187 | 16143 | 37.11 | 134 | 4.412 | 4.55 |
| Geologist | 96 | 0 | 0 | 61 | 3750 | 39.06 | 122 | 4.174 | 3.563 |
| Miller | 160 | 0 | 0 | 8 | 5042 | 31.51 | 64 | 1.336 | 1.488 |
| Miner | 298 | 2 | 0 | 277 | 1528 | 5.13 | 19 | 0.934 | 0.908 |

Farmers, woodcutters and foresters took the most identifiable worker
search CPU before the changes. Woodcutters visited the most positions.
The private and donkey roles often repeated requests for which no
source was eligible. A stock change, newly available gate or deployed
boatman can make another attempt meaningful. In the siege twins 900 of
914 fisher trails still failed before expansion. The 14 remaining
requests cost just 236 queue removals. The earlier component fix already
benefited both builds.

The largest individual request in the paired common counters was a
survey in the control at 1.443 ms, and a survey in the update at
1.052 ms. An important separate observation is opponent planning.
Across the private twins in each new run, 154 of 168 site scans and
36 of 38 planning road searches failed. The former still evaluated
45,360 candidates per pass and the latter visited 20,992 nodes. The
largest individual road search cost 4.834 ms, considerably more than
any ordinary freight query. Mean totals were 175.4 ms for sites and
81.0 ms for roads. These counters have no matched control. They identify
a possible future hotspot without changing AI behavior or scheduling.
In particular, suppressing failed plans until the road graph changes
would ignore changes to land, territory, available stock or goals.

The inclusive phase timers show the distinction between the regular
actor loop and production. Values below are mean elapsed milliseconds
per traced run. The two traces in each save test advance together,
including both computer settlements.

| Workload | Workers before | Workers after | Production before | Production after |
|---|---:|---:|---:|---:|
| Slot 4 | 3,076.4 | 1,842.3 | 200.5 | 140.2 |
| Slot 6 | 2,096.4 | 1,287.0 | 130.9 | 91.6 |
| Slot 7 | 2,224.6 | 1,570.2 | 142.8 | 131.3 |
| Dense carriers | 1,447.5 | 1,152.1 | <0.1 | <0.1 |
| Linked mills, default duration | 429.4 | 354.1 | 3.1 | 3.0 |

Several small categories were slower or noisy. For example, shared
search CPU in the roles suite rose from 278.0 to 295.3 ms. No claim
of a speedup for every profession or for AI planning follows from the
aggregate. Remaining costs include local ring misses, multi-goal
traversals, trials over changing infrastructure and shared actor work.

## Uninstrumented comparisons

### Replay

For [release-library timings](M015_5_AUDIT_NATIVE.csv), the same external
runner took a thread-clock and a monotonic wall-time sample around each
step. Command scheduling and the final serialization are outside the
timed interval. A production tick is identified from the frame **after**
advancing. The true and false rows partition each run. Each pair of
totals shows the two runs of that build in milliseconds. The mean is
per step over both, and maximum is the worst individual CPU sample.
Final checksums use the entire encoded save at the indicated end tick.

| Slot | Production | Build | Steps/run | First total ms | Second total ms | Mean ms | Max ms | Final CRC32 |
|---|---|---|---:|---:|---:|---:|---:|---|
| 4 | true | before | 209 | 130.199 | 130.239 | 0.623 | 2.589 | 9c4a8c66 |
| 4 | true | after | 209 | 91.285 | 79.325 | 0.408 | 1.558 | 9c4a8c66 |
| 4 | false | before | 9791 | 2799.304 | 2613.649 | 0.276 | 9.322 | 9c4a8c66 |
| 4 | false | after | 9791 | 1715.661 | 1429.189 | 0.161 | 8.145 | 9c4a8c66 |
| 6 | true | before | 105 | 73.816 | 73.200 | 0.700 | 2.000 | f22f0e2f |
| 6 | true | after | 105 | 50.673 | 55.463 | 0.505 | 1.556 | f22f0e2f |
| 6 | false | before | 4895 | 1621.258 | 1629.012 | 0.332 | 11.565 | f22f0e2f |
| 6 | false | after | 4895 | 930.211 | 1055.314 | 0.203 | 9.166 | f22f0e2f |
| 7 | true | before | 104 | 88.994 | 85.501 | 0.839 | 2.269 | 2fc630b4 |
| 7 | true | after | 104 | 84.448 | 70.665 | 0.746 | 2.274 | 2fc630b4 |
| 7 | false | before | 4896 | 1754.801 | 1645.588 | 0.347 | 13.819 | 2fc630b4 |
| 7 | false | after | 4896 | 1347.774 | 1091.232 | 0.249 | 8.569 | 2fc630b4 |

Across the three saves, 20,000 replay steps used an average 6.323 s of
thread CPU before and 4.001 s after, a 36.7% reduction. The reductions
by slot were 41.6%, 38.4% and 27.4%. Both new runs used less total CPU
than either control. The 418 production ticks together fell from
291.0 to 215.9 ms, down 25.8%. Siege production alone fell 11.1%.
Other ticks fell 37.3% across the saves. The largest saving is therefore
outside the recurring production tick. The measurements combine all
simulation changes and do not assign each millisecond to one change.
There are two runs per build on a dynamically clocked laptop. Other maps
can give different results.

### Drawing

[Fixed-step draws](M015_5_AUDIT_HEADLESS.csv) use the ordinary release
library with no window, GL driver or host pacing wait. Advance by
16,666,667 ns at each frame, center the pointer and hold the palette
phase sequence fixed. Time only the draw call with the thread clock.
Run in the same before, after, after, before order. Each run contributes
480 measured frames at 1× and 480 at 16× per scene and size. This
separates the drawing cost of two windows from the simulation and swap.

| Size | Scene | Build | First mean ms | Second mean ms | Pooled mean ms | Median ms | p95 ms |
|---|---|---|---:|---:|---:|---:|---:|
| 854x480 | medium | before | 1.034 | 1.188 | 1.111 | 0.878 | 2.511 |
| 854x480 | medium | after | 0.973 | 1.057 | 1.015 | 0.784 | 2.376 |
| 854x480 | windows | before | 1.521 | 1.175 | 1.348 | 1.200 | 2.881 |
| 854x480 | windows | after | 1.064 | 1.187 | 1.126 | 0.855 | 2.623 |
| 1920x1080 | medium | before | 3.151 | 3.525 | 3.338 | 3.028 | 5.588 |
| 1920x1080 | medium | after | 3.005 | 3.348 | 3.176 | 2.845 | 5.339 |
| 1920x1080 | windows | before | 3.669 | 4.081 | 3.875 | 3.598 | 6.479 |
| 1920x1080 | windows | after | 3.738 | 3.898 | 3.818 | 3.643 | 6.178 |

With two panels open at 854 × 480 the mean fell 16.5% and the median
fell from 1.200 ms to 0.855 ms. The difference between the medium and
windows means fell from 0.237 ms to 0.111 ms. At 1920 × 1080 the windows
mean changed by only 1.5%, within the spread between runs. Its median
rose 0.045 ms and p95 fell 0.301 ms. Subtracting the medium mean gives
a slightly larger difference at Full HD. Do not infer a Full HD drawing
win from this sample. Compare the physical results separately.

### Allocation check

An external Rust `GlobalAlloc` wrapper delegated to `System` and counted
alloc, alloc_zeroed, realloc and requested bytes immediately around each
`Replay::step` or `draw_live_indexed` call. The single-thread runs excluded
installation loading, save encoding, GL submission and test setup.
Requested bytes include the new size of each reallocation. They measure
traffic, not peak memory or resident bytes. These runs are separate
from the CPU comparisons. See the [allocation samples](M015_5_AUDIT_ALLOCATIONS.csv).

| Slot | Steps | Allocations before | After | Reallocations before | After | Requested bytes before | After |
|---|---:|---:|---:|---:|---:|---:|---:|
| 4 | 10,000 | 421,519 | 398,927 | 41,926 | 12,194 | 75,723,181 | 73,233,389 |
| 6 | 5,000 | 237,110 | 223,348 | 29,656 | 9,214 | 44,260,620 | 42,424,388 |
| 7 | 5,000 | 275,459 | 261,445 | 31,249 | 8,993 | 53,574,579 | 51,492,731 |

The two panels added exactly two cold allocations and 103,076 requested
bytes. Counts and bytes over 240 warm frames at each of 1× and 16×
were identical to medium at 854 × 480. The main panel saving here is
repeated painting work. The rest of the scene still allocates.

## Regression and compatibility checks

### Deliberately difficult cases

[Targeted counters](M015_5_AUDIT_SYNTHETIC.csv) include test setup where
applicable. These runs exercise adverse cases. Use the paired suites for
performance comparisons.

* **Separated resources.** Equal continent bytes on two shores cannot
  prove access. Woodcutters, fishers, stonemasons and hunters each selected
  a resource eight times across the water. Each of the 32 trail requests
  correctly returned no path before a queue visit. The worker stayed
  home, the blockage remained a path failure and the RNG advanced exactly
  once per selection. Fully claimed farm and forester sites returned no
  field eight times each without consuming a selection draw. The hunting
  test also checks an empty population, ducks, the probe boundary, and
  huntable prey beyond that boundary. Existing production and depletion
  tests cover timber, stone, deposits, fish and wildlife.
* **Simultaneous demand.** 10,000 disconnected requests on a striped
  128 × 128 sheet all failed without expanding the queue. Interleaving
  10,000 reachable controls always returned the single east step. This
  isolates shared scratch reuse in a burst. The separate 10,000-worker
  trial uses real scheduled carriers.
* **Live changes.** Compare full site evaluation with the passage and
  planting predicates over water, mountain, meadow, seams and live edits.
  Compare outdoor walks with an independent FIFO including closed starts,
  closed targets, wraparound, changed ground rules and triangle edits.
  In the survey test, the unindexed mixed-goal search visited 1,888 nodes.
  With the index it visited 16, preserving the nearby path and empty
  start path. The unreachable-only request visited zero.
* **Freight and congestion.** A 16-flag grid supplies all ordered pairs at
  three loads. The cost and first hop agreed with the full backward search
  in all 768 cases including equal paths, zero steps and saturation.
  Both approaches found 528 routes and failed 240 times. The independent
  waterway tests check the last road, staffed crossings, land detours,
  deployment and demolition. The congestion run checks that cargo drains
  and specialists recover. No carrier gets to ignore a full flag.
* **Windows.** Cold, warm and forcibly cleared paints of all four eligible
  views match byte for byte, including coverage, through hover, press
  and release. A separate installed-art comparison hashes each full
  bilingual acceptance image. The 92 control and updated images matched
  individually. All captures stayed outside the tree.

### Long simulations

[Stress and economy measurements](M015_5_AUDIT_STRESS.csv) list the
outcomes separately from timings. The large-grid soaks overlapped other verification work.
Use their state for comparison. Their elapsed times include contention.
The 262-test group also exercises military attacks, reinforcements,
evacuations, ship transport, trade and settlement planning.
The three opponents on Der Ring ended at 58/55/61 buildings, 120/116/125
workers and 4/4/5 wares respectively in both 100,000-tick runs. Within
each build the free-game test checked restoration, 512 more command
results and full checkpoint equality.

For the three original saves, a separate runner linked each uninstrumented
release library. For each file in slot order, it rebuilt the native
mission from the map and original scenario, resumed the same file and
scheduled Continue at the next tick with sequence zero only while a
diary was present. A checkpoint is the length as a little-endian u64
followed by the entire encoded native save. Compare the concatenated
files byte for byte, covering worker routes, identities, stocks, claims,
military state, opponents and gameplay RNG. Derived graphics and search
scratch do not enter a save.

| Sampling | Slot 4 | Slot 6 | Slot 7 | Records | Bytes | SHA-256 on both builds |
|---|---:|---:|---:|---:|---:|---|
| At tick 45 modulo 48 plus final | 1,250 | 1,250 | 5,000 | 159 | 125,740,098 | `280e5fd5ea294cc40a043075c19f648f94f0c13ca4ef508479e5868ccda89b7e` |
| Every 5,000 steps | 10,000 | 5,000 | 100,000 | 23 | 18,548,729 | `117d98c9ae611d66be1b7ac7dc4c1214d6290970857a6e8a3c0759fcf421f983` |

This checks 182 serialized states across the two intervals, including
the final siege state at tick 212,386. It does not assert that every
intermediate transient in the two runs was observed. The isolated save
and metadata copies also compare equal to the original files.

The production pulse still shares a tick with transfers every 48 ticks.
The shared order remains movement, economic checks, production, then
transfers. The clock still advances simulation at 8 Hz and retains debt.
The captures include a siege firing at the original rate and the same
military outcome. The 100,000-tick congestion trial includes a restored
twin. All 10 additional maritime soak tests passed, including a
100,000-tick trading run with 9,600 ore, 4,080 coal and 480 boards.

| Scenario | Matched outcome |
|---|---|
| Slot 4, Roman IV | 10,000 ticks, 892 produced across the network, 29 iron, 414 dispatches, 1,306 deliveries, 337 full-flag ticks and the same 15 starts with 14 completed cycles. |
| Slot 6, Roman IV | 5,000 ticks, 9 checks, 28 carried and 22 no longer live in the trace. Waterway deployment and detour assertions pass. |
| Slot 7, Roman IV | 5,000 ticks, 31 delivered and fired, 31 impacts, one destroyed post, 21 casualties, 14 restores, no stones left in stock. |
| Supplier grid | 16 depots, 256 orders, CRC32 `1f1e9103`, 32 outdoor probes with 432 steps. |
| Dense carriers | 5,000 and 10,000 independent two-step segments, every cargo received at tick 33 with its identity and receiving slot checked. |
| Industrial grid | 100,000 ticks, 576 flags, all 100 mills built, 1,104 roads staffed, 1,211 peak workers, 8 exchanges, 1,299 deliveries, 429 flour stored, 56,607 route expansions and no final 2,400-tick stalls. |
| Repeated cuts | 44,010 ticks, 12 disturbance cycles, 15 cuts, peak 11 unassigned, 23 recovery deliveries, no pending or stalled deliveries at the end. Stalls existed during the disruption. |

### Isolating graphical equivalence

A temporary headless driver reused the matrix scenes with a centered
pointer, 16,666,667 ns per frame and palette phase `frame / 9`. It used
the same fixed siege camera for both builds. A first comparison differed
only at 1920 × 1080 in the 16× siege sample. At least one frame had one
tick of debt in the updated run and none in the control. Under contention
the 6 ms host budget can legitimately yield before the second or third
tick. The two comparison frames can therefore depict different times.

For the pixel oracle only, repeatedly invoke the existing pump until each
frame's due steps are complete. Verify matching frame number, absolute
tick and debt before accepting the pixel stream. All 1,296 indexed
frames then matched, including warmup. This spans three buffers, three
scenes, 1× and 16× and 72 frames per cell. The normal host budget remains
active in the physical measurements and the game. The pixel comparison
covers index bytes. Palette conversion and sharp, integer and stretch
scaling have a separate GL readback test.

| Logical frame | SHA-256 of concatenated indexed frames on both builds |
|---|---|
| 854 × 480 | `059f0b812e1f0443c07ad8c8151937ede57ff5df58b72546df73b40f404a6ca7` |
| 800 × 600 | `02e9e426b7a0e62f67606410183fe5035e4cf7c8b2e03feacb122d3e72ebc6c1` |
| 1920 × 1080 | `ef31f5b5dd5d552543e58924aa5d0ca1a71ff6e6fa9ac89511ddec74f594f431` |

## X270 fullscreen results

The `after` rows use the complete Full HD repeat. The `after_initial` rows
give the entire first Full HD pass, including the [interruption](#full-hd-interruption).
The debt table below uses the matching `before` and `after` runs.

Each matrix uses 3 buffers × 3 scenes × 5 speeds × 360 measured frames.
Every combination has 12 warmup frames and starts from its own restored
state. Use a visible, unobstructed client on the internal 1920 × 1080
60 Hz panel, AC power, German assets, Automatic interface and sharp
scaling. The driver identified as Mesa Intel HD Graphics 520 (SKL GT2).
Verify interval one was accepted and reject any fallback to CPU scaling.
Close builds, profiling jobs and other benchmarks before sampling.

```sh
out=$(mktemp -d)
for size in 854x480 800x600 1920x1080
do
  S2_PRESENT=gl S2_TIMING=1 S2_FRAMES=360 S2_TRACE_FRAMES=1 \
    S2_TRACE_CPU=1 S2_CASES=medium,windows,siege S2_RATES=1,2,4,8,16 \
    S2_BENCH_SIZE="$size" "$exe" --ignored --nocapture frame_matrix \
    > "$out/$size.log" 2>&1
done
```

Medium uses AKARTE07 at tick 30,000 with 29 workers. Windows adds the
two management windows. Siege uses the first airborne shot at tick
112,626 with 455 workers and opponents of 67 and 74. Each scene samples
1×, 2×, 4×, 8× and 16×. The table pools all five speeds for a scene.
The all row pools all three scenes. Pool individual intervals before
computing percentiles and lows. FPS is the reciprocal of mean elapsed
time. The 1% and 0.1% lows use the reciprocal of the mean of the slowest
corresponding fraction, rounded up to whole frames. At 360 intervals a
single outlier determines that cell's 0.1% low. Count strict threshold
crossings. A 16.67 ms threshold sits very close to nominal refresh.

[Matrices by speed](M015_5_AUDIT_MATRIX.csv) include tick costs, debt
and memory. [Frame samples](M015_5_AUDIT_FRAMES.csv) and
[tick samples](M015_5_AUDIT_TICKS.csv) preserve individual nanoseconds.
The first stage includes input polling, the second includes simulation
and UI. Draw measures indexed scene construction. Swap includes upload,
synchronization and any new software wait. CPU columns use the thread
clock, excluding sleep. CPU percentage measures main-thread scheduled
time relative to elapsed time. It excludes other threads and the GPU.
Debt is pending whole ticks at the end of the frame. The sum of debt
samples measures persistence, not the number of unique overdue ticks.
Elapsed time is retained by the existing accumulator.

| Build | Buffer | Scene | FPS | 1% | 0.1% | p50 ms | p95 ms | p99 ms | >16.67 | >25 | >33.33 | CPU % | Draw CPU ms | Peak debt |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| before | 854x480 | medium | 59.91 | 29.38 | 24.2 | 16.653 | 20.670 | 27.036 | 880 | 29 | 9 | 24.36 | 2.923 | 0 |
| before | 854x480 | windows | 59.99 | 31.65 | 20.75 | 16.665 | 19.964 | 25.371 | 884 | 19 | 6 | 26.18 | 3.287 | 0 |
| before | 854x480 | siege | 59.85 | 28.18 | 23.25 | 16.660 | 22.635 | 31.285 | 877 | 55 | 13 | 32.88 | 3.532 | 8 |
| before | 854x480 | all | 59.92 | 29.11 | 22.64 | 16.660 | 21.198 | 28.538 | 2641 | 103 | 28 | 27.81 | 3.247 | 8 |
| before | 800x600 | medium | 59.92 | 29.11 | 22.16 | 16.662 | 20.209 | 27.251 | 883 | 26 | 10 | 28.57 | 3.693 | 0 |
| before | 800x600 | windows | 59.67 | 26.64 | 16.71 | 16.653 | 21.005 | 28.466 | 859 | 38 | 12 | 31.31 | 4.214 | 0 |
| before | 800x600 | siege | 59.65 | 27.32 | 23.7 | 16.659 | 23.485 | 33.314 | 879 | 77 | 18 | 37.51 | 4.297 | 6 |
| before | 800x600 | all | 59.75 | 27.5 | 19.87 | 16.658 | 21.375 | 31.056 | 2621 | 141 | 40 | 32.47 | 4.068 | 6 |
| before | 1920x1080 | medium | 58.98 | 25.07 | 17.59 | 16.672 | 24.103 | 33.758 | 902 | 80 | 24 | 46.61 | 6.184 | 0 |
| before | 1920x1080 | windows | 58.26 | 20.53 | 16.16 | 16.648 | 25.500 | 40.765 | 867 | 96 | 44 | 50.78 | 6.847 | 0 |
| before | 1920x1080 | siege | 57.94 | 20.58 | 13.16 | 16.683 | 25.489 | 39.783 | 940 | 95 | 39 | 55.13 | 6.666 | 7 |
| before | 1920x1080 | all | 58.39 | 21.51 | 14.98 | 16.672 | 25.019 | 38.189 | 2709 | 271 | 107 | 50.87 | 6.566 | 7 |
| after | 854x480 | medium | 59.96 | 33.9 | 27.13 | 16.659 | 18.988 | 24.905 | 874 | 18 | 3 | 23.8 | 2.866 | 0 |
| after | 854x480 | windows | 60.01 | 37.13 | 30.05 | 16.657 | 18.798 | 23.043 | 885 | 12 | 0 | 24.46 | 2.805 | 0 |
| after | 854x480 | siege | 59.95 | 29.74 | 23.22 | 16.665 | 20.444 | 30.080 | 896 | 37 | 6 | 37.22 | 4.224 | 3 |
| after | 854x480 | all | 59.98 | 32.61 | 25.41 | 16.661 | 19.248 | 25.865 | 2655 | 67 | 9 | 28.5 | 3.298 | 3 |
| after | 800x600 | medium | 59.94 | 30.86 | 22.96 | 16.669 | 19.682 | 25.532 | 896 | 21 | 7 | 27.46 | 3.519 | 0 |
| after | 800x600 | windows | 59.95 | 29.69 | 20.58 | 16.671 | 19.032 | 26.672 | 903 | 24 | 8 | 34.28 | 4.463 | 0 |
| after | 800x600 | siege | 59.88 | 30.82 | 25.96 | 16.661 | 19.903 | 28.352 | 887 | 36 | 6 | 36.61 | 4.159 | 1 |
| after | 800x600 | all | 59.92 | 30.26 | 22.57 | 16.669 | 19.638 | 27.363 | 2686 | 81 | 21 | 32.78 | 4.047 | 1 |
| after | 1920x1080 | medium | 58.77 | 26.38 | 22.37 | 16.675 | 23.490 | 34.167 | 913 | 73 | 25 | 46.48 | 6.110 | 0 |
| after | 1920x1080 | windows | 59.86 | 28.35 | 24.84 | 16.645 | 21.835 | 31.728 | 850 | 49 | 12 | 54.46 | 7.289 | 0 |
| after | 1920x1080 | siege | 59.41 | 25.31 | 18.75 | 16.663 | 20.710 | 33.515 | 880 | 64 | 20 | 56.12 | 6.828 | 2 |
| after | 1920x1080 | all | 59.35 | 26.55 | 21.02 | 16.662 | 22.257 | 33.466 | 2643 | 186 | 57 | 52.33 | 6.742 | 2 |
| after_initial | 1920x1080 | medium | 59.11 | 23.8 | 17.34 | 16.681 | 21.408 | 34.237 | 910 | 47 | 20 | 43.07 | 5.138 | 0 |
| after_initial | 1920x1080 | windows | 22.3 | 0.89 | 0.49 | 16.671 | 25.713 | 1000.472 | 905 | 95 | 62 | 20.67 | 7.233 | 255 |
| after_initial | 1920x1080 | siege | 58.02 | 18.38 | 9.32 | 16.665 | 26.583 | 38.498 | 884 | 108 | 45 | 54.59 | 6.797 | 4 |
| after_initial | 1920x1080 | all | 37.97 | 1.04 | 0.74 | 16.670 | 24.391 | 58.626 | 2699 | 250 | 127 | 32.87 | 6.389 | 255 |

### Tick time and debt

The pulse column is p95 tick CPU time at absolute tick 45 modulo 48.
Tick mean, p95 and max refer to elapsed time. Debt frames count
intervals with pending ticks. Tick-frames sum the whole-tick debt
over those frames. End sums the remaining ticks across the independent
runs. RSS is the largest reported resident high-water value.

| Buffer | Build | Scene | Ticks | Mean ms | p95 ms | Max ms | CPU ms | Pulse ms | Peak debt | Debt frames | Tick-frames | End | RSS KiB |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 854x480 | before | windows | 1483 | 0.046 | 0.111 | 1.120 | 0.049 | 0.422 | 0 | 0 | 0 | 0 | 185052 |
| 854x480 | before | siege | 1489 | 1.407 | 3.307 | 13.401 | 1.196 | 4.835 | 8 | 18 | 35 | 0 | 192456 |
| 854x480 | before | all | 4454 | 0.502 | 2.147 | 13.401 | 0.433 | 3.257 | 8 | 18 | 35 | 0 | 192456 |
| 854x480 | after | windows | 1481 | 0.040 | 0.095 | 1.197 | 0.043 | 0.372 | 0 | 0 | 0 | 0 | 184152 |
| 854x480 | after | siege | 1483 | 1.166 | 2.564 | 14.628 | 1.051 | 4.152 | 3 | 13 | 20 | 0 | 192356 |
| 854x480 | after | all | 4446 | 0.418 | 1.686 | 14.628 | 0.381 | 3.384 | 3 | 13 | 20 | 0 | 192356 |
| 800x600 | before | windows | 1498 | 0.054 | 0.127 | 1.931 | 0.052 | 0.330 | 0 | 0 | 0 | 0 | 184728 |
| 800x600 | before | siege | 1501 | 1.468 | 3.286 | 9.488 | 1.290 | 3.543 | 6 | 33 | 86 | 0 | 193180 |
| 800x600 | before | all | 4483 | 0.526 | 2.141 | 9.488 | 0.466 | 3.198 | 6 | 33 | 86 | 0 | 193180 |
| 800x600 | after | windows | 1482 | 0.052 | 0.114 | 2.549 | 0.051 | 0.288 | 0 | 0 | 0 | 0 | 184976 |
| 800x600 | after | siege | 1485 | 0.967 | 2.096 | 12.910 | 0.882 | 3.321 | 1 | 1 | 1 | 0 | 193176 |
| 800x600 | after | all | 4449 | 0.353 | 1.519 | 12.910 | 0.325 | 2.099 | 1 | 1 | 1 | 0 | 193176 |
| 1920x1080 | before | windows | 1528 | 0.050 | 0.122 | 1.754 | 0.047 | 0.265 | 0 | 0 | 0 | 0 | 198396 |
| 1920x1080 | before | siege | 1528 | 1.603 | 3.541 | 19.161 | 1.317 | 5.302 | 7 | 21 | 43 | 0 | 205388 |
| 1920x1080 | before | all | 4548 | 0.572 | 2.216 | 19.161 | 0.476 | 3.241 | 7 | 21 | 43 | 0 | 205388 |
| 1920x1080 | after | windows | 1483 | 0.042 | 0.100 | 1.370 | 0.046 | 0.240 | 0 | 0 | 0 | 0 | 198852 |
| 1920x1080 | after | siege | 1495 | 1.196 | 2.255 | 9.188 | 1.095 | 5.048 | 2 | 3 | 4 | 0 | 205492 |
| 1920x1080 | after | all | 4470 | 0.428 | 1.627 | 9.188 | 0.396 | 2.723 | 2 | 3 | 4 | 0 | 205492 |

### What caused the slow frames

* **854 × 480 with windows.** The median wait and input poll fell from
  7.14 to 0.51 ms. The median time in submission rose from 5.69 to
  12.77 ms because the wait moved there. Pooled draw CPU fell from
  3.287 to 2.805 ms and main-thread use fell from 26.18% to 24.46%.
  Of 1,800 frames per build, 19 then 12 exceeded 25 ms. Each pass had
  only one such frame crossing a production tick. None used more than
  16.67 ms of measured step, draw and submit CPU combined. The remaining
  slow frames spent a median 17.60 ms before starting simulation and
  drawing, even with no software sleep before polling. The trace cannot
  separate time inside the X11 poll from time descheduled. The maximum
  fell from 53.59 to 33.28 ms. Across **all** scenes CPU rose from
  27.81% to 28.50%.
* **800 × 600.** Window p95 improved by 1.97 ms and the count over
  25 ms fell from 38 to 24. Window CPU rose from 31.31% to 34.28%.
  All-scene CPU rose 0.31 percentage points. Neither the simulation
  savings nor the panel cache guarantees a reduction in total client
  CPU use on a live desktop.
* **Full HD.** Comparing the control with the full repeat, p95 fell
  from 25.019 to 22.257 ms and FPS rose from 58.39 to 59.35 across all
  scenes. This is also below the previous follow-up's 23.20 ms p95.
  The older, shorter measurement is context only. Windows p95 fell
  from 25.500 to 21.835 ms. All-scene main-thread use rose from 50.87%
  to 52.33% and window CPU from 50.78% to 54.46%. Of the 49 slow window
  frames in the repeat, 34 exceeded a refresh of measured CPU. Large
  repaints remain expensive.
* **Tick spikes.** The peak outstanding ticks across the three ordinary
  matrices fell from 8/6/7 to 3/1/2 respectively. Every case ended with
  zero whole ticks outstanding. At 854 × 480 the p95 production tick CPU
  rose from 3.257 to 3.384 ms even as overall p95 tick elapsed time fell.
  Full HD production p95 fell from 3.241 to 2.723 ms. Peak elapsed tick
  times at both smaller resolutions could still be higher in the update.

### Full HD interruption

The initial updated Full HD pass is retained as `after_initial` in the
matrix and raw files. In the 16× windows cell, frames 165–214 took
51.483 seconds in total. The first stalled in the poll. The second spent
3.050 seconds submitting, followed by roughly one submission per second.
Of the 51.483 seconds, 49.897 were inside submission, which took only
0.105 seconds of thread CPU. The normal pacing clock cannot request
a sleep this long. The largest tick in that cell took 1.510 ms.
The simulation accumulated 255 ticks of debt at peak, advanced 7,253
ticks over the whole cell and caught up before it ended. The first
Full HD pass therefore averaged only 37.97 FPS.

No corresponding GPU reset, suspend or power event was found in the
available system logs. The original focus and visibility state during
the interruption is unknown. The trace localizes the long waits to
submission but does not establish their cause. The complete **15-cell** Full HD
sequence was rerun on the same display. This repeat is labeled `after`.
No frames were trimmed from either sequence. Periodic focus checks
during the repeat observed the benchmark active. Neither the repeat nor
the alternating comparisons reproduced the second-long waits.
[Further investigation is deferred pending reproduction](KNOWN_ISSUES.md#intermittent-fullscreen-opengl-stalls).
If the waits recur, collect display presentation timestamps and window
visibility transitions alongside the host trace. Separate the pacing
wait, GL upload and buffer swap in the next trace before changing the
limiter or attributing the stall to the driver.

### Alternating management-window check

Repeat only windows in control, updated, updated, control order at 1×
and 16×, 600 measured frames per speed and size, still on AC and the
Intel display. Each paired row combines 2,400 intervals per build and
size. [Focused traces](M015_5_AUDIT_FOCUSED.csv) label the control
`focusB1` and `focusB2`, and the update `focusA1` and `focusA2`.
The same file includes the initial pacing pilots, labeled `gate0b`
for the pre-poll control, `gate8` for up to 8 ms of early drawing
and `gate17` for the whole interval. Pilot frames are excluded below.

| Buffer | Run | Frames | FPS | 1% | 0.1% | p50 ms | p95 ms | p99 ms | Max ms | >16.67 | >25 | >33.33 | Step CPU ms | Draw CPU ms | Swap CPU ms | Peak debt |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 854x480 | focusB1 | 1200 | 59.95 | 34.38 | 29.03 | 16.657 | 20.09 | 23.359 | 34.66 | 584 | 10 | 3 | 0.055 | 3.265 | 0.762 | 0 |
| 854x480 | focusA1 | 1200 | 60.06 | 35.71 | 26.35 | 16.67 | 18.992 | 23.135 | 39.26 | 601 | 7 | 3 | 0.08 | 3.688 | 0.892 | 0 |
| 854x480 | focusA2 | 1200 | 59.96 | 35.84 | 28.25 | 16.675 | 19.565 | 23.499 | 35.494 | 602 | 9 | 2 | 0.058 | 2.921 | 0.847 | 0 |
| 854x480 | focusB2 | 1200 | 59.98 | 31.5 | 27.13 | 16.657 | 21.205 | 27.844 | 37.736 | 587 | 24 | 5 | 0.102 | 3.917 | 0.72 | 0 |
| 854x480 | focusB | 2400 | 59.97 | 32.37 | 27.66 | 16.657 | 20.522 | 26.819 | 37.736 | 1171 | 34 | 8 | 0.079 | 3.591 | 0.741 | 0 |
| 854x480 | focusA | 2400 | 60.01 | 35.77 | 26.93 | 16.671 | 19.215 | 23.403 | 39.26 | 1203 | 16 | 5 | 0.069 | 3.305 | 0.87 | 0 |
| 1920x1080 | focusB1 | 1200 | 59.66 | 28.74 | 23.34 | 16.648 | 23.289 | 31.643 | 44.609 | 570 | 47 | 6 | 0.079 | 7.219 | 1.59 | 0 |
| 1920x1080 | focusA1 | 1200 | 59.49 | 26.45 | 22.97 | 16.653 | 22.38 | 33.245 | 45.579 | 584 | 44 | 12 | 0.063 | 7.065 | 1.601 | 0 |
| 1920x1080 | focusA2 | 1200 | 59.74 | 29.79 | 25.45 | 16.661 | 20.396 | 29.32 | 40.105 | 582 | 30 | 5 | 0.066 | 7.106 | 1.5 | 0 |
| 1920x1080 | focusB2 | 1200 | 59.81 | 27.55 | 23.92 | 16.652 | 22.939 | 32.791 | 45.378 | 575 | 42 | 10 | 0.081 | 7.548 | 1.579 | 0 |
| 1920x1080 | focusB | 2400 | 59.74 | 28.1 | 22.89 | 16.65 | 23.239 | 31.79 | 45.378 | 1145 | 89 | 16 | 0.08 | 7.383 | 1.585 | 0 |
| 1920x1080 | focusA | 2400 | 59.62 | 27.62 | 23.34 | 16.659 | 21.545 | 31.867 | 45.579 | 1166 | 74 | 17 | 0.065 | 7.086 | 1.55 | 0 |

At 854 × 480 the alternating comparison shows a 53% reduction in
frames over 25 ms, with better p95, p99 and 1% lows. Both pairs
individually reduced the count over 25 ms. Five intervals still exceeded
33.33 ms. The single worst interval rose from 37.74 to 39.26 ms and
the 0.1% low declined. Faster drawing and the later wait reduce the
frequency of hitches. They do not eliminate every hitch.

At Full HD, windows p95 improved by 1.694 ms and the count over 25 ms
fell from 89 to 74. FPS changed by −0.12, p99 rose 0.077 ms and there
was one additional interval over 33.33 ms. The prior Full HD p95
improvement survives this comparison. There is no uniform improvement
in the rarest stalls. Both sizes had zero whole ticks of debt in these
repeats. The low-resolution result cannot be attributed to hiding
simulation work in a backlog.

Weighted main-thread use in these alternating runs fell from 27.67%
to 26.47% at 854 × 480 and from 54.95% to 52.67% at Full HD. Compare
that spread with the full matrix before assigning a fixed percentage
to CPU savings. Peak load, idle CPU frequency, X11 scheduling and the
driver can affect these results. The order and duration matter.

## Acceptance review

Review scope starts at `0e3f89c`, immediately before M015.5, includes
`fc9cd12` and both working-tree follow-ups. The display control test
executable has SHA-256
`baf15679b29dde14aa50eab06dd7de7cd4dde21a6c6ad6c4613ae977801fde06`.
The updated test executable has SHA-256
`e246c9d88df2f86d62a5e74f1c5b6373ba7482a7e2f6e2c11c53e40a490c3b78`.

* **Installation and language.** Reviewed edition identification,
  bounded record translation, catalog validation, Gold character
  conversion, installation selection, persisted host settings and file
  compatibility. The original bitmap fonts and independently selected
  language remain intact. Regional map file names and checksums still
  matter. With only one edition installed, translated controls can coexist
  with text from that installation.
* **Scale and composition.** Reviewed reference dimensions, clamping,
  pointer transforms, wrapped menus, dialogs, language changes and
  coverage of indexed pixels including index zero. Management windows
  remain separate from world resolution. No camera zoom was introduced.
  The original theme is still the default. The registry and per-role
  fallback remain infrastructure only. No national artwork, selector or
  external theme loader was added.
* **Simulation boundary.** Reviewed transient terrain labels, query
  fallback, job attribution, stock and worker recruitment, approach and
  return, edge direction, midpoint identity after cuts, cargo claims,
  water staffing, discovery ties, AI decisions and production timing.
  The planner changes are test-only observations. No new gameplay
  limits, command types, timing rules, save fields or RNG calls.
* **Host and workflow.** Reviewed interval changes on entry, toggle,
  fallback and windowed return. Launched the ordinary release executable
  with isolated settings, sound disabled and each installation. Exercised
  startup through play, opened the options window and toggled fullscreen
  repeatedly at 1280 × 720 on a private 1920 × 1080 X server. Verified
  English with GL and German with MIT-SHM. The English game menu and
  German Optionsfenster showed their respective languages and Automatic
  scaling. These smoke tests used software presentation on a virtual
  screen. The X270 matrix used the actual Intel hardware separately.
* **Verification.** Formatting, strict Clippy for all targets, the locked
  debug and release suites (432 passed each), the release build and the
  opt-in harnesses (94 library, 21 binary, 28 installation) completed
  without failures. Counts include conditional early exits. The three
  requested private traces ran. Unrelated historical private fixtures
  for soldier, dispatch, defeat, occupation, stranded, seafaring, trade,
  archipelago, direct control, expedition and service were unset. Do not
  count them as independently validated. The explicit software GL
  readback run passed at 533 × 333, 971 × 797 and fullscreen. The
  baseline, routing, replay, viewport, delivery, timber, economy and
  campaign examples also completed.
* **Provenance.** The new data files contain numeric measurements,
  checksums and test identifiers. They contain no game data, captures,
  saved states or reference implementation code. No new dependency,
  alternate artwork or changed publishing configuration.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
cargo test --release --locked
cargo test --release --locked --lib -- --ignored --nocapture --test-threads=1
cargo test --release --locked --bin settlers2-rs --test installation -- --ignored --nocapture
S2_DATA="$EN" cargo test --release --locked --lib render::interface::acceptance -- --ignored
S2_GL_VERIFY=1 S2_PRESENT=gl cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
git diff --check 0e3f89c
git diff --cached --stat
```

Here `EN` is the installed English edition. Use the private-copy environment
for the installation tests. For the smoke test run
`target/release/settlers2-rs --silent --data "$EN" --fullscreen --resolution 1280x720`
and repeat against the German installation with `S2_PRESENT=cpu`.

## What remains open

* The most expensive failed individual searches worth further profiling
  are opponent trial roads. A revision-aware planning cache or alternative
  trial layout would need separate evidence covering every decision
  input and the exact chosen path. No AI redesign was attempted.
* Long actor loops, live road loads and local harvest searches remain.
  Update frequency and simultaneous work still follow gameplay rules.
  No negative result is carried across ticks by the new code.
* This measures application timing on one X270. Sampling CPU use on a
  dynamically clocked desktop is noisy. The swap interval is a request to
  the driver. Display scanout, compositor presentation timestamps,
  input-to-photon latency, the reason for the one-second swap waits and
  an exhaustive matched DOS comparison remain unresolved.
