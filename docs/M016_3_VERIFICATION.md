# M016.3 · AI roads and logistics

29 December 2026 · [Exit tests](MILESTONES.md#ai-stages-and-review-gates) · [Starting controller](M016_2_VERIFICATION.md)

## Phase 1 · Reproduction before changing the planner

**Observed native behavior.** Replayed the existing uncommitted M016.2 release
test build on Der Ring (`DATA/MAPS4/KARTE01.WLD`), high stock, cast 0369,
ABCD (`ffa`) and AABB (`teams`), with the Free Play home pilot. Every field
including the save CRC matched [the recorded results](M016_2_RESULTS.csv)
for all 48 corresponding player samples at 25k and 100k. Each run also
restored and checked its typed state at 50k. Zero-based player numbers.
Use the [tournament runner](M016_1_AI_BENCHMARKS.md) with these settings on .2.

```sh
runs=$(mktemp -d)
S2_AI_CASES=ffa,teams S2_AI_SEEDS=1234,42,8675309 S2_AI_TICKS=100000 \
 S2_AI_INTERVAL=1000 S2_AI_CHECKPOINT=50000 S2_AI_DIR="$runs/before" \
 cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
```

Stagnation means 4,800 ticks since the last production, donkey birth or
building completion. The detector ignores attacks and deliveries. No
subsequent recovery event occurred for any of the seven by 100k. All
still had ready buildings. None had triggered formal elimination.
The loss column gives the HQ destruction tick from the attacker's event
log, except for teams 1234 where it marks further building losses after
a cut. Full flags / disconnected buildings are sampled on the preceding
1,000 tick boundary and again at 100k. Vacancies count empty jobs and
unreachable loads exclude carried goods.

| Case, seed and seat | Loss | Last progress | Alarm | Before | End | Final land | Vacancies | Unreachable |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| ffa 1234 P3 | 54777 | 70371 | 75171 | 4/3 | 5/16 | 705 | 1 | 35 |
| ffa 42 P1 | 93018 | 92925 | 97725 | 2/34 | 2/35 | 2230 | 0 | 16 |
| ffa 42 P3 | 54473 | 59549 | 64349 | 0/7 | 2/9 | 409 | 2 | 16 |
| ffa 8675309 P3 | 54681 | 57606 | 62406 | 2/19 | 1/9 | 534 | 1 | 8 |
| teams 1234 P3 | 65030 | 64893 | 69693 | 0/22 | 0/20 | 972 | 3 | 6 |
| teams 42 P3 | 54521 | 55370 | 60170 | 0/13 | 1/10 | 444 | 1 | 10 |
| teams 8675309 P3 | 54633 | 54787 | 59587 | 4/15 | 2/5 | 176 | 0 | 19 |

**Cause of six collapses.** Each lost its only store. In
`Logistics::destroy_headquarters` and `empty_store` this removes the
junction, counts stored goods as lost, evacuates the residents and
cancels inbound orders. No usable hidden stock remains. There is no
store left to dispatch a new carrier or builder. The campaign stops
calling the construction planner for these seats. Some workers continue
working until outputs block or inputs run out. Connecting the remaining
flags cannot restore these economies. P1 in teams 42 also lost its HQ
at 93,130. It fell outside this detector's seven alarms.

A read-only observer on a private .2 source copy resumed each 50k save
and reproduced all 24 final rows. At the same pre-loss sample it summed
`stock_left` at live stores, counted available helpers/builders and assigned
donkeys, then deducted built, stocked and inbound units from construction
costs. Pairs for inventory and both bills are boards/stone. At 100k it
grouped junctions by `freight_component`, counted staffed segments and
located every undelivered ware. The last column counts loads on flags /
carried / without progress for at least 4,800 ticks. The third number
overlaps the first two. No donkey remained assigned at 100k.

| Seat | Free | Staff | Packs | Bill before | Bill end | Flags per component at end | Staffed/roads | Loads |
|---|---:|---:|---:|---:|---:|---|---:|---:|
| ffa 1234 P3 | 137/90 | 105/19 | 2 | 0/3 | 0/0 | 9/2/2/1/1/1/1/1 | 10/10 | 40/7/47 |
| ffa 42 P1 | 265/154 | 131/19 | 1 | 1/2 | 1/2 | 24/2/1/1/1/1/1/1/1/1/1/1 | 24/24 | 16/1/17 |
| ffa 42 P3 | 116/93 | 129/20 | 0 | 0/0 | 0/0 | 4/2/2/1 | 5/5 | 16/0/16 |
| ffa 8675309 P3 | 109/102 | 119/20 | 1 | 6/2 | 2/2 | 2/2/2/1/1/1/1/1/1 | 1/3 | 8/0/8 |
| teams 1234 P3 | 174/120 | 110/18 | 0 | 2/2 | 2/2 | 11/2/2/2/2/2/1/1 | 15/15 | 6/0/6 |
| teams 42 P3 | 116/98 | 124/20 | 0 | 0/0 | 0/0 | 3/2/1/1/1/1/1/1 | 3/3 | 10/0/10 |
| teams 8675309 P3 | 124/106 | 119/20 | 1 | 0/0 | 0/0 | 2/1/1/1 | 1/1 | 19/2/21 |

* **ffa 1234 P3** still reconnected a gate at 53,523 and captured a post
  at 56,517. Four producers ended blocked on full flags. Mill and bakery
  lacked grain and flour. No unfinished bill survived.
* **ffa 42 P1** already had a 24-flag group cut off at 93k. Reconnected
  at 90,001 then ordered a cutter and mill. The mill still needed a board
  and two stones when the last store fell. Cutter and quarry backed up.
* **ffa 42 P3** finished a cutter at 52,749. Both cutters filled their flags
  and the forester lacked a field. No construction backlog.
* **ffa 8675309 P3** had three open sites before the losses. Only a
  leveling sawmill remained, without a path. Two unstaffed roads compounded
  the failure. No economic orders could follow the HQ loss.
* **teams 42 P3** completed a well at 52,989. Even a capture at 59,749
  could not supply the bakery. The cutter filled its flag. No open site.
* **teams 8675309 P3** reconnected at 51,603 but already had 41 loads
  on flags at 54k. The final sawmill lacked logs while the cutter had a
  full flag. There was no pending project.

No remaining producer reported exhaustion. Zero reported tool shortages
after store loss are inconclusive since that counter requires a helper
at a live depot. The destruction and loss of dispatch capacity suffice
to explain these stalls independently of tools or expansion space.

**teams 1234 P3 retained a working HQ.** After reconnecting individual
gates at 62,643 and 62,883 the planner added a quarry, well and bakery.
Captures at 64,774, 65,030, 65,110 and 66,118 fragmented the district.
At 64k, 21 flags could reach the store. At 65k six could, with an
owned three-step approach to a disconnected flag. By 66k only two
remained and the search from both found no land approach. At 67k
the 779 stored items included 174 free boards and 120 free stones,
with 119 helpers, 20 builders and 16 donkeys. Three vacant workshops
(sawmill, quarry, well) and the leveling bakery reported `NoPath`.
Six unassigned goods waited on flags. Peak occupancy was five of eight.
No new delivery followed receipt 1,286. From 67k to 100k the controller
made 137 more construction reviews, with 2,289 additional failed path
queries across the observer's categories, no successful link or new site.
Its repairs considered only flags without exits. It could miss entire
working fragments with internal roads.

**Inference and recovery window.** A second flood ignoring obstacles
found 911 contiguous owned nodes at 67k with 180 nominal small sites.
The HQ's two flags reached only eight nodes combined using forward land
steps on owned ground without intersecting existing roads. The problem
is a trapped exit after territorial losses, despite ample nominal land.
The 65k approach is a candidate for early repair. Neither a geometric
approach nor a buildable plot proves an order would have completed before
the next capture. At 67k simply adding a direct segment to an existing
flag cannot repair this state. Recovery through a changed border, splitting
or clearing an obstruction remains a separate question. There is no
evidence of a universal spacing or staffing failure in these seven seats.

## Reference checks

**Verified original behavior.** Rechecked the [Gold audit](M016_1_GOLD_AI.md)
against the reconstructed German handlers. `game/transnet.cpp:95–261`
tests ready stores and weighs construction distance twice, then adds
the distance to a store. `trans_net_master.cpp:94–229` compares detours,
and `flagconnect.cpp:57–123` can add intermediate flags where legal.
`trans.cpp:338–409,875–893` and `g_way.cpp:90–99,327–337` keep actual
road attachment and promotion by use separate from strategic choices.
No direct DOS timing comparison was made.

**Secondary-reference behavior.** Rechecked the pinned sources and
licensing in the [RttR](M016_1_RTTR_AI.md) and [Widelands](M016_1_WIDELANDS_AI.md)
reports. RttR `AIConstruction.cpp:116–149,423–430` separates connection
jobs and warehouse checks from flag insertion. Widelands
`src/ai/defaultai.cc:4180–4331` compares shortcut reductions and checks
for a warehouse in the worker economy. Their spacing, separate economies,
rules and implementation are not used here.

## Phase 2 · Decisions on the live network

The [planner](../src/logistics/campaign/computer/transport.rs) has no map,
seed, nation, difficulty or deadline branches. The following numbers are
planning preferences. They do not limit human commands or change the
economic rules.

* Reuse the walking components of the routing graph. A ready store
  is a source independently of the HQ. A freight ferry cannot deliver
  a land carrier. Subtract outstanding road orders from each group's
  spare helpers. For repairs, count a waiting load or completed building
  once and an unfinished building three times. Try the highest demand
  group first, then rotate over the remaining attachment points. This
  allows a bare junction to restore a whole branch.
* Search back from the gate over owned nodes, checking land steps in
  forward construction order. Avoid crossing intervening flags, the
  proposed house and occupied roads. A source with six to eight occupied
  slots adds one to three steps of cost. The normal siting checks still
  test the combined trial site, road and remaining farm space.
* Group physical waiting loads by next leg. A standing export with 16
  units still free at source provides early evidence of bulk demand.
  Otherwise require three queued items plus either 180 ticks of waiting
  or a road age of at least 12. Age is the existing use counter subject
  to decay. This excludes many short-lived dispatch bursts.
* Review the strongest queue. Compare its oldest recipient's current
  walk with a legal direct link. Require a saving of three steps plus
  one per large or mining plot crossed. Leave the other route intact.
  Ordinary routing then determines which goods actually take each path.
* If there is no worthwhile bypass, consider splitting a leg of five
  or more steps. Charge for the entire replacement crew, up to three
  legs in one action. Leave a donkey-assisted link alone below six
  waiting items unless there is bulk demand. Favor fewer transfers for
  lighter traffic. Under heavy load try short legs with the longer
  remainder first. An illegal intermediate flag is skipped. Further
  changes depend on later observations.
* Submit trial-checked player commands through `Logistics::edit`.
  Keep staffing, displaced cargo, storage policy, porter timing, routes,
  equipment, donkey upgrades, ownership, CPU barriers and treaties in
  the existing game. No new RNG calls, economic simulation or save fields.

### Search limits and continuation

A complete radius-16 disk contains at most 817 nodes including the origin.
Search work is bounded by two repairs, one bypass and the existing 16
site trials per due review. Only one owner can review on any tick.
The measured M016.2 visit bound becomes **1,904,045**
(1,897,738 − 18 × 512 + 19 × 817). The bound covers spatial visits.
Queue grouping, graph component indexing, checking a cut, validating
edits, sorting and cloning also consume CPU. No whole map scan is added.

An unsuccessful flood stores the closed incoming edges and ineligible
terminal flags, scoped by gate, proposed house, required source and
network revision. Recheck ownership, obstacles and service before reuse.
If the boundary remains closed and all those flags still lack service,
closing additional internal edges cannot create a path. A structural
edit, eviction from the 64-entry memo or restore can require a cold
search. The memo is omitted from serialization and equality. A hit uses
the same attempt slot as a cold failure. The [cut regression](../src/logistics/campaign/computer/transport.rs)
counts one flood in 40 identical requests and a second after opening a
single owned passage without changing the network revision.

## Phase 3 · Transport controls

**All 56 original cells** matched [M016.1](M016_1_FLAG_SPACING.csv)
byte for byte. The [adaptive controls](../src/logistics/tests/buildings/management/transport.rs)
start from a staffed, unsplit road. They wait until the standing export
is underway, including the cost of changing the topology and dispatching
replacement carriers after tick 240 of the order. The first load is
already moving. Completion means receipt of all 236 units at the actual
destination warehouse. Layouts are ordered from the source.

| Steps | Available donkeys | Unsplit ticks | Adaptive ticks | Legs | Carriers | Peak packs | Handoffs | Blocked events | Full source ticks |
|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| 5 | 0 | 52740 | 27113 | 3+2 | 2 | 0 | 235 | 0 | 15344 |
| 5 | 1 | 46296 | 27103 | 3+2 | 2 | 1 | 235 | 10398 | 13301 |
| 5 | 3 | 46296 | 21053 | 3+2 | 2 | 2 | 235 | 0 | 9115 |
| 6 | 0 | 61587 | 27233 | 2+2+2 | 3 | 0 | 470 | 12303 | 7545 |
| 6 | 1 | 57713 | 27179 | 2+2+2 | 3 | 1 | 470 | 19881 | 6813 |
| 6 | 3 | 57713 | 21087 | 2+2+2 | 3 | 3 | 470 | 14183 | 5860 |
| 7 | 0 | 70068 | 26900 | 3+2+2 | 3 | 0 | 470 | 0 | 12970 |
| 7 | 1 | 70068 | 27044 | 3+2+2 | 3 | 1 | 470 | 8668 | 9038 |
| 7 | 3 | 70068 | 20940 | 3+2+2 | 3 | 3 | 470 | 0 | 8386 |

Single-load receipts were **217, 254 and 273 ticks**, each with one
carrier and no intermediate flag. With too few spare helpers the planner
kept the staffed road intact. All nine bulk trials with sufficient crew
finished 41.5% to 70.1% faster than the unsplit controls. At six steps without
donkeys, throughput rose from 1.84 to 4.16 units per game minute. A full
source fell from 49,093 to 7,545 ticks, although intermediate handoffs
created 12,303 blocked events. Events and time spent full measure different
things. These runs include a commissioning delay and phase effects. The
first load arrived at the same time as on the original road.

On a sloped seven-step road a return shipment of 48 took 15,262 ticks
unsplit and 5,959 with 3+2+2 from the sending end. Adding 48 in the
opposite direction gave 17,280 and 8,077 ticks respectively. With
competing demand the selected layout was 2+2+3 from the return end.

A 12-step two-carrier detour between stores six steps apart delivered
236 in 87,785 ticks. The planner added a six-step parallel link, followed
by splits on loaded legs. The original course remained available. The
test observed use on the new corridor. Completion took **16,584 ticks**
with seven carriers. First receipt moved from 396 to 397, full source
time from 61,683 to 1,628 ticks, blocked events from 58,278 to 9,972
and handoffs from 236 to 575. This measures the combined response.
The shorter route alone cannot be credited with all of that gain.

### Recovery controls

* Sever the first of two roads with a dispatched board on a moving
  carrier. The barracks still has a road but no connection to stock.
  After 60 ticks restore a second copy, let both planners reconnect and
  check that another review adds nothing. The same worker retains the
  same ware ID on the same tile through reconnection. During 350 more
  ticks compare every ware and job total with the pre-cut ledger after
  accounting for ordinary arrivals. Include the two hammers, boat and
  donkey. Verify receipt by ID, staffing and identical checkpoints.
* Export actual boards, stones and builders to a second store. Remove
  its HQ road and found a well. Verify the planner connects it to that
  store while HQ remains disconnected. The well completes and is staffed.
  Check the 12 initial boards and 12 stones across stocks, loads and
  construction use, and restore the result.

### Revisit of the seven original alarms

Here a new match starts at zero using .3. A migrated match loads the
**same .2 state at 50k** for both rivals and the benchmark home pilot,
then plays to 100k using .3. The second comparison limits how much a
different opening can explain. Cells show cumulative output / deliveries
at 100k, followed by the alarm tick where applicable.

| Der Ring seat | Original .2 | New .3 match | Migrated .2 match |
|---|---:|---:|---:|
| ffa 1234 P3 | 493 / 789 at 75171 | 936 / 1273 | 495 / 803 at 68256 |
| ffa 42 P1 | 1147 / 1609 at 97725 | 1296 / 1878 | 1086 / 1550 at 97725 |
| ffa 42 P3 | 625 / 940 at 64349 | 744 / 1086 | 622 / 943 at 64514 |
| ffa 8675309 P3 | 618 / 943 at 62406 | 730 / 1048 | 657 / 995 at 65053 |
| teams 1234 P3 | 871 / 1286 at 69693 | 703 / 1100 at 63611 | 796 / 1130 at 66192 |
| teams 42 P3 | 666 / 1012 at 60170 | 733 / 1097 at 59373 | 675 / 1032 at 63813 |
| teams 8675309 P3 | 599 / 871 at 59587 | 554 / 867 at 59229 | 660 / 926 at 65382 |

The four FFA seats made recent progress in fresh matches. FFA 1234 P3
still had ten full flags. FFA 42 P1 and P3 had 13 and eight disconnected
buildings respectively, and FFA 8675309 P3 had 12. On the last seed P0
lost its HQ at 89,818 and remained active at 100k. Losing the store is
serious even when output has not yet stopped. Tactical outcomes can
change when construction, territory and ordinary RNG consumption change.

**Three team stalls in fresh matches.** All involved P3, all lost the
only HQ. At 99,999 the state checks found no remaining assigned donkey or
full flag in those seats. The still-existing segments were staffed.

* Seed 1234 lost the HQ at 54,489, before the .2 cut. Eleven buildings
  survived without depot access. The forester lacked a field, the
  bakery was unstaffed and eight loads were stranded, two carried.
* Seed 42 lost the HQ at 54,681. The unfinished forester and woodcutter
  needed three boards between them. The forester reported a missing
  board, the cutter no path. One carried load remained.
* Seed 8675309 lost the HQ at 54,569. Only two military buildings and
  one road survived. Three loads were stranded, one carried.

**All seven migrated seats still stalled.** FFA 42 P1 and P3 lost
their HQs at 92,938 and 54,473. FFA 8675309 P3 lost its HQ at 54,713.
In teams P3 lost its HQ at 54,777, 54,521 and 54,505 in seed order.
In FFA 1234 P3 the store survived but had only two connected flags
after repeated captures. At 99,999 it held 139 free boards, 90 free
stones and 121 helpers. All six roads were staffed. A guardhouse lacked
three stones, two cutters and a farm had full flags, and 25 physical
loads had stopped moving. The owned land probe again found no approach
from the store flags. Loading the old teams 1234 position at 65k also
failed to reconnect P3 through 67,400. The new planner can repair an
open cut. It cannot safely dismantle a trapped exit, regain land or
recreate destroyed stores. The fresh-match difference does not establish
a rescue of those late positions.

## Matched tournament

All 16 cases, three seeds, 25k and 100k. Paired by case, seed, tick and
seat against [M016.2](M016_2_RESULTS.csv) and [M016.1](M016_1_AI_BASELINE.csv).
There are 93 automated seats per sample and 15 passive campaign homes
excluded from totals. Roman I is a passive control. The separate Roman VI
and X checks are also excluded. The 228 rows including those checks all
paired with .2 and had identical alliance masks. Extra measurements and
per-seat CSV files are in the external review directory.

| Metric | .2 25k | .3 25k | .1 100k | .2 100k | .3 100k |
|---|---:|---:|---:|---:|---:|
| Deliveries | 39,913 | 42,391 | 129,490 | 146,916 | 151,114 |
| Mean receipt latency in ticks | 629.6 | 467.4 | 372.0 | 590.3 | 404.1 |
| Output | 24,500 | 25,529 | 94,483 | 107,557 | 110,485 |
| New boards | 5,837 | 6,132 | 23,754 | 23,726 | 24,609 |
| Meals | 2,296 | 2,732 | 7,784 | 12,975 | 13,652 |
| Seats reaching meal streak | 80 | 82 | 69 | 85 | 83 |
| Ready buildings | 2,189 | 2,269 | 2,924 | 3,478 | 3,486 |
| Land | 105,945 | 110,038 | 136,417 | 162,722 | 164,741 |
| Military posts | 1,205 | 1,282 | 1,992 | 2,551 | 2,539 |
| Flags | 2,382 | 2,861 | 3,103 | 3,508 | 4,153 |
| Roads | 2,283 | 2,844 | 2,894 | 3,256 | 4,023 |
| Staffed roads | 2,265 | 2,802 | 2,866 | 3,252 | 4,023 |
| Assigned donkeys | 192 | 240 | 426 | 438 | 534 |
| Donkeys carrying a load | 72 | 74 | 51 | 65 | 53 |
| Full flags | 30 | 0 | 11 | 31 | 25 |
| Disconnected buildings | 9 | 10 | 207 | 299 | 187 |
| Unreachable uncarried goods | 1 | 0 | 87 | 194 | 152 |
| Failed supply attempts | 629 | 22 | 60,048 | 34,046 | 7,470 |
| Construction sites short of stone | 0 | 0 | 140 | 3 | 0 |
| Construction sites short of boards | 0 | 0 | 11 | 3 | 2 |
| Stalls | 0 | 0 | 8 | 7 | 3 |
| Eliminations | 0 | 0 | 3 | 0 | 0 |

Latency is the mean of per-seat means for completed, matched ware IDs.
At 100k the median seat improved from 460.0 to 385.2 ticks and the
95th percentile from 1,426.9 to 601.0. Seventy seats improved, 20
regressed and three tied. Mean throughput rose from 7.58 to 7.80
receipts per seat per game minute. Forty-nine seats made more deliveries
and 40 fewer. Output rose for 50, fell for 40 and tied for three.
The largest aggregate output gains were on islands (+836) and FFA
(+788). Duel lost 117 units, solo 81. All 93 seats sawed fresh boards
by 25k. Overall the extra service cost 771 more staffed segments and
96 more assigned donkeys at the endpoint. Full flags and loaded donkeys
are snapshots. Supply failures can count repeated requests for one item.

The controller performed 410 reconnections, 777 flag insertions on
existing roads and 101 bypasses. Counts alone cannot prove use or
benefit. The dedicated corridor tests isolate those effects. Production,
contact timing, captures and workforce redeployment can all change
between full matches even with the same seed. No conventional attacks
occurred on the separated archipelago. Existing Free Play military
targeting can use hidden positions and reserves as recorded in
[known issues](KNOWN_ISSUES.md#m016--computer-economies-and-combat).
No military inputs are supplied to transport planning.

Roman X P1's first quarry again cut and delivered 68 new stones.
Its mean delivery time fell from 979.885 to 570.261 ticks, with 1,735
receipts against 1,748. The installation control checked 105 military
foundations and nine civilian placements inside military exclusions.
P1's temporary opening alarm at 4,800 cleared at 5,133.

## Work and performance

X270, Intel Core i5-6300U, Debian x86_64. The observer times the
combined construction and road decision scope using thread CPU time.
It excludes downstream production, transport and combat simulation.
Build measurements include failed attempts and early exits. Host
scheduling and concurrent compilation affect timings.

| 48 matches through 100k | .2 | .3 |
|---|---:|---:|
| Due construction reviews | 37,779 | 38,172 |
| Total construction CPU seconds | 32.046 | 34.084 |
| Mean review microseconds | 848.25 | 892.90 |
| Largest single review milliseconds | 26.92 | 17.48 |
| Spatial planner visits | 33,187,757 | 32,533,342 |
| Peak visits in one review | 61,813 | 61,813 |
| Search scopes including combat | 115,941 | 90,509 |
| Failed scopes | 18,447 | 7,204 |
| All search nodes including combat | 52,565,436 | 54,126,660 |
| Attack checks | 180,000 | 180,000 |
| Attack CPU seconds | 73.417 | 83.340 |
| Worst attack check milliseconds | 222.29 | 264.85 |
| Worst wall tick milliseconds | 607.04 | 561.29 |
| Largest observed process peak KiB | 18,740 | 26,684 |

The aggregate construction increase was 2.038 CPU seconds over 4.8
million ticks. A lower failure count did not guarantee lower CPU cost.
The attack scope is unchanged code on different settlements. Individual
checks can still exceed the 125 ms period. Peaks are process high-water
marks across different run groupings. They do not measure memory per seat.

### Seven simultaneous players

Separate Free Play stress test on `DATA/MAPS4/KARTE07.WLD`, seed 1234,
cast 0123456 with seven independent teams. The normal benchmark pilot
drives P0. All seven used the planner through 100k. Both versions ran
2,919 construction reviews and 17,500 attack checks. Neither recorded
a stall or defeat.

| At 100k | .2 | .3 |
|---|---:|---:|
| Ready buildings | 241 | 274 |
| Staffed roads | 217 | 338 |
| Assigned donkeys | 33 | 38 |
| Disconnected buildings | 35 | 8 |
| Full flags | 0 | 7 |
| Unreachable uncarried goods | 0 | 8 |
| Mean receipt latency in ticks | 678.0 | 669.4 |
| Deliveries | 10,201 | 9,790 |
| Output | 7,774 | 7,324 |
| Conventional attacks | 62 | 42 |
| Spatial planner visits | 1,624,084 | 1,189,334 |
| Construction CPU seconds | 2.409 | 1.833 |
| Peak construction review ms | 22.42 | 25.36 |
| Attack CPU seconds | 4.341 | 4.053 |
| Peak attack review ms | 53.74 | 33.32 |
| Headless ticks per second | 2673.7 | 2405.5 |
| Worst wall tick ms | 55.96 | 41.34 |
| Peak process KiB | 27,396 | 32,404 |

Timings here are sequential repeats at normal priority with the project
builds and other tests finished. The worst .3 tick used 41.34 ms of the
125 ms period. Combined construction and attack reviews used 5.89 CPU
seconds over 100k ticks. Despite cheaper decision totals, the whole
simulation ran about 10% fewer ticks per second and peak process memory
rose by 5,008 KiB. No rendering was active. Under concurrent compilation
at reduced process priority the pair achieved 891.9 and 1,145.6 ticks/s
with maximum wall ticks of 752.85 and 521.51 ms. For each controller,
the two runs produced byte-identical summary, decisions, buildings and
resources files. Host timing never sets the search budget.

Five seats improved delivery time. P6 took 554 ticks against 422, and
P3 rose from 547 to 2,018. All seven full flags and eight unreachable
goods belonged to P3, which also had three disconnected buildings.
Flag insertions at 61,203 and 74,883 and a bypass at 83,763 did not
clear the problem. P3 still produced 317 units and took 290 deliveries
in the second half. Its cumulative output fell from 1,245 in .2 to
878 in .3. Across the map, deliveries fell 4.0% and output fell 5.8%.
The match shows a remaining congestion problem. Combat and construction
also changed, so the precise share of lost production attributable to
the roads is unknown. A single seed cannot establish general scaling.

## Deterministic continuation

* The new controller reads the existing two planner fields. The optional
  native payloads, legacy readers and scenario bindings are unchanged.
  Six old 50k benchmarks resumed. Six fresh FFA/team matches saved,
  checked typed state, resumed and finished at 100k.
* Seed 1234 FFA compared uninterrupted play, an in-process 50k restore
  and a separate process starting at 50k. All sampled CRCs, decisions,
  inventories, buildings and economic outcomes matched. The comparison
  covers 1,491 events in the full replay and 505 in the resumed suffix.
  **Three work counters differ** in the raw summary. Rebuilding the memo
  in the in-process restore added five unsuccessful searches and 430
  visited nodes across P1 and P3. Reconstructing the test-only P0 pilot
  separately added one miss and 103 nodes. These differences are confined
  to `paths`, `misses` and `nodes`. Keep them visible when comparing
  actual computation. Roman X resumed at 25k with all four non-timing
  CSVs identical over the suffix, including work counters.
* The private Roman II replay retained the six-soldier capture at +558
  and HQ loss at +883. The second post first changed hands at +1,613
  instead of +1,645. The regression now checks first ownership over
  the entire sequence and adds restores at +1,612, +1,613 and +1,614
  while retaining the prior save points. Only the test changed. The new
  road orders can change subsequent ordinary RNG consumption. Roman IV
  retained 31 deliveries, launches and impacts, two destroyed posts and
  21 casualties.

## Reproduction on a local installation

Run these commands under Bash with [the local fixtures](../README.md#verify)
and fresh output directories. The reports contain derived measurements. Keep saves and
private replay envelopes outside the repository.

```sh
export S2_DATA="$HOME/Games/siedler2"
# Keep the Phase 1 directory for migration, if available.
runs=${runs:-$(mktemp -d)}
cargo test --locked --lib transport
cargo test --release --locked --lib -- --ignored --nocapture --test-threads=1 \
    ai_flag_spacing adaptive_corridors uphill_return roman_x_first_quarry
export S2_AI_TICKS=100000 S2_AI_INTERVAL=25000 S2_AI_SEEDS=1234,42,8675309
run_tournament() {
    cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
}
S2_AI_CASES=ffa,teams S2_AI_CHECKPOINT=50000 S2_AI_DIR="$runs/battle" run_tournament
S2_AI_CASES=roman1,roman2,roman3,roman4,roman5 S2_AI_DIR="$runs/roman" run_tournament
S2_AI_CASES=solo,duel,islands,alpine,rich,scarce,cramped,granite,archipelago \
    S2_AI_DIR="$runs/open" run_tournament
export S2_AI_SEEDS=1234
S2_AI_CASES=roman10,roman6 S2_AI_CHECKPOINT=25000 S2_AI_DIR="$runs/chapter" run_tournament
awk -F, 'NR==1 || $3==25000 || $3==100000' \
    "$runs"/{battle,roman,open,chapter}/summary.csv > "$runs/paired-input.csv"
python3 tools/ai_compare.py docs/M016_2_RESULTS.csv "$runs/paired-input.csv" \
    --columns allies,output,deliveries,delivery_ticks,roads,donkeys,full_flags,disconnected,quiet_ticks \
    > "$runs/pairs.csv"
S2_AI_CASES=ffa S2_AI_DIR="$runs/straight" run_tournament
S2_AI_CASES=ffa S2_AI_RESUME="$runs/battle" S2_AI_DIR="$runs/resume" run_tournament
S2_AI_CASES=roman10 S2_AI_RESUME="$runs/chapter" S2_AI_DIR="$runs/xresume" run_tournament
S2_AI_CASES=custom S2_AI_MAP=DATA/MAPS4/KARTE07.WLD S2_AI_CAST=0123456 \
    S2_AI_TEAMS=ABCDEFG S2_AI_DIR="$runs/seven" run_tournament
# With the six M016.2 envelopes from Phase 1
S2_AI_SEEDS=1234,42,8675309 S2_AI_CASES=ffa,teams S2_AI_RESUME="$runs/before" \
    S2_AI_DIR="$runs/migration" run_tournament
```

## Installation and release verification

* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `git diff --check` passed. `cargo test --locked` passed 508 with
  199 ignored. Debug symbols and incremental compilation were disabled
  for the development and test builds.
* `cargo test --release --locked -- --include-ignored --nocapture`
  reported 707 passed and zero failures (617 library, 58 binary,
  31 installation, one routing test). This includes existing visual,
  audio, deterministic simulation, siting, diplomacy, barrier, campaign
  and save checks. Environment-gated tests can return without a fixture.
* The [installation commands](../README.md#verify) used German Gold,
  the English installation, an external SC-55 bank and isolated copies
  of the defeat, occupation, stranded, seafaring, expedition, service,
  waterway, input and siege saves. Five optional private states were
  unavailable (soldier, dispatch, four-port trade, five-port archipelago
  and three-service direct route). Their specific continuations remain
  unverified.
* All 31 additional README commands and trace runs returned success.
  These included the large economy and freight cut soaks, maritime
  cycles, 100k Free Play, 100k Roman II and Roman X, Roman IV waterway,
  input and siege checks, movement, frame costs and OpenGL readback
  on Xvfb with llvmpipe. The separate Roman IV service replay ran
  100k steps from tick 36,363 with 21 restores. The Roman X campaign
  example reported zero rejected orders at 100k.
* `cargo build --release` produced `target/release/settlers2-rs`
  (Linux x86_64, SHA-256
  `6e0733036db1d37b409c14ab2cff8e3ded1519ba7f3862049949adeb2be1e351`).
  In a disposable XDG state directory under Xvfb, ran
  `target/release/settlers2-rs --campaign 10 --windowed --resolution 640x480 --silent`.
  Dismissed the introduction, saved slot 1 at tick 75, restored it at
  tick 75, saved slot 2 at tick 122 and exited at tick 154. The original
  German save directory and native save files retained their checksums.
  Manual playtesting on the player's display remains open.
