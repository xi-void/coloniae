# M016.5 · Survey and extraction

29 December 2026 · [Exit tests](MILESTONES.md#ai-stages-and-review-gates) · [M016.4](M016_4_VERIFICATION.md) · [AI architecture](M016_AI_ARCHITECTURE.md)

## Starting point and evidence

**Observed native behavior.** The [M016.1 baseline](M016_1_AI_BENCHMARKS.md)
had no completed mines in 48 games. M016.4 could feed an existing mine
and diagnose missing ingredients. Its [shortage controls](M016_4_VERIFICATION.md#matched-shortages)
provided mines at scenario start. No proposal sent a geologist or
founded a mine. A rival could use the existing specialist dispatch
code, but the campaign advanced field assignments only at home.
The home interaction and dispatch save records also omitted rival
assignments, signs and orders. Both gaps mattered before adding orders.

**Verified original behavior.** The [handler review](ARCHAEOLOGY.md#m0165--survey-and-extraction--29-december-2026)
and [M012 expedition investigation](M012_EXPEDITIONS.md) cover the
flag order, worker, digging and sign lifetime. A mine searches the
center and two rings. It needs one alternative meal. The
[Gold controller](M016_1_GOLD_AI.md) has access to hidden deposit
totals. That privilege is excluded here. No fresh DOS timing comparison
or claim of strategic equivalence is made.

**Secondary-reference behavior.** Rechecked RttR `ae98f3f48`,
`libs/s25main/ai/aijh/Jobs.cpp:236–240` on sending a geologist after
construction. Widelands `c5ceba0488`, `src/ai/defaultai.cc:1490–1497`
can inspect resources directly. Both AI sources have GPL v2 or later
notices. See the [RttR](M016_1_RTTR_AI.md) and [Widelands](M016_1_WIDELANDS_AI.md)
comparisons. No code, asset, starting advantage, survey rules or
visibility shortcut were imported.

## Decisions and limits

**Intentional engineering deviation.** A due [construction turn](../src/logistics/campaign/computer.rs)
first gives the M016.3 road repair logic an opportunity. The
[M016.4 review](../src/logistics/campaign/computer/production.rs) counts
construction commitments and available supplies in a depot's walking
component. A mine needs permission, a staffable job, its actual board
cost, a meal and room in the construction queue. A housed miner or a
helper who can be equipped qualifies. The same test applies to a
geologist before planning a survey. Hiring and shipment remain subject
to ordinary later competition for workers, equipment and stock.

* Rank an actual input shortage, then replacement of a spent mine,
  then lower accessible stock, in stable order. Keep at most one
  unexhausted investment per kind, including sites and idle or cut
  producers. A first mine can start with one meal. When adding another
  line, budget six available meals per line including the new one.
  This uses the production review's low-food threshold. It is a planning
  preference only. No goods are reserved or created by the review.
* Rotate through local depots and occupied garrisons. Inspect owned
  mountain sites in nine rings. Apply ordinary site checks, prefer
  a reachable flag within two steps, then larger unexplored patches
  and shorter walks. A survey can split a local land road or build a
  legal flag and access road at a prospective entrance. Check carrier
  headroom. Trial new links through the normal construction and road
  code. A district gets at most three access attempts. Rotate fallback
  choices so an inaccessible top score cannot hide every other plot.
* Queue one ordinary geologist order at a time. Record coverage only
  once the worker reaches the flag. Keep the owned mountain cells
  within two steps as visited. A failed outward journey covers nothing.
  The existing field worker still chooses actual dig positions with
  gameplay RNG. A visit samples the area and can miss a small deposit.
  New owned sites outside the visited area can justify a new trip.
  The bounded district review still looks for changed land.
* Record a dated find only when an actual sign appears. Its strength
  is one of three classes. The planner stores no remaining quantity.
  A blank or water sign displaces any older mineral report at that
  position. Fading signs do not cause another trip. The same worker
  phase runs on a rival's own network without home discoveries, letters
  or campaign triggers.
* Rank legal foundations by material priority, total sign weight
  (one through three per matching observation in extraction range),
  entrance reuse, distance and coordinates. A sign must be on currently
  owned land. The worker, road, mine, board bill, delivery and production
  all belong to the simulation. Only a failed extraction after food is
  available removes the matching reports within reach and releases
  the commitment. A food shortage alone never proves depletion.

The [planner](../src/logistics/campaign/computer/mining.rs) adds no
gameplay RNG draw of its own. Real work can change later draws and
therefore traffic and combat. No changes were made to attack decisions,
treaties, campaign permissions, CPU barriers, geology, food alternatives,
travel times or production rules. The controller does not demolish
spent mines. A second site can fail for lack of another miner or pick.
A report can be stale and the six-meal budget cannot establish steady
food throughput.

## Controlled extraction

The [two-ridge test](../src/logistics/campaign/tests/mining.rs) isolates
the opponent in seat 1. Its stock includes two builders, 24 helpers,
one hammer, two picks, 32 boards and 60 loaves. The scenario enables
only the mine type being tested. Each ridge has seven one-unit deposits
with centers eleven steps apart. Nothing preplaces a sign, worker on
the map, flag near the rock, road or mine. The fixture uses synthetic
production scripts. The tournament below uses installed Gold scripts.

The test checks departure, physical motion away from the HQ, digging,
a matching sign within two of the foundation and legal ownership. The
first foundation must precede exhaustion and the second must follow
it. Each receipt requires the disappearance of exactly one observed
mine load in the same step as a one-unit increase in warehouse stock.
The mines must be more than four steps apart, excluding overlap.
The test records the source coordinates and ware ID for both first
receipts. It checks that a rival's survey never sets the home mission's
discovery marker. Save, encode, decode, re-encode, resume and compare
typed state with an uninterrupted twin during the order, digging and
exhaustion. The short iron test runs to 35k.

**Negative controls.**

* Identical worlds with rich iron and empty rock on seed 42 gave
  identical command outcomes, rival state, roads, workers, inventory
  and simulation through the last tick before the first differing sign
  at 528. Neither had founded a mine when that sign appeared.
* The barren map issued two orders, the last at 2,401. Both areas
  were sampled, with 30 signs at peak. All had expired before restoring
  at 25k. No further order appeared through 40k. The geologist was
  back in stock and all boards and picks remained. A separate control
  withholds the eastern district in both ownership views until 20k.
  After the new claim the same planner discovered iron, founded one
  eastern mine and delivered ore by 35k.
* Independently remove the permission, hammer, pick or all meals.
  No survey order, recorded visit, foundation or extraction in 5k.
  A malformed inner version and a bad survey length fail decoding even
  with a recomputed outer CRC.

**Results.** Twelve runs to 250k, four minerals per seed. Timing was
identical across materials for a given seed. The two mines were at
(25, 19) and (35, 19). The first receipt was ID 7 and the second
source's first receipt ID 27. All times are simulation ticks.

| Seed | Walk | Dig | Matching sign | Found | Receipt | Exhaustion | Found again | Next source receipt |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 1234 | 47 | 157 | 498 | 721 | 3,671 | 7,581 | 8,161 | 11,176 |
| 42 | 47 | 157 | 528 | 721 | 3,671 | 7,581 | 8,401 | 11,416 |
| 8675309 | 47 | 172 | 543 | 721 | 3,671 | 7,581 | 8,401 | 11,416 |

In every run both mines ultimately reported exhaustion. Fourteen
withdrawals matched fourteen consumed loaves, fourteen products
and fourteen units added to the warehouse, with no outstanding
mineral shipment. The test reconciles the resource plane independently
of planner observations. It also checks eight boards spent, a single
hammer and two picks equipped, and the geologist back in stock.

## Matched tournament

Repeated all 16 scenarios on seeds 1234, 42 and 8675309 through
100k. Compare the same 93 automated seats. Exclude 15 idle campaign
homes. Keep Roman VI and X on seed 1234 separate. The 228 paired rows
at 25k and 100k include the extra chapters and passive players.
All treaty masks matched. Metrics follow the [observer definitions](M016_1_AI_BENCHMARKS.md).
Latency averages seat means and omits outstanding goods. Active mines
are staffed and unexhausted. They can still be short of food.

| Measure | .4 at 25k | .5 at 25k | .4 at 100k | .5 at 100k |
|---|---:|---:|---:|---:|
| Seats completing a mine | 0 | 55 | 0 | 78 |
| Seats receiving mine output | 0 | 49 | 0 | 78 |
| Active mines | 0 | 90 | 0 | 143 |
| Exhausted mines still present | 0 | 23 | 0 | 203 |
| Coal produced | 0 | 803 | 0 | 6,211 |
| Iron ore produced | 0 | 517 | 0 | 4,506 |
| Gold produced | 0 | 205 | 0 | 1,697 |
| Stone from all sources | 2,133 | 2,347 | 6,590 | 8,403 |
| Mine receipts matched by ID | 0 | 1,731 | 0 | 13,824 |
| All output | 25,509 | 26,969 | 110,629 | 131,648 |
| All deliveries | 42,416 | 45,564 | 151,728 | 188,901 |
| Receipt latency in ticks | 466.93 | 480.39 | 406.40 | 472.32 |
| Boards produced | 6,131 | 6,080 | 24,685 | 24,613 |
| Meals produced | 2,729 | 2,693 | 13,784 | 15,952 |
| Food inventory | 5,468 | 3,583 | 15,676 | 4,292 |
| Full flags | 0 | 0 | 19 | 13 |
| Disconnected buildings | 13 | 1 | 190 | 172 |
| Unreachable uncarried goods | 0 | 0 | 193 | 141 |
| Failed supply attempts | 8 | 245 | 5,094 | 13,078 |
| Open sites | 165 | 192 | 4 | 21 |
| Stalls at sample | 0 | 0 | 5 | 4 |

For the [M016.1 baseline](M016_1_AI_BENCHMARKS.md) at 100k the same
seats had zero completed mines, 94,483 products, 129,490 deliveries,
23,754 boards, 7,784 meals and eight stalls. M016.5 increased output
by 19.0% and deliveries by 24.5% over **M016.4**. Output improved for
73 seats, fell for five and was unchanged for 15. The ore-free rich,
scarce, cramped and archipelago controls account for those 15. They
issued no surveys and retained the previous save CRCs.

All 78 other seats had a geologist, a matching mineral discovery, a
completed mine and a matched receipt. The last first receipt occurred
at 60,685 (duel seed 1234 P0). On the synthetic granite map surface
rocks initially obstruct construction. The quarry opened space. All
three seeds later ordered a survey at (39, 22) and founded at (38, 21).
First receipts were at 39,777, 36,729 and 40,657 respectively. These
mines supplied 47, 40 and 48 stones. The first two seats had no food
in inventory at 100k. All three kept making goods.

There were 699 orders, 699 departures, 9,656 signs and 5,353 mineral
signs. Of 381 mine foundations, 375 reached completion and 366 supplied
at least one matched receipt. Of 208 exhaustion events, 161 were
followed by a new same-type site that delivered to that owner by 100k.
A demolished mine drops out of the endpoint census. No recorded
exhaustion came from a mine with zero prior output.

For every receipt join the creating event by case, seed, player, ware
ID and mine coordinates. Check that creation preceded receipt. Of
14,031 observed mine loads, 13,824 matched. These included 6,122 coal,
4,439 iron ore, 1,654 gold and 1,609 stone. Their mean travel time
from cargo creation was 689.3 ticks. The remaining 207 lack an observed
receipt at the cutoff. The observer requires a surviving source at
receipt, so this gap can include source loss as well as outstanding
freight. Production counts include completed batches before shipment.
The 14,137 meal debits include batches still in progress.

### Costs to the economy

Mean delivery latency rose 16.2%. FFA 1234 P3 and islands 8675309 P0
accounted for 4,984 and 4,655 failed supply attempts. The counter
includes failed construction sourcing and retryable industrial routes
over the current cost budget. It can count the same need repeatedly.
The islands seat had zero unreachable uncarried goods at 100k. The
FFA seat still had nine. A full delivery count cannot diagnose the
individual blocked order.

Food inventory declined in 75 seats. Eighteen ended with fewer than
six meals. Eleven produced no new meal in the last 25k compared with
nine in M016.4. More ore did not produce new iron bars in these 48
matches. Further downstream demand, recruitment and military strategy
remain separate. All three solo controls retained positive output of
both boards and meals in each late window.

| Solo seed | Boards 50–75k / 75–100k | Meals 50–75k / 75–100k | .4 → .5 final food | .4 → .5 deliveries |
|---|---:|---:|---:|---:|
| 1234 | 74 / 75 | 61 / 61 | 241 → 9 | 2,130 → 2,614 |
| 42 | 74 / 75 | 62 / 59 | 232 → 81 | 2,087 → 2,415 |
| 8675309 | 74 / 75 | 60 / 61 | 235 → 9 | 2,107 → 2,556 |

Fifteen foundations lacked a matched receipt. Eleven were ordered after
94k. One early Alpine site (seed 42 P2, 59, 67) never completed. That
settlement lost territory and a replacement at (61, 70) completed at
40,557. The other three early sites were FFA 1234 P3 (60, 119), FFA
42 P3 (58, 119) and teams 42 P3 (56, 120). These reached completion
but produced no observed load. All three settlements suffered network
losses. The aggregate observations do not establish which individual
worker or delivery failed. Each settlement still received output from
other mines.

### Stalls and losses

All four 100k alarms followed loss of the only HQ. No depot remained
to dispatch or supply the surviving workplaces. None of the four seats
was formally eliminated. This counts 4,800 ticks without new output,
donkey births or completions. No other automated seat in the 48 games
tripped this alarm even temporarily.

| Scenario | Seed | Player | HQ lost | Alarm | .4 → .5 output | Deliveries | Disconnected | Unreachable |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| FFA | 42 | 1 | 93,082 | 97,821 | 1,227 → 1,295 | 2,010 | 23 | 19 |
| FFA | 8675309 | 3 | 54,473 | 57,707 | 1,231 → 697 | 1,069 | 6 | 9 |
| Teams | 1234 | 3 | 54,505 | 59,229 | 767 → 779 | 1,211 | 4 | 9 |
| Teams | 8675309 | 3 | 54,793 | 67,463 | 560 → 817 | 1,236 | 5 | 17 |

The two FFA losses are new. Of the [five previous stalls](M016_4_VERIFICATION.md#stalls-and-territorial-losses),
the last two rows stalled again. FFA P3 on seeds 1234 and 42 and
teams P3 on 42 retained their depots and were active at 100k. Teams
42 P3 still had 19 disconnected buildings and 35 unreachable goods.
Changed construction, traffic and random draws also change contact
and battles. This comparison cannot attribute survival to ore supply.

### Installed Alpine run through 250k

Extended AKARTE07 seed 1234 without a checkpoint. All three settlements
delivered from replacements and were still producing at the end.
Of 30 completed mines, all delivered. There were 26 exhaustion events.
In 22 cases another foundation of that type later supplied the same
owner. The other four ended without a subsequent same-type receipt by
250k. Of 1,290 observed new loads, 1,284 had a matching receipt. The
six unmatched loads are excluded from delivery counts. Receipts comprised
456 coal, 375 stone, 238 iron ore and 215 gold.

P1 ordered a survey at (83, 15) on tick 1. The geologist left on 47
and reported coal at (84, 14) on 322. P1 founded the mine at (83, 14)
on 481 and completed it on 2,541. Ware 35 appeared on 3,405 and
arrived on 3,581. The first mine supplied 77 loads. A subsequent
expedition from (84, 34) found coal at (82, 37) on 41,340 and
(85, 37) on 41,714. The first mine ran out on 68,205. Its last load
arrived at 68,398. P1 used the remembered reports to found another at
(83, 37) on 68,401. Ware 1,922 from that source arrived at 73,202.
This distinguishes a new source from the previous mine's final shipment.
At 250k P1 had twelve exhausted mines and no active mine. Continued
food and timber production alone cannot establish continued extraction.

## Determinism and private continuations

The preserved M016.4 release runner first repeated solo, free-for-all
and Roman X with seed 1234. All 40 summary rows matched the archived
M016.4 observations including save CRCs. The [v17 wrapper](NATIVE_SAVES.md#surveys-v17)
is conditional. Old campaigns start without remembered computer
surveys. Existing human field work uses the old records. Actual
evidence and active rival assignments survive reload.

* Repeated the three M016.4 continuations from 50k twice through 100k.
  All four non-timing CSVs matched byte for byte. All seven automated
  seats had made progress within the last 115 ticks.
* Restored each new FFA and teams run at 50k and Roman VI and X at 25k,
  comparing typed state at the checkpoint. Repeated FFA 1234 without
  interruption and again in a separate process starting at 50k. All
  3,737 events matched, including 1,907 after 50k. Save CRCs, building,
  resource and economic rows matched. Two rows differed in path counts,
  misses and nodes because the [negative road memo](M016_3_VERIFICATION.md)
  starts cold on load.
* A fresh process resumed Roman X from 25k with all 1,253 subsequent
  events, CRCs and non-timing rows identical. Both extra chapters together
  produced 26 completed mines and 723 matched mineral deliveries. All
  four rivals made recent progress. P1's temporary opening alarm in
  Roman X cleared at 5,133.

### Roman II capture regression

Resumed the private 53,567 save for the immediate and delayed
single-soldier attacks and the six-soldier attack. Times below are
offsets from the save. P1 launched at 46 and the impact at 115 killed
one soldier. A geologist was out at 240. Gun stock rose from three
to four on 378 instead of 369. Retained the 654, 606 and 558 first
captures including cargo still on the delayed wave's junction at 605.
The six-soldier wave still destroyed the HQ at 883 with 272 workers
at the site in the trace. The second post fell at 1,645 instead of
1,613. The test checks the departing geologist and adds restores
at 240, 377 and 378. Existing checkpoints surround both second-capture
timings. No attack, projectile, evacuation or delivery logic changed.

### Roman IV regressions

The simulation still consumes its shared gameplay draws in order.
A different schedule of work can change a later draw or the next
available carrier. Rechecked the actual events before updating the
affected regression tests. No production, combat or rendering rule
was adjusted to fit a replay.

* Service save at 36,363. The first two full-save CRCs stayed
  `d727599a` at 36,477 and `e8af7826` at 36,621. The replacement quarry
  at (99, 29) was present at 36,481. At 37,163 P1 had a real geologist
  en route to (105, 46). The CRC changed from `1975df1c` to `eb251c40`.
  Verify the expedition, all three CRCs and restored state.
* Waterway save at 83,561. Both boatmen still left at 83,567.
  Road 229 entered service at 83,586. Road 295 followed at 84,032,
  two ticks later than M016.4. Ware 6897 no longer followed the mine
  route. Earlier fish went to the harbor. Fish 6903 crossed road 295
  from store 28 to gold mine 155 and arrived at 86,242. Mine stock
  rose from zero to one and inbound fell from one to zero. The test
  still checks both water directions, absence of a walking path,
  boat stock, the same recipient across the crossing and reloads.
* Siege save at 112,386. In 5,000 ticks there were 31 stone deliveries,
  launches and impacts. One post fell. Of 24 casualties, 23 were
  privates and one a private first class. Worker 282 still died at
  112,962. The seven misses included repeat landings and one flag
  at (89, 43) with a pre-existing stone decoration in the home view.
  The last impact at 116,994 left the flag, decoration and ranks
  intact. The independent clean flag test still requires zero debris.
  The ledger verified 26 restores. The first landing at (89, 33)
  moved from 114,402 to 115,842. The existing airborne, redraw and
  map-sprite checks used the same pennant and saw 56 of 60 stone pixels.

### Other protected behavior

* Roman X 1234 P1's first quarry at (57, 58) again supplied 68 matched
  cut and receipt IDs. Ware 55 was cut at 8,962 and received at 9,245.
  The barrier regression checked 90 legal military foundations and nine
  civilian foundations inside military exclusions. At 100k P1's output
  rose from 1,264 to 1,466 and deliveries from 1,772 to 2,193. Mean
  latency went from 588.573 to 666.264 ticks. P1 held 59 posts and
  3,275 units of land, down from 66 and 3,368.
* All 56 [flag-spacing cases](M016_1_FLAG_SPACING.csv) remained byte
  identical. The adaptive road control passed all 23 cases. The
  [four matched capacity tests](M016_4_VERIFICATION.md#matched-shortages)
  repeated through 100k. The feasible tool, road cut, dry well and
  capacity controls produced 132, 133, 133 and 496 iron ore respectively.
  Their scripted mines still require food and actual delivery.

## Work and performance

X270, i5-6300U, release builds. The 48-match measurements include
concurrent compiles and other runs. CPU is measured on the decision
thread. The construction category includes all siting, road repair,
production review, surveys and orders. Time spent later simulating
the actors belongs to the ordinary tick. Measurements are descriptive.
Different settlements change the work of the unchanged attack planner.

| 48 matches at 100k | M016.4 | M016.5 |
|---|---:|---:|
| Construction reviews | 37,796 | 38,185 |
| Construction CPU, seconds | 32.106 | 41.504 |
| Mean CPU per review, µs | 849.45 | 1,086.93 |
| Longest review, ms | 15.68 | 26.75 |
| Spatial planner visits | 30,446,225 | 35,565,276 |
| Maximum visits per review | 61,813 | 62,083 |
| Recorded path misses | 6,894 | 9,667 |
| Path nodes | 58,902,973 | 53,136,972 |
| Attack CPU for 180,000 decisions, seconds | 94.817 | 91.977 |
| Longest attack decision, ms | 240.77 | 407.03 |
| Worst wall tick, ms | 878.33 | 1,129.59 |
| Peak process memory, KiB | 26,824 | 26,600 |

The spatial visit bound per due review rises from 2,244,785 to
2,252,636. The increase is 270 candidate cells, up to 19 observations
per candidate and three additional 817-node link searches. No world
scan or wall-time budget enters the planner. The bound excludes
inventory and hiring checks, maintenance of components, sorting,
simulation of workers and cloning for trial edits. The construction
CPU total rose 29.3%. The slowest match still averaged 1,509 ticks
per second. An individual tick can exceed the 125 ms period.

### Sequential seven-player control

Ran both builds consecutively with no other project processes active,
seed 1234 on KARTE07, normal stock, 100k ticks. The M016.4 summary
matched its archived file byte for byte. Every M016.5 seat received
mine output. All seven made fresh boards and meals in both late
windows. P3 made 62 and 64 boards after making none in those windows
in M016.4. The battle and resulting territory differed. This does
not isolate a repair of the old severed route. P0 ended with no food
in inventory and P6 with two meals. Neither run ended with a stall.

| Measure | M016.4 | M016.5 |
|---|---:|---:|
| Output | 7,455 | 10,253 |
| Deliveries | 9,991 | 14,096 |
| Mine receipts | 0 | 1,440 |
| Boards | 1,643 | 1,747 |
| Meals produced | 1,010 | 1,459 |
| Food remaining | 1,136 | 122 |
| Mean receipt latency in ticks | 510.87 | 443.63 |
| Disconnected buildings | 10 | 3 |
| Unreachable uncarried goods | 8 | 0 |
| Land | 14,733 | 13,191 |
| Spatial planner visits | 1,180,581 | 1,152,599 |
| Construction CPU for 2,919 reviews, seconds | 2.028 | 1.541 |
| Attack CPU for 17,500 decisions, seconds | 5.136 | 5.022 |
| Headless ticks per second | 1,689.4 | 2,613.6 |
| Worst wall tick, ms | 66.35 | 62.33 |
| Peak process memory, KiB | 31,812 | 26,848 |

These timings are a single pair on a shared machine. Even M016.4's
identical simulation ran more slowly here than in the previous report.
Do not infer a general speedup from this control.

## Verification and release

* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `git diff --check` passed. `cargo test --locked` passed 516 with
  201 ignored. Development and test profiles omitted debug symbols.
* After the Roman II trace correction, reran
  `cargo test --release --locked -- --include-ignored --nocapture`
  with two test threads under Xvfb. All 717 passed, comprising 627
  library, 58 binary, 31 installation and one routing test. The changes
  after the tournament concerned regression assertions and fixtures
  only. No planner or simulation rule changed between those runs.
* Used the installed German and English data, external SC-55 bank
  and private copies of nine saves covering defeat, occupation,
  stranded workers, seafaring, expedition, service, ferry, input and
  siege. Tests with absent environment variables can return early.
  Five optional continuations remain unverified. These require the
  soldier, dispatch, four-port trade, five-port archipelago and
  three-service direct route fixtures.
* All 31 additional [installation commands](../README.md#verify) and
  traces exited successfully, including congestion, maritime, freight
  cuts, the large economy, 100k Free Play, Roman II and X, Roman IV
  input and siege, motion, frame cost and GL readback. Roman X reported
  zero rejected orders at 100k. The Roman IV maritime run from 36,363
  to 136,363 performed 21 restores.
* `cargo build --release` produced `target/release/settlers2-rs`
  for native Linux x86_64. SHA-256
  `37d31aa8069c9c1313fb7fe1cfc4d130a18ee53baded12eec908caa87e6005db`.
  Launched the final executable under Xvfb with disposable XDG state,
  `--campaign 10 --windowed --resolution 640x480 --silent`, and again
  with `--campaign 3`. Dismissed the introduction, saved slot 1 at 74,
  loaded at 74 and saved slot 2 at 124 in both cases. Roman X exited
  at 157 and Roman III at 156. Both Roman III slots had valid outer
  CRCs and version 17 around version 6. All 31 original German and
  41 native save directory checksums matched. Manual play on the user's
  display remains open.

The external review directory contains paired data, the full observer
tables, site and receipt ledgers, migration comparisons and the separate
Alpine and seven-player runs. No saves or copied game content are included.

## Reproduction

Use the [installation settings](../README.md#verify) and a private
directory outside the repository. Set `baseline` to the archived M016.4
measurements directory. The long extraction test needs no installation.

```sh
cargo test --locked --lib campaign::tests::mining -- --nocapture
cargo test --release --locked --lib extraction_soak -- --ignored --nocapture
export S2_DATA="$HOME/Games/siedler2"
cargo test --release --locked --lib roman_x_first_quarry -- --ignored --nocapture
cargo test --release --locked --lib matched_production_soak -- --ignored --nocapture
cargo test --release --locked --lib ai_flag_spacing -- --ignored --nocapture
cargo test --release --locked --lib adaptive_corridors -- --ignored --nocapture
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
S2_AI_CASES=roman10,roman6 S2_AI_CHECKPOINT=25000 S2_AI_DIR="$runs/chapter" run_tournament
S2_AI_CASES=alpine S2_AI_TICKS=250000 S2_AI_DIR="$runs/long" run_tournament
S2_AI_CASES=ffa S2_AI_DIR="$runs/straight" run_tournament
S2_AI_CASES=ffa S2_AI_RESUME="$runs/battle" S2_AI_DIR="$runs/restored" run_tournament
S2_AI_CASES=roman10 S2_AI_RESUME="$runs/chapter" S2_AI_DIR="$runs/xrestore" run_tournament
S2_AI_CASES=custom S2_AI_MAP=DATA/MAPS4/KARTE07.WLD S2_AI_CAST=0123456 \
    S2_AI_TEAMS=ABCDEFG S2_AI_DIR="$runs/seven" run_tournament
awk -F, 'NR==1 || $3==25000 || $3==100000' \
    "$runs"/{battle,roman,open,chapter}/summary.csv > "$runs/paired-input.csv"
python3 tools/ai_compare.py "$baseline/M016_4_RESULTS.csv" "$runs/paired-input.csv" \
    --columns allies,output,deliveries,delivery_ticks,boards,meals,disconnected,quiet_ticks,active_mines,exhausted,minerals,discovered \
    > "$runs/paired_seats.csv"
```

For migration run the old build with `S2_AI_CASES=solo,ffa,roman10`,
seed 1234 and a 50k checkpoint. Run the new build twice from those
files with `S2_AI_RESUME` and separate new output directories. Compare
summary, buildings, decisions and resources. Keep all checkpoint files
private. Benchmark saves include the test pilot and old observer state.

The test-only decision stream records `survey` at the flag and
`geologist` with the departing worker ID. For `sign` divide the value
by three. The quotient selects iron, gold, coal, granite, water or
blank from zero to five and the remainder is size. Use `found_*`,
`ready_*` and `mine_exhausted` for the site timeline. Match `mined` and
`mineral_received` by owner, source and ware ID in a single match.
The summary's discovery count samples live signs only. The evaluator's
access to hidden terrain for coverage metrics never reaches the planner.
