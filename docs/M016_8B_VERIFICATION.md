# M016.8b · Sustained offensives, reinforcement and territorial consolidation

**Final review.** See the [replays, corrections and final measurements](M016_8B_REVIEW.md)
and [final comparison](M016_8B_COMPARISON.csv). The results below
retain the initial candidate for comparison.

Starting revision `99c47bf`. German Gold data, standard rules. The
[M016.8a report](M016_8A_VERIFICATION.md) describes the opening planner,
the reconnaissance budget and the directed campaign treaties.

## Investigation before changing the planner

**Verified original behavior.** In the reconstructed Gold sources
`game/playerst.cpp` (359–419) counts each military rank with weight one
through five. See the comparison window in `statswin.cpp` and the
sampling in `trans.cpp` (1147–1162). `attack_master.cpp` (80–176)
compares available attackers with a building estimate, values nearby
buildings and recaptures, limits the commitment and selects ranks.
I found no corresponding history of repulses in this decision.
The garrison order path in `garrison.cpp` (551–616) can dispatch more
soldiers to a contested post. The [follow-up investigation](M013_FOLLOW_UP_ATTACKS.md)
covers the physical behavior. These sources establish the mechanics.
The strategic policy below is an intentional native extension.

**Verified M016.8a behavior.** In Free Play, a passing profile review could
send every eligible soldier up to the profile maximum. The AI protected
the HQ and a fraction of each post. The next review saw any replacements
that had arrived in the meantime. It rejected a second order against a
live battle, but could open another front immediately. After a repulse
there was no record of the cost or even that a battle had happened.
Visible pennants and building type describe a snapshot. They say little
about the defenders a connected post can receive while an attack marches.
The comparison graph, depletion of other posts and rate of replacement
did not enter the decision.

### Vier Inseln, seed 1234, seat one against three

I replayed the release baseline and traced the seven approvals in an
isolated diagnostic build before editing gameplay. I logged accepted
candidates, legal sources and routes, the two settlements immediately
before dispatch and the target and loser at each lethal exchange.
Enemy stocks and inbound orders below are retrospective evidence only.
The visible comparison graph samples every 180 frames. The instantaneous
census includes soldiers marching, fighting, in posts and in reserve.

All **46 were privates**, including every soldier in the four orders
that preferred strong ranks. There were no promotions on either side.
A is (141,97) and B is (148,93). The only passing candidate on each
review received all the route-eligible soldiers, below the cap of 12.
The post count shows visible pennants and, after the slash, the actual
commitment including inbound or returning defenders. Losses are one
against three, attributed by target even when operations overlap.
The table uses zero-based seat numbers throughout.

| Start | Target | Score | Post | Minimum | A+B | Other attackers still out | Losses | Repulse |
|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 41481 | Guardhouse (129,88) | 226 | 1/3 | 2 | 5+0 | 0 | 5/4 | 43445 |
| 43881 | Guardhouse (129,88) | 202 | 3/3 | 4 | 5+0 | 0 | 5/3 | 45704 |
| 44601 | Guardhouse (151,79) | 235 | 3/3 | 4 | 5+3 | 4 | 8/5 | 47089 |
| 45801 | Guardhouse (129,88) | 260 | 2/3 | 3 | 5+4 | 5 | 9/6 | 48723 |
| 46521 | Fortress (156,79) | 250 | 1/9 | 2 | 4+4 | 9 | 8/11 | 49551 |
| 47241 | Guardhouse (151,79) | 228 | 2/3 | 3 | 3+3 | 12 | 6/2 | 49584 |
| 49161 | Guardhouse (129,88) | 200 | 3/3 | 4 | 3+2 | 3 | 5/3 | 51064 |

The graph column gives the most recent strength and the value 20 short
samples earlier, one then three. The two supply columns give soldiers
stationed, free in stores, held at HQ and on garrison journeys. Meals
and recruitment are cumulative. Equipment is uncommitted beer, swords
and shields for one. Neither side had stored coins.

| Start | Census | Graph now, earlier | Supply one | Supply three | Recruits | Meals | Equipment |
|---:|---:|---|---|---|---:|---:|---|
| 41481 | 61/66 | 61,59 / 66,64 | 14/37/9/0 | 17/38/9/2 | 15/20 | 57/82 | 0/2/3 |
| 43881 | 58/63 | 58,61 / 63,65 | 17/29/9/3 | 22/32/9/0 | 17/21 | 61/88 | 0/1/1 |
| 44601 | 57/62 | 58,61 / 62,66 | 22/19/9/3 | 20/31/9/1 | 17/21 | 63/91 | 1/1/1 |
| 45801 | 51/59 | 51,62 / 59,65 | 25/12/9/0 | 19/27/9/2 | 18/22 | 66/95 | 4/0/0 |
| 46521 | 46/58 | 47,59 / 58,64 | 23/3/9/2 | 20/18/9/9 | 18/23 | 67/97 | 5/0/0 |
| 47241 | 41/54 | 42,57 / 54,63 | 20/0/9/0 | 27/14/9/2 | 18/23 | 68/98 | 6/0/0 |
| 49161 | 27/42 | 27,53 / 42,58 | 18/0/4/1 | 29/1/9/2 | 19/24 | 74/104 | 7/0/0 |

