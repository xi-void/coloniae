# M013 · Reinforcement and construction under load

25 December 2026 · German Gold 1.51 · Native baseline `edc2044`

Two different scheduling defects affected the same warehouse exit.
The Roman III fortress was using the right slider. Its reinforcement
checks repeatedly missed free intervals. In the rapid opening, every
available departure went to the newest backlog of unstaffed roads.
Neither reproducer needed a mouse, a renderer or a stopped simulation.

## Roman III at tick 8,201

**Observed native state.** The most recent matching private copy was
MISS202.WLD at tick 8,201, frame 8,202, v8, 206,725 bytes and payload
CRC32 `45e6de2e`. The layout and settings match the report. The save
precedes the 14:25:32 screenshot. It contains two privates and one
private first class in the fortress. A separate synthetic test starts
with three privates as reported and exactly six available.

| Territorial flag | Nearest opposing military post or HQ on the same continent | Band | Military setting index | Player row | Saved setting | Target for 9 |
|---|---|---:|---:|---:|---:|---:|
| Plain white · Landesinnere | At least 24 steps or absent | 0 | 4 | 5 | 100% | 9 |
| One cross · Landesmitte | 18–23 | 1 | 5 | 6 | 30% | 2 |
| Two crosses · Grenzgebiete | 0–17 | 2 | 6 | 7 | 100% | 9 |

