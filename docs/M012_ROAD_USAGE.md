# M012 road staffing, congestion and automatic upgrades

**Finding.** A new land segment requests one human carrier. Gold promotes a normal road after **100 qualifying uses net of decay** and requests a pack donkey. A full flag by itself triggers neither promotion nor extra human staffing. A new segment created by splitting a road can need its own carrier. A porter walking between a warehouse and its flag also has a different job from a carrier assigned to a segment.

This is an investigation for the M012 dispatch corrections. Automatic promotion and a working donkey on a segment remain gaps in the native simulation. The evidence below uses the [archaeology report's S and D references](ARCHAEOLOGY.md#evidence-and-scope). Source locations are relative to the supplied reconstruction.

## What counts as a use

| Mechanism | Reconstructed Gold evidence | Consequence |
|---|---|---|
| Initial state | `include/g_way.hpp:8–28`, `game/g_way.cpp:51–63,127–161` | Each segment has a grade, busy bit, carrier count, order, byte of routing load and separate 16-bit age. Age and load start at zero and persist in saves. |
| Entering a route | `game/aimer.cpp:495–524`, `FIGURES::Enlist` | A walking figure successfully taking up a leg of a route counts once when assigned to that segment. This includes traffic without freight. |
| Collecting a ware | `game/road_carrier.cpp:269–288,371–380`, `FIGURES::RunCarrier` | A successful ordinary pickup changing from `CS_TOFLAG` to `CS_CARRYING` counts once. Failed pickup, individual steps and the direct reverse-ware exchange have no such call. |
| Promotion | `game/trans.cpp:875–893`, `game/g_way.cpp:20,90–99` | `TRANS::UseRoad` returns immediately for an outstanding road order. Otherwise `G_WAY::Tick` increments only normal roads. At 100 it changes grade, preserves the busy bit, updates the map, promotes each normal endpoint and places one donkey order at the first endpoint. Water flags keep their type. |
| Decay | `game/trans.cpp:76,1096–1142`, `game/g_way.cpp:327–337` | After figure updates, every live normal road with positive age loses one when `(frame + 1) % 500 == 0`. The incremented frame wraps at 11,520. Decay therefore occurs at 499 through 11,499 in steps of 500, with 520 ticks across the wrap. A promotion on a decay tick takes effect first. |

Neither elapsed time alone nor a count of completed deliveries reproduces this. The automatic path has no explicit terrain or minimum-length test beyond road grade. The construction checks for a manually selected donkey road in `game/terrain.cpp:878–891` do not run in `UseRoad`. The map update precedes any donkey arrival. `game/flagpics.cpp:40–65` selects distinct national flag and shadow graphics for this grade.

### Independent German installation check

Read-only inspection of the installed German V1.51 `S2.EXE` matched the [recorded SHA-256](ARCHAEOLOGY.md#evidence-and-scope). For this build the first LE code object starts at virtual address `0x10000` and file offset `0x93600`. The following addresses are virtual.

- At `0x2938c` the code checks normal grade, increments a word, compares with decimal 100 and changes the low state bits from 1 to 2. At `0x26820` the order guard precedes that call, followed by the two endpoint checks and a figure order for job 29, source 3. See `include/game.hpp:89` and `include/carrier.hpp:12`.
- The two direct relative calls to `0x26820` in this code object are at `0x357c4` and `0x38c5a`, matching the carrier and walker paths. At `0x27280–0x27297` the frame-plus-one modulo 500 test calls `0x2990c`, which decrements nonzero age on live normal roads.

These are static binary checks. No timed DOS playthrough establishing the first visible upgrade or the outcome of every interrupted donkey trip was captured for this report.

## Orders, travel and capacity

1. `game/trans.cpp:386–390` requests one helper for a land segment or one boatman for water. The upgrade reuses the order field for a donkey. The assignment sequence limits ordinary staffing. The raw count increment in `game/g_way.cpp:166–170` has no safety check of its own.
2. `game/orders.cpp:112–140,256–328,472–562` assigns both helper and donkey orders initial priority 70. Every 16 scheduler frames a ranked subset is considered. `FindFigure` in `game/range.cpp:340–388` searches from the order flag and allows a store on that same flag for road requests. It tests store readiness and inventory. The figure search uses neither the ware load penalties nor the water traversal option.
3. `game/inventory.cpp:351–360` requires an actual donkey in stock. `game/buildings.cpp:873–885` directs a bred animal toward storage when possible. `BUILDINGS::SendFigure` at lines 656–685 checks the store's departure state (`BLD_HOME`) and removes stock after successful dispatch. Busy stores can delay the request. Eight wares on the flag are absent from this test. `REQ_DONE` means a figure was dispatched. The road still holds the order until arrival.
4. `game/aimer.cpp:114–158` matches the arriving figure's order against the adjacent roads, clears it, sets the carrier type and endpoint position, marks the road busy and increments its count. The donkey joins the existing human. `game/road_carrier.cpp:74–102` separately creates a house porter for an outbound ware.

**Congestion affects freight.** The flag capacity is eight (`include/g_flag.hpp:10,44`). At a full intermediate flag a loaded carrier waits before arrival unless there is a possible reverse pickup. A load for the destination building follows the house delivery path (`game/road_carrier.cpp:256–268,303–380`, `game/houseaimer.cpp:158–169,240–258`). Maintaining one identity through the exchange matters. The reconstruction flags a missing transport-state update on swap at line 376.

**Routing load is separate.** A waiting or repositioning carrier checks for jobs when `(figure ID + gameTime) % 3 == 0`. A successful choice adds one to usage, an unsuccessful choice subtracts ten, bounded to 0–255. A busy road contributes usage to a load-aware search, otherwise ten. A flag with more than four wares contributes its count minus three. See `game/road_carrier.cpp:104,157–171`, `game/g_way.cpp:183–208`, `game/g_flag.cpp:131–137` and `game/range.cpp:192–196,328`. Reserving a job can change routing load before the pickup has earned any age.

## Boundaries and native follow-up

- **Topology.** `game/g_flag.cpp:445–622` copies grade and age to both halves, redistributes figures by position and reconciles orders. It tracks need per half. Exact staffing when a donkey and human separate during a split deserves a DOS comparison. `game/trans.cpp:497–516` interrupts figures on removal. `game/chaot.cpp:90–106` distinguishes a road donkey from a helper but handles house carriers differently. Preserve actual profession and identity through interruption. Do not copy questionable loss or conversion paths.
- **Secondary comparison.** In [the pinned s25client](RTTR_COMPARISON.md#scope-and-provenance), `libs/s25main/figures/nofCarrier.cpp:33–35,729–751` tests at least 80% productivity over 6,000 game frames. `RoadSegment.h:72` and `RoadSegment.cpp:289–324` distinguish human and donkey slots. `GamePlayer.cpp:941–959` compares warehouses reachable from either endpoint. Gold's use counter and single order endpoint remain the evidence for vanilla rules.
- **Native audit.** `src/logistics/mod.rs` tracks one optional worker per land road in `staff` and recruits a helper in `staff_roads`. `src/logistics/validate.rs` checks the assignment in both directions. `src/roads/routing.rs` and `src/logistics/travel.rs` already model load. `src/logistics/stores.rs` and `tests/buildings.rs` under that directory cover breeder-to-storage movement. None of those counters or trips establishes promotion.
- **Verification before adding the role.** Track age and grade separately from load. Exercise blocked orders, successful enlistment, failed pickup, full-flag exchange, age 99 at a decay boundary, frame wrap and water exclusion. Test a stock shortage followed by one physical donkey departure, road split and removal during both travel and delivery, and save/replay continuation at each transition. Keep the one-human invariant and validate the donkey separately. Any new persistent data needs [native save compatibility](NATIVE_SAVES.md).
