# M016.1 · Measuring the current computer player

27 December 2026 · [Audit](M016_1_CURRENT_AI_AUDIT.md) · [Verification](M016_1_VERIFICATION.md) · [Deterministic results](M016_1_AI_BASELINE.csv) · [Host measurements](M016_1_AI_PERFORMANCE.csv)

**The opening works. Expansion eventually stops.** In [48 matches](#results-on-the-x270)
every automated seat sawed fresh timber. None completed a mine. All 588
new soldiers relied on initial stocks. In the five [long runs](#extended-matches-seed-1234),
nine of twelve computers still made goods in the last 25,000 ticks,
but none finished a building or launched an attack after 100,000.
The [spacing experiment](#controlled-flag-spacing-experiment) shows why
bulk freight and single deliveries need different road tests.

## Run a tournament

From the repository root, with your own German Gold installation, run the
ignored library test in release mode. It uses no display, audio device,
network, external AI or normal save slot. It advances every tick without
sleeping. Each run creates a **new directory** under a private parent.
An existing path fails rather than overwriting evidence. Without
`S2_AI_DIR` this test is a no-op, including in the broad ignored suite.

```sh
export S2_DATA="$HOME/Games/siedler2"
runs=$(mktemp -d)
run_ai_tournament() {
    cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
}

S2_AI_DIR="$runs/trial" S2_AI_CASES=duel,teams S2_AI_TICKS=25000 \
  S2_AI_INTERVAL=1000 S2_AI_SEEDS=1234 run_ai_tournament
```

The runner in [tournament.rs](../src/logistics/campaign/evaluation/tournament.rs)
uses decimal seeds, absolute end ticks and a positive snapshot interval.
Defaults are seed 1234, 25,000 ticks, every 5,000 ticks and the 16 cases
below. The initial and final samples always appear. Cases and seeds are
comma-separated without spaces. Use unique names and seeds in a batch.
A minute of simulation is 480 ticks.

| Case | Setup | Question |
|---|---|---|
| `roman1` | Installed chapter I, passive home only | Does an unattended starting economy create material output? |
| `roman2` | Chapter II and one rival | Do scripted sites develop and does the one-way protection hold? |
| `roman3` | Chapter III, two rivals | What happens with the larger scripted starts? |
| `roman4` | Chapter IV, two rivals | Can either settlement initiate shipping? |
| `roman5` | Chapter V, two rivals | Do they expand and compete for land and materials? |
| `solo` | Der Ring, cast 0 | Isolate one economy with no opponent |
| `duel` | Kampf in der Mitte, 03 | Two hostile players |
| `ffa` | Der Ring, 0369, high, ABCD | Four nations, no teams |
| `teams` | Same map, seats, stock and leaders, AABB | Two fixed teams |
| `islands` | Vier Inseln, 0369 | Coastal play and possible overland contact |
| `alpine` | Im Gebirge, 036 | Three starts in mountain country |
| `rich` | Synthetic, one player, grass with local trees, stone and water resources | Favor gathering and construction |
| `scarce` | Same flat area with no resource or object seeding | Does the opening cope with barren terrain? |
| `cramped` | Rich inner area, water from radius six | Competition for usable farm and building space |
| `granite` | Rich interior, mountains with granite and rock obstacles from radius seven | Scarce expansion exits and extraction opportunities |
| `archipelago` | Synthetic, 03, two islands 32 steps apart | Check two hostile but physically disconnected economies |

Free maps are `DATA/MAPS4/KARTE01.WLD` and respectively
`DATA/MAPS3/AKARTE01.WLD`, `AKARTE04.WLD` and `AKARTE07.WLD`.
Defaults use normal stock unless stated. Synthetic maps use a 64 × 48
wrapped field, a central HQ, the same leader and start, native fixture
ground rules and the installed economic scripts. They change the
environment only. In particular poor terrain still gets the legal opening
inventory. The rich fixture is rich in surface inputs, with no metal belt.
A settlement can run out of new stone without having exhausted a mine.

**Map check.** Despite its title, all four HQs on Vier Inseln have
the same installed continent label. Conventional attacks occurred.
The additional archipelago case instead places two resource-bearing
islands with radius 11 on water, gives them distinct continent labels
and checks that the engine's prepared terrain regions reject an
approach between HQs. There are no prebuilt ships or harbor services.
It is an isolation control. It does not certify a legal overseas
landing or test a working naval controller.

**Who plays.** Roman and World runs leave home idle apart from acknowledging
diaries on the next tick. Zero is a control there. The early Roman outgoing
rows protect home. Do not interpret absence of an attack as a missed
military opportunity. Keep these scripts intact. In free cases the runner
loads the installed profile for zero and gives that seat its own ordinary
`Planner`. It acts every 40 ticks after the native tick using the same
gameplay RNG and computer-only dispatch. Other seats keep their usual
stagger and war phase. Free sight is open, starting positions are fixed
and no goal stops the clock. The home field defense path and phase
ordering still differ from the rivals. Compare the same seat first and
swap starts before interpreting a head-to-head result. No rating or
difficulty ranking follows from these runs.

### Select a roster and compare builds

```sh
S2_AI_DIR="$runs/a" S2_AI_CASES=custom S2_AI_CAST=9630 S2_AI_TEAMS=ABAB \
  S2_AI_MAP=DATA/MAPS4/KARTE01.WLD S2_AI_STOCK=normal run_ai_tournament
S2_AI_DIR="$runs/b" S2_AI_CASES=custom S2_AI_CAST=9630 S2_AI_TEAMS=ABCD \
  S2_AI_MAP=DATA/MAPS4/KARTE01.WLD S2_AI_STOCK=normal run_ai_tournament
python3 tools/ai_compare.py "$runs/a/summary.csv" "$runs/b/summary.csv" \
  --columns allies,output,deliveries,land,attacks,lost,quiet_ticks > "$runs/paired.csv"
```

For `custom`, choose one to seven distinct installed leaders with one
base-12 digit each (0–9, a, b), within the selected map's roster limit.
Give each a single ASCII team letter. Equal letters create mutual allies.
The map path must resolve inside the installation. Stock accepts `low`,
`normal` or `high`. The built-in `coop` uses AAAA on the high-stock
four-player map. `world1` through `world9` and other installed Roman
chapters can be selected explicitly. These additional cases are outside
the default tournament.

The same comparison works for two controller revisions. Rebuild and run
the identical setup in separate output directories. The Python 3.10+
standard-library helper pairs case, seed, tick and player, retaining
unmatched rows. Keep the command, map, revision and roster with each
custom run. A custom case name alone cannot identify its configuration.

### Save, restore and test determinism

```sh
export S2_AI_CASES=roman3,ffa,teams,rich S2_AI_SEEDS=1234
export S2_AI_TICKS=26000 S2_AI_INTERVAL=5000
S2_AI_DIR="$runs/straight" run_ai_tournament
S2_AI_DIR="$runs/repeat" run_ai_tournament
S2_AI_DIR="$runs/split" S2_AI_CHECKPOINT=15000 run_ai_tournament
S2_AI_DIR="$runs/resume" S2_AI_RESUME="$runs/split" run_ai_tournament
for f in summary decisions resources buildings; do
    cmp "$runs/straight/$f.csv" "$runs/repeat/$f.csv"
    cmp "$runs/straight/$f.csv" "$runs/split/$f.csv"
    awk -F, -v f="$f" 'NR==1 || $3>15000 || ($3==15000 && f!="decisions")' \
        "$runs/straight/$f.csv" | cmp - "$runs/resume/$f.csv"
done
unset S2_AI_CASES S2_AI_SEEDS S2_AI_TICKS S2_AI_INTERVAL
```

A positive checkpoint emits a snapshot, encodes the existing native save,
resumes and checks typed state equality immediately. The private
`case-seed.bench` additionally holds the setup identity, pilot and
deterministic observation state. Resume in a fresh directory with the
same cases, seeds, installation, binary and setup and a later end tick.
It emits the initial resumed census, then only new events. Use trusted
local files from this runner. The private envelope is capped at 64 MiB
and has no cross-revision compatibility promise. Never distribute it.
Normal save format, campaign records and host metadata are untouched.
CRC32 covers serialized native state and pilot at a sample. It is a
convenient mismatch signal, weaker than typed or full-trace equality.

### Watch a run

On a Linux desktop with Python 3, PyGObject, GTK 3 and Cairo available,
open a growing or finished report in a separate process.

```sh
python3 tools/ai_observer.py "$runs/trial/summary.csv"
python3 tools/ai_observer.py docs/M016_1_AI_BASELINE.csv
```

**Follow latest** follows incoming samples and new matches. Turn it off
to choose a match and scrub, or use **Play** to advance one recorded
sample every 800 ms. Choose the measure above the chart. The table shows
each seat even after defeat. With a sibling `decisions.csv`, the right
pane plots recorded foundations, completions, captures and removals at
raw coordinates. It omits unrecorded initial structures, terrain, wrap
correction and older events missing from a resumed log. Use a short
sample interval to watch development. The public baseline contains no
project coordinates. This tool reads two CSV files and has no access to
the simulation, renderer, normal controls or player fog of war. The
headless runner and comparison helper need no GTK installation.

## Metrics and limits

[Events](../src/logistics/campaign/evaluation.rs) collect first occurrences
every tick. [Reports](../src/logistics/campaign/evaluation/report.rs)
sample state separately. The observer never consumes a game draw.
Unseen first events and averages without a denominator are blank.
Rates are cumulative per game minute. Subtract adjacent cumulative totals
and divide by elapsed game minutes for window rates. Tick zero has no
elapsed time. The primary key is case, seed, tick and dense zero-based
player. `ai` distinguishes automated and control seats, `cast` and
`nation` identify installed assignments, `allies` is an outgoing bitmask.
`defeated` is independent of alliance status. All seats remain in the file.

| Output | Interpretation |
|---|---|
| `summary.csv` economy | The normal overview counts workers including ranks and animals, excluding transient porters. Helpers are at depots. Ready buildings include HQ. Staffed jobs and vacancies cover complete non-store workplaces under the engine's staffing predicate. Productivity is the existing chart's integer mean across represented chart types. Idle counts zero-productivity displayable buildings. Build ticks average actual foundation to completion, treating scripted starts as tick zero. Waiting is unfinished work marked missing. Board and stone shortfalls count uncovered bills without free stock. Tool pressure counts assignments with a tool requirement, helpers present and no current hire source. These are indicators, not independent causal diagnoses. |
| `buildings.csv` and `resources.csv` | Per kind ready and unfinished counts, per material total inventory, warehouse stock, production and tracked use. Inventory counts stored, buffered, pending output and in-flight wares, without double counting reservations. Use adds recipe and equipment counters and board/stone construction charges. It is not a full loss, capture, export and destruction ledger. Summary output counts new material units. Grain, meals, logs, boards, iron, gold ore, swords and shields are cumulative output. Food is currently held fish, bread and ham. |
| Freight | Roads, flags, mean steps, staffed percentage, assigned donkeys, currently laden donkeys and full flags. Deliveries use the engine's cumulative delivered count. Latency matches ware IDs from observed reservation or creation to receipt. Cancelled or unmatched trips contribute no completed time. Disconnected counts buildings lacking freight connectivity to any store. Unreachable samples uncarried outstanding wares without a route, including those needing reassignment. Failed supply counts unsuccessful construction supplier routes and over-budget production matching attempts. Repeated attempts can concern one need. Depot count, occupied gates and stored goods measure use without inventing a capacity denominator. |
| Military | Rank counts cover the full census. Strength weights ranks 1–5. Recruits, promotions and transitions to general exclude initial troops. Posts count completed garrison buildings. Land rate is net change from the start. Kills use the history combat credit. Siege kills separately credit a shooter and may include allies. Fallen uses the owner's recorded casualties. Lost counts completed removals, post transfers and destroyed HQs. Attacks count accepted orders, not soldiers. Capture and HQ razing resolve a pending target. A target with no remaining attackers and neither success is counted failed. A pending attack is not a failure. |
| Discovery | `minerals` counts owned nonempty mineral tiles passing the coarse walk-region and endpoint approach check from a depot. It is a developer upper-bound proxy, not a proved route or a count of clusters. Discovered requires a current mineral sign there. Active mines are staffed, ready and unexhausted. Exhausted counts ready mines marked depleted. No private terrain or enemy counters feed the controller. |
| `decisions.csv` | Tick, player, action, coordinates and value. Found and reconnect give road steps, ready gives duration, attack gives dispatch count, capture and HQ destruction identify the old owner, removed flags a finished building. No-capture, stagnation and recovery log outcomes. Entries flush per seat at each sample. Sort by tick for a cross-seat timeline. Summary intent is the last considered construction kind. Rejected proposals are reflected in search counters, without a row per rejection. |
| `performance.csv` | Thread CPU nanoseconds, calls, mean and maximum for due construction reviews and attack checks, including eligible early exits. Sum categories once per seat and endpoint. Paths, misses and nodes count existing instrumented search scopes inside those decisions. Site checks count ring visits, including rejected positions. No attribution of all later economic or combat work to AI. Ticks per wall second and worst wall tick time include replay and pilot, excluding outer census and CSV I/O. Measurements include test hooks. Process peak KiB is Linux VmHWM shared by every row, possibly inherited from earlier matches in the same process. No per-seat memory estimate. Timings restart on resume and must never be compared bytewise. |

First timber means a board actually sawed from a newly felled tree.
First mine is a completed mine. First food requires three distinct food
output ticks with adjacent gaps at most 960 ticks. First expansion is the
first net gain above initial land, including claim changes. The first
recruit, promotion, new general and accepted attack use engine events.
The first stall marks 4,800 ticks without material production, a new
donkey or a completed building. Recovery marks the next such progress.
`quiet_ticks` is the current gap. This definition can mark an idle control
or a defeated player and can miss a failed industry masked by another
producer. It is a signal for inspection, not proof of deadlock.

## Reproduce the baseline

```sh
S2_AI_DIR="$runs/main" S2_AI_SEEDS=1234,42,8675309 S2_AI_TICKS=100000 \
  S2_AI_INTERVAL=25000 run_ai_tournament
S2_AI_DIR="$runs/long" S2_AI_CASES=solo,ffa,teams,roman5,scarce \
  S2_AI_SEEDS=1234 S2_AI_TICKS=250000 S2_AI_INTERVAL=25000 \
  S2_AI_CHECKPOINT=100000 run_ai_tournament
python3 tools/ai_compare.py "$runs/main/summary.csv" "$runs/long/summary.csv" \
  --extend > "$runs/combined.csv"
cmp "$runs/combined.csv" docs/M016_1_AI_BASELINE.csv
```

For slower machines, run cases or seeds separately. Combine the rows
in the declared case and seed order, with just one header. Retain all
initial rows through 100k in the main file and all extension rows in the
second. The merge checks every overlapping summary field and appends
only the extra samples. Each extended match must include every original
seat at each reported tick, even after defeat. All seats at that tick
must carry the same state hash. Check the end tick separately because
the tool cannot infer the requested run length. Host timings must be
kept separate.

## Results on the X270

**Observed baseline.** The 16 cases and three seeds give 48 matches
through 100k. Five extend through 250k on seed 1234. That is 5,550,000
unique match ticks. The file has 618 player samples and 93 fields.
There are 93 AI seat-runs and 15 passive campaign controls at each common
checkpoint. There is no exclusion for defeat or failure. Each row is a
seat at a time, so do not sum cumulative values across snapshots.

| First event | Seats by 25k | Seats by 100k | Earliest tick | Median among seats reaching it by 100k | Latest |
|---|---:|---:|---:|---:|---:|
| Fresh timber sawed | 93 | 93 | 2,301 | 2,925 | 7,101 |
| Completed mine | 0 | 0 | — | — | — |
| Sustained meals | 69 | 69 | 8,877 | 10,893 | 23,709 |
| Net expansion | 93 | 93 | 4,710 | 5,454 | 9,568 |
| Recruit | 78 | 78 | 238 | 238 | 238 |
| Promotion | 6 | 6 | 10,971 | 11,355 | 11,579 |
| New general | 6 | 6 | 10,971 | 11,355 | 11,579 |
| Conventional attack | 30 | 45 | 10,761 | 16,761 | 65,962 |
| Stall | 0 | 8 | 36,167 | 36,812 | 94,368 |
| Recovery after a stall | 0 | 0 | — | — | — |

The seats made 22,643 material units by 25k and 94,483 by 100k.
They had already recruited all 588 new soldiers by 25k. At 100k exactly
588 swords, 588 shields and 588 beers had been consumed and none produced.
Only 69 seats sustained food at the chosen cadence, although 87 had made
at least one meal. The three passive Roman I controls each retained a
single HQ and produced zero goods. Their ordinary helper growth and quiet
time illustrate why a worker count alone is insufficient.

### Comparison at common checkpoints

Ready and output columns are per-seat medians. Short counts seats
with at least one uncovered stone bill at 100k. Attacks and captures
are totals. Out and quiet count defeated seats and current stalls,
respectively. They can overlap. All figures below exclude controls.

| Case | Seats | Ready 25k | Ready 100k | Output 25k | Output 100k | Short | Attacks | Captures | Out | Quiet |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| roman2 | 3 | 28 | 28 | 214 | 1076 | 0 | 0 | 0 | 0 | 0 |
| roman3 | 6 | 25.5 | 34 | 228.5 | 1135 | 6 | 0 | 0 | 0 | 0 |
| roman4 | 6 | 25.5 | 31 | 288.5 | 1215 | 6 | 0 | 0 | 0 | 0 |
| roman5 | 6 | 24 | 24 | 217 | 1024.5 | 6 | 0 | 0 | 0 | 0 |
| solo | 3 | 26 | 37 | 260 | 1198 | 3 | 0 | 0 | 0 | 0 |
| duel | 6 | 24 | 48 | 262.5 | 1077 | 0 | 34 | 9 | 0 | 0 |
| ffa | 12 | 26 | 31 | 250.5 | 934.5 | 9 | 319 | 98 | 1 | 5 |
| teams | 12 | 26 | 43 | 244 | 1024.5 | 6 | 210 | 48 | 2 | 3 |
| islands | 12 | 24 | 27.5 | 253 | 1088 | 1 | 139 | 24 | 0 | 0 |
| alpine | 9 | 25 | 30 | 208 | 866 | 6 | 74 | 22 | 0 | 0 |
| rich | 3 | 25 | 42 | 298 | 1251 | 3 | 0 | 0 | 0 | 0 |
| scarce | 3 | 24 | 30 | 154 | 784 | 3 | 0 | 0 | 0 | 0 |
| cramped | 3 | 12 | 12 | 221 | 937 | 0 | 0 | 0 | 0 | 0 |
| granite | 3 | 14 | 15 | 235 | 1034 | 0 | 0 | 0 | 0 | 0 |
| archipelago | 6 | 24.5 | 24.5 | 268 | 1198 | 0 | 0 | 0 | 0 | 0 |

By 100k, 49 seats had stone shortages on 140 sites, five had board
shortages on 11 sites, 37 had at least one disconnected building and
27 logged failed supply attempts. There were 60,048 such attempts.
Repeated failure at one project can dominate this count. In the two
truly separated land masses the six seat-runs together launched zero
orders. The installed coastal map instead produced 139 attacks.

### Extended matches, seed 1234

The last window is additional material output from 225k to 250k. Short
counts sites short of stone at 250k. Lost is the number of completed
building losses. Quiet gives ticks since progress. Roman V's passive
home remains in the raw CSV.

| Case | Player | Ready 100k | Ready 250k | Output 100k | Output 250k | Last window | Short | Attacks | Lost | Quiet | Defeated |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| solo | 0 | 37 | 37 | 1198 | 3008 | 300 | 3 | 0 | 0 | 43 | 0 |
| ffa | 0 | 21 | 21 | 971 | 2415 | 236 | 0 | 30 | 10 | 115 | 0 |
| ffa | 1 | 32 | 32 | 766 | 766 | 0 | 1 | 46 | 38 | 178627 | 0 |
| ffa | 2 | 74 | 74 | 1061 | 2670 | 266 | 3 | 27 | 0 | 67 | 0 |
| ffa | 3 | 0 | 0 | 302 | 302 | 0 | 0 | 12 | 29 | 217893 | 1 |
| teams | 0 | 33 | 33 | 977 | 2421 | 236 | 0 | 31 | 1 | 109 | 0 |
| teams | 1 | 63 | 63 | 1121 | 2928 | 297 | 3 | 23 | 2 | 14 | 0 |
| teams | 2 | 53 | 53 | 1065 | 2669 | 263 | 3 | 0 | 0 | 67 | 0 |
| teams | 3 | 0 | 0 | 348 | 348 | 0 | 0 | 18 | 31 | 218061 | 1 |
| roman5 | 1 | 24 | 24 | 876 | 2276 | 234 | 3 | 0 | 0 | 67 | 0 |
| roman5 | 2 | 24 | 24 | 1227 | 3162 | 322 | 3 | 0 | 0 | 19 | 0 |
| scarce | 0 | 30 | 30 | 792 | 2033 | 208 | 3 | 0 | 0 | 126 | 0 |

Nine of the twelve computers still made goods in the last window.
All twelve had the same ready counts at 100k and 250k. The event logs
show no further completion or conventional attack after 100k. Eight still had unsupplied
stone bills at 250k. The three seats that had stopped did not recover,
including the player still holding a large territory without a depot.
These five selected runs are not a population estimate.

### What stopped development

**Resource exhaustion.** In the barren control, seed 1234, the initial
68 stone fell to 17 at 25k and zero by 50k. All 68 went into construction.
No stone was produced. At 250k the AI held 641 boards and no stone.
It had completed 30 buildings including the HQ and still had three open
bills short of stone. It grew 366 grain and made no meals. Water production
was zero. A forester did eventually enable the first board from fresh
timber at tick 6,717, against 2,349 with seeded surface resources.
There is partial timber recovery through the scheduled forester and
no corresponding strategy to recover missing stone or water.

**Long-lived production can coexist with a frozen plan.** In Roman V,
seed 1234, player 1 already had 24 finished buildings at 25k. It still
had 24 at 250k. All three projects lacked stone at every 25k sample from
50k onward. Output rose from 407 at 50k to 2,276 at 250k. Its 105 meals
were too far apart to satisfy the three-event food test. The idle-period
counter alone would not have found this failure.

**Loss of the last depot.** At 100k eight AI seats had gone quiet for
at least 4,800 ticks. All eight had lost the HQ and had no other store.
Three were defeated. Five still held land. In free-for-all seed 1234,
player 1 retained 1,552 land units and 32 posts, with all 33 remaining
building entrances disconnected from a store. The last output or
completion was at 71,373. Its first stall was at 76,173. Among the 23
other seats with completed building losses and a surviving store,
all produced something between 75k and 100k. This shows activity despite
loss, without demonstrating a deliberate rebuilding strategy.

**Military supply.** The 21 promotions and 20 new generals all belong
to the six Roman IV rival observations. They used 21 coins. No player
produced a new coin. These chapters can exercise occupation and promotion
without establishing a replacement supply chain. There was no autonomous
prospecting, mining, metal production or new recruiting equipment. With
no active mines, recovery from actual mine exhaustion remains unmeasured.
The controller has no mine replacement action to test. No shipbuilding
or expedition order appears in its choice set either.

**Combat.** At 100k there were 776 accepted conventional orders across
the hostile cases. Of these, 201 captured posts, eight destroyed an HQ,
551 ended without capture and 16 remained unresolved. Combat credited
2,203 kills and the same number of casualties. No siege kill occurred
in this tournament. The scripted Roman II weapon and absence of an AI
catapult plan make dedicated allied bombardment tests essential. The two
four-player cases differ in team relations. The observed drop from 319
to 210 attacks under fixed teams does not isolate a tactical improvement.
Removing targets changes the subsequent economy, geography and draws.

### Computation and the cost of unsuccessful work

**Measured at 100k.** Across the 48 matches, the instrument recorded
93,673 path scopes, 93,183,036 visited nodes and 4,716,090 site checks
for the AI seats. Sum the cumulative category rows once per seat at
the endpoint. The means below are weighted by calls.

| Category | Calls | Total thread CPU | Mean per call | Maximum single call |
|---|---:|---:|---:|---:|
| Construction review | 36,919 | 116.484 s | 3.155 ms | 208.200 ms |
| Attack check | 175,024 | 109.487 s | 0.626 ms | 525.977 ms |

Both maxima came from player 2 in free-for-all seed 1234. At 100k
that seat alone accounted for 34,391,606 node visits. At 150k it had
84,938,137. Across that interval it stayed at 27 attacks, 74 buildings
and 4,881 land units. It made goods during the same interval. The
counters establish high search cost and little change in those
outcomes. They do not prove every search equivalent. The [source
audit](M016_1_CURRENT_AI_AUDIT.md) identifies repeated troop-availability
walks and trial links as candidates for request-level tracing.

At 100k the replay-step rate ranged from 791.0 to 391,590.7 ticks/s,
the latter a passive Roman I run. The worst observed step took 1.915 s
wall time. Process high water reached 16,588 KiB at these checkpoints.
These were shared-host runs with concurrent compiler, desktop and
benchmark work. CPU measures thread time. Wall maxima include
preemption. Several cases shared a process and later cases ran separately.
These figures describe the instrumented workloads and cannot set a
normal-play frame budget. A single measured decision exceeded the 125 ms
simulation period even on the CPU clock. The next planner should meter
node expansions and site work and remember why a candidate failed.

The [performance file](M016_1_AI_PERFORMANCE.csv) stores separate
category rows for every snapshot. For the interrupted free-for-all
extension, totals after 100k add the resumed counters to the 100k
sample, use the larger maxima, and combine elapsed times inferred from
the two rounded rates. Process memory is the greater high-water mark.
The overlapping prefix is counted once. Deterministic rows require no
timing corrections.

**Extended case.** Free-for-all player 2 ended with 30,090 searches,
22,623 misses and 185,990,883 nodes, including 151,599,277 node visits
after 100k. Its total measured attack CPU was 225.48 s and construction
CPU 80.59 s. With zero additional attacks and unchanged building count,
this is a useful stress fixture for invalidation and scheduling. At the
250k endpoint the slowest case averaged about 556 ticks/s and the
largest observed process peak was 21,988 KiB. Do not confuse mean speed
with smooth delivery of individual ticks.

## Controlled flag-spacing experiment

```sh
cargo test --release --locked --lib ai_flag_spacing -- --ignored --nocapture
```

[All 56 measurements](M016_1_FLAG_SPACING.csv) use the
[management test](../src/logistics/tests/buildings/management.rs), seed
1234, installed start scripts, a supplied synthetic inventory and a flat
eastbound road between the HQ gate and a real second warehouse. Each
digit is one segment's length **from the source**. The first attempted
eight-step corridor hit the legal construction perimeter. Retain those
rules and enumerate every composition of five, six and seven with parts
of at least two. The 14 layouts each run four times. Build, wait through
tick 6,000, check the store and full road staffing, then order export of
one beer without donkeys or 236 with zero, one or three available. Stop
at actual warehouse receipt of the full order. Assert conservation.
The first and last times below are ticks since the warm-up.

| Steps | Fastest single delivery, no animals | Unsplit bulk, no animals | Best bulk, no animals | Best bulk, one available | Best bulk, three available |
|---|---|---:|---|---|---|
| 5 | 3+2 in 216 | 52,740 | 3+2 in 27,055 | 3+2 in 27,040 | 3+2 in 20,993 |
| 6 | 3+3 in 237 | 61,587 | 2+2+2 in 27,132 | 2+2+2 in 27,231 | 2+2+2 in 21,018 |
| 7 | 7 in 273 | 70,068 | 3+2+2 in 27,070 | 3+2+2 in 26,979 | 3+2+2 in 21,029 |

**Observed.** For six steps and no animals, three carriers moved 236
units in 44.1% of the unsplit time, with 472 intermediate handoffs.
Throughput rose from 1.84 to 4.18 units per game minute. A single item
took 266 ticks that way, against 237 for 3+3. Direction matters in this
fixture. With seven steps and no animals, 2+2+3 took 35,562 ticks with
27,186 blocked events, while 3+2+2 took 27,070 with zero. The blocked
counter counts events, not distinct stalled goods or elapsed time. The
unsplit seven-step road never employed a donkey here. One supplied
animal on 2+2+2 increased total ticks slightly. Three available animals
reduced them to 21,018, with a peak of three in service.

**Inference.** Favor short segments for sustained one-way loads when
staff and space exist. Test a longer source leg for odd remainders.
A single-delivery objective, scarce carriers or contested building space
can favor another layout. The differences of a few ticks are observations
at a fixed dispatch phase. No universal spacing follows for sloped,
mixed, reverse or competing flows. Benchmark those separately in M016.3,
including parallel routes, gate saturation and the cost of commissioning
and repairing a second path. No road or pack-animal rule changed here.