**Verified classification.** The fortress at (23,104), flag 11, is in
band 0. Both `Campaign::flag_bands` for the map and `Posts::adjust` for
demand call `threat` with opposing garrisons and HQs for the current
owner. The effective target is the larger of one and capacity times
percent divided by 100, rounded down. Barracks, guardhouses, watchtowers
and fortresses hold 2, 3, 6 and 9 respectively. A 30% target would have
reduced this fortress to two. The small resident pennants have a separate
four-marker display limit. See the [German source and flag evidence](ARCHAEOLOGY.md#garrison-marks-and-attack-availability).

The only warehouse was the HQ at (25,97), flag 0. Available stock by
ascending rank was 15, 5, 3, 0, 0. A further one per rank was held in
reserve, matching the five desired counts. Weak ranks were preferred.
There were six vacancies, no soldiers on the way and no separate stale
soldier reservation. The route had ten road steps plus the two door
steps. Posts at (32,95) and (28,89) each had one of three, with no route
to this HQ. Neither won the missing six departures.

**Before.** At load the exit was free with two outstanding shipments,
no unfilled roads and no unfilled workplaces. After 6, 38 and 70 ticks
porters launched. The exit reopened at 29, 59 and 94. The old review on
frame 28 modulo 32 tried at 18, 50 and 82. The same pattern continued.
All twenty reviews through +626 returned a busy door, including a
workplace departure covering +550. Each time the next economic order
pass could use the open door before the next retry. This particular
save did eventually recover on its own.

| Event from load, no player commands | Earlier ticks | Revised ticks | Earlier 1× seconds | Revised 1× seconds |
|---|---:|---:|---:|---:|
| First soldier leaves | 658 | 2 | 82.25 | 0.25 |
| First soldier arrives | 850 | 194 | 106.25 | 24.25 |
| Ninth soldier inside | 1,138 | 434 | 142.25 | 54.25 |

**Revised scheduling.** A stamped command still applies in tick and
sequence order. Compare final occupation percentages after same-tick
changes and reconcile changed bands immediately. The regular review
now checks both halves of the former period, frames 12 and 28 modulo
32. It covers the command when due together. Only sides with indexed
posts need a review. Recompute the deficit from the resident, extra
ranks and journeys already heading there. Among competing posts try the
fewest committed soldiers first, then flag ID. The normal hiring search
requires actual stock at a reachable source. Debit the chosen rank only
on departure. A returning soldier is available again on entry to storage.

The same review sees new recruits, completed and staffed sites, changed
borders, reopened roads, casualties and returned ranks within 16 ticks.
Actual departure can take longer. The first occupant of a new post still
comes through workplace hiring. A severed route can send an interrupted
traveler into ordinary recovery. A spare worker ID or a second saved
queue is unnecessary. Existing rank selection, immediate withdrawal with
one left inside, promotion and coin use are unchanged.

A soldier takes the same 192 ticks over this route as before. From
the saved journey's current southeast edge, derive which store exits are
occupied during economic orders and explicit transfers. That prevents
a porter, helper or specialist from starting on top of a soldier. It
also works during the last movement tick and on restore. Inbound
pedestrians need no free outbound slot.

## Two deterministic openings

**Setup.** `src/logistics/tests/opening.rs` uses seed 1234 on a 256 × 32
fixture with the same stores and a slope beside the sawmill. Eleven
commands on ticks 1–21 build the first two roads and place a woodcutter
and sawmill. A stops there. B adds 80 three-step segments to the east
at 16-tick intervals, explicit flags and eight more sites. The 419 total
commands end at tick 1,296. New roads arrive twice as fast as this
one exit can supply helpers. Both runs assert one simulation tick per
step, successful command outcomes and valid inventory and routing state.
The earlier measurements used the same probe against the baseline before
adding the new timing assertions.

| First event in ticks from start | Earlier A | Earlier B | Revised A | Revised B |
|---|---:|---:|---:|---:|
| Carrier departure | 15 | 15 | 15 | 15 |
| Builder departure | 79 | 2,639 | 47 | 47 |
| Planer departure | 111 | 2,671 | 143 | 271 |
| Loaded board porter leaves | 143 | 2,799 | 79 | 79 |
| Board delivered | 234 | 2,889 | 168 | 168 |
| First board used in construction | 237 | 2,925 | 189 | 189 |
| First site complete | 1,101 | 3,789 | 1,053 | 1,053 |

At 8 Hz the revised builder leaves at 5.875 s, the first board arrives
at 21 s and work consumes it at 23.625 s. The first hut finishes at
131.625 s while B is still expanding. The planer waits 16 seconds
longer in B than A. The maximum initial workplace wait, measured from
founding at ticks 9 and 21 to builder and planer departures respectively,
was 90 and 2,650 ticks in the old A and B. It is now 122 and 250 ticks.
These are observed waits under the stated stock and topology.

| Through tick 1,300 | Earlier A | Earlier B | Revised A | Revised B |
|---|---:|---:|---:|---:|
| Exit starts including freight | 12 | 41 | 12 | 41 |
| Worker hires excluding porters | 6 | 41 | 6 | 35 |
| Road vacancies left | 0 | 41 | 0 | 53 |
| Workplace vacancies left | 0 | 10 | 0 | 6 |
| Peak combined vacancies | 3 | 51 | 3 | 59 |
| Longest gap between starts, including idle time | 640 | 32 | 560 | 32 |

The active exit launched every 32 ticks throughout both runs. The
revised flow trades some road staffing for actual construction. At
tick 6,000 all roads were staffed in both cases. Both quiet runs had
two finished buildings and zero workplace vacancies. B improved from
four to five completions, with two workplace vacancies in each run.
Total hires by tick 6,000 were 95 and 96 respectively.

### Why continued commands matter

**Reproduced native behavior.** The former fixed order gave road hires
first access at every pulse. Busy gates then prevented workplace
dispatch and even the opportunity to request a construction material.
A road backlog could sustain this indefinitely. Separate global passes
for boards before stone could also let later board requests repeatedly
pass an assigned site's stone.

**Audit.** Ordered edits maintain road needs, vacancies and reservations.
Topology changes can reroute waiting wares and removing a route can
interrupt an assignment. Extending an unrelated branch does not reset
the frame, recreate all worker requests, empty the freight queue or
postpone an existing reservation's timestamp. On each real topology revision,
`Logistics::edit` checks retired segments and `reroute` does revisit
all undelivered flag cargo. Only a changed next hop cancels its pickup
claim. That broad work is a possible cost in a much larger network.
The delayed opening reproduced even before any cargo reached a flag.
There is no construction timer tied to mouse release.
The host's bounded pump retains elapsed debt. These results isolate
dispatch as a sufficient cause. They cannot exclude additional host
latency in a particular video frame.

**Intentional engineering deviation.** On the existing 16-frame
orders pass use the saved tick to rotate first access over seven
32-tick turns. In order these favor roads, workplaces, freight, roads,
pack animals, field orders and return collection. Two passes cover
a typical worker crossing. Seven turns also avoid repeatedly missing
the same class when alternating departures are 48 ticks apart. Each
other service can still use any remaining free exits in ordinary order.
An idle class never delays the next ready class. Extra roads cannot
restart this rotation. When carriers alone compete with an eligible
workplace or porter at a continuously used ordinary exit, each gets a
first opportunity during a 224-tick rotation. Older eligible vacancies
retain stable flag order within a class.

Construction demand now joins the existing queue on busy passes too.
Orders keep their source, ware identity and intake reservation. Consider
the union of board and stone consumers in stable flag order, preferring
boards within one site. Flag order is a deterministic tie break and
can differ from site creation order on a pre-existing flag. Freight
still needs a route and room at its source flag. No speed, helper
limit, road complement, donkey upgrade, material cost or flag capacity
changed. Shortages, earlier work, unreachable stores and backpressure can
still delay departures.
See the [design](ARCHITECTURE.md#warehouse-departures) and
[trade-offs](DEVIATIONS.md#m013--competition-for-a-warehouse-exit).

## Original behavior and ordinary play

**Verified original behavior.** The [order handlers](ARCHAEOLOGY.md#m013--the-warehouse-exit-and-the-roman-iii-fortress)
put helpers, donkeys, workplace staff, scouts, geologists, soldiers and
wares through a shared selection of aged orders. Initial preference
for road assistance still permits other eligible orders to run. A
builder order with a source can create requests for the cost of the
building even when the exit is busy. Native demand still starts on
assignment. The native scheduler emulates competition without Gold's
active record ceiling or individual priority arithmetic.

**Observed in DOSBox.** Used a disposable copy of German Gold 1.51
under DOSBox 0.74-3, dynamic core, fixed 50,000 cycles, no audio.
Started Roman I, *Es geht los*, dismissed the diary and enabled the
building aid. Placed two woodcutter sites southwest and east of the tent.
Connected the southwest site by a long detour, then the eastern site
directly. Split the detour twice while the settlers were on the road.
The original executable SHA-256 matched the [verification record](M013_VERIFICATION.md).

**Observed in native fullscreen.** Started through Römische Kampagne,
Kapitel spielen and Fortfahren. Used the same two sites, a nine-edge
road west around the first hut and a two-edge connection to the east.
In the timed repeat, took the first link as time zero. Estimates below
are wall seconds from sampled screen images at normal speed. The first
visible worker is identifiable before the exact profession is clear.

| Visible event | German Gold | Native |
|---|---:|---:|
| Worker emerging from HQ | about 3 s | about 3–4 s |
| Eastern road completed | about 13 s | about 12 s |
| Two new junctions | about 21 and 27 s | about 19 and 25 s |
| Board on HQ flag | about 39 s | about 13 s |

Both showed departures during continued planning. The earlier native
board is a real difference in these samples. No internal DOS order trace,
phase synchronization or tick-matched inputs were available. These are
two Roman I observations, separate from the synthetic A/B measurements.
Gold did not run the private native save. The supplied 109.88 s
`badresponse-360p.mp4` shows walking settlers, action windows and road
extension at 1×. It does not expose the pending requests, gate state or
an exact command stream. The synthetic overload isolates a mechanism,
without attributing every wait in that recording to it.

On another ordinary Roman I run, used the action windows to add a third
woodcutter and connect it while boards were moving. All three buildings
completed. The session returned to the menu at tick 2,708. A diary entry
paused play until acknowledged. The 1×, 2×, 4× and 8× measurements
included 7.99, 16.00, 32.01 and 64.06 ticks/s respectively with zero
debt in those samples.

**Roman III fullscreen.** The native release ran on an isolated Xvfb
screen with a measured client area of 854 × 480 at (0,0), sharp scaling,
silent audio and separate configuration and state directories. Opened
the Festung inspection with three soldiers. Switched speeds with V and
watched the count reach nine without changing military settings. After
the fill, opened Hauptauswahl and Militär. One decrement on row five
reduced the visible strength to eight immediately. Restoring that row
returned the garrison to nine after travel. Exited at tick 10,996.
This verifies the native X11 fullscreen path on a virtual screen.
Physical monitor presentation was outside this check.

| Speed | Target ticks/s | Sample ticks/s | Debt at sample |
|---|---:|---:|---:|
| 1× | 8 | 8.00 | 0 |
| 2× | 16 | 16.20 | 0 |
| 4× | 32 | 31.95 | 0 |
| 8× | 64 | 62.74, then 64.12 | 4, then 0 |

An optimized build was compiling concurrently. These are short
three-second host windows. The conservation and continuation checks
below use simulation ticks independently of display throughput.

## Regression coverage and reproduction

* `flag_band_selects_the_only_effective_slider_at_every_setting` moves
  the rival HQ through distances 25, 20, 15 and back to 25. For each
  of the four kinds it takes every slider step down from 100% to zero
  and back up. The other two rows stay at maximum. Check both the
  rendered classification input and the eventual inside population.
* `reclassification_and_casualty_restore_demand_while_a_site_is_supplied`
  moves a post from middle to frontier during construction and removes a
  soldier. It checks the count including losses, journeys and available
  stock every tick, then requires nine inside and material used on site.
* `three_privates_reach_nine_while_the_hq_dispatches_boards` exercises
  a single busy gate with eight board orders and no further commands.
  `three_recruits_refill_after_reserve_release_training_and_reconnection`
  checks a cut road, restoration, one real recruitment kit, a held rank,
  release and a demand increase before the withdrawals reach the HQ.
  The shared-HQ test still fills ten competing fortresses and resumes
  twice. Existing tests also cover rank choice and promotion.
* The optional Roman III replay recorded six departures at +2, 50, 98,
  146, 194 and 242 and arrivals at +194, 242, 290, 338, 386 and 434
  in this run. Sixteen porters used the exit by +640. Compared the
  uninterrupted 1× checkpoint with 2×, 4× and 8× batches restored at
  +5, +40 and +200, including the first doorstep. All four ended at
  8,841. The test checks physical exclusion, capacity and progress.
* The specialist gate test now expects one porter before the fourth
  field worker when the flag has room and freight is pending. All four
  leave by tick 176. A full flag or absent freight retains the original
  deadline at 144. The board and stone test verifies that later board
  demand cannot bypass the assigned mill's stone.
* The four-player Der Ring regression used to save at 16,543. In the
  revised economy the first rival demolition loss occurs at 21,429.
  Save at the first actual loss within 30,000 ticks, retain the v9
  and army assertions and compare the next 4,000 ticks across restore.

Use the [installation variables and full check list](../README.md#verify).
For the private case set `S2_OCCUPATION_SAVE` to an isolated copy of
the v8 file above. The public tests need no personal world.

```sh
cargo test --locked --lib -- opening occupation --nocapture
cargo test --release --locked --lib miss202_inland -- --ignored --nocapture
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked --no-fail-fast
cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture
cargo build --release --locked
S2_LARGE_SOAK=1 cargo test --release --locked --lib -- congestion_soak linked_mills --include-ignored --nocapture
S2_SESSION=2 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign
S2_FREE_TICKS=100000 cargo test --release --locked --lib free_settlements_resume_and_develop -- --ignored --nocapture
S2_TIMING=1 target/release/settlers2-rs --fullscreen --resolution 854x480 --scaling sharp --silent --load "$S2_OCCUPATION_SAVE"
```

## Installation regressions and economic trade-offs

These scheduling changes moved some **native** checkpoints. Keep the
earlier [dated campaign checks](M013_VERIFICATION.md#campaigns-and-persistence)
as historical results. No rendering, asset or placement code changed.

* In the ordinary store export test the road still upgraded at 20,683.
  Freight took an intervening exit. The first moving donkey load was at
  20,742, 32 ticks later than before. The test still checks age 99,
  stock, single animal assignment and continuation with cargo.
* On the original timber map the first fresh board now comes from
  (28,41) and arrives at 3,499 instead of 3,360. Traced the woodcutter,
  log carrier, carpenter and board carrier, including the board ID.
  The two sites still consume four boards and two stones. Three trees
  have fallen and two logs have been used. Two logs have reached storage
  at this checkpoint, with 24 logs in the depot. Kept all prior frame
  times and added seven samples for the revised work and travel phases.
  Compared the panned renderer with fresh redraws and an unrendered
  replay before recording revised native hashes.
* On AKARTE07 the changed worker positions and production changed the
  later frame hashes. The 50,000-tick control still requires 12 staffed
  buildings, exhausted mines, balanced meals and extraction, actual
  tool returns, depletion mail and zero stalled shipments. The checks
  with and without the mailbox button and the independent renderer
  comparison remain in place.
* In the Roman I command plan, (28,40) still holds a tree on tick 6,004.
  With the forester command delayed, the felling stages began at 9,397
  and a small site appeared at 9,412. In the revised test the forester
  uses the open tile one step west at the original time. The same seven
  barracks and diary entries lead to victory at 49,633. Compare the
  restores at 22,000 and 49,600 through the gateway.

## Release verification

Debian 13 x86-64, Core i5-6300U. Formatting, strict all-target Clippy,
the locked build and all 266 active regular tests passed. The other
98 ran in the release suite with the installation, external sound bank
and four optional private campaign copies. **364 passed, zero ignored**
including 288 library, 48 desktop, 27 installation and one routing test.
The release executable is `target/release/settlers2-rs`, 5,667,232 bytes,
SHA-256 `bc62d2174eea709ffe27cbedeeaf582e8f2a0cd5c1af6a093d4598b8d52fc4fb`.

* All eight README examples passed. The campaign audit ran ten Roman
  chapters and nine World maps with zero rejected commands. AKARTE07
  made 811 deliveries and returned all 26 tools. No shipment was stalled
  at any of the five 10,000-tick samples. The clustered cancellation test
  finished all ten sites with 39 fresh boards stored.
* The command tick for a simultaneous decrease at 40 fortresses measured
  0.418 ms median and 1.105 ms p95 over 31 attempts. The one-fortress
  median was 2.39 microseconds. These are command costs on synthetic
  territory, separate from full campaign tick times.
* At 100,000 ticks Roman II remained in play with 27 of 27 computer
  buildings complete, 50 workers and zero rejected commands. Tick
  median and p95 were 22.7 and 155 microseconds. Der Ring resumed and
  continued through 100,000 ticks with 49, 55 and 56 buildings and
  104, 115 and 121 workers across the three opponents.
* The 100,000-tick congestion run passed its specialist accounting,
  freight and continuation checks. The mill grid ran 100,000 ticks
  with 576 flags, 1,104 staffed roads, 1,209 peak workers, 58 exchanges,
  20 save checks and 16 queued orders at the end. No ware was stuck
  for 2,400 ticks in storage, on a flag or in hand at the final check.

| Seed 1234, one HQ serving 100 mill sites | [Earlier M013](M013_SAVE_INTEGRITY.md) | Revised |
|---|---:|---:|
| Finished sites at tick 100,000 | 46 | 38 |
| Deliveries | 1,170 | 1,459 |
| Flour in storage | 424 | 638 |
| Final stalled shipments | 0 | 0 |

**Observed trade-off.** Starting mills sooner brings grain demand and
outbound flour into competition with later sites. The revised run
completed six mills by tick 10,000 while many roads were still vacant.
The former carrier-first schedule needed over 35,000 ticks just to
launch 1,104 carriers from this gate. At ticks 60,000 through 100,000,
the new completion counts were 26, 31, 33, 35 and 38. The last window
had 216 deliveries. The heavier production flow leaves eight fewer
finished sites at the cutoff. This run demonstrates continued progress
under load. It does not establish a completion deadline for every site.

| Mill grid, wall time per tick | Median | p95 | p99 |
|---|---:|---:|---:|
| Earlier M013 save integrity report | 0.595 ms | 2.201 ms | 4.080 ms |
| Revised with concurrent checks | 0.902 ms | 4.451 ms | 12.663 ms |
| Revised standalone repeat | 0.962 ms | 4.549 ms | 8.568 ms |

The repeat used `S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture`.
The two revised runs matched at every 10,000-tick checkpoint, including
the outstanding order counts. The standalone run used a peak 14,120 KiB.
Its 128 final route queries took 0.828, 2.152 and 2.454 ms at the same
percentiles. Wall times were slower than the historical sample. The host
one-minute load average was 22.65 when the repeat started. Both live
workload and system load differ from the earlier run, so the part of
the slowdown attributable to scheduling remains unresolved.

**Integrity and scope.** Tested from isolated copies. All 28 original
save, backup and metadata files retained their initial SHA-256 digests
and matched the copies byte for byte. Reviewed the modified and new
Rust and Markdown files. No reference code, external data, private
fixtures, media, credentials or binaries were added to version control.
No save layout changes. The executable remains a local build product.
M013 remains open.
