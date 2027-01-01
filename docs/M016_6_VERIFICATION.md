# M016.6 · Recruitment, promotion and defense

29 December 2026 · Native Linux x86_64 · German Gold · 8 Hz

The original measurements below used a two-coin Academy. See the
[six-coin follow-up](#six-coin-academy-follow-up) for current delivery,
save and display checks.

## Decision and scope

The Military Academy is an **intentional gameplay extension** available
to every nation, including the player. See the [original handlers and
secondary comparisons](ARCHAEOLOGY.md#m0166--recruitment-promotion-and-defense--29-december-2026),
[deviation](DEVIATIONS.md), [implementation](ARCHITECTURE.md#m0166--recruitment-promotion-and-defense)
and [save contract](NATIVE_SAVES.md#military-academy-v18). This work builds
on the existing M016.2–5 checkout and [M016.1 instrumented
baseline](M016_1_VERIFICATION.md). M017 remains paused. No new attack
selection, coordination or follow-up policy is included.

A player selects **Militärakademie** on the large-building tab. The
ordinary construction order needs four boards and five stones. Connect
the southeast flag. The finished workplace shows a private as input,
a general as output, room for two coins and three rows of four people.
The plus and minus buttons adjust the target from zero to twelve.
Production can be stopped and restarted. The fire control uses the
standard demolition order. Building totals include academies. The
existing 20-entry productivity chart retains its original members.
Scripted maps require both mint and fortress permissions. Placement
uses the civilian large-site rules, including in the vicinity of a post.
The Academy has no claim, territorial spacing rule or military orders.

The supplied HTML contained the Roman gateway PNG. A separate PNG was
unavailable. The in-tree artwork derives from that embedded image. Load
it against the installed terrain palette, excluding the cycling bands.
Use a partial timber frame and the normal staged reveal, with the
gateway aligned to the southeast path. The four nations currently share
one illustration. No installed graphics, original code or private saves
are included. Keep distribution disabled pending provenance review.

**Provenance follow-up, 1 January 2027.** The project maintainer confirmed
that the Coloniae II team generated `academy.png`, `academy-map.png` and
`academy-frame.png` specifically for Coloniae II using ChatGPT image
generation and authorized their inclusion in Public Playtest 1. The HTML
above describes how the gateway reached the project. This resolves the
Academy review for this playtest. See the [artwork notice](../packaging/notices/Academy.txt).

## Training evidence

[Physical tests](../src/logistics/tests/buildings/academy.rs) follow
a real builder, carriers and worker journeys. They balance troops and
coins, reconcile individual inbound wares against reservations and cap
present plus approaching soldiers at the local target, initially twelve.
Under short, supplied routes
the following batches finished back in the warehouse.

| Initial soldiers | Coins spent | Rank advances | New generals |
|---|---:|---:|---:|
| One of each eligible rank and two generals | 4 | 10 | 4 |
| Eight privates | 11 | 32 | 8 |
| Five officers | 5 | 5 | 5 |
| Four generals | 0 | 0 | 0 |
| Eight privates without coins | 0 | 0 | 0 |

Two academies on opposite sides of one warehouse filled all **24**
places and processed a queue of 52 privates. Both classes had to ramp
up. The total was **58 coins, 208 advances and 52 generals home**.
Exactly 46 coins advanced four ranks. Each class used three coins
before its first general. The schools began at different times and did
not need to spend their coins on the same tick.

With no coins, a mixed class still enrolled. A replayed reduction to
three places while soldiers were approaching returned excess orders.
Raising it to twelve gave three residents of each rank. Rejected a
target of thirteen, reduced the class one place at a time to zero and
reloaded. The HQ retained its private reserve. Every other soldier
returned to storage with the original rank. No coin was charged.

Recorded save points during paid construction, inbound soldiers,
physical coin travel, occupied training and a departing graduate.
Continued paired replays and compared checkpoints. Cut the road during
dispatch, waited for release of the incoming places, reloaded, rebuilt
the link, stopped and resumed work and demolished an occupied school.
All eight soldiers made it back. The stock balance includes recorded
demolition losses. A reserved shipment alone cannot pay for training.
A person walking to the building cannot be promoted.

The [exhaustive test](../src/logistics/academy.rs) uses all 16⁴ vectors
of 0–15 soldiers in each eligible rank. Refill from the least represented
available rank, counting any ordered soldiers. For each graduate in
descending initial rank order, the earliest ideal coin is the larger of
the previous graduation coin plus one and four minus the initial rank
(private is zero). The same promotion pass used by occupied posts and
classes matched **every graduation** for all 65,536 rosters. A stream
of privates can therefore graduate one soldier per coin after the first
three rounds. This is an ideal replenishment bound. In play, reserving
a place, walking, delivery and the next training review can all delay a
promotion. A class can spend a coin on a partial roster.

### When a second school is worth building

The computer now waits for at least eleven people inside each existing
school, six free coins and four spare trainees per school, a mint and
coal and gold mines. A new class still needs the ordinary materials,
permission and access checks. The district must support food and the
civilian opening. Review only after two 2,880-tick intervals. The
workplace gauge counts practice with a physical coin. In a full class
with 32 coins in storage it reached 64 at tick 19,441. A threshold of
70 blocked expansion. The revised threshold is 50. It is an AI
planning heuristic. The game places no such limit on the player.

Use the supplied district below, seat 1, adding 60 privates and varying
only the coin budget. The first school opened at tick 7,005 in both
runs. With two coins it stayed at one school. With 64 coins the AI
opened a second at 22,701. Both filled, then drew down the waiting
list. No third site was commissioned. These trials test the response to
funding. The two budgets do not isolate the effect of a second building.

| Starting coins | Peak inside | Schools | New coins at 50k | All coins spent | Generals in store | Privates in store | HQ reserve |
|---|---:|---:|---:|---:|---:|---:|---:|
| 2 | 12 | 1 | 55 | 56 | 51 | 22 | 1 |
| 64 | 24 | 2 | 27 | 89 | 76 | 0 | 1 |

## Industrial and defensive controls through 250k

[Fixture and assertions](../src/logistics/campaign/tests/defense.rs) use a
72 × 48 district and seed 1234. Swap the district between the automated
home seat and a normal rival. Start without troops, weapons, shields,
beer, coal, ore, gold, iron or coins. Supply civilian food, grain, water,
building materials, helpers and skilled workers. Script a guardhouse
15 steps from an enemy HQ and five mine sites on known deposits. Further
ridges need regular surveying and construction. The controller builds
the processing, recruitment supply and training lines. No script
provides a finished military ware or a soldier. A separate limited case
starts with only one mine of each type and no further ridges.

| District | Coal | Ore | Gold | Iron | Swords | Shields | Beer | Coins made / spent | Recruits | Advances | New generals |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Home | 719 | 336 | 328 | 260 | 123 | 124 | 128 | 209 / 206 | 123 | 488 | 122 |
| Rival | 735 | 315 | 322 | 272 | 129 | 130 | 134 | 204 / 203 | 129 | 511 | 127 |
| Limited | 133 | 133 | 133 | 44 | 16 | 17 | 23 | 55 / 54 | 16 | 59 | 14 |

| District | First departing graduate | GPM through 250k | 200–225k | 225–250k | Advances / coin | Generals / coin |
|---|---:|---:|---:|---:|---:|---:|
| Home | 19,931 | 0.23424 | 0.1728 | 0.1728 | 2.369 | 0.592 |
| Rival | 19,419 | 0.24384 | 0.0576 | 0.2112 | 2.517 | 0.626 |
| Limited | 38,619 | 0.02688 | 0 | 0 | 1.093 | 0.259 |

The home seat added nine generals in each of the last two windows.
The rival added three and eleven. The corresponding four-place
controls ended with 118, 122 and 14 generals trained respectively.
All new military inputs came from the local
economy, conditional on the supplied civilian inputs. The limited
case exhausted 133 units of each mineral. Its positive cumulative rate
conceals a complete late stop.

Trigger one controlled loss through the ordinary casualty ledger once
the threat-band-two post has three occupants, a general is available at
the warehouse and a private is held in HQ reserve. Require a recorded
arrival of a general, a full post and a subsequent new warehouse recruit.
Check the reserve each tick thereafter. Check people plus deaths against
recruitment and all eight product balances every 1,000 ticks. Save and
restore at 25k and 50k. The opponent receives no scripted attack order.

| District | Loss tick | Full post with general | Travel and dispatch | Next recruit |
|---|---:|---:|---:|---:|
| Home | 20,099 | 20,235 | 136 | 20,638 |
| Rival | 19,587 | 19,739 | 152 | 20,158 |
| Limited | 38,787 | 38,923 | 136 | 40,078 |

## Benchmark method

Match the [M016.5 archive](M016_5_VERIFICATION.md#matched-tournament)
on all 16 cases, seeds 1234, 42 and 8675309, seat, observation tick and
alliance masks. The 48 matches include 93 automated seats and 15 passive
seats. Preserve eliminated seats in the denominator. Separate Roman VI
and X probes, longer runs and the seven-player timing control. The
observer watches orders and events, never selecting them. No performance
counter, unseen deposit or enemy inventory is a planning input.

The former observer already had `new_generals`, `generals_min` and
`first_general`. Record these at the successful officer-to-general step
of the shared promotion pass. Exclude starting troops, movements, returns
and lower promotions. The [military reporter](../tools/ai_military.py)
reconciles all four rank events with the existing totals. Use
`480 × new generals / elapsed ticks` per seat. Interval rows use
differences over the elapsed interval. Cohort rates divide by the sum of
all seat durations. Empty ratios have no denominator. Coin receipts
count physical arrivals at workplaces or posts. Production, arrival and
consumption can fall into different windows.

Record an enabled Academy each 32-frame review. Utilization is indoor
person-samples divided by twelve times class samples. Also divide by
the sum of requested places for target utilization. Count full classes
when twelve are indoors. Incoming and unclaimed requested
places are separate. A no-coin sample has people inside and no physical
coin. It can include a delivery already on its way. Count arrivals of
generals at exposed posts by the flag band on entry. These movements
can include pre-existing generals and repeat trips. Replacement pairs a
new recruit with one earlier unfilled death in the same economy. It
measures replenishment of manpower. The separate controlled test proves
actual reinforcement of the specific depleted post.

The historical summary contains no per-rank ledger or coin receipts.
For the relevant chapters replayed M016.5 with passive event logging,
checking all 105 overlapping summary rows including state hashes against
the archive. Other matched seats had no such coin use or promotions.
Leave unrecorded M016.5 frontier arrivals and replacement events blank.
The comparison retains the original timing archive. Starting kits and
raw stocks complicate attribution. The reporter charges each starting
sword, shield and beer to a different possible recruit before crediting
newly made kits. Similarly subtract starting coins, coal and gold from
coin use. These conservative bounds assume no imports. The controlled
zero-stock cases give stronger evidence for the entire chain.

## Regression investigation

An initial economic review required unreserved grain to open a brewery.
On Der Ring, seed 1234, the first mill used all 20 grain produced by
25k. The controller finished a working armory but produced no beer in
100k ticks. Accept a productive local farm with a meal buffer as evidence
of supply. This opened breweries before 20k in all three solo games.
Across these seeds they made just three beers between them. The mill
two steps from the farm still won almost every direct shipment. Raising
the brewery's distribution weight above the mill's did little to overcome
shorter delivery paths.

The controller now yields the mill's demand while there are paired
weapons, no spare beer, at least twelve free meals and an operating
local brewery with water, a clear exit, no current batch and no grain
on site or in transit. Reopen when that condition clears. This uses
ordinary workshop switches. No shipment is seized or redirected.
Record the empty input during the existing review. Check for switches
left behind by destruction even when the last school or brewery is gone.
Similarly, allow an active mature coal mine with at least six meals to
support an armory or mint even if direct shipments leave no free coal in
store. Actual construction, inputs, employment and production still
require the same deliveries.

In the three solo games at 100k the revised orders supported 54 beers
and 72 recruits. In a separate installed Free Play game the first
attempt with improved brewing but a depot-only coal check failed to
produce a single coin by 250k despite 134 coal and 197 gold mined.
The mine-aware check allowed the controller to complete and operate
a school on the same map and seed. Changed construction and travel
alter subsequent play, so these paired outcomes reflect more than just the
capacity of individual recipes.

An earlier seat swap also exposed an interval between warehouse
recruitment and the next reserve pass. A class could claim the last new
private before an outstanding HQ request filled. Exclude that pending
number when selecting the source and rank. The rival reserve now fills
by 25k and stays intact across the controlled loss. Save validation
checks the selected occupancy bound and the relationship between held and
wanted troops. Test observers reestablish the casualty count on resume
to avoid missing a death immediately after a checkpoint.

## Matched tournament at 100k

The denominator includes quiet and defeated seats. Roman I has no AI
economy, so its three games contribute to the 48 comparisons and no AI
minutes. In M016.5 all 20 new generals appeared in Roman IV. All came
from initial supplies. No settlement had produced a bar, weapon, beer
or coin. M016.6 made all eight products in **13** seats. All 93 made
iron, 57 made all three kit items, 35 minted coins and 35 promoted a
general. These groups overlap. A single batch can draw on starting ore.

| Across 93 AI settlements | M016.5 | M016.6 four places | M016.6 twelve places |
|---|---:|---:|---:|
| Coal mined | 6,211 | 5,968 | 6,050 |
| Iron ore mined | 4,506 | 3,652 | 3,844 |
| Gold mined | 1,697 | 1,514 | 1,462 |
| Iron bars | 0 | 2,922 | 2,979 |
| Swords | 0 | 1,161 | 1,178 |
| Shields | 0 | 1,208 | 1,223 |
| Beer | 0 | 837 | 826 |
| Coins produced / received / spent | 0 / 36 / 24 | 1,068 / 1,087 / 1,062 | 1,076 / 1,096 / 1,074 |
| Recruits | 588 | 1,560 | 1,571 |
| Promotions to PFC / sergeant / officer / general | 0 / 4 / 0 / 20 | 634 / 634 / 621 / 608 | 689 / 663 / 646 / 632 |
| All promotions | 24 | 2,497 | 2,630 |
| New generals per minute per AI | 0.001032 | 0.031381 | 0.032619 |
| Promotions / coin | 1.000 | 2.351 | 2.449 |
| Generals / coin | 0.833 | 0.573 | 0.588 |
| Seats training at least one general | 6 | 34 | 35 |
| Median first promotion to general among those seats | 11,755 | 45,643 | 47,771 |
| Military casualties | 2,096 | 2,385 | 2,382 |

The baseline promoted an unusually advanced starting roster. It had
the best aggregate generals per coin and zero new generals after 25k.
The twelve-place build added 24 generals compared with the four-place
build. Sixteen seats improved, 64 tied and 13 declined. The change
includes continuous enrollment and revised capacity orders. The
subsequent roads, supplies and battles can diverge.

| Academy measurement | Four places | Twelve places |
|---|---:|---:|
| Enabled class reviews | 59,577 | 60,088 |
| Indoor person samples | 126,967 | 476,591 |
| Approaching | 4,925 | 7,812 |
| Unclaimed requested places | 106,416 | 170,501 |
| Indoor share of nominal capacity | 53.28% | 66.10% |
| Occupied reviews without a coin | 39,216 | 44,001 |
| Paid passes | 622 | 697 |
| Rank advances | 1,998 | 2,219 |
| Graduates | 494 | 539 |
| Graduates per coin | 0.794 | 0.773 |
| Seats graduating a soldier | 27 | 32 |

The larger classes trained more generals but did **not** improve
Academy graduates per coin in these games. They spent 75 more coins
for 45 more graduates. Of 697 coins, 460 advanced four ranks.
Empty positions, rank mix and travel matter. The controller requested
654,904 places over 60,088 reviews, with 72.77% occupied. Twenty-four
seats reached twelve inside. All twelve places were occupied on 30,767
reviews. Thirty-four schools were ready at the end, one per seat.
Only the supplied expansion trial demonstrated a second school.

Ordinary posts spent 377 coins on 411 advances and 93 new generals.
Of 531 general arrivals, 297 reached exposed posts. There were 509
recruits against prior losses, about 21.4% of 2,382 casualties.
That leaves 1,873 uncovered at the endpoint. The game has no reason to
replace every casualty at a ruined settlement.

At least 204 recruits in 18 seats used newly made swords, shields and
beer even under the conservative starting-stock test. At least 336
coins spent in 16 seats required fresh extraction of both gold and coal.
Neither bound establishes that a particular general came from a new
recruit. The earliest and latest first generals were at ticks 13,115
and 93,723. The bounds for M016.5 were 10,907 and 14,363.

| Interval | Old generals | New generals | Academy graduates | Old GPM | New GPM | Recruits | Replacements | Class use |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 0–25k | 20 | 163 | 154 | 0.004129 | 0.033652 | 672 | 8 | 92.7% |
| 25–50k | 0 | 156 | 152 | 0 | 0.032206 | 293 | 97 | 95.2% |
| 50–75k | 0 | 187 | 155 | 0 | 0.038606 | 313 | 185 | 68.5% |
| 75–100k | 0 | 126 | 78 | 0 | 0.026013 | 293 | 219 | 45.5% |

All three late intervals of the baseline also had zero recruits. The
new final interval had promotions to general in 21 seats. The decline
from 187 to 126 and falling occupancy warrant caution about long games.

| Scenario, three seeds | AI seats | Recruits | Minted | New generals | Academy graduates |
|---|---:|---:|---:|---:|---:|
| Roman I | 0 | 0 | 0 | 0 | 0 |
| Roman II | 3 | 15 | 0 | 0 | 0 |
| Roman III | 6 | 95 | 79 | 49 | 42 |
| Roman IV | 6 | 102 | 156 | 185 | 178 |
| Roman V | 6 | 99 | 265 | 94 | 56 |
| Solo | 3 | 72 | 53 | 36 | 34 |
| Duel | 6 | 69 | 22 | 4 | 0 |
| Free for all | 12 | 296 | 212 | 106 | 92 |
| Teams | 12 | 286 | 197 | 122 | 111 |
| Islands | 12 | 310 | 0 | 0 | 0 |
| Alpine | 9 | 108 | 92 | 36 | 26 |
| Rich | 3 | 24 | 0 | 0 | 0 |
| Scarce | 3 | 18 | 0 | 0 | 0 |
| Cramped | 3 | 18 | 0 | 0 | 0 |
| Granite | 3 | 18 | 0 | 0 | 0 |
| Archipelago | 6 | 41 | 0 | 0 | 0 |

Separate seed 1234 controls in Roman VI produced 48 and zero new generals.
Roman X produced 79 and 22. Three of these four rivals built an Academy.
None produced beer, so their early progress still depended on old stock.

## Civilian production, congestion and losses

| Endpoint or cumulative measure | M016.5 | M016.6 |
|---|---:|---:|
| Produced wares | 131,648 | 133,647 |
| Boards | 24,613 | 24,375 |
| Grain | 11,301 | 10,813 |
| Meals | 15,952 | 14,604 |
| Food remaining | 4,292 | 3,706 |
| Seats with fewer than six meals / none | 18 / 3 | 22 / 10 |
| Active mines / exhausted mines | 143 / 203 | 139 / 187 |
| Ready buildings / posts | 3,927 / 2,569 | 4,298 / 2,675 |
| Roads | 4,818 | 5,255 |
| Deliveries | 188,901 | 199,022 |
| Mean of per-seat delivery times in ticks | 472.32 | 519.65 |
| Full flags | 13 | 9 |
| Disconnected buildings / unreachable loads | 172 / 141 | 207 / 114 |
| Failed supply checks | 13,078 | 12,121 |
| Endpoint stalls | 4 | 6 |

The gain of 1,999 total wares includes new military output. Meal
production fell by 1,348, including 1,203 fewer breads and 145 fewer
fish. Of this decline, 1,246 came from the 83 seats with a depot in
both builds. Those 83 made 387 fewer grain, 1,231 fewer flour and
730 beers. The 48 surviving pairs with beer production accounted for
1,063 of the missing meals. The comparison includes changed farms,
routes and battles. Charging the full decline to brewing would overstate
its direct effect. Islands 1234 P2 lost 131 meals, made only three beers
and harvested 79 grain against 210. Free for all 1234 P1 harvested 83
against 178. The farm and transport differences are material. The six
seats with a depot but zero food were Roman IV 42 P1, Alpine P2 on 1234
and 8675309 and all three Granite P0 controls. Neither a residual food
count nor an instantaneous full flag establishes a permanent stall.

### All six endpoint stalls

The existing 4,800-tick inactivity rule catches six seats. Each lost
its only HQ at (50,103). P1 destroyed five and P0 destroyed the Teams
1234 HQ. Losing all dispatch points prevents a normal restart. Only
Teams 42 P3 had the formal defeat flag at 100k.

| Case | Seed | Seat | HQ loss | First stall | Quiet ticks at 100k | M016.5 quiet ticks |
|---|---:|---|---:|---:|---:|---:|
| FFA | 1234 | P3 | 54,715 | 60,926 | 43,874 | 307 |
| FFA | 42 | P3 | 77,158 | 81,693 | 23,107 | 19 |
| FFA | 8675309 | P3 | 54,582 | 59,277 | 45,523 | 47,093 |
| Teams | 1234 | P3 | 54,934 | 65,221 | 39,579 | 45,571 |
| Teams | 42 | P3 | 54,614 | 63,767 | 41,033 | 163 |
| Teams | 8675309 | P3 | 54,598 | 59,431 | 45,369 | 37,337 |

The old FFA 42 P1 stall disappeared. Three further HQ losses were
outside the endpoint definition. Teams P2 on 42 and 8675309 lost HQ
at 96,550 and 96,566, ending with 451 and 499 quiet ticks. Islands
42 P2 lost HQ at 96,374 and ended with 212. Changing domestic supply,
reserves and reinforcement changed the wars. Offensive strategy remains
outside this stage.

### Physical accounting

The tournament now records destruction separately from input consumption.
Count each item once across stock, building, carried ware and pending output.
An unsent reservation still belongs to the source. For each of the eight
military products check initial stock plus output against remaining items,
consumption and destruction. Check kit consumption against recruitment.
For people compare all ranks plus recorded deaths and losses from failure
to find shelter with starting soldiers plus recruits. Do not classify a
soldier walking home as a casualty. One coin was destroyed in the 48
matches. No soldier expired without shelter in these matches.

A first comparison found a one-private discrepancy in Alpine 8675309
P1 at both 50k and 75k. A tick trace placed its onset at 39,921, when
the attack on the barracks at (57,36) ended. With no resident, the
post ceased to be a territorial origin. A reinforcement remained in
the physical roster. At tick 40,242 there were 26 worker soldiers,
13 additional ranks, one HQ reserve, no armies and no inbound journeys.
The old overview counted 39 instead of 40. The difference disappeared
at 88,081 when the territorial entry returned. Resolve an otherwise
unattributed roster against the owner of the surviving completed post.
The [regression](../src/logistics/campaign/army/occupation_tests.rs)
checks the owner, the other seat and restoration of the claim. It changes
the census and strength history only. No person, promotion or territory
is granted by the correction.

After correction, all 485 samples from the 48 matches plus two
chapter controls and 66 samples from the longer installed runs balanced
for people, kit consumption and all eight product ledgers. Repeated the
full matrix. The only changes in the 570 matched summary rows including
passive seats and chapter controls were the two census entries and the
state hashes at four Alpine checkpoints across seeds 42 and 8675309.
Recorded buildings, resources, decisions, production and promotion
events remained identical.

## Installed games through 250k

In addition to the three controlled districts, ran the three Solo seeds
and Alpine 1234 for 250k. These are tournament economies with starting
stocks and no forced losses. Count all promotion events at posts and
academies. The last two columns are interval GPM.

| Map, seed, seat | Coal / ore / gold | Iron | Swords / shields / beer | Coins made / spent | Recruits | Generals / Academy graduates | Total GPM | 200–225k | 225–250k |
|---|---|---:|---|---|---:|---|---:|---:|---:|
| Der Ring 1234 P0 | 310 / 228 / 145 | 105 | 52 / 53 / 57 | 108 / 108 | 58 | 60 / 53 | 0.11520 | 0.2112 | 0.1728 |
| Der Ring 42 P0 | 166 / 175 / 196 | 82 | 41 / 41 / 40 | 14 / 14 | 46 | 8 / 8 | 0.01536 | 0 | 0 |
| Der Ring 8675309 P0 | 257 / 211 / 159 | 106 | 53 / 53 / 59 | 56 / 56 | 59 | 45 / 45 | 0.08640 | 0 | 0 |
| Alpine 1234 P0 | 230 / 123 / 0 | 110 | 47 / 48 / 41 | 0 / 0 | 47 | 0 / 0 | 0 | 0 | 0 |
| Alpine 1234 P1 | 129 / 101 / 151 | 53 | 26 / 27 / 30 | 39 / 39 | 32 | 18 / 16 | 0.03456 | 0 | 0 |
| Alpine 1234 P2 | 58 / 0 / 50 | 11 | 5 / 6 / 0 | 50 / 50 | 6 | 26 / 19 | 0.04992 | 0.0384 | 0 |

* Solo 1234 continued to promote soldiers while minting 19 coins
  in the last window. Seeds 42 and 8675309 minted none. Both had
  soldiers waiting without a coin on every one of the last 781 reviews.
  Both ended with over 90 stored gold, over 100 ore and no free coal.
  Their last windows yielded 20 and four coal, respectively. Scarcity
  and competition between consumers remained material.
* Alpine P0 recruited but extracted no gold and made no coins.
  P1 had 12 depleted mines and no active ones at the end. Its last
  window yielded 24 gold but no coal or coins. P2 mined no iron ore
  and brewed no beer. Six original kits were the limit on recruitment.
  It ended with three meals and an empty class.

All six economies still had activity at 250k. Only Der Ring 1234 had
nonzero GPM in both final windows. The controlled ridges establish
continuous late training from zero military stock on both seats.
Starting soldiers, competing coal demand, access to different minerals
and depletion still limit what a larger class can accomplish.

## Replay and cost

* Saved all six FFA and Teams cases at 50k. For FFA 1234 the
  uninterrupted comparison agreed across 20 summaries, 640 building
  rows, 620 resource rows and 7,156 events. A separate resume matched
  all 4,203 later events, the checkpoint and subsequent state hashes.
  Roman X 1234 resumed at 25k and matched all 6,166 later events.
  The state digest includes native bytes and pilot state. A cold
  navigation cache changed some path, miss and visit counts. These
  observer counts and timing samples are excluded from state comparisons.
* Started twice at old 50k checkpoints for Solo, FFA and Roman X
  1234. The migrated summaries, building counts, goods and decisions
  were byte-identical across repeats. The new controller can change
  subsequent orders. No historic benchmark or v17 input was rewritten.
* Across the 48 matches construction planning changed from 41.504 to
  37.450 CPU seconds over 38,185 and 37,699 calls, respectively. Mean
  time changed from 1.087 to 0.993 ms. Attack assessment on the changed
  armies went from 91.977 to 99.607 CPU seconds. The attack policy did
  not change. Combined, the two categories grew from 133.481 to 137.057
  seconds, about 2.7%. Route calls went from 121,333 to 141,225 and
  visited nodes from 53.14 to 65.79 million. The largest construction
  review stayed at 62,083 counted spatial visits. A fully missed turn
  permits sixteen trials, bounded by 2,763,746 spatial visits compared
  with 2,252,636 before. Stock and staffing checks, candidates sorted,
  topology clones and ordinary worker updates are outside that bound.
* Enrollment shares the normal workplace dispatch pass. It orders
  available schools by class size, funding and stable flag ID. For a
  vacancy it checks at most twelve claims and four eligible ranks per
  connected depot, then uses ordinary pathfinding and door checks.
  A reduction releases at most twelve assignments. No class-wide
  worker search runs on every tick. Save restoration scans assignments
  once. A stopped class still occupies its places.
* The tournament shared the X270 with verification tasks. The slowest
  match averaged 1,452 ticks/s, but the longest measured step took
  1,731 ms and the slowest attack review 711 ms. Peak process RSS was
  26,460 KiB. These peaks exceed the 125 ms tick budget. Test probes,
  host contention and caches all affect wall time. No elapsed-time
  limit chooses work in the simulation. All 56 corridor results matched
  [M016.1](M016_1_FLAG_SPACING.csv) byte for byte and all 23 adaptive
  transport trials passed.

### Seven simultaneous players on the X270

Ran the two release test binaries sequentially after installation
verification. Use KARTE07, seed 1234, seven automated economies, normal
supplies, separate teams and 100,000 ticks. The M016.5 repeat matched
its archived summary byte for byte. The latest run balanced people
and products at all 35 samples. Timing is a single comparison on this
machine. The process includes test logging, snapshots and headless
simulation. It excludes interactive rendering.

| Measurement | M016.5 | M016.6 |
|---|---:|---:|
| User plus system CPU seconds | 23.738 | 26.561 |
| Process wall seconds | 23.924 | 26.997 |
| Simulation ticks/s | 4,228 | 3,745 |
| Longest step, ms | 50.11 | 54.55 |
| Peak RSS, KiB | 27,140 | 31,520 |
| Construction decisions / CPU seconds | 2,919 / 1.067 | 2,919 / 1.501 |
| Attack assessments / CPU seconds | 17,500 / 3.756 | 17,500 / 2.911 |
| Deliveries / mean seat latency in ticks | 14,096 / 443.63 | 15,117 / 514.26 |
| Meals / boards | 1,459 / 1,747 | 1,365 / 1,761 |
| Unreachable loads / failed supply checks | 0 / 0 | 5 / 1,315 |
| Recruits / new generals | 42 / 0 | 112 / 4 |
| Endpoint stalls | 0 | 0 |

CPU rose 11.9% overall. The average construction review cost 514 µs
against 365 µs. The higher cost includes planning for a larger economy
that grew from 287 to 323 completed buildings. The slowest observed
step in this control was below one game tick. Large battles in the
matched tournament still produced much longer outliers.

## Verification and player access

* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `git diff --check` passed. `cargo test --locked` passed 522 tests
  with 204 opt-in tests left for the release run.
* `cargo test --release --locked -- --include-ignored --nocapture` under
  Xvfb reported 726 passes, zero failures. All eight targeted Academy
  tests passed in release. The Roman X first-quarry test still verified
  physical cuts and deliveries. The original garrison promotion tests,
  occupation, siege, transport, production and survey checks passed.
* Ran the 31 additional [installation checks](../README.md#verify).
  All commands exited successfully. These include the extended sea and
  land workloads, Roman IV input, waterway and siege traces, campaign
  sessions, GL pixel checks under llvmpipe and rendering profiles.
  The Roman IV maritime continuation ran 100,000 ticks with 21 restores.
  The fixture guards for S2_SOLDIER_SAVE, S2_DISPATCH_SAVE, S2_TRADE_SAVE,
  S2_ARCHIPELAGO_SAVE and S2_DIRECT_SAVE reported missing private saves.
  Those branches remain unverified. A physical monitor comparison,
  faction-specific Academy artwork and a direct DOS comparison for
  unrelated rendering remain outside this result.
* Checked original installation and personal save hashes. The verification
  copies and review outputs remain outside the repository. No existing
  tracked or untracked project file was removed. The Git index remains unchanged.

### Native play and release

Built with `cargo build --release` for Linux x86_64. The executable is
`target/release/settlers2-rs`, 10,368,504 bytes. Its SHA-256 is
`45cee03f2472dab3d539286864710fb5ba21ce6f6695143086b794a5bdf7ec95`.

Ran the release under Xvfb with German data and disposable user state.
In Roman III and X, entered play in a 640 × 480 window, saved through
F2, loaded through F1, saved again to a different slot and exited.
The earlier four-place v18 game loaded at tick 69,280. The new Free Play
captures agreed byte for byte between debug and release.

On Der Ring the automated home seat placed its Academy at (39,85)
with HQ at (32,67). Recorded partial construction at 64,920, twelve
privates and an indoor coin at 69,080 and a general departing at
71,560. The latter class had eight privates and one of every higher
eligible rank. Loaded the games in the native 1024 × 768 window. Opened
the large-house tab and issued a new construction order. Opened the
working school, paused and resumed, reduced the target to eleven,
raised it to twelve, opened German help and released everyone by
reducing the target to zero. Then reopened four places.

The external review folder contains the full-window PNGs, a copy of
the executable and an offline comparison in `index.html`. Use the
scenario, seed and player filters to inspect individual settlements.
`M016_6_military.csv` contains cumulative and interval records.
`capacity_by_seat.csv` compares the two Academy designs.
`academy_expansion.csv` and `zero_stock.csv` cover the controlled
districts. The separate balance and continuation tables retain the
checks. No private save or installed screenshot is in the repository.

## Pre-commit review

Two regressions failed on the original M016.6 checkout. Both now
have automated coverage.

* [Survey flag loss](../src/logistics/campaign/tests/mining.rs).
  Territory can change after the field pass. Losing the flag left the
  geologist assigned to a missing junction until the following tick.
  Restoring a v17 save from that interval failed with
  `invalid field expedition`. A trial that recalled workers immediately
  changed later combat in FFA 1234. P3 dispatched a geologist to (55,118)
  at 44,655. P1 captured the post at (54,117) at 47,397. The final fix
  recognizes a previously allocated flag ID on load and leaves recall
  to the next normal field pass. The test removes the flag during a dig,
  restores immediately, checks worker identity and position on recall
  and compares 600 ticks. One geologist and one equipped hammer remain.
  A [negative control](../src/logistics/campaign/field/tests.rs)
  rejects an ID that was never allocated.
  Reproduced the same failure on the original release test build with
  `S2_AI_CASES=ffa S2_AI_SEEDS=1234 S2_AI_CHECKPOINT=47397`.
  The revised build matched the original digest `0422fc13` on that
  tick and resumed successfully. Through 100k all 7,156 events matched
  the uninterrupted run in order per seat, including 4,419 after the
  restore. The extra checkpoint flushes the seats' logs earlier. All
  620 resource rows, 640 building rows and 20 standard summary rows
  matched after excluding cache-dependent search counts.
* [Returned Academy coin](../src/logistics/tests/buildings/academy.rs).
  The warehouse porter could leave with a coin, find all eight flag
  slots full and return to the warehouse after the player paused the
  Academy or lowered its target to zero. The military coin exception
  recreated the canceled reservation. Both controls now release the
  returned coin for other orders. The test checks physical custody
  before return, zero outstanding deliveries afterwards and no coin
  consumption. The garrison rule and successful handoffs are unchanged.

Repeated all 48 matched games and the Roman VI and X controls through
100k. Summaries, decisions, buildings and resources matched the archived
M016.6 CSVs byte for byte. The 48 games alone contributed 540 summaries
and 128,448 events. All eight tournament checkpoints matched as well.
The 93 automated seats still recruited 1,571 soldiers and recorded
2,630 promotions, 632 of them to general. Soldier, recruiting kit,
coin and heavy industry balances reconciled. The 56 original flag
spacing measurements matched exactly and all 23 adaptive cases passed.
These comparisons exclude host timings.

After the fixes, formatting and strict Clippy passed. The standard
suite passed 525 tests and the release run with opt-in tests passed
729. All 31 additional installation commands succeeded. The five
private fixture exclusions listed above still apply. The native
release saved, loaded and saved again in Roman III and X under Xvfb.
The checked installation and personal save hashes were unchanged.
The reviewed `target/release/settlers2-rs` is 10,368,592 bytes,
SHA-256 `518ef5e2f4bbc2a40a5e260a2cdd4416e2cfb6a5cb3535fcc149f52c93ec776f`.

## Repeating the measurements

Use the installed German data root in `S2_DATA`. Keep output and saves
outside the checkout. The tournament runner creates a new directory
for each group. The optional capture directory must already exist and
be empty. The Der Ring capture uses ordinary Free Play settings with
one active seat, normal supplies and seed 1234. The test drives that
seat through the economic controller. Open the saved snapshots in the
native game to operate the class manually.

```bash
export S2_DATA="$HOME/Games/siedler2"
runs=$(mktemp -d)
mkdir "$runs/capture"
S2_ACADEMY_CAPTURE="$runs/capture" cargo test --release --locked --lib academy -- --include-ignored --nocapture
cargo test --release --locked --lib ai_flag_spacing -- --ignored --nocapture
cargo test --release --locked --lib adaptive_corridors -- --ignored --nocapture
target/release/coloniae --load "$runs/capture/training.s2rs" --windowed --resolution 1024x768

export S2_AI_SEEDS=1234,42,8675309 S2_AI_TICKS=100000 S2_AI_INTERVAL=25000
run_tournament() {
    cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
}
S2_AI_CHECKPOINT=50000 S2_AI_CASES=ffa,teams S2_AI_DIR="$runs/battle" run_tournament
S2_AI_CASES=solo,duel,islands,alpine,rich,scarce,cramped,granite,archipelago \
    S2_AI_DIR="$runs/open" run_tournament
S2_AI_CASES=roman1,roman2,roman3,roman4,roman5 S2_AI_DIR="$runs/roman" run_tournament
S2_AI_TICKS=250000 S2_AI_CHECKPOINT=125000 S2_AI_CASES=solo S2_AI_DIR="$runs/ring" run_tournament
export S2_AI_SEEDS=1234
S2_AI_CHECKPOINT=25000 S2_AI_CASES=roman10,roman6 S2_AI_DIR="$runs/chapter" run_tournament
S2_AI_TICKS=250000 S2_AI_CASES=alpine S2_AI_DIR="$runs/long" run_tournament
S2_AI_CASES=ffa S2_AI_DIR="$runs/straight" run_tournament
S2_AI_RESUME="$runs/battle" S2_AI_CASES=ffa S2_AI_DIR="$runs/restored" run_tournament
S2_AI_RESUME="$runs/chapter" S2_AI_CASES=roman10 S2_AI_DIR="$runs/xrestore" run_tournament
S2_AI_CASES=custom S2_AI_MAP=DATA/MAPS4/KARTE07.WLD S2_AI_CAST=0123456 \
    S2_AI_TEAMS=ABCDEFG S2_AI_DIR="$runs/seven" run_tournament
for group in battle open roman chapter ring long seven
do
    python3 tools/ai_military.py "$runs/$group" >"$runs/${group}_military.csv"
done
```

Generate rate tables from uninterrupted runs including tick zero.
Compare resumed event suffixes separately. A restored game does not
contain an observer's complete event history. Only compare military
rates after reconciling actual officer promotions to the cumulative
general count. A ceremony at a post and one at an Academy have the
same economic weight. A transfer has none.

## Six-coin Academy follow-up

29 December 2026 · German Gold · Native Linux x86_64

With only the stock limit raised, the [workshop test](../src/render/interface/context.rs)
never saw a third coin on its six-step road in 18,000 ticks. The funded
computer district peaked at three stored and incoming coins combined.
Allowing one new Academy order per 240-frame pulse lets deliveries
overlap. The window now shows all seven stock levels from zero to six.
Only delivered coins light up. Ordinary garrisons retain their original
order rule and capacities of one, two, four and six.

The [logistics tests](../src/logistics/tests/buildings/academy.rs) cover
six pending reservations, cancellation, direct shipment eligibility,
five stored plus one incoming, six stored and further training. Both
forms of a formerly full [v18 Academy](NATIVE_SAVES.md#military-academy-v18)
resume with the same physical stock, orders and deterministic continuation
as a class with the current demand index. The two-school run again sent
52 generals home for 58 coins and 208 advances.

In the [50,000-tick district](../src/logistics/campaign/tests/defense.rs)
the two-coin budget sustained one class, peaking at twelve inside.
With 64 starting coins the district reached six committed coins at one
school, opened a second at tick 18,093 and filled all 24 places. It
minted 39 coins, spent 101 and finished with 82 generals in storage.
Both budgets preserved the HQ reserve. The 48-match figures above
remain measurements of the earlier build.

Repeating the [250,000-tick controls](#industrial-and-defensive-controls-through-250k)
gave 126 new generals on the home seat, 125 on the rival seat and 14
in the limited district. The two sustained economies each trained 13
in the final 25,000 ticks. All three restored a full post with a general
after the controlled loss and subsequently recruited a replacement.

For a [replacement chapter](PLAYER_GUIDE.md#legacy-fan-campaigns), use
a disposable German installation with a custom chapter I RTX file,
the original map and diary, fortress permission and a sight event
unlocking the mint. Supply 60 privates and 80 coins. On the old release,
build at (35,40), connect the flag to HQ and save with both coins lit.
On the updated debug build the tick 7,376 save opened with two bright
and four shaded slots. At tick 16,615 a coin waited at the HQ flag
with five bright slots. At tick 17,444 all six were bright. This checks
one native script and its permissions. No third-party pack was supplied.

Repeated construction from the Gold launcher through **Römische
Kampagne** and **Kapitel spielen**. Stopped the class, changed its
target from twelve to eleven and back, then resumed. The red cross
appeared on the wall and cleared on restart. Loading the six-coin
save in the optimized game and saving again while paused produced
identical bytes.

Compared the original and updated native releases on Der Ring, seed
1234, at tick 69,365. Pause and reload the stopped class at (39,85)
in a 1024 × 768 Gold window centered at (39,84). At 25%, 50%, 75%,
100%, 150% and 200% zoom the changed area at the Academy contained
16, 44, 70, 120, 268 and 480 pixels respectively. The sign moved
eight native pixels left and nineteen down on the Roman façade.
The [sprite test](../src/render/settlement.rs) checks every opaque
span against the shared gateway at all six scales for each nation.
This comparison excludes unrelated palette cycling elsewhere on the
map. Gold has no Academy for a direct DOS comparison.

The [default and installation checks](TESTING.md#installation-checks)
ran under Xvfb with temporary user state. Formatting and strict Clippy
passed. `cargo test --locked` passed 529 tests. The release suite with
`--include-ignored --nocapture` reported 735 passes and zero failures.
Nine private saves were available. The five optional fixture exclusions
in the original report still apply.

The 31 additional installation commands passed, including the llvmpipe
pixel comparison and 100,000 maritime ticks with 21 restores. A separate
`visual_` run passed 30 tests. The [25,000-tick Solo tournament and
military report](TESTING.md#ai-and-campaigns) also completed.

`cargo build --release --locked` produced `target/release/settlers2-rs`,
10,369,088 bytes, SHA-256
`4df09ce8c94050a1beeb99266959bcbd239c517a1dd0dd33bd55c66a34962307`.
The 640 × 480 Roman I smoke test showed building sites and restored
the paused settlement at tick 19.
In the replacement chapter the same release loaded the two-coin save
at tick 7,376 and showed all six coins at tick 18,923. Saved, reloaded
and saved again while paused. The two v18 files matched byte for byte.

## Academy artwork on Roman IV

29 December 2026 · German Gold · Linux x86_64 · Xvfb

Applied the supplied `Coloniae-II-Academy.patch` to `52b6255`.
The 120 × 100 map and frame PNGs match the patch byte for byte.
The [artwork tests](../src/assets/academy.rs) check that every beam
fits inside the completed house and that the gate meets the road at
the sprite origin. The [Gold construction sequence](ARCHAEOLOGY.md#academy-coin-stock-and-stop-sign)
and the simulation determine which rows appear. The workshop portrait,
catalogue icon and gameplay rules are unchanged.

To reproduce with German data and disposable user state, run
`target/release/coloniae --campaign 4 --windowed --resolution 1024x768 --silent`.
On `MISS203.WLD`, choose **Militärakademie** on the large-building tab
at (19,29). Connect its flag to HQ. Follow the builder, then click the
gate and toggle production off and on.

The release passed this sequence in a fresh game and loaded checkpoints
from `52b6255` in a 640 × 480 window. The timber frame rose between
ticks 1,667 and 2,384. At 3,099 the base covered the first few rows of
timber. At 3,814 the lower walls covered the frame and the rafters
remained visible. The completed building at 5,251 met the road at the
same threshold. All 5,799 opaque pixels matched the palette-mapped
house at native scale.

At tick 5,321 the patch's (+13, −25) sign overlapped the last arch.
Moved the anchor six native pixels right and one up to (+19, −26).
All 60 sign pixels now land on the stone wall with the supplied tilt.
At 25%, 50%, 75%, 100%, 150% and 200% zoom the mark covered 8, 23, 35,
60, 133 and 240 pixels respectively. Comparing the same paused scene
before and after the adjustment showed no changes outside the two
sign positions and cycling water colors.
The [installed regression](../src/render/settlement.rs) checks the sign
against all four national sprites and verifies that other map slots
resolve to their original shapes. Clicking the gate opened the same
workshop at each zoom. At native scale, clicking the new roof five
pixels left and 73 above the entrance also opened the workshop.

For a control, reload the private Roman IV input checkpoint at tick
69,972 in both builds, paused at (17,29) in a 1024 × 768 window.
The control includes workshops and stopped military posts. All six
views matched outside the cycling water palette. The Academy is a
native addition, so no equivalent Academy scene exists in DOS Gold.

Formatting, strict Clippy, 535 [default tests](TESTING.md#default-checks)
and the baseline and routing examples passed. The [installed release
suite](TESTING.md#installation-checks) reported 742 passes and no
failures, including all 17 Academy tests. Nine private saves were
available. The same five optional fixture exclusions apply as in the
six-coin follow-up.

`cargo build --release --locked` produced
`target/release/coloniae` with SHA-256
`e001ad81c6d05e3d12550492c7adc90c79c4af927abe8a84b33ab7ea56134478`.
The 640 × 480 Roman I smoke test restored the paused game at tick 19.
