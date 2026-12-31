# M016.8c · Coordinated siege warfare

31 December 2026 · Compared with [M016.8b](M016_8B_REVIEW.md), commit
`dcd752d`. The new policy is for competitive Free Play. Roman and World campaign
construction, profile pacing, CPU barriers, scripted sites and treaty
rules remain under scenario control. There is no new human control or
save version. M016.9 remains deferred.

## Investigation before changing behavior

**Verified original behavior.** I traced the [Gold investment and shot
handlers](ARCHAEOLOGY.md#m0168c--planning-a-catapult) and reviewed the
[M015 verification](M015_VERIFICATION.md). Protecting a valuable cluster
of buildings and deciding to release a stone are independent decisions.
A foreign military post can be targeted despite a treaty. The original
hit handler removes the weakest soldier inside, then checks whether the
post survives. Bombardment cannot authorize a conventional attack.

**Existing native behavior.** The M016.8b project queue never requested
a new catapult in the matched games. In Roman II a mission foundation
did finish on all three seeds. M015 already has a four-stone workplace,
physical input deliveries, an automatic draw over all eligible foreign
posts in the wrapped twelve-ring disk, drift and delayed impact. A shot
uses one stone. A ready gun can start once per three 48-tick work passes.
Removing the launcher or changing a treaty cannot recall a flying stone.
The planner does not choose the actual target or read the random landing.

## Investment and coordination

**Intentional native policy.**

* During a due construction review, reuse the attack planner's explored
  objectives, pennants and physically present generals. No enemy inventory,
  lower rank breakdown, reserves or incoming troops enter the estimate.
  The rotating set of up to twenty posts scores the radius of territorial
  control and the deficit of available generals against visible defenders.
  If eligible generals already outnumber the pennants there is no new
  investment for that target. Coin-poor or dispersed armies therefore
  have a reason to use stone even if the global strength graph looks good.
  A terrain route is still required for a real sortie.
* Use the current settlement survey. Compare owned medium or larger
  plots, penalizing grading, loss of a large site, distance to storage,
  actual connection length and queue occupancy. Favor several useful
  targets and the safer end of firing range. Reject border sites,
  overlap with known protected positions and coverage of an ongoing
  friendly assault. The survey's existing check protects the last large
  plot. Catapults share the sixteen project trials and the normal road
  preflight. There is no extra construction turn.
* A functioning local sawmill, spare helpers and a connected district
  must support the site. Price the four boards and two stones, leave a
  Fortress budget and allow for four ammunition stones. Double that
  ammunition allowance absent a staffed local source and recent stone
  production. Store stock is net of existing reservations and unpaid
  local construction bills. The ordinary economy still has to supply
  the builder, helper, carrier and individual loads. Other orders can
  consume estimated surpluses before a shipment actually leaves.
* On review, stop a gun without a known target, with a known protected
  post in range or with inadequate stone. All guns served by the same
  road district share a budget. Cover the empty slots of running guns
  first, then consider restarts with four stones of headroom. Do not start
  a second project while the first is unfinished or still covers an
  observed objective. A moved front permits one new, separated position
  while retaining the old one. Idle sites can reactivate. There is no
  automatic destruction of paid work.
* Prefer a legal assault on a post showing at most two pennants under
  an operating gun. Existing strategy, retry, reserve, rank, route and
  diplomatic checks still apply. Once the generals are dispatched, stop
  covering guns immediately and avoid restarting them during the attack.
  Incoming stones and other players can still destroy the objective.
  A new opening is less attractive if an observed catapult can fire on
  the post after occupation. The check leaves support for troops already
  in combat unchanged.

### Rejected first balance

In the first trial on Vier Inseln 42 the first site was ordered at
25,441. By 100k four settlements had ordered nine sites, completed eight,
received 274 ammunition stones, fired 246 and killed 164 soldiers.
Eighteen posts were destroyed. Combined land was 8,856 versus 11,668
on M016.8b. Nobody trained a general. I found no stone shortage at
the endpoint. The problem was committing to bombardment during rapid
expansion. The final candidate defers new sites while the settlement is
still gaining substantial ground. It compares current land with the
fifth latest six-minute sample when that sample is nonzero and postpones
above a gain of 120 tiles.
It also protects the unfilled magazine before firing and rules out
a replacement for a temporary pause. These decisions affect investment
and leave the M015 weapon unchanged.

### Review before release

The incoming candidate held 102 of 155 captures at 300k. I matched
the attack orders with the former owner's construction, completion
and removal events. For each post I checked the wrapped twelve-ring
disk at dispatch on the eight competitive maps with open exploration.

| Former owner's coverage at dispatch | Captures | Later destroyed by siege |
|---|---:|---:|
| Completed catapult | 35 | 22 |
| Only a foundation | 10 | 5 |
| Neither | 110 | 19 |

These are associations. The original owner fired 45 of 46 lethal
shots, sometimes from a position built after the attack. A completed
gun in sight now offsets the 80-point preference for a weak post under
friendly fire support. A visible foundation counts half as much. These
are ranking weights. An otherwise worthwhile attack can still proceed.
The AI cannot inspect ammunition, staffing, a production order or
planned enemy construction. A future gun remains a risk.

The review also found that two guns on the same network could each
budget the same loose stone if an old front became active again. With
15 stones in storage, a Fortress allowance of seven, and two empty
guns, a running gun can refill but its stopped neighbor cannot also
restart with a four-stone margin. With 19 both can operate. The new
test exercises those exact stocks through connected workplaces.
Headquarters and harbors project territory but cannot be selected by
M015. Their presence alone no longer blocks siting or stops a gun.
Stopping several guns for one order counts as one hold.

## Verification method

Use the [M016.8b tournament procedure](M016_8B_VERIFICATION.md#reproduction-and-measurement-definitions)
for each revision. Supply German Gold via `S2_DATA`, retain the 5,000
tick interval and enable `S2_AI_LATENCY=1` for the CPU distributions.
The test logs stay outside the repository. The 48 starts use the 16
standard cases and seeds 1234, 42 and 8675309. I split the short run
into two 24-game processes, merging CSVs with one header. The extensions
restore at 150k. Replay seed 1234 on islands, duel, ffa, teams and roman4
and the other two seeds on duel and islands. The long measurements
include the first 100k.

```sh
python3 -B tools/ai_siege.py 100000 "$runs/b" "$runs/c" >short.csv
python3 -B tools/ai_siege.py 300000 "$runs/b-long" "$runs/c-long" >long.csv
python3 -B tools/ai_siege.py 300000 "$runs/b-extra" "$runs/c-extra" >extra.csv
{ cat short.csv; tail -n +2 long.csv; tail -n +2 extra.csv; } >comparison.csv
```

The [paired seat data](M016_8C_COMPARISON.csv) verifies initial roster,
diplomacy and simulation checksums and reuses the M016.8b attack and
retention counts. The observer reconstructs post ownership from
completions, captures and removals. Recruitment identifies the initial
HQ positions. It checks every conventional opening and wave against
the attacker's own alliance row, including attacks that never succeeded.
These checks assume the fixed treaties of this tournament.

A foundation is an AI order, a completion is any site
that finished during the run, and guns are surviving ready buildings.
They need not stay staffed. Ammunition counts inputs received between
completion and removal at that location. In the trial I matched all
five games against a second trace of actual stone receipts at completed
catapults. The order and delivery counters do not grant any ammunition.
Shots consume one stone each. Accurate shots have no drift, which need
not imply a casualty. Direct kills must match the existing siege ledger.
A destruction removes the post, never awarding an occupation. Baseline
shot and drift counts for scripted campaign equipment are unmeasured.

A hold records a production stop at dispatch. A coordinated capture
converts such an attack. A capture after a hit is a separate association
with a kill by the same side against the same owner at the same place
over the preceding 3,600 ticks. Removal, destruction and ownership change
invalidate that association. Neither measure establishes causality.
The comparison follows each occupation until another capture, a lethal
stone, other removal or the endpoint. The former owner is the side
that lost that post on the most recent capture. Stone use includes
construction. A shortage is a seat sample with at least one site
needing more stone and no available depot stone. Delivery delays or
brief shortages between observations can escape this measure.

## Results at 100k

The 15 competitive games have 51 seats. The other 33 games are controls.

| Competitive measure | M016.8b | M016.8c |
|---|---:|---:|
| Sites / completed / ready at end | 0 / 0 / 0 | 37 / 28 / 21 |
| Ammunition delivered / fired / without drift | 0 / 0 / 0 | 624 / 560 / 365 |
| Firing seats / siege kills / posts destroyed | 0 / 0 / 0 | 23 / 364 / 29 |
| Holds / captures on hold / captures after a hit | 0 / 0 / 0 | 3 / 2 / 2 |
| Conventional attacks / failures / repeat failures | 94 / 14 / 0 | 69 / 13 / 1 |
| Captures / held / linked | 72 / 70 / 55 | 52 / 45 / 30 |
| Deaths / attacking generals lost | 1,056 / 136 | 1,229 / 127 |
| Recruits / new generals | 1,449 / 593 | 1,460 / 570 |
| Land / disconnected buildings | 123,093 / 120 | 122,892 / 61 |
| Meals / boards / deliveries | 11,375 / 29,059 / 173,187 | 11,477 / 29,356 / 174,780 |
| Stone produced / used / stored | 11,678 / 6,387 / 9,733 | 11,695 / 6,960 / 9,169 |
| Stone shortage samples / defeated seats | 0 / 0 | 0 / 0 |

**The drop in captures.** The two seed 42 Der Ring games account for
17 of the 20 fewer captures. In both, seat zero had no generals and
started a catapult at (33,84) at 51,880. It killed 37 soldiers of seat
three in free for all and 33 in teams. Three had previously held 11 and
eight conquests, now one and zero. Zero ended with 909 and 232 more
tiles respectively. On teams, three took (39,79) at 67,536. Zero
destroyed it at 68,370. This is effective denial for a side that could
not counterattack. Counting these outcomes as captured land would
misrepresent the trade-off. The armed seats still have to absorb
casualties and replace lost promotions. Even with 364 direct kills,
aggregate deaths rose by 173 as fewer soldiers died in other combat.

**Change during review.** Only Der Ring teams 8675309 changed at
100k. At 81,561 seat one saw the same five possible columns. It took
(51,112) before (44,92), outside the gun at (40,86). It held eleven
captures in both runs. Attacking general losses fell by five and total
deaths grew by seven.

**Timing.** In Der Ring free for all 8675309, seat three killed
defenders at (31,81) at 76,098 and 79,026. Four generals went at
79,323, the gun stopped, and the post fell at 80,975. On teams 42,
seat one stopped for four generals at (73,105) at 75,321. A previously
committed hit landed nine ticks later. The order failed at 78,208.
Bombardment resumed and destroyed the post at 79,074.

## Results at 300k

Eight competitive games, 26 seats. Roman IV is counted separately.
A seat can lose an emplacement and order a replacement.

| Competitive measure | M016.8b | M016.8c |
|---|---:|---:|
| Sites / completed / ready at end | 0 / 0 / 0 | 67 / 64 / 43 |
| Ammunition delivered / fired / without drift | 0 / 0 / 0 | 1,108 / 889 / 610 |
| Firing seats / siege kills / posts destroyed | 0 / 0 / 0 | 25 / 610 / 108 |
| Holds / captures on hold / captures after a hit | 0 / 0 / 0 | 4 / 4 / 3 |
| Attacking seats / conventional attacks / waves | 15 / 233 / 6 | 16 / 172 / 8 |
| Failed / repeat failures | 23 / 5 | 16 / 0 |
| Captures / held / linked | 206 / 191 / 172 | 155 / 97 / 85 |
| Conquests lost to a new capture / to siege | 15 / 0 | 7 / 51 |
| Deaths / attacking generals lost | 1,163 / 156 | 1,478 / 118 |
| Recruits / new generals / generals alive | 1,527 / 789 / 565 | 1,401 / 747 / 434 |
| Land / posts / disconnected buildings | 86,265 / 762 / 130 | 82,367 / 664 / 143 |
| Meals / boards / deliveries | 18,308 / 41,321 / 235,744 | 17,971 / 42,379 / 237,561 |
| Stone produced / used / stored | 8,376 / 4,447 / 4,406 | 8,364 / 5,527 / 4,470 |
| Stone shortage samples / defeated seats | 1 / 2 | 0 / 0 |

**Territorial cost.** Of the 94 fewer retained posts, 51 came from
fewer conquests. Another 51 fell to stones, offset by eight fewer
recaptures. The former owner fired all 51 lethal shots. The median
time from capture to destruction was 8,624 ticks, with 16 destroyed
within 3,600 ticks. At 100k one of 52 conquests changed hands again
and six fell to bombardment by their former owner. Of the four
coordinated captures in the extended games, one later fell to
bombardment. That sample is too small to estimate a win rate.

The largest declines were Der Ring teams 1234 (45 held down to ten)
and Vier Inseln 8675309 (33 down to eight). On Der Ring the AI took
23, lost 12 to siege and one to recapture. Both HQs lost in the
baseline survived, with 25 fewer disconnected buildings and 210 more
meals across the map. On Vier Inseln 1234 the AI retained nine more
posts, but deaths rose by 166, meals fell by 326 and 29 more buildings
ended disconnected. Land counts are the sum of tiles held by all
seats. A transfer can leave that total unchanged.

**Supplies and exposure.** The extra 1,080 stone used includes 889
shots. Local pressures remain possible even with no sampled construction
shortage. Vier Inseln 42 seat one finished with only two stones in
storage. Of 143 open road interruptions, 125 began at the loss of a
post to another army, 12 at occupation, one at a lethal bombardment
and five elsewhere. No seat had more than two simultaneous siege sites
or guns. Of 67 positions, 24 were lost, two within 3,600 ticks of
ordering.

### Effect of the review corrections

Five extended games changed from the incoming candidate. In each,
the first changed order was a different opening from the same
available columns. Across the eight games, deaths fell from 1,493
to 1,478, attacking generals lost from 122 to 118 and disconnections
from 152 to 143. Linked occupations rose from 84 to 85. The results
for total retention and land were worse. Both builds took 155 posts,
but only 97 survived versus 102 before review. Recruits fell from
1,464 to 1,401 and combined land from 84,864 to 82,367.

Exposure to a completed gun at dispatch fell from 35 captures to 33
and exposure to a foundation from ten to nine. Later bombardment
destroyed 21 and five respectively. Among posts with neither in range,
25 of 113 were later destroyed, up from 19 of 110. I kept the score
as a preference between real alternatives. There is no evidence here
for a blanket refusal to attack under fire or for improved retention
overall.

* **Kampf in der Mitte 1234.** At 124,760 seat zero sent the same five
  generals to (83,75) instead of (100,64). It took the latter next,
  at 127,168. It held twelve posts with eleven linked, up from four
  with none linked. Seat one had 23 disconnected buildings at 150k
  and never recruited beyond its 37th soldier. Its last sample had
  weapons but no beer. The two sides finished with 48 posts between
  them, down from 63.
* **Kampf in der Mitte 42.** At 145,640 five generals went to (101,63)
  first, outside the range of (102,77). That gun disappeared at 149,168
  when (108,78) fell. The defender later built at (120,92) and
  (96,88). Five occupations fell to stones between 202,482 and 238,818.
  The winner had no active mine by 200k, never recruited past 32 and
  finished without a sword. Its land fell from 5,062 to 3,992 between
  builds despite three more captures.
* **Vier Inseln 42.** At 120,921 seat one chose (107,121) ahead of
  (140,87). Seat two opened a gun at (110,113) at 146,157. It destroyed
  the occupied post at 148,866, rebuilt there and lost it again at
  161,072. Bombardment destroyed that occupation at 162,882. Seat one
  had no active mines at 200k and no stored sword at 300k. Its economy
  could feed its people, but it finished with no free soldiers in stores.

### The six slow starts

Each game below had zero conventional attacks through 100k in both
builds. All six eventually saw both siege and conventional combat.
The table covers the full 300k on the siege build.

| Map and seed | First site | First shot | Shots | Posts destroyed | Last shot | Last conventional opening |
|---|---:|---:|---:|---:|---:|---:|
| Kampf in der Mitte 1234 | 80,641 | 87,069 | 21 | 4 | 181,965 | 253,400 |
| Kampf in der Mitte 42 | 104,401 | 112,605 | 89 | 14 | 288,045 | 268,040 |
| Kampf in der Mitte 8675309 | 120,001 | 128,685 | 40 | 7 | 215,229 | 200,601 |
| Vier Inseln 1234 | 137,281 | 141,357 | 131 | 24 | 280,653 | 293,162 |
| Vier Inseln 42 | 114,483 | 119,565 | 131 | 12 | 188,349 | 171,561 |
| Vier Inseln 8675309 | 79,681 | 85,197 | 113 | 14 | 233,421 | 244,281 |

The duel on 42 last attacked at 198,200 in the baseline. Siege extended
fighting there. Vier Inseln 42 still ended with over 111k ticks
without a new assault or shot. The final candidate delayed its first
site past 100k and preserved the original opening on that seed.
Bombardment gives a gold-poor economy another option. It cannot capture
a post, create generals or guarantee contact on a new frontier.

## X270 planning CPU

Measured Linux thread CPU on the same i5-6300U as the
[M016.8b review](M016_8B_REVIEW.md#final-measurements). Timing covers
all games including the controls. Sort the nanosecond samples for each
`latency` label and take nearest-rank percentiles. `observe` runs before
the construction clock. `operate` and `siting` are already inside it.

| Set and review | Calls | Total s | Mean µs | p99 µs | Maximum ms |
|---|---:|---:|---:|---:|---:|
| 48 · 8b attack | 180,000 | 2.873 | 15.96 | 173 | 19.68 |
| 48 · 8c attack | 180,000 | 2.862 | 15.90 | 146 | 42.77 |
| 48 · 8b build | 38,653 | 68.533 | 1,773 | 9,095 | 42.35 |
| 48 · 8c build | 38,653 | 65.507 | 1,695 | 8,681 | 35.99 |
| 48 · 8c observe | 30,662 | 1.158 | 37.77 | 264 | 1.43 |
| Nine extended · 8b attack | 189,170 | 13.793 | 72.91 | 319 | 128.90 |
| Nine extended · 8c attack | 195,000 | 8.174 | 41.92 | 246 | 98.41 |
| Nine extended · 8b build | 32,342 | 46.846 | 1,448 | 9,136 | 77.82 |
| Nine extended · 8c build | 34,440 | 62.264 | 1,808 | 9,574 | 58.99 |
| Nine extended · 8c observe | 31,940 | 2.145 | 67.17 | 366 | 1.63 |

Combined attack, build and observation CPU fell from 71.41 to
69.53 s (2.6%) for the 48 games and grew from 60.64 to 72.58 s
(19.7%) for the nine extensions. Operation and site ranking alone
used 0.115 and 0.026 s in the short games, 0.227 and 0.034 s in
the extensions. The review skips troop estimates when there is no
reason to add a site. Observation cost fell from 1.371 to 1.158 s
and from 3.170 to 2.145 s compared with the incoming build. Different
surviving economies, route searches, concurrent compilation and
other host workloads limit attribution. Even the unchanged extended
Roman IV control took 6.16 s of build CPU versus 3.74 s on M016.8b.
These are planner measurements. They cannot establish a full-frame
latency bound.

## Verification and continuation

* Six [controlled cases](../src/logistics/campaign/army/offense/tests/siege.rs)
  check sight, hostility, campaign scope, stock and crew gates, physical
  road construction, helper arrival, stone payment, initial construction
  and firing reloads, stopping and restarting, duplicate avoidance,
  shared stone budgets, known and hidden guns at the range boundary and
  an actual generals-only order after a hit. The existing M015 allied,
  lethal and simultaneous impact tests passed. No lower rank died on a
  sortie, no competitive allied siege kill was recorded and no matched
  treaty changed. None of the 80 orders at 100k or 180 orders through
  300k targeted a protected settlement. Counts include reinforcement.
* All 33 short controls matched. Eleven of 48 short and eight of nine
  extended games diverged, each first detected at the sample following
  investment. Roman IV 1234 stayed peaceful at `41c45eb4` through 300k.
  The developing Roman VI, IX and X controls matched all 189 samples.
  With exploration enabled Roman VI also matched. Der Ring free for all
  1234 ordered its first site at 66,243, fired 85 stones, killed 52,
  destroyed one post and captured one in three attacks.
* All 609 overlapping seat samples agreed between short and extended
  runs per build. A 50k Der Ring reload reproduced decisions, buildings,
  resources, military and settlement results. A fresh process matched
  44 resumed hashes. Five 150k snapshots from M016.8b matched all 17
  seat hashes on load and continued 5,000 ticks. The incoming candidate
  also passed this comparison against M016.8a. The shuffled 100k Free
  Play restore passed.
* An early trial exposed an assumption in the installed occupation
  test. A shot can be in flight when the loss ledger is saved. The
  test now verifies the optional v16 record against active shots before
  checking the same nested v9 ledger. The reader and writer are unchanged.
* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `cargo test --locked --no-fail-fast` passed (593 passed, 215 ignored).
  With the [same five optional saves and installed data](M016_8B_VERIFICATION.md#build-and-verification),
  `cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture`
  passed 808 tests. The separate [historical comparisons](M016_8A_VERIFICATION.md#separate-historical-failures)
  had two passes and the same six failures with identical assertion
  values on M016.8b and both siege builds. All 375 installation and
  ten private save file hashes remained unchanged.
* `cargo build --release --locked`, `--inspect 33 38`, the baseline and
  routing examples passed. The silent native Xvfb smoke test saved
  Roman I at paused tick 25 with CRC32 `0f052d53`, loaded at tick 25
  and exited normally. There was no new DOSBox or human playthrough.
  SHA-256 for the release executable was
  `562f558939243eb2eafad6b318c6f661851461f0a6ddafaede7f4f1201210bc0`
  and for the tournament runner
  `191e9fdc6fa8468cbc56e9853bf6596b22a5850aba876746cad4280229f71cb8`.
