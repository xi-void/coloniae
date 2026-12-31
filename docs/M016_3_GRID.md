# M016.3 follow-up · Rhombus roads

31 December 2026 – 1 January 2027 · [Original transport review](M016_3_VERIFICATION.md) · [Construction delay](M016_4_IRON.md#other-stressed-openings)

## Evidence and scope

**Verified original behavior.** The [handler review](ARCHAEOLOGY.md#m0163-follow-up--settlement-grid--31-december-2026)
covers the southeast entrance, separation between flags, extra large-house
footprint, helper order and promotion by road use. The installed German
maps, graphics and economy scripts were read in place. No DOS timing or
visual equivalence claim.

**Secondary-reference behavior.** Rechecked the revisions and license
headers in the [RttR](M016_1_RTTR_AI.md#scope-and-evidence) and
[Widelands](M016_1_WIDELANDS_AI.md#evidence-boundary) audits.
RttR at `ae98f3f`, `ai/aijh/AIConstruction.cpp:116–149,423–430`,
separates flag insertion from store access. Its companion map reader
at `62d848d` has no controller role. Widelands at `c5ceba0`,
`src/ai/defaultai.cc:4180–4331`, considers shortcut cost and warehouse
access in a separate worker economy. All three inspected source headers
are GPL-2.0-or-later. No code, tuning constants, assets or gameplay rules
were taken from those projects.

**Intentional engineering deviation.** The player's reference shows
dense rows of workshops with open space for farming. The native planner
can spend real helpers on an alternative path before a queue forms,
including when the shortest walk stays the same. It cannot order a
specific shipment to use that path. The controllers still use the
same discovery, territory, build permissions, CPU barriers, demand,
route costs, dispatch, delivery and recruitment rules as before.

## Method

The starting point was `2f17807` on main. The benchmark home pilot
issues computer orders in Free Play. No human controls change. Both
normal stock (`solo`) and the [one-crucible opening](M016_4_TOOLS.md#reproduction)
(`retool`) use Der Ring, seed 1234, one Roman seat. The second fixture
removes several trades and all opening tools except one crucible.
The supplied test map is Atomium II (3 Teams), `TAL019.SWD`, 256 × 256,
six starts. Use the first start, normal stock and the same Roman pilot
to isolate the settlement layout (`custom`). No team battle is implied.
Each run starts from tick zero unless explicitly resumed.

* The existing tournament observer measures completed construction
  from foundation to opening. A mean over completed work excludes
  stalled sites. Look at site count and the last completion as well.
* Deliveries are actual receipts. Game minutes contain 480 ticks.
  Mean receipt latency uses tracked departures. Failed supply counts
  unsuccessful source searches for construction and industrial demand.
  Repeated attempts for the same bill can count many times.
* A blocked event is a loaded carrier unable to hand over at a full
  flag without an exchange. A long wait can generate many events.
  The number of full flags is instantaneous.
* A land carrier is assigned to a live segment, including a helper
  still on the way. Unassigned roads, available helpers and donkeys
  are separate. The independent cycle count is land edges minus flags
  plus walking components, including isolated flags. A geometric cell
  requires all four straight two-step edges. Count each cell once
  starting from its southwest corner. Actual freight can still
  favour one route. Four-way density is the fraction
  of flags with at least four incident land segments. Workshop alignment
  covers ready medium input buildings excluding military posts and guns.
  Flag alignment uses the original HQ's entrance for the entire game.
  The length bins cover one through four steps, then five or more.
* Local density counts completed houses within nine hex steps of
  the starting HQ, excluding the HQ. This holds the area fixed even
  when distant posts increase total land. Total ready includes the HQ.
* CPU measurements use the tournament's build decision thread clock.
  It includes observation and decisions in the construction review.
  Total simulation step rate uses elapsed time excluding CSV snapshots
  and drawing. Machine load and the size of the live economy matter.

## Construction order

The [planner](../src/logistics/campaign/computer.rs) previously chose
a house, placed its foundation on a private map, then tried a connection
from the nearest useful flag. The live order also put the foundation
first. The old reverse flood visited single tiles and accepted long
paths. Only subsequent pressure justified a split or a bypass with
substantial distance savings.

The new unit of search is one straight side. From the original HQ
entrance, east adds (2, 0) and northeast adds (1, −2) in the world's
odd-row coordinates. West and southwest invert them. The house sits
one step northwest of its entrance. Warehouses can supply the search
without resetting its phase. Turns occur at flags.

1. Survey owned, compatible plots. Keep the existing crop, timber,
   stone, fish, visible frontier, crew and material checks. Review
   pending large civilian foundations before processors. Preflight
   an urgent battery against the reserved large candidate.
2. On a private topology, reserve the entrance, then trace a connection
   through legal flag sites. An obstacle can add whole sides. Reject
   incomplete paths. The selected store must reach the entrance on
   foot. An existing connected flag needs no extra access road.
3. For a farm, use its gate as the southeast corner. Check the nine
   interior vertices, including the four occupied by the large house.
   Budget the entire perimeter before committing. Reuse shared sides.
   Include the interior in the exclusion set on all subsequent reviews
   while the farm exists. Ordinary farming and forestry scripts still
   choose their own work targets.
4. Recheck the foundation with every flag and road in place. Compare
   remaining large plots and legal farm blocks on the draft. A house
   on ring two can turn a large plot into a medium one. Prefer the
   lower loss among comparable workshop trials. Check the worker's
   route and resource access with all obstacles present.
5. On success, execute the flag and road edits first. Check walking
   connectivity and require the normal foundation command to reuse
   the same flag. This is one due review. Actual carriers, builders
   and materials travel afterward. A failed trial issues no commands.
6. Continue to prioritize repairs, queues and paid work. On spare
   turns inspect a rotating window of 16 flags. Connect existing
   neighbours or close an occupied L with a corner and two sides.
   Require two staffed arms for a new corner. Keep four helpers in
   reserve for optional links, after charging unfilled assignments.
   An empty corner cannot start an unbounded extension.

All reservations are transient or derived from current foundations.
The native save version, planner counters, RNG, human commands,
campaign restrictions, transport costs and simulation frequency are
unchanged. Existing gates and roads keep their locations. A loaded
settlement can issue different future orders.

## Reproduction

Use an unmodified German installation. Run these commands on each
build with a fresh output directory. The old comparison uses the
`2f17807` controller with the same test observer, capture code and
flat workload. To reproduce it in a disposable export, take
`evaluation/report.rs` and `evaluation/tournament.rs` from this change
and apply just the test-only `workshop_drill` field and order override
in `computer.rs`. The real-map baseline was separately checked with
the uninstrumented executable.

```sh
export S2_DATA="$HOME/Games/siedler2"
export S2_AI_CASES=flat,retool,solo S2_AI_SEEDS=1234
export S2_AI_INTERVAL=25000 S2_AI_TICKS=375000 S2_AI_CHECKPOINT=50000
export S2_AI_SCREENSHOTS=1
S2_AI_DIR="$scratch/after" cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
python3 tools/ai_grid.py "$scratch/baseline" "$scratch/after"
```

Run the supplied map with the same observer. The game validates the
map's canonical location, so use a private copy under a disposable
data root. Check the user file against SHA-256
`b71e3563ea055a17c02caa2e8b352150eb0a39216dc1145182183a9b08746615`.

```sh
mkdir -p "$scratch/atomium/WORLDS"
cp "$map" "$scratch/atomium/WORLDS/TAL019.SWD"
for f in DATA GFX S2.EXE SIEDLER2.EXE; do
  ln -s "$S2_DATA/$f" "$scratch/atomium/$f"
done
S2_DATA="$scratch/atomium" S2_AI_CASES=custom S2_AI_MAP=WORLDS/TAL019.SWD \
  S2_AI_CAST=0 S2_AI_TEAMS=A S2_AI_STOCK=normal S2_AI_TICKS=300000 \
  S2_AI_DIR="$scratch/tal-after" cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
python3 tools/ai_grid.py "$scratch/tal-before" "$scratch/tal-after"
```

With the baseline executable, resume its 50k checkpoint and make a
second checkpoint at 150k. Then switch to the new executable.

```sh
export S2_AI_CASES=retool S2_AI_SCREENSHOTS=0
S2_AI_RESUME="$scratch/baseline" S2_AI_CHECKPOINT=150000 S2_AI_TICKS=150000 \
  S2_AI_DIR="$scratch/late" cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
S2_AI_RESUME="$scratch/late" S2_AI_CHECKPOINT=0 S2_AI_TICKS=525000 \
  S2_AI_DIR="$scratch/recovery" cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
```

The optional observer renders the actual settlement at each requested
sample using the native renderer with a fixed HQ camera, palette phase
zero and 1920 × 1080 resolution. Save images and private checkpoints
outside the repository. The test-only flat map uses a uniform meadow,
one HQ, 48 boards, 48 stones and a fixed sequence of 24 medium orders.
It supplies neither coordinates nor roads. It isolates geometry from
the availability of ore, food or timber. Its output is not a test of
a sustainable economy.

## Regression investigations

* **Order.** The trace test requires a road completion, then a connected
  gate, then the mill foundation in the same decision. A separate
  control places flags and three sides on level ground. Founding the
  academy first preserves the bakery. Founding the bakery first drops
  the neighbouring academy plot from large to medium. A connected
  empty gate works even when no new road can be staffed.
* **Access.** Synthetic scripts used to put some of their sites between
  intersections. Move the scripted gates for tests that require access
  and provide helpers in controls which previously built without them.
  The off-grid post control rejects the repair. The sloped seven-step
  export test keeps all 48 loads in each direction and checks that
  pressure cannot cause an illegal split. The controlled six-step
  straight connection is ready in three separate parts before exports
  start. A legal bypass can still drain an existing long detour.
* **Minerals.** An early version on Der Ring exposed ore but left the
  pilot with only the iron from the 16 opening ore. Expansion now values
  a visible mountain tile with a compatible entrance more highly.
  Underground contents are still unknown until a geologist reports.
  A second failure on seed 42 came from budgeting the same pickaxe for
  an unfinished mine and an extra quarry. The quarry could open first
  and leave a coal mine without a tool. Account for committed and
  missing miners before offering spare picks to optional quarries.
  The first coal foundation in the corrected opening was at 34,360.
  By 45k the settlement had mined nine coal and produced 21 iron.
  The new unit test covers a spare mason, an existing miner and two
  versus three picks. No tools or workers are supplied by the planner.
* **Military supply.** Moving all five scripted mines to the grid put
  two coal sites on the synthetic gold and iron bands. With the original
  ridge widths, the rival ended at 103, 109, 109 generals in the final
  three samples. Moving the coal starts inward gave 107, 108, 108.
  For the sustained supply control only, extend each outer ridge by
  one ring, start the inner edge at radius six, move the southern band
  up one row and preserve the scripted two-ring deposits. The final
  three counts are 113, 125, 127 at home and 125, 132, 141 for the
  rival. Both seats still have to prospect, replace mines, supply every
  input and replace the controlled casualty. The limited control still
  exhausts its three mines. The revised artificial district is unsuitable
  for a numerical comparison with the old M016.6 fixture. No playable
  map, industrial recipe, campaign permission or training rule changed.

### Fixed demand and distance

The [corridor control](../src/logistics/tests/buildings/management/transport.rs)
holds the cargo at 236 beers, disables pack animals and separates the
effect of spacing from growth. A six-step road with one carrier delivered
the first load in 254 ticks and finished in 61,587 ticks. The three
two-step legs with three carriers delivered the first load in 267 ticks
and finished in 27,132 ticks. There were 472 extra handoffs and 12,350
blocked handoff events. The separate detour took 87,785 ticks untreated
and 23,708 ticks with a three-leg bypass. Both old legs stayed staffed.

### Terrain and ownership

A complete perimeter is a demanding condition on mountain edges, narrow
coasts and fragmented territory. Legal detours turn at intersections.
A post across a one-tile neck, a mine on a different row or a captured
enemy gate can stay disconnected indefinitely. Alternate approaches
must fit inside the bounded search. Only staffed posts can extend survey
coverage. Military expansion still requires defenders. The planner
can leave open sides next to valuable plots, mine sites, trees or
crop land. It does not erase existing roads or promise the expansion
will reach every resource. No player road, legacy script or save is
converted to force the geometry.

## Matched results

Read each pair from the original controller to the grid controller.
A single value means both rounded values were the same. The
[24 sample records](M016_3_GRID.csv) include more detailed measurements,
length bins, checksums, bakery times and carrier assignments. The flat
district finished before 25k and stayed unchanged through 300k.

### Construction and freight

Build and maximum are elapsed ticks for finished construction. Receipt
time is in ticks. Rate is receipts per game minute. Failed searches
and blocked handoffs are cumulative.

| Run | Ready | Open | Build | Maximum | Receipts | Rate | Receipt time | Failed | Blocked |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Atomium II 25k | 24 → 27 | 2 → 3 | 2359 → 2462 | 6773 → 5669 | 639 → 652 | 12.27 → 12.52 | 553 → 398 | 0 | 2053 → 0 |
| Atomium II 100k | 54 → 52 | 1 → 0 | 3678 → 3509 | 13301 → 9461 | 3913 → 3431 | 18.78 → 16.47 | 711 → 478 | 363 → 0 | 9103 → 0 |
| Atomium II 300k | 63 → 81 | 0 → 2 | 3800 → 4279 | 13301 → 12005 | 10664 → 11139 | 17.06 → 17.82 | 567 → 582 | 440 → 0 | 11921 → 0 |
| Flat 25k | 25 | 0 | 2097 → 2057 | 2309 | 189 → 191 | 3.63 → 3.67 | 413 → 322 | 0 | 0 |
| One crucible 25k | 26 → 27 | 3 | 2649 → 2303 | 6725 → 4613 | 345 → 440 | 6.62 → 8.45 | 674 → 392 | 0 | 0 |
| One crucible 100k | 60 → 65 | 2 → 3 | 3873 → 3183 | 11189 → 8165 | 3073 → 3653 | 14.75 → 17.53 | 1441 → 535 | 13244 → 0 | 61749 → 0 |
| One crucible 300k | 69 → 122 | 3 → 1 | 4291 → 4517 | 12437 → 11285 | 9766 → 12561 | 15.63 → 20.10 | 1333 → 651 | 86456 → 0 | 103114 → 0 |
| Normal 25k | 21 → 27 | 3 | 2938 → 2327 | 7013 → 5813 | 483 → 583 | 9.27 → 11.19 | 747 → 375 | 0 | 1828 → 0 |
| Normal 100k | 57 → 69 | 2 → 1 | 3930 → 3273 | 8645 → 9125 | 3331 → 4129 | 15.99 → 19.82 | 1042 → 581 | 2219 → 0 | 15344 → 0 |
| Normal 300k | 110 → 124 | 1 → 2 | 5189 → 4425 | 11429 → 10901 | 11015 → 12507 | 17.62 → 20.01 | 1108 → 699 | 12543 → 0 | 21038 → 0 |

### Geometry and carrier cost

Roads give the required land crew count. Helpers are the reserves in
stores at the sample. Cells are complete 2 × 2 rhombuses. Near HQ is
the local density measure defined above.

| Run | Roads | Helpers | Cycles | Cells | Four-way | Fraction | Near HQ |
|---|---:|---:|---:|---:|---:|---:|---:|
| Atomium II 25k | 37 → 79 | 100 | 2 → 11 | 0 → 9 | 2 → 6 | 5.6% → 8.7% | 16 → 17 |
| Atomium II 100k | 83 → 141 | 100 | 5 → 18 | 0 → 15 | 3 → 8 | 3.8% → 6.5% | 21 → 23 |
| Atomium II 300k | 89 → 241 | 100 | 5 → 32 | 0 → 28 | 4 → 16 | 4.7% → 7.6% | 21 → 23 |
| Flat 25k | 24 → 41 | 100 → 95 | 0 → 13 | 0 → 13 | 0 → 7 | 0.0% → 24.1% | 24 |
| One crucible 25k | 35 → 78 | 100 | 1 → 14 | 0 → 13 | 5 → 6 | 14.3% → 9.2% | 14 → 21 |
| One crucible 100k | 86 → 203 | 100 → 99 | 1 → 28 | 0 → 25 | 5 → 14 | 5.8% → 8.0% | 18 → 25 |
| One crucible 300k | 115 → 399 | 100 | 1 → 46 | 0 → 41 | 7 → 26 | 6.1% → 7.3% | 18 → 26 |
| Normal 25k | 32 → 88 | 100 | 0 → 17 | 0 → 15 | 2 → 8 | 6.1% → 11.1% | 17 → 20 |
| Normal 100k | 91 → 221 | 100 | 0 → 38 | 0 → 33 | 4 → 19 | 4.3% → 10.3% | 22 → 26 |
| Normal 300k | 161 → 375 | 101 → 100 | 0 → 46 | 0 → 41 | 6 → 20 | 3.7% → 6.1% | 22 → 26 |

* The flat control went from 16 to 24 aligned workshop entrances.
  It cost 17 more carriers for the same 24 workshops. All seven
  four-way junctions have short carrier walks in both directions.
  On real ground, rows break at trees, rock, large footprints and
  the edge of ownership. The home camera cannot show the entire
  expanded territory.
* The four fresh 300k snapshots contain 241 + 41 + 399 + 375 =
  1,056 grid roads. All 1,056 are straight two-step land routes.
  All 923 flags are on the HQ phase. All recorded new grid legs
  passed the same direction and length check at construction. Zero
  new one-step, three-step, four-step or longer roads. Atomium II's
  baseline had 23 two-step, 38 three-step, 12 four-step and 16 longer
  segments, maximum nine. Only 12 ran straight along a grid axis in
  two steps. The other histograms are in the CSV.
* A carrier assignment is a real order. At 25k on Atomium II the last
  six of 79 segments had just been built for a quarry at (123, 26).
  There were 100 helpers in stock. Replaying a checkpoint with 16-tick
  samples showed 74 assignments by 25,008 and 79 by 25,232. At 300k
  all 241 had an assignment and 235 had service on the road. Six
  helpers were still travelling. All other fresh comparison samples
  had no unassigned roads. At 300k the three inhabited grid runs had
  eight pack animals each. Congestion can still occur on a saturated
  link, as the fixed-load control shows.

### Production and land

The output column totals produced wares. Grain measures actual harvest
over the run. The farm count is instantaneous, so division by this
count would not measure productivity per farm.

| Run | Farms | Grain | Meals | Iron | Swords | Shields | Output | Land |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Atomium II 25k | 2 | 39 → 37 | 27 → 28 | 14 → 16 | 5 → 8 | 5 → 8 | 380 → 385 | 840 → 1063 |
| Atomium II 100k | 2 | 241 → 214 | 223 → 196 | 16 → 32 | 8 → 16 | 8 → 16 | 2972 → 2712 | 2793 → 2526 |
| Atomium II 300k | 2 → 3 | 759 → 872 | 740 → 791 | 16 → 112 | 8 → 51 | 8 → 52 | 8731 → 8791 | 3251 → 3960 |
| Flat 25k | 0 | 0 | 0 | 9 | 3 | 4 | 40 | 271 |
| One crucible 25k | 1 | 6 → 11 | 9 → 22 | 16 | 0 | 0 | 174 → 261 | 1187 → 849 |
| One crucible 100k | 2 | 114 → 195 | 131 → 234 | 53 → 79 | 10 → 25 | 11 → 25 | 2306 → 2891 | 2831 → 3099 |
| One crucible 300k | 2 | 567 → 826 | 489 → 893 | 78 → 142 | 21 → 47 | 21 → 47 | 7304 → 9942 | 3589 → 6844 |
| Normal 25k | 2 | 18 → 13 | 33 → 29 | 13 → 12 | 1 → 2 | 2 | 313 → 356 | 840 → 917 |
| Normal 100k | 2 | 212 → 261 | 272 → 268 | 40 → 53 | 20 → 22 | 20 → 23 | 2608 → 3128 | 2749 → 3082 |
| Normal 300k | 3 → 2 | 753 → 883 | 796 → 863 | 122 → 113 | 58 → 46 | 58 → 46 | 8748 → 9817 | 6743 → 6059 |

On **Atomium II**, delivery speed improved early but the total number
of receipts dropped 12% at 100k. Fewer logs (651 → 563), boards
(663 → 582) and grain (241 → 214) entered the economy. There was no
full-flag blockage in the new run. The third farm was founded at
174,760. By 300k total grain was higher while logs (2,198 → 1,759)
and boards (2,213 → 1,778) still lagged. The old run mined no ore
and ended with 286 coal in stores. The grid run mined 172 ore and
spent its coal, produced 112 iron and expanded farther. Overall output
rose only 0.7%. Handoffs more than doubled (42,943 → 89,061).
Longer average construction and slightly slower receipts at 300k
are real costs, despite the lower maximum delay and higher throughput.

On **Der Ring with normal stock**, the grid ended with 684 fewer
territory tiles and 12 fewer pairs of weapons. The mine records show
a coal shortage despite more ore. Coal fell from 363 to 328, neither
run had coal in storage and the grid had 119 unused ore. The next
grid coal mine opened at 301,773. Surface alignment cannot ensure
access to enough fuel. This also illustrates the limits of counting
total output alone. Stone rose from 389 to 895 while weapons declined.
These matched observations cover a single seed. Other starts, opponents
and resource distributions can change the result.

### The delayed bakery

**Baseline reproduction.** On seed 1234 with one crucible, the first
bakery opened at 9,645 after 2,645 ticks. The second at (43, 100)
was founded at 140,680. Its builder arrived at 141,726. The first
material left at 297,136, over 155k ticks after the builder arrived.
The last receipt was at 352,166 and it opened at 352,605. Elapsed
construction was exactly **211,925 ticks**.

**Fresh grid.** The bakery at (29, 69) was founded at 5,320 and
opened at 7,917 after 2,597 ticks. No second bakery was ordered by
375k. At 300k the grid had completed 121 buildings after the HQ
and had one open site. The old run had completed 68 and had three
stalled sites. The higher mean over completed work excludes the
baseline's longest outstanding wait. The new run had 12,561 receipts,
zero failed supply searches and 893 meals by 300k.

**Inherited backlog.** Resume the original 150k state, CRC32
`e8aaa8f8`, with the same three sites, carriers, loads and roads.
At 300k it had 9,714 receipts and 89,323 failed searches. At 525k
the bakery had waited **384,320 ticks** with no supply departure.
One flag was full and 21 wares were recorded as unreachable.
There were 3,219 boards and 189 stones in stores. The building is
on row 100 so its gate is on row 101. The HQ gate is on row 68.
No sequence of legal pairs can reach that gate directly. No bypass
was found via other intersections. Of the 100 inherited roads, 33
were two steps, 19 three steps, 19 four steps and 29 longer, up to
17 steps. All 67 exceptions predate the change. The final controller
added no roads in this replay. No load or road was moved by fiat.

An intermediate run added 51 links, largely for geological surveys,
and still had all three sites waiting at 375k. The final policy defers
new survey branches under simultaneous construction saturation and
full-flag pressure. Existing flags can still serve a geologist.
This saves helpers but leaves a serious limitation on this old save.
The earlier experiment with irregular links is outside the final rules.

## Continuation and historical saves

Both new Der Ring 50k checkpoints resumed to the same 100k CRC32 as
their uninterrupted runs (`e564f923` for one crucible and `289216e3`
for normal stock). A longer shuffled four-seat control used to assume
that the early v8 Free Play record still described a peaceful game at
100k. This run already required v10 evacuation state. The test now
checks the presence of that prefix against HQ losses, shelter searches,
wandering workers and remains, then checks the inner version against
the battle and loss ledger. It still requires v8 at 5k. At 100k the
rivals had 61, 63 and 62 buildings. The test checks the restored
campaign and full checkpoint, all 512 subsequent steps and the final
checkpoint. Only the test changed, with no change to the format or codec.

The 13 optional private comparisons with available checkpoint copies
produced seven passes and the same [six historical failures](M016_8A_VERIFICATION.md#separate-historical-failures)
on both binaries. The first two observations changed. These replays
include future rival orders. A matching save format does not freeze
the AI's earlier decisions. All six assertions remain outstanding.

| Private comparison | Baseline | Grid | Expected |
|---|---|---|---|
| Roman II HQ loss | No catapult at (41, 16) | Gun present but no geologist away at +240 | Both present |
| Roman III coin arrivals | 63,574 and 65,859 | 63,570 and 65,567 | 63,589 and 65,764 |
| Roman IV service digest | 156244288 | 156244288 | 3609680282 |
| Roman IV water route | Staffed | Staffed | Unstaffed |
| Roman IV siege target | (89, 34) | (89, 34) | (90, 43) |
| Roman IV airborne redraw | 112,782 | 112,782 | 115,806 |

No private save, image or original game data is part of the change.

## Verification

Run the [project checks](TESTING.md#installation-checks) from the root
with the German installation and a local FluidSynth bank. The ordinary
installation run leaves private checkpoint variables unset. Checks
which require an optional input can return early. The separate historical
run used ten isolated fixture copies. Soldier, dispatch, trade,
archipelago and direct-session private checkpoints were unavailable.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked --no-fail-fast
cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture
S2_FREE_TICKS=100000 cargo test --release --locked --lib free_settlements_resume_and_develop -- --ignored --nocapture
cargo build --release --locked
./target/release/coloniae --inspect 33 38
cargo run --release --locked --example baseline
cargo run --release --locked --example routing
```

Formatting and linting passed. The default tests had 608 passes and
219 ignored. The release installation run had 827 passes, including
the flat control, the three seed tool regression, the constrained
military district and the existing replay checks. The extra 100k
four-player run passed. The 19 additional workloads covered maritime
and trade soaks, replay, viewport, delivery, timber, economy, cancelled
and congested routes, repeated cuts, linked mills, both campaign
examples, the extended Free Play save, frame cost, large economy,
movement and the 120-frame medium matrix at 1× through 16×.
The matrix used a separate Xvfb display.

The release inspection found the large plot at (33, 38) on MISS200.
The clock control completed 1,163,520 ticks. There were 68,862 walking
and 63,372 freight expansions over 256 routing queries per mode.
The native smoke used private XDG paths, Xvfb, `XMODIFIERS=@im=none`,
silent German Roman I and a 640 × 480 window. Dismiss the diary, show
sites, pause, save to slot one and load it with the keyboard. The game
saved tick 22 (CRC32 `bd44cda5`), loaded tick 22 paused and exited
with Escape.

The final Linux release executable had SHA-256
`0c658ad394e17902c0a7812325b4c3da7d0d19bef2f67dadbe46350bc377a153`.

## CPU and repeatability

Repeat the two fresh commands with `S2_AI_SCREENSHOTS=0`,
`S2_AI_TICKS=300000` and separate directories. Run each executable
on its own. The CSV uses those timings. This comparison on an
i5-6300U used the grid run followed by the baseline after competing
compilers stopped. The first timing pass overlapped other builds
and is excluded. All 104 case, build and tick checksums from zero
through 300k at 25k intervals matched the corresponding capture runs.
All comparison fields except time matched as well.

| Run | Cumulative construction CPU ms | Simulation ticks/s |
|---|---:|---:|
| Atomium II 25k | 85 → 133 | 14682 → 7985 |
| Atomium II 100k | 517 → 547 | 9144 → 7819 |
| Atomium II 300k | 1777 → 1578 | 6788 → 6021 |
| Flat 25k | 34 → 60 | 319905 → 207537 |
| One crucible 25k | 38 → 52 | 155024 → 126692 |
| One crucible 100k | 195 → 277 | 26826 → 34067 |
| One crucible 300k | 523 → 1261 | 11905 → 14875 |
| Normal 25k | 42 → 51 | 165715 → 135988 |
| Normal 100k | 234 → 358 | 22984 → 29644 |
| Normal 300k | 894 → 1260 | 13509 → 12892 |

On Atomium II total step time rose from 44.19 to 49.82 seconds
despite lower construction CPU by 300k. The grid was operating 241
roads instead of 89 and processing more than twice the handoffs.
In the one-crucible case, decisions consumed about 2.4 times the CPU
while overall simulation time fell from 25.20 to 20.17 seconds.
The original was repeating large numbers of failed requests. With
normal stock the grid took 23.27 seconds versus 22.21. These are
single paired runs on economies with different workloads. Neither
the throughput improvement nor the CPU effect is universal.
