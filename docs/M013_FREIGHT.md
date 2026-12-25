# M013 · Stranded freight in Roman III

25 December 2026 · Native baseline `a4d1683` · German Gold 1.51

**Both stranded coins reached the enabled fortress at (23,104) without a
command.** Load the existing game normally. The correction takes effect
in memory. The save on disk does not need conversion.

## The two coins

**Observed native state.** A private copy of manual slot 7 matched save
number 24, `DATA/MAPS/MISS202.WLD`, tick 63,124, v8, 895,470 bytes and
payload CRC32 `3eec356a`. The 17:36:49 screenshot shows a coin between
two disconnected fortresses. Flag 211 is the only intermediate flag
holding a coin in this state. Coordinates and slot indices below are
zero-based. Flag positions and the buildings northwest of them differ.

| At tick 63,124 | Pictured coin 3605 | Other coin 3470 |
|---|---|---|
| Source | Mint (23,101), flag 25 (24,102) | HQ (25,97), flag 0 (26,98) |
| Physical custody | Flag 211 (57,72), slot 0, seven free | Flag 0 (26,98), slot 0, six free |
| Saved recipient | Fortress (60,72), flag 214 (60,73) | Guardhouse (64,95), flag 227 (65,96) |
| Recipient state | No exits, coins disabled, none stored, one inbound of six places | No exits, coins enabled, none stored, one inbound of two places |
| Last progress | 62,087, idle for 1,037 ticks | 58,850, idle for 4,274 ticks |
| Queue order | 34,866 | 32,067 |
| Next road, pickup claim, completion | All absent | All absent |
| In the unassigned set | No | No |

**Inference.** The saved target is the likely original order in each
case. The earlier implementation retained it on road edits. The save
contains the source and current target, with no history of earlier
targets or edits. It cannot establish the exact cut tick or whether
the first failed route check happened on the edit or a later handoff.

All 80 home records and the opponents' 3 and 5 records were inspected
against their own networks. Only these two had the broken combination
of a live order, a nonlocal flag, no hop and no route. Coin 3933 was a
legitimate HQ reservation for flag 11. Bread 3800 had waited 1,130 ticks
but had a route and road 270. Fresh grain and timber still with their
producers had no downstream order yet. Age alone would misclassify these
cases. On the old build, a command-free continuation to tick 67,124
left both coins in the same slots with unchanged progress and claims
while other home deliveries advanced from 3,854 to 4,301.

## Destination search and outcome

The only reachable, ready garrison accepting coins with remaining demand
was the fortress at (23,104), flag 11. It had zero stored and one inbound
against capacity six. The reachable guardhouse at (62,63) was still under
construction. Flag 11 competed with storage using the usual distribution
score. The following reverse freight searches use the load at tick 63,124.
Costs include congestion. Carriers choose a new hop at each handoff.

| Candidate | Accepts a fresh coin | From flag 211, cost / roads | From flag 0, cost / roads |
|---|---|---|---|
| Fortress 11 | Yes | 81 / 39 | 10 / 5 |
| HQ 0 at (25,97) | Yes | 71 / 34 | 0 / 0 |
| Store 145 at (39,77) | Yes | 48 / 14 | 34 / 14 |
| Store 125 at (14,79) | No | 66 / 31 | 40 / 19 |

**Observed native continuation.** Resume released the two obsolete inbound
units and kept the slots, IDs, origin and last movement times. At the
first dispatch phase both coins won a place at flag 11. Its inbound
count then included the earlier shipment. No road edit, military setting,
storage policy change or synthetic dispatch was used.

| Event | 3605 | 3470 |
|---|---|---|
| New order and first road | 63,196, road 279 | 63,196, road 27 |
| Pickup claimed | 63,199 by worker 1124 | 63,199 by worker 926 |
| Lifted from original slot | 63,216 | 63,218 |
| Actual pickup legs | 30 | 5 |
| Entered stock at fortress 11 | **65,442** | **63,567** |

