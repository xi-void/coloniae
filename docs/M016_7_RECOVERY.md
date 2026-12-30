# M016.7 · Survival and mining during expansion

30 December 2026 · German Gold · Native Linux x86_64 · 8 Hz

Stage **B** includes early freight and the larger construction economy.
Stage **C** adds joint selection of military sites and post types.
**D** is this M016.7 revision. The letters identify independent builds.
There is no in-game switch. The [first report](M016_7_VERIFICATION.md)
retains its control, A, B and C measurements.

**The revised planner finished with one defeat and 159 active mines.**
It retained 99.8% of C's territory and 97.8% of its potential civilian
plots. Construction CPU per review rose 7.6% from C. The extended
Roman IV economy still lost a coal route. See the [matched results](#rerun-at-100000-ticks),
[extended games](#extended-games-at-300000-ticks) and
[verification](#verification).

## Where the 19 mines went

Six additional settlements fell in C, one previously defeated settlement
survived and one fell in both builds. That gives the net increase from
two to seven defeats. Only eight of the 19 missing mines came from
the six newly defeated seats. Even the 81 seats ending with a depot in
both builds were down nine. These groups describe where the differences
occurred. They do not predict how many mines an eliminated settlement
would have retained without fighting.

| Fixed group at 100k | Seats | Active B → C | Completions B → C | Lost before depletion B → C | Depleted B → C | Mineral receipts B → C |
|---|---:|---:|---:|---:|---:|---:|
| Newly defeated | 6 | 8 → 0 | 19 → 12 | 8 → 12 | 3 → 0 | 625 → 223 |
| Other seats without a depot in either or both builds | 6 | 8 → 6 | 19 → 13 | 6 → 4 | 5 → 3 | 892 → 822 |
| Depot in both | 81 | 129 → 120 | 330 → 306 | 11 → 17 | 188 → 168 | 11,071 → 10,891 |
| All | 93 | 145 → 126 | 368 → 331 | 25 → 33 | 196 → 171 | 12,588 → 11,936 |

The third group includes 25 seats that fell from 72 active mines to
35. Other seats in the group gained 28. The 25 made 168 survey orders
in C against 203 in B and completed 93 mines against 122. Removals of
unspent mines rose from four to fourteen. That loss can occur far from
the HQ and without a defeat. Fewer active mines can also mean *more*
successful extraction. Teams 1234 player 2 exhausted all four mines
in C, received 270 loads instead of 229 and ended with none active.
Solo 8675309 received 197 instead of 85 and ended with two instead of
three. Compare [each player](M016_7_MINING.csv) alongside the
[match totals](M016_7_RECOVERY.csv).

### What the construction queue explains

* **Materials.** In B, 381 of 382 mine orders had an observed first
  dispatch and 377 a first receipt. In C these counts were 343 and 339
  of 347. Mean delays from placement were 60.0 and 874.5 ticks in B,
  60.5 and 786.3 in C. Mean completion fell from 2,677 to 2,583 ticks.
  At 100k, B had one outstanding board shortage and one stone shortage.
  C had neither. These are endpoint bills. First departures cannot
  establish when a reservation was made or whether a later load stalled.
* **Reservation check.** [Warehouse ordering](../src/logistics/industry.rs)
  allows a reachable site request in the common queue. It merges the
  board and stone demand indexes in flag order. A stranded request
  cannot block all sources. [Review](../src/logistics/campaign/computer/production.rs)
  starts with unreserved stock and subtracts only the remaining bill
  after built, delivered and inbound units. No evidence warranted a
  freight priority change, extra stock or cancellation of paid work.
* **Access to the queue.** Counting observed foundations from placement
  until loss or completion, the mean time with three or more open was
  41,307 ticks per seat in B and 38,614 in C. In C a large post was
  present for 24,458 of those ticks. A full queue blocked even a
  geologist in both builds. The median first sawmill stayed at 2,157.
  The first farm shifted from 6,621 to 6,957 and the first brewery
  from 21,453 to 22,221 among seats that completed one (70 and 68).
  The bottleneck was local. Counting all posts as cheap, short jobs
  obscures it.
* **Roads.** The 248 disconnected buildings in C include 189 belonging
  to just four survivors without a depot. In B that split was 40 of
  202. Among the same 81 seats with depots in both, disconnections
  actually fell from 130 to 59. A severed frontier can leave a mine
  staffed but unable to ship. In C even a permanently unreachable
  construction site occupied an opening in every other district.

### Settlements that lost an HQ

The tick below is HQ destruction. A dash means the HQ survived. The
event names the attacker as the issuer and the owner as its value.
[Survival](../src/logistics/campaign/mod.rs) continues while a store
or any finished building remains. All players are zero-based.

| Case | Seed | Player | HQ lost B / C / D | Defeated B / C / D | Active mines B / C / D | Disconnected B / C / D |
|---|---:|---:|---:|---:|---:|---:|
| alpine | 1234 | 0 | – / 45031 / – | no / yes / no | 2 / 0 / 1 | 1 / 0 / 0 |
| alpine | 42 | 0 | – / 67479 / – | no / yes / no | 1 / 0 / 3 | 0 / 0 / 2 |
| ffa | 42 | 2 | 96683 / – / – | no / no / no | 2 / 2 / 3 | 37 / 0 / 0 |
| ffa | 8675309 | 2 | – / 96470 / – | no / no / no | 1 / 1 / 2 | 0 / 70 / 2 |
| ffa | 1234 | 3 | 54630 / 55163 / – | no / yes / no | 0 / 0 / 3 | 1 / 0 / 2 |
| ffa | 42 | 3 | – / 55395 / 79648 | no / yes / yes | 4 / 0 / 0 | 0 / 0 / 0 |
| ffa | 8675309 | 3 | 77094 / 55034 / – | yes / no / no | 0 / 0 / 0 | 0 / 3 / 1 |
| teams | 42 | 2 | – / 96699 / 98122 | no / no / no | 4 / 1 / 1 | 0 / 61 / 61 |
| teams | 8675309 | 2 | – / 77314 / – | no / no / no | 1 / 2 / 1 | 20 / 55 / 0 |
| teams | 1234 | 3 | – / 54939 / – | no / yes / no | 1 / 0 / 2 | 11 / 0 / 1 |
| teams | 42 | 3 | 77222 / 55280 / – | no / yes / no | 0 / 0 / 0 | 2 / 0 / 1 |
| teams | 8675309 | 3 | 56657 / 55712 / – | yes / yes / no | 0 / 0 / 3 | 0 / 0 / 0 |

In all six C games on FFA and Teams, player 0 destroyed player 3's HQ
between ticks 54,939 and 55,712. [Free Play](../src/logistics/campaign/army/free.rs)
periodically considers an enemy color slot when enough soldiers can
reach it. Reaching the same enemy front in that window matters. The
scheduler, attack rules and fights were unchanged. Changing real
orders changes later travel, border ownership and the sequence of RNG
draws. A matching attack window does not prove a specific post caused
a particular fight.

* **Alpine 1234, player 0.** Identical first mine at 2,781. C still
  had both mines, 102 boards and 15 stone at 35k. The HQ had six
  paired kits but no beer. Food across the economy was down to two.
  Of 52 soldiers alive at 30k only 18 remained at 35k. The granite and
  coal mines disappeared at 38,764 and 39,439. Just one soldier was
  left at 42,500. B lost 26 soldiers over the entire 100k. On seed
  **42** the opening mine again matched. The first brewery slipped
  from 16,749 to 48,525 and recruits fell from 13 to six.
* **FFA 42, player 3.** Two Fortresses and a Watchtower filled the
  queue from 9,363 through 13,293. First survey moved from 23,523 to
  28,563 and first mine from 28,845 to 38,541. The completed coal
  mine and a gold site fell at 41,984, an iron site at 45,619. No mine
  load arrived. C went from 106 soldiers at 35k to 12 at 45k while
  B still had 106. At 55k C had one soldier, 108 fallen, 219 boards,
  191 stone, 143 food across the economy, five stored ore and no
  coal. Replacing construction stock could not restore that force.
* **FFA and Teams 1234, player 3.** Both opened mines *earlier* in C.
  FFA had already lost its HQ and all three mines in B. Its remaining
  building made the difference to the defeat count. Teams lost two
  unspent mines and its HQ in C. On **42** Teams also lost its HQ
  in B, over 21k ticks later. It ended with zero mines in both.
  On **8675309** both games lost the HQ in both builds. FFA retained
  buildings in C. Teams was defeated either way.
* **FFA and Teams, player 2.** FFA 42 kept its HQ in C, clearing the
  37 endpoint disconnections seen in B. FFA 8675309 and Teams 42 and
  8675309 collectively accounted for 186 of C's disconnected buildings.
  All three retained completed buildings and at least one active mine.
  A field count alone overstates the useful economy in these cases.

### Mines lost without losing the HQ

* **Islands 1234, player 0.** First survey moved from 10,840 to 15,400,
  first completion from 15,885 to 21,021. At 36,904 the iron mine and
  the second coal mine disappeared together. The last coal deposit
  ran out at 55,869. No new survey followed the order at 35,080.
  The seat ended with 251 food. On **42**, the same player lost three
  unspent mines, depleted one and still held 227 food. Player 2 made
  two surveys instead of 13 yet received 224 loads against 238.
* **Duel.** Active mines fell from 17 to 13 across six seats. Orders
  rose from 22 to 26, with three still unfinished in C. Player 0 lost
  two unspent mines on each of seeds 42 and 8675309. Across the map
  total mineral receipts rose from 411 to 418.
* **Roman IV 1234, player 1.** First survey moved from 34,081 to
  49,921. Two mines completed instead of five. Neither depleted.
  The [stage C checkpoint](M016_7_VERIFICATION.md#limits-and-follow-up)
  separated the Guardhouse, coal mine and Fortress site from every
  home road component. Only three of eleven dispatched loads reached
  the Fortress. Even removing the repair search radius found no direct
  legal route. A disconnected mine still claims its chain. A new copy
  of the same mine would conceal the original road problem.

## Changes within M016.7

1. Count unfinished sites in the district paying their bills. Review
   roads first. A disconnected commitment stays on the map with its
   actual inventory. When a large post is underway and two openings
   are occupied, keep the last local opening for the economy.
2. Let a geologist start before a construction opening is free.
   A mine still needs an opening, legal approach, report, worker,
   boards and food. The first mine needs a meal. An additional one
   still needs six per competing line including itself. Extend the
   nine-ring search to the inner edge of a staffed Watchtower's or
   Fortress's claim, ten or eleven rings. No hidden deposits are read.
3. In a military economy, increase the ordinary HQ private reserve
   by at most one per review toward the largest committed post's
   capacity, with two complements free before raising it beyond one.
   A higher target persists. This trades field availability for home
   defense and can also slow training. It creates no troops.

See the [architecture](ARCHITECTURE.md#m0167--construction-freight-and-expansion),
[Gold handlers](ARCHAEOLOGY.md#m0167-follow-up-on-surveying-and-reserves)
and [trade-offs](DEVIATIONS.md#m0167--early-construction-freight-and-computer-expansion).
Post scoring, price, influence, civilian plot protection, campaign
permissions, transport, combat mechanics, attack selection, recipes,
movement and native save format are unchanged from C. The review
period stays at 240 ticks. Survey candidates rise from at most 270
to 396, with three link trials as before.

## Separating the planner decisions

Used independent copies of C and enabled one change or combination
at a time in a temporary test build. These two matched games are
Alpine and FFA, seed 1234, seven seats at 100k. They include one
newly defeated seat each. They also show a cost in civilian plots and
connections that gets obscured in the full totals.

| Enabled on C unless stated | Defeats | Depots | Surveys | Mines finished / active | Mineral receipts | Meals | Recruits | Civilian plots | Disconnected |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| B | 0 | 6 | 43 | 25 / 11 | 1,011 | 1,275 | 116 | 2,259 | 19 |
| C | 2 | 5 | 39 | 25 / 11 | 898 | 1,117 | 122 | 2,596 | 5 |
| Larger home reserve | 2 | 5 | 43 | 25 / 2 | 1,014 | 1,091 | 144 | 2,444 | 24 |
| Survey during construction | 2 | 5 | 41 | 28 / 13 | 1,055 | 1,266 | 124 | 2,550 | 6 |
| Larger survey radius | 2 | 5 | 43 | 23 / 10 | 894 | 1,035 | 143 | 2,431 | 3 |
| Both survey changes | 2 | 5 | 42 | 29 / 12 | 1,053 | 1,287 | 131 | 2,341 | 4 |
| Both plus local counting | 2 | 5 | 42 | 29 / 12 | 1,053 | 1,287 | 131 | 2,341 | 4 |
| Those three plus reserve | 1 | 6 | 48 | 28 / 10 | 992 | 1,237 | 132 | 2,373 | 30 |
| Those three plus civilian opening | 0 | 6 | 43 | 27 / 8 | 1,151 | 1,299 | 163 | 2,005 | 44 |
| D, all together | 0 | 7 | 57 | 31 / 15 | 1,387 | 1,494 | 177 | 2,073 | 32 |

The reserve alone did not prevent either defeat. Earlier surveys
raised mineral receipts while both seats still fell. Leaving an
opening for the economy improved recruitment and survival but left
one settlement without a depot. Local counting showed no aggregate
benefit in that pair. The isolated sawmill regression exercises the
case directly. The larger scan can change the order of equally viable
projects. It did not improve every outcome. The single-ridge regression
tests the specific blind spot independently of combat.

These small comparisons isolate changes to decisions. Later outcomes
interact and should not be added as independent effects. The exploratory
reserve could make both the initial order and an increment in one
review. D allows only one. Only the release D build supplies the
measurements below. No experimental switch enters the game.

## Rerun at 100,000 ticks

Across all 48 matches **D lost one settlement and retained 159 active
mines**, against seven and 126 in C, two and 145 in B. Mineral receipts
rose 20.5% over C even as more deposits ran out. Twenty-nine seats
gained active mines compared with C, fourteen lost some and fifty
were unchanged.

| Build | Defeats | HQs lost | Quiet | Active mines | Mineral receipts | Meals | Recruits | Deliveries | Total output |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| B | 2 | 5 | 4 | 145 | 12,588 | 17,853 | 1,796 | 270,573 | 202,680 |
| C | 7 | 11 | 2 | 126 | 11,936 | 17,182 | 1,648 | 265,235 | 200,670 |
| D | 1 | 2 | 2 | 159 | 14,382 | 18,916 | 1,987 | 288,785 | 216,249 |

| Build | Barracks / Guardhouses / Watchtowers / Fortresses | Land | Stationed | Gain per soldier | Civilian plots | Boards made / used | Stone made / used |
|---|---:|---:|---:|---:|---:|---:|---:|
| B | 286 / 2,272 / 0 / 0 | 176,903 | 3,166 | 47.92 | 30,834 | 48,249 / 11,920 | 15,899 / 9,175 |
| C | 248 / 599 / 112 / 653 | 188,295 | 2,776 | 58.75 | 37,868 | 47,901 / 11,397 | 16,867 / 9,279 |
| D | 218 / 556 / 142 / 630 | 187,857 | 2,544 | 63.94 | 37,025 | 51,032 / 11,664 | 17,558 / 9,249 |

D held 438 fewer cells and left 843 fewer legal civilian plots than C.
It still held 10,954 more cells and left 6,191 more plots than B.
The count measures potential locations, irrespective of road access.
With 232 fewer soldiers inside posts than C, D gained 8.8% more land
per stationed soldier. In [stocked windows](M016_7_VERIFICATION.md#reading-the-measurements)
D ordered 376 Fortresses and 79 Watchtowers out of 837 posts (54.4%
combined, against C's 53.4%). Across all budgets D finished with
772 large posts out of 1,546. No target share is enforced.

### Investment and mine lifecycle

| Build | Sawmills / cutters / foresters / pits | Completions / last 25k | Mean build ticks | First dispatch / receipt / builder | Disconnects with / without a depot |
|---|---:|---:|---:|---:|---:|
| B | 235 / 475 / 243 / 401 | 5,421 / 492 | 2,857 | 161 / 972 / 602 | 162 / 40 |
| C | 234 / 463 / 239 / 440 | 4,466 / 281 | 3,149 | 274 / 993 / 685 | 59 / 189 |
| D | 247 / 497 / 261 / 436 | 4,541 / 397 | 3,126 | 269 / 982 / 669 | 91 / 61 |

| Build | Surveys / during full queue | Mine orders | Sites lost / pending | Completed | Lost unspent | Depleted | Unstaffed | Active |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| B | 618 / 0 | 382 | 2 / 12 | 368 | 25 | 196 | 2 | 145 |
| C | 582 / 0 | 347 | 7 / 9 | 331 | 33 | 171 | 1 | 126 |
| D | 792 / 243 | 409 | 2 / 13 | 394 | 25 | 210 | 0 | 159 |

In D, 792 geologists set out. The observer saw 10,878 signs,
including empty reports. There were 401 first mine departures and
401 first receipts, averaging 62.9 and 810.5 ticks. No endpoint
bill lacked boards or stone. Across all buildings, time with three
open orders fell from C's 38,614 to 28,293 ticks per seat. Time when
all three or more were military projects fell from 11,924 to 1,687.
The first farm median was unchanged from C. The first brewery median
actually increased by 480 ticks to 22,701 among the 71 seats that finished one.

Of the 33 additional active mines over C, 20 were in the 81 seats
that retained depots in B and C. Those seats received 12,251 mineral
loads in D. The 25 previously declining seats recovered to 60 mines
and 4,529 receipts, compared with 72 mines and 4,066 receipts in B.
The six newly defeated seats recovered nine mines, the remaining
six recovered four. The aggregate increase therefore combines
survival and independent improvement.

### Remaining weak settlements

* **FFA 42, player 3** completed three mines and received 85 loads in
  D. At 50k it had 109 soldiers and two active mines. By 75k it had
  lost 105 soldiers and had one post. Player 1 destroyed its HQ at
  79,648. This was the only defeat. **Teams 42, player 2** lost its HQ
  at 98,122, leaving 61 buildings without a depot. It had already
  received 249 mineral loads, compared with 179 in C.
* **Teams 42, player 3** retained the HQ but had just 43 cells, three
  soldiers, a forester and a bakery at 100k. It still had 352 boards,
  247 stone and 159 food, with no sword or shield in store. **Alpine
  8675309, player 1** fell from 1,314 cells at 50k to 461. Six
  buildings were disconnected. The seat retained one nominally active
  mine, with no meals in the depot. These were D's two quiet seats.
* **FFA 1234, player 2** had 22 disconnected buildings at 100k after
  none at 75k. It lost two unspent mines and still finished a bakery
  at 98,205. Among the fixed 81 seats with depots in B and C, D had
  82 disconnected buildings against C's 59 and B's 130. The overall
  fall in disconnected buildings owes much to keeping HQs alive.
* **Islands** stayed at 19 active mines, but received 2,515 loads
  against C's 2,144 and B's 2,217. Player 0 on seed 42 exhausted five
  mines, received 237 loads against 60 and had two unfinished sites.
  On seed 1234 player 0 lost three unspent mines and received 98 loads.
  **Duel 1234, player 0** ended with two active mines against C's
  four. Its replacement iron and coal sites started at 98,680 and
  99,400. It received 55 loads against 92 in C.

### Decision CPU on the ThinkPad X270

| Build | Construction calls | Total s | Mean µs | Peak µs | Peak visits | Attack CPU s | Combined CPU s |
|---|---:|---:|---:|---:|---:|---:|---:|
| B | 38,208 | 55.62 | 1,455.79 | 34,244 | 62,083 | 65.06 | 120.68 |
| C | 37,175 | 50.24 | 1,351.51 | 38,579 | 99,112 | 68.48 | 118.72 |
| D | 38,688 | 56.26 | 1,454.14 | 43,206 | 115,027 | 52.18 | 108.43 |

These are measured thread times on the same host, with other jobs
running. The short D runs include 1,513 more reviews than C. The
average review cost increased by 7.6% and total construction CPU by
12.0% relative to C. D's average is close to B's. Instrumented visits
rose from 34.2 to 38.7 million relative to C. They do not measure
all work. The unchanged attack planner saw different opportunities
and armies. Its lower measured CPU is specific to these games.
Combined time includes the two decision categories only.

## Extended games at 300,000 ticks

All three builds used seed 1234 and restored a checkpoint at 150,000.
Neither game ended with defeats or quiet seats. Roman IV totals cover
the same two rivals in each build.

| Game | Build | Mines | Mineral receipts | Meals | Recruits | Land | Gain per stationed soldier | Civilian plots | Disconnected | Mean build review µs |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Der Ring | B | 1 | 631 | 748 | 66 | 6,319 | 55.5 | 1,122 | 0 | 993 |
| Der Ring | C | 3 | 654 | 665 | 64 | 7,050 | 66.5 | 1,277 | 0 | 1,178 |
| Der Ring | D | 5 | 782 | 787 | 75 | 6,597 | 69.5 | 1,290 | 0 | 997 |
| Roman IV | B | 3 | 924 | 1,680 | 129 | 4,300 | 42.7 | 430 | 1 | 1,898 |
| Roman IV | C | 1 | 722 | 1,261 | 54 | 5,087 | 63.1 | 586 | 3 | 1,967 |
| Roman IV | D | 1 | 679 | 1,379 | 33 | 4,942 | 48.4 | 589 | 1 | 1,935 |

| Both games | Boards made / used | Stone made / used | Barracks / Guardhouses / Watchtowers / Fortresses | Completed / last 25k | Output | Mean build ticks | CPU mean / peak µs |
|---|---:|---:|---:|---:|---:|---:|---:|
| B | 5,553 / 654 | 604 / 582 | 2 / 165 / 0 / 0 | 287 / 11 | 23,604 | 3,512 | 1,596 / 11,771 |
| C | 5,488 / 629 | 702 / 623 | 11 / 44 / 13 / 48 | 227 / 1 | 21,097 | 4,307 | 1,704 / 27,819 |
| D | 5,738 / 594 | 652 / 577 | 11 / 39 / 8 / 47 | 215 / 4 | 22,727 | 4,501 | 1,622 / 29,141 |

Each build made 3,750 construction reviews. These used 5.99,
6.39 and 6.08 seconds. Including attack decisions the totals were
6.02, 6.43 and 6.13 seconds. Combined land gain per stationed soldier was
49.78, 65.08 and 58.93 cells. D retains an advantage over B, with a
drop from C on Roman IV. All four D completions in the last interval
were on Der Ring. Its 58 ready posts included 34 Fortresses. Combined
D stores held 5,295 boards. The surplus remains expensive.

### Roman IV still has a cut frontier

The first rival surveyed at 33,121 instead of 49,921 in C. Four iron
mines eventually ran out. Ore receipts rose from 158 to 186. At
42,241 it founded a coal mine at (104, 49). Four loads left by 42,400.
Neither a load nor a builder arrived by 300k. The rival had 1,968
boards and 86 stones in store and 710 food across the economy. It
produced no coal in either C or D. Both trained ten recruits.

The second rival completed seven mines against thirteen in C. Mineral
receipts fell from 564 to 493. It had 151 coal, seven swords and six
shields left in store but no grain, beer or stone. It produced 15 beer
against C's 36 and recruited 23 against 44. This accounts for the
entire Roman recruitment deficit relative to C. A larger territory or
a stocked armory alone cannot sustain recruitment.

An independent observer followed the first rival's entrance flag every
tick from placement through 43k. It started on a legal three-step road
from (104, 48) via (105, 48) and (105, 49) to (105, 50). A builder
was assigned at 42,303. At 42,701, the tick of the second rival's
first general arrival at its Fortress at (106, 58), ownership of the
gate changed to player 2. The mine tile stayed with player 1. The
road disappeared and the assignment ended with three boards still
inbound. At 50k and the 150k checkpoint, the gate remained foreign,
had no exits and the site had no inbound or delivered boards.

A flood starting from all home junctions, respecting land-road steps,
ownership and intervening flags but without a radius cutoff, found
no direct repair after the cut. Expanding the search budget would
not restore foreign land. All nine player digests through 50k and
the three at the checkpoint matched D. The next investigation should
test the stability of visible approaches to a contested ridge, while
preserving the requirement for a real route. A different mine closer
to home might lack access to that deposit.

## Verification

* All 48 initial states matched C, including the three passive
  Roman I games. The 540 summary rows cover 108 players at five
  samples. The aggregate CSV omits the three games with no AI
  seats. All 98 B and C aggregate rows matched the original CSV
  including timings. D includes 471,390 decision rows. A host process
  interruption after 44 completed games required restarting one
  Islands game and three Duels. Discarded the partial game before
  joining the outputs. The independent all-changes pilot matched
  all 255 summary and 277,269 decision rows for all 15 contested games.
* Both D checkpoints restored equal native state at 150k. The
  uninterrupted repeat matched all 52 player summaries including
  hashes, 61,520 events, 1,664 building and 1,612 resource rows.
  Both 100k prefixes matched all 20 summaries and 19,536 events
  from the shorter runs. Performance rows are excluded.
* [Siting tests](../src/logistics/campaign/tests/siting.rs) check
  conserving privates at low and high stocks, reserving room for an
  unlocked well and retaining a disconnected sawmill without charging
  its slot to the home district. [Mining tests](../src/logistics/campaign/tests/mining.rs)
  cover surveying under three connected builds with save continuation
  and a real geologist, sign, mine and ore delivery on the tenth ring
  of an occupied Fortress.
* The first installed run exposed a timing assumption in the
  [Free Play loss test](../src/logistics/campaign/free.rs). In C
  the first rival demolition loss occurred at 45,221 with a live
  defense record. In D the first such record appeared at 47,083.
  At the first loss, 60,412, it had cleared. An unconditional v19
  requirement contradicted the [save rule](NATIVE_SAVES.md#field-defense-v19).
  The test now requires and restores v19 at the first live record
  and follows that replay through the loss. At the loss it requires
  an absent defense record, v18 and the nested v17, v10 and v9
  ledgers. The remains, attacking force, deadline and 4,000-tick
  continuation checks still apply. The two restored runs matched
  at 60,412 and 64,412 respectively. No encoder or battle rule changed.
* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
  `cargo test --locked` (559 passed, 209 ignored) and
  `cargo build --release --locked` passed. Native executable SHA-256
  `477726616336f16571c6f012d3dae37ffebe581e3bfa81c040ebc1a2330cb2b1`.
* `./target/release/coloniae --inspect 33 38` reported a large starting
  plot on MISS200. In the native windowed German Gold release on
  Xvfb, opened Roman I, Roman IV (MISS203) and a developed Der Ring
  game in isolated state directories. Paused and saved to slot one
  through the keyboard, then reloaded at ticks 32, 28 and 108,002
  respectively. The Der Ring game resumed from a C save at 107,961.
  The Roman I launcher session ended after the reload and frame capture.
  The player sessions check ordinary save access and rendering. The
  test-only Free Play controller is absent from those sessions.
* After the test correction,
  `cargo test --release --locked -- --include-ignored --nocapture`
  passed 768 tests (673 library, 58 binary, 31 installation, five
  migration and one routing). Used German Gold, a SoundFont and
  occupation, seafaring, expedition, inputs and Guardhouse saves.
  Some optional tests return early. The soldier, dispatch, trade,
  archipelago and direct-service saves remain unavailable.
  All 375 installation files and ten available private fixtures
  retained their original SHA-256 digests.

### Separate historical failures

The [six older private comparisons](M016_7_VERIFICATION.md#historical-private-continuations)
still fail on D. All failed on the instrumented pre-expansion control
as well. The five private inputs for these tests were supplied
separately. No expectation was changed.

| Comparison | D result |
|---|---|
| Roman II capture and HQ loss | Expected pre-capture catapult missing |
| Roman III stranded coins | Both arrived at 63,571 and 65,645 against 63,589 and 65,764 |
| Roman IV service | Tick 36,477 digest 868427410 against 3609680282 |
| Roman IV water | Road already staffed at the pinned unstaffed sample |
| Roman IV siege | Stone decoration value 51203 against 0 |
| Roman IV airborne redraw | No shot reached the selected quarter-flight by the deadline |

## Reproduction and evidence

Use an independent source directory per version. Create a common
parent with `runs=$(mktemp -d)`. From the separate source-only
`M016_7_recovery_stages.zip`, apply `b.patch`, `c.patch` or
`d.patch` separately to an archive of
`705eb5f`. The original B and C patches reproduced their saved
source directories byte for byte. The C build also matched the
incoming working tree. Compared with C, D changes
[production planning](../src/logistics/campaign/computer/production.rs),
[mining](../src/logistics/campaign/computer/mining.rs), their tests
and the test module in Free Play. The combat source and tournament
observer are identical.

Used the [original measurements](M016_7_EXPANSION.csv) and the raw B
and C tournament logs. Replayed FFA 42 to 60k and Alpine and Islands
1234 to 50k on both control binaries with samples every 2,500 ticks.
All 66 overlapping player hashes matched at 0, 25k and 50k.
The B, C and D tournament executables had these SHA-256 digests.

```text
B  8804bf157accc4423788d590372392c58e665a759fdd98ee1fc74ae697903155
C  f1271195b616f20c5bfaf03cf127d4974a15c506f440ae12a03f13f1fbb089f3
D  c017f69e8edb8f9b1f3e77db4c1e7bcd4811c8704aeb09f6e4bb5b9e32a97756
```

D used a release test binary built before the isolated sawmill test
and the new Free Play save checks. Both changes are confined to tests
outside the tournament. Run the following in each source directory, changing
`stage` and keeping the same fresh parent directory in `runs`.

```bash
export S2_DATA="$HOME/Games/siedler2"
export S2_AI_INTERVAL=25000
unset S2_AI_CASES S2_AI_CHECKPOINT
stage=d
S2_AI_DIR="$runs/$stage" S2_AI_TICKS=100000 S2_AI_SEEDS=1234,42,8675309 \
  cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
S2_AI_DIR="$runs/$stage-long" S2_AI_CASES=solo,roman4 S2_AI_SEEDS=1234 \
  S2_AI_TICKS=300000 S2_AI_CHECKPOINT=150000 \
  cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
```

For D also repeat the second run without `S2_AI_CHECKPOINT` and with
a different output directory. In this measurement D's short runs were
split by case, with Alpine, FFA, Teams, Islands and Duel together
and the other eleven cases together. Concatenate each CSV with a
single header. Match rows by case, seed, player and tick. The human
seat stays passive in the Roman campaigns. In Free Play the controller
also runs player 0.

```bash
for report in ai_expansion ai_mining; do
  python3 "tools/$report.py" 100000 "$runs"/{b,c,d}
  python3 "tools/$report.py" 300000 "$runs"/{b,c,d}-long
done
```

[Expansion](../tools/ai_expansion.py) uses the [original definitions](M016_7_VERIFICATION.md#reading-the-measurements).
[Mining](../tools/ai_mining.py) tracks an ordered site until completion
or removal, then a completed mine until exhaustion or removal. It rejects
mismatched seats and incomplete mine balances. Site dispatch and receipt
columns count mines with a first event and sum ticks from the foundation
independently. `full_ticks` counts three or more open orders across the
settlement, including cut sites. `full_with_large` requires at least one
large military project, `full_posts` only military projects.
`survey_full` counts survey orders in that interval. Scripted sites
without an order are excluded. Sign counts include empty results.
`food` counts available and committed meals throughout the economy,
`meals` counts cumulative production. A staffed, unexhausted mine can
still lack meals or a route. `mineral_received` measures physical arrivals.
Times without an event are blank. Use the archive's optional
`probe.patch` on C for the small comparisons and `road-observer.patch`
on D to reproduce the Roman IV gate trace. Keep both diagnostic builds
separate from the measurements.

**References and limits.** The German sources are primary. No new
DOS timing comparison was made. At RttR `ae98f3f48`,
`libs/s25main/ai/aijh/Jobs.cpp:236–245` links prospecting to mine
construction and considers an extra road. Widelands `c5ceba0488`,
`src/ai/defaultai.cc:1490–1497` can inspect resource amounts.
Both are secondary engineering comparisons under GPL v2 or later.
Neither changes the Gold evidence. These choices would change access
or information here. No code was imported. See the [RttR notes](M016_1_RTTR_AI.md)
and [Widelands notes](M016_1_WIDELANDS_AI.md).
