# M016.4 follow-up · Tool supply under expansion

31 December 2026 · [Original verification](M016_4_VERIFICATION.md) · [Paired seat results](M016_4_TOOLS.csv)

This records the first revision. See the [one-axe investigation](M016_4_IRON.md) for the subsequent planner changes and reruns.

## Evidence

**Verified original behavior in the reconstructed sources.** In
`game/trans.cpp:1168–1172` and `game/priority.cpp:367–409`, computer
players periodically compare civilian buildings, including sites,
against workers and tools. With positive demand the largest deficit
sets the scale for relative weights. With none, the routine leaves the
old weights in place. `game/buildplan.cpp:221–246` links mines, smelting
and toolmaking. `game/buildings.cpp:847–865` selects the product at
completion. The native lottery already [excludes zero-weight tools](ARCHAEOLOGY.md#m007-food-mines-tools-and-distribution).
The installed German V1.51 data supplies the ordinary matches, startup
inventories, work scripts and controls. There was no DOSBox AI observation.

**Secondary-reference behavior.** Rechecked the [RttR revisions and
licenses](M016_1_RTTR_AI.md#scope-and-evidence). AIJH at `ae98f3f48`
compares inventory and worker needs, then adds preferences for particular
tools (`AIPlayerJH.cpp:2301–2366`). The map library at `62d848d` does
not direct production. [Widelands](M016_1_WIDELANDS_AI.md#evidence-boundary)
at `c5ceba0488` provides a comparison for workplace activity and age.
These GPL-2.0-or-later sources inform the investigation only. Neither
their code nor their inventory rules or strategic weights were imported.

**Observed native behavior before changes.** The baseline was
`f63151fc5bea93b3ee840680691b4dbb8831177f`, including M016.8d.
The [review](../src/logistics/campaign/computer/production.rs) already
tested local hiring, checked a shop's pending output and concentrated
the twelve ordinary weights on a missing tool. The original
[one-bar test](../src/logistics/campaign/tests/production.rs) could
never pay for a second tool.

* A metalworker creates physical cargo with `to_building = true`.
  [Depositing the output](../src/logistics/industry.rs) changes the
  target to a warehouse and keeps that bit. The old review tested for
  the opposite bit. It could also miss the worker carrying the product
  to the flag.
* Zero weights prevent a new batch. They leave the shop eligible for
  [continuous deliveries](M014_CONTINUOUS_SUPPLY.md), including up to
  six iron and six boards. A 240-tick planning interval can also span
  completion, exit, return and another start. A road repair could
  postpone the review altogether.
* A potential project could fail its hiring test before a vacancy ever
  appeared. Counting only empty completed buildings misses that case.
  Conversely an occupied gate, a severed road and a shortage of helpers
  do not justify another tool.

## Planner change

**Intentional engineering deviation.** Use the [existing vacancy index and
economic turn](../src/logistics/campaign/computer/production.rs) before
a road repair can defer construction. A helper and an unreserved tool
must be available at the same depot, or a skilled worker can go directly.
A specialist already assigned, returning or transferring to the district,
a pending output, a tool on its way out of the shop or a load for a local
store can cover the shortage. A waiting shipment does not count as an
equipped worker. Reconsider unmet jobs after delivery. This is conservative
when several jobs need the same tool.

Tool weights apply to the entire player. Review vacancies in flag order
by walking district, choose a staffed shop in a district with demand and
prefer supplied shops, then the lower flag ID. Change weights through
`adjust` and stop other shops through `Manage::Production`. At the first
review after a batch starts, stop further starts and leave its selection
alone. Fourteen 48-tick work passes give the 240-tick review time to do
this. Clearing the weights too early would strand a paid batch. Stopping
new orders cancels unlaunched reservations. Goods already on the road
and in the shop stay physical.

A shop that has just opened can take deliveries before its first review.
On a change in the completed building count the rival planner stops any
new metalworks immediately. The test-only Free Play pilot does the same.
Normal home settings, recipes, industry timing, the tool draw, campaign
permissions, simulation RNG ownership and save layout are unchanged.

The planner can now propose a workplace after its last spare tool has
gone. It checks for a helper, local metalworking capacity or a permitted
and affordable shop with a recruitable metalworker, and enough iron,
boards and stone. The iron calculation includes shop inputs in transit
and paid smelting. Actual vacancies take priority over future crews.

In an intermediate `retool` run, funding each new project independently
spent the entire initial smelt of 16 bars. At 100k there was no working
iron mine, one woodcutter still needed an axe and neither weapon had
been produced. The final review allows for unfilled trades at existing
projects and the cost of pickaxes for missing, permitted iron and coal
mines when there is no available miner. This affects proposals for
additional tool-dependent projects. It creates no physical reservation,
reads no hidden deposits and makes no pickaxes without a job.

An intermediate run of seed 8675309 exposed competition in the other
direction. In `retool` the ninth pickaxe was equipped by 75k. A tenth
job was still waiting at 150k. From 75k to 100k all nine additional
bars went to weapons, then coal ran out. In `lastaxe` the pickaxe
vacancy at 100k cleared by 105k. Both shorter-interval replays matched
their original 100k checksums.

The existing armory review can now yield a delivery to a connected
metalworks that has a board and has actually failed to start for lack
of iron. Both shops must be out of bars with none on the way. As soon
as a bar is assigned to the metalworks the armory follows its usual
kit targets again. The same production switch preserves paid batches
and does not redirect departed goods.

**Replacement mines.** In an intermediate duel seat 0 exhausted its
last coal mine at 282,333. A surveyed replacement was founded at
283,000 and completed at 287,133. Waiting for completion left the
last bar in the armory. An inspection of the 300k save found the
smelter and armory blocked on coal, the metalworks holding six boards
and waiting for iron, and the new mine waiting for a miner. It was
still waiting at 325k. The metalworks could not take a bar back from
another shop.

When all completed local sources of coal or iron have been exhausted,
count the miner on the actual replacement site while it is being
built. Check for an available or returning miner, a usable pickaxe and
incoming supply first. An independent replay from 275k equipped a
thirteenth manufactured pickaxe and produced eight additional coal by
300k. This is the one anticipatory order. A potential site or mineral
sign alone creates no tool demand.

## Controlled workshops

The [synthetic tests](../src/logistics/campaign/tests/tools.rs) start a
passive home and an autonomous rival on a 64 by 48 meadow, seed 1234.
The rival has 100 iron, 100 coal, 160 boards, 60 beer and ample helpers.
Only foundations and initial inventory are scripted. No later grants.
Both builds finish every foundation, with zero tool-blocked vacancies
and 271 land units. This isolates manufacturing from territorial growth.

| Rival at 100k | Tools made / equipped / left, before → after | Iron consumed | Iron left in shops | Swords / shields |
|---|---|---:|---:|---|
| Idle shop | None → none | 0 → 0 | 6 → 0 | 0 / 0 → 0 / 0 |
| Idle shop and armory | None → none | 94 → 100 | 6 → 0 | 47 / 47 → 50 / 50 |
| Two bakeries, farm, storehouse and armory | Rolling pins 2 / 2 / 0 and scythes 1 / 1 / 0 on both | 94 → 94 | 6 → 6 | 45 / 46 → 45 / 46 |
| Same with second shop, one baker and one scythe supplied | Rolling pins 63 / 1 / 62 → 1 / 1 / 0. Scythes 0 / 1 / 0 on both | 100 → 97 | 0 → 3 | 18 / 19 → 48 / 48 |

All omitted tool types are zero. Toolmaking consumed one board per
tool. Construction is separate. The idle shop left all 100 bars and
158 boards at HQ after the two-board foundation. In the last row,
overlapping paid batches had kept the old selection live indefinitely
within this run. The two shops now produce only the missing pin. The
existing specialist staffs the other bakery. Both multi-store scenarios
made 120 loaves on each build. Grain changed from 158 to 154 in the
third row and 155 to 160 in the fourth. The retained buffer in the third
row is a real opportunity cost for the armory. No stock was reclaimed
by moving it instantaneously between buildings.

## Match definitions

The [seat table](M016_4_TOOLS.csv) pairs case, seed, tick and player
and checks equal opening CRCs. Each of the twelve tool columns gives
**produced / equipped / remaining**. Equipped counts items converted
with helpers over the run, excluding existing specialists. Remaining
includes depots, shops, flags, pending outputs and carried goods,
counting reservations once. Iron used counts paid batches, including
unfinished work. Weapons count finished swords and shields. Output
counts all finished products. Ready includes the HQ. Land, active sites
and posts are endpoint counts. Combat and road cuts can affect every
measure.

The new `ready_tool_short` count identifies ready, enabled, unexhausted
workplaces with no worker assigned, a helper in their walking component
and no store in that component able to provide the professional or
convert a helper. This is a snapshot while workers can still be waiting
for a tool delivery. It excludes sites, busy exits, assigned workers and
disconnected buildings without a depot. The older `tools_short` column
in summary.csv also considers sites and compares across the player.

Use the standard installed cases with seed 1234. The low-stock custom
case uses Der Ring with cast 03 on opposing teams. Roman X has a
passive home. Other Free Play home seats use the benchmark pilot.
Three additional Der Ring openings use the solo setup, changing only
initial stock. The planner must find sites and build the entire chain.

* `lastaxe` removes the woodcutters and leaves one axe.
* `depleted` also removes the remaining tools, carpenters, stonemasons,
  miners and armorers. The normal inventory includes metalworkers but
  no founder or finished iron.
* `retool` keeps one crucible in the depleted opening. A helper can
  become a founder and smelt the initial ore and coal.

## Results

There are 13 matched games and 21 automated seats at 100k. Five of
the same games and six seats continued to 300k. All openings match.
The [paired CSV](M016_4_TOOLS.csv) includes all seats, all twelve tools,
coal left, staffed unexhausted mines and exhausted mines. Across both
sets, all 4,108 sampled tool and iron balances, including passive seats,
satisfied opening stock plus production less use and destruction equals
remaining inventory.

### Ordinary play

The original uninstrumented executable and the baseline with extra
counters gave identical summary files for all six ordinary matches.
No baseline player built a metalworks or showed a tool-blocked ready
building at the endpoints. Some ran out of pickaxes. The old hiring
test could then prevent the next quarry or mine proposal entirely.

The revised solo, four-player, alpine, Roman X and low-stock custom
matches kept the same summaries at every sample. In the duel the
revised players finished metalworks at 66,813 and 80,493. Both used
their two initial pickaxes. Only pickaxes were manufactured.

| Duel seat | Revised pickaxes made / equipped / left | Iron used before → after | Swords / shields | Ready | Posts | Land |
|---|---|---:|---|---:|---:|---:|
| 0 at 100k | 3 / 5 / 0 | 10 → 7 | 4 / 5 → 2 / 2 | 52 → 54 | 19 → 20 | 2,285 → 2,433 |
| 1 at 100k | 2 / 3 / 1 | 39 → 37 | 19 / 20 → 17 / 17 | 54 → 56 | 21 → 22 | 2,852 → 2,803 |
| 0 at 300k | 13 / 15 / 0 | 73 → 75 | 36 / 37 → 31 / 31 | 82 → 99 | 41 → 43 | 4,668 → 5,061 |
| 1 at 300k | 5 / 7 / 0 | 91 → 71 | 45 / 46 → 33 / 33 | 52 → 31 | 16 → 7 | 2,369 → 1,520 |

Across the 14 ordinary seats at 100k, finished weapons fell from 442
to 432 and iron used fell from 445 to 440. Ready buildings rose from
723 to 727, boards from 7,794 to 7,795 and meals from 2,754 to 2,759.
At 100k seat 1 had one pickaxe outside the stores and a job still
waiting for it. At 105k it had been equipped. Both sides had equipped
every pickaxe by 300k. The second seat had lost its workshop and
14 of its buildings lacked a freight connection. The two sides of a
war are dependent observations. These outcomes do not establish an
improvement in combat strength.

The full revised match diverged from the 275k checkpoint experiment.
Seat 0 had already replaced an iron mine, exhausted its last coal mine
at 282,189, and finished with 12 exhausted mines, no open site, no
coal and no iron. Its last two mines ran dry at 299,277 and 299,709.
It had no remaining tool-blocked workplace. A further 25k produced
174 boards and 64 meals but no more iron, weapons or land. Supplying
an established site does not guarantee a new surveyed, affordable mine
will follow.

### One starting axe

At 25k on seed 1234 the old shop had made six axes, two had been
equipped including the opening axe and five remained. The revised
shop made one, two had been equipped and none remained. Some of the
old surplus was useful later. By 100k both sides had equipped six
axes. The revised economy had made five axes and a pickaxe. By 300k
it had made two more pickaxes. All eight manufactured tools had been
equipped. Neither version had a tool-blocked ready job at either endpoint.

| `lastaxe` | 100k before | 100k after | 300k before | 300k after |
|---|---:|---:|---:|---:|
| Iron made / used / left | 46 / 40 / 6 | 42 / 39 / 3 | 154 / 148 / 6 | 124 / 115 / 9 |
| Swords / shields | 16 / 17 | 16 / 16 | 71 / 71 | 53 / 54 |
| Boards / meals | 575 / 279 | 493 / 239 | 1,863 / 941 | 1,523 / 707 |
| Ready buildings / posts | 57 / 25 | 59 / 26 | 107 / 64 | 102 / 57 |
| Land | 3,000 | 2,904 | 7,073 | 5,764 |

This is a regression in aggregate output and territory on this seed.
Only two additional tools were made by 300k. The revised economy also
smelted 30 fewer bars. In the final 25k it produced 129 boards and
51 meals, gained 159 land and finished no more weapons. The baseline
also made no more weapons in that interval.

### No crucible or founder

Both `depleted` runs remained at 22 ready buildings, 11 posts and
1,456 land at 100k and 300k. Each lacked a saw, axe, pickaxe,
rod, rolling pin and scythe for a sawmill, woodcutter, quarry,
fishery, bakery and farm respectively. No tools, iron, weapons,
boards or meals were produced. Starting ore and coal cannot supply
the missing crucible without an initial founder, iron or external supply.

### One crucible and no other starting tools

In the matched seed 1234 opening the old and new planners both built
and ran a metalworks. The old economy made four rods for one fisher
and two scythes for one farmer, then failed to establish mining.
The new economy completed its smelter at tick 4,029, metalworks at
12,045, coal mine at 38,541 and iron mine at 43,581. The first 16 ore
and 16 coal no longer set an upper bound on smelting in this run.

| `retool` | 100k before | 100k after | 300k before | 300k after |
|---|---:|---:|---:|---:|
| Tools made / equipped / left | 13 / 10 / 4 | 22 / 23 / 0 | 13 / 10 / 4 | 22 / 23 / 0 |
| Iron made / used / left | 16 / 13 / 3 | 48 / 47 / 1 | 16 / 13 / 3 | 50 / 50 / 0 |
| Tool-blocked ready buildings | 0 | 0 | 0 | 0 |
| Swords / shields | 0 / 0 | 12 / 12 | 0 / 0 | 14 / 14 |
| Boards / meals | 255 / 156 | 499 / 180 | 811 / 330 | 1,834 / 549 |
| Deliveries | 1,683 | 3,061 | 4,106 | 9,614 |
| Ready buildings / posts | 51 / 34 | 62 / 30 | 55 / 38 | 78 / 46 |
| Land | 3,848 | 3,047 | 4,280 | 4,700 |

At 100k the revised economy had made and equipped six axes, three saws,
seven pickaxes, one hammer, one additional crucible, one rod, two
scythes and one rolling pin. It also equipped the opening crucible.
One more bar had been paid for than the count of finished tools and
weapons. All 50 bars were reflected in finished output by 300k.

Territorial expansion was slower at 100k and ahead by 300k. The
position stopped expanding by 200k. The iron, coal and gold mines
reported exhaustion at 97,149, 105,789 and 145,965 respectively.
At 300k, 15 ore remained with no coal, iron or active mine. There
were no more weapons in the last 25k. During that interval the
economy still produced 148 boards and 55 meals, against 69 and 22
previously. A zero vacancy count alone cannot show whether a proposed
mine was ever built or whether the economy can keep expanding.

### Additional seeds at 100k

| Opening and seed | Tools made before → after | Iron used | Swords / shields | Boards | Ready | Land |
|---|---:|---:|---|---:|---:|---:|
| `retool` 42 | 11 → 26 | 11 → 51 | 0 / 0 → 12 / 12 | 262 → 550 | 49 → 63 | 3,383 → 2,878 |
| `retool` 8675309 | 7 → 24 | 7 → 33 | 0 / 0 → 4 / 4 | 147 → 575 | 46 → 56 | 3,660 → 2,706 |
| `lastaxe` 42 | 3 → 7 | 62 → 47 | 29 / 29 → 20 / 20 | 464 → 539 | 59 → 57 | 2,777 → 2,576 |
| `lastaxe` 8675309 | 2 → 9 | 57 → 61 | 27 / 28 → 25 / 26 | 387 → 590 | 54 → 64 | 3,134 → 2,775 |

All newly made tools in these four revised seats had been equipped
at 100k. In `lastaxe` seed 8675309 one more job still needed a pickaxe.
By 105k one further pickaxe had been made and equipped and the vacancy
had cleared. In `retool` on that seed the tenth pickaxe was equipped
by 75k. Both `lastaxe` seats used more tools and made fewer weapons.
Seed 42 also smelted 14 fewer bars. Tool demand is one use of iron.
Construction order, the timing of mining and later RNG draws can
also change the comparison. Neither opening guarantees a larger
army or an earlier frontier.

## Reproduction

Use a private working directory outside the repository. For the before
build, use a disposable source export of `f63151f` with just the extra
`resources.csv` observations and three inventory cases from
[report.rs](../src/logistics/campaign/evaluation/report.rs) and
[tournament.rs](../src/logistics/campaign/evaluation/tournament.rs).
Keep the original pilot step and planner. To measure the old synthetic
runs, include the same district fixtures and record the counters before
the new expectations. Run the following in each source tree with
`side=before` or `side=after` and the same absolute `runs` directory.
The tournament creates each leaf directory. Use a fresh directory for
a repeat.

```sh
export S2_DATA="$HOME/Games/siedler2"
export S2_AI_INTERVAL=25000 S2_AI_CHECKPOINT=50000 S2_AI_SEEDS=1234
mkdir -p "$runs/$side"
run_tools_match() {
    S2_AI_DIR="$runs/$side/$1" S2_AI_CASES="$2" S2_AI_TICKS="$3" \
      cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
}
run_tools_match long solo,duel 300000
run_tools_match battle ffa,alpine,roman10 100000
S2_AI_STOCK=low S2_AI_CAST=03 S2_AI_TEAMS=AB run_tools_match low custom 100000
run_tools_match stress depleted,lastaxe 300000
run_tools_match initial retool 300000
S2_AI_SEEDS=42,8675309 run_tools_match variants lastaxe,retool 100000
```

From the revised tree, compare the two sets and run the focused checks.

```sh
python3 -B tools/ai_tools.py "$runs/before" "$runs/after" > "$runs/tools.csv"
cargo test --locked --lib one_batch_per_missing_tool
cargo test --release --locked --lib tool_soak -- --ignored --nocapture
cargo test --release --locked --lib retooling_supplies_its_own_miners -- --ignored
```

Each checkpoint round-trips the native save and checks equality before
continuing. For independent continuation, set `S2_AI_CHECKPOINT=0`,
`S2_AI_CASES=lastaxe`, `S2_AI_TICKS=300000` and a fresh `S2_AI_DIR`
outside the paired folders. Run once from the opening and once with
`S2_AI_RESUME="$runs/after/stress"`. Compare CRCs at each common tick.
The benchmark envelope also stores the test pilot and measurements.
Keep these files private.

For the short-interval checks resume `variants` with seed 8675309 and
`lastaxe,retool` to 110k, and `long` with seed 1234 and `duel` to
325k. Set `S2_AI_INTERVAL=5000` and leave checkpoint writing off.
At 105k check `Pickaxe` in `resources.csv` for equipment and remaining
vacancies. To check a replacement in the paired table, this assertion
uses the observed 300k duel on the installed map.

```sh
python3 -B - "$runs/tools.csv" <<'PY'
import csv, sys
with open(sys.argv[1], newline='') as stream:
    data = list(csv.DictReader(stream))
seat = next(row for row in data if (row['case'], row['seed'], row['player'],
    row['tick'], row['build']) == ('duel', '1234', '0', '300000', 'after'))
made, equipped, left = map(int, seat['Pickaxe'].split('/'))
assert made > 0 and equipped == made + 2 and left == 0
assert seat['ready_tool_short'] == '0' and int(seat['swords']) and int(seat['shields'])
PY
```

## Verification

* Ran `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `cargo test --locked --no-fail-fast`. All passed, with 599 tests
  passing and 217 ignored in the default suite. The targeted checks
  include a home priorities comparison and a save taken with an active
  batch followed by 4,000 ticks of identical continuation.
* Ran `cargo build --release --locked` and `target/release/coloniae --inspect 33 38`
  with German Gold. Confirmed MISS200.WLD at (33,38). The [silent
  Roman I smoke test](TESTING.md#native-smoke-test) under isolated
  Xvfb and XDG directories saved and restored paused tick 25, CRC32
  `0f052d53`, and exited normally. No player controls or assets changed.
* With German Gold and TimGM6mb,
  `cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture`
  passed 816 tests, including the four 100k shop trials and the three
  100k smelting openings. Optional historical save variables were unset.
  Their fixture-specific paths can return early. This does not resolve
  the [separate historical failures](M016_8A_VERIFICATION.md#separate-historical-failures).
  There was no manual campaign playthrough.
* Ran `cargo run --release --locked --example baseline` and the
  corresponding `routing` example. The 1,163,520 clock-only steps
  had a median batch mean of 9.67 ns per step. On grid-v1 seed 6190878
  with 2,304 flags and 4,464 roads the 256 walking and 256 freight
  queries averaged 45,261 and 128,392 ns respectively. These do not
  measure AI speed.
* The `lastaxe` seed 1234 uninterrupted run and the round-trip run
  matched all 13 summary samples through 300k. An independent resume
  from 50k matched all 11 shared samples, including building and
  resource rows. The revised runner also loaded an old 50k checkpoint
  with the same CRC32 `8c11048b` and continued to 100k. Different
  strategies can change later decisions and RNG consumption.
* The original runner SHA-256 was
  `4ecb4440ba66c5d33789a6c01587ead672e04f0228172324b6d1b4280cf31d3f`.
  The before set used a release runner with observation changes for
  ordinary matches, `lastaxe` and `depleted` on seed 1234. The baseline
  `retool` and additional seeds used the same original planner in a
  debug test build. The revised set used a release runner for every
  paired seat. No CPU comparison uses these mixed builds.
* The revised runner SHA-256 was
  `6cfda5d6c2140468d3981c838244336b35582b1df941e14b687bd19fbca4c931`
  and the release executable was
  `3f8cc646a57118f0c61d3962857e71e1491542139e8f9cbf5b5b48700331151f`.
  Regeneration matched the published table byte for byte. The pairer
  rejected both a changed opening CRC and a deliberately unbalanced
  axe count in disposable copies. Only aggregate observations are
  included. All snapshots, saves, raw traces and game data stayed
  outside the repository.