The test follows both IDs until receipt and checks the stock increment
on each arrival. The initially reserved 3933 arrived separately at
63,450. Re-encoding and resuming at the starting tick, at assignment,
during pickup and during travel yielded equal checkpoints through 65,500.
The initial 39-road estimate was never locked in as an itinerary.

## Failure and correction

* In the baseline, `Logistics::reroute` recomputed a road to the existing
  target. A failed search cleared the hop but left the target and inbound
  unit intact. A carrier already moving was outside that loop. A later
  `put` could create exactly the same state. Carriers require a matching
  hop and `redispatch` requires explicit membership in `unassigned`.
  Reload rebuilt that set only from the unassigned marker.
* Edits and successful deposits now share the flag routing check.
  A cut recalls a load on the removed next leg even with a detour.
  Splits preserve valid orders. A failed search from a real intermediate
  flag releases the consumer count, updates demand, clears any pickup
  on both sides and queues the same load. A full flag still requires
  a free slot or a legal return exchange. A worker on a removed road
  uses existing displacement recovery.
* A disconnected unsent order releases stock in place. An outbound
  porter's interrupted load stays in hand until a physical deposit.
  Demolition now uses redistribution even when storage is nearby.
  The periodic search scores the current flag too. A local consumer
  can receive directly from its slot. A local depot retains its door
  and porter requirement. Failed matches stay queued.
* Disabling coins cancels unsent coin orders. A stop alone leaves
  already dispatched, reachable shipments in flight. All fresh choices
  honor the current production, coin and warehouse settings. Reconnecting
  gives a waiting load another eligible route on the next dispatch pass.
  A valid new order does not switch back simply because a former recipient
  has become reachable.