In particular the fortress had eight additional claims on its roster
when it displayed one pennant. The one favorable exchange there did
not break the supply line. One's ratio dropped from 92% to 64%.
Its equipment bottleneck had shifted from beer to arms by order four.
There was no spare stock to refill either source by order six.

At 40k one had 43 free soldiers, nine held and nine stationed. At 50k
the same counts were zero, four and fifteen, with twelve post vacancies.
Recruitment went from 15 to 19 to 21 at 40k, 50k and 60k and stayed at
21 through 100k. At 60k the army had lost 51, yet still held eight posts
and 1,337 tiles. The territorial collapse lagged the manpower collapse.
Three opened its counterattack on (148,93) at 53,083, failed twice, then
took the following posts.

| Tick | Post |
|---:|---|
| 61,866 | (148,93) |
| 67,141 | (141,105) |
| 68,650 | (142,112) |
| 69,890 | (141,97) |
| 73,253 | (146,114) |
| 79,352 | (142,119) |
| 84,392 | (151,118) |

At 100k one had five soldiers, one post, 295 tiles and 19 finished buildings.
Three had 48 soldiers, 25 posts, 2,986 tiles and 58 finished buildings.
One had made 143 meals and delivered 2,735 loads, against 239 and 3,402.
One was eliminated by 300k. The original seed and the two withholding
controls below keep the same map, settings and starting inventory.
Withholding an approved order changes subsequent RNG consumption and
economic decisions. These are sensitivity tests, not isolated estimates
of the value of one soldier.

The traced replay reproduced the 100k checksum `f8c76616`. I withheld
only seat one's approved departures after the rank draw through 49,161
inclusive. No restrictions applied after that tick.

| First withheld tick | 100k checksum | Later conduct | Strength | Recruits | Fallen | Posts | Land | Meals |
|---|---|---|---:|---:|---:|---:|---:|---:|
| None | f8c76616 | Seven repulses | 5 | 21 | 62 | 1 | 295 | 143 |
| 41481 | 44bdd3ab | Five new attacks from 49,401, no capture | 16 | 26 | 56 | 5 | 889 | 180 |
| 44601 | 677eed67 | Six more attacks, two temporary gains | 17 | 31 | 60 | 8 | 1,086 | 213 |

**Inference.** The depletion and poor sequencing contributed to the
collapse. Concentrating later helped even though one still suffered
heavy losses. Both controls also demonstrate the flaw in waiting alone.
The same policy resumed dispatching large forces as soon as it could.
Three remained economically stronger. Neither control proves that
avoiding battle entirely would win the game.

### Gold availability

An offline count of the installed WLD resource layer (nonempty gold
nodes on each starting continent, wrapped hex distance, ignoring paths)
gives the following lower bounds. No such query is available to the
planner. These are potential deposits, not known signs or legal mines.

| Map | Nearest gold by start, in steps |
|---|---|
| Vier Inseln | 37, 40, 33, 35 |
| Kampf in der Mitte | 20, 50 |
| Der Ring | 24, 7, 13, 15 |
| Alpine control | 10, 9, 5 |

All twelve baseline island economies had zero gold production, promotions
and new generals at 100k. Even at 300k on seed 1234 three had obtained
77 gold but minted no coins. Its first gold mine finished at 211,245.
It had used 316 coal and had none in storage at the endpoint. On the
duel map only seat zero promoted any soldiers across the three 100k
starts. Substantial economic asymmetry thus precedes a generals-only order.

## Implementation decisions

**Authority and rank.** Keep campaign target sets, cast opportunities,
chance, threat, force limits, HQ pacing, CPU barriers, physical scouts,
directed promises, human secession and the catapult exception. A computer
order uses the [ordinary dispatcher](../src/logistics/campaign/army.rs).
The number of generals inside each post is a hard ceiling in addition
to its range, sortie setting and one-third guard. The gate defender,
an intercepted soldier away from a post, a graduate in storage and a
soldier on the road cannot be counted. A source under attack stays home.
Before mutating any post the dispatcher validates the ranks for every
source. It then takes exactly rank four, even when the profile would
have preferred the weakest. Human selection and existing mixed columns
in old saves retain their original semantics.

**Strategy.** For each known, permitted opponent, compare the sums of
strength in short graph samples 0, 1 and 2. Compare that ratio with the
one from samples 10, 20 and 30. A rising or falling advantage adjusts
the recent percentage by half the difference, at most five points.
Cap ratios at 200% and use a neutral 100% until both histories exist.
This damps one-sample reversals. The number also enters the ranking
of competing targets. The AI never reads a live enemy roster.

| Adjusted strength | Opening guidance, in addition to the leader minimum |
|---|---|
| Below 70% | Recover. Only consider taking back a one-pennant post with three spare generals above estimated resistance. |
| 70–89% | Require two extra generals and an exposed one-pennant post or a recapture. |
| 90–109% | Require two extra generals, one for recapture. |
| 110–149% | Require one extra general. |
| 150% and above | Permit local parity and a second concurrent target. |

