# M016.8d · Counter-Siege Warfare & Territorial Consolidation

31 December 2026 · Competitive Free Play. Baseline `b1860d3` has the
simulation of `516c5b0`. The [M016.8c comparison](M016_8C_COMPARISON.csv)
and [M016.8b review](M016_8B_REVIEW.md) remain historical evidence.
All seat numbers start at zero. Times are 8 Hz simulation ticks.

**Outcome.** The final planner took and held more ground over
[300k](#results-at-300k), with more attacks, more connected conquests
and fewer losses to stones. The [100k comparison](#results-at-100k)
went the other way on attacks, captures and retention. General losses,
disconnected settlements and repeat offensives remain concerns. The
[51 histories](M016_8D_LOSSES.csv) and [matched seat results](M016_8D_COMPARISON.csv)
give individual cases behind these totals.

## Investigation before changing behavior

I compared the archived tournament results with the published baseline.
The runner's SHA-256 was
`191e9fdc6fa8468cbc56e9853bf6596b22a5850aba876746cad4280229f71cb8`.
All fields of the 137 M016.8c seat rows, including timings, matched
the original CSVs. The [Gold handlers](ARCHAEOLOGY.md#m0168d--capturing-the-land-beneath-a-catapult)
and the native border pass make capturing a supporting garrison a
possible way to remove a catapult. An attack cannot select the weapon
itself. There is no order to recall a dispatched column. The
[secondary siege comparison](RTTR_COMPARISON.md#m015--secondary-siege-references)
and [attack comparison](RTTR_COMPARISON.md#m0168a--first-conventional-attack)
document the visibility and survival rules that differ from Gold.
The policy uses the existing native movement, sight and delivery systems.

### Why the exposure penalty had limited effect

The eight competitive extensions used open maps. Exploration was off
for everyone. Physical gun locations and construction stages were
therefore visible. The commander still lacked enemy staffing, ammunition,
production switches, planned investments and the outcome of random shots.
A ready column passes the general, strategy and frontier checks before
chance and routing. Each alternative still needs a route and competes
for some of the same generals.

| Former owner's coverage at opening | Captured | Bombarded | Median to loss | Another ready target | Reconnected | Opened again before loss | Further local capture |
|---|---:|---:|---:|---:|---:|---:|---:|
| Completed | 33 | 21 | 879 | 8 | 15 | 4 | 2 |
| Foundation only | 9 | 5 | 4,960 | 4 | 2 | 2 | 1 |
| Neither | 113 | 25 | 20,125 | 17 | 15 | 23 | 16 |
| Total | 155 | 51 | 8,624 | 29 | 32 | 29 | 19 |

Columns after bombarded describe the losses only. Sixteen lasted at most
3,600 ticks. All 51 lethal stones came from the former owner. A further
local capture means another post taken from that owner within 18 steps
while the occupation lasted. Same-side openings anywhere measure
initiative separately. A short occupation leaves fewer opportunities.

The old 80/40 penalty can only change a choice. Thirteen completed-gun
losses had no competing ready column at dispatch. Of the eight with a
choice, just two had an alternative outside its own defender's coverage.
At 24 of the 25 unexposed losses there was still no emplacement or
foundation at capture. In one the enemy ordered a site during the march.
Defensive investment after a breach explains a different group of
losses from immediate fire. Raising a general penalty cannot anticipate
future construction.

### Der Ring teams 1234

The 23 conquests yielded ten holds. One changed hands and twelve were
destroyed. A single gun's radius is a poor proxy for the cost of the
operation.

* At 84,441 seat one sent six generals at (67,99). The capture at 88,357
  removed (70,103). Five attackers had died, with 15 defender losses
  attributed to that fight. A new foundation at (56,101) at 96,483,
  ready at 100,077, undid (55,96), (67,99) and (50,98). The gun in
  sight at the first dispatch had already been neutralized.
* Taking (32,59) from zero at 121,397 cut 34 buildings off from storage
  and removed four. The occupation lasted just 589 ticks. The cuts
  measure immediate damage and can be repaired. This was a plausible
  sacrifice even though the garrison could not be supplied.
* At 177,801, while seat one's generals held (75,47), three columns
  passed the draw. Against (63,44), (65,35) and (74,34) they had three,
  two and three eligible generals, respectively. Their scores after
  the same 80-point penalty were 168, 268 and 262. The commander chose
  (65,35). The fortress at (74,34) had the strongest nearby claim on
  (71,37), which survived and destroyed (75,47), (65,35) and (63,44)
  after already killing the garrisons at (72,48) and (68,42).
  This is a ranking deficiency. Route success and survival cannot be
  inferred from an unused candidate.
* (63,44) regained a connection in 11 ticks but lasted 268. The first
  two successful removals of guns on this map were both followed by
  replacement fire. At (48,26) the capture removed (46,24) and the
  replacement at (50,20) later destroyed it and (53,13).

### Vier Inseln 8675309

Only three of thirteen captures fell to stones. Two more changed
hands. Of eight retained, just three ended connected. All three doomed
openings faced the same gun at (106,113), ordered at 101,762 and ready
at 106,509. None had another ready target in its dispatch review.
The first two, (115,113) and (102,101), came from different attackers.
They regained roads in 177 and 40 ticks, reached three occupants and
lost all three generals apiece. They lasted 722 and 546 ticks.
At 231,561 seat one could dispatch four generals to (113,110) but
had only two of the three needed against (119,146). The new occupation
also burned, 1,330 ticks after capture. None of the three seizures
immediately removed an enemy building or cut one off from a depot.
A road alone cannot save an unsupported front under sustained fire.

### Why Vier Inseln 42 stopped

Seat one opened the last assault at 171,561. The last stone was
committed at 188,349 and ended (132,68) at 188,418. Over the remaining
111,582 ticks the four sides logged 832, 369, 121 and 40 headcount-
eligible but general-short reviews, respectively. No ready column
remained. Seat one had two of four required generals against (107,121)
on 87 reviews. It had one of two against (127,79) on 83. Its remaining
199 reviews were short by at least three. These are repeated reviews of
six positions. Generals already guarding other posts cannot simply
join a column. Of 29 generals alive across the map at 300k, 28
belonged to one. The installed profile for its leader starts at 75%
sortie share. Rank, range, the ordinary share, the home guard and
tactical requirements are separate constraints.

At (107,121), the first attack predated construction at (110,113).
Seat one took it at 121,696 and lost it at 148,866. At 160,281 three
generals went back against a rebuilt post under the completed gun.
They took it at 161,072, restored the road at 161,281 and lost the post
at 162,882. Neither capture removed a building or severed an enemy
supply line. Both cost three generals to stones. The second seizure
gained 158 tiles on its tick and its destruction lost 152.

No surviving gun had a foreign completed post within twelve rings at
300k. Zero, two and three each had two emplacements. One lost its
only gun at 151,938 and finished with two stored stones. No seat had
a free soldier or stored sword. One had seven vacancies and no active
mine. Zero mined 119 gold and made six coins, finishing with 107 gold
and no coal in storage. Two and three mined no gold. All four still
made meals between 250k and 300k. Continued civilian production
coexisted with a military stalemate.

### Accounting for each loss

The [51 individual histories](M016_8D_LOSSES.csv) join the actual
launcher and landing at a 69-tick offset. All 889 launches had unique
shooter, landing tile and impact tick combinations. The instrumented replay
agreed on all 1,586 competitive seat checksums from zero through 300k,
including a native restore at 150k. No gameplay change preceded it.
At dispatch 21 of the **eventual lethal guns** had been ordered,
including 17 completed. One more was ordered during the march and
29 after capture. Three conquests actually removed a gun before a
different one killed them.

The 51 openings and their waves sent 176 generals. Fifteen fell on
the attack. There were 196 winning exchanges against defenders.
Of 126 soldiers killed by stones at these occupations, 108 were
generals. Only seven occupations had spare soldiers in storage at
capture. Twenty-six had a spare in a reachable depot at some point.
Thirteen of the 16 rapid losses were connected at destruction.
For occupations exposed to a completed gun at dispatch the median
time to the first siege casualty was 322 ticks. The garrison review can
request replacements, but they must physically get there.

The capture ticks gained 4,771 tiles for the attackers. The destruction
ticks lost 3,767. These whole-seat changes do not establish a
permanent gain of 1,004 tiles. Intervening construction,
other captures and concurrent shifts can change the marginal area.
A gain can deny productive ground even after the post burns.

**Reading the loss ledger.** Coordinates use x/y. `coverage` gives
side@gun followed by 1 for completed or 0 for site. `exposure` is the
former owner's observed 80/40/0 penalty, checked against actual orders,
completions and removals. `alternatives` lists ready targets and
general counts before chance. `ranked` gives the other candidates
after chance with pennants, force and exposure. Force precedes path
search. Sent includes waves. The gun columns describe the lethal
emplacement from order through stone receipts up to loss, its first
shot anywhere, all starts aimed here during occupation, and the lethal
start. Hits are kill ticks. `neutralized` names a gun removed from the
former owner on the capture tick. Immediate enemy cuts and removals
are measured on that same tick. `first_link` is the first restored
walking connection. `initial` and `peak` are inside counts. Peak
commitment includes travelers and defenders away. Spare is free depot
stock at capture and local spare is peak stock in the post's walking
component. Neither guarantees a departure. The next opening may be
after loss. Blank event fields mean no observation through 300k.

**How to interpret the judgments.** The last two columns give one
primary interpretation per occupation. There are 19 plausible sacrifices
for disruption, exchanges or durable occupation, 13 cases of effective
counterplay, ten costly attacks without a demonstrated remedy, eight
opportunities to change target order and one costly repeat. These are
review judgments. The raw measures allow other interpretations.
`levers` lists ready alternatives and follow-on targets after sight of
the lethal site whose territorial radius reached it. An asterisk marks
a strictly stronger positive claim there than the other observed
completed posts and headquarters, using direct hex distance. The proxy
includes completed posts that might still await staffing. Sixteen
occupations had at least one such alternative in reach and eight had
a starred option. Some shared the very same decision. They are
potentially preventable losses, subject to chance, path, the time
needed to win and the actual contested spread. The eight cases overlap and none guarantees a save.

## Competitive Free Play planner

The 80/40 exposure weights remain unchanged. The new decisions use
current observations and each seat's last eight offensives.
Only competitive Free Play gets the new policy. The installed scenarios
still supply the same profiles, barriers, timing and treaties.

* For a gun or foundation in range, subtract its direct hex distance
  from the objective's control radius. Compare positive strength with
  every other visible origin of that defender. A tie favors the
  incumbent. A predicted removal earns twice the exposure weight,
  three times if the gun covers another live assault or a held conquest.
  A supporting but weaker claim earns half the weight only in the
  urgent case. Use the best opportunity and worst risk, without summing
  overlapping guns. This estimate cannot see into fog or resolve exact
  borders. Recompute it on each eligible review, including for a
  newly revealed foundation.
* Only a dominant army may start a second engagement. A dominant
  commander can also break the consolidation pause for an urgent
  predicted removal. Existing supporting waves have their own rules.
  A one- or two-pennant target within the close threat band of a
  still-held gain against that owner earns 40 points during the existing
  3,600-tick consolidation window. No extra review, draw, path budget
  or new attack slot was added.
* When a previous gain is gone and the former opponent has a visible
  emplacement in range, raise the ordinary sortie setting one step
  for a due review, then restore it. This can open another front.
  Range, continental access, a third of each source garrison, ongoing
  defense, officer exclusion and the profile cap remain binding.
  Against an exposed post already taken and lost, with no likely gun
  removal and no reduction in pennants, require more generals than
  the previous dispatch. A change of coverage or a weaker gate
  can reopen the objective. This is withdrawal from a repeat attempt.
  The planner never abandons a staffed building by demolition.
* After normal road attempts fail, the first scheduled review within
  240 ticks of taking an exposed post can use the existing wider branch
  trial immediately. The ordinary periodic trial shares this slot.
  Carrier, helper and preflight checks still apply. The existing
  occupation system admits nearby attackers and requests physical
  reinforcements on the restored network. No new priority can create
  a soldier or make the trip instantaneous.

## Controlled replay of the Der Ring choice

I restored the M016.8c teams 1234 save at 150k, advanced the unchanged
planner to 177,800 and loaded that checkpoint into both builds. Both
started at CRC32 `dc3d761f`. This isolates the decision from earlier
divergences in the full games.

| Objective | M016.8c score / available | M016.8d score / available |
|---|---:|---:|
| (63,44) | 168 / 3 | 208 / 3 |
| (65,35) | 268 / 2 | 360 / 3 |
| (74,34) | 262 / 3 | 514 / 4 |

At 177,801 the new planner sent four generals to the fortress at
(74,34). Its capture at 178,528 removed (71,37). The gun still had
time to destroy (75,47) at 178,002. The attacker took (81,28) at
180,547 and (75,16) at 184,886, holding all three gains through
191k. The old planner lost (75,47) at 178,146 and both (65,35) and
(63,44) after taking them. It held (57,43). Changing the first order
changes subsequent combat and the RNG stream. This demonstrates
a feasible alternative and its cost in one position. It cannot
establish that every earlier garrison could have survived.

## Matched measurement

Use the [M016.8b commands](M016_8B_VERIFICATION.md#reproduction-and-measurement-definitions)
with the [M016.8c cases](M016_8C_VERIFICATION.md#verification-method)
and `S2_AI_LATENCY=1`. Measure 48 starts at 100k and nine extended
games from zero with a native checkpoint and restore at 150k. The
extensions include the first 100k. Keep the 33 short controls and
Roman IV 1234 in the [paired seat file](M016_8D_COMPARISON.csv).
Gameplay totals below cover 15 competitive games with 51 seats and
eight with 26 seats. CPU includes the controls.

For the retrospective replay use the original M016.8c planner with
only the test observer additions from `evaluation.rs`,
`evaluation/military.rs`, `army/combat.rs`, `army/impact.rs`,
`army/siege.rs` and the two `siege_trace()` blocks in `army/offense.rs`.
Set `S2_AI_SIEGE_TRACE=1` for the eight competitive extensions.
Leave it unset for timing. The observer records the launch origin and
landing, garrison changes, exchanges, candidates, requirements and
changes in area. The new observer state skips serialization. It is
absent from ordinary play. Use distinct private output directories.

```bash
python3 -B tools/ai_conquests.py "$runs/trace-long" "$runs/trace-extra" >histories.csv
python3 -B tools/ai_counter_siege.py 100000 "$runs/c" "$runs/d" >short.csv
python3 -B tools/ai_counter_siege.py 300000 "$runs/c-long" "$runs/d-long" >long.csv
python3 -B tools/ai_counter_siege.py 300000 "$runs/c-extra" "$runs/d-extra" >extra.csv
{ cat short.csv; tail -n +2 long.csv; tail -n +2 extra.csv; } >comparison.csv
```

The [loss ledger](M016_8D_LOSSES.csv) adds review judgments to
`histories.csv`. The two Python tools use only offline observations.
The paired results reuse [the previous definitions](M016_8C_VERIFICATION.md#verification-method).
The observer matches the removal of each completed gun or site to a
capture from its owner on the same tick. The measure excludes road
cuts, production stops, HQ destruction and later removals. It can
include concurrent changes on that tick. A new opening at the same
coordinate by the same seat counts as retargeting. A repeated failure
requires another failure there without intervening success. The quiet
tail starts at the last opening or launch, whichever was later, or at
zero if neither occurred. The separate `quiet_ticks` field measures
economic inactivity. Held ages end at the cutoff and are censored.
Lost ages run to lethal impact. The columns list individual durations
in ticks, separated by spaces. Land delta uses the opening area for
that seat. Total land sums all seats, so transfers may cancel out.

## Results at 100k

| Competitive measure | M016.8c | M016.8d |
|---|---:|---:|
| Attacking seats / openings / waves / generals sent | 16 / 69 / 11 / 333 | 16 / 66 / 11 / 324 |
| Failed / repeat failures / retargeted / pending | 13 / 1 / 4 / 3 | 13 / 1 / 4 / 3 |
| Captures / held / linked / isolated | 52 / 45 / 30 / 15 | 49 / 39 / 29 / 10 |
| Repaired / within 3,600 | 38 / 36 | 37 / 35 |
| Recaptured / bombarded / within 3,600 of capture | 1 / 6 / 3 | 1 / 9 / 5 |
| Median lifetime to bombardment / median age held | 6,433 / 14,634 | 3,384 / 17,201 |
| Completed guns / sites removed by capture | 5 / 1 | 4 / 2 |
| Sites ordered / completed / guns standing | 37 / 28 / 21 | 36 / 27 / 21 |
| Ammunition received / shots / kills / posts destroyed | 624 / 560 / 364 / 29 | 659 / 590 / 383 / 32 |
| Deaths / attacking generals lost / generals alive | 1,229 / 127 / 355 | 1,239 / 125 / 346 |
| Recruits / newly trained generals / vacancies | 1,460 / 570 / 421 | 1,457 / 571 / 377 |
| Land / disconnected buildings / territorial posts | 122,892 / 61 / 1,020 | 122,522 / 30 / 1,013 |
| Meals / boards / deliveries / active mines | 11,477 / 29,356 / 174,780 / 119 | 11,507 / 29,570 / 175,522 / 120 |
| Stone produced / used / stored / shortage samples | 11,695 / 6,960 / 9,169 / 0 | 11,720 / 6,981 / 9,168 / 0 |
| HQs destroyed / defeated / surviving seats without output for 4,800 ticks | 1 / 0 / 1 | 1 / 0 / 1 |

**Early regression.** Four games changed. The 33 controls all agreed.
Five of the six missing holds had been isolated. All nine siege losses
were to the former owner and eight had a link at destruction.
Der Ring teams 1234 had three fewer holds. Teams 42 had one fewer.
There, seat three regrouped after losing (39,79), sent five generals
to (38,85) at 92,763 and gained one removal and one cut. The post
lasted 1,680 ticks. Seat one did not make its old capture of (55,96).
Alpine 8675309 added one capture and one loss to fire.

**Alpine 1234.** At 56,962 seat two changed its fourth objective from
(11,58) to (29,57). Taking (29,57) removed the site at (32,56) at
58,173. The old choice had removed eight buildings and cut 15 off
from storage, including the same site. The gun completed at 59,469
but scored no kills and fell to a later capture at 96,621.
The new choice removed three buildings and caused one cut. There
was no further eligible column through 100k. In the baseline, three
more openings between 95,362 and 99,962 yielded two captures and one
pending assault. This accounts for the entire net drop in short-game
openings. Taking a visible site first can miss an opportunity to
sever its supplies together with the rest of the district.

**Beyond the short cutoff.** Separate 150k continuations with the
incoming planner and the original observer put the early losses in
context. On Alpine 1234 the incoming scores for (11,58), (19,48)
and (29,57) were 432, 410 and 448. Seat two returned to (11,58)
at 103,962. Both builds reached eight captures in eight openings by
150k. The incoming game had 71 deaths against 61, but 44 surviving
generals against 29 and 766 meals against 663. Teams 42 reached
three captures in both runs, in seven openings against eight.
(38,85) was the only ranked target on that new attempt. Changing
weights again on the strength of the early cutoff would obscure both
the cost of delay and the later recovery.

## Review and revision

The first full comparison over the eight competitive extensions
produced 211 openings, 181 captures, 131 holds, 116 links and 41
bombardment losses. It also exposed seven repeat failures, up from
zero. Der Ring free for all 1234 accounted for all seven. Its 60
openings included 13 failures. This was excessive even with 35
holds and an actual elimination.

I reloaded this game at 150k with the event trace. From 249,081 to
274,271 seat one lost 11 generals against five defending soldiers at
(67,99) without taking it. The first column sent three against three
pennants. Each of the next four sent two against one pennant. The
visible gate looked weak and the public balance and promotion tests
can authorize another attack even if the previous force was wiped
out. This was an ordinary garrison attack with **zero** visible
artillery penalty. Increasing that penalty could not fix the problem.

The reviewed policy requires at least one more general than the last
commitment if the last two attempts against the same owner at the
same post both lost every attacker, both traded unfavorably and
the gate has at least as many pennants as on the last attempt.
A weaker gate, a favorable exchange or a win breaks the condition.
The existing bounded memory can also expire the history. This
additional check runs before routing and the chance draw and applies
only to new Free Play garrison attacks. Headquarters, support waves,
campaigns and human orders keep their existing tests.

### Isolating the higher sortie setting

In a diagnostic build of the incoming policy I disabled just the
one-step adjustment to the sortie share. Der Ring teams 42 and
1234 once again matched M016.8c exactly at 100k. Over 300k on
teams 1234 the ordinary share gave 38 attacks, 27 captures, 14 holds,
13 linked, 12 losses to stones, 372 deaths and 98 surviving generals.
The higher share gave 28 attacks, 24 captures, 17 holds, the same
13 linked, seven losses to stones, 338 deaths and 75 surviving
generals. It led to a much poorer civilian result. The ordinary
share left nine open cuts and produced 2,484 meals.

I also ran Vier Inseln 8675309 from the common 150k state without
the adjustment. It returned to the original endpoint `f91befff`,
including only three linked holds. Concentration was material to
the additional openings and seven extra linked holds there. I kept
the adjustment for the reviewed tournament and checked its costs
separately. These different outcomes argue against treating either
sortie share as universally superior.

### What the retry change did and did not fix

I saved at the second late repulse, tick 254,530. The new process
loaded CRC32 `0bfc9193` and reproduced all 40 later seat checksums in
the reviewed tournament. At 257,481 only two of the required three
generals were available. The next three went at 258,441 and lost.
The commander turned to (62,106), destroyed the HQ at (32,67) and
took (43,59) and (40,63) before trying (67,99) again with four.
Another attempt after a visible reduction in pennants was in flight
at 300k. I extended both policies and a third diagnostic variant
from the same checkpoint to 310k to resolve it.

| Der Ring free for all 1234 | Openings | Failures / repeat | Captures | Held / linked | Dead | Surviving generals |
|---|---:|---:|---:|---:|---:|---:|
| Incoming 300k | 60 | 13 / 7 | 45 | 35 / 35 | 430 | 84 |
| Reviewed 300k | 61 | 12 / 6 | 46 | 35 / 35 | 442 | 81 |
| Combined force trial 300k | 59 | 9 / 4 | 48 | 36 / 35 | 444 | 82 |
| Incoming 310k | 61 | 13 / 7 | 45 | 35 / 35 | 431 | 85 |
| Reviewed 310k | 61 | 13 / 7 | 46 | 35 / 35 | 445 | 79 |
| Combined force trial 310k | 61 | 11 / 4 | 48 | 36 / 35 | 449 | 80 |

The pending column failed at 301,588. The reviewed planner committed
ten additional generals at (67,99) after the checkpoint, against six
in the incoming version. It stopped repeating two-person columns and
recovered elsewhere, but did **not** solve attrition. There was still
one pending attack in the incoming game at 310k.

The diagnostic trial required the combined size of both lost columns
at an unchanged gate. Five generals failed, then four attacked one
visible pennant and took (67,99) at 298,013. This was the best outcome
for that target. The map still had 35 linked holds and the highest
death toll. Adding two previous commitments can exceed the leader's
entire column limit even after two moderate losses. One engagement
without a gun is weak evidence for such a broad restriction. The
reviewed one-general increase preserves more scope to act, with a
known remaining weakness against repeated replenishment. The
310k checks and the combined force trial are outside the matched set.

## Results at 300k

The reviewed release runner replayed all 48 starts and all nine
extensions from zero. The retry change first altered a sampled state
at 260k in Der Ring free for all 1234. Every other game agreed with
the incoming planner. The comparison below is against M016.8c.

| Competitive measure | M016.8c | M016.8d |
|---|---:|---:|
| Attacking seats / openings / waves / generals sent | 16 / 172 / 8 / 602 | 16 / 212 / 6 / 771 |
| Failed / repeat failures / retargeted / pending | 16 / 0 / 8 / 0 | 24 / 6 / 19 / 1 |
| Captures / held / linked / isolated | 155 / 97 / 85 / 12 | 182 / 131 / 116 / 15 |
| Repaired / within 3,600 | 119 / 99 | 143 / 119 |
| Recaptured / bombarded / within 3,600 of capture | 7 / 51 / 16 | 9 / 42 / 12 |
| Linked at destruction / destroyed by former owner | 32 / 51 | 20 / 40 |
| Median lifetime to bombardment / median age held | 8,624 / 132,410 | 9,255.5 / 126,653 |
| Completed guns / sites removed by capture | 13 / 3 | 20 / 8 |
| Sites ordered / completed / guns standing | 67 / 64 / 43 | 72 / 63 / 39 |
| Firing seats / ammunition received / shots / without drift | 25 / 1,108 / 889 / 610 | 26 / 990 / 776 / 535 |
| Siege kills / posts destroyed / captures on hold | 610 / 108 / 4 | 534 / 97 / 7 |
| Deaths / attacking generals lost / generals alive | 1,478 / 118 / 434 | 1,555 / 155 / 391 |
| Recruits / newly trained generals / vacancies | 1,401 / 747 / 522 | 1,460 / 738 / 539 |
| Land / disconnected buildings / territorial posts | 82,367 / 143 / 664 | 83,092 / 212 / 667 |
| Meals / boards / deliveries / active mines | 17,971 / 42,379 / 237,561 / 22 | 17,676 / 40,238 / 230,792 / 20 |
| Stone produced / used / stored / shortage samples | 8,364 / 5,527 / 4,470 / 0 | 8,178 / 5,366 / 3,582 / 5 |
| HQs destroyed / defeated / surviving seats without output for 4,800 ticks | 1 / 0 / 1 | 5 / 2 / 3 |

**Where the gains came from.** There were 27 more captures and nine
fewer bombardment losses, offset by two additional recaptures.
Retention rose from 62.6% to 72.0%. The number of isolated occupations
rose by three. More than half the additional linked holds came from
Der Ring free for all and duel 8675309. The 725 extra claimed tiles
are the net map-wide difference. The 26 individual land changes are
often much larger. These are matched case studies with a shared RNG
stream within each game. They cannot establish an expected win rate.

The pairs below give M016.8c followed by M016.8d. The last column
measures uninterrupted inactivity across the whole map at the end.
The clock starts at launch even if the last stone lands later.

| Game | Openings | Taken | Held | Linked | Bombarded | Guns removed | Quiet tail |
|---|---:|---:|---:|---:|---:|---:|---:|
| Der Ring teams 1234 | 30 → 28 | 23 → 24 | 10 → 17 | 9 → 13 | 12 → 7 | 2 → 3 | 42,519 → 759 |
| Vier Inseln 8675309 | 16 → 20 | 13 → 16 | 8 → 11 | 3 → 10 | 3 → 3 | 0 → 0 | 55,719 → 19,960 |
| Vier Inseln 42 | 8 → 16 | 8 → 16 | 5 → 10 | 4 → 8 | 3 → 6 | 1 → 2 | 111,651 → 59,571 |
| Vier Inseln 1234 | 40 → 35 | 38 → 31 | 24 → 24 | 23 → 24 | 11 → 4 | 4 → 3 | 6,838 → 5,638 |
| Der Ring free for all 1234 | 36 → 61 | 32 → 46 | 25 → 35 | 25 → 35 | 7 → 8 | 2 → 5 | 96,675 → 519 |
| Duel 1234 | 13 → 11 | 13 → 11 | 12 → 8 | 11 → 1 | 1 → 3 | 2 → 2 | 46,600 → 118,600 |
| Duel 42 | 17 → 20 | 17 → 20 | 9 → 14 | 9 → 14 | 8 → 6 | 1 → 4 | 11,955 → 44,200 |
| Duel 8675309 | 12 → 21 | 11 → 18 | 4 → 12 | 1 → 11 | 6 → 5 | 1 → 1 | 84,771 → 71,559 |

**Gun coverage after review.** Of 42 losses, 17 opened under a
completed gun belonging to the former owner, two under sites alone
and 23 under neither. Median lifetimes were 911, 6,186 and 23,887
ticks respectively. Eleven of twelve rapid losses were exposed to a
completed emplacement. Seat zero destroyed gains taken from third
parties at (48,26) in Der Ring free for all and (119,94) on Vier
Inseln 8675309. The live risk estimate covers the defender's guns.
A third party's gun or its future investment can defeat the plan.

**Costs.** The extra deaths in Der Ring free for all alone were 78,
one more than the net increase. The reviewed planner eliminated
seats two and zero there, first seen defeated at 140k and 290k.
Zero survived in the incoming version. The 35 open cuts at the old
endpoint fell to zero in part because settlements disappeared.
All five sampled stone shortages were in the economy of seat two
on this map. Five competitive seats ended with no stored stone,
up from one. The additional recruitment did not replace the losses
of trained generals. More connected occupations coexisted with
fewer deliveries across the whole economy.
### Der Ring teams 1234

The full match diverged long before the controlled replay. Seat three
lost (36,72) at 88,098. It sent two generals at 91,803 to (32,59),
took it at 92,658 and lost it 384 ticks later. Its old objective
(29,79) fell to fire at 96,594. In M016.8c an army occupied it.
At 99,161 seat one opened against the HQ at (50,103), destroying it
at 100,275. These timing differences matter at the 100k boundary.

By 300k the sides made two fewer openings but four fewer failed.
They made one more capture and kept seven more. Three completed guns
and one foundation disappeared on capture ticks, up from two guns.
The seven occupations lost to stones had a median lifetime of 3,384
ticks, down from 3,781. Deaths fell from 357 to 338 but the map
ended with 75 generals, down from 105. Seat one gained 341 tiles
relative to the old run. Its ally zero lost 553 and had no general
left. Combined meals fell from 2,467 to 1,946 and open cuts increased
from four to 69. Of those cuts, 44 belonged to the HQ victim and
22 to zero. Seat three had no output in the last 157,465 ticks and still
counted as alive.

### Vier Inseln 8675309

The first two siege losses persisted. At 177,081 seat one committed
five generals instead of four to (116,135). Both versions took it at
178,720. The old third casualty at (113,110) never happened in the
new run. Seat zero lost an assault against (127,71) and took (117,88),
(127,79) and (122,81). A new gun at (124,76), ready at 247,821,
destroyed three posts held by seat three between 249,858 and 254,418.
Seat zero's later gun at (116,90) destroyed seat one's conquest at (119,94)
at 278,658. Seat three had originally held that post. A third party can exploit
a changed frontier.

No gun was removed by conquest in either run. The gains were four
additional openings, three more captures and three more holds. The
number linked rose from three to ten. The bombardment count remained
three. Seat three accounted for 29 of 38 additional deaths. Seat zero
scored 12 additional siege kills against three and two against one.
Seat zero's attacking losses rose from four to eight after the initial
divergence and seat one lost four on attack. These are costs of
more active combat, including effective enemy fire. The map finished
with 11 fewer generals and 429 fewer claimed tiles. Open cuts fell
from 17 to three.

### Vier Inseln 42

At 120,921 the old ranking favored (107,121) over (140,87) by
232 to 229. The new planner chose (140,87) with four generals.
The capture at 121,568 removed (137,89). A new gun ordered at
(134,85) at 129,843 was complete by 134,685. It ended the occupation
at 136,482. The capture of (134,81) at 171,856 in turn removed
(134,85). The original objective (107,121) fell at 157,200 and survived.
Seat one launched all 16 attacks, doubled its holds from five to ten
and ended with 738 additional tiles. Occupations lost to stones
doubled too, from three to six. None of the six fell in the first
3,600 ticks. Across the map deaths rose from 117 to 147. Seat three
produced 436 meals, down from 853.

The last opening moved to 203,001 and the last launch to 240,429.
That leaves 59,571 quiet ticks, down from 111,651. The further trace
found 112, 293, 59 and 17 general-short reviews in that tail. At
287,961 and 297,561 seat one had the required four generals at
(139,71) before routing. Both passed chance. Neither assembled a
force with valid paths. Seat one finished with 39 generals, six stones in depot
stock, no free soldiers, no stored sword, coin or gold and 37
vacancies. Concentrating an army helped exploit the earlier breach.
It did not resolve late shortages or inaccessible targets.

### Other adverse outcomes

* On Vier Inseln 1234 seven fewer captures still produced the same
  24 holds. All 24 had links. Seat three destroyed seat one's HQ at
  212,101. That victim still held 2,303 tiles, had 35 open cuts
  and ended with 77,486 ticks without output.
* The largest decline in connected occupations was duel 1234.
  At 124,760 the new attack went to (100,64) first. It removed
  (102,64) at 125,536. In the baseline the force first took
  (83,75), then (100,64) and (106,78). This sequence removed
  (104,73) while it was a foundation. In the reviewed run that
  replacement completed at 132,765 and the occupation at (100,64)
  fell at 136,242. (77,73) and (79,83) fell later. The capture of
  (102,69) removed (104,73) at 150,407, too late to avert the
  earlier losses. Seven of the eight surviving occupations had
  remained cut since capture. The old run linked eleven of twelve.
  The new attacker held 825 more tiles but only 16 generals against
  34. Neither new openings nor launches followed tick 181,400.
  Direct influence at a gun is a particularly weak guide to
  establishing a continuous supply corridor.
* On duel 8675309 the winner of the territorial exchanges gained
  1,021 tiles relative to the old run. The opponent lost 967, had
  23 open cuts and produced nothing for its last 78,571 ticks.
  After losing headquarters any surviving store or completed building
  can keep the settlement in play. A disabled opponent need not count
  as defeated.

### Supply and garrison recovery

The median time to the first successful repair fell from 203 to
181 ticks in the extensions. Of those repairs 82 and 95 respectively
took less than 240 ticks. Mean time stayed high at 3,212 and 3,188.
These durations exclude gains never linked. The wider repair search
succeeded 15 and 14 times across the two extended sets and once in
each short set. Every successful branch was on an ordinary eighth
review. There is no demonstrated incremental success from the new
early branch attempt outside that slot. The additional connections
also depend on which posts were taken and what roads survived.

For a separate reinforcement check I traced teams 1234 and all
three Vier Inseln games from their 150k checkpoints. These histories
matched all 496 resumed seat samples. All 59 new occupations started
with one occupant and 58 later had more. Of 48 that reconnected,
39 first grew before the link, two on the same tick and seven
afterward. In 24 the number inside later exceeded its pre-link
peak. Nearby attackers can join before a road exists. These changes
in presence alone cannot distinguish every arrival from a depot
or the return of a defender.

## X270 planning CPU

Linux thread CPU on the ThinkPad X270, i5-6300U. Each row uses
nearest ranks of the logged nanosecond samples. Operation and site ranking run inside build time.
Observation precedes it.

| Set / stage / review | Calls | Total s | Mean µs | p95 µs | p99 µs | p99.9 µs | Max ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| 48 · 8c attack | 180,000 | 2.862 | 15.90 | 50 | 146 | 406 | 42.77 |
| 48 · 8d attack | 180,000 | 3.360 | 18.67 | 61 | 179 | 488 | 48.02 |
| 48 · 8c build | 38,653 | 65.507 | 1,695 | 5,270 | 8,681 | 18,758 | 35.99 |
| 48 · 8d build | 38,653 | 71.573 | 1,852 | 5,714 | 9,553 | 19,929 | 49.14 |
| 48 · 8c observe | 30,662 | 1.158 | 37.77 | 119 | 264 | 821 | 1.43 |
| 48 · 8d observe | 30,662 | 1.358 | 44.29 | 153 | 305 | 882 | 1.67 |
| Nine · 8c attack | 195,000 | 8.174 | 41.92 | 106 | 247 | 3,879 | 98.41 |
| Nine · 8d attack | 190,608 | 6.902 | 36.21 | 145 | 330 | 1,920 | 66.68 |
| Nine · 8c build | 34,440 | 62.264 | 1,808 | 5,392 | 9,574 | 26,567 | 58.99 |
| Nine · 8d build | 32,498 | 58.179 | 1,790 | 5,413 | 10,361 | 34,815 | 64.54 |
| Nine · 8c observe | 31,940 | 2.145 | 67.17 | 175 | 366 | 672 | 1.63 |
| Nine · 8d observe | 37,974 | 2.946 | 77.59 | 232 | 409 | 841 | 1.79 |

Combined cost rose from 69.53 to 76.29 seconds over the short games
and fell from 72.58 to 68.03 over the extensions. Attack p99 rose in
both sets. The largest reviewed short attack was Der Ring free for
all 42, the largest extended one Der Ring free for all 1234.
Both build peaks were on Vier Inseln, seeds 42 and 8675309 respectively.
Operation / siting used 0.136 / 0.039 seconds in the short set and
0.236 / 0.043 in the long set.

**Why observation calls rose.** A surviving rival without a depot can
remain due. The campaign invokes observation before lending the
network to its economy, then skips the construction review when no
depot is available. The next 40-tick opportunity can still be due.
The gap between observations and actual Free Play builds was 4,992
on teams 1234, 2,196 on Vier Inseln 1234 and 788 on Der Ring free
for all. This is avoidable work to investigate separately. Eliminated
seats also reduce the number of attack reviews. Timing includes
concurrent matches and compilation, with a different host load from
the archived runs. Neither the aggregate drop nor the lower maximum
establishes a faster algorithm or an 8 Hz worst-case bound.

## Verification and limits

* The four new siege checks cover re-evaluating a foundation and
  competing visible or hidden claims, an actual border removal with
  saves before and after conquest, urgent support and the road window,
  and regrouping with sight, diplomacy, home guards and restoration of
  the military setting. The fifth regression covers consecutive
  routs, a weaker gate, a favorable exchange, a different defender
  and campaign exclusion. The focused release run passed 25 tests
  with one installed case deferred to the full run.
* The conventional target and treaty checks covered all openings and
  waves. At 100k this meant 80 baseline and 77 reviewed orders. At
  300k the totals were 180 and 218. No lower-rank attacking death or competitive allied
  siege kill was recorded. There was no change to the M015 automatic
  targeting exceptions. The existing impact, diplomacy, budget and
  physical firing regressions passed.
* The 2,268 short seat samples included 609 that also appeared in the
  extensions. All overlaps matched. Four short games and the eight
  competitive extensions differed from M016.8c. Roman IV 1234 stayed
  at `41c45eb4` through 300k. All 189 developed Roman VI, IX and X
  and 147 exploration samples on Der Ring and Roman VI matched.
* In Der Ring free for all 1234 a 50k save and restore agreed with
  uninterrupted play on 26,918 decision rows, 2,604 resource rows,
  2,688 building rows, 84 military rows and 84 summaries excluding
  diagnostic path counters. A new process reproduced 44 resumed
  checksums. The shuffled 100k restore also passed. All nine M016.8c
  150k snapshots matched the 29 loading seat checksums and continued
  5,000 ticks. These checks do not promise unchanged strategic choices
  after upgrading. No new save field or version was introduced.
* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `cargo test --locked --no-fail-fast` passed. The default suite
  passed 598 tests with 215 ignored. With German Gold, TimGM6mb and
  [the same five optional saves](M016_8B_VERIFICATION.md#build-and-verification),
  `cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture`
  passed all 813. The [separate historical checks](M016_8A_VERIFICATION.md#separate-historical-failures)
  passed two of eight. The same six failures and assertion values as
  M016.8c remain in the HQ evacuation, siege, stranded coins, service,
  waterway and airborne redraw comparisons. No fixture was updated.
* `cargo build --release --locked` passed. With German Gold
  `target/release/coloniae --inspect 33 38` reported MISS200.WLD at
  (33,38). The [silent native smoke test](TESTING.md#native-smoke-test)
  ran under Xvfb with temporary XDG directories. Roman I saved at
  paused tick 25 with CRC32 `0f052d53`, loaded at paused tick 25 and
  exited normally. No player controls or art changed. There was no
  new DOSBox comparison or human Free Play playthrough.
* `cargo run --release --locked --example baseline` ran 1,163,520
  clock-only steps with a median batch mean of 15.89 ns per step.
  `cargo run --release --locked --example routing` ran grid-v1 seed
  6190878 on 2,304 flags and 4,464 roads. The 256 walking and 256
  ware queries averaged 59,115 and 174,973 ns respectively. These
  workloads are separate from the planner measurements.
* The archived and reviewed runners used Cargo release tests. The
  initial observer and intermediate trials used separate local Rust
  test builds. Their timings are excluded from the CPU comparison.
  Regenerating the three paired tables from the raw observers produced
  the published CSV byte for byte. All 375 installation files and ten
  private saves retained their original hashes. No maps, saves, assets,
  snapshots or raw traces are included.
* SHA-256 for the release executable was
  `1a2e98db28756fa61651a0c11e86bc32df3a24eeaf54561e012be71520dfc965`
  and for the reviewed tournament runner
  `4ecb4440ba66c5d33789a6c01587ead672e04f0228172324b6d1b4280cf31d3f`.
