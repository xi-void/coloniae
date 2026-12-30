# M016.8 · Military economy and recruitment

30 December 2026. Comparison with [M016.7 recovery](M016_7_RECOVERY.md)
at `4d8657fe57264df1c9956c0f58bed51dbbc21717`. All game files and
private saves stay outside the repository.

## Roman IV investigation

On *Auf hoher See* (`MISS203.WLD`), seed 1234, seat 0 is passive.
Rivals 1 and 2 have separate depots. The first 300,000-tick replay
with the M016.7 executable, including the native restore at 150,000,
reproduced 39 summaries including hashes, 38,821 events, 1,248 building
rows and 1,209 resource rows exactly. The final checksum was `533c6fb0`.

### A lost entrance

The [earlier gate trace](M016_7_RECOVERY.md#roman-iv-still-has-a-cut-frontier)
and repeated event log establish the following order.

| Tick | Observation |
|---:|---|
| 33,121 | Rival 1 orders its first survey. |
| 40,509 | The first iron mine finishes. |
| 41,997 | Rival 2 finishes the Fortress at (106, 58). Completion alone does not move the border. |
| 42,241 | Rival 1 starts the coal site at (104, 49). The road runs from (104, 48) via (105, 48) and (105, 49) to (105, 50). All four tiles belong to rival 1. |
| 42,303 | A builder is assigned. One board is inbound. |
| 42,352, 42,367, 42,399, 42,400 | Four physical construction loads leave. |
| 42,701 | A general occupies rival 2's Fortress. The entrance at (105, 50) changes owner. The mine tile stays friendly, the road is severed and the assignment clears. No board has arrived. |
| 50,000 and 150,000 | The gate has no legal land approach from the home network even without the normal search radius. Incoming commitments have cleared. |
| 300,000 | No builder or board reached the site. No coal was extracted. |

The territorial cleanup evaluates the building footprint separately
from roads. A surviving workplace protects its flag. The computer's
maintenance pass examines unserved components before new construction,
including alternative junctions and cargo. It can only attach to owned
land. The isolated flag was ineligible. A wider search or more carriers
could not repair that. The economic review excluded the site from local
builder demand but continued to count it as a committed mine. Additional
coal capacity required a productive existing line. The stranded site
could never demonstrate that output.

### Recruitment and delivery ledgers

The trace is keyed by seat and ware ID. Count physical arrivals once.
For example, rival 1's coal 312 had two departure attempts at 14,559
and 14,703 and a single armory receipt at 16,421. Counting dispatches
would have produced a spurious 41st coal.

* **Rival 1** started with 40 coal. The mint, smelter and armory were
  ready at 11,421, 12,669 and 13,725. They reserved and received
  16, 8 and 16 coal respectively. The last reservations were at
  20,241, 19,919 and 20,447. Their last receipts were at 22,184,
  21,935 and 20,793. Of 14 ore delivered to the smelter, eight became
  iron. The armory received 22 iron and spent 16. The mint spent 16
  gold and the Academy received all 20 coins including initial stock.
  The last shield and sword reached HQ at 24,761 and 25,428. Beer
  receipts at 25,315 and 26,883 permitted the last two recruits at
  25,438 and 27,118. Another six beers arrived through 44,418. The
  final store held 185 ore, one iron, one sword and no shield.
* **Rival 2** opened the first coal mine at 2,541, a farm at 7,389,
  mill at 8,397, armory at 18,093, brewery at 27,117 and another farm
  at 32,301. All 27 swords, 27 shields and 15 beers produced arrived
  at HQ. The smelter received 60 ore and 60 coal and made 54 iron.
  The armory received 60 iron and 60 coal. The mint took 30 coal and
  24 gold. Of 32 training deliveries, the Academy got 30 and an
  ordinary guardhouse got two. The last brewery grain arrived at
  116,069, its last water at 116,589 and the last beer at HQ at
  117,009. Recruitment ended at 117,118. Sword receipts continued
  through 122,273. The mill received 369 grain through 298,620,
  against 15 for brewing. All 15 brewery shipments came directly
  from producers. Only ten grain reservations originated at a store,
  all for the mill. Grain did not accumulate at HQ. The planner
  required twelve free meals before yielding the mill to brewing and
  stopped brewing below three meals with little grain. Across the
  last eight 25k samples the depot held at most five loaves. The
  economy kept feeding extraction while accumulating 151 coal, 205
  ore, nine iron, seven swords, six shields and 497 water in storage.

Both HQs started with eight beers, three swords and two shields.
Two recruits trained at tick 238 on each side. Each subsequent
recruit consumed one of each. Each HQ had 1,250 opportunities at
100 percent with at least 47 pre-growth helpers. No pulse was blocked
by a held kit component, staffing, a full private slot or percentage
rounding. Both rivals finished with a full posted complement by the
current occupation settings. Their available soldiers numbered seven
and eighteen, with nine and six more in HQ defense. Twelve trainees
remained at each Academy despite exhausted coin supplies.

| Rival | Successful pulses | No weapons or beer | Missing weapons only | Missing beer only | Recruits |
|---|---:|---:|---:|---:|---:|
| 1 | 9 | 9 | 1,218 | 14 | 10 |
| 2 | 22 | 4 | 104 | 1,120 | 23 |

**Causal conclusion.** Rival 1 stopped recruiting 15,583 ticks before
losing access. The cut prevented coal replenishment and recovery.
Rival 2's grain allocation problem occurred in its own network. It
explains all 21 fewer recruits relative to stage C, when the two rivals
trained 10 and 44. Sharing a border does not imply shared supply.

### Isolated repair experiment

Replayed the same 300k game with only the viability and cancellation
changes. After incoming orders cleared, the AI cancelled the unpaid
mine at 42,961. The 260-tick episode ended in removal. No food, boards
or soldiers were credited. Surveys at 44,401 and 51,601 still produced
no new coal mine. The AI had received coal reports at 35,211, 35,335,
35,670 and 36,395 and received two more at 53,633 and 54,070.
Its catchment filter rejected reports across the new boundary. Rival 1
again trained ten. Rival 2 trained 28 instead of 23. The two economies
interact through territory and the simulation's common random sequence,
so a replay with changed decisions is not an independent trial per seat.

## Policy under test

* Check access before counting a workplace against a new order. An
  ordinary road break with a friendly flag stays a repair target.
  Detached producers with lost entrances stop blocking replacements.
  Cancel at most one empty, unassigned, unpaid economic site per
  review after inbound freight clears. The ordinary demolition and
  flag checks still apply. Keep paid work and occupied stores.
* Remember signs in the normal extraction radius even after the
  resource changes territory. Prefer reports on owned land. The
  worker is the only one to test or debit a deposit. The ordinary
  siting and path rules still apply. Exhaustion releases capacity
  and invalidates findings for the spent material.
* Estimate local staffing shortfalls with the interior occupation
  setting, residents, incoming journeys and unassigned soldiers.
  Keep a private at HQ when able. A post without a first occupant
  can draw down additional held privates one order at a time.
  The desired kit buffer rises from six to the largest commissioned
  post's complement when available ranks fall short of demand plus
  the guard. Restart production below half the target, rounded up.
  Capacity expansion requires evidence of work at every existing
  shop and output in two completed history periods, appropriate
  partner stock, spare inputs, workers, building supplies and food.
* With weapon pairs waiting and no beer, a watered brewery can
  receive the next grain ahead of the mill. The usual twelve-meal
  buffer can fall to six with three waiting pairs and no hungry
  mine. A grain arrival or commitment ends the yield. With fewer
  than six meals and that backlog, rest extraction when two refills
  per consumer are already banked. Resume with less than one refill,
  twelve meals or loss of the brewery. Recipes, physical
  reservations, porter gates and consumption rates are unchanged.
* The Academy can operate with a coin in hand or inbound, depot
  funds, a live mint batch, available ingredients or a working local
  mint with staffed gold and coal mines. With no source of tuition,
  reduce occupancy to zero. A missing first defender also takes
  precedence. Preserve ordinary garrison training and the existing
  preference for large posts when coins are scarce. With the strong
  preference and officers or generals available, a computer rival
  prioritizes exposed vacancies. At equal threat and staffing a
  frontier Fortress wins the tie. The warehouse still chooses the
  soldier and supplies a legal journey through a free gate.

## Matched outcomes at 100,000 ticks

The [per-seat CSV](M016_8_RECRUITMENT.csv) includes all 16 cases at
seeds 1234, 42 and 8675309, plus the two extended games. The 48 short
games contain 93 computer seats and 15 passive seats. The three
Roman I controls have no computer seats. Compare columns at the same
horizon. The rate in an ALL row is per starting computer seat.

| Metric | M016.7 | M016.8 |
|---|---:|---:|
| Recruits / per seat per 10k | 1,987 / 2.137 | 2,067 / 2.223 |
| Promotions / new generals | 2,946 / 703 | 3,160 / 743 |
| Private / first class / sergeant / officer / general | 3,392 / 172 / 107 / 57 / 700 | 3,265 / 172 / 98 / 66 / 707 |
| Available / held at HQ | 791 / 726 | 1,024 / 486 |
| Unfilled posts / missing soldiers | 363 / 1,345 | 306 / 1,275 |
| Defeated | 1 | 1 |
| Barracks / Guardhouses / Watchtowers / Fortresses | 218 / 556 / 142 / 630 | 221 / 545 / 143 / 649 |
| Fortresses ordered in stocked windows | 376 | 412 |
| Land / stationed / net gain per stationed soldier | 187,857 / 2,544 / 63.94 | 188,594 / 2,591 / 63.06 |
| Civilian plots | 37,025 | 37,752 |
| Boards produced / used | 51,032 / 11,664 | 50,239 / 11,716 |
| Stone produced / used | 17,558 / 9,249 | 17,450 / 9,359 |
| Completed builds / in last 25k | 4,541 / 397 | 4,538 / 415 |
| Active mines / meals made | 159 / 18,916 | 153 / 18,852 |
| Coal / ore / iron / gold produced | 7,350 / 3,973 / 3,550 / 1,794 | 7,364 / 3,864 / 3,599 / 1,894 |
| Swords made / stored | 1,539 / 1,527 | 1,605 / 1,595 |
| Shields made / stored | 1,582 / 1,570 | 1,647 / 1,636 |
| Beer made / stored | 1,405 / 1,393 | 1,548 / 1,526 |
| Coins made / stored / delivered for training | 1,325 / 45 / 1,319 | 1,394 / 72 / 1,384 |
| Idle pulses / all pulses | 37,128 / 38,595 | 36,975 / 38,525 |
| Missing both / pair only / beer only | 8,555 / 17,218 / 11,355 | 8,693 / 16,709 / 11,573 |
| Helper-only / setting or storage / kit reservation present | 0 / 0 / 0 | 0 / 0 / 0 |
| Freight-disconnected buildings and sites | 152 | 129 |
| Land reconnections / removed while cut / still cut | 500 / 87 / 152 | 527 / 158 / 129 |
| Successful reconnection ticks, median / mean / 95th percentile | 209 / 952 / 3,791 | 310 / 1,779 / 9,121 |

The same [M016.7 construction measures](M016_7_VERIFICATION.md#reading-the-measurements)
apply. Fortresses became more common and net land increased. Net gain
per stationed soldier decreased 1.4 percent. Board and stone production
fell 1.6 and 0.6 percent respectively. The construction budget, sawmill
and quarry scaling, expansion scoring, civilian plot protection and
survey limits are unchanged. The earlier [stage B](M016_7_RECOVERY.csv)
produced 48,249 boards and 15,899 stone, had 145 active mines and
30,834 civilian plots and lost two settlements. The current totals
remain above those production, mine and space levels.

### Uneven outcomes

* Of 93 seats, 31 recruited more, 37 matched and 25 recruited fewer.
  The Islands, Roman III, Alpine and Roman IV changes were +47, +40,
  +35 and +33. FFA and Teams lost 40 and 33. More available soldiers
  coincided with fewer held in HQ defense. Soldiers in warehouses
  cannot fill disconnected posts.
* The defeat moved from FFA 42 seat 3, whose HQ fell at 79,648 in the
  control, to Teams 42 seat 3 at 77,512. In both Teams runs that seat
  had 17 recruits and two active mines at 50k. The revised seat had
  already lost 12 soldiers at that point. By 75k it had 107 losses
  and no additional recruits. Its control had 104 losses and four more
  recruits. The surviving FFA counterpart finished with 43 cells and
  no stationed soldier. An unchanged defeat count obscures near losses.
* The net six fewer active mines include ten fewer across FFA and
  five fewer across Teams. Roman V gained five and Alpine gained three.
  FFA 8675309 seat 0 accounts for four fewer despite 42 recruits against
  41 and no formal defeat. Its territory fell to 54 cells versus 3,437
  and losses rose from 86 to 133. In Teams 8675309 seat 2 the reverse
  hazard appears. Three mines still count as active despite no depot
  and 61 disconnected buildings. Check actual extraction and deliveries.
* The largest successful repair took 28,745 ticks on Teams 8675309
  seat 1. The control maximum was 47,226 on the same seat. Across
  all seats, 244 of 527 recoveries occurred within 240 ticks compared
  with 287 of 500. The sum of ages of unresolved cuts fell from
  2,315,809 to 1,788,954 ticks. Demolitions and captures also end
  episodes. These measures describe different networks and survival
  histories. They do not establish that the road search became faster.

## Decision CPU on the ThinkPad X270

| Set | Build calls | Build total s | Mean µs | Peak µs | Attack s | Combined s |
|---|---:|---:|---:|---:|---:|---:|
| 48 controls with observer | 38,688 | 58.22 | 1,504.90 | 35,049 | 54.23 | 112.45 |
| 48 revised | 38,618 | 54.65 | 1,415.18 | 38,599 | 42.09 | 96.75 |
| Two extended controls with observer | 3,750 | 6.20 | 1,652.48 | 28,644 | 0.030 | 6.23 |
| Two extended revised | 3,750 | 6.87 | 1,831.87 | 28,368 | 0.040 | 6.91 |

Both measured builds used the same optimized incremental Rust test
configuration and observer. Peak instrumented construction visits
remained 115,027 across the short games. Combined decision CPU was
14.0 percent lower on the short runs and 11.0 percent higher on the
extended runs. The attack planner sees different rosters and territory.
These are single observations with concurrent host work. Repeating
all games with the unchanged M016.7 Cargo release executable gave
54.72 + 51.51 seconds short and 5.50 + 0.039 seconds extended. Build
configuration and host contention matter when comparing small changes.

## Extended outcomes

| 300k, seed 1234 | Recruits | New generals | Coins made | Coal / ore / gold mined | Boards / stone | Active mines | Fortresses | Land | Civilian plots | Gain per stationed soldier |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Roman IV 1, M016.7 | 10 | 20 | 16 | 0 / 186 / 0 | 2,030 / 134 | 0 | 6 | 1,530 | 151 | 30.71 |
| Roman IV 1, M016.8 | 18 | 31 | 30 | 46 / 179 / 0 | 2,177 / 134 | 0 | 6 | 1,474 | 159 | 25.60 |
| Roman IV 2, M016.7 | 23 | 31 | 24 | 261 / 234 / 0 | 1,632 / 88 | 1 | 7 | 3,412 | 438 | 62.82 |
| Roman IV 2, M016.8 | 112 | 31 | 24 | 425 / 340 / 0 | 1,842 / 88 | 2 | 8 | 2,355 | 216 | 41.68 |
| Solo, M016.7 | 75 | 71 | 105 | 371 / 149 / 110 | 2,076 / 430 | 5 | 34 | 6,597 | 1,290 | 69.52 |
| Solo, M016.8 | 67 | 66 | 91 | 331 / 154 / 91 | 2,072 / 428 | 3 | 32 | 6,579 | 1,280 | 71.68 |
| Both games, M016.7 | 108 | 122 | 145 | 632 / 569 / 110 | 5,738 / 652 | 6 | 47 | 11,539 | 1,879 | 58.93 |
| Both games, M016.8 | 197 | 128 | 145 | 802 / 673 / 91 | 6,091 / 650 | 5 | 46 | 10,408 | 1,655 | 51.86 |

Across three computer seats, recruitment rose from 1.20 to 2.19
per 10,000 ticks per seat. The gain came entirely from Roman IV.
Solo trained eight fewer recruits and five fewer generals. Neither
build had unfilled posts at the end of these two games. Land gained
per stationed soldier fell 12 percent overall, with a small increase
in Solo.

The final Roman IV replay has a different territorial history. Rival 1
starts at (104, 49) at 47,761. A builder arrives at 48,494 and all
four boards arrive by 49,466. The cut at 49,540 leaves an accessible
door. The three-step repair at 49,681 restores service in 141 ticks.
The mine finishes at 50,445. Coal reaches the mint at 54,369. The
armory receives iron at 68,907 and a shield reaches HQ at 69,597.
Recruitment resumes at 69,598. Two further coal mines finish at 63,069
and 78,333. The previous foreign-gate case is independently covered by
the controlled repair experiment and synthetic test.

**Finite supply still matters.** Rival 1 exhausts the accessible mines.
Its last recruit is at 84,958. Of 86 initial and extracted coal, the
mint receives 36 and uses 30, the armory receives 33 and uses 32 and
the smelter receives and uses 17. The last seven are inside workplaces.
No policy order can turn those into free depot stock. Rival 2 adds a
third farm at 96,717. Its mill now receives 756 grain and its brewery
112. Beer-only idle opportunities fall from 1,120 to 150. It recruits
through 299,518. The final checksum is `daa0c410`.

The whole Roman economy gains one Fortress and loses eleven Barracks.
The second rival finishes with 116 soldiers in stores, nine held at HQ,
no unfilled post and just two stones. More recruits did not translate
to equivalent territorial growth. The two rivals together lose 1,113
cells and 214 civilian plots. No attack or interception rule was changed
to compensate. Neither rival opens a gold mine on this start.

### Additional controls

In one alternate replay, requiring working gold and coal mines before
a second mint restored the early Fortress ahead of the mint. Roman IV
then produced 147 recruits but only 51 new generals, with three vacant
places, 13 Fortresses and a gain of 31.15 cells per stationed soldier.
Rival 1 again produced no coal. The retained inventory-based decision
produced 130 recruits, 62 generals, no vacancies, 14 Fortresses and
33.89 cells per stationed soldier. The second mint used stone and the
second rival's total coins stayed at 24. This remains a cost of
estimating future demand from current inventory and utilization.

A pilot that closed the Academy on every gap in mint supply changed
the solo target 23 times. Accepting a working upstream chain reduced
that to three changes after opening. Solo graduates rose from 55 to
66 generals and territory from 6,186 to 6,579, while recruits fell
from 74 to 67. The final solo checksum is `c303b57e`.

## Measurement definitions

* `summary.csv` includes the five rank totals, new generals, promotions,
  recruits and the count of buildings and sites without depot freight
  access. Count all computer seats, including defeated ones. Divide
  recruits by starting computer seats and elapsed ticks for a rate per
  10,000 ticks. Roman I has no AI seats.
* `military.csv` records cumulative opportunities at individual warehouses.
  Idle means zero recruits at an actual recruitment pulse. The mutually
  exclusive causes are missing both beer and a weapon pair, missing just
  the pair, missing just beer, no pre-growth helper with a complete kit,
  or the setting or private storage limit with a kit and helper. A pulse
  can train multiple recruits. This measures downtime in opportunities,
  including idle time when demand is low. It does not infer a production
  defect from every empty pulse. Reserved pulses count stores with any
  kit ingredient already promised at departure.
* Production counts finished products. Stored counts physical receipts
  at warehouses. Coin deliveries to training buildings count separately,
  including direct shipments. A coin can visit both. Used includes
  actual consumption and equipment. An available soldier is in ordinary
  warehouse stock. The separate HQ reserve, journeys, trainees and post
  residents are excluded. Unfilled counts ready posts below their
  occupation setting. Vacancies count missing soldiers after commitments.
* Land cuts use a private copy of the road graph on topology or depot
  changes. An episode starts at the first end-of-tick observation without
  a walk to any depot. It ends on restored access, removal or the sampling
  horizon. Only successful reconnections contribute to reconnect ticks.
  Open ticks sum current ages. A staffed water crossing may carry goods
  while a builder still lacks a walk.
* CPU uses measured decision thread time in the tournament. Build includes
  the district review, maintenance and placement. Attack time is separate.
  Neither includes the complete simulation. Peaks are maxima across seats.
  Timing never participates in an order or replay comparison.

## Verification

* Both the original M016.7 release runner and a control with the new
  observer matched the retained game logs on 48 starts. This covers
  540 summaries including state hashes, 17,280 building rows, 16,740
  resource rows and all 471,390 original events. The long controls
  matched 52 summaries, 1,664 building rows, 1,612 resource rows and
  61,520 original events. Filter the additional road events for the
  original comparison. The 48 revised games produced 473,613 events.
* All initial hashes and rosters matched. Native restore at tick
  150,000 in each revised extended game matched the captured state.
  The uninterrupted repeat matched all 52 summaries and military rows,
  1,664 building rows, 1,612 resource rows and 67,270 events. The
  100k overlaps matched 20 summaries and military rows and 20,433
  events. The detailed Roman IV trace matched 45,053 ordinary events
  and all 39 summaries and military rows. Timing is excluded.
* [Road and mining controls](../src/logistics/campaign/tests/mining.rs)
  start from a real survey, remove a road and vary flag ownership.
  Both cases deliver coal and continue identically after restoration.
  The lost entrance requires a different site. A second paired test
  requires a known report, legal footprint and friendly entrance
  within reach of the seam. [Production tests](../src/logistics/campaign/tests/defense.rs)
  exercise grain yield, water, food, existing input commitments,
  upstream continuity and exhausted school funding. The observer
  test separates idle reasons and training receipts.
* During verification the first mill fixture was rejected on a
  mountain edge. It now uses a meadow and checks both placements.
  In the Free Play loss test a live field record starts at 47,083.
  The first demolition loss occurs at 52,480 with the record still
  live. The [test](../src/logistics/campaign/free.rs) checks the v19
  envelope when present and requires v18 underneath or at the top
  level without a field record. It retains the nested v17, v10 and v9
  assertions, remains, assault peak, deadline and 4,000-tick twin.
  No save or combat handler changed.
* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `cargo test --locked` passed (564 passed, 209 ignored). The
  release `baseline` and `routing` examples also completed.
* The German Gold run of
  `cargo test --release --locked -- --include-ignored --nocapture`
  passed 773 tests (678 library, 58 binary, 31 installation, five
  migration, one routing). It used the occupation, seafaring, expedition,
  inputs and Guardhouse saves. Some tests return early without optional
  files. The soldier, dispatch, trade, archipelago and direct-service
  saves remain unavailable.
* The final Cargo release test binary repeated the two extended games
  with a restore at 150,000. Every summary, military, building, resource
  and event row matched the measured build. Regenerating the per-seat
  CSV from the four result directories reproduced it byte for byte.
* `cargo build --release --locked` passed. Native executable SHA-256
  `e5ffd93233c160286e1cc629b2e0174cfe827a342f300541ea0e24fc8c08790b`.
  `./target/release/coloniae --inspect 33 38` reported a large starting
  plot on MISS200. In a separate Xvfb session the windowed German Gold
  release opened Roman IV at 1024 × 768 with temporary settings and
  state. The keyboard save to slot one at tick 28 (CRC32 `fb76dd15`)
  reloaded paused on MISS203 at tick 28. All 375 installation files
  and ten private fixtures retained their original SHA-256 digests.

### Separate historical failures

With the other five available save inputs enabled separately, all six
[historical comparisons](M016_7_RECOVERY.md#separate-historical-failures)
still fail. The observations match M016.7. These comparisons also failed
on the [pre-expansion control](M016_7_VERIFICATION.md#historical-private-continuations).
Their expectations remain unchanged.

| Private comparison | M016.7 and M016.8 observation | Historical expectation |
|---|---|---|
| Roman II capture and HQ loss | No catapult at the pre-capture check | Catapult present |
| Roman III coin arrivals | 63,571 and 65,645 | 63,589 and 65,764 |
| Roman IV service at 36,477 | Digest 868427410 | 3609680282 |
| Roman IV water route | Already staffed | Unstaffed |
| Roman IV siege | Stone decoration 51203 | 0 |
| Roman IV airborne redraw | Deadline passed | Shot at quarter flight |

## Reproduction

Use local copies of the Rust source and a read-only German Gold data
installation. Start with `git archive 4d8657f` in a separate directory.
For a control with the new measurements, use only the changed files
under `src/logistics/campaign/evaluation*`, the test hooks in
`src/logistics/{mod,stores}.rs` and the visibility change to
`Campaign::enemy_garrisons` in `army.rs`. Leave the original request
ordering in place. The stock executable can also run the same tournament
without the new columns. Use the working tree for the revised build.

For the retained CSV the two test runners used release dependencies
and `rustc --test -C opt-level=3` with an incremental directory. Short
runs were split into two disjoint case lists at the same three seeds,
then joined under one header. The SHA-256 digests of the local test
executables are below. The final formatting and test-only changes to
the defense and Free Play fixtures do not enter the tournament.

```text
M016.7 release  e7d0a9925a0b22c6fab561869f9cd6b714c2509a5fb0755367b232782bfd509e
M016.7 measured 4abf751d8c0c4309d2b6c60b81a3140166cc6cfb3e2963ac4eeede3c7b162383
M016.8 measured 0b14f1c8a30ac87e24d9dae11b6b7497fc68c02e96d757ff9d65447c48e14d09
```

Set `stage=base` or `stage=revised` and reuse a common fresh parent
directory `runs`. The built-in roster includes the three passive
Roman I controls. Never reuse a populated output directory.

```bash
export S2_DATA="$HOME/Games/siedler2"
export S2_AI_INTERVAL=25000
S2_AI_DIR="$runs/$stage" S2_AI_TICKS=100000 S2_AI_SEEDS=1234,42,8675309 \
  cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
S2_AI_DIR="$runs/$stage-long" S2_AI_TICKS=300000 S2_AI_SEEDS=1234 \
  S2_AI_CASES=solo,roman4 S2_AI_CHECKPOINT=150000 \
  cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
S2_AI_DIR="$runs/$stage-trace" S2_AI_TICKS=300000 S2_AI_SEEDS=1234 \
  S2_AI_CASES=roman4 S2_AI_CHAIN=1 \
  cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
```

The optional trace adds `reserve_*`, `depart_*` and `deliver_*` events
for individual ware IDs. Each `kit_percent_beer_swords_shields` event
contains free counts immediately before training and the helper count
in the value column. To compare the extended runs without a restore,
repeat the long command without `S2_AI_CHECKPOINT` in a fresh directory.
Unpublished benchmark envelopes include observer state and must come
from the same observer version. Native saves remain independent of it.

```bash
python3 tools/ai_recruitment.py 100000 "$runs/base" "$runs/revised" > short.csv
python3 tools/ai_recruitment.py 300000 "$runs/base-long" "$runs/revised-long" > long.csv
{ cat short.csv; tail -n +2 long.csv; } > docs/M016_8_RECRUITMENT.csv
```

The [comparison tool](../tools/ai_recruitment.py) checks matching
initial player identities and state hashes, rejects incomplete
recruitment ledgers and reports each AI seat and the totals.
The original [expansion](../tools/ai_expansion.py) and
[mining](../tools/ai_mining.py) reports still apply.
