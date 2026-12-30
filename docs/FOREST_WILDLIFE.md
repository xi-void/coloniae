# Forest wildlife playtest

The `forest-wildlife` Cargo feature lets a planted grove supply a hunter
as it matures. Try it in a separate save slot. Place a hunter near a
forest edge, connect the road and let a forester fill nearby clearings.
Press **V** to speed up play. Watch for returning hunters, new animals
and food reaching the HQ. Then cut back the grove and see how it recovers.

Run from the checkout with your installation path.

```sh
cargo run --release --locked --features forest-wildlife -- --data "$HOME/Games/siedler2"
```

Return to the normal rules with `cargo run --release --locked -- --data "$HOME/Games/siedler2"`.
Both commands build the same executable path. The feature is a build choice
and is absent from native saves. Use the same choice to resume a test or
replay it. Extra animals change subsequent gameplay RNG draws.

Version 3 prints `coloniae: forest-wildlife v3 enabled` on stderr at
startup, including with `--version`. You can resume an existing game.
To reproduce an earlier run exactly, keep its executable and rules.

## Version 3 playtest

The target is for a mature forest with a forester and two hunters to
deliver more meals per production worker than a farm, mill, well and
bakery. Compare actual HQ receipts. A single hunter already delivered
137 ham in 100,000 ticks at three different tree densities in v2.

The feature counts mature trees in each 16×16 block. A visit can add
one animal if a free tree is available. The limit stops births locally.
It does not cap animals walking in from a neighbouring block.

| Mature trees | Local prey before birth | Interval in game seconds | Local birth limit |
| --- | --- | ---: | ---: |
| 0–31 | — | — | 0 |
| 32–64 | 0–1 | 128 | 2 |
| 65–127 | 0–2 | 32 | 6 |
| 65–127 | 3–5 | 64 | 6 |
| 128–256 | 0–7 | 32 | 8 |

At 4× an eligible dense wood gets a chance every eight real seconds.
The scan keeps its phase when a tree matures or an animal leaves.
A hunter now skips claimed prey before choosing the first eligible
target in the usual search order. The hunt itself takes as long as
before. The default build still checks blocks with at least 65 mature
trees once per 256 seconds and stops at four prey.

Trees count at their current growth stage, regardless of who planted
them. A grove on a boundary contributes to each block separately. The
playtest places the animal at the first mature tree free of animals and
local work claims. Ducks and polar bears do not count as prey. No hunter
is needed for births. Cutting wood never removes existing animals.
Roaming can bring animals in or let new ones appear after others leave.

