# M014 · Roman IV warehouse replenishment and compact harbor

26 December 2026 · [Gold evidence](ARCHAEOLOGY.md#m014--warehouse-pull-and-harbor-controls) ·
[Widelands and RttR](M014_WIDELANDS_COMPARISON.md#production-input-queues) ·
[Deliberate differences](DEVIATIONS.md#m014--independent-production-inputs) ·
[Ship controls](M013_TRADE_ROUTES.md#one-off-transport)

The candidate in this dated report became the control for the
[continuous supply follow-up](M014_CONTINUOUS_SUPPLY.md).

## What happened at the smelter

**Observed native behavior.** The private v14 save of Roman IV,
**Auf hoher See** (MISS203.WLD), sequence 31, starts at tick 69,972,
frame 853, payload CRC32 `ab58276d`. Its SHA-256 is
`bc415c1cfc512947b84fb5e688679a42d25901ff428def7b56917c2911bf8832`.
The tests used an isolated copy. The save, original resources, traces
and native captures stay outside the checkout.

The older **Eisenschmelze** at (24,22), flag 52, reported 68%
productivity, zero ore with one inbound, five coal with none inbound,
and a missing-ore blocker. Its two limits were six each. The second
smelter at (9,25), flag 173, started with empty buffers and one incoming
coal. The two plants share the same stores.

| Source at load | Flag | Free ore | Free coal | Freight cost to (24,22) | Cost to (9,25) |
|---|---:|---:|---:|---:|---:|
| Harbor (8,36) | 28 | 19 | 0 | 30 | 12 |
| Headquarters (17,28) | 0 | 0 | 108 | 10 | 14 |
| Store (23,28) | 49 | 0 | 17 | 10 | 20 |
| Harbor (14,101) | 73 | 3 | 0 | no road | no road |
| Harbor (40,46) | 82 | 0 | 0 | no road | no road |
| Harbor (39,35) | 120 | 0 | 0 | 37 | 46 |

Costs use the current staffed freight graph and flag loads. A tie favors
the lower persistent source ID. Coal was available independently of
the harbor. All three ships were dedicated to manual use. Two service
definitions remained, with no assigned hull. One manual ship was
already carrying 36 ore toward flag 28. It discharged at tick 70,750.
There was no follow-up sailing order in this experiment.

**Diagnosis.** The old consumer index contained the ore demand on
all 10,000 sampled ticks. Free ore remained at the source throughout.
At the 42 warehouse order opportunities the smelter received 11 new
ore orders. At the other 31, an earlier ore delivery already covered
one place. The single-input selection and building-wide top-up test
left the other places unused. For example, at 70,799 there were 52
free ore and one held for the other smelter, an open harbor gate,
a free flag slot, a reachable road of cost 39 and still only one ore
on its way to the blocked plant. No maritime reservation was holding
the surplus. A compulsory **Auslagern** order would mask this problem.

| Baseline tick | Custody of ore 4628 |
|---:|---|
| 70,079 | Reserved against stock at flag 28 |
| 70,111 | Porter 1372 withdrew it and departed |
| 70,130 | Flag 28, slot 0 |
| 70,160–70,161 | Carrier 160 claimed and collected it |
| 70,199–70,946 | Hand-offs via flags 29, 30, 31, 51, 9, 7, 0, 3, 22, 48 and 32 |
| 70,963 | Final carrier 1282 took the ware |
| 71,023 | Receipt at the smelter, 944 ticks from order and 912 from departure |

The route worked. Its duration was long compared with the order scan
and work rhythm. Making another journey wait for that receipt was the
limiting factor. The [Gold reconstruction](ARCHAEOLOGY.md#m014--warehouse-pull-and-harbor-controls)
also selects one least-filled input on its 240-frame scan. The former
Rust version filtered for available materials first. Fresh production
could already fill other slots in both systems. The measurement above
is from the native game. It does not measure a DOS session.

## Change and checks on accounting

The [freight turn](ARCHITECTURE.md) now considers the existing demand
sets every 16 frames. Each missing material competes separately.
Consumption, receipt, reservation and recovery update eligibility.
At 8 Hz the next ordinary freight opportunity is at most two simulated
seconds away. A grant or departure can still take longer.

* A unit in stock or inbound occupies exactly one place. A queued
  reservation also reduces free stock at its source until the porter
  withdraws it. On departure that hold ends and the physical unit
  travels under its own ID. Existing exports, maritime and expedition
  reservations share the same accounting. Staged and loaded freight
  is outside warehouse stock.
* A warehouse can accept one new industrial order when it has none
  awaiting dispatch and its flag has space. The regular queue still
  admits only one freight departure per turn across the economy.
  This limits speculative claims while several earlier deliveries
  can occupy the road at once. A blocked exit retains its queued load.
* An input with no coverage precedes a top-up. Within a class, combine
  the missing percentage with three times the player distribution
  weight, as for outgoing production. Rotate equal ranks using the
  dispatch counter and stable flag and material order. Choose a
  reachable source by freight cost, then flag ID. This is a deterministic
  tie-break, with no guarantee of equal shares under unequal priorities.
* Check construction first and temporarily deduct remaining accessible
  board costs from the industrial supply view. This leaves resources
  for sites without filling the departure queue with their entire bills.
  Coin and defensive stone orders retain the 240-frame phase.
  Recipes, work steps, capacity, donkey and road service, admission
  rules and the native v14 format are unchanged. New economic outcomes
  can change later RNG state relative to the old executable.

## Matched Roman IV runs

The control is the manual-ship working tree before changing production
requests. The candidate uses the same trace and save. Both run at 8 Hz
from 69,972 to 169,972. The first 10,000 ticks end at 79,972 and are
included in the longer window. Apart from continuing any diary entry,
there is no player input. Each step compares the outcomes against a
second simulation. Full checkpoints agree before and after each of 21
restores, after step 1 and every 5,000 steps. These include the
simulation RNG, inventory, workers, cargo, pending orders, ships, roads,
campaign state and building progress. Equality is within each build.

| Smelter (24,22) unless indicated | Old 10k | New 10k | Old 100k | New 100k |
|---|---:|---:|---:|---:|
| Mean ore in store, out of 6 | 0.0228 | 3.8964 | 0.0042 | 0.7247 |
| Mean coal in store, out of 6 | 1.2190 | 5.3169 | 4.6742 | 5.8807 |
| Mean ore inbound / peak | 0.932 / 1 | 1.793 / 6 | 0.211 / 1 | 0.252 / 6 |
| Mean coal inbound / peak | 0.232 / 1 | 0.609 / 2 | 0.098 / 1 | 0.109 / 2 |
| Ore demand indexed, ticks | 10,000 | 1,014 | 100,000 | 85,916 |
| Coal demand indexed, ticks | 10,000 | 615 | 25,546 | 897 |
| Missing ore, ticks | 2,499 | 296 | 82,356 | 81,136 |
| Of those, with free harbor ore | 2,499 | 296 | 5,926 | 296 |
| Missing coal, ticks | 0 | 0 | 0 | 0 |
| Batch active, % of ticks | 62.00 | 83.12 | 14.40 | 16.13 |
| Mean displayed productivity, % | 77.69 | 93.52 | 21.17 | 21.43 |
| Mean ticks between consumption starts | 950.4 | 692.6 | 956.0 | 682.7 |
| Completed batches of iron | 10 | 14 | 25 | 28 |
| Iron from both smelters | 23 | 29 | 57 | 57 |
| All freight porter departures | 139 | 406 | 388 | 2,378 |
| All freight deliveries | 1,040 | 1,294 | 7,327 | 9,294 |
| Mean unsent queue / peak | 0.392 / 6 | 0.985 / 5 | 0.071 / 6 | 0.270 / 5 |
| Carrier waits at full flags | 0 | 345 | 104 | 345 |

Stock, incoming counts and active batches are sampled at the end of
each tick. Starvation counts the recorded missing-material blocker.
A delivery clears the blocker and the next work phase checks the recipe
again. The display statistic is a rolling productivity measure. Active
time excludes handling the finished product. Consumption occurs once
per successful start. Starts in the new first window were at 70,029,
70,989 and then every 672 ticks through 79,725. The first batch after
the change still had to wait for ore on the road.

The smelter lost 37 simulated seconds to missing ore in the first
window, down from 312.4 seconds. At tick 70,799 it had five ore
inbound. By 70,879 it had six and disappeared from the ore index.
The first new delivery arrived at 70,977. Both inputs stayed within
their six places on every checked tick. The second smelter made 15
iron in the first window versus 13. After 100,000 ticks the split
was 28 and 29, previously 25 and 32. Without more ship orders the
finite stock eventually ran out. In the revised run 80,840 of the
81,136 missing-ore ticks had **no free ore at the harbor**.

### Supply, queues and physical travel

| Store and input | Old 10k | New 10k | Old 100k | New 100k |
|---|---:|---:|---:|---:|
| Harbor mean free ore / reserved | 39.83 / 0.075 | 27.26 / 0.129 | 5.91 / 0.015 | 3.08 / 0.015 |
| HQ mean free coal / reserved | 101.86 / 0.059 | 92.66 / 0.107 | 24.12 / 0.021 | 23.15 / 0.015 |
| Harbor mean departure queue | 0.112 | 0.220 | 0.026 | 0.073 |
| HQ mean departure queue | 0.059 | 0.275 | 0.021 | 0.037 |
| Harbor gate busy, ticks | 690 | 1,529 | 2,790 | 9,775 |
| HQ gate busy, ticks | 363 | 2,581 | 2,223 | 4,480 |
| Either source flag full, ticks | 0 | 0 | 0 | 0 |
| Ore ordered / departed / received | 11 / 11 / 10 | 20 / 20 / 18 | 24 / 24 / 24 | 27 / 27 / 27 |
| Coal ordered / departed / received | 6 / 6 / 5 | 15 / 15 / 14 | 25 / 25 / 25 | 28 / 28 / 28 |
| Mean ore order to receipt / from departure, ticks | 900.4 / 868.4 | 930.4 / 896.7 | 876.1 / 851.4 | 934.1 / 905.6 |
| Mean coal order to receipt / from departure, ticks | 376.6 / 344.6 | 392.7 / 358.4 | 377.3 / 354.3 | 375.9 / 349.6 |

Store reservations and queues include other customers. Order, departure,
receipt and latency rows follow new warehouse ware IDs for flag 52.
Exclude the ore already moving at load and time only completed trips.
Every new ore order came from flag 28 and every new coal order from
flag 0. The initially tied coal supplier at flag 49 remained a valid
alternative. Sampled ore costs in the first window were 24–45 and
24–50 respectively. Coal costs were 10–12 and 10–13. Individual trips
could take longer under load. Overlapping them raised utilization.

### Congestion and economy-wide output

A supplementary replay counted full flags from occupied slots, recorded
increments of the blocked-carrier counter, grouped warehouse ware IDs by
source and customer and compared the production ledger. The old run had
104 failed carrier advances in 104 ticks between 80,609 and 83,932. The
new run had 345 in 271 ticks between 73,716 and 78,853. At most one
player flag was full at once in either run. A flag had eight occupied
slots for 203 ticks before and 615 after. No more blocked advances
occurred in the final 90,000 ticks of the new run.

The second smelter lost 36 ticks to missing ore before and zero after
in the first window. Free harbor ore ran out at 92,159 before and
84,671 after. The manual landing raised physical ore from 17 to 53
before and from 10 to 46 after. All observed ore transfers originating
at this harbor served the two smelters.

**Trade-off.** Additional deliveries include a shift from direct factory
supply to warehouse refills. For example, the store at (23,28) supplied
865 flour to the three bakeries in the revised run. Bakery consumption
of flour and production of bread both stayed at 893. Each store visit
can add a transport leg. There was no corresponding increase in total
production. The sum of the player's ware production counters went from
6,893 to 6,877 over 100,000 ticks. This includes intermediate products.
Output mix changed, including six more rolling pins and three fewer
swords and shields each. The advantage measured here is earlier
availability at underfed producers. The network carries more traffic.

## How to repeat the measurement

Set `S2_DATA` to the installed German data root and `S2_INPUT_SAVE` to a
private copy of the sequence above. The opt-in test checks the map, tick
and CRC. It emits aggregate counters even without a detailed trace.
With `S2_INPUT_TRACE` it also records the first 10,000 ticks of order
and movement events and samples each freight opportunity after dispatch.
These supplier probes show the then-free sources. Use the recorded
order ID and source to identify actual grants. Attribute skipped scans
by matching coverage, demand, supply, gate and queue evidence against
the decision rules. The probes do not create orders. To reproduce the
control, retain the same test and use the pre-change production scan.

```sh
S2_INPUT_TRACE=1 S2_INPUT_TICKS=100000 cargo test --release --locked --lib roman_iv_input_trace -- --ignored --nocapture
cargo test --locked --lib buildings::inputs -- newly_unloaded_ore
cargo test --release --locked -- --include-ignored --nocapture
```

The focused checks cover the following cases.

* A two-segment smelter road carries at least two incoming units of
  **each** input at once. Cut it, resume from an outstanding-delivery
  save, rebuild, and compare continuous and restored branches. Both
  inputs reach six, with quantity conservation and no overbooking.
* A manual shipment lands 24 ore. With an HQ coal order outstanding,
  the harbor can reserve ore for the same building over the ordinary
  road. A subsequent manual request for all 24 is rejected.
* A mill and brewery share two grain. The preferred consumer wins
  the first unit and the uncovered one gets the second. A construction
  site keeps access to its last boards while a shipyard seeks stock.
* The slot test substitutes each recipe on a completed test workplace,
  leaving just one free place at a time. It covers smelters, armories,
  mints, metalworks, breweries, bakeries, mills, sawmills, pig farms,
  donkey breeders, the four mine kinds and shipyards. This isolates
  ordering. Actual work still uses its own production tests. Mines
  continue to consume one suitable meal per successful extraction.

## Harbor and vessel controls

The campaign harbor is now 167×442, down from 167×470 in the initial
manual build. The Gold inventory label area at y=305 is free for
**Angel** and other hover names. The existing inventory and expedition
rows stay in place. **Umbenennen** occupies y=404–427. The harbor
contains neither shipping shortcut. Open an owned ship directly or
use **Ladung** in **Schiffsregister**. Both **Handelsrouten** and
**Waren verschiffen** are on that ship. The register also opens
**Handelsrouten** directly. See the [one-off workflow](M013_TRADE_ROUTES.md#one-off-transport).

The review also excludes full or committed ships from a new pickup,
preserves **Ladung behalten** when redirecting, rechecks a rename
target after invalidation and limits unloading to admitted inventory
space. Automatic freight drops unclaimed requests when no eligible
ship remains. Previously committed cargo stays in physical custody.
The release checks use the installed bitmap art. The native workflow
checks the compact harbor, hover and rename controls and ship actions at
640×480, 800×600, 1024×768, 854×480, 960×540, 1280×720 and 1920×1080.
Manual ship controls have no DOS equivalent.

**Ship portrait follow-up.** The [register reference](M013_TRADE_EVIDENCE.md#ship-portrait-alignment)
uses the sprite hotspot. Center the bounds of the visible sail and hull
instead. With zero or one cargo row the image sits at the center of the
230×162 parchment. Each additional row moves the center up seven logical
pixels. **Schiff** uses the middle of the space between activity and
destination. The installed mouse checks compare the rendered indexed
pixels of every ship span at the intended position for an empty register,
an individual vessel and a 40-ware load at every resolution. They also
check a 24-place mixed manifest at 854×480.

**Native X11 input.** From a disposable copy of save 31, open **M**,
**Schiffsregister**, **Ladung**. Neptun opened both shipping workflows.
The register also opened the route manager directly. Selecting the
harbor on the chart and centering the world allowed inspection of the
actual stock and **Angel** label at (8,36). In a second isolated campaign
at 317,730, ordinary mouse and key events changed a ship to **Minerva 3**,
loaded ten stones and one axe, chose (39,35) with **Ladung behalten**,
saved at 318,026 and loaded Roman III at 8,201. Loading the new Roman IV
slot recovered the same name, destination, policy and 11/40 load.
These input checks used the release before the final portrait adjustment.
In the rebuilt release a fresh run of save 31 opened the empty Neptun
register, switched to Mars with 36 ore, opened **Schiff** and visited the
source chart and route manager. Native captures show the empty portrait
centered and the loaded portrait clear of all three rows of ore.

## Regression evidence

Several earlier installation checks encoded a particular economic
timeline. The first run exposed four library and four integration
mismatches. Each was replayed before changing its reference. Retain the
dated M005–M014 reports as measurements of their original builds.

* Timber on MISS200 now returns the first fresh board from tree (29,41)
  at tick 3,513 rather than tree (28,41) at 3,499. Construction is
  unchanged through 2,685. Sawing completes at 3,165 and 3,501.
  The four custody stages, tree animation, construction bill, worker
  checks and fresh versus cached render comparisons remain. Warehouse
  log stock at first return is 19 rather than 24 as the mill refills.
* The shipyard was the only one of 16 fixed workplace frames to change.
  At tick 14,009 a separate replay found six boards, none inbound and
  14 boats in both runs. The current batch began at 13,437 instead of
  13,629. The frame now also checks the board buffer and boat total.
  The installed 12-building economy retains the dual simulation, cold
  redraw, mailbox, depletion, meal and tool checks with new frame
  hashes after freight begins.
* The Roman I road and building commands reach the same gate, diary
  sequence and victory at 49,553, 80 ticks earlier. The late restore
  still covers the last 33 steps. On the Roman II headquarters-loss
  fixture, one attacker captures at offset 638 with a loaded junction
  at 637. The wave captures at 558, the HQ still falls at 883 and the
  second post falls at 1,725. Checkpoints now include the new boundaries
  as well as the previous samples. The separate frontier replay keeps
  its two victories for the weaker wave and three for the stronger wave,
  fixed comparison ticks, troop accounting and rendering checks.
* The two Roman III coins still travel five and thirty carrier legs.
  They reach the same fortress at 63,551 and 65,399. An independent
  continuation from the Roman IV service save at 36,363 supplied the
  new economic checksums. Each of the three checkpoints in that test
  now also verifies a decoded restore.

### Extended runs

Use the [repository verification commands](../README.md#verify).
The long cases below use release mode and isolated campaign inputs.

| Case | Result |
|---|---|
| 100 mills, 100,000 ticks | 100 built, 1,104 staffed roads, 1,298 receipts, 430 flour stored, zero stalls at the 2,400-tick threshold |
| Repeated cuts | 15 cuts in 44,010 ticks, 23 recovery deliveries, no pending loads or stalls at the end |
| Congested dispatch | 100,000 ticks with recurring orders, specialist recovery and restored twin |
| Installed production chain | 100,000 ticks, 12 buildings, 1,512 receipts, 26 tools returned, two depleted mines, zero long stalls |
| Cyclic maritime services | 100,000 ticks, delivery counts 5,200 / 5,200 / 5,200 / 574 / 720 |
| Competing ore route | 100,000 ticks, 9,600 ore, 4,080 coal and 480 boards |
| Inland orders across water | 100,000 ticks, 1,153 deliveries and all five custody states observed |
| Roman IV three-service continuation | 317,730–417,730, 21 restores and 95 / 121 / 163 observed voyage legs, of which 47 / 63 / 109 carried cargo |
| Free settlements and Roman II | 100,000 ticks each, restored free settlements developed and Roman II recorded no rejected orders |

## Performance method

The physical ThinkPad X270 has an i5-6300U, Intel HD Graphics 520,
16 GB RAM and a 1920×1080 display running Debian XFCE on X11. The
release frame test runs the sharp fullscreen OpenGL path and pans
seven logical pixels per frame from HQ. It starts each rate from save
31, warms up for 12 frames and measures 240 frames. Compare the old
and new release test executables consecutively for each logical size.
Both include the same manual ship work. The campaign pan has all
windows closed and predates the final ship portrait adjustment. The
window-specific checks above cover that change separately.

```sh
export S2_PAN_SAVE="$S2_INPUT_SAVE"
for size in 854x480 800x600 1920x1080
do
  S2_CASES=campaign-pan S2_RATES=1,2,4,8,16 S2_FRAMES=240 S2_TRACE_CPU=1 \
    S2_BENCH_SIZE="$size" cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
done
```

Thread CPU for the headless trace times the primary simulation step
alone. It excludes observation, the twin, save checks and rendering.
Use the paired repeat without detailed printing for cost comparison.
The display benchmark measures wall time per tick, including host
scheduling. Debt counts retained whole ticks after pumping. RSS is
the process resident sample. These short desktop runs are sensitive to
background load, compositor timing and CPU frequency.

### Simulation cost

The consecutive release runs reproduced the first trace's aggregate
measurements in each build at both checkpoints. Timing varied.

| Mean thread CPU per tick | Old | New | Difference |
|---|---:|---:|---:|
| First 10,000 ticks | 356.7 µs | 434.2 µs | +21.7% |
| All 100,000 ticks | 420.6 µs | 449.9 µs | +7.0% |

These are single paired observations on a shared desktop. The initial
traces, taken at different times during development, measured 277.3
and 479.0 µs across 100,000 ticks. Use the paired run to compare the
two builds. The changes in dispatch counts and road work repeat exactly.
The percentage change in CPU time depends on machine load.

A separate 10,000-tick run with `S2_PROFILE=1` counted the same 3,750
freight opportunities across the two simulations and three economies.
Their combined elapsed time inside `send_freight` rose from 10.46 to
81.50 ms, or 2.8 to 21.7 µs per call. This span now includes industrial
orders that used to run outside it. All road searches rose from 22,214
to 26,079 calls and from 693,985 to 812,777 expanded nodes. Time in
those searches rose from 380 to 534 ms. The 60,000 worker updates took
3.28 and 4.06 s respectively. These inclusive spans overlap. More cargo
on the roads has a measurable cost even with the same dispatch cadence.

### Fullscreen campaign pan

At the starting tick the player has 280 workers and the two opponents
have 64 and 74. Each row starts from that state. The rate sets the
amount of simulated time due per real second. The frame count is fixed,
so each row can cover a different number of simulation ticks.

| Logical size | Speed | Build | FPS | Frame p50 / p95 / p99, ms | Tick p95, ms | Debt peak / end, ticks | RSS MiB |
|---|---:|---|---:|---:|---:|---:|---:|
| 854×480 | 1× | old | 58.25 | 16.644 / 23.710 / 36.339 | 1.7810 | 0 / 0 | 178.7 |
| 854×480 | 1× | new | 57.06 | 16.743 / 24.524 / 36.991 | 1.6998 | 0 / 0 | 176.6 |
| 854×480 | 2× | old | 48.41 | 18.713 / 32.823 / 50.758 | 2.7592 | 0 / 0 | 181.6 |
| 854×480 | 2× | new | 55.86 | 16.770 / 26.956 / 50.438 | 2.0479 | 0 / 0 | 180.0 |
| 854×480 | 4× | old | 57.62 | 16.742 / 23.105 / 34.205 | 1.8274 | 0 / 0 | 181.8 |
| 854×480 | 4× | new | 57.70 | 16.546 / 24.164 / 42.157 | 2.7234 | 0 / 0 | 180.1 |
| 854×480 | 8× | old | 51.57 | 17.054 / 35.583 / 52.210 | 3.5157 | 1 / 0 | 181.8 |
| 854×480 | 8× | new | 57.83 | 16.714 / 21.892 / 42.511 | 1.7279 | 0 / 0 | 180.1 |
| 854×480 | 16× | old | 47.94 | 18.167 / 34.677 / 45.463 | 4.0486 | 8 / 0 | 182.2 |
| 854×480 | 16× | new | 57.06 | 16.847 / 25.832 / 32.443 | 2.3927 | 3 / 2 | 180.4 |
| 800×600 | 1× | old | 57.78 | 16.792 / 21.886 / 42.184 | 0.9921 | 0 / 0 | 179.3 |
| 800×600 | 1× | new | 56.25 | 16.892 / 24.548 / 47.811 | 2.5964 | 0 / 0 | 177.0 |
| 800×600 | 2× | old | 57.08 | 16.748 / 22.650 / 52.248 | 2.1296 | 0 / 0 | 181.6 |
| 800×600 | 2× | new | 53.40 | 17.194 / 29.450 / 38.445 | 4.3527 | 0 / 0 | 179.3 |
| 800×600 | 4× | old | 53.54 | 16.783 / 31.388 / 58.952 | 2.3805 | 0 / 0 | 184.0 |
| 800×600 | 4× | new | 58.63 | 16.799 / 21.293 / 26.053 | 1.4730 | 0 / 0 | 181.3 |
| 800×600 | 8× | old | 44.87 | 19.218 / 43.893 / 59.331 | 4.9275 | 5 / 0 | 184.0 |
| 800×600 | 8× | new | 55.81 | 17.017 / 25.830 / 49.162 | 2.1874 | 2 / 0 | 181.3 |
| 800×600 | 16× | old | 50.44 | 17.397 / 34.800 / 43.297 | 2.7158 | 5 / 0 | 184.0 |
| 800×600 | 16× | new | 55.00 | 16.819 / 26.263 / 62.108 | 2.1963 | 14 / 0 | 181.3 |
| 1920×1080 | 1× | old | 48.01 | 19.997 / 28.257 / 31.884 | 1.9437 | 0 / 0 | 185.2 |
| 1920×1080 | 1× | new | 40.76 | 21.088 / 44.384 / 69.570 | 2.8285 | 0 / 0 | 183.2 |
| 1920×1080 | 2× | old | 45.78 | 20.859 / 32.946 / 39.086 | 2.1212 | 0 / 0 | 187.3 |
| 1920×1080 | 2× | new | 46.33 | 21.309 / 29.411 / 34.959 | 1.7317 | 0 / 0 | 185.3 |
| 1920×1080 | 4× | old | 46.93 | 20.570 / 29.658 / 34.742 | 2.2003 | 0 / 0 | 195.6 |
| 1920×1080 | 4× | new | 47.09 | 20.695 / 28.002 / 36.928 | 2.2280 | 0 / 0 | 193.6 |
| 1920×1080 | 8× | old | 41.79 | 22.900 / 33.585 / 42.949 | 2.2479 | 0 / 0 | 195.6 |
| 1920×1080 | 8× | new | 43.92 | 22.571 / 30.118 / 33.166 | 1.8765 | 0 / 0 | 193.6 |
| 1920×1080 | 16× | old | 37.58 | 23.372 / 48.051 / 67.531 | 2.5300 | 40 / 0 | 195.6 |
| 1920×1080 | 16× | new | 43.02 | 22.603 / 31.177 / 38.791 | 1.8607 | 0 / 0 | 193.6 |

At 854×480 the new samples averaged 55.86–57.83 FPS. The 16× sample
ended with two ticks outstanding. At 800×600 the 16× peak of 14 ticks
cleared within the sample, with a higher p99 than the control. Full HD
averaged 40.76–47.09 FPS, with the largest p95 regression at 1×
(28.26 to 44.38 ms). Full HD 16× showed better pacing in this run.
Neither build sustained a locked 60 FPS. The desktop measurements
include presentation and unrelated scheduling delays. Individual
improvements or regressions cannot be attributed to warehouse requests
alone. The headless comparison isolates simulation cost more closely.

A separate 1,200-frame repeat at 854×480 and 16× with
`S2_TRACE_FRAMES=1` checked how the clock recovered. The game advanced
2,901 ticks at 52.89 FPS, with frame p50 / p95 / p99 at
17.260 / 31.760 / 44.826 ms. Tick p95 was 3.1475 ms and RSS was
177.5 MiB. Debt peaked at 15 ticks. Of the 1,200 frames, 80 ended
with some work outstanding. The longest such sequence lasted 10
frames. The final debt was zero. This uses the existing six-millisecond
host pump and retains all pending work.

## Build and verification

The measured M014 build extends `5098a62488dd15cbcf59490353c6aab2da098480`
and the existing manual work. Before the final review the executable
`target/release/settlers2-rs` had SHA-256
`6523eb873d9f49b7b7c8553a5baf9e316b9469f874f4f35fb32ddaad47ca81c8`.

* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `cargo test --locked` passed. The normal harness ran 360 tests.
* `cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture`
  reported 411 library, 51 executable, 28 installation and one
  additional integration test passing. After the portrait change,
  the full installed run with the same options in the debug profile
  passed with the same counts, including the new portrait assertions.
  The two optional private Roman II fortress tests returned early because
  the tick 24,570 input was unavailable. The harness also counts guarded
  benchmark entry points when their environment switches are absent.
* The baseline, routing, replay, viewport, delivery, timber, economy,
  motion, campaign, frame-cost and maritime release examples ran.
  The separate large movement tests passed with profiling enabled.
  The checks used the installed German data, an external SoundFont
  and private copies for the available campaign regressions.
* The optional `gl_pixels` check with `S2_GL_VERIFY=1 S2_TIMING=1`
  passed on Mesa Intel HD Graphics 520 at 533×333, 971×797 and
  1920×1080. The comparison covers RGB, indexed and rotated palettes
  against the CPU output for all three scaling modes.
* `cargo build --release --locked` and native fullscreen smoke checks
  passed. The original slot and its isolated input remained byte-identical.
  Git review found only source and documentation, with no private
  fixtures, screenshots, installed resources or build products added.

## Final review

Two new synthetic cases failed on the measured build.

* With a manual vessel and a second one sailing to collect an expedition,
  automatic exports reserved ore for a ship that could never collect it
  during that order. Excluding the committed pickup leaves the ore at the
  harbor. Other automatic freight continues to use eligible hulls.
* With one ore slot left and two ships arriving together, the manual
  delivery filled the slot and the scheduled delivery overflowed the
  stock counter. Recheck room per item and keep the remaining shipment
  aboard. The test removes one ore by manual order, restores at that
  point and compares both continuations through discharge.

A third case stages a geologist for export at the counter limit. The
quay keeps room for that passenger to return if the pickup is cancelled.
This protection uses the current inventory representation and leaves
the 40-place vessel limit unchanged.

The one-off loading chart now clears route numbering even when opened
from an assigned ship. Back restores the assignment in the ship window.
Clicking to add a unit to a draft after available stock has fallen
leaves the selected quantity intact. The player can reduce it or wait
for stock before committing. The installed three-service workflow also
checks opening and backing out of this chart before leaving a route.

Formatting, strict all-target Clippy and all 363 regular tests passed
after these fixes. With `S2_MARITIME_SOAK=1`, the debug library test
binary ran the filters `inland_orders_cross`, `sustained_iron_ore_route`
and `trade::cycles` together. All ten checks passed. The three
100,000-tick runs reproduced the delivery totals in the table above
for inland orders, competing ore freight and cyclic services.

The reviewed `cargo build --release --locked` executable has SHA-256
`579f18cb26aad80bcab27d7c7f1b65aa6f8bd869f38891982aa62918bc1de6fe`.
The native X11 smoke test used the disposable Roman IV input at tick
69,972 in an 854×480 window with sharp scaling and audio disabled.
**M** opened **Hauptauswahl**. At 1× both three-second samples
recorded 24 ticks, 58 fps and zero debt. The input copy still matched
the original save byte for byte.

The installed debug run with
`cargo test --locked --no-fail-fast -- --include-ignored --nocapture`
reported 494 passes and zero failures (414 library, 51 executable,
28 installation and one other integration test). This includes the
Roman IV one-off order, route migration and mouse checks. As above,
the harness counts two early returns for the unavailable private
Roman II fortress save and benchmark entry points with disabled switches.
