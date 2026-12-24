# M012 warehouse dispatch and entrance congestion

**The gate message came from native order validation.** A porter already leaving a depot was enough to disable a scout order, even at an empty flag. Eight wares alone did not trigger that particular message. A separate native check did stop voluntary personnel exports at a full flag. The two failures need different corrections.

| Implementation | What happens when the exit is busy or the flag is full |
|---|---|
| German Gold | An eligible flag accepts the specialist request. The order scheduler retries a busy departure. Freight needs space. The separate inventory export routine also checks space before exporting people. |
| Return to the Roots | A warehouse debits real inventory when queuing a person. Scheduled departures favor people over goods. The flag space check applies to goods, including voluntary export. |
| Earlier Settlers2-RS | The action window checked immediate hiring. A busy depot could change the source or reject the click. Returning workers shared the exclusive gate. Full flags and pending goods could stop worker exports. |
| Corrected M012 | Flag actions submit orders. A busy launch waits and the stock debit occurs on departure. Returning workers can enter independently. Worker exports still use the departure gate but ignore ware capacity and queued cargo. |

This note separates static evidence from [runtime checks and test results](M012_VERIFICATION.md). Source paths in the Gold sections are relative to the read-only reconstruction. See the [road usage investigation](M012_ROAD_USAGE.md) for promotion, pack donkeys and the limits of native coverage.

## Installed German Gold V1.51