The [original population thresholds](M008_BUILDINGS.md) and
[later scheduling evidence](ARCHAEOLOGY.md#production-and-wildlife)
inform the default. The lower threshold and extra visits are experimental.
The existing 8-bit cursor advances once each second. Eight offsets
spaced 32 positions apart allow two, four or eight visits per
256-second sweep. This costs at most eight block checks each second.
The save layout is unchanged. Only an admitted birth draws a species.

## Reproducible comparison

Run both commands from a patched checkout.

```sh
cargo test --release --locked --lib forest_yield -- --ignored --nocapture
cargo test --release --locked --lib --features forest-wildlife forest_yield -- --ignored --nocapture
```

### Food comparison

The release benchmark uses the same 64×64 meadow for both economies.
Run just `forest_food_yield` to use the original synthetic speeds and
short work scripts without an installation. The broader filter below
also runs `forest_food_installed`, which reads German Gold movement
rates, priorities, animal rules and work scripts. Both keep the same
synthetic terrain and starting inventory. These are native comparisons,
not DOS measurements or samples of complete campaign maps.

```sh
export S2_DATA="$HOME/Games/siedler2"
cargo test --release --locked --lib forest_food_ -- --ignored --nocapture --test-threads=1
cargo test --release --locked --lib --features forest-wildlife forest_food_ -- --ignored --nocapture --test-threads=1
```

Each pair uses the same seed (1234, 17, 2026, 65537, `0x12345678` or
`0xcafe2040`), water source, two builders, 24 helpers, four three-step
roads and founding tick at each shared site. Both start with 24 boards,
12 stones, the required specialists, no food, no intermediates and no
animals. Each run ends at tick 100,000, including construction. The
initial eastern grove is a single block, ten steps from the nearer
hunter. The forester plants separately near HQ across block boundaries.
The bakery ships over one segment and the hunters over one and two.

* **Output** counts meals received at HQ. There is no consumer or
  second store. At each quarter the benchmark compares stock with
  cumulative receipts. At the end it accounts for construction inputs,
  intermediate wares, meals, local stocks and freight in transit. Both
  benchmarks require bread deliveries over the full run and in the
  second half. At 80 and 128 starting trees, v3 also checks that ham
  deliveries exceed bread deliveries in both periods for each seed.
* **Efficiency** divides ham by three (including the forester) and
  bread by four (including the helper at the well). Builders and road
  staff are excluded. No recruitment tools are charged. Construction
  costs are actual materials used.
* **Startup** is the first tick with a meal inside HQ, blank if none
  arrived. **Sustained output** counts receipts in ticks 50,001–100,000.
* **Pickups** count a carrier taking a load at a flag for a road
  segment, including construction, intermediate and surplus goods.
  Repeated handling counts again. The last-half count excludes startup.
  This measures freight work, not walking time or distinct goods.
* **Population** counts live animals map-wide at 25,000-tick intervals,
  excluding carcasses. Bread runs leave wildlife unhunted and do not
  plant a second grove. The final western block maximum counts mature
  trees in the forester's area.
* **Bottlenecks** use second-half hunt starts and worker-ticks with a
  reported blocker. The two hunters supply 100,000 worker-ticks, the
  mill and bakery 50,000 each. `hunt_home` counts time already home
  with a hunt still active. `blocked` counts carrier waits at full
  flags across the whole run.

#### Version 3 results · 30 December 2026

**Established woods met the goal in every pair.** At both 80 and 128
starting trees, the three forest workers delivered more food in total
and per worker in all six seeds, with both sets of timings. The lead
persisted in the second half. With German Gold inputs it was about
2.4× per worker over the full run. The synthetic scripts gave the farm
more grain and narrowed that ratio to about 2.0×.

Each row is a six-seed mean. First delivery is in ticks. The two halves
and total count food received at HQ. Pickups cover all 100,000 ticks.
The [individual runs](FOREST_FOOD_V3.csv) give exact counts,
including the default controls. Fields follow the benchmark output.

| Inputs | Trees | Economy | First delivery | First half | Last half | Total (range) | Per worker | Pickups | Live at 50k → 100k |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| German Gold | 0 | Forest | 30,452 | 36.3 | 98.0 | 134.3 (131–137) | 44.8 | 208 | 0 → 0 |
| German Gold | 0 | Bread | 8,935 | 68.7 | 82.2 | 150.8 (145–154) | 37.7 | 1,367 | 0 → 0 |
| German Gold | 80 | Forest | 2,034 | 132.3 | 138.5 | 270.8 (270–272) | 90.3 | 414 | 28 → 40.3 |
| German Gold | 80 | Bread | 8,563 | 68.7 | 81.2 | 149.8 (145–153) | 37.5 | 1,361 | 73.3 → 101.8 |
| German Gold | 128 | Forest | 2,004 | 133.0 | 139.0 | 272.0 (272) | 90.7 | 416 | 51.7 → 60.2 |
| German Gold | 128 | Bread | 8,582 | 66.7 | 83.8 | 150.5 (148–155) | 37.6 | 1,363 | 102.2 → 140.8 |
| Fixture | 0 | Forest | 30,444 | 38.3 | 97.0 | 135.3 (134–137) | 45.1 | 210 | 0 → 0 |
| Fixture | 0 | Bread | 8,183 | 83.3 | 102.3 | 185.7 (177–196) | 46.4 | 1,542 | 0 → 0 |
| Fixture | 80 | Forest | 1,700 | 133.5 | 138.7 | 272.2 (272–273) | 90.7 | 416 | 33.5 → 40.8 |
| Fixture | 80 | Bread | 8,119 | 83.8 | 100.2 | 184.0 (175–190) | 46.0 | 1,532 | 82.2 → 114.3 |
| Fixture | 128 | Forest | 1,700 | 133.8 | 138.7 | 272.5 (272–273) | 90.8 | 417 | 61.7 → 77.8 |
| Fixture | 128 | Bread | 8,127 | 83.5 | 101.8 | 185.3 (182–193) | 46.3 | 1,540 | 117.3 → 155.2 |

**Default control.** With the feature off, every established forest
delivered exactly 49 ham (16.3 per worker). The bare layout delivered
none. No planted block reached the default threshold of 65 trees.
With German Gold inputs the default bakery delivered 150.8, 150.8
and 154.0 bread at 0, 80 and 128 trees. With the fixture it delivered
185.7, 183.8 and 183.8. The bread runs also experience the wildlife
rules of their own build, so each comparison uses its paired bakery.

#### What limits output

* **Construction and transport.** The forester and two hunters used
  six boards and no stone. The farm, mill, well and bakery used nine
  boards and seven stones. Established woods took about 1.53 road
  pickups per meal against 9.06–9.08 for bread with German Gold inputs.
  In the second half the respective totals were 208 and 704–715.
  Agriculture moves intermediate goods and stores surplus water.
  Neither chain recorded carrier waits or production blocked by full
  flags. The extra freight is real work, but these roads handled it.
* **Hunting.** In the last half the two hunters started 138–140 trips
  combined in established woods. No hunter reported missing prey,
  contention or a failed path there. With German Gold inputs they spent
  35–44% of their combined time back home with a cycle still active.
  Production runs every 48 ticks. After a start the hunter needs 14
  passes to finish, then another to start again. That allows about
  139 starts per 50,000 ticks between two hunters if travel fits.
  More prey cannot shorten that cycle.
* **Agriculture.** The well produced 293 water per run. With German
  Gold inputs, 80- and 128-tree farms averaged about 152 grain and the
  mills about 151–152 flour. The mill reported missing grain for
  42–43% of the last half, the bakery missing flour for 41–42% and
  missing water for zero ticks. Grain supply constrained this chain.
* **Population.** At 128 starting trees with German Gold inputs,
  hunted populations averaged 29.5, 51.7, 59.3 and 60.2 at the four
  checkpoints. This suggests a slowdown. At 80 trees they still rose
  from 35.7 to 40.3 in the final quarter. Unhunted woods continued
  accumulating animals at both densities. A birth limit per block
  does not establish a stable map-wide population.

#### Population through 500,000 ticks

A separate optimized diagnostic extended the 24 established v3
cases with German Gold inputs. In a disposable copy, the same
`forest_food_installed` setup ran to 500,000 ticks, sampling live
animals and cumulative HQ receipts every 100,000 ticks. All first
checkpoints matched the release benchmark on both measures. The
last column counts only receipts in ticks 400,001–500,000.

| Trees | Economy | Live at 100k | 200k | 300k | 400k | 500k (range) | Last 100k meals |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 80 | Forest | 40.3 | 38.3 | 36.7 | 36.7 | 38.3 (32–50) | 277.3 |
| 80 | Bread | 101.8 | 130.0 | 146.0 | 153.7 | 160.5 (152–174) | 166.0 |
| 128 | Forest | 60.2 | 62.8 | 61.0 | 64.7 | 65.8 (61–74) | 277.8 |
| 128 | Bread | 140.8 | 171.3 | 191.3 | 198.3 | 204.8 (195–215) | 168.2 |

Hunted woods sustained output without depleting the population.
Unhunted populations grew more slowly over time but added about
six to seven animals per map in the final interval. A roaming
animal can leave a block and make room for another birth. The local
limit therefore cannot be read as a ceiling on total population.

#### Starting on bare ground

The bare forest lost on total receipts in every pairing. Per worker
it beat bread in all six runs with German Gold inputs and only one of
six synthetic runs. In both fixtures the hunters spent about 23% of
second-half worker time without game and another 6% seeing only
claimed prey. Hunters took new animals quickly. They delivered 97–98
meals in the last half even though no live animals remained at the end.

A separate placement check repeated the six zero-tree forest runs with
normal German starting stock on the same meadow, without a well or
water deposit. It counted cumulative ham receipts, excluding initial
stock. The original placement reproduced the first delivery and both
halves of each installed run above. Moving the HQ, flags, roads and
buildings together by (+11, +8) put the forester
at (24, 24). The move kept travel distances between buildings fixed but
also changed the block's scan phase.

| Forester | Mature trees by block | Mean first tick | Mean last half | Mean total |
| --- | --- | ---: | ---: | ---: |
| (13, 16) | 38, 10, 38, 9 | 30,452 | 98.0 | 134.3 |
| (24, 24) | 95 | 15,033 | 137.8 | 212.7 |

Only two of the four blocks can spawn in the original layout. At one
birth per 1,024 ticks each, they supply about 98 animals in 50,000 ticks.
The single 95-tree block can refill every 256 ticks when depleted.

The separate `forest_yield` control (synthetic, seed 1234) delivered
137 ham with one hunter at both 80 and 128 trees. With no hunter the
same woods had 116 and 157 animals respectively at tick 100,000.
That older control has a different road layout and no forester.

**Recommendation.** Keep v3 opt-in and hold the rates and limits.
The established hunters already work near their cycle limit. Test
several adjoining woods and different block alignments on installed
maps before considering any population change. These results cover a
single geography and one road layout.

### Version 2 on M016.8

The 100,000-tick comparison uses seed 1234 on a 64×64 meadow with
one prey species. The eight-column grove starts ten steps east of a
connected hunter. Deliveries count ham at the HQ. The last three columns
count animals across the whole map in separate runs without a hunter.

| Mature trees | Default ham | v1 ham | v2 ham | Default animals without hunting | v1 animals without hunting | v2 animals without hunting |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 48 | 0 | 49 | 49 | 0 | 32 | 32 |
| 80 | 49 | 97 | 137 | 42 | 66 | 68 |
| 100 | 49 | 97 | 137 | 42 | 66 | 68 |
| 128 | 49 | 137 | 137 | 42 | 80 | 86 |

At 80 trees the v2 hunter delivered 40 more ham than in v1. At 128
trees the hunter delivered the same amount in both versions. The v1
figures at 100 trees come from the original playtest report. The local
v1 run covered the other four densities. In v2, 11 animals remained
with a hunter at 100 trees and 31 at 128 trees.

The fixture uses synthetic terrain and one prey species. Travel time
and transport can affect deliveries. Long games on installed maps and
the effect of adding a second hunter were open in v2.

## Regression checks

The regular tests exercise sustained deliveries, density thresholds,
occupied trees, live tree changes and RNG draws when two blocks refill
in the same second. A 12,000-tick continuation compares uninterrupted
play with repeated native save reloads across the frame wrap. Another
v3 test stops and restarts two hunters together, saves while each has
a distinct claim and compares the next 2,000 ticks with uninterrupted
play. Both food benchmarks and the single-hunter control exclude
carcasses from live counts.
Use `cargo test --locked --lib buildings::forest::` and
`cargo test --locked --lib --features forest-wildlife buildings::forest::`.

### Version 3 installed replays

The first two failing feature checks were the AKARTE07 economy frame
and the donkey sample before the road had upgraded. A separate trace
of the same seed-1234 command streams reproduced the v2 observations
below. Both replays first diverged at tick 1,168. Block 18 has 47
mature trees and gets its next v3 birth after 128 seconds. V2 still
had five animals. The sixth animal in the v3 economy appeared at
(32, 22), consuming one extra gameplay draw. At tick 1,186 the same
helper and leveler took the same steps at speeds 15 and 16 instead of
14 and 15. Roaming advances the shared slope phase. Neither replay
needs a hunter for the difference.

| Event | Default | v2 | v3 |
| --- | ---: | ---: | ---: |
| First mill delivery, tick | 196 | 198 | 198 |
| First fresh mail, tick | 17,373 | 17,277 | 17,037 |
| All deliveries by tick 50,000 | 905 | 902 | 912 |
| Road upgrade, tick | 20,683 | 20,694 | 20,729 |
| Donkey departs with stone, tick | 20,742 | 20,725 | 20,758 |
| Donkey inside store, tick | 20,796 | 20,783 | 20,810 |
| Roman I victory, tick | 49,493 | 49,553 | 49,553 |

The economy test now checks the extra birth and the delivery total.
Both builds extracted 53 units and produced 26 tools. The first
frame is unchanged.
Subsequent frames were compared with fresh renders and a headless
twin. The export trace followed the cargo and motion at pickup, first
step, entrance and empty return before sampling the six new pixel
checksums. The save continuation checks remain in place. Roman I
keeps the v2 victory tick and final 33-step restore.

#### Der Ring and the Military Academy

The results below describe the v3 playtest before the
[Academy coin allocation follow-up](M016_8_COINS.md).

The normal-stock, single-seat Free Play replay also changed. On seed
1234 the default build reached partial construction at tick 77,680,
a full class with a coin at 85,920 and a returning general at 114,000.
V3 reached partial construction at 158,240. At tick 250,000 it had
twelve privates inside but no coin in stock or on order. The mint
had made 23 coins. All 23 went to other posts. At that checkpoint the
gold mine lacked food and the mint lacked gold. Extending the same
run to tick 550,000 still showed no funded full class or graduation.
The planner can continue supplying larger garrisons while an Academy
waits. This is a supply problem in that settlement. The observations
do not isolate a single cause for the planner's earlier site choices.

The v3 regression retains seed 1234 through tick 250,000, checks the
site and class across native saves and counts coin receipts and Academy
promotion events. A separate funded v3 replay uses seed 42 and keeps
the three original phase and save checks within the same time limit.
It reached the phases at 82,160, 132,720 and 149,640. Seed 8675309
also graduated within the limit in a diagnostic run. The default
capture still uses 1234. No AI, recruitment or promotion rule changed.
Run both v3 checks with `S2_DATA` set as above.

```sh
cargo test --release --locked --lib --features forest-wildlife academy_on_der_ring -- --ignored --nocapture
```

### Version 3 verification · 30 December 2026

Linux x86_64, Rust 1.100.1, base `a13fd18`. Run the configurations
sequentially. During verification, overlapping release builds replaced
the executable before a default migration test checked the banner.
Both builds write to `target/release/coloniae`.

```bash
export S2_DATA="$HOME/Games/siedler2"
cargo fmt --check
for build in v3 default; do
    opts=()
    if [[ $build == v3 ]]; then opts=(--features forest-wildlife); fi
    cargo clippy --all-targets --locked "${opts[@]}" -- -D warnings
    cargo test --locked "${opts[@]}" --no-fail-fast
    cargo test --release --locked "${opts[@]}" --no-fail-fast -- --include-ignored --nocapture
    cargo build --release --locked "${opts[@]}"
    ./target/release/coloniae --inspect 33 38
done
```

Formatting, strict Clippy, builds and both test suites passed. Each
release suite reproduced all 72 rows of its standalone food comparison
exactly. The banner check passed in each isolated run. The last build
restored the default executable. SHA-256 checks found no changes to
the 375 files in the installation.

| Build | Regular tests | Release including ignored | Release executable SHA-256 |
| --- | ---: | ---: | --- |
| Default | 571 | 784 | `eba48397028e75447e1e965d5f9bd33716e227ff3255879b8297fbcb08990852` |
| Forest v3 | 575 | 789 | `6e3f05149cea920dc4b8203ec111e9d9b40f319a38abf762fbe122ca7082f2f1` |

Both executables reported a large site on MISS200 at (33, 38).
The [native smoke test](TESTING.md#native-smoke-test) under Xvfb used
separate temporary homes. Both runs toggled sites, paused, saved slot
1 at tick 25 (CRC32 `0f052d53`), restored paused at tick 25 and exited.
Optional private save, soundfont and display measurements remain
outside these results. Some installed tests return early without them.

### Version 2 installed replays

The installed AKARTE07 replays use seed 1234. Roaming advances the same
slope speed cycle as workers. The economy replay has two animals at the
first mill delivery in v2 and none at that point by default. In the
50,000-tick economy replay both builds extracted 53 units and produced
26 tools. The default run recorded 905 deliveries and v2 recorded 902.
In the separate export replay, both builds check cargo, motion and
pixels at six points from stone pickup through the donkey's return
from the store.

| Event | Default tick | v2 tick |
| --- | ---: | ---: |
| First mill delivery | 196 | 198 |
| First fresh mail | 17,373 | 17,277 |
| Road upgrade | 20,683 | 20,694 |
| Donkey departs with stone | 20,742 | 20,725 |
| Donkey inside store | 20,796 | 20,783 |