These are admission margins for a new operation. Actual paths, the
guard, changing flags, recent exchanges and campaign policy can veto
it. At most twenty targets and six field routes enter the opening or
support search on an eligible review. A failed route does not count
toward the final force.

**Recovery and support.** Remember eight openings per side. Compare
own casualties with new recruits and promotion steps since the oldest
opening on the last short chart (7,200 ticks). A deficit of at least
three with fewer than four rank advances per loss suspends commitments
unless the comparison is already dominant. Four advances are a measure
of training throughput. A general must still arrive physically.
After a failure an unchanged target requires a larger column. Fewer
pennants, a ten-point strategic improvement or new training can reopen
the decision. An unfavorable exchange still sets a floor at the previous
commitment if the flags have held. The end of the recovery window alone
does not clear the target record.

A matching live column can receive one further group if it has won
an exchange, has at least as many victories as losses and needs help
against the observed resistance. Support also requires an adjusted
ratio of at least 90%, a viable group and legal routes. It cannot
displace the active fighter or join someone else's operation.
Dispatching more soldiers does not imply they will arrive in time.

**Production and occupation.** Competitive Free Play gives reported
gold and coal priority when it has trainees but few generals in the
reviewed district. A staffed coal mine with food can support a mint
proposal while the stockpile is empty. A funded Academy can start with
two available trainees. The existing controls direct coal toward the
mint in a coin shortage and allow posts to yield coins to a class.
Ordinary staffing, food, coin costs, mining, promotion intervals and
warehouse reserves still apply.

When trained soldiers wait behind a full, connected and undertrained
frontier, the computer can lower the frontier slider one step from
100% for one 40-tick review, at most once per 2,880 ticks. This uses
the existing weakest withdrawal and strongest refill. An active battle,
an inbound garrison journey or an unsettled capture inhibits the change.
The occupation setting is shared across the frontier. A replacement can
be delayed. The extra economic priorities and rotation are confined to
Free Play.

The existing road repair pass gives a captured post extra weight for
the garrison it can serve. It still tests at most two connections and
rotates the second. Real survivors and warehouse journeys fill the post.
New openings wait for a walking link to a depot and at least the source
guard, up to 3,600 ticks so an impossible connection cannot freeze the
whole settlement. A late repair remains eligible.

**Contested posts.** The first candidate exposed a loophole in
Kampf in der Mitte. The Guardhouse at (106,60) changed hands at
126,720, 151,130, 155,962, 161,840, 164,668, 175,696, 177,283,
191,636 and 193,757. The first occupation lasted 24,410 ticks
without a supply road. The candidate counted every capture as a
success. It recorded one failure and no repeated failures in this
duel, yet kept only four of twelve gains and none had walking access
at 300k. I added a check against earlier successful operations at the
same post against the same opponent. After losing two such gains, the
next attempt needs more troops than the last victory, including its
support, unless both the pennants fall and the strategic ratio improves
by at least ten points. The first counterattack stays available.