See [Gold handlers](ARCHAEOLOGY.md#m013--freight-recall-and-redistribution),
[architecture](ARCHITECTURE.md#freight-recovery), [D80](DEVIATIONS.md)
and [secondary comparisons](RTTR_COMPARISON.md#freight-interruption).

## Verification

Run the [standard and installation checks](../README.md#verify) with
the German data and optional soundfont. For the private test, set
`S2_STRANDED_SAVE` to an isolated copy outside the checkout. The file,
its sidecar, the screenshot and the DOS session stay outside the project.
Byte comparisons confirmed both source files were unchanged.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
cargo test --release --locked -- --include-ignored --nocapture
cargo test --release --locked --lib miss202_both_stranded -- --ignored --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib repeated_freight_cuts -- --ignored --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture
```

[Freight tests](../src/logistics/tests/buildings/stranded.rs) cover
unsent stock, an outbound porter, a claimed slot, a moving load, an
intermediate deposit, a full flag with a return exchange, a split after
a coin stop, isolation and reconnection, competing customers, direct
local receipt, each of the 31 materials and an old missing-hop record.
The [storage tests](../src/logistics/tests/buildings/management/redistribution.rs)
separate a policy change from a cut and demolition. The private test
requires both coins to enter real stock and the resumed simulations to
agree. It also checks the independent rival economies.

Formatting, strict Clippy, 279 regular tests and the release build passed.
The native executable is `target/release/settlers2-rs` (5,785,360 bytes,
SHA-256 `78e3cfd78409c3317e000598e34fd71b41d89e5f2f3792d1355b5f19def938d8`).
All eight README examples, clustered cancellation, the 100,000-tick
congestion test, 100,000-tick free settlements and a 100,000-tick
Roman II session passed. The latter had no rejected commands.

The installation-enabled release harness reported 387 passes and no
failures, including the private Roman III replay. Six checks returned
early because four unrelated private fixtures were unavailable
(`S2_DEFEAT_SAVE`, `S2_OCCUPATION_SAVE`, `S2_DISPATCH_SAVE` and
`S2_SOLDIER_SAVE`). Those six scenarios remain unverified in this run.
The display tests below ran separately with their opt-in settings.

### Repeated cuts and conservation

The [grid test](../src/logistics/tests/scale.rs) starts at seed 1234.
It alternates cuts to the east and southwest of the HQ after each
3,000-tick run. Every fourth cycle removes both approaches. Each
interruption lasts 160 ticks before rebuilding by normal commands.
The edit commands themselves also take ticks. Replay from the cut must
agree through the interruption. The test checks physical slots, carrier
links, inbound totals and indexed demand at each cut, before and after
reconnection, every 250 steps of normal play and at the end. Grain,
flour, boards and stones balance across inventory, freight, construction
and processing. The final recovery interval lasts 6,000 ticks.

| Measure | 8 × 8 grid | 24 × 24 grid |
|---|---|---|
| Flags / roads / planned mills | 64 / 112 / 16 | 576 / 1,104 / 100 |
| Ticks / cuts | 21,836 / 6 | 44,010 / 15 |
| Deliveries per cycle including the interruption | 13, 24, 52, 63, 67 | 8, 18, 3, 3, 5, 0, 0, 4, 4, 0, 0, 2 |
| Deliveries during recovery | 120 | 23 |
| Peak unassigned during interruptions | 13 | 11 |
| Final unassigned / idle at least 2,400 ticks | 0 / 0 | 0 / 0 |

**Throughput limitation.** Large cycles 6, 7, 10 and 11 had no arrivals.
In their 3,000-tick portions there were 0, 1, 1 and 0 pickups respectively
and one non-HQ flag deposit each. Just before these cuts the HQ flag
held eight wares, 14 records had made no progress for 2,400 ticks or
more, and 654, 571, 300 and 203 roads respectively still needed staff.
No load was unassigned at those samples. Every flag load bound for
another flag had a next road, and inbound counts matched the orders.
The waits cleared in recovery. The economy was still recruiting workers
during the cuts. The test cannot establish the exact cause of every wait
or sustained throughput in a fully staffed economy under repeated cuts.

Without cuts, the same large grid reached 1,459 deliveries, 38 completed
mills, 638 stored flour and 58 exchanges in 100,000 ticks. All 1,104
roads were staffed and no ware was stalled for 2,400 ticks at the end.
The test exercised 20 save round trips. Median, p95 and p99 step times
were 0.638, 2.692 and 8.719 ms, with a 14,652 KiB process high-water
mark. These are measurements under concurrent load. The long uncut
run includes a more developed economy than the interruption test.

### Native play and display

The release ran on an isolated 1920 × 1080 Xvfb desktop with separate
home and XDG directories. A disposable slot contained the original
save and its matching sidecar. From the German title screen, choose
*Spiel laden* and save 24, *III – Der Engpass*. The fortress window
showed changes in stock and rank. The run used normal speed, then the
speed cycle through 16× and back. At tick 65,576, pause, save to a
different slot and reload. The resulting save 25 had CRC32 `6ce09668`.
Play resumed at 1× with 24 ticks in 3.015 seconds and no retained debt
in that sample. Under concurrent load the 16× run accrued tick debt.

```sh
XMODIFIERS=@im=none S2_PRESENT=gl S2_TIMING=1 LP_NUM_THREADS=2 \
  target/release/settlers2-rs --silent --resolution 854x480 --windowed
S2_FRAMES=120 S2_CASES=fresh,medium,pan cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
XMODIFIERS=@im=none S2_PRESENT=gl S2_GL_VERIFY=1 S2_TIMING=1 LP_NUM_THREADS=2 \
  cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
```

The default Xvfb server lacked DRI3. Automatic selection fell back to
MIT-SHM and failed the test requiring GL. Explicit OpenGL on llvmpipe
passed the pixel comparisons at 533 × 333, 971 × 797 and 1920 × 1080.
The frame matrix passed all 15 cases at 120 frames each. The native
session also used llvmpipe. No display code changed. Physical GPU
performance and a matching DOS consignment remain unverified.
