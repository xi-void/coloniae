# M016.2 · Construction and expansion

29 December 2026 · Starting revision `dbb1788` · [Acceptance criteria](MILESTONES.md#m0162--roman-x-quarry-placement) · [M016.1 baseline](M016_1_AI_BENCHMARKS.md)

**Roman X passed.** With the corrected barriers, seed 1234 and a passive
human, player 1's first quarry supplied **68 newly cut stones** by tick
100,000. The starting revision produced none. The planner has no chapter,
coordinate, seed or deadline exceptions. The optional M017 work is paused.

## From a legal plot to a delivered stone

The [earlier replay](CAMPAIGN_BARRIERS.md#observed-native-expansion)
identified a legal site ten steps from the nearest stone. The worker
searches only eight rings. A fresh run at the starting revision reproduced
the order at (55, 67) on tick 7,681, exhausted all 120 starting stone by
50k and ended with three uncovered bills. This is the corrected-barrier
comparison. Roman X was outside the original 16-case M016.1 tournament.

The [installed regression](../src/logistics/campaign/evaluation/tournament.rs)
inspects the first foundation while unfinished. It checks building and gate
ownership, a same-continent outcrop within eight rings, visibility from
player 1's occupied origins and a real walk from the flag to one of the
worker's first two choices. During play the ordinary worker still picks,
walks, cuts and hauls. Test-only records pair `stone_cut` at cargo creation
with `stone_received` at `Logistics::receive` by player, source position
and persistent ware ID. Each receipt must follow its cut. A decline in
inventory, a reservation from a warehouse, completion of a building or
a delivery of some other ware cannot pass this check.

Player 1 ordered the new quarry at **(58, 59)** on tick 9,361. The
six-step road and foundation led to completion at 10,605. The first
stone, ware 76, was cut at 11,081 and received at 11,416. Ware 1,033
closed the sequence at 59,382 and 59,793. All 68 cuts had matching
receipts. At 50k the settlement held 65 stone. By 100k it had used
186 of 188 available, with two left in store. The quarry was exhausted.

| Roman X at 100k | Player 1 before | Player 1 now | Player 2 before | Player 2 now |
|---|---:|---:|---:|---:|
| Completed buildings including HQ | 44 | 72 | 43 | 47 |
| Unfinished sites | 3 | 3 | 0 | 0 |
| Posts | 33 | 61 | 32 | 36 |
| Owned land | 3,049 | 3,117 | 1,980 | 2,345 |
| Uncovered stone bills | 3 | 0 | 0 | 0 |
| Boards made | 204 | 237 | 233 | 252 |
| All units produced | 907 | 1,240 | 1,036 | 941 |
| Deliveries | 1,211 | 1,748 | 1,312 | 1,144 |
| Mean review CPU, ms | 0.516 | 0.945 | 1.077 | 0.738 |
| Maximum review CPU, ms | 13.487 | 4.561 | 9.099 | 5.471 |

The additional 28 posts for player 1 yielded only 68 extra cells over
the old outcome. Mean delivery time rose from 468 to 980 ticks and the
settlement recorded 1,321 failed supply attempts. Player 2 expanded
but made fewer goods. These results leave room for better spacing and
delivery planning. Player 1's initial 4,800-tick quiet interval ended
at 5,133, compared with 5,085 before.

Across both computers the replay checked **97 new military foundations**
against both active circles. None entered a circle. Nine civilian orders
were inside. Authored placements and reconnections are separate. The
directed protections 1→0, 1→2 and 2→1 held every tick.

An independent pass over the tournament's `found_*` records checked
Roman I–V on all three seeds, VI and X on 1234. For each installed
RTX, take the first ten nonempty barriers in script order and test the
building's squared raw coordinate distance against the squared radius.
Across the 100k runs, **0 of 824** military orders entered any active
circle. Of 241 civilian orders, 16 were inside, seven in VI and nine
in X. No test used the gate in place of its building.

## Decisions and limits

* The [controller](../src/logistics/campaign/computer.rs) keeps the
  existing review cadence, three unfinished projects and timber opening.
  It discounts free depot stock by outstanding bills after accounting
  for reservations, material already delivered and loads on the way.
  A blocked proposal yields to another permitted kind in the same review.
  A barracks is a stone-free expansion option under the ordinary rules.
  No foundation spends or creates the supplies it predicts.
* The [district sample](../src/logistics/campaign/computer/siting.rs)
  uses an HQ or staffed post and its current sight radius. A surviving
  warehouse alone gives no new vision. Previously explored ground outside
  the current sample is deliberately omitted. The planner receives
  the settlement and network. The same permission check that guards
  ordinary construction filters its projects. It receives no mission
  roster and does not consult the human exploration set, enemy stock,
  underground resource plane or remaining fish for these decisions.
* Rank stone quantity, mature timber, planting space or visible water
  by distance within the workplace radius. Favor level sites, short
  distances to the center and smaller sufficient footprints. Foresters
  give extra weight to ground within reach of existing woodcutters.
  On a trial map, check the gate, connecting road, last usable farm plot
  and a visible walk with the new obstacles in place. Use the same
  worker search, allowing a closed destination. No speculative RNG draw.
* Expansion values unowned, walkable terrain and nearby surface sources
  inside the post's possible spread. Spread uses direct, staggered hex
  distance. Work journeys can wrap. The [Gold barrier](CAMPAIGN_BARRIERS.md)
  remains a separate strict circle in raw coordinates. The estimate
  cannot promise a win against a competing claim. The simulation requires
  a soldier to actually arrive before the post contributes territory.
* The planner tries at most two isolated entrances, then 16 new site
  and road trials, up to four per kind. Lower-ranked sites rotate across
  visits. One trial is left for each later kind. A road probe starts
  at the proposed gate and visits at most 512 queue entries. It checks
  each edge in the direction a road builder will take, stopping at a
  depot-connected junction. A missed connection remains eligible at a
  later review. An earlier multi-source probe spent its allowance near
  distant junctions. Both Roman X rivals stalled at 33 buildings despite
  available supplies. Reversing the probe removed that bottleneck.

The [archaeology](ARCHAEOLOGY.md#m0162--construction-and-surface-stone--29-december-2026)
distinguishes Gold mechanics from native strategy. Construction, worker
dispatch, production, road edits, combat, diplomacy, save payloads and
the 8 Hz simulation retain their shared rules. This change adds no
replacement for an exhausted producer, autonomous survey, cut-network
planner, capacity policy or military targeting policy. In particular,
the [existing free-game attack intelligence](M016_1_CURRENT_AI_AUDIT.md#fairness-conclusion)
remains a separate issue. The hidden-input evidence here covers placement.

## Controls

[Fixture tests](../src/logistics/campaign/tests/siting.rs) use independent
synthetic ground and ordinary validators.

| Condition | Required result |
|---|---|
| Stone across a continent boundary or surrounded by impassable objects | Skip quarry, found a well and one road in the same review. No extra flag, draft or stock change |
| Sawmill already promised two of three stones | Skip the unaffordable guardhouse. Found a barracks only when permitted |
| Pass with one initial large plot, small post site and meadow across the pass | Keep the large plot usable, deliver a soldier, gain territory and open a second legal farm site |
| Hidden enemy HQ moved, stocks and ranks changed, underground resources changed and outcrop added just beyond sight | Identical three foundations and full road node sequences |
| [Barrier controls](../src/logistics/campaign/tests/barriers.rs) | Reject all four military kinds in a barrier, including wrapped aliases. Preserve legal industry, human orders, scripted starts, open edges and building versus flag checks |

On the installed-script `rich` control, the sawmill processed **56, 56
and 55 fresh boards** respectively by 25k on seeds 1234, 42 and 8675309.
These are `fresh_sawn` counts tracking harvested logs, distinct from
total board production.

## M016.1 comparison

The [per-seat results](M016_2_RESULTS.csv) use the
[M016.1 schema](M016_1_AI_BASELINE.csv). Pair by case, seed, tick and
player. Each checkpoint covers 16 cases × three seeds, 93 automated
seats and 15 passive campaign controls. The following totals include
all automated seats, including losses. Roman VI and X on seed 1234 are
additional checks, excluded from these totals. The historical baseline
predates the barrier correction. Use the same-revision comparison above
to isolate Roman X.

| Metric | M016.1 at 25k | M016.2 at 25k | M016.1 at 100k | M016.2 at 100k |
|---|---:|---:|---:|---:|
| Seats sawing fresh timber | 93 | 93 | 93 | 93 |
| Seats with sustained meals | 69 | 80 | 69 | 85 |
| Seats ever gaining land | 93 | 90 | 93 | 90 |
| Ready buildings | 2,226 | 2,189 | 2,924 | 3,478 |
| Posts | 1,217 | 1,205 | 1,992 | 2,551 |
| Owned land | 101,938 | 105,945 | 136,417 | 162,722 |
| Output | 22,643 | 24,500 | 94,483 | 107,557 |
| Boards | 5,879 | 5,837 | 23,754 | 23,726 |
| Meals | 1,738 | 2,296 | 7,784 | 12,975 |
| Deliveries | 39,214 | 39,913 | 129,490 | 146,916 |
| Sites short of stone | 18 | 0 | 140 | 3 |
| Sites short of boards | 0 | 0 | 11 | 3 |
| Disconnected buildings | 88 | 9 | 207 | 299 |
| Conventional attacks | 458 | 115 | 776 | 863 |
| Stalled seats | 0 | 0 | 8 | 7 |
| Defeated seats | 0 | 0 | 3 | 0 |

By 100k, 69 seats improved output and 24 produced less. Land increased
for 65 and fell for 28. The three `cramped` starts have water from
ring six. The HQ already covers the useful terrain. They placed no
posts and made 3,154 units together, previously 2,868. On `rich`,
aggregate output fell from 3,794 to 3,642 despite 68 more posts. On
`scarce`, 2,350 fell to 2,315. More expansion can consume labor and
lengthen supply lines. The two truly separate islands recorded zero
attacks. All paired outgoing alliance masks matched. Placement affects
when opponents meet even with the same military policy.

### Failures at 100k

The [observer](M016_1_AI_BENCHMARKS.md) marks a stall after 4,800 ticks
without a material output, donkey or completion. None of these seven
recovered before the endpoint. All remained alive.

| Case | Seed | Player | First stall | Depots left | Disconnected buildings |
|---|---:|---:|---:|---:|---:|
| ffa | 1234 | 3 | 75,171 | 0 | 16 |
| ffa | 42 | 1 | 97,725 | 0 | 35 |
| ffa | 42 | 3 | 64,349 | 0 | 9 |
| ffa | 8675309 | 3 | 62,406 | 0 | 9 |
| teams | 1234 | 3 | 69,693 | 1 | 20 |
| teams | 42 | 3 | 60,170 | 0 | 10 |
| teams | 8675309 | 3 | 59,587 | 0 | 5 |

All three remaining stone and board shortfalls coincided with lost
depots. They occurred for player 1 on seed 42 in `ffa` and `teams`
and player 3 on `ffa` seed 8675309. The number of seats with any
disconnection fell from 37 to 36, but more buildings were affected.
Failed supply attempts fell from 60,048 to 34,046. Network recovery
remains open. The passive homes on Roman I–V, VI and X all registered
the expected quiet signal. Outside the table, Roman X player 1
recovered after the opening delay. Neither additional chapter lost
an automated seat.

## Work accounting

The tournament appends `planner_visits` and `peak_planner_visits` to
the build rows of `performance.csv`. The peak is per due review. One
color slot can plan on a tick. Count observation and site rings, score
pairs, ranked validation attempts, trial catchments, worker queue pops
and road queue pops. The conservative bound asserted on measured
decisions is **1,897,738**. It follows from 630 observation cells, 270
site visits, at most 11 kinds × 270 plots × (630 targets + one check),
16 × (216 field cells + 631 walk nodes), and 18 × 512 road nodes.
This overcounts incompatible cases. It bounds spatial searches, not
every instruction. Local settlement enumeration, live validators, graph
index construction, sorting, clones and edits contribute to review CPU.
The old `nodes` column also includes attack searches. Do not equate it
to the new visit counter.

The [host measurements](M016_2_PERFORMANCE.csv) cover the same seats
as the results. Sum thread CPU once per seat at 100k, weighted by calls
for the means. The [earlier measurements](M016_1_AI_PERFORMANCE.csv)
use the same decision scopes, without the new visit counters.

| Construction at 100k | M016.1 | M016.2 |
|---|---:|---:|
| Due reviews | 36,919 | 37,779 |
| Total thread CPU | 116.484 s | 32.046 s |
| Mean review | 3.155 ms | 0.848 ms |
| Maximum review | 208.200 ms | 26.922 ms |

The 33,187,757 visits peaked at **61,813** in a single review on
`scarce`, seed 1234. The costliest review occurred on `teams`, seed
8675309, player 1. Combined path visits including combat dropped from
93.18 million to 52.57 million. On the former worst case, `ffa` seed
1234 player 2, they fell from 34,391,606 to 2,361,575. Both runs ended
with 74 ready buildings, but the new seat held 3,515 cells against 4,881
previously. Different outcomes and the new walk checks confound direct
algorithm comparisons.

The instrumented process high water reached 18,740 KiB. The slowest
100k match averaged 2,542 ticks per wall second, with a worst step
of 607 ms. One attack check used 222 ms of thread CPU. Construction
limits do not bound combat. The observer, desktop load and concurrent
compilation affect these measurements.

On the X270 (i5-6300U), the release
[`campaign` example](../examples/campaign.rs) ran Roman X to 100k in
before, after, after, before order without the decision observer. Both
runs of each version reproduced its final counts. Player 1 went from
43 to 71 completed buildings excluding HQ and from 96 to 156 active
workers. Player 2 went from 42 to 46 completed buildings. No scripted
site was rejected.

| Roman X, two runs per version | Starting revision | M016.2 |
|---|---:|---:|
| Process user CPU, seconds | 4.61–4.75 | 5.37–5.45 |
| Elapsed inside example, seconds | 6.91–7.15 | 7.76–8.28 |
| Median step, μs | 24.3–25.1 | 27.8–28.1 |
| 95th percentile step, μs | 137.7–142.6 | 153.1–160.0 |

Compilation and other tests ran concurrently. Repeating the same four
runs after both had stopped gave **2.85–3.02 s of user CPU before and
3.45–3.52 s after**. Elapsed times were 2.88–3.07 s and 3.51–3.58 s,
respectively. Step p95 rose from 68.5–72.3 μs to 81.5–83.9 μs.
This comparison includes economic work and the larger population.
These timings do not establish frame costs or a worst-case simulation
budget.

## Save and replay checks

The same serialized `reconsider` and `attempts` values determine timing
and rotation. No new state needs migration. A pre-change Roman X v8
checkpoint at 25,000 (payload CRC32 `44eb8616`) retained the old quarry.
The benchmark loaded that checkpoint and advanced to 30k. New Roman X
runs matched through 100k with and without a 25k native save, including
typed equality on restoration. A fresh process resumed the saved run
and matched the remainder. All four non-timing CSVs compared byte for
byte. The final state plus pilot CRC32 changed from `38095912` to
`c3226f00` across the strategy change.

The native release loaded the pre-change v8 save on private X11,
advanced at 16×, saved at 25,978, loaded that save and saved again at
tick 26,867. A new Roman X session at 640 × 480 with audio disabled
acknowledged the diary, saved at tick 49 with F2,
loaded with F1, saved again at tick 80 and exited at tick 96.

### Regression maintenance

* On the untouched revision the Free Play tournament home pilot placed
  a guardhouse at 25,000 on `ffa`, seed 1234. Its derived occupancy
  revision still read 86 before save and 89 on rebind. The test pilot
  now publishes the same occupancy update as a normal rival after its turn.
  The native save and equality check remain unchanged. The new `ffa`
  25k checkpoint passed and its four non-timing CSVs matched the
  uninterrupted 25k run and the prefix of the 100k run.
* The four-player Der Ring loss regression no longer saw a demolition by
  tick 30,000. With the original seed 1234 and roster the first loss
  occurred at **78,623**. The test observes up to 100k and retains the
  real loss, v9 payload, concurrent armies and 4,000-tick continuation
  requirements. A release probe observed 14 simultaneous armies at peak.
* The private Roman II and IV replays passed with their previous exact
  outcomes on the starting revision. Different settlements can change
  the order of ordinary gameplay RNG draws. No combat code or replay
  command was changed. In Roman II the six-soldier opening still captured
  at +558 and took the HQ at +883. The second capture moved from +1,629
  to +1,645. Check immediately before and at the new capture, retaining
  the earlier save points.
* Roman IV still delivered, consumed and resolved 31 stones in 5,000
  ticks. The new trace killed 20 privates and one private first class,
  destroyed two posts, retired workers 282 and 390, and scattered ten
  misses over five debris sites. The previous trace killed 16 and
  destroyed one post. Keep per-impact ranks, ammunition, identity,
  population and reload checks. A second pair of saves brackets the
  destruction at 116,706. The former flag strike at 115,698 is now a
  direct hit. A separate controlled shot tests a foreign flag before
  and after impact, including absence of debris and casualties.
  The shot above the pennant at (89, 33) now lands at 114,834, previously
  113,682. The airborne restore test follows the same path and checks
  the same substeps, landing and sprite. Only its test times changed.

## Reproduction

Use the [README installation](../README.md#verify) and private output
directories. The [tournament guide](M016_1_AI_BENCHMARKS.md) defines
the fixtures, passive campaign home, Free Play pilot and counters.

```sh
export S2_DATA="$HOME/Games/siedler2"
cargo test --locked --lib tests::siting
cargo test --release --locked --lib computer_barriers -- --include-ignored
cargo test --release --locked --lib roman_x_first_quarry -- --ignored --nocapture
cargo test --release --locked --lib workable_timber_control -- --ignored --nocapture
runs=$(mktemp -d)
export S2_AI_CASES=roman10 S2_AI_SEEDS=1234 S2_AI_TICKS=100000 S2_AI_INTERVAL=25000
run_tournament() {
    cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
}
S2_AI_DIR="$runs/straight" run_tournament
S2_AI_DIR="$runs/split" S2_AI_CHECKPOINT=25000 run_tournament
S2_AI_DIR="$runs/resume" S2_AI_RESUME="$runs/split" run_tournament
for f in summary decisions resources buildings; do
    cmp "$runs/straight/$f.csv" "$runs/split/$f.csv"
    awk -F, -v f="$f" 'NR==1 || $3>25000 || ($3==25000 && f!="decisions")' \
        "$runs/straight/$f.csv" | cmp - "$runs/resume/$f.csv"
done
S2_AI_CASES=rich,scarce,cramped,granite,archipelago S2_AI_SEEDS=1234,42,8675309 \
    S2_AI_DIR="$runs/controls" run_tournament
S2_AI_CASES=roman1,roman2,roman3,roman4,roman5,solo,duel,ffa,teams,islands,alpine \
    S2_AI_TICKS=25000 S2_AI_SEEDS=1234,42,8675309 S2_AI_DIR="$runs/opening" run_tournament
S2_AI_CASES=roman6,duel S2_AI_DIR="$runs/barriers" run_tournament
S2_AI_CASES=ffa S2_AI_DIR="$runs/ffa" run_tournament
S2_AI_CASES=roman1,roman2,roman3,roman4,roman5,solo,teams,islands,alpine \
    S2_AI_DIR="$runs/long" run_tournament
S2_AI_CASES=roman1,roman2,roman3,roman4,roman5,solo,duel,teams,islands,alpine,ffa \
    S2_AI_SEEDS=42,8675309 S2_AI_DIR="$runs/remaining" run_tournament
S2_AI_CASES=ffa S2_AI_TICKS=25000 S2_AI_CHECKPOINT=25000 \
    S2_AI_DIR="$runs/ffacheck" run_tournament
python3 tools/ai_compare.py docs/M016_1_AI_BASELINE.csv docs/M016_2_RESULTS.csv \
    --columns allies,first_timber,ready,land,posts,output,deliveries,stone_short,defeated,quiet_ticks \
    > "$runs/paired.csv"
S2_SESSION=10 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign
```

## Verification environment

Debian Linux x86_64, Rust 1.100.1, German Gold data, English comparison
installation and the local SC-55 bank. Test and development profiles used
no debug symbols and disabled incremental builds. No changes were made
to Cargo profiles or dependencies. The release executable is local at
`target/release/settlers2-rs`. For manual testing, start a fresh chapter
with `./target/release/settlers2-rs --campaign 10` from the project root.
The scripted benchmark leaves home passive apart from diary acknowledgments.

* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `cargo test --locked` passed. The normal run passed 505 tests with
  197 ignored.
* `cargo test --release --locked -- --include-ignored --nocapture`
  reported **702 passed**, zero failed. This includes 612 library,
  58 application, 31 installation and one routing test. The complete
  run includes the three private replay tests after their expectation
  updates and the new flag test. An additional Roman X run with the
  final test executable matched all four non-timing CSVs again.
* All 31 standalone [README verification](../README.md#verify) and
  follow-up commands passed. They included clock, routing, replay,
  viewport, delivery, timber, economy, maritime and freight soaks,
  campaign starts, 100k Free Play and Roman II and X sessions, motion,
  frame cost, movement profiling, continuous construction, Roman IV
  waterway, input and siege checks. The frame matrices, rendering
  profile and OpenGL readback used Xvfb with software GL. The 100k
  maritime replay checked 21 restores.
* The installed runs used isolated copies of the defeat, occupation,
  stranded, seafaring, expedition, service, waterway, input and siege
  fixtures. The optional soldier, dispatch, four-port trade, five-port
  archipelago and direct-service private saves were unavailable. Counts
  for environment-gated tests can include early returns.
* `cargo build --release` passed. Executable SHA-256
  `4a46d8ef112ea0b64dffd4c30aee63f163244d47ee21c2ece936f855e215fabb`.
  Native smoke checks used the same binary with
  `--windowed --resolution 640x480 --silent` on a private Xvfb display with isolated
  save slots. The timed benchmark, automated input and native smoke run
  leave full interactive campaign playtesting open.
* SHA-256 checks matched all 31 files in the German save directory
  and 20 native saves before and after the runs. Only independently
  written Rust, documentation and derived benchmark measurements are
  in the change. The installation, private checkpoints and executable
  remain outside the source diff.
