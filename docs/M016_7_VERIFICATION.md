# M016.7 · Construction logistics, economic scaling and military expansion

30 December 2026 · German Gold · Native Linux x86_64 · 8 Hz

This report preserves the original control through stage C. See the
[M016.7 follow-up](M016_7_RECOVERY.md) for the investigation of the
seven defeats and 126 active mines and the revised planner.

Across 48 matches the final planner held **188,295 cells with 1,612
completed posts**. The control held 178,086 with 2,697. The net gain
per soldier inside a post rose from 46.36 to 58.75 cells. The cost was
longer construction, fewer active mines and more defeats. The
[matched results](#matched-tournament-at-100000-ticks) separate freight,
industrial investment and military selection. The
[300,000-tick games](#extended-games-on-der-ring-and-auf-hoher-see)
show both late growth and a stalled frontier.

* **A · Freight.** In the control most first shipments already left
  before the builder arrived. None of the 4,462 matched sites received
  a load first. Early eligibility brought first dispatch forward by
  27 ticks on average and produced 127 pre-builder receipts. A alone
  shortened the mean build by 50 ticks. Work still requires a builder.
* **B · Capacity.** Board production almost doubled and stone production
  rose by 86% relative to the control. Of the 93 seats, 63 reached at
  least three ready sawmills, six cutters and three foresters at 100k.
  Of those, 47 also had four ready quarries. C reached the timber
  target in 62 seats and both targets in 53. These counts include
  exhausted quarries. No control seat reached the timber target.
* **C · Territory.** Among 854 new post orders in windows with a
  sawmill and ample depot stock at both endpoints, 404 were Fortresses
  and 52 Watchtowers (53.4% together). This is a narrow majority.
  Across all budgets and terrain types, large posts accounted for 765
  of 1,612 ready posts (47.5%). After a second sawmill had finished,
  including shortages, they accounted for 536 of 1,187 orders.
  The four types have economic and terrain roles. No quota is applied.

**Trade-offs.** Compared with B, C held 11,392 more cells with 390 fewer
stationed soldiers and opened 7,034 more potential civilian sites.
It also produced 671 fewer meals, recruited 148 fewer soldiers, had
19 fewer active mines and lost five more seats. Larger sites can
require leveling, more work passes and longer routes. C's mean first
dispatch from placement and completion times include that change of
building mix. Compare A with the control to isolate early eligibility.
The overall food and recruitment gains over the control do not apply
to every seat. Changing the sequence of construction also changes
later RNG draws, fighting and loss of territory.

Of C's 248 disconnected buildings, 189 belonged to four surviving
settlements without a depot. The remaining 59 compare with 78 in
control settlements that still had stores. Both quiet C seats were
without depots on seed 8675309, FFA player 3 and Teams player 2. The
seven defeated seats came from FFA (two), Teams (three) and Alpine
(two). Follow up store survival and opportunities for a second depot
separately from local road repair.

See [implementation](ARCHITECTURE.md#m0167--construction-freight-and-expansion),
[Gold evidence](ARCHAEOLOGY.md#m0167--eligibility-and-labor--30-december-2026),
[deliberate differences](DEVIATIONS.md#m0167--early-construction-freight-and-computer-expansion)
and [player controls](PLAYER_GUIDE.md#build-with-the-mouse).

## What changed

### A · Freight eligibility

[Reconstructed German handlers](ARCHAEOLOGY.md#m0167--eligibility-and-labor--30-december-2026)
show two different site rules. After finding a builder, a warehouse
can issue orders before he arrives. A producer checks that he has
arrived before sending direct output to a site. Gold can request
workshop inputs before the specialist arrives. The warehouse and direct
rules for sites in this milestone intentionally go further than Gold.

In the control, `Building::wants` required a builder assignment.
`Works::index` did not publish the site until then. Direct destination
scoring also required the builder to be home. This explains why many
loads left during the builder's walk even in the control. A longer trip
by porter and carrier often puts the first receipt after his arrival.

* Publish the outstanding bill on placement or on the last survey.
  Leveling has no demand. An isolated bill cannot reserve warehouse
  stock without a route. The gate and carrier still have to be available.
* Keep `order_materials` and the existing freight queue. Credit direct
  and depot shipments against the same inbound count. The sum of built,
  delivered and inbound units cannot exceed the building cost.
* On completion the existing index switches to inputs. The
  [continuous allocator](M014_CONTINUOUS_SUPPLY.md) already accepts an
  unstaffed workshop. Staffing affects competition between requests.
  The two-tick matching opportunity and sixteen-frame departure pass
  remain separate. Construction and production still need a worker.
  Garrison and Academy coin handling did not change.
* The same paths serve all owners. Save rebind restores earlier missing
  site demands and checks the full index. No new serialized field or
  version is necessary. A paid site can tie up supplies while waiting.
  Demolition still destroys delivered stock and releases pending claims.

### B · Investing in construction

The old opening aimed at one mill, two cutters, one forester and one
quarry. Extra sawmills and cutters needed board pressure and mature,
busy producers. A stone replacement also depended on low stock. This
made a healthy inventory a reason to postpone most new capacity.

[Review](../src/logistics/campaign/computer/production.rs) prices existing
bills before choosing another project. It uses two 2,880-tick chart rows
for recent production, lifetime material consumption and a reserve for
the next three projects at fortress cost. A gain of at least 60 cells
or a construction backlog signals growth. At 450 cells a growing
settlement can seek a second timber line. At 900 it can seek a third,
or at 600 under stock pressure. Stone has its own pressure calculation
and an additional quarry target from 700 cells. Sustained pressure on
larger maps can justify going beyond three lines. These are investment
heuristics. They do not change the rules for placing buildings.

Aim for two cutters and a forester per mill. Check free helpers after
outstanding road jobs, gate congestion, available workers and tools,
existing vacancies, log supply and workshop blockers. Repair and
prospecting still get the first opportunities. Food, tools, recruitment
and training can claim a project before the additional construction
lines. An exhausted quarry releases capacity even with stone in stock.
A ready building count can therefore exceed the number of working pits.

The [survey](../src/logistics/campaign/computer/siting.rs) discounts
shared trees and worked outcrops and favors fresh planting ground
within cutting distance. A prospective mill is scored by how much
it shortens the distance from cutters to their nearest mill. These
distances are hex estimates. The normal road search, trial footprint
and visible worker path still decide whether a project is feasible.

### C · Pricing posts and sites together

The old project list offered only Guardhouse and Barracks. The shared
military project now compares all affordable, permitted types. The
opening favors a small post. A working sawmill and
enough stock for a civilian project after payment support a larger
investment. The Barracks can still open a stone-poor frontier. There
is no target proportion of posts.

Subtract commitments for unfinished and understaffed posts from
soldiers at connected depots. Count existing residents, reinforcements
and journeys with the ordinary roster. Price a candidate using the
player's occupation percentages and visible local threats. A garrison
that requires more soldiers than remain cannot win the comparison.

Require a visible, useful frontier. Exclude current ownership and
the overlapping claims of pending posts. Value visible forests, stone,
mountains, farm ground, harbor marks, constrained approaches and
potential interior building sites. Estimate additional reach by
subtracting the union of friendly disks, clipped at map edges. The
geometric estimate reads no terrain beyond sight. The occupation pass
alone resolves foreign competition. Projected site sizes cannot
guarantee a usable entrance or road after occupation.

Charge for materials, the work passes they imply, leveling and
competition for large plots. Consider coverage per required soldier,
strength inside the outer ring and room to reinforce. Check legal
roads, approach length, crowding and the last usable farm plot on
the trial topology. The existing barrier, permissions and command
paths remain authoritative. No attack, interception, shipping,
promotion or recruitment rules changed.

### Evidence and cost boundaries

The construction review keeps its 240-tick cadence and saved rotating
cursor. One observation covers at most 14 rings and 270 candidate
locations. All post kinds share up to eight trials within sixteen total.
The observed visit counter measures instrumented searches. It excludes
work such as counting friendly claim masks, cloning trial states and
checking rosters. Thread CPU time includes the whole decision. Counts
of owned buildings, road work and troop journeys can still affect cost.
The world census for civilian plots runs only at tournament samples.

**Secondary engineering references.** Rechecked the pinned revisions
and licenses in [RttR](M016_1_RTTR_AI.md) and
[Widelands](M016_1_WIDELANDS_AI.md). The former's
`BuildingPlanner.cpp:178–219` considers available equipment and log
supply. The latter's `defaultai.cc:2319–2365,4940–5074` distinguishes
vacancies and stalled sites. Both AI source headers specify GPL v2 or
later. The linked libsiedler2 revision handles map data. No external
implementation, balance table or asset was imported. No direct DOS
timing or visual parity claim is made.

## What the trials exposed

**Late workshop inputs.** From the control to A, the median wait for
the first workshop dispatch stayed at 34 ticks. The mean rose from
293 to 344. Nine waits exceeded 4,800 ticks in the control and twelve
in A. The latter involved six grain mills, five smelters and one
brewery. In the slowest A case, duel seed 1234, the mill finished at
7,629. Its worker arrived 236 ticks later. The settlement had no
initial grain and still had produced none at 25,000. The first
dispatch to the mill came 33,328 ticks after completion. Removing
a worker check would have left the mill without grain. Later deliveries
also depend on real supply and traffic. Mean workshop trip time
itself grew from 535 to 541 ticks.

**Planting space and grain.** An initial B trial on seed 1234
increased board output to 15,871 across 31 seats. Meals fell to
3,936 and recruits to 417, compared with A's 5,006 and 568. Farm
counts fell from 49 to 35 and grain output from 3,854 to 2,426.
Farmers and planters both seek open ground. A busy mill can also
leave no unreserved grain for a brewery. The revised B gives fields
space away from trees and reserves sowing areas in the planting
score. A staffed farm with output in two chart rows, competing
bread and recruitment chains and low grain and beer can justify a
second farm. Both B and C use that revision. On the same seed the
revised B yielded 5,034 grain, 5,869 meals and 576 recruits. The initial
trial is excluded from the matched tables.

**Post choice.** In an early C trial on solo seed 1234, 19 Guardhouses
and two Fortresses were ready by 55,000 ticks. Some districts had
only small legal plots. Elsewhere a temporarily full gate could
disqualify every large candidate despite a working sawmill and
ample reserves. The revised comparison doubles the preferred board
reserve under transport pressure. It also values the land in relation
to how many more soldiers could actually reinforce it. Weighting
capacity by a second division by the garrison requirement in a trial
favored Watchtowers even where a Fortress could be defended. The final
score uses the requirement for affordability and coverage efficiency
and values the remaining reinforcement places separately.

**Why the average build took longer.** In C, 853 Barracks and
Guardhouses averaged 3,031 ticks from foundation to completion.
The 768 Watchtowers and Fortresses took 6,574. The other 2,845
completions averaged 2,260 ticks, down from 2,372 in the control.
The mix also matters for dispatch. Across foundations with a first
departure, including those still waiting for delivery, C's smaller
posts waited 69 ticks on average and the larger posts 745. For all
other buildings the wait fell from 240 to 205. The matched triples
below require both a delivery and a worker arrival as well.

**A district that can order only Fortresses.** The controlled M016.6
training economy has a scripted Guardhouse. Fortress permission also
unlocks the Academy, but there is no sawmill. Treating the absence of
a cheap alternative as a reason to keep ordering Fortresses cut the
two-coin control to 26 generals in store at 50k. Training stopped at
47 generals in all three late samples of the sustained home control.
Both tests passed on the control, A and B. Restrict the large-post
exception to the first local foothold. Funding applies after any
existing commitment. The new restricted opening test leaves just
one occupied Fortress despite ample stock. The original Academy
assertions, district, budgets and timing are unchanged.

The corrected district held 50 and 79 generals in store at 50k with
the two initial budgets. Its sustained home and rival runs recorded
124 and 128 new generals by 250k, with positive increments in both
final intervals. The finite control produced 13. These are controlled
districts, separate from the open tournament.


## Matched tournament at 100,000 ticks

### Production and construction

| Build | Boards made / used | Stone made / used | Mills / cutters / foresters / pits | Completions | Last 25k | Mean ticks |
|---|---:|---:|---:|---:|---:|---:|
| Control | 24,490 / 9,873 | 8,570 / 8,967 | 87 / 172 / 86 / 95 | 4,437 | 314 | 2,955.50 |
| A | 24,262 / 10,013 | 8,311 / 9,060 | 88 / 170 / 85 / 93 | 4,498 | 328 | 2,905.43 |
| B | 48,249 / 11,920 | 15,899 / 9,175 | 235 / 475 / 243 / 401 | 5,421 | 492 | 2,856.54 |
| C | 47,901 / 11,397 | 16,867 / 9,279 | 234 / 463 / 239 / 440 | 4,466 | 281 | 3,149.41 |

### Land and forces

| Build | Barracks / Guardhouses / Watchtowers / Fortresses | Land | Inside posts | Gain per soldier | Civilian plots |
|---|---:|---:|---:|---:|---:|
| Control | 319 / 2,378 / 0 / 0 | 178,086 | 3,298 | 46.36 | 33,248 |
| A | 342 / 2,397 / 0 / 0 | 180,256 | 3,378 | 45.90 | 33,053 |
| B | 286 / 2,272 / 0 / 0 | 176,903 | 3,166 | 47.92 | 30,834 |
| C | 248 / 599 / 112 / 653 | 188,295 | 2,776 | 58.75 | 37,868 |

### Economy

| Build | Ready | All output | Meals | Active mines | Recruits | Deliveries | Quiet | Defeated |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Control | 4,327 | 135,392 | 14,891 | 142 | 1,615 | 201,677 | 1 | 5 |
| A | 4,346 | 133,428 | 14,523 | 132 | 1,613 | 197,613 | 2 | 5 |
| B | 5,144 | 202,680 | 17,853 | 145 | 1,796 | 270,573 | 4 | 2 |
| C | 4,157 | 200,670 | 17,182 | 126 | 1,648 | 265,235 | 2 | 7 |

### Construction freight

| Build | Triples | Sent before builder | In before builder | First send | First receipt | Builder | Mean trip |
|---|---:|---:|---:|---:|---:|---:|---:|
| Control | 4,462 | 4,275 | 0 | 162.43 | 992.32 | 569.77 | 1,314.93 |
| A | 4,530 | 4,476 | 127 | 135.81 | 937.60 | 577.15 | 1,267.83 |
| B | 5,446 | 5,367 | 273 | 161.29 | 971.56 | 601.55 | 1,270.00 |
| C | 4,478 | 4,418 | 287 | 273.96 | 993.49 | 684.72 | 1,461.76 |

### Workshop freight

| Build | Triples | Sent before worker | In before worker | First send | First receipt | Worker | Mean trip |
|---|---:|---:|---:|---:|---:|---:|---:|
| Control | 940 | 822 | 27 | 292.51 | 907.20 | 345.56 | 534.53 |
| A | 941 | 810 | 22 | 343.53 | 984.63 | 353.72 | 540.96 |
| B | 1,134 | 995 | 50 | 263.12 | 933.36 | 370.91 | 697.02 |
| C | 1,083 | 916 | 45 | 273.84 | 915.40 | 357.44 | 683.84 |

### Bottlenecks and review cost

| Build | Empty boards / stone¹ | Bills short of boards / stone | Missing tools | Disconnected | Reviews | Mean µs | Peak µs | Peak visits |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Control | 6 / 9 | 1 / 1 | 0 | 84 | 37,896 | 974.03 | 33,712.68 | 62,083 |
| A | 6 / 7 | 0 / 0 | 0 | 103 | 38,015 | 1,099.09 | 25,205.43 | 62,083 |
| B | 5 / 13 | 1 / 1 | 0 | 202 | 38,208 | 1,455.79 | 34,243.87 | 62,083 |
| C | 11 / 17 | 0 / 0 | 0 | 248 | 37,175 | 1,351.51 | 38,579.23 | 99,112 |

¹ Seats with zero of the material in store, whether or not a bill was waiting.

## Extended games on Der Ring and Auf hoher See

### Output at 300,000 ticks

| Build | Boards made / used | Stone made / used | Mills / cutters / foresters / pits | Completions | Last 25k | Mean ticks |
|---|---:|---:|---:|---:|---:|---:|
| Control | 2,385 / 532 | 500 / 532 | 3 / 6 / 3 / 5 | 237 | 5 | 3,525.11 |
| A | 2,356 / 551 | 537 / 582 | 3 / 6 / 3 / 6 | 250 | 9 | 3,562.94 |
| B | 5,553 / 654 | 604 / 582 | 9 / 18 / 9 / 15 | 287 | 11 | 3,511.57 |
| C | 5,488 / 629 | 702 / 623 | 9 / 18 / 9 / 14 | 227 | 1 | 4,307.44 |

### Occupation at 300,000 ticks

| Build | Barracks / Guardhouses / Watchtowers / Fortresses | Land | Inside posts | Gain per soldier | Civilian plots |
|---|---:|---:|---:|---:|---:|
| Control | 10 / 153 / 0 / 0 | 10,745 | 192 | 51.73 | 1,516 |
| A | 8 / 170 / 0 / 0 | 11,388 | 204 | 51.84 | 1,575 |
| B | 2 / 165 / 0 / 0 | 10,619 | 197 | 49.78 | 1,552 |
| C | 11 / 44 / 13 / 48 | 12,137 | 174 | 65.08 | 1,863 |

### Economic activity at 300,000 ticks

| Build | Ready | All output | Meals | Active mines | Recruits | Deliveries | Quiet | Defeated |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Control | 240 | 14,195 | 1,768 | 2 | 81 | 19,556 | 0 | 0 |
| A | 253 | 12,210 | 1,221 | 3 | 87 | 16,361 | 0 | 0 |
| B | 290 | 23,604 | 2,428 | 4 | 195 | 30,157 | 0 | 0 |
| C | 230 | 21,097 | 1,926 | 4 | 118 | 26,208 | 0 | 0 |

## Limits and follow-up

**An isolated site on Auf hoher See.** Seed 1234, first rival. At
tick 53,281 the planner connected a Fortress at (99, 49) by five
road steps. Eleven loads left between 54,591 and 55,071. The builder
arrived at 55,350. Only three of those loads reached the site, the
last at 57,909. By 75,000 there were three buildings without a
freight connection. All three remained disconnected at 300,000.
The site was still waiting for a board with 1,548 boards and 81
stones in store.

A separate read of the 150,000 checkpoint found the Guardhouse,
Fortress site and coal mine on three distinct walking components
without a local depot. The Guardhouse flag at (90, 50) now belonged
to player two. A diagnostic flood starting at all home junctions,
following ordinary owned land-road steps and stopping at other flags,
could reach none of the three entrance flags, even without the
planner's radius limit. This rules out a simple direct road repair
at that snapshot. It does not establish exactly which event cut each
road. Investigate border changes and approaches through new junctions
before considering cancellations. Nothing teleports goods or erases
the outstanding site.

**Growth can plateau.** By 300,000 ticks Der Ring held 7,050 cells
with 69 posts, compared with B's 6,319 and 109. The two Roman rivals
held 1,495 and 3,592 cells in C. They had stopped gaining territory
by 200,000. Only one building finished across all three seats in
the last 25,000 ticks despite continuing production. The first Roman
rival produced no coal and the second ended with no stone in store.
All three still had timber production. Combined board stocks of
5,014 at the end show the cost of investing ahead of expansion.
A future review should use the measured duration of surpluses and
the number of remaining viable frontiers when weighing extra capacity.
A material surplus cannot fix a cut road or an exhausted quarry.

**Duel performance.** The seed 1234 duel ran at about 580 simulation
steps per second in C, versus 4,027 in B, under concurrent load. The
two construction reviewers together used 0.86 seconds of thread
time, down from 1.17. Separate `S2_PROFILE=1` and
`S2_SEARCH_AUDIT=1` reruns of each version matched all ten sampled
state rows for that duel. The expensive work was outside the
construction reviewer.

| Search at 100k | B calls / hits | C calls / hits | B nodes | C nodes |
|---|---:|---:|---:|---:|
| Fisher walking trail | 372 / 340 | 38,996 / 274 | 179,655 | 132,839,521 |
| Field routes | 19 / 19 | 7,016 / 257 | 8,839 | 11,168,416 |

The audit measured 48.8 seconds of thread time on the C fishing
searches and 18.7 on field routes. A survey proves access to visible
water. A [fisher](../src/logistics/fields.rs) later chooses an actual
fish target, which need not have a reachable shore. Avoid inferring
fish stocks from hidden map layers. Investigate reuse of proven
failed paths with invalidation on passability changes, preserving
target selection and RNG draws. Keep interception and offensive
policy separate. These checks do not certify every map, simultaneous
seven-player load, every private checkpoint or a full campaign.

## Regression coverage

* [Freight](../src/logistics/tests/buildings/inputs.rs) checks no
  departure before connection, a complete bill with no builder, direct
  output selection, old demand repair, a save with inbound freight,
  demolition losses, and a bakery waiting for a specialist. On uneven
  ground the leveler finishes while the only builder is busy at a
  shipyard. Boards arrive at the sawmill before assignment. Both
  copies finish and staff the sawmill after a save and reload.
* [Districts](../src/logistics/campaign/tests/siting.rs) exercises
  a constrained approach with one large civilian plot, restricted
  permissions, different stone budgets and two separated deposits.
  A second mason can work the other deposit after the first runs out.
  Without a second worker the planner leaves it alone.
* [Claim geometry](../src/logistics/campaign/computer/siting.rs)
  compares all four post sizes with a cell-by-cell union of overlapping
  disks, including opposite sheet edges and a zero-gain proposal.
  [Campaign barriers](../src/logistics/campaign/tests/barriers.rs)
  remain in the shared site check. Two harbor test setups now refresh
  their demand indexes when they bypass normal completion.

### Native release and player workflow

Used the German installation in place, private XDG directories, Xvfb
at 1024 × 768 window size, silent output and `XMODIFIERS=@im=none`.
The first launch with an unavailable desktop input method could not
open a window. With the Xvfb setting the same release launched
successfully. No physical display or new DOS comparison was involved.

* Opened the diary, continued, showed Bauhilfe, paused, saved to slot
  one and reloaded through the desktop. Roman I on `MISS200.WLD`
  resumed paused at tick 40 and Roman IV on `MISS203.WLD` at tick 43.
* On **Auf hoher See**, selected a medium plot southwest of the HQ,
  chose **Sägewerk** in **Aktionsfenster** and connected its flag to
  the HQ via **Straße bauen**. Inspected **Auftrag der Baustelle** at
  tick 1,391 with the frame visible. At tick 3,584 the completed
  sawmill's workplace window showed five logs and the sawyer.
* Opened a developed **Der Ring** Free Play save from the Academy
  pilot at tick 107,920. Inspected roads, workers, fields, several
  Fortresses and a Watchtower around the HQ, then saved and reloaded
  paused at tick 107,961. This was an ordinary game save viewed in the
  release executable. The test controller is absent from the player
  session. The pilot also observed a general starting the trip back
  at tick 113,360.

The visual checks establish player access and visible states. Shipment
ordering, precise worker arrival and capacity rely on the event trace
and deterministic tests. Captures and private save files stay outside
the checkout.

### Deterministic continuation

* The tournament rosters matched at every stage. All opening summary
  fields matched apart from the Roman II state digest after A. Its
  four scripted construction sites acquire demand entries at tick
  zero. B and C retained A's initial digests. The passive Roman I
  controls matched the baseline throughout.
* All four extended builds compared equal immediately after capturing
  and restoring a native save at tick 150,000. The first 100k in each
  case matched the shorter game. In C the independent uninterrupted
  run matched all 52 state digests, 53,428 event rows, 1,664 building
  rows and 1,612 resource rows. Twelve summary rows differed only
  in paths, misses or search nodes after caches restarted.
* After the restricted opening correction, reran every C match and
  both checkpointed games. Grouping by scenario and seed reproduced
  all 540 short and 52 long summary rows, including state hashes,
  and every event (427,877 and 53,428), building (17,280 and 1,664)
  and resource row (16,740 and 1,612). Performance measurements vary.
  The final repeat averaged 1.41 ms per review over 37,175 calls in
  the short matches and 1.69 ms over 3,750 in the extended matches.
  The maxima were 50.32 and 22.11 ms. The tables retain the original
  matched measurements.

### Build and installation checks

Used the [documented commands](TESTING.md#installation-checks) with
the release build on the X270. The German installation and private
source files were read only. The 375 installation files and ten save
fixtures in the preflight manifests retained their SHA-256 digests.

* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
  `cargo test --locked` and `cargo build --release --locked` passed.
  The default suite ran 554 tests with 209 ignored. The standalone
  release executable had SHA-256
  `0de2129a4fbb9fca172871a4f75a02735639f0787ca23f2edeef5e2b1bde40c1`.
  `./target/release/coloniae --inspect 33 38` reported the large
  starting plot on `MISS200.WLD`.
* `cargo test --release --locked -- --include-ignored --nocapture`
  reported 763 passes (668 library, 58 binary, 31 installation, five
  migration and one routing). Used German Gold, a SoundFont and copies
  for occupation, seafaring, expedition, inputs and Guardhouse routing.
  Private cases can return early. The separate historical
  comparisons below used the other five available copies. Soldier,
  dispatch, trade, archipelago and direct-service fixtures were absent.
* The [extended checks](TESTING.md#headless-examples-and-extended-runs)
  covered the economy and movement examples, linked mills, repeated
  freight cuts, congestion, trade, Free Play and Roman II. The latter
  two ran for 100,000 ticks each. The 100k Roman IV input trace passed.
  The maritime example on that same save ran another 100,000 ticks
  with 21 restores. It saw no active overseas leg. The water and siege
  traces reproduced the private failures below.
* All 30 filtered visual tests reported success, subject to optional
  inputs. Xvfb has no DRI3. Automatic GL presentation was unavailable.
  The pixel comparison passed on llvmpipe with `S2_PRESENT=gl`,
  `S2_GL_VERIFY=1` and `S2_TIMING=1`.

### Native replay changes

The installed tests pinned the earlier M014 economy traffic and
Roman I victory. Replayed both command streams on the control, A and
C. The control reproduced the old ticks and all old scene hashes.
The freight-only build reproduced C's new timings and hashes. Both
scenarios exercise the home economy independently of the AI tournament.

* On `AKARTE07.WLD`, the grain mill at (15, 51) has an inbound order
  at tick 15, no assigned builder until 47 and its first material in
  the building at 196. An initial test expecting a physical receipt
  before assignment on this map was incorrect. The installation test
  now checks each of these states. The no-builder and leveling tests
  separately demonstrate pre-assignment receipts.
* The control's first mill order was at 47, with the same receipt
  at 196. A later change altered traffic. At 1,215 the control
  reserved freight for the iron mine. A and C reserved it for the
  bakery, whose builder was assigned at 1,231. Its first receipt
  moved from 1,653 to 1,537. Site transitions in assignment, inbound
  demand and physical stock matched between A and C through 15,000.
* The first depletion letter moved from 17,037 to 17,373. Both mines
  still ran out. Four fish, 20 ham and 29 bread paid for 53 extractions
  and 26 tools reached storage. The initial frame stayed identical.
  Updated the three later native scene hashes and the final mail frame.
  Cached versus fresh redraw and rendered versus headless checkpoint
  comparisons remain exact. No renderer or DOS reference changed.
* The Roman I road plan still reached (14, 8) and the same diary
  entries. Victory moved from 49,553 to 49,513. The second restore
  still replays the final 33 steps. It now starts at 49,481.

### Historical private continuations

The initial installed run with ten private saves exposed the two
Academy regressions described above and six other failures. Replayed
the latter on the **instrumented 705eb5f control**. All six also failed
there. The exact divergent tick or assertion can change across builds.
These checks remain open. The six private assertions and their expected values are unchanged.

| Private input | Outstanding comparison |
|---|---|
| Roman II defeat | The expected pre-capture catapult is missing during the replay. |
| Roman III stranded coins | Both physical IDs arrive. The control recorded ticks 63,573 and 65,804. C recorded 63,573 and 65,729. The historic assertion expects 63,589 and 65,764. |
| Roman IV service | The whole-save digest at tick 36,477 differs from the older reference in the control and C. |
| Roman IV water | A water road is staffed earlier than the pinned tick. |
| Roman IV siege | The ledger expects a different sequence of existing stone decorations and misses. |
| Roman IV airborne redraw | The control reaches the selected quarter-flight at a different tick. The C run did not reach that landing by the recorded deadline. |

Re-establish each fixture's original revision and compare the border,
freight and RNG sequence before changing these checks. Preserve the
physical receipts, rank ledger, impact and rendering assertions. No
change to combat or animation behavior is part of this milestone.

## Reading the measurements

The [aggregate data](M016_7_EXPANSION.csv) gives each case and seed
separately, followed by a weighted total for each build. The test
observer adds shipment and worker events, a civilian site census and
a count of soldiers physically inside posts. German Gold data on a
ThinkPad X270, Core i5-6300U, Linux x86_64, Rust 1.100.1.

* Count computer seats including automated Free Play slot zero. Exclude
  the passive Roman player. Roman I has no AI economy and serves as a
  control. All stages include all 16 cases, 48 matches and 93 AI seats
  at 100,000 ticks. Sample every 25,000 ticks. The two 300,000-tick
  cases use seed 1234. Der Ring is solo. Auf hoher See is Roman IV
  (`MISS203.WLD`) with two computer players.
* Production counts units made, including intermediate wares.
  Consumption includes construction and recipes. A dispatch means a
  physical departure from a depot or a producer targeting the building.
  A reservation is earlier. Travel pairs the same load ID, destination,
  owner and phase. A rerouted or unfinished trip may lack a pair.
  Coin orders have their own rules and are excluded from these timings.
* For every observed foundation, time the first dispatch, receipt and
  builder arrival from placement, including leveling. For a workshop,
  start at completion and use the incoming specialist. Average only
  complete triples. The first loads sent and received need not match.
  A strictly earlier tick counts as early. Scripted sites can lack a
  placement event. Completion time uses all observed completions and
  therefore a different denominator. All durations are simulation ticks
  unless explicitly labeled. Eight ticks make one second at normal speed.
* Count ready buildings at the endpoint, including spent pits.
  `completed` counts completion events even if the building later falls.
  `later_*` counts post foundations after the second sawmill completion
  in that seat, including unfinished orders. This is a common growth
  marker. It does not assert continued staffing or a particular stock.
  `stocked_*` counts post foundations during 25,000-tick windows with
  a ready sawmill, at least 14 depot boards and ten depot stones at
  both endpoints. These are the congested Fortress and Farm reserves.
  This sample does not observe every intermediate reservation or tool.
* Land is the owned cell count. Divide the change since tick zero by
  the soldiers inside posts at the endpoint. This includes changes from
  combat and excludes troops on the road, in stores and in school.
  Blank ratios have no denominator. Civilian plots count distinct legal
  locations for the first unlocked small civilian building. The plot
  need not have resources or an existing road. Mine sites are separate.
* A quiet seat is undefeated with no new output, donkey or completion
  in the last 4,800 ticks. It can still be active elsewhere. A shortage
  is an outstanding bill without free depot stock or an unassigned job
  without an available hire despite helpers. Empty depots alone do not
  establish a stall. Active mines are staffed and unexhausted.
* CPU figures are thread time per construction review, including
  maintenance, prospecting and unsuccessful turns. Report the weighted
  mean and the maximum single call. Multiple jobs shared the machine.
  These figures are engineering measurements, not frame rate guarantees.

## Reproduction

The control is `705eb5f` with the passive test observer. Its initial
seed 1234 run reproduced all 180 sampled player rows' state hashes
from the uninstrumented executable. A adds site freight, B adds
economic review and civilian siting, C adds military selection.
The benchmark binaries were built with release optimizations. B used
the release dependencies and a separate Rust test build of its source
snapshot. This kept the intermediate version independent of C.
No gameplay mode or save setting selects a historical stage.

Use a separate directory and corresponding source snapshot for each
build. The following runs the final version. Repeat with the other
stage names and matching sources for the historical comparison.
The first runs collected seed 1234 and the other two seeds separately
and concatenated the CSVs with one header. Ordering does not affect the
simulation or weighted statistics.

```sh
export S2_DATA="$HOME/Games/siedler2"
runs=$(mktemp -d)
stage=c
export S2_AI_INTERVAL=25000
S2_AI_DIR="$runs/$stage" S2_AI_SEEDS=1234,42,8675309 S2_AI_TICKS=100000 \
  cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
S2_AI_DIR="$runs/$stage-long" S2_AI_CASES=solo,roman4 S2_AI_SEEDS=1234 \
  S2_AI_TICKS=300000 S2_AI_CHECKPOINT=150000 \
  cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
S2_AI_DIR="$runs/c-check" S2_AI_CASES=solo,roman4 S2_AI_SEEDS=1234 \
  S2_AI_TICKS=300000 \
  cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
python3 tools/ai_expansion.py 100000 "$runs/c"
python3 tools/ai_expansion.py 300000 "$runs/c-long"
```

With all four directories present, pass them to
[the comparison script](../tools/ai_expansion.py) together. It checks
the case, seed and computer seat sets and rejects missing end samples.

```sh
python3 tools/ai_expansion.py 100000 "$runs"/{base,a,b,c}
python3 tools/ai_expansion.py 300000 "$runs"/{base,a,b,c}-long
```