**High confidence for these branches and data fields.** The installed `S2.EXE` matches the [recorded executable](ARCHAEOLOGY.md#evidence-and-scope). A read-only check of the LE header at file offset `0x2c80` gives the first code object at file offset `0x93600`, virtual address `0x10000`. The following locations are file offsets. Comparing x86 call targets and tests against the reconstructed functions independently checks which predicates run.

| File offset | Observation |
|---|---|
| `0xde37f`, `0xde3b5` | Both specialist predicates call the land, flag and ready-store tests. Neither calls an inventory, road search or door routine. |
| `0xaf2d4` | The ordinary figure path calls `FindFigure` before `SendFigure`. |
| `0xb095f` | `SendFigure` tests building mask 4, then eligibility, dispatch and stock removal. There is no comparison with the eight-ware limit. |
| `0xb0a67` | `SendWare` compares the count with eight at `0xb0ab9`, then checks inventory and mask 4. |
| `0xb5155` | `SendOut` checks mask 4 and compares the count with eight at `0xb51b3` **before** choosing its branch. The worker branch calls `SendFromStore` directly. |
| `0x1cb96c` | Each of four national job blocks has 72 records of eight bytes. The tool byte at offset 3 gives hammer (20) for geologist (21) and bow (27) for scout (27) in all four. See `include/player.hpp:155–169`, `include/game.hpp:45–55,81–89,135` and `game/gametabs.cpp:288–320`. |

These are checks of the local binary. They establish neither frame-by-frame DOS observations nor the outcome of every simultaneous arrival.

## Gold orders and stock

1. **Offer the action.** `game/actwin.cpp:134–137,383–410,655–656,1105–1116` and `game/sites.cpp:842–854` test own land, a flag and the absence of a *finished* store at the destination. A construction site can qualify. The click creates a `KIND_FLAG` request. It does not test tool availability, visible prospecting targets or immediate reachability.
2. **Schedule the request.** `include/carrier.hpp:6–31`, `include/pool.hpp:13–20,62` and `game/orders.cpp:112–140,256–328` describe an order with owner, target, job, source class, priority, state, figure and possible harbor wait. Helpers and donkeys start at priority 70, other figures at 50. Every 16 scheduler frames, after movement, pending orders age and up to 20 active entries run in slot order (`game/trans.cpp:1103–1119`). This is a work budget shared with wares. It supplies no evidence for a 20-person queue per warehouse or an extra cooldown per click.
3. **Choose a source.** `game/range.cpp:149–221,294–388` and `include/range.hpp:15` search outward from the target up to cost 250. Walking uses road length, excludes water and skips the start except for road jobs. Freight may use water and load penalties. A ready store with a suitable worker or local recruitment inputs qualifies. The search can pass an unsuitable store. A busy but equipped store still qualifies, so its temporary state does not send the search to a farther warehouse.
4. **Try to launch.** `game/orders.cpp:472–582` and `game/buildings.cpp:656–685` distinguish a busy launch from a failed search. Busy leaves the order pending. A scout or geologist without a source is dropped when there is no harbor wait or harbor destination. A successful launch attaches the figure and marks the request `REQ_DONE`. The person still has to walk. See `game/orders.cpp:656–690` and `game/trans.cpp:310–326` for cancellation on flag removal.
5. **Account once.** `game/inventory.cpp:330–393` prefers the existing profession. Otherwise a helper and the required tool are consumed at the same store. Rank fallback uses actual soldiers. Donkeys require existing animals. Ordinary dispatch takes stock only after creating the departing actor. A pending request owns no extra worker or free tool.

## Gold entrance and movement

**High confidence from the state transitions.** `include/building.hpp:44–46` distinguishes the visible door (`BLD_DOOROPEN`) and availability (`BLD_HOME`). `game/figures.cpp:362–377,420–450` supports multiple figures on one cell, independently of flag inventory.

- **Leaving.** `game/houseaimer.cpp:298–331,411–433` places a house figure on the southeast walk. At the flag it restores availability, changes to road travel and settles locally or enlists for the next leg. `game/aimer.cpp:129–202,495–524` matches a road order before assigning its carrier. A specialist starts field work only after reaching the requested flag. A scout with no unseen target can turn back.
- **Returning.** `game/aimer.cpp:215–225,626–639` and `game/range.cpp:479–501` seek a ready store accepting the profession, then use a northwest house walk. `game/houseaimer.cpp:184–193` credits the job on arrival. There is no independent wait for a ware slot or idle exit here. `game/figures.cpp:506–522` can set availability during an inbound step on a multiple of five ticks with remaining movement between 15 and 239. A literal exclusive two-way doorway lock cannot express this overlap.
- **Goods.** `include/g_flag.hpp:10–46`, `game/transport.cpp:151–220` and `game/road_carrier.cpp:265–310` count up to eight deposited wares. Pickup removes an entry. An intermediate delivery needs space or a lawful exchange. A consignment for the attached building has a separate delivery path. `game/buildings.cpp:690–717`, `game/road_carrier.cpp:74–102` and `game/houseaimer.cpp:177–183,284–297` send a temporary porter. If the deposit fails the porter retains the load and walks back. A reservation is neither a pedestrian nor a deposited ware.
- **Real obstructions.** `game/army.cpp:679`, `game/owner.cpp:1565–1578` and `game/figures.cpp:141–163,471–496` connect combat to a map block that can propagate to waiting walkers. `game/mapaimer.cpp:98–104` uses `IsDoorBusy` for departing field soldiers. `game/houseaimer.cpp:202–205,367–405` releases a waiting figure. These checks do not govern ordinary store recruitment.

## Audit of other restrictions

| Area | Evidence and scope |
|---|---|
| Explicit exports | `game/trans.cpp:1118–1119`, `game/buildings.cpp:1287–1291` and `game/inventory.cpp:488–536` alternate goods and people on eligible 48-frame building pulses. The shared fullness check is genuine. Ignoring it for people is an intentional M012 departure. The direct Gold personnel export also bypasses the normal clearing of availability in `SendFigure`. Native exports serialize physical launches and require an eligible receiving store to avoid sending people into a loop. |
| Military | `game/garrison.cpp:424–436` orders a rank through the usual figure path. `game/houseaimer.cpp:123–133` handles arrival. `game/army.cpp:790–844` separately selects field defenders with rank preference, defense chance for sorties and a spare soldier requirement for military posts. These conditions do not restrict ordinary reinforcement by ware count. See [management](M012_MANAGEMENT.md) for native military limits. |
| Demolition | `game/actwin.cpp:297–341` checks own land and protects HQ and its flag. `game/bldwin.cpp:365–370,640–642` omits HQ destruction and opens confirmation elsewhere. Neither stock nor entrance traffic is a veto. Native `recovery.rs` checks ownership and treats HQ separately from demolishable workplaces. |
| Recovery | `game/chaot.cpp:68–122,153–195` can select an inaccessible store by straight-line distance and lose a displaced figure. Native [recovery](M012_RECOVERY.md) retains the active worker, profession and carried stock while seeking a legal route. Admission policy, a disconnected path or cargo that cannot be deposited can still matter. |

### Expedition builder accounting

`game/orders.cpp:489–506` checks for a locally available builder for a
harbor expedition. The reconstruction identifies an extra stocked builder
after local conversion as a defect. The native preparation path in
`campaign/ships.rs` charges a helper and unreserved hammer once, then
retains a single professional pending embarkation. Remote builders use
the same checked supply path and a road journey. This preserves worker
count. Equivalence of the broader harbor preparation and ship reservation
workflow remains unresolved.

## Secondary comparison

The [pinned RttR sources and license notes](RTTR_COMPARISON.md#scope-and-provenance) apply. Paths below are relative to `s25client/libs/s25main`. The separate `libsiedler2` project handles file formats and supplies no warehouse scheduler.

- `GamePlayer.cpp:672–690,941–956,1385–1395` selects sources for carriers, donkeys and specialists. `buildings/nobBaseWarehouse.cpp:244–315,1196–1216` can recruit before queuing. Real and visible stock are distinct. `buildings/nobBaseMilitary.cpp:114–127` adds a randomized departure delay.
- `buildings/nobBaseWarehouse.cpp:407–441,586–671` checks road obstruction and prioritizes queued people. Only the goods branch requires space among the eight entries in `nodeObjs/noFlag.h:32,67`. `world/GameWorld.cpp:868–899` checks fights and blocking attackers. `figures/noFigure.cpp:296–300,410–436` handles return. RttR's random choice of export type, departure delay and queue priorities do not establish Gold behavior.

## Native diagnosis and limits

In the earlier M012 code under `src/logistics/`, `campaign/field.rs` passed the action-window query through `field_source` to `stores.rs` hiring. The latter filtered on `Depot.gate` before ranking. If every reachable equipped store was busy it returned `HireError::DoorBusy`, which became the provisional German gate message. A second check in `management.rs` applied both `full(from)` and the presence of queued goods to both transfer branches. `recovery.rs` also claimed the departure gate on return. None of these native combinations follows from RttR.

The corrected specialist path resolves on the 16-frame order pulse. A busy source retries. No reachable equipped source at resolution ends the ordinary request. The player can order again after reconnecting. Stock and free equipment are checked at launch, including native reservations for goods already promised. Simultaneous orders cannot consume the same worker twice. Stable IDs break native ties. Exact Gold pool reuse, priority aging, competing order selection, harbor forwarding, combat blocking and all overlapping door animation phases remain outside the parity claim.
