# M016.4 · Production and capacity planning

29 December 2026 · [Exit tests](MILESTONES.md#ai-stages-and-review-gates) · [M016.3](M016_3_VERIFICATION.md) · [Controller design](M016_AI_ARCHITECTURE.md#diagnosis-before-increasing-capacity)

## Starting point and evidence

**Observed native behavior.** M016.3 had a fixed opening and a limit on
outstanding sites. It deducted outstanding board and stone bills and
repaired unserved networks. A foundation counted towards the opening
regardless of what later happened to its worker or raw materials.
A scripted mine, missing baker and functioning well demonstrated a
measurement problem. By 100k this settlement had 313 delivery events and
zero bread or ore. A positive aggregate delivery counter alone cannot
establish recovery.

**Verified original behavior.** Rechecked the [M016.1 investigation](M016_1_GOLD_AI.md)
against the reconstructed German handlers. In `game/buildplan.cpp:142–164,
221–310` timber, tools and meals involve several trades. Iron processing
supports a metalworks, and the bread plan can include additional farms.
`game/trans.cpp:1168–1172` and `game/priority.cpp:367–409` adjust tool
weights from demand, stock and worker counts. No DOS timing or strategic
equivalence claim is made.

**Secondary-reference behavior.** The pinned [RttR investigation](M016_1_RTTR_AI.md)
and [Widelands comparison](M016_1_WIDELANDS_AI.md) record revisions and
licenses. Rechecked RttR `ae98f3f48`, `ai/aijh/BuildingPlanner.cpp:210–260`
on input coverage and industry counts, and Widelands `c5ceba0488`,
`src/ai/defaultai.cc:4597–5162` on unoccupied sites, activity and age.
Both AI implementations carry GPL v2 or later notices. Their building
floors, time gates, rule sets and code were not imported.

## Controller decisions

**Intentional engineering deviation.** The [review](../src/logistics/campaign/computer/production.rs)
uses the existing due construction turn. [Road maintenance](M016_3_VERIFICATION.md)
still has first use of that turn. It can rejoin a stranded group before
any new factory is considered. No changes were made to human commands,
worker recruitment, recipes, [continuous supply](M014_CONTINUOUS_SUPPLY.md),
road service, combat, diplomacy, CPU barriers or the save format.

* Rotate the starting depot in stable order. Count accessible stock in
  its walking component after reservations. Subtract the remaining cost
  of local sites after consumption, buffer stock and inbound commitments.
  The chosen road must start in that component. A passive store grants
  no additional sight. This conservative policy can miss an import by boat.
* Keep construction, vacancies, cuts, blocked outputs and stopped shops
  in the investment count. A worker walking to a shop already has the job.
  Before classifying a tool shortage, check for available skilled workers,
  or a helper and the tool together, using the existing hiring query.
  An eligible but busy gate can wait. A tool heading to a local depot or
  waiting inside a workshop suppresses another request.
* For an unmet trade, seek available iron or a working path from real
  ore and coal. A new smelter needs an eligible founder. A metalworks
  needs a metalworker and a board beyond its own building cost.
  A shop without tongs cannot produce its own missing tongs. Focus
  the normal ten-point tool commands on the requested tool, using the
  ordinary weighted product draw. Without another need, let a paid
  batch finish and then disable tool selection. Materials, delivery,
  worker conversion and staffing remain physical.
* Check typed input deficits. A consumer waiting for a delivery already
  assigned to it does not signal missing production. A hungry mine has
  one common meal requirement across fish, bread and ham. A vacant
  baker, dry well and working bakery with too few inputs require
  different actions. An input backlog can point to more timber, grain,
  milling, water or iron capacity before a downstream addition.
* For a working line, require observed pressure and staff for the next
  shop. Existing shops must be staffed, working, without blocked output,
  at least three long sample periods old and at or above 60 on the Gold
  work statistic. Require positive output in each of two finished
  2,880-frame history rows. These rows group foods together. Work at
  the individual site is important evidence. For an extra processor
  look for at least six spare units of each required feed. A second
  bakery additionally needs an unserved mine and no free meals.
  [Site ranking](../src/logistics/campaign/computer/siting.rs) includes
  distance to a working input supplier for expansion.
* Explicit exhaustion removes a source from effective capacity. A
  replacement quarry still has to see reachable stone. When water or
  meals are needed, permit one exploratory replacement of a dry well
  or empty fishing ground. Avoid the old well's two-ring footprint
  and discount waters already searched by the failed fisher. The
  worker determines success. Neither stock underground nor hidden fish
  are inputs. Spent sites remain in place.

The thresholds above are planning preferences. The economic simulation
has no new clocks, deadlines or inventory adjustments. History, blocker
states and the two planner counters are already saved. No new RNG calls
were introduced in planning. A different construction choice can still
change the order of ordinary gameplay draws. The known Free Play military
targeting issue remains outside the production controller.

## Matched shortages

[Automated fixtures](../src/logistics/campaign/tests/production.rs)
use a 64 by 48 synthetic mission, seed 1234, one passive home and an
autonomous rival. The first bakery, well and iron mine are scripted
foundations. Roads, construction and staffing happen in play. The test
supplies flour to isolate baking and deliberately scripts the ore
consumers. No AI prospecting, mine placement or military orders are
part of this test. The additional mines in the load case are the only
new demand sources. No grants occur during a run.

The pre-change M016.3 controller ran the same setup and ordinary commands
from a private source snapshot. It produced the following 100k results.
Each cell records **delivery events / loaves produced / loaves consumed
by mines / ore produced**. The first measure includes unrelated freight.
Only bread is supplied as a meal by these settlements.

| Challenge | M016.3 | M016.4 |
|---|---:|---:|
| Bakery roads cut at 12k | 1,280 / 262 / 133 / 133 | 1,280 / 262 / 133 / 133 |
| No baker or rolling pin | 313 / 0 / 0 / 0 | 1,333 / 247 / 133 / 132 |
| Dry well, no stored water | 16 / 0 / 0 / 0 | 1,264 / 258 / 133 / 133 |
| Four mines competing for meals | 1,395 / 267 / 261 / 260 | 2,139 / 500 / 496 / 496 |

* **Cut.** Remove all exits at the bakery flag. Verify separate walking
  components. M016.3 repair already worked. From the cut to 100k the
  settlement added 1,153 delivery events, 236 loaves and 120 ore. It
  kept one bakery.
* **Tool.** At 6k a completed bakery reported no baker. One unit each
  of ore and coal, a founder and a metalworker permit actual smelting
  and toolmaking. Verify one smelter, one metalworks, one iron bar,
  one rolling pin produced and equipped and one staffed bakery.
  With metalworks locked, no extra factory appeared and bread and ore
  remained zero. This also isolates the difference between meals charged
  at batch start and ore finished at the sample tick.
* **Exhaustion.** The first well reported exhaustion. The new one
  delivered water and the same bakery resumed. With new wells locked,
  there was no bread or ore. An additional hidden-state twin removes
  water across the rest of the map and checks identical foundation
  position and tick. A second dry result must not trigger more wells.
* **Capacity.** At 6k the staffed bakery had high activity, all four
  mines had real crews available and some lacked food. The second bakery
  was ordered at 10,801. At 25k the settlement produced 94 bread and
  87 ore versus 63 and 58 with additional bakeries locked. The locked
  100k outcome matched M016.3. In an intermediate experiment choosing
  only for depot proximity, the second bakery also went up at 10,801
  but the mines produced only 58 ore in the first 25k and
  278 by 100k. Shorter supply legs changed the benefit substantially.
  The final run used all 500 units of supplied flour. This finite load
  test does not establish a self-sustaining grain chain.

All four positive cases checked delivery, bread, actual bread consumption
and ore increments after a checkpoint. Restores compared typed state
immediately and after another 5,000 ticks. Bread balances include mine
consumption, stores, waiting output, input buffers and unreserved cargo.
The three restricted twins keep the permitted buildings and resource
rules in force. The permission masks belong to the fixtures.

## Sustained production

On Der Ring, the normal-stock solo benchmark runs the same planner as
the rivals. These are **increments** in new boards and meals, computed
from cumulative production. All twelve positive checks passed. M016.3
had the same result in this control.

| Seed | 50k–75k boards | 50k–75k meals | 75k–100k boards | 75k–100k meals |
|---|---:|---:|---:|---:|
| 1234 | 74 | 61 | 75 | 61 |
| 42 | 74 | 61 | 75 | 60 |
| 8675309 | 74 | 61 | 75 | 60 |

Across the paired tournament, 84 of 93 automated seats produced both
goods in both windows, up from 82. The nine exceptions were the five
settlements that lost their last dispatch point and stalled, all three
waterless `scarce` pilots and Roman III seed 42 P1. The waterless
fixture has no groundwater or fishing grounds. Its seeded meal inventory
is not new production. At seed 42 it made 134 flour, zero water and
zero bread. A second well also failed. All three still made boards.

Roman III seed 42 P1 produced 69 and 68 boards in the two windows,
but no meals in the last one, as in M016.3. A diagnostic replay matched
all 15 summary rows, 446 decisions and both sets of 465 building and
resource rows. At every 25k sample the staffed farm at (69, 36) reported
`NoField`, the mill lacked grain and the bakery lacked flour. The fisher
worked at 100 at 25k and 50k, then reported exhaustion at 75k and 100k.
P1 produced 56 fish and finished with 66 fish and ten loaves in stock.
There was no immediate meal shortage. The controller does not relocate
a farm that cannot find a field or duplicate the stalled chain.

## Paired tournament

Compared all 16 cases at 25k and 100k on seeds 1234, 42 and 8675309,
against [M016.1](M016_1_AI_BASELINE.csv) and [M016.3](M016_3_VERIFICATION.md).
The 48 matches include 93 automated seats and 15 passive campaign homes
per sample. Roman I has no AI seat. The extra Roman VI and X checks are
excluded from totals. All 228 rows including those checks paired with
M016.3, with identical alliance masks. Full observer data and comparisons
are in the external review directory.

| Measure | .3 25k | .4 25k | .1 100k | .3 100k | .4 100k |
|---|---:|---:|---:|---:|---:|
| Output | 25,529 | 25,509 | 94,483 | 110,485 | 110,629 |
| Boards | 6,132 | 6,131 | 23,754 | 24,609 | 24,685 |
| Meals | 2,732 | 2,729 | 7,784 | 13,652 | 13,784 |
| Grain | 1,714 | 1,705 | 7,281 | 8,926 | 8,938 |
| Logs | 5,748 | 5,748 | 22,130 | 22,945 | 22,976 |
| Seats reaching meal streak | 82 | 82 | 69 | 83 | 84 |
| Deliveries | 42,391 | 42,416 | 129,490 | 151,114 | 151,728 |
| Mean receipt latency in ticks | 467.44 | 466.93 | 372.00 | 404.10 | 406.40 |
| Roads | 2,844 | 2,843 | 2,894 | 4,023 | 4,078 |
| Full flags | 0 | 0 | 11 | 25 | 19 |
| Disconnected buildings | 10 | 13 | 207 | 187 | 190 |
| Failed supply attempts | 22 | 8 | 60,048 | 7,470 | 5,094 |
| Ready buildings | 2,269 | 2,271 | 2,924 | 3,486 | 3,510 |
| Unfinished sites | 167 | 165 | 161 | 4 | 4 |
| Military posts | 1,282 | 1,283 | 1,992 | 2,539 | 2,549 |
| Land | 110,038 | 109,998 | 136,417 | 164,741 | 164,839 |
| Stalls at sample | 0 | 0 | 8 | 3 | 5 |
| Formal eliminations | 0 | 0 | 3 | 0 | 0 |

At 100k output rose 0.13%, board production 0.31%, meals 0.97% and
deliveries 0.41%. The mean of per-seat delivery latencies rose 2.30 ticks.
Output increased in 25 seats, fell in 25 and tied in 43. Fifteen seats
made more meals, 22 made fewer and 56 tied. FFA gained 308 output units
and the teams fixture lost 227. Unreachable uncarried goods increased
from 152 to 193. Full flags are snapshots and failed supply attempts
can count repeated requests for a single item.

The ordinary tournament recorded no new metalworks or smelter orders.
Tool recovery was exercised by the targeted fixture. Quarry orders
increased from 88 to 100. New orders can include buildings lost to
combat. Neither a count of orders nor a change in settlement output on
a contested map isolates the benefit of a particular production choice.

### Stalls and territorial losses

The observer reports 4,800 ticks without new output, donkey births
or completions. A settlement can survive the loss of its only store
and make progress for a while. All five endpoint alarms were Der Ring
P3, all after an enemy destroyed the only HQ. No current depot can
dispatch a new crew or supply the remaining buildings. A new workplace
cannot repair this. The figures below identify every alarm at 100k.
The last column counts uncarried loads with no usable route.

| Scenario | Seed | HQ lost | Alarm | .3 output | .4 output | .4 deliveries | Ready / sites | Disconnected | Unreachable |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| FFA | 1234 | 54,809 | 64,175 | 936 | 678 | 1,064 | 12 / 2 | 14 | 11 |
| FFA | 42 | 54,601 | 59,373 | 744 | 667 | 1,040 | 8 / 1 | 9 | 16 |
| Teams | 1234 | 54,809 | 67,497 | 703 | 767 | 1,154 | 24 / 0 | 24 | 43 |
| Teams | 42 | 54,601 | 60,160 | 733 | 717 | 1,063 | 12 / 0 | 12 | 12 |
| Teams | 8675309 | 54,569 | 59,325 | 554 | 560 | 854 | 2 / 0 | 2 | 3 |

The two FFA stalls are regressions. All three team seats also stalled in
M016.3. Teams 8675309 P0 lost its HQ at 89,914 and had 34 disconnected
buildings and 58 unreachable goods. It had been quiet for 3,374 ticks
at the endpoint, below the alarm threshold. No player was formally
eliminated. Construction and supply can change the timing of expansion,
contact, combat and later RNG draws. No military policy was changed
to compensate for the losses.

### Protected checks

* Roman X P1's first quarry at (57, 58) again supplied 68 matched
  cut and receipt IDs. The control checked 103 military foundations
  and nine legal civilian sites inside military exclusions. The
  temporary 4,800-tick opening alarm cleared at 5,133. Output rose
  from 1,238 to 1,264 and deliveries from 1,735 to 1,772. Latency
  rose from 570.261 to 588.573 ticks. P1 finished with 66 posts
  and 3,368 land units versus 71 and 3,320.
* The private Roman II capture regression passed unchanged. All 56
  historical flag spacing cells matched [the original measurements](M016_1_FLAG_SPACING.csv)
  byte for byte. All 23 M016.3 adaptive corridor rows matched by field.
  The reverse and competing export tests passed.

## Determinism and migration

* Replayed M016.3 seed 1234 on solo, FFA and Roman X before editing.
  All 40 observer rows through 100k matched, including CRCs. The
  unchanged readers accepted their three 50k saves. Two M016.4
  continuations reproduced the same summaries, decisions, buildings
  and resources byte for byte. All seven automated seats made recent
  progress at 100k, including FFA P3. A different opening can change
  an outcome even when both continuations are deterministic.
* Reloaded each fresh FFA and teams match at 50k, and Roman VI and X
  at 25k. The runner compares typed state at restore. Seed 1234 FFA
  also ran uninterrupted. All 1,479 events and all four non-timing
  files matched the checkpoint run. A separate process starting from
  50k reproduced the 529-event suffix, state checksums and economic
  data. Only the test pilot's raw search work differed. Its cold M016.3
  road cache added three paths, three misses and 477 visited nodes.
  Roman X reproduced all four suffix files, including those counters.

### Roman IV private continuations

The original service, waterway and siege replays passed on the preserved
M016.3 build. Four exact checks initially failed on the new build.
Instrumented replays of each version showed P1 considering a replacement
quarry after exhaustion where M016.3 proposed only barracks. The new
orders can change later traffic and the sequence of shared gameplay
draws. The following updates are confined to tests.

* **Service.** The 36,477 full save CRC is still `d727599a`. Check the
  foundation at (99, 29) and an exhausted quarry at 36,481. At 36,621
  and 37,163 the CRCs changed from `cee76fa4` and `1520d990` to
  `e8af7826` and `1975df1c`. Keep all three restore comparisons.
* **Waterway.** P1 ordered a quarry at (103, 29) at 84,001. Fish 6897
  still crossed road 295 from store 28 to gold mine 155. It arrived
  at 86,575 instead of 86,034. The original recruitment, crossing,
  receipt, boat stock and restore checks remain. Also compare the
  target observed during the crossing to the flag at receipt.
* **Siege.** The order at (103, 29) occurred at 112,801 in this save.
  At 114,241 both versions ordered barracks at (89, 42). The siege
  still delivered and expended 31 stones, destroyed two posts, killed
  20 privates and one private first class, and left debris at five sites.
  Worker 282 still died at 112,962. The second post lost worker 395
  at 116,850 in place of 390 at 116,706. Two of ten misses struck the
  enemy flag at (89, 35). Check the flag, zero debris and unchanged
  ranks at both impacts. Add restores on either side of those hits and
  the second destruction. Retain all earlier checkpoints.
* **Airborne restore.** The same stone trajectory ending at (89, 33)
  lands at 114,402 instead of 114,834. The test follows the same
  substeps, landing and sprite. The timing constant is test-only.

## Work and performance

These are release measurements on the X270 (i5-6300U). The 48-match
figures sum decision thread time and search counters at 100k. The
construction category includes transport, production review, siting and
orders. The attack controller is unchanged. Timings depend on the
settlements that evolve and on other work on the machine. Compilation
overlapped some runs.

| Measure | M016.3 | M016.4 |
|---|---:|---:|
| Construction reviews | 38,172 | 37,796 |
| Construction CPU, seconds | 34.084 | 32.106 |
| Mean CPU per review, µs | 892.9 | 849.4 |
| Longest review, ms | 17.48 | 15.68 |
| Planner visits | 32,533,342 | 30,446,225 |
| Peak visits per review | 61,813 | 61,813 |
| Recorded path misses | 7,204 | 6,894 |
| Path nodes | 54,126,660 | 58,902,973 |
| Attack CPU for 180,000 decisions, seconds | 83.340 | 94.817 |
| Longest attack decision, ms | 264.85 | 240.77 |
| Worst wall tick, ms | 561.29 | 878.33 |
| Peak process memory, KiB | 26,684 | 26,824 |

Two more possible building kinds raise the conservative spatial visit
bound from 1,904,045 to 2,244,785 per due turn. The calculation is
`630 + 270 + 13 × 270 × 631 + 16 × (216 + 631) + 19 × 817`.
Road and trial budgets are unchanged. The review walks owned buildings,
depots and, for missing tools, outstanding shipments. It adds no world
scan. Visits exclude inventory and hiring checks, component indexing,
sorting, validation and cloning. The measured construction CPU fell,
while total decision CPU and path nodes rose. A single tick can still
exceed the 125 ms period.

### Sequential X270 controls

Repeated the [M016.3 seven-player case](M016_3_VERIFICATION.md) and
the `solo`, `scarce` and `rich` controls on each build at normal priority
without project builds or other tests running. Seed 1234, 100k ticks,
no renderer. The M016.3 seven-player summary matched the archived
summary, including all CRCs. All three solo summaries on each version
matched that build's tournament run.

| Seven players on KARTE07 | M016.3 | M016.4 |
|---|---:|---:|
| Output | 7,324 | 7,455 |
| Boards | 1,716 | 1,643 |
| Meals | 916 | 1,010 |
| Deliveries | 9,790 | 9,991 |
| Mean receipt latency in ticks | 669.43 | 510.87 |
| Full flags | 7 | 1 |
| Disconnected buildings | 8 | 10 |
| Unreachable uncarried goods | 8 | 8 |
| Assigned donkeys | 38 | 42 |
| Spatial planner visits | 1,189,334 | 1,180,581 |
| CPU for 2,919 construction reviews, s | 1.316 | 1.188 |
| Longest construction review, ms | 13.38 | 12.48 |
| CPU for 17,500 attack reviews, s | 2.664 | 2.695 |
| Longest attack review, ms | 29.04 | 31.68 |
| Headless ticks per second | 4,308.4 | 4,463.1 |
| Worst wall tick, ms | 29.58 | 32.24 |
| Peak process memory, KiB | 32,132 | 32,200 |

Both runs kept seven active settlements. M016.4 used 3.88 CPU seconds
on the two decision categories combined. Across the three separate
solo controls, construction CPU went from 1.142 to 1.034 seconds for
1,251 reviews. Normal-stock solo alone went from 176 to 185 ms with
497,904 visits in both runs. These are single paired measurements.

P3 accounted for a 91-board decline. At 38,546 P5 captured (112, 58)
and P3 lost the cutter at (114, 56). It lost another post at 39,122.
In the last two windows P3 made 50 meals each but no boards. It still
held 95 boards at 100k. Its average receipt time fell from 2,018 to
712 ticks. This average excludes freight that never arrived.

An instrumented replay matched the release summaries, decisions,
building and resource rows exactly. At 25k both cutters and the sawmill
were connected and working at 100. At 50k, 75k and 100k the surviving
cutter at (114, 53) was outside the depot's walking component. The
same eight log IDs filled flag 3 without destinations. The forester was
also disconnected. The staffed, connected sawmill at (112, 52) reported
missing logs. No duplicate mill appeared. The planner did not recover
this severed supply line. Whether a longer route was legally possible
remains unresolved.

P0 also missed both late meal windows, as in M016.3. Its connected
farm reported no field at every sample from 25k, and its fisher was
exhausted by 50k. It produced 49 fish and seven loaves in total and
still had 53 fish and 15 loaves in storage. The other five players
produced boards and meals in both windows.

## Reproduction

Use the [local installation settings](../README.md#verify), Bash and a
fresh directory outside the repository. For the matched shortage fixtures
the short test runs without installed data. The soak repeats the same
checks to 100k. The tournament uses the installed economy.

```sh
cargo test --locked --lib campaign::tests::production -- --nocapture
cargo test --release --locked --lib matched_production_soak -- --ignored --nocapture
export S2_DATA="$HOME/Games/siedler2"
cargo test --release --locked --lib roman_x_first_quarry -- --ignored --nocapture
runs=$(mktemp -d)
export S2_AI_SEEDS=1234,42,8675309 S2_AI_TICKS=100000 S2_AI_INTERVAL=25000
run_tournament() {
    cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
}
S2_AI_CHECKPOINT=50000 S2_AI_CASES=ffa,teams S2_AI_DIR="$runs/battle" run_tournament
S2_AI_CASES=solo,duel,islands,alpine,rich,scarce,cramped,granite,archipelago \
    S2_AI_DIR="$runs/open" run_tournament
S2_AI_CASES=roman1,roman2,roman3,roman4,roman5 S2_AI_DIR="$runs/roman" run_tournament
export S2_AI_SEEDS=1234
S2_AI_CHECKPOINT=25000 S2_AI_CASES=roman10,roman6 S2_AI_DIR="$runs/chapter" run_tournament
S2_AI_CASES=custom S2_AI_MAP=DATA/MAPS4/KARTE07.WLD S2_AI_CAST=0123456 \
    S2_AI_TEAMS=ABCDEFG S2_AI_DIR="$runs/seven" run_tournament
S2_AI_CASES=solo,scarce,rich S2_AI_DIR="$runs/control" run_tournament
S2_AI_CASES=ffa S2_AI_DIR="$runs/straight" run_tournament
S2_AI_CASES=ffa S2_AI_RESUME="$runs/battle" S2_AI_DIR="$runs/restored" run_tournament
S2_AI_CASES=roman10 S2_AI_RESUME="$runs/chapter" S2_AI_DIR="$runs/xrestore" run_tournament
awk -F, 'NR==1 || $3==25000 || $3==100000' \
    "$runs"/{battle,roman,open,chapter}/summary.csv > "$runs/paired-input.csv"
python3 tools/ai_compare.py "$baseline/M016_3_RESULTS.csv" "$runs/paired-input.csv" \
    --columns allies,output,deliveries,delivery_ticks,boards,meals,disconnected,quiet_ticks \
    > "$runs/paired_seats.csv"
```

Set `baseline` to the external M016.3 measurements directory before
running the comparison. For the sequential measurements run the
`seven` and `control` commands on each build with separate output
directories after other checks have finished. The first 48 matches use
16 scenarios and all
three seeds. The two extra chapters use one seed. To check the sustainable
control directly from those runs, use cumulative increments.

```sh
python3 - "$runs/open/summary.csv" <<'PY'
import csv, sys
with open(sys.argv[1]) as f:
    data = {(x["seed"], int(x["tick"])): x for x in csv.DictReader(f)
            if x["case"] == "solo" and x["player"] == "0"}
for seed in ("1234", "42", "8675309"):
    for tick in (75000, 100000):
        for product in ("boards", "meals"):
            delta = int(data[seed, tick][product]) - int(data[seed, tick - 25000][product])
            print(seed, tick, product, delta)
            assert delta > 0
PY
```

For migration, run the following first command on the M016.3 build,
then the second on M016.4 in the same shell. Preserve the same map
files and the `runs` directory. The private envelopes include the
native save, pilot state and benchmark measurements.

```sh
S2_AI_CASES=solo,ffa,roman10 S2_AI_CHECKPOINT=50000 S2_AI_DIR="$runs/prev" run_tournament
S2_AI_CASES=solo,ffa,roman10 S2_AI_RESUME="$runs/prev" S2_AI_DIR="$runs/migrated" run_tournament
```

## Installation and release verification

* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `git diff --check` passed. `cargo test --locked` passed 510 with
  200 ignored. Development and test builds disabled incremental
  compilation and debug symbols.
* `cargo test --release --locked -- --include-ignored --nocapture`
  passed 710 with zero failures (620 library, 58 binary, 31 installation
  and one routing test). This includes campaign restrictions, diplomacy,
  barriers, transport, save compatibility and the four revised replay
  checks. The final siege run checked 26 restores.
* Used the installed German and English data, external SC-55 bank
  and copies of nine private saves (defeat, occupation, stranded,
  seafaring, expedition, service, waterway, input and siege).
  Environment-gated tests can return without a fixture. The optional
  soldier, dispatch, four-port trade, five-port archipelago and
  three-service direct route saves were unavailable. Those continuations
  remain unverified.
* All 31 additional [installation commands](../README.md#verify)
  and traces returned success. They included large economy, maritime,
  congestion, freight cuts, 100k Free Play, Roman II and Roman X,
  Roman IV waterway, input and siege, motion, frame costs and OpenGL
  readback under Xvfb. The separate Roman IV service test advanced
  100k steps from 36,363 with 21 restores. Roman X reported no rejected
  orders at 100k.
* `cargo build --release` produced `target/release/settlers2-rs`
  for Linux x86_64. SHA-256
  `41bf72a13c0516291290bc303aa77d7523fb2d18fa807182f56420f2101e6ab6`
  matches the executable exercised under Xvfb with disposable XDG state.
  Ran `target/release/settlers2-rs --campaign 10 --windowed --resolution 640x480 --silent`,
  dismissed the introduction, saved slot 1 at tick 74, restored it
  at 74, saved slot 2 at 125 and exited at 157. All 31 original German
  and 41 native save directory file checksums matched after the run.
  Manual play on the player's display remains open.

The external review directory contains `shortages.csv`, `matches_48.csv`,
`paired_seats.csv`, `windows.csv`, `totals.csv`, migration and continuation
tables, detailed observer rows and the sequential timing records. It
contains no game files or private saves. The working tree includes
pre-existing uncommitted changes. No files were staged or committed.