**Persistence.** The optional [v21 record](NATIVE_SAVES.md#offensive-history-v21)
is part of the native checksum. It wraps existing records including
v20 treaties. A save without an operation needs no extension. The
commander starts with no memories when loading a previous version.
It cannot infer the progress of a preexisting live attack from hidden
state. Soldiers in that attack finish normally.

## Matched games at 100,000 ticks

The [per-seat comparison](M016_8B_INITIAL.csv) includes every seat,
the two builds, both horizons and the final simulation checksums.
The original 16 cases at 1234, 42 and 8675309 contain 93 computer and
15 passive seats. The 33 quiet controls retain their M016.8a checksums.
The following table covers all 51 computer seats in the 15 hostile
Free Play games, including those that fell quiet. All players in a match
use the same policy. Aggregate land includes expansion into neutral
ground. These results cannot establish head-to-head superiority.

| Hostile Free Play | M016.8a | M016.8b |
|---|---:|---:|
| Games with combat / seats attacking | 15 / 49 | 9 / 16 |
| Median first order, games with an attack | 46,040 | 47,961 |
| Openings / soldiers including support | 509 / 2,411 | 92 / 445 |
| Failed / repeat failures / pending | 313 / 171 / 3 | 14 / 0 / 7 |
| Posts taken / held / held with walking access | 188 / 156 / 135 | 70 / 68 / 51 |
| HQs destroyed / defeated seats | 5 / 3 | 1 / 0 |
| Deaths / deaths per post captured | 2,990 / 15.90 | 1,047 / 14.96 |
| Attacker deaths per post captured | 9.09 | 1.96 |
| Attacker deaths by rank, lowest to highest | 1,601 / 5 / 7 / 6 / 90 | 0 / 0 / 0 / 0 / 137 |
| Recruits / promotion steps | 1,316 / 1,702 | 1,449 / 2,568 |
| Gold mined / coins minted | 1,073 / 653 | 1,312 / 830 |
| Generals produced / from Academies | 389 / 315 | 592 / 524 |
| Generals lost from census / still present | 117 / 272 | 166 / 426 |
| Free in storage / held at HQ | 37 / 211 | 371 / 367 |
| Stationed / garrison vacancies | 1,498 / 1,004 | 2,999 / 511 |
| Controlled tiles / posts | 99,170 / 781 | 123,093 / 1,041 |
| Meals / boards | 10,203 / 26,984 | 11,374 / 29,054 |
| Deliveries / disconnected buildings | 156,922 / 158 | 173,176 / 131 |
| Access cuts / completed buildings removed on loss | 613 / 402 | 344 / 172 |
| Surviving AI seats with no output for at least 4,800 ticks | 1 | 1 |

The strength table below sums the rank-weighted census at the sample
ticks. It shows the cost of the old midgame offensives and the change
in replacement capacity, including promotions. The new policy also
spends more of the highest rank. It cannot protect generals from the
risk of a large group of defenders arriving during the march.

| Tick | 25k | 50k | 75k | 100k |
|---|---:|---:|---:|---:|
| M016.8a | 4,293 | 4,363 | 2,922 | 2,954 |
| M016.8b | 4,293 | 4,998 | 5,234 | 5,739 |

| Three seeds each | Openings before → after | Captures before → after | New generals in M016.8b | Ready / short of generals |
|---|---:|---:|---:|---:|
| Vier Inseln | 109 → 0 | 27 → 0 | 2 | 0 / 4,792 |
| Kampf in der Mitte | 23 → 0 | 4 → 0 | 9 | 0 / 1,161 |
| Der Ring, free for all | 171 → 33 | 77 → 24 | 256 | 76 / 967 |
| Der Ring, fixed teams | 143 → 42 | 56 → 30 | 233 | 149 / 1,419 |
| Alpine | 63 → 17 | 24 → 16 | 92 | 43 / 1,097 |

Only 268 of 9,704 otherwise large enough candidate forces had the
required generals. Of the 51 seats, 32 had at least one such shortage
and never had a ready column. All six quiet hostile games lacked a
ready column. There is no timer that releases privates for offensive
duty. At 8 Hz a 100k wait is almost 3½ hours at normal speed. The
change in military tempo is substantial, including on maps where some
players have enough gold.

**Support.** Fourteen follow-ups sent 40 generals. Eight supported
operations took posts and held them to the cutoff. Five ended without
a capture and one was still active. In Der Ring free for all, seed 1234,
one sent five at (67,99) at 49,881 and three at 50,601. The attack
ended in failure at 57,686. A later group of six left for (85,32) at
93,321, received three more at 94,521 and took the post at 98,880.
These outcomes show the limits of extrapolating from an early exchange.

**Access.** All captures started with an access cut. The initial cut
was repaired in 164 of 188 cases before and 51 of 70 after. Among
completed repairs the median improved from 187 to 157 ticks. Only
43 of the latter 51 finished within 3,600 ticks. Seventeen gains
remained unconnected at the endpoint in each build on their initial
cut. Some other posts lost the road again. Holding a flag alone
overstates the benefit of conquest.

I replayed the nine games with captures in an isolated diagnostic
build. At each sample I inspected a copy of the topology. All 68
retained posts had soldiers. For each of the 17 without a walking
link I checked spare helpers, entrance ownership and the same land
road step predicate as the repair search, first with the normal
16-step radius and then without the radius. All had a friendly entrance
and spare labor. Five had no connected flag within 16 steps. None of
the 17 had a legal direct connection even in the unrestricted search.
This probe does not test reorganizing existing roads, adding intermediate
flags or capturing a route through other territory. It never feeds
information to the commander.

## Extended games at 300,000 ticks

All six short games without hostilities eventually had attacks.
The two Der Ring matches and the six delayed games give the following
paired outcomes. Every extended match restored at tick 150,000.
The protected Roman IV run is separate. Values run from M016.8a to
M016.8b. First and last orders here are for the revised build.

| Game | First / last order | Openings | Repeat failures | Captures | Held | Held with access | Deaths |
|---|---:|---:|---:|---:|---:|---:|---:|
| Vier Inseln 1234 | 132,440 / 286,362 | 51 → 23 | 18 → 1 | 17 → 20 | 17 → 15 | 17 → 13 | 303 → 96 |
| Vier Inseln 42 | 158,601 / 203,961 | 68 → 18 | 29 → 0 | 23 → 18 | 18 → 18 | 18 → 14 | 339 → 50 |
| Vier Inseln 8675309 | 148,280 / 298,521 | 65 → 35 | 24 → 0 | 20 → 34 | 19 → 34 | 19 → 28 | 317 → 125 |
| Kampf in der Mitte 1234 | 125,960 / 268,760 | 41 → 15 | 11 → 2 | 17 → 12 | 12 → 7 | 12 → 4 | 135 → 62 |
| Kampf in der Mitte 42 | 102,440 / 196,520 | 33 → 16 | 17 → 0 | 8 → 16 | 4 → 16 | 4 → 14 | 107 → 61 |
| Kampf in der Mitte 8675309 | 108,440 / 270,680 | 32 → 10 | 14 → 1 | 11 → 7 | 7 → 5 | 5 → 2 | 121 → 29 |
| Der Ring free for all 1234 | 49,881 / 297,561 | 93 → 54 | 10 → 3 | 58 → 45 | 35 → 42 | 34 → 39 | 382 → 349 |
| Der Ring teams 1234 | 49,881 / 281,481 | 69 → 59 | 8 → 4 | 42 → 49 | 38 → 45 | 36 → 41 | 350 → 372 |

| Eight competitive games, 26 seats | M016.8a | M016.8b |
|---|---:|---:|
| Attacking seats / openings / soldiers sent | 26 / 452 / 1,698 | 16 / 230 / 879 |
| Failed / repeat failures / pending | 249 / 131 / 0 | 25 / 11 / 0 |
| Captures / held / held with access | 196 / 150 / 145 | 201 / 182 / 155 |
| HQs destroyed / defeated seats | 7 / 5 | 4 / 2 |
| Deaths / per captured post | 2,054 / 10.48 | 1,144 / 5.69 |
| Attacker deaths by rank, lowest to highest | 1,083 / 1 / 1 / 3 / 20 | 0 / 0 / 0 / 0 / 165 |
| Attacker deaths per captured post | 5.65 | 0.82 |
| Recruits / promotion steps | 1,349 / 1,303 | 1,523 / 3,279 |
| Generals produced / from Academies | 300 / 148 | 763 / 558 |
| Generals lost from census / still present | 28 / 272 | 247 / 516 |
| Strength at 50k / 100k / 150k | 1,622 / 1,132 / 1,445 | 2,120 / 2,715 / 3,703 |
| Strength at 200k / 250k / 300k | 1,732 / 1,861 / 2,035 | 4,003 / 4,136 / 4,200 |
| Stored free / held at HQ / stationed | 0 / 28 / 823 | 0 / 61 / 1,879 |
| Land / posts / garrison vacancies | 60,085 / 488 / 469 | 86,608 / 762 / 671 |
| Meals / boards / deliveries | 13,976 / 34,897 / 187,643 | 18,122 / 40,899 / 233,365 |
| Access cuts / completed buildings removed on loss | 492 / 402 | 766 / 281 |
| Disconnected buildings / surviving stalled economies | 30 / 2 | 111 / 2 |

Five waves committed 14 generals. Three supported captures were
retained and two supported attacks failed. Of 24,272 considered
forces large enough on headcount, 648 were ready. All ten seats
that never attacked lacked a ready column. Eight produced no
generals and the other two produced two each. No soldier remained
free in a warehouse at 300k on either build. Recruitment covered
aggregate casualties only on the revised build. The gains were
uneven. Individual participants could still be destroyed.

**Supply regression.** The share of retained posts with access dropped
from 97% to 85%. Of 111 open walking cuts, 75 began when the owner
lost a post and five at HQ loss. Another 26 began on taking a post.
For comparison those counts were 21, zero and four of 30 in M016.8a.
A single loss at 176,307 accounts for 21 remaining cuts for seat
three on Vier Inseln 42. A loss at 208,064 accounts for 14 for
seat two on 8675309. Captures can leave long-lived economic damage
even when every surviving settlement still produces goods.

I checked the four competitive seed 1234 end states directly. All 109
retained posts had an occupant. Of the 12 without access, 11 lacked
a direct legal road even with the radius removed and one exceeded
the radius. The diagnostics matched 693 sample hashes in the short
runs and 434 after resuming the four extended games. The new priority
improves a reachable post's place in the repair queue. It cannot
guarantee supply through a severed district.

**Prolonged inactivity.** Both seed 42 games fell quiet for the last
96k ticks or more. During the final 50k the only attacking seat in
each game had zero ready columns and 209 (duel) or 638 (islands)
otherwise viable candidate forces short of generals. On Vier Inseln
seat zero produced 119 gold and only one coin. Its first coal mine
lost access at 46,839. Three others exhausted at 73,101, 78,189 and
152,781. The mint finished at 148,125. No new coal was produced
after 200k. All other extended games had orders after 250k. These
runs establish a real risk of stalemate without further supply.
There is no claim that either quiet match will eventually finish.

### Vier Inseln

The original seat one regression does not recur. On 1234 it sent
no attacker at all. It had 24 posts, 2,750 tiles, 86 strength and
40 recruits at 100k. At 300k it had 35 posts, 3,541 tiles, 102
strength, 93 recruits, 37 deaths, 882 meals and 11,810 deliveries.
Its 159 survey results comprised 20 iron, 47 coal, 25 water and 67
empty signs. Eleven survey orders and a functioning iron economy
did not produce a gold report. It could replace ordinary losses and
hold land, but never trained a general. The first general on the map
appeared at 107,259. The first attack came at 132,440. The other
three seats eventually trained 150 generals, made 23 attacks, took
20 posts and kept 15. Two settlements had been eliminated at this
point in the old run. All four survived here.

### Kampf in der Mitte

After the adjustment, the Guardhouse changed hands five times on
1234. Seat zero switched to (77,73) at 163,160 and other targets
followed. At (106,60) one had a connected full garrison at the
165k sample. Zero took it back at 226,640. Only the eight latest
operations can influence retry requirements. By 300k the diagnostic
road search found an approach to a served flag 23 steps away, outside
the normal repair radius. Zero held the building with two soldiers.
The duel finished with seven retained gains, four connected. This
improves on the first candidate's four and zero, but trails the
original twelve and twelve.

One recaptured (77,73) at 169,434. Zero lost two generals there on
each of three orders at 172,520, 183,320 and 210,440. The Academy
graduated three replacements between the first two attacks. There were
another five general promotions before the third. The commander can
afford a retry without having solved the tactical problem. The
replacement test reduces rapid repetition but cannot guarantee that
the next force will perform better.

### Der Ring

On 1234 the free-for-all and fixed-team games each had only two
attacking seats, one and three. Both games lost the headquarters of
zero and two. The defeat flag and economic survival are distinct.
At the cutoff two had no depot and had produced nothing for over
140,000 ticks in each game, yet still existed in the simulation.
The fixed-team game lost 418 meals of production relative to M016.8a.
By seat, production went from 849 to 246, 946 to 906, 299 to 181
and 175 to 518. Three survived and developed where zero had previously
done so. The two remaining productive sides launched attacks after
250k in the team game.

Seat two shows why gold alone is a poor measure of readiness. In the
team game it finished a mint at 21,789 and an Academy at 29,853.
It mined 74 gold, used all 32 starting coal, made six coins, trained
two generals and recruited just 15 soldiers. It had seven coal signs
near (60,3) and never built a coal mine. The baseline also used all
32 coal and mined none. In the diagnostic replay eight coal plots
had road access at 15k, but the settlement's construction budget was full.
At 20k it had 14 meals in stores against the existing 18-meal reserve
for a third competing mine. By 30k it could start a project and had
only two meals. Stocks were empty at every 5k sample from 35k to 100k.
Its first major territorial losses came later. This supply problem
predates the offensive change. It now precludes the mixed-rank attacks
that seat two had used before.

## Campaign and exploration controls

* In protected Roman IV, seed 1234, the simulation ends at `41c45eb4`
  on both builds at 300k. Neither rival launched a conventional attack.
  Seat two had 100 free soldiers, nine held at HQ, 38 stationed and
  2,541 tiles. Its promise to the human remains binding. Surplus troops
  here are consistent with the script.
* With a developing home economy, Roman VI seat two replaced seven
  openings with four generals at 87,762 followed by three at 89,562.
  It took (62,55) at 92,421. Both builds took one post. Deaths fell
  from 39 to 15. Roman IX had no combat in either run. In Roman X
  the protected first rival kept its promise. The hostile second
  rival went from five failed orders costing 25 soldiers to none.
  It had only one general, produced 23 gold and minted no coins.
  A hostile campaign actor can become less dangerous under this
  doctrine even when the script allows an attack.
* With exploration enabled, Der Ring free for all fell from 53
  openings to three, 22 captures to two and 306 deaths to 45. One
  army could assemble a column. Its supported attack failed. Roman VI
  with exploration and a passive home remained quiet. These seed 1234
  checks use 100k and an internal restore at 50k.

## Planning cost

The observer measures CPU time for the scheduled decisions. Runs shared
the X270 with other workloads. The 300k games include the first 100k.
Do not add those durations to the short games.

| Sample | Calls before → after | Attack CPU seconds | Mean µs | Peak ms | Construction CPU seconds |
|---|---:|---:|---:|---:|---:|
| All 48 games | 177,427 → 180,000 | 5.74 → 15.75 | 32.3 → 87.5 | 38.10 → 19.13 | 63.43 → 57.65 |
| 15 hostile games, 100k | 124,927 → 127,500 | 5.41 → 15.12 | 43.3 → 118.6 | 38.10 → 19.13 | 34.82 → 33.07 |
| Four hostile games at 1234, 300k | 88,999 → 98,213 | 21.48 → 15.95 | 241.3 → 162.4 | 143.48 → 45.39 | 20.87 → 19.40 |
| All eight hostile games, 300k | 175,749 → 188,213 | 24.10 → 30.23 | 137.1 → 160.6 | 143.48 → 50.75 | 30.91 → 35.93 |

The higher short-run mean is a regression. The planner checks frontier
legality earlier, compares ranks and history for candidates that never
march, and has more posts to consider. For example, across the three
island starts it reviewed 4,792 shortfalls even though no attack left.
The observer also records these shortfalls. The individual contributions
were not timed separately. The longer baseline is sensitive to one
expensive team game. These are measurements of self-play on the
test runner, without a frame-rate or M016.9 performance claim.

## Controlled tests and continuation

The [offense tests](../src/logistics/campaign/army/offense/tests.rs)
exercise a failed all-source check with no withdrawals, a weak-rank
request, a shortage despite twenty stored generals, a mixed front
and a real follow-up into a fortress assault. The last case starts
with eight generals in the assault and allows the warehouses to send
replacements. The test restores at dispatch, reinforcement and capture
and checks a walking route to the new post, at least three occupants
and identical simulation state. The [strategy tests](../src/logistics/campaign/army/offense/sustain.rs)
cover incomplete history, trajectory, recapture, depleted replacements,
unproductive and duplicate waves and repeated loss of a captured post.
Existing tests exercise human rank choice, directed treaty release,
protected third parties, bombardment and the installed mission profiles.

The installed Der Ring loss fixture first recorded a field alarm at
34,969 and rival demolition losses at 44,905. The changed battle
no longer placed remains on the map by the loss tick. A gate with a
flag cannot receive them. The test now verifies the actual nested
loss ledger, resumes and continues 4,000 ticks. A separate copy of the
same loss places remains on a clear tile and publishes the change
to the other views, as the normal tick would. That copy exercises
the v10 and v9 combination inside the survey and Academy records.
The initial controlled copy omitted that synchronization and failed
checkpoint equality. Both comparisons now require exact equality.
No combat or decay rule changed.

For the live attack on (67,99) the 50k checkpoint falls between the
opening and support. I compared the uninterrupted and reloaded reports,
including ordered decisions, military, buildings and resource rows.
The comparison omits the three path cache counters and host timings.
A fresh process reproduced all 44 resumed seat-sample hashes. The
extended runs matched all 609 overlapping sample hashes per build
through 100k. Five M016.8a checkpoints loaded at 150k with all 17
seat hashes intact and then advanced for 5,000 ticks under the new
policy. The old and new policies can diverge after loading.

The separate `S2_FREE_TICKS=100000` Free Play test restored a shuffled
Der Ring setup from the installed map and matched the next 512 ticks.
The later campaign and exploration controls used their own 50k
restore. All 33 quiet short games matched the baseline. For the one
new non-defeated stall in the hostile short sample (Der Ring teams
8675309 seat three), all six remaining buildings had lost access to
a depot. M016.8a's one such stall was in a different game (Der Ring
free for all 1234 seat three).

