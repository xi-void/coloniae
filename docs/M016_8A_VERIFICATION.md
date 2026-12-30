# M016.8a · Offensive planning and reconnaissance

30 December 2026. Starting revision `9e19ec5`, German Gold, default rules.
This review covers the first column only. Follow-up orders, recovery,
consolidation, autonomous siege and difficulty remain separate gates.

## Investigation before changing orders

**Verified native behavior.** The two schedulers in
[army.rs](../src/logistics/campaign/army.rs) and the old
`army/free.rs` still matched the [M016.1 audit](M016_1_CURRENT_AI_AUDIT.md#conventional-military-decisions).

* At its seat offset every 40 ticks (five simulated seconds), an active
  Roman or World rival unprotected in the outgoing direction scanned
  seat zero's influence origins in node order, trying one strong soldier
  until the first accepted order. A long march could tie up that target.
  There was no test of resistance or economic value. Other rivals were
  outside the campaign target set.
* In Free Play the scheduler uses the original color slot, including gaps.
  Every fifth to eighth 40-tick round according to the installed profile
  it rotated through up to 12 or 20 foreign posts. It checked the
  victim's threat band against **all** other armies, the attacker's
  alliances, defeat and a modulo-101 chance. It read uncapped reserves
  plus an owner/builder indicator and a signed building adjustment.
  The builder lookup used the current holder, obscuring recapture.
  It ranked feasible posts by weighted buildings within six rings,
  discounting unfinished sites. Third-party and protected buildings
  could raise the score. It interpolated between estimated need and
  available force up to the profile maximum, then drew rank preference.
  A separate 80- or 96-round clock visited one of seven HQ colors,
  including missing colors. Neither planner ordered scouts.
* Both paths could use unexplored targets. Only slot zero went through
  the human exploration check. Hidden posts also changed rotation,
  random draws and threat, and the HQ search consulted scenario starts.
  Attack evaluation repeated garrison scans, sorted sources and
  breadth-first gate searches, then repeated route work at dispatch.
  One unsuccessful path can visit a whole reachable region within 84
  steps. A remote or small post often contributes zero after leaving
  one resident and truncating the distance and sortie percentages.
  A depot, an incoming soldier or a trainee cannot directly attack.
  A post must be occupied, on owned land and on the target continent.
  A legal frontier and a walk to the target gate are required. No AI
  can join an ongoing battle.

### Roman IV, seed 1234

**Observed native behavior.** The historical [M016.8 run](M016_8_VERIFICATION.md#extended-outcomes)
and the new 300k control are different revisions. Both used a passive
home seat. The original run's retained summary and recruitment ledger
agree with the published figures.

| Rival 2 at 300k | M016.7 | M016.8 (`e3806f4`) | Pre-.8a (`9e19ec5`) |
|---|---:|---:|---:|
| Land | 3,412 | 2,355 | 2,541 |
| Recruits | 23 | 112 | 84 |
| Available in storage | 18 | 116 | 100 |
| Held at HQ | 6 | 9 | 9 |
| Unfilled posts | 0 | 0 | 0 |
| Stationed | 50 | 50 | 38 |

The installed chapter starts with outgoing masks 5 and 3. Rival 2
protects players 0 and 1, and rival 1 protects 0 and 2. Thus **neither
has a legal enemy**. No hostile military decision was owed during
7,500 possible turns per rival. The available troops are separate from
the guard. The 63 initial soldiers plus 112 recruits reconcile to
116 + 9 + 50 with no casualties. The current run reconciles 63 + 84
to 100 + 9 + 38. The original checksum was `daa0c410`, the current
one `41c45eb4`. No capture explains the smaller holdings across builds.
[Earlier traces](M016_8_VERIFICATION.md#extended-outcomes) show changing
construction mixes and border claims. Rival 2 ended with two stored
stones then and zero now. Scarce stone constrains new posts. The
effect of any single construction choice on final territory is uncertain.
The planner must leave these promises intact even with a large surplus.

## Authority and observation

**Verified original behavior.** The [Gold handlers](ARCHAEOLOGY.md#m0168a--attack-orders-and-directed-promises)
call `Unally(attacker, victim)` for a conventional attack. The old
native check required an outgoing human alliance and could only
change Free Play secession. It missed the opposite direction in
Roman II. Apply the following campaign transition once a human order
has a legal target, source, route and force.

1. Clear both directed links between home and the victim.
2. Do the same between home and each of the victim's direct outgoing
   allies. Do not follow incoming links or allies of allies.
3. Preserve every computer pair. A protected rival can only start
   considering the human on its next eligible turn after release.
   Existing restrictions on human targeting remain in force.

A catapult shot, impact, death or loss of land cannot cause this change.
The successful order is sufficient even if it is later repulsed.
[Native v20](NATIVE_SAVES.md#campaign-diplomacy-v20) keeps the resulting
links after the troops are gone. Older saves can supply evidence from
a live column only. The scenario and rules for Free Play teams,
secession and victory are unchanged. No AI order may secede.

**Intentional planning choices.** The competitive environment is Free
Play. Roman and World opponents keep the human as their sole possible
target. The installed cast supplies attack intervals, minimum pressure,
chance, commitment limits and rank preference. Campaign HQ review
keeps one opportunity in seven HQ periods for the home color. Free
Play can compare all known hostile HQs at each HQ interval. Scripted
starts, military settings, building permissions, CPU placement barriers,
events and victory rules remain authoritative. No campaign economy
inherits Free Play priorities. An isolated or protected start is a
control for these rules, not a failed attack opportunity.

### Opening column

* Use the viewer's permanent exploration, including its initial HQ
  area, staffed lookouts, occupied posts and scout walks. An open map
  explicitly discloses locations. First filter the ordered influence
  index by sight and legal opponent. Only then rotate through at most
  the leader's attempt limit or 20 targets. Require a known gate and
  evidence of a frontier. Distance to the nearest contributing friendly
  post supplies pressure instead of hidden third-party activity.
* Estimate defenders from at most four displayed pennants. At four,
  add half the spare building capacity as an uncertainty allowance.
  Apply the cast's signed adjustment to the estimate, with a floor
  of one. Require an advantage of at least one and observe the cast
  minimum. Use a minimum of four or the leader's higher requirement
  against an HQ whose stock cannot be observed. Neither rank nor
  warehouse contents enter the estimate.
* Compare exposed holdings within six rings. One point per victim
  cell and six per influence radius unit approximate potential land.
  A visible road adds two, a flagged junction six. Prefer exposed
  mines, processing and stores according to leader weights, with half
  weight for construction. Give credit for recovering a post and
  for threatening an HQ. Add twelve per projected soldier of advantage
  and subtract four per step from the nearest post. These are ranking
  weights, not combat modifiers. They estimate losses of supply and
  access without reading deposits, inventories or shipment paths.
* Ignore threatened sources and retain at least one third of each
  post's capacity rounded up. Use only physically present soldiers
  allowed by the sortie slider and distance falloff on the same
  continent. No direct dispatch from storage, guard or Academy.
  Try at most six gate walks **in total** in descending score order
  and use the accepted routes once. Respect the ordinary 84-step
  search horizon and exclude unexplored intermediate nodes. Abandon
  an understrength proposal. Free Play commits the feasible force
  up to the profile cap. Campaigns vary the count between the minimum
  and that cap. The same dispatcher, movement, interception, duels,
  occupation and supply mechanics apply to every soldier.
* This bounds expensive searches, not map size. A due review still
  filters all origins and can inspect the friendly garrison index for
  each sampled target. A long blocked walk is more expensive than a
  quick rejection. Stable iteration, integer scores, sorted sources
  and the simulation RNG determine the result. No wall-time budget,
  persistent plans or second random stream are used.

### Physical reconnaissance

With exploration on and a legal opponent, a newly occupied post can
request one scout at its flag if at least three unknown cells border
known walkable approaches within 15 rings. In a campaign, require
observed human land within the same radius. Ignore a duplicate while
an order, journey or return is outstanding. A failed trip cannot
trigger periodic retries. There is no separate map scan each tick.

At the normal figure-order pass, prefer a spare professional in the
walking district, even if its exit is busy. Protect pending lookouts.
When a conversion is needed, count unstaffed hunting sites after
available hunters and budget for another hunter below six local meals.
Leave enough helpers for road service and hunting and a spare helper
at the source. Keep a bow unless a staffed, enabled metalworks has
one pending or can make one with enabled priority and inputs. The
ordinary gate spends the actual helper and bow. A scout must reach
the flag and walk the field to reveal anything. Its route can fail,
and a supplied workshop is no guarantee of prompt replacement.

## Controlled checks

The [offense tests](../src/logistics/campaign/army/offense/tests.rs)
exercise the decision and the same simulation used in play.

* Two fortresses contribute four soldiers each to a single order
  against a guardhouse. Each keeps its resident and four reserves.
  Stock and the nonempty HQ guard remain unchanged. A second review
  cannot pile on. Resume the march, compare each step, the casualty
  ledger and final ownership.
* Hide a target known to the human and require no enemy order or
  random draw. Hold the four pennants constant while changing ranks,
  true strength, HQ generals and an undisclosed origin. Require the
  same order and RNG state. A hidden mint changes nothing. Its flag
  alone is worth one visible land cell and six road points. Reveal the
  mint separately, then remove its territory from the victim.
* Protect the human in one direction. Check rejection, siege damage,
  the first accepted conventional order and retaliation from an
  unthreatened source. Vary incoming and outgoing third-party links.
  Restore an older live order and current saves during and after battle.
  Reject incomplete breaks and malformed masks even with fresh checksums.
* Load the actual Roman II, IV, VI, VIII, IX and X rows and profiles
  onto the same reachable frontier. The first rival waits in II, IV
  and X. Test opportunities before and after the human order, including
  the first rival's attack interval and the survival of every computer
  pair. These isolate authority and pacing from the installed terrain
  and economic starts.
* Send an existing scout through a staffed road, save while queued
  and again in the field, and verify return with the bows untouched.
  Only its own map grows. Vary hunter vacancies, meal stocks, helpers,
  a pending lookout, a working tool shop and the last bow. A real
  conversion consumes exactly one helper and one bow.

The installed Free Play loss test at seed 1234 first saved a field
response at tick 34,171. It continued to the first rival loss at
50,576. The two-computer interception and nine World leader rebind
checks also passed. On the separate Roman II mouse fixture a human
follow-up at 54,017 still led to occupation at 54,609 on both builds.

### Separate historical failures

The [six older optional comparisons](M016_8_VERIFICATION.md#separate-historical-failures)
were run on the original and both candidate binaries with the defeat, stranded,
service, water and siege fixtures. They failed at the same assertions
with the same observations on all three. These fixtures are excluded from
the regular German installation run. No expectations were changed.

| Check | All three builds | Fixture expectation |
|---|---|---|
| Roman II before HQ loss | No catapult at (41, 16) | Catapult present |
| Roman III coin arrivals | 63,574 and 65,859 | 63,589 and 65,764 |
| Roman IV service digest at 36,477 | 156244288 | 3609680282 |
| Roman IV water route | Already staffed | Unstaffed |
| Roman IV siege target | (89, 34) | (90, 43) |
| Roman IV airborne redraw | 112,782 | 115,806 |

## Matched outcomes

All 48 games ran to 100,000 ticks on each build with identical initial
seats and checksums. There were 93 computer seats and 15 passive human
seats. All attacks occurred in the same 15 hostile Free Play games,
covering 51 computer seats. The other 33 games, including the protected
Roman starts and separated archipelago opponents, retained their exact
final checksums. Standard Free Play in this series uses an open map.
The [full seat data](M016_8A_OFFENSE.csv) keep solo and campaign
controls separate from the following competitive subset.

| Hostile Free Play at 100k | Before | Revised |
|---|---:|---:|
| Seats launching an attack | 50 | 49 |
| Median tick of first attack per game | 46,040 | 46,040 |
| Attacks / single-soldier attacks | 894 / 318 | 509 / 0 |
| Soldiers sent / mean per order | 2,252 / 2.52 | 2,411 / 4.74 |
| Posts captured / HQs destroyed | 223 / 5 | 188 / 5 |
| Failed / pending | 655 / 11 | 313 / 3 |
| Capture or HQ loss per settled order | 25.8% | 38.1% |
| Fallen / defeated seats | 3,134 / 2 | 2,990 / 3 |
| Land held at cutoff | 96,406 | 99,170 |
| Available in storage / held at HQ | 33 / 202 | 37 / 211 |
| Stationed / vacancies | 1,285 / 1,326 | 1,498 / 1,004 |
| Recruits / active mines | 1,269 / 90 | 1,316 / 88 |
| Cuts on loss / completed buildings removed on loss | 512 / 403 | 613 / 402 |
| Depots / disconnected buildings at cutoff | 46 / 136 | 46 / 158 |
| Wares destroyed / deliveries | 5,330 / 158,023 | 5,761 / 156,922 |
| Meals / boards produced | 10,305 / 27,064 | 10,203 / 26,984 |
| Scout departures / bows used | 0 / 0 | 0 / 0 |
| Attack CPU seconds / maximum ms | 61.20 / 143.25 | 4.78 / 36.28 |
| Construction CPU seconds | 28.11 | 30.64 |

| Three seeds each | Attacks before → after | Captures before → after | Land difference | Meals difference |
|---|---:|---:|---:|---:|
| Duel | 48 → 23 | 9 → 4 | −60 | +6 |
| Free for all | 281 → 171 | 84 → 77 | +1,304 | +99 |
| Fixed teams | 231 → 143 | 64 → 56 | +143 | −84 |
| Islands | 205 → 109 | 39 → 27 | +1,329 | −78 |
| Alpine | 129 → 63 | 27 → 24 | +48 | −45 |

**Interpretation.** More soldiers marched in fewer columns. A larger
share succeeded, yet every map recorded fewer total post captures by
100k. There were 342 fewer failures. Aggregate territory grew 2.9%
in contested games and losses fell 4.6%. Each side uses the same
policy. Aggregate land counts expansion into neutral ground as well
as territory retained after losses. These are self-play measurements
and cannot establish a win rate against the previous build. Idle
warehouse strength barely changed. Most stored troops belong to the
noncompetitive controls.

Across all 48 games land rose from 181,142 to 183,906, stored troops
from 955 to 959 and meals fell from 18,192 to 18,090. Attack CPU fell
from 61.38 to 5.03 seconds over 178,939 and 177,427 calls respectively.
Construction rose from 52.42 to 56.48 seconds. The expensive calls
moved from teams seed 8675309 seat zero to free for all seed 8675309
seat two. The large attack reduction survives differences in host load.
These are not real-time frame guarantees or an M016.9 performance gate.

### Regression review

* **Delayed capture in the duel.** At seed 1234 both builds first
  attacked (96, 52) at 57,801. The old planner sent four soldiers,
  then smaller groups and took it at 88,007. The new one sent five,
  then four or five. All seven columns before 100k failed. The eighth
  succeeded at 102,544. A higher commitment does not ensure a successful
  gate fight. Through 300k, attacks fell from 50 to 41 but captures
  rose from seven to 17. Losses rose from 104 to 135. Measured land
  grew from 4,816 to 5,336 and meals fell from 1,311 to 1,292. Seat
  zero gained 1,745 cells while seat one lost 1,225. Both had zero
  available troops in storage. The existing economic policy reduced
  the two guards to one soldier each under replacement pressure
  (14 held across both in the control). The order itself never takes
  a guard. Attack planning used 0.62 versus 24.37 CPU seconds.
  Repeated proposals against the same strongpoint remain a limitation
  for M016.8b. No failure memory, recovery or reinforcement was added.
* **Supply losses in team games.** At seed 8675309 seat two lost its only
  depot at 81,034 instead of 96,710. The victim recorded 59 new cuts
  on the loss tick. At 100k all 56 remaining buildings were cut off
  versus 27 in the control. There was no depot to reconnect. At seed
  42, captures by seats two and three at 74,745 and 75,519 coincided
  with 11 and eight new cuts respectively for seat one. It retained
  a depot but finished with 15 ready buildings versus 32, 582 cells
  versus 1,111 and 98 meals versus 144. This was an open map with
  zero scouts. A real supply collapse for the loser is a cost of
  successful offensives and a useful future recovery case.
* **Islands.** The largest loss of land for an individual seat was
  1,477 cells for seat one on seed 1234. Seven failed attacks sent
  46 soldiers between 41,481 and 49,161. Seat three took seven of
  its posts from 61,866 through 84,392. The victim recorded 20 cuts
  and 24 completed site removals on those losses. Its meal output
  dropped by 109. The map as a whole gained 1,329 cells over the
  three seeds. Protecting the local guard prevents an empty post at
  departure but cannot guarantee defense after repeated casualties.
* **Campaign drift.** The first candidate sent scouts from remote
  posts in hostile campaigns. Roman IX seat one at seed 1234 dropped
  from 267 to 211 meals and 569 to 378 boards. Roman X seat two fell
  from 2,816 to 2,053 cells. Neither map had a battle. The first
  scout departed at 6,831 on both maps. The trips spent no bows, but
  occupied real workers and used the shared simulation RNG for field
  destinations. Construction orders diverged even for a protected
  neighbor. This ruled out interpreting the changes as battle damage.
  The final policy requires observed human land near a campaign flag.
  In Free Play unseen approaches alone remain sufficient.

### Exploration on and interrupted play

With exploration enabled in the four-seat free for all (1234, 100k),
the control sent 245 soldiers on 97 orders and captured 26 posts.
The revised run sent 265 on 53 orders, captured 22 posts and destroyed
one HQ. Losses fell from 353 to 306 and final land went from 8,012
to 8,696. Meals increased from 798 to 871. Seat three lost its HQ
and ended without land. Wares destroyed rose from 83 to 885. The
food gain across the whole game hides a fall from 191 to 137 meals
for that seat.

The four seats sent 16, 14, 13 and eight scouts, reusing existing
professionals on **all 51 trips**. They revealed 7,030 new cells in
total across their own maps. There were 51 distinct departure flags
and four trips with no recorded gain. Bows used and new scouts were
zero. The controlled conversion case spent one bow. No scout
orders were issued on open maps. The 300k Roman IV and solo runs
with saves at 150k retained all 52 sampled hashes, 52 military
rows, 1,612 resource rows, 1,664 building rows and 65,689 events
from the control.

### Later Roman missions

The final contact rule eliminated remote scouting in the passive Roman
VI and IX starts. Both regained their control checksums (`c9bca163`
and `35f00dc3`). In X, only rival two sent scouts, at 79,343 and
89,183. They revealed 297 cells. Rival two ended with 2,838 land
cells against 2,816 in the control. Rival one still held 3,250.
Both produced exactly their control counts of meals and boards.
The run differed from the control by one less delivery and one more
active mine. None of these passive starts saw a conventional attack.
No bonus or compensating resource change was applied.

In a **separate** final-build test on the installed maps, the home
pilot built a working economy and defended its posts without launching
any attacks. Each game used seed 1234 for 100k ticks. The mission
starts, barriers, building permissions and alliance rows stayed
unchanged. This probe tests the opportunities created by expansion.
It is outside the 48-game comparison.

| Mission | Scout trips / new cells | Attacks / sent | Captures / failed / pending | Fallen home / rivals | Final hash |
|---|---:|---:|---:|---:|---|
| VI | 2 / 132 | 7 / 24 | 1 / 5 / 1 | 20 / 19 | `500d72bf` |
| IX | 3 / 413 | 0 / 0 | 0 / 0 / 0 | 0 / 0 | `44b05689` |
| X | 2 / 319 | 5 / 25 | 0 / 5 / 0 | 0 / 25 | `45a600a8` |

In VI rival two scouted at 86,351 and first attacked at 87,762.
The post at (62, 55) fell at 95,128. In IX the three journeys did
not produce an accepted order. In X the protected first rival ordered
no attack or scout. Its hostile ally sent five columns against
(93, 81) between 74,362 and 82,362 and lost all 25 soldiers.
The script did not release rival one. This illustrates both directed
protection and the continuing cost of repeated failed attacks.

## Verification and limits

The expanded-home runs compared a restore at 50k against uninterrupted
play. All 45 hashes and military samples, 1,395 resource rows, 1,440
building rows and 58,273 events agreed. The comparison omits the three
road-cache counters and host timings. Each checkpoint also compares
typed simulation state immediately after reading the native save.
The exploration run with a 50k restore also agreed with an uninterrupted
run on all 35 hashes and military samples, 1,085 resource rows,
1,120 building rows and 36,665 events.

The default checks passed on Linux x86_64 with Rust 1.100.1.
`cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings`
passed. `cargo test --locked` passed 580 tests with 215 ignored.
`cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture`
passed 795 tests (700 library, 58 binary, 31 installation, five
migration and one routing). This run used German Gold, a SoundFont
and the private expedition, seafaring, Guardhouse, occupation and
input fixtures. Checks without their optional inputs can return early.
All 375 installation files and ten available private fixtures retained
their SHA-256 digests.

The installation, original sources and private saves were read in
place. No DOSBox measurement, physical display comparison, scripted
campaign playthrough or independent match against the old AI was
made. These results cover a small set of maps and seeds. In particular
the changes do not guarantee victory, a functioning economy behind
every captured post or successful attacks against a well-staffed
fortress. M016.8b, M016.8c, shipping and M016.9 remain deferred.

The tournament runners were built with `cargo test --release --locked
--lib --no-run` or the library test target from the full installation
command. SHA-256 values identify the locally measured executables.

```text
9e19ec5         a69b057a55adbd08485c271731ced4a19fe924b4ea47dacf63fef0c6e14775dc
extra control   48deb2c1c327bfa31b530c728ee8aeb09abf497811231e625d9e537137d8fb70
first candidate c46a6eedd6743352fb8a0d2ae0663a93f4131dbbf6a70e6e67e9291947d8f2b0
final candidate 367d35b22453625ef623ba754b9bc5e0c954fbdc8f5241dad992a09e16e9ac1d
```

The standard 48 and extended duel used the first candidate. The
subsequent change to campaign scouting cannot run in open Free Play
or against protected campaign opponents. The stricter validation of
changed treaty masks is inactive in those games. All later campaign
comparisons, the exploration run and the repeated Roman IV and solo
extensions used the final candidate. The controlled fixtures and the
optional home economy are test-only.

`cargo build --release --locked` produced `target/release/coloniae`
with SHA-256 `5571f37a94d531bde2b9129821285be56a8ae5b69a71ffb34ee4adc553e00339`.
`--inspect 33 38` reported a large plot on MISS200. In a private
Xvfb session with temporary XDG directories and `XMODIFIERS=@im=none`,
opened German Roman I windowed and silent at 640 × 480. Dismissed the
diary, displayed building sites, paused and used Ctrl+S and Ctrl+O
with slot one. The final executable restored tick 26 paused (save
checksum `3c0b8775`) and exited with Escape. The release clock example
completed 1,163,520 ticks with median batch mean 10.21 ns. The routing
example recorded 68,862 walking and 63,372 ware expansions over 256
queries per mode.

## Reproduction

Use the default build and a read-only German Gold installation. The
[48-game protocol](M016_8_VERIFICATION.md#reproduction) starts at
`9e19ec5`. For the extra control with exploration enabled, apply just
the `config.explore` assignment in the tournament's `scenario` function
to the baseline test runner. The standard runner forces exploration
off in Free Play. Roman maps always use their own exploration. Run
these commands once per build with a common, fresh parent directory
`runs` and `stage=base` or `stage=revised`. The two independent short
batches here used disjoint case sets with all seeds and a single CSV
header after concatenation. Case order does not affect a game.

```bash
export S2_DATA="$HOME/Games/siedler2" S2_AI_INTERVAL=25000
runner=(cargo test --release --locked --lib ai_tournament -- --ignored --nocapture)
S2_AI_DIR="$runs/$stage" S2_AI_TICKS=100000 S2_AI_SEEDS=1234,42,8675309 "${runner[@]}"
export S2_AI_SEEDS=1234
S2_AI_DIR="$runs/$stage-long" S2_AI_TICKS=300000 S2_AI_CHECKPOINT=150000 \
  S2_AI_CASES=roman4,solo "${runner[@]}"
S2_AI_DIR="$runs/$stage-duel" S2_AI_TICKS=300000 S2_AI_CHECKPOINT=150000 \
  S2_AI_CASES=duel "${runner[@]}"
S2_AI_DIR="$runs/$stage-fog" S2_AI_TICKS=100000 S2_AI_CHECKPOINT=50000 \
  S2_AI_CASES=ffa,roman6 S2_AI_EXPLORE=1 "${runner[@]}"
S2_AI_DIR="$runs/$stage-late" S2_AI_TICKS=100000 S2_AI_CHECKPOINT=50000 \
  S2_AI_CASES=roman9,roman10 "${runner[@]}"
```

Omit `S2_AI_CHECKPOINT` and use a new directory for the uninterrupted
comparison. For a separate process resume, set `S2_AI_RESUME` to the
directory containing the relevant benchmark envelopes. Keep those
envelopes local. For a supplemental campaign probe add
`S2_AI_SETTLE_HOME=1` with `S2_AI_CASES=roman6,roman9,roman10`, seed
1234 and output `$runs/developed` with a 50k checkpoint, then
`$runs/developed-plain` without it. The home test pilot uses the
economy planner, never orders a sortie and stays outside the computer
totals. The normal campaign runner leaves the home economy passive.
No pilot or benchmark switch is present in ordinary play.

```bash
compare() {
  python3 -B tools/ai_offense.py "$1" "$runs/base$2" "$runs/revised$2" --group "$3"
}
compare 100000 '' matched > "$runs/short.csv"
compare 300000 -long long > "$runs/long.csv"
compare 300000 -duel duel > "$runs/duel.csv"
compare 100000 -fog explore > "$runs/fog.csv"
compare 100000 -late late > "$runs/late.csv"
python3 -B tools/ai_offense.py 100000 "$runs/developed-plain" "$runs/developed" \
  --continuation --group developed > "$runs/developed.csv"
{ cat "$runs/short.csv"
  for group in long duel fog late developed; do tail -n +2 "$runs/$group.csv"; done
} > docs/M016_8A_OFFENSE.csv
cargo test --locked --lib army::offense -- --include-ignored --nocapture
```

The [comparison program](../tools/ai_offense.py) requires matching seat
identity, initial hash and directed treaties, reconciles every attack
against outcomes and rejects recorded captures against protected seats.
The [retained samples](M016_8A_OFFENSE.csv) include passive seats.
`ALL` aggregates computers only, with maxima for quiet ticks and peak
attack CPU. The observer counts a dispatched column as one attack.
`multi` counts columns of two or more soldiers, irrespective of how
many posts supplied them. `available` is the sum of ranks in storage,
excluding the separately held HQ reserve. `vacancies` counts unfilled
soldier places. Land is measured at the endpoint. It includes expansion,
recapture and loss. A new loss of walking access to a depot or removal
of a completed building in the victim's economy on the exact capture
or HQ loss tick is a proxy for immediate disruption. It does not prove
causation. `destroyed` counts ware losses for all reasons. Scout events
measure departures, conversions and newly seen cells. The bow ledger
includes other jobs. Meals count produced food, excluding starting stock.
Planning time is thread CPU in nanoseconds from the instrumented runner.
It includes proposal and dispatch checks for AI scouting. Physical
worker and battle ticks are outside that measurement. Concurrent jobs,
host frequency changes and test hooks limit timing precision.
