# M014 · Continuous production supply

26 December 2026 · [Warehouse design](ARCHITECTURE.md#warehouse-departures) · [Gold evidence](ARCHAEOLOGY.md#m014-follow-up-on-independent-gates) · [Widelands comparison](M014_WIDELANDS_COMPARISON.md#continuous-production-supply) · [Intentional changes](DEVIATIONS.md#m014--independent-production-inputs)

## Result on Roman IV

The original save opens with an ore shipment already moving and two
smelters sharing the harbor. The revised scheduler got the next new
load into the older smelter 85 ticks earlier. With ore still available
at the harbor, the missing-ore blocker fell from 296 to 211 ticks
(37.0 to 26.4 simulated seconds). Over the first 10,000 ticks the
plant ran for another 96 ticks. It still finished 14 batches. The two
smelters together made 29 iron in both runs.

After 100,000 ticks both builds had produced 57 iron. The older plant
finished 28 batches and spent 16.13% of the run processing them. Its
last batch started 96 ticks earlier. With no further imports, the long
run includes 80,936 ticks blocked without free harbor ore, up from
80,840. The initial 85-tick gain therefore coexists with **11 more**
missing-ore ticks overall. Neither run blocked on coal. Sustained iron
output here needs another manual delivery or an operating route.

Mean ore reservation wait over the long run fell from 116.26 to
33.15 ticks. Mean reservation-to-departure time fell from 28.44 to
6.67 ticks. Road travel itself rose by about 12 ticks per completed
ore shipment. Across the settlement, receipts rose from 9,294 to 9,341
and output from 6,877 to 6,896 goods. Blocked carrier events dropped
from 345 to 191, while total full flag-ticks increased from 615 to 644.
The counts measure different kinds of congestion.

### What was limiting production

**Observed native behavior.** The control was main at
`3d0cdf4ce32d9da32f61d938e9c7b4d8ba125105`. The unmodified replay
was checked before changing gameplay. The paired measurements use
that implementation with test-only counters and timing spans, then
the unstaged M014 candidate. The control already included the
[earlier replenishment correction](M014_REPLENISHMENT.md). Its
`request_inputs` ran on the 16-frame freight pass, allowed multiple
simultaneous deliveries and did not impose a building-wide lock.
A single successful freight departure ended the pass for the entire
economy. A store could have a production order waiting despite a free
exit, putting off the next grant from that store as well.

**Verified original behavior.** In the reconstructed German Gold
`game/trans.cpp:1104–1123` and `game/orders.cpp:603–651`, the
240-frame scan selects one minimum across stock plus ordered units.
It checks supply later. A first uncovered unit can qualify with another
order outstanding. For a top-up the aggregate order count matters.
At 8 Hz the scan interval corresponds to 30 simulated seconds.
The multiple-order loop and local checks in
`game/orders.cpp:309–329,407ff` and `game/buildings.cpp:690–716`
support independent gates. Exact DOS arbitration between tied orders
remains unverified. No new DOS runtime comparison was made.

**Fixture.** Use a private copy of native v14 slot 4, sequence 31,
MISS203.WLD, Auf hoher See. Tick 69,972, phase 853, payload CRC32
`ab58276d`, SHA-256
`bc415c1cfc512947b84fb5e688679a42d25901ff428def7b56917c2911bf8832`.
The original and the copy retained that digest. The installed files,
save, traces and executables used for comparison stay outside version
control.

* Hafen (8,36), flag 28, has 19 free ore. There are three more at a
  disconnected harbor. HQ (17,28) has 108 free coal and the store at
  (23,28) has 17. Both land coal costs start at 10. Harbor freight costs
  30 to the older plant and 12 to the newer one.
* The Eisenschmelze at (24,22), flag 52, shows 68% productivity,
  zero ore and one on the road, five coal and none on the road.
  The plant at (9,25), flag 173, starts empty with one coal incoming.
  The [original observations](M014_REPLENISHMENT.md#what-happened-at-the-smelter)
  identify the manual voyage bringing 36 ore at tick 70,750. There is
  no repeat order or change to Auslagern.
* At tick 69,983 the control still had orders for the other smelter at
  both the harbor and HQ. Both doors were idle after dispatch. In the
  revision both gates had sent porters. The already travelling ware
  4472 lets flag 52 start work at tick 70,029 in both builds.
* Follow the first **new** ore journey for flag 52. Control ware 4641
  was reserved at 70,111, left at 70,191 and arrived at 70,977.
  Revised ware 4626 was reserved at 69,985, left with porter 1376 at
  70,015, occupied slot 0 at flag 28 at 70,034 and transferred to
  carrier 160 at 70,064. Receipt at 70,892 allowed the next start
  at 70,893, compared with 70,989 in the control. The longer trip after departure
  (877 versus 786 ticks) used up some of the scheduling gain.
* At 70,049 the revision granted ore 4639 from flag 28 and coal 4642
  from flag 49. Both porters left at 70,079. At 70,111 ore and HQ
  coal left together. By 70,735 the older plant had no ore inside
  but all six ore slots were covered. This remaining gap was physical
  travel. Further reservations at that moment would overfill it.

## Demand and ownership

**Authorized engineering and gameplay deviation.** Use the existing
input sets as persistent demand. At an even simulation frame an
affected material can compete for available supply. A two-tick
opportunity gives up to 250 ms of simulated scheduling delay before
consideration, with no fractional ticks, host timer or new game RNG.
It does not guarantee a grant or a launch. Keep the 16-frame porter
opportunity, the 48-frame production rhythm, and the separate phases
for helper generation, military goods, training and rescue.

For each industrial input, subtract stock and counted land deliveries
from its existing capacity. Subtract any valid automatic imports addressed
to that workplace once. A smelter with zero ore and one incoming can
accept five more. With two coal and two incoming it can accept two more
coal concurrently. A mine's alternatives share two meals. Keep any
older surplus until consumed. The existing per-food slot representation
and choice of meal at work start remain intact. A shipyard takes boards
under the selected vessel program. No change was made to the recipes,
equipment, resource extraction, batch durations or worker movement.

Only an industrial grant stages a new ordinary production porter.
It uses one source's next position. A departure frees that position
while the porter and earlier loads continue moving. A workplace-bound
automatic shipment already has custody and can convert to an onward
reservation with the same ID at discharge. A manual or scheduled
cargo addressed to the port becomes local stock only on actual discharge.
Scheduled pickup protects outstanding local production and expedition
needs. Manual orders can still explicitly allocate free goods.
A stop cancels unlaunched production requests. Loads in motion keep
their existing physical recovery rules. A disconnected source,
demolished recipient or obsolete sea claim reopens the relevant room.
The [save rules](NATIVE_SAVES.md#m014-production-demand) require
no new generation of the format.

**Choice of suppliers and fairness.** A disconnected component cannot
supply an input. An uncovered slot precedes a top-up. Then prefer a
staffed workplace, the existing distribution and fill score and an
observed shortage. Rotate equal ranks by the saved departure count.
The current weighted route cost and stable source ID choose among
eligible depots. Physical producers continue to search forward. The
reverse search acts only on free stock. A cost above the current
routing limit can be retried after congestion eases. A high priority
can still win repeatedly. There is no new waiting-age ledger, predicted
ETA, delivery deadline or fixed maximum wait. Long-lived maritime
requests retain their existing age.

## Measurement method

The test starts two runs from the same bytes and acknowledges the
diary in both. Each step compares command outcomes. Checkpoints
must agree before and after restoring the second run at step 1,
every 5,000 steps and at the end. There are 21 checks over 100,000
steps. Values are cumulative from load. The first 10,000 steps
also run separately with detailed tracing. In the next three tables, paired values are
**ore / coal** unless the label specifies another pair. The wait and
latency rows use simulated ticks.

| Measure | 10k control | 10k revised | 100k control | 100k revised |
|---|---:|---:|---:|---:|
| Mean stock | 3.896 / 5.317 | 4.131 / 5.408 | 0.725 / 5.881 | 0.744 / 5.896 |
| Mean inbound | 1.793 / 0.609 | 1.781 / 0.577 | 0.252 / 0.109 | 0.250 / 0.102 |
| Peak inbound by material | 6 / 2 | 6 / 2 | 6 / 2 | 6 / 2 |
| Peak combined inbound | 7 | 8 | 7 | 8 |
| Open slot observed, ticks | 1,014 / 615 | 328 / 136 | 85,916 / 897 | 85,310 / 166 |
| Blocked on missing material, ticks | 296 / 0 | 211 / 0 | 81,136 / 0 | 81,147 / 0 |
| Blocked with free stock at source, ticks | 296 / 0 | 211 / 0 | 296 / 0 | 211 / 0 |
| Batch active, % | 83.12 | 84.08 | 16.13 | 16.13 |
| Mean displayed productivity, % | 93.52 | 94.10 | 21.43 | 21.33 |
| Plant cycles / settlement iron | 14 / 29 | 14 / 29 | 28 / 57 | 28 / 57 |

| Measure | 10k control | 10k revised | 100k control | 100k revised |
|---|---:|---:|---:|---:|
| Grants | 20 / 15 | 20 / 16 | 27 / 28 | 27 / 29 |
| Departures | 20 / 15 | 20 / 16 | 27 / 28 | 27 / 29 |
| Receipts | 18 / 14 | 19 / 15 | 27 / 28 | 27 / 29 |
| Cancellations | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| Open place to reservation | 155.45 / 48.47 | 44.05 / 9.81 | 116.26 / 36.04 | 33.15 / 6.45 |
| Reservation to porter departure | 32.00 / 33.07 | 9.00 / 5.75 | 28.44 / 26.29 | 6.67 / 5.24 |
| Reservation to receipt | 930.44 / 392.71 | 918.53 / 361.53 | 934.07 / 375.89 | 924.26 / 352.86 |
| Departure to receipt | 896.67 / 358.43 | 909.05 / 355.40 | 905.63 / 349.61 | 917.59 / 347.62 |
| Mean free stock at source | 27.258 / 92.659 | 26.733 / 90.944 | 3.085 / 23.150 | 3.025 / 22.958 |
| Mean held stock at source | 0.129 / 0.107 | 0.034 / 0.018 | 0.015 / 0.015 | 0.003 / 0.003 |
| Source exit occupied, % | 15.29 / 25.81 | 15.40 / 26.01 | 9.78 / 4.48 | 10.12 / 4.53 |
| Source flag full, ticks | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |

| Measure | 10k control | 10k revised | 100k control | 100k revised |
|---|---:|---:|---:|---:|
| Goods produced / physical deliveries | 895 / 1294 | 900 / 1312 | 6877 / 9294 | 6896 / 9341 |
| Deliveries per simulated minute | 62.11 | 62.98 | 44.61 | 44.84 |
| Warehouse departures / blocked events | 406 / 345 | 415 / 177 | 2378 / 345 | 2401 / 191 |
| Full flag-ticks | 578 | 329 | 615 | 644 |
| Mean departure queue | 0.985 | 0.256 | 0.270 | 0.224 |
| Peak departure queue | 5 | 5 | 5 | 5 |
| Primary thread CPU, µs/tick | 485.3 | 436.9 | 526.0 | 489.1 |

Stock and inbound are tick-end means. Missing time counts the recorded
material blocker, including time awaiting a carrier. Empty stock while
processing a batch is not by itself starvation. Utilization is the share
of tick ends with a live batch. Displayed productivity is the average
of the native historical percentage. The older smelter completes one
iron per finished batch. Production and delivery totals cover the human
settlement, excluding opponents.

Age each open slot in FIFO order from consumption or cancellation.
Existing deficits start at the save boundary. A grant during the same
tick has zero observed wait. Wait averages cover granted places only.
Unfilled places remain visible in open-slot ticks. Track each new
warehouse ID addressed to the older plant. All 27 new ore orders came
from flag 28. HQ supplied all 28 control coal orders. In the revision
HQ supplied 27 and flag 49 supplied two.
Departure is the first
observed change from reserved to carried. End-to-end and travel time
use only received loads. Exclude the journey in progress at load.
Cancellations here cover these tracked IDs. They exclude unrelated
traffic and the synthetic cancellation tests.

The source columns measure flag 28 for ore and HQ for coal across all
customers. Free inventory excludes unlaunched claims. Exit occupancy
includes workers and other goods. Source availability and cancellation
counts are separate from cargo on a road. A full flag-tick is one
eight-slot flag occupied for one sampled tick. A blocked event is a
carrier waiting on a full destination flag without an exchange.
Headless work advances one tick at a time and has no display debt.
The thread CPU clock encloses the primary step only, excluding the twin,
serialization and sampling. CPU results are host observations.

## Cost of matching

The matching span covers the candidate and grant pass. It excludes
individual wake-bit updates, the idle check, the maritime projection and
the porter turn. Supplier calls are nested inside matching. The old
closure called the supplier even on an empty candidate set. Filtering
by component and actual stock removes many such calls before the graph
search. The drop from 218,244 to 5,406 attempts does **not** represent
that many avoided graph traversals. Across all road users, searches
actually rose by 957 and expansions grew about 0.6% over 100,000 ticks.

| Inclusive scope | 10k control | 10k revised | 100k control | 100k revised |
|---|---:|---:|---:|---:|
| Matching calls | 3,750 | 3,915 | 37,500 | 32,872 |
| Matching elapsed ms | 35.58 | 33.67 | 643.81 | 413.86 |
| Input supplier calls | 11,260 | 890 | 218,244 | 5,406 |
| Input supplier elapsed ms | 18.91 | 12.42 | 265.35 | 135.78 |
| Road search calls | 26,079 | 26,326 | 168,174 | 169,131 |
| Road search elapsed ms | 360.71 | 341.66 | 3,938.89 | 4,158.66 |
| Graph expansions | 812,777 | 821,927 | 4,997,144 | 5,029,266 |
| Worker pass calls | 60,000 | 60,000 | 600,000 | 600,000 |
| Worker pass elapsed ms | 2,469.71 | 2,234.12 | 46,140.28 | 46,253.56 |

The profile uses elapsed time under `S2_PROFILE=1`. Its totals include
both copies and the three economies in the save. The worker pass includes
routing and other spans overlap. Do not sum them. The 100k samples and
the CPU observations above ran during other development work, including
compilation. The 10k profiles were repeated consecutively with no build
or other benchmark running. In this repeat the primary step used
287.5 / 259.1 µs of thread CPU
with instrumentation. Both replays produce the same counts with
and without profiling. These single-host measurements do not establish
a general simulation speedup.

Changed materials can still cause scans of other consumers of that
material. A pass projects the current stores and outstanding reservations.
An unserved component avoids a weighted search. Traffic changes can wake
cost-limited matches. This is most useful when supplies are absent or
disconnected. It does not bound path cost between many reachable sources,
or guarantee fairness to an input repeatedly outranked by others.

## Stress and compatibility checks

* In a synthetic 16-mill settlement each mill receives one grain before
  any receives a second. Cancellation and replacement retain a total of
  16 commitments. Four disconnected industrial districts launch four
  porters on a single pass. A second attempt at those busy gates sends
  none. Weighted grain competition, construction's last boards, abundant
  short-road stock, a severed smelter link and the long Roman IV approach
  exercise different sources of delay.
* An input sweep checks sawmill, mill, bakery, brewery, pig farm, donkey
  breeder, slaughterhouse, smelter, armory, metalworks, mint, four mine
  types and shipyard. A separate twin discards the scheduling cache at
  every tick through stop and restart. A pre-existing mine food surplus
  stays usable. Three kinds offered to an overseas mine stage only two
  meals. Stopping the site releases both at the source.
* Two manual shipments of 40 land at a connected harbor. The failed
  attempt to reload all 40 after the first delivery preserves the
  reservation. The test drives maritime movement separately from the
  two land steps. A scheduled ship with ten ore in port, one already
  reserved and five more needed locally, takes four. A separate six-unit
  automatic booking test releases a claim, replaces it locally and
  transfers the remaining five to the road queue exactly once.
* The installed AKARTE07 chain posts its first depletion letter at tick
  17,037. At 50,000 ticks there are 53 extractions, matched by four
  fish, 21 ham and 28 bread. Both mines exhausted, 26 tools reached
  storage and the rendered and headless runs matched. Native scene
  hashes now reflect the revised traffic and letter timing.
* Rechecked three Roman IV service checksums and five Roman II frontier
  checksums. Weak and strong attacks still took two and three outposts.
  Production can change the shared game RNG history without the allocator
  drawing any random numbers. An immediate single attack in the HQ-loss
  replay now captures at offset 574 with an empty junction. Keep this
  case and also send a single soldier at offset 49, leaving the junction
  loaded immediately before capture at 606. The six-soldier wave still
  captures at 558 and the HQ falls at 883. The later post is acquired
  at 1,645. No combat logic changed.
* A regression in transit time is visible in the Roman III recovery
  fixture. The same two coins reach the promotion fortress at 63,589
  and 65,764, previously 63,551 and 65,399. The longer trip now takes
  39 pickups against 30. The checks still follow the original IDs all
  the way to physical receipt, including a restore at 65,500.

The extended release selection ran 15 tests, followed by both movement
profiles. The 100-mill and cut cases were repeated on both builds.
The other rows use the revised executable's library tests.

| Scenario | Outcome |
|---|---|
| 100 mills, 576 flags, 1,104 roads, 100,000 ticks | All 100 mills built and all 1,104 roads staffed in both runs. Control / revised receipts 1,298 / 1,299, stored flour 430 / 429, exchanges 10 / 8. Both had 20 native round trips, peak 1,211 workers and zero stalls over 2,400 ticks at the end. |
| Mill timing, control / revised | Tick median 0.440 / 0.407 ms, p95 1.863 / 2.044 ms, p99 3.791 / 5.599 ms. Builds ran concurrently with this pair. |
| Mill repeat without compilation | Median 0.221 / 0.197 ms, p95 0.961 / 0.949 ms, p99 1.692 / 1.696 ms. The large tail difference did not repeat. Counts matched the first pair. |
| 15 cuts over 44,010 ticks | Both peaked at 11 unassigned loads, completed 23 deliveries in recovery and ended at zero pending or long-stalled loads. Temporary backpressure on a saturated HQ flag remained visible. |
| Saturated dispatch and clustered timber | Specialist recovery and restored twin passed at 100,000 ticks. All 39 freshly cut logs reached milling and all 39 fresh boards returned. |
| Three cyclic services, 100,000 ticks | Delivery counters 5,200 / 5,200 / 5,200 / 574 / 720. Through cargo, a refused stop, revision of a live plan and rebuilding an intermediate port passed. |
| Competing lines, 100,000 ticks | 9,600 ore, 4,080 coal and 480 boards. Three simultaneous voyages observed. |
| Inland and sea chain, 100,000 ticks | 300 produced, 122 returned, 113 boats, 1,153 deliveries. |
| Der Ring free play, 100,000 ticks | Three developing settlements with 58, 55 and 61 buildings, including continuation checks. |
| Movement profiles | The 16-depot supplier grid retained CRC `1f1e9103` over 256 orders. Pre-staffed grids of 5,000 and 10,000 segments both delivered at tick 33. |
| Installed AKARTE07 economy, 100,000 ticks | 12 buildings, 1,557 receipts, 26 tools returned, two depleted mines and zero long stalls. Final payload CRC32 `1acdc9b8`. |
| Roman II, 100,000 ticks | 28 completed opponent sites, 51 workers, zero rejected commands. |
| Three-service private Roman IV v13 | Ticks 316,234–416,234, 21 restores. Observed legs / loaded legs 94 / 47, 212 / 109 and 161 / 107. Peak cargo five in this save. The full 40-unit cases use synthetic stock. |

## Fullscreen and pacing

Each pair is **control / revised**. Both builds load Roman IV #31 and
pan seven pixels per frame around the home HQ. For each combination,
allow 12 warm-up frames and measure 240 frames with the existing
pacer and sharp scaling on a 1920×1080 X11 desktop. The three
resolutions describe logical game buffers. Speed multiplies accrued
simulation time. Work per frame and exact ending tick can therefore
differ between runs. Peak and final debt measure whole ticks due
after pumping. The [full matrix](M014_CONTINUOUS_FRAMES.csv) includes
ticks, low FPS, worst frames, tick percentiles, CPU, RSS and the sum
of pending ticks over sampled frames. That sum measures persistence
of a backlog and can count a waiting tick more than once.

| Surface | Speed | FPS | p50 ms | p95 ms | p99 ms | Peak debt | End debt | Frames with debt |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 854x480 | 1× | 58.35 / 55.73 | 16.781 / 17.344 | 22.817 / 27.613 | 35.234 / 33.809 | 0 / 0 | 0 / 0 | 0 / 0 |
| 854x480 | 2× | 58.14 / 55.14 | 16.481 / 16.797 | 23.371 / 29.896 | 30.317 / 46.044 | 0 / 0 | 0 / 0 | 0 / 0 |
| 854x480 | 4× | 56.86 / 56.71 | 16.914 / 16.651 | 24.005 / 24.334 | 44.102 / 45.003 | 0 / 0 | 0 / 0 | 0 / 0 |
| 854x480 | 8× | 56.35 / 58.09 | 16.964 / 16.876 | 25.227 / 22.523 | 43.052 / 43.913 | 1 / 0 | 0 / 0 | 2 / 0 |
| 854x480 | 16× | 56.20 / 54.58 | 16.652 / 16.794 | 29.386 / 37.767 | 42.963 / 46.215 | 3 / 5 | 0 / 2 | 11 / 13 |
| 800x600 | 1× | 57.38 / 56.93 | 17.142 / 16.780 | 23.167 / 25.324 | 39.460 / 45.492 | 0 / 0 | 0 / 0 | 0 / 0 |
| 800x600 | 2× | 57.24 / 56.00 | 16.699 / 16.751 | 25.527 / 29.536 | 36.729 / 44.603 | 0 / 0 | 0 / 0 | 0 / 0 |
| 800x600 | 4× | 56.53 / 57.20 | 16.786 / 16.728 | 25.049 / 23.448 | 45.190 / 38.523 | 0 / 0 | 0 / 0 | 0 / 0 |
| 800x600 | 8× | 55.08 / 55.81 | 16.803 / 16.887 | 30.786 / 26.513 | 48.951 / 50.243 | 1 / 0 | 0 / 0 | 2 / 0 |
| 800x600 | 16× | 55.18 / 55.72 | 16.768 / 16.748 | 36.727 / 33.962 | 45.714 / 39.599 | 4 / 4 | 0 / 0 | 8 / 7 |
| 1920x1080 | 1× | 54.77 / 54.10 | 18.643 / 17.843 | 24.168 / 23.841 | 26.713 / 28.031 | 0 / 0 | 0 / 0 | 0 / 0 |
| 1920x1080 | 2× | 58.03 / 56.61 | 16.939 / 17.446 | 21.870 / 23.349 | 24.937 / 28.470 | 0 / 0 | 0 / 0 | 0 / 0 |
| 1920x1080 | 4× | 53.74 / 53.78 | 19.180 / 18.312 | 24.272 / 24.537 | 27.143 / 28.371 | 0 / 0 | 0 / 0 | 0 / 0 |
| 1920x1080 | 8× | 56.50 / 55.15 | 17.390 / 18.141 | 22.618 / 23.734 | 39.083 / 28.194 | 2 / 0 | 2 / 0 | 1 / 0 |
| 1920x1080 | 16× | 49.15 / 47.22 | 20.105 / 20.517 | 28.921 / 29.720 | 35.818 / 46.534 | 4 / 1 | 0 / 0 | 1 / 4 |

Across the 3,600 measured frames per build, 25 control and 24 revised
frames ended with debt. Their sums were 46 and 48 tick-frames. The
control ended two ticks behind in the 1920×1080 8× sample. The revision
ended two ticks behind at 854×480 16×. The other samples finished clear.
Several frame tails regressed, including 854×480 at 2× and 1920×1080
at 16×. There were also improvements at 800×600 at 4× and 16×.
The matrix was recorded consecutively, control first, with no build
or other benchmark running. Background desktop work and thermal
variation remain uncontrolled.

### Longer 16× repeats

The repeat used 1,200 measured frames and ran the revision first at
each size. All four ended with zero whole ticks due.

| Surface | FPS | p50 ms | p95 ms | p99 ms | Peak debt | Frames with debt | Longest run of frames with debt |
|---|---:|---:|---:|---:|---:|---:|---:|
| 854×480 | 56.70 / 56.17 | 16.853 / 16.852 | 26.521 / 27.722 | 44.227 / 39.416 | 5 / 8 | 63 / 60 | 4 / 8 |
| 1920×1080 | 51.01 / 55.78 | 17.954 / 17.300 | 31.893 / 24.359 | 49.826 / 39.637 | 26 / 3 | 38 / 18 | 10 / 2 |

The Full HD slowdown in the short run reversed in the repeat. At
854×480 the longer run still showed a slightly slower p95 and more
accumulated debt (125 / 148 tick-frames). The samples show recovery
under these conditions. They cannot establish a consistent FPS gain
or rule out occasional stalls.

## Reproduction

For the long frame repeat use the same loop with `S2_RATES=16` and
`S2_FRAMES=1200` at 854×480 and 1920×1080.

ThinkPad X270, Core i5-6300U, Intel HD Graphics 520, 16 GB, Debian 13.8,
XFCE/X11 at 1920×1080, kernel 6.12.122+deb13-amd64, rustc 1.100.1.
Use the [installation environment](../README.md#verify) and isolated
private copies. Do not write to the original saves. Repeat each build
from the same input. For the control, apply just the observer in
`src/logistics/tests/replenishment.rs` to the baseline in a disposable
tree. Add test-only `crate::profile::time` spans named `request_inputs`
around its original method and `input_supplier` inside that method's
supplier closure. The initial uninstrumented control also gave the
same economic totals. The control trace had no new target grant on
step one. The final observer distinguishes existing IDs explicitly.

```sh
export S2_DATA="$HOME/Games/siedler2"
export S2_INPUT_SAVE="/path/to/private-copy.s2rs"
export S2_PAN_SAVE="$S2_INPUT_SAVE"
S2_INPUT_TRACE=1 cargo test --release --locked --lib roman_iv_input_trace -- --ignored --nocapture
S2_INPUT_TICKS=100000 cargo test --release --locked --lib roman_iv_input_trace -- --ignored --nocapture
for ticks in 10000 100000; do
  S2_PROFILE=1 S2_INPUT_TICKS="$ticks" cargo test --release --locked --lib roman_iv_input_trace -- --ignored --nocapture
done
S2_LARGE_SOAK=1 S2_MARITIME_SOAK=1 S2_FREE_TICKS=100000 cargo test --release --locked --lib -- \
  --include-ignored --test-threads=1 --nocapture clustered_cancellation_and_demand congestion_soak \
  repeated_freight_cuts linked_mills sustained_iron_ore_route inland_orders_cross trade::cycles free_settlements_resume_and_develop
for size in 854x480 800x600 1920x1080; do
  S2_CASES=campaign-pan S2_RATES=1,2,4,8,16 S2_FRAMES=240 S2_TRACE_CPU=1 S2_TRACE_FRAMES=1 \
    S2_BENCH_SIZE="$size" cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
done
```

The extended command
`cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture --test-threads=2`
reported 422 library, 51 application, 28 installation and one additional
integration test, 502 passes overall. The harness counts early returns.
Two fortress cases lacked the optional Roman II `S2_SOLDIER_SAVE` at
tick 24,570. Their private assertions remain outstanding. Frame and
GL checks ran separately with their opt-in switches.

The release examples ran with the README installation environment.
They covered baseline, routing, replay, viewport, delivery, timber,
economy, motion, all 19 campaign starts and nine frame-cost trials
using the Roman II frontier. All nine agreed on pixel and cue digest
`f1041fe8` and save digest `0693d3ad`.

`cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
`cargo test --locked` (371 passed) and `cargo build --release --locked`
passed. The executable is `target/release/settlers2-rs`, SHA-256
`369615d57d3a7e19a8b790e952bc51b7549a15a59ea27432de6959ade99635c9`.

The Mesa Intel HD 520 readback check passed at 533×333, 971×797 and
1920×1080 with `S2_GL_VERIFY=1 S2_TIMING=1`. The native release loaded
the same save under X11 fullscreen with sharp scaling at 854×480,
800×600 and 1920×1080 using temporary XDG state and configuration.
The first run used the default OPL2 backend, the others used `--silent`.
All advanced at 1× and exited via Escape. Their final observed ticks
were 70,363, 70,029 and 70,000. These checks cover loading and running
the release. The maritime command tests and the existing interaction
tests exercise the shipping workflows. No harbor, font or manual
transport UI was redesigned.