## Build and verification

I used Linux x86_64, Rust 1.100.1, the installed German data and the
release library test runner. The short and extended rank traces match
the uninstrumented M016.8a endpoint checksums. The last change after
building the measured candidate only synchronizes the controlled
remains fixture in a test. It does not enter the tournament.

| Local executable | SHA-256 |
|---|---|
| M016.8a tournament | `367d35b22453625ef623ba754b9bc5e0c954fbdc8f5241dad992a09e16e9ac1d` |
| M016.8b tournament | `c9b8817425bf89729c1a28d50ea996b1d1eb9c2ecb5e01f8018c9297e87142d6` |
| Final installation suite | `2349344919e2a4cc3db5971eaea869a22bb2e2685fed6e366d297a3819ceddc9` |
| Native release | `9329b5780e9dd50f4be18aa694e0801b9dd94e850ebf49684807d7905e73d1f6` |

* `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` passed.
* `cargo test --locked --no-fail-fast` passed 586 tests with 215 ignored.
* `cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture`
  passed 801 tests (706 library, 58 binary, 31 installation, five
  migration, one routing). This used German Gold, TimGM6mb and the
  private expedition, seafaring, Guardhouse, occupation and input
  fixtures. Tests with unavailable optional inputs can return early.
  All 375 installation files and ten private fixtures retained their
  original SHA-256 digests.
* `cargo build --release --locked` and the release `baseline` and
  `routing` examples ran successfully. The clock workload measured
  11.17 ns median per step over 101 batches. The grid exercised
  2,304 flags and 4,464 roads. Neither is an AI speed test.
* `target/release/coloniae --inspect 33 38` identified MISS200.WLD
  and the starting tile. I ran the [native smoke procedure](TESTING.md#native-smoke-test)
  on an isolated Xvfb display with disposable state, German Gold,
  sound off and a 640 × 480 window. Dismissed the diary, toggled
  construction sites, paused, saved in slot one, loaded paused at
  the same tick (26) and exited normally.

The [six separate historical failures](M016_8A_VERIFICATION.md#separate-historical-failures)
still reproduce on the original and revised runners with the defeat,
stranded, service, water and siege fixtures. Both gave the same six
failures and two passes, with identical failing assertions and observed
values. These fixtures were tested separately from the German
installation suite. No historical expected value was changed.

The results cover specific self-play scenarios. There was no DOSBox
comparison, human campaign playthrough or victory-rate test against
an older AI. Neither a supported win nor a lost war proves the marginal
effect of a reinforcement wave. The new priorities do not solve every
shortage of food, coal, gold, helper access or training capacity.
Catapult planning (M016.8c), shipping and integration (M016.9) remain
deferred.

## Reproduction and measurement definitions

Run the [tournament](TESTING.md#ai-and-campaigns) on `99c47bf` and
the review tree, using a distinct output directory for each stage.
I split the 16 cases into two disjoint batches and merged the tables
with one header per file. Running the default list in one process
produces the same cases. No benchmark setting is part of ordinary play.

```bash
export S2_DATA="$HOME/Games/siedler2" S2_AI_INTERVAL=5000
runs=$(mktemp -d)
# Set stage=base or stage=revised in the corresponding checkout.
runner=(cargo test --release --locked --lib ai_tournament -- --ignored --nocapture)
S2_AI_DIR="$runs/$stage" S2_AI_TICKS=100000 S2_AI_SEEDS=1234,42,8675309 "${runner[@]}"
export S2_AI_SEEDS=1234
S2_AI_DIR="$runs/$stage-long" S2_AI_CASES=islands,duel,ffa,teams,roman4 \
  S2_AI_CHECKPOINT=150000 S2_AI_TICKS=300000 "${runner[@]}"
S2_AI_DIR="$runs/$stage-extra" S2_AI_CASES=duel,islands S2_AI_SEEDS=42,8675309 \
  S2_AI_CHECKPOINT=150000 S2_AI_TICKS=300000 "${runner[@]}"
S2_AI_DIR="$runs/$stage-developed" S2_AI_CASES=roman6,roman9,roman10 \
  S2_AI_SETTLE_HOME=1 S2_AI_CHECKPOINT=50000 S2_AI_TICKS=100000 "${runner[@]}"
S2_AI_DIR="$runs/$stage-fog" S2_AI_CASES=ffa,roman6 S2_AI_EXPLORE=1 \
  S2_AI_CHECKPOINT=50000 S2_AI_TICKS=100000 "${runner[@]}"
S2_AI_DIR="$runs/$stage-live" S2_AI_CASES=ffa S2_AI_CHECKPOINT=50000 \
  S2_AI_TICKS=100000 "${runner[@]}"
S2_AI_DIR="$runs/$stage-resumed" S2_AI_CASES=ffa S2_AI_RESUME="$runs/$stage-live" \
  S2_AI_TICKS=100000 "${runner[@]}"
# After both stages, run from the review tree.
python3 -B tools/ai_sustain.py 100000 "$runs/base" "$runs/revised" >"$runs/matched.csv"
python3 -B tools/ai_sustain.py 300000 "$runs/base-long" "$runs/revised-long" >"$runs/long.csv"
python3 -B tools/ai_sustain.py 300000 "$runs/base-extra" "$runs/revised-extra" >"$runs/extra.csv"
```

[The comparison tool](../tools/ai_sustain.py) outputs one pair of
rows per initial seat. The published file combines matched, long and
extra rows with the same column names, leaving later strength samples
empty for 100k rows. First attack and first general are blank when the
event never occurred. The original build has no readiness events.

* An attack is an opening. A group sent to a live column adds to the
  soldier count and the wave count. A win is the eventual result at
  the target, including an HQ destruction. A supported victory does
  not establish that the wave arrived before capture or caused it.
* A repeat is a subsequent failure by the same seat at the same
  coordinate without an intervening capture by that seat. Retention
  counts the most recent capture at each position still held at the
  horizon, excluding subsequent takeovers and removals. `linked`
  excludes held posts with an open walking cut. `repaired` counts
  closed initial cuts from the capture tick, `repaired_3600` counts
  those closed within 3,600 ticks and `repair_ticks` sums completed
  initial repair times. Land is
  controlled map area, including peaceful expansion. Casualties per
  capture use both armies' deaths and post captures, excluding HQs
  from the denominator. Offensive losses are also reported separately.
* Readiness and shortage count target reviews before chance and path
  searches. The ordinary headcount allowance meets the tactical minimum.
  Only `ready_column` also has enough eligible generals at the selected
  posts. Multiple targets can qualify in one review. This is potential
  readiness. Sea, road, range, authority or movement constraints can
  still prevent effective action.
* The original tournament did not emit individual offensive deaths.
  For the optional baseline rank split, replay the combat cases with
  a test-only trace in a disposable copy of `99c47bf`. At
  `Campaign::finish_loss` in `army/combat.rs`, emit
  `fall TICK ATTACKER DEFENDER X Y ATTACKER RANK` on stderr using
  the battle and home tick. Collect the runner's stderr and stdout
  together as `prior.log` beside its `prior/` CSV directory. Use
  `--baseline-trace "$runs/prior.log"` with the comparison tool.
  It verifies the traced final checksums against the uninstrumented
  baseline. The additional defender trace used for the seven-order
  investigation has the loser in the penultimate field. Ranks are
  zero-based. Unmeasured fields stay blank. The general balance
  includes all departures from the census, including noncombat loss.
  `academy_generals` counts passes advancing an officer to general.
* Strength snapshots use the tournament census at fixed ticks. Only the
  comparison graph enters the strategy. Same-tick access cuts and
  removals are indicators of disruption. A long quiet period is 4,800
  ticks without production, a new donkey or finished construction.
  CPU is the tournament observer's measured
  decision time, including diagnostic work. Timings vary with load.
  Neither elapsed time nor observer state enters a decision.
