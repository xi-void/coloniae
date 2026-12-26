# M013 intermediate work · Automatic inter-island freight

25 December 2026. This record distinguishes static evidence from native
tests. The [milestone report](M013_SEAFARING.md) and
[verification record](M013_SEAFARING_VERIFICATION.md) cover the interface
and the scope of actual campaign play.

The 26 December [route amendment](M013_TRADE_ROUTES.md) adds explicit
two-port service. [M014](M014_MARITIME_VERIFICATION.md) extends it to
ordered cycles. A [manual order](M013_TRADE_ROUTES.md#one-off-transport)
takes only the chosen ship out of dispatch. The other ships remain eligible.
This report describes the original automatic mode,
which continues on seas without a route. Both use the same
[shared hold and timing](M013_TRADE_EVIDENCE.md).

## Original behavior verified in the reconstructed source

Paths in this section are relative to the supplied Blue Byte sources.

| Evidence | Finding and consequence |
| --- | --- |
| `game/trans.cpp:1104–1119`, `game/harbors.cpp:412–427` | On a normal tick figures act before warehouse orders. The order phase runs every 16 frames. The harbor phase runs on frames ending in 99 modulo 100, balancing demand and advancing idle age. |
| `game/range.cpp:295–386`, `game/orders.cpp:408–467,510–560` | A failed search of the transport network can register a waiting order at a reachable completed harbor. A busy exit differs from lack of local supply. A successful dispatch removes the harbor claim. A harbor order itself can move to another harbor. |
| `game/harbors.cpp:267–341,694–804` | Goods and jobs have separate counts of wants and requests. A common sea and the same owner matter. All five ranks can satisfy a soldier request. Balance can place new warehouse orders when the other ports lack an item. |
| `game/harbors.cpp:447–603`, `game/inventory.cpp:416–439` | Destination scoring considers bidirectional demand, values by type, waiting age and ready expeditions. The transfer protects the origin's own demand. Wares and jobs share **40 places**. There is no separate allotment for passengers. The figure query can convert a helper while just comparing options. |
| `game/ships.cpp:225–268,478–610,625–698` | Arrival unloads wares and jobs into harbor inventory. A ready expedition can load before ordinary freight. Normal shipping is automatic. Idle hulls can reposition offshore and retry. Lost harbors and path allocation failures leave problematic cases in the reconstruction. |

The Gold evidence supports shipment of ordinary goods and workers, including
coins and ranked soldiers. It does not establish a player-controlled troop
landing, a separate warship, or a fleet management window. This audit did
not follow an individual Gold freight delivery under DOSBox. Exact ties,
door timing at simultaneous arrival, and the behavior of every stop/export
combination remain uncertain.

## Widelands engineering investigation

The supplied read-only checkout was at
`c5ceba048802cea09929a668f1750eca3ea051f9`. Its `COPYING` contains GPLv2,
and the reviewed economy source headers grant GPL-2.0-or-later. Paths in
the following table are relative to its `src/`. These are **secondary
reference behaviors**. They inform data ownership, recovery and performance
choices only. No source, data, art, timing values or rule tables were
incorporated from that project.

| Files inspected | Engineering observation | Application and trade-off |
| --- | --- | --- |
| `economy/ship_fleet.cc:78–105,151–335,403–467,600–740` | Reachability groups docks and vessels. Ports enter the route graph as neighbors. Common fleets can merge economies and require a split check on disconnection. Bidirectional dock paths are discovered lazily. | Filter by the actual ship's sea and both docking points. Keep the existing land graph authoritative for roads. A one-crossing plan avoids teaching road carriers to traverse sea edges. It does not optimize chains through intermediate islands. |
| `economy/economy.cc:906–996`, `economy/transfer.cc:120–234` | Request/supply matches are prioritized and rechecked. The next step can be a warehouse or dock. Losing connectivity or the destination can invalidate a transfer. | Prefer reachable local supply. Separate the ultimate consumer, the two docks and each physical custodian. Recheck demand before loading and resolve the final road reservation on discharge. |
| `economy/shippingitem.cc:32–143`, `economy/portdock.cc:176–225,248–346`, `logic/map_objects/tribes/worker_tasks/shipping.cc:32–105` | A shipping item refers to a ware or worker. Dock queues and vessel manifests distinguish custody. A worker can be waiting to resume its task when back in a warehouse. | Track native ware and worker IDs until storage, including across interrupted voyages. Ward against double counting by keeping staged items out of free stock and counting the inland leg through its existing actor. |
| `economy/shipping_schedule.h:37–133`, `economy/shipping_schedule.cc:121–166,478–556,692–778,1010–1076,1150–1309,1683–1754` | Plans account for anticipated pickups and capacity. Scheduling uses demand by port pair, adjusts for canceled transfers and can place expeditions. Estimating every possible detour on every update is expensive. | Reserve pickup capacity once and choose a nearby available ship in deterministic order. Prefer aged requests, let small loads depart, and reconsider other routes on arrival. Use one destination per loaded trip. No global itinerary optimization or speculative idle redistribution. |
| `economy/shipping_schedule.cc:271–311`, `economy/ship_fleet.cc:702–740,791–824` | Removal immediately invalidates plans. Waiting and already loaded items require different handling. A dock removal can redirect a ship and let it unload at another port. | An interrupted loaded ship keeps its manifest until it can physically reach an admitting port. Canceled pickup orders can free hulls. Preserve native demolition losses for inventory still on shore. |
| `logic/map_objects/tribes/ship/task_movement.cc:31–124`, `task_transport.cc:27–109` in the same directory | The movement task can find a reachable dock via water search. It can reuse portions of a cached path, with validation if the map changes. Arrival withdraws cargo before asking the scheduler for further work. | Share static water components with expeditions. Route on assignment and recovery, then follow saved steps. A changed harbor requires a live building check. A per-balance cache of road costs is discarded before congestion can change. |

## Other engineering comparisons

* The local s25client revision was
  `ae98f3f488e688a8d0826e9306087fd374a3c23e`. Reviewed headers identify
  GPL-2.0-or-later. `libs/s25main/buildings/nobHarborBuilding.cpp` at
  79–139, 505–620, 823–908 and 1030–1078 separates queued wares and
  figures, tests destination ownership, and decides whether to continue
  on land. `libs/s25main/nodeObjs/noShip.cpp:742–780` handles a missing
  destination in transit. Its additional exploration expedition, sea
  attackers, shipping weights and loading timers have no authority over Gold.
* The local libsiedler2 revision was
  `62d848dfcfc9d6be715953377b838ac24f995106`.
  `include/libsiedler2/enumTypes.h:125–130` identifies the harbor bit.
  That header carries GPL-2.0-or-later while `COPYING` contains GPLv3.
  See [provenance](RTTR_COMPARISON.md#scope-and-provenance).
  This cross-check supplies no rule for deciding whether a ship may land.
* The comparisons were static. No secondary program was benchmarked.
  All Rust changes are independent and publishing remains disabled.

**Later M014 warehouse behavior.** Once ordinary cargo reaches storage,
local factories can request it on the next freight turn. Queued and
in-transit loads each count once against the receiver's slots.
[Roman IV measurements](M014_REPLENISHMENT.md) cover a manual shipment
of ore and an independent coal supply on the same roads.

## Existing implementation and new custody transitions

M009 kept vessels and expedition builders separately from ordinary road
orders. M012 added controls and warehouse policy. M013 already provided
physical delivery, ordinary redistribution after route loss, reinstatement
on reload, explicit admission/export rules and rank-aware military
recruitment. A harbor was a completed depot, but there was no automatic
bridge between disconnected road networks.

The new [demand pass](../src/logistics/campaign/ships/freight/demand.rs)
and [shipping ledger](../src/logistics/campaign/ships/freight.rs) share
those land systems. They serve the human campaign economy. Unmet consumer
stock, vacant workplaces, unstaffed roads, eligible donkey upgrades,
military shortages and expedition needs feed the harbor pass. An ordinary
warehouse departure still spends a free trained specialist first or
the helper and its required tool at actual assignment. Soldier shortages
use the occupation target after subtracting the resident, extra ranks and
inbound marches. A ship carries the selected rank. It cannot equip a helper
as a soldier.

1. An inland consignment uses an existing reservation, gate, flag and
   carrier chain. A specialist walks under the normal transfer duty.
   Neither is counted in the physical ship total at this point. Canceling
   a claim releases just its unlaunched reservation, even when a second
   order names the same harbor and material. A dispatched load remains
   with its road carrier.
2. A receipt at the actual departure harbor moves a matching ID to the
   waiting queue. Cancellation or loss of the land actor alone never
   counts as receipt. Items drawn from existing aggregate harbor stock
   acquire an ID on staging. Staged stock is unavailable for another use.
3. Ship assignment covers a specific pair of ports and a share of the
   queue. Source and destination must be reachable by the same vessel.
   A pickup trip is empty by definition. Loading requires an actual route
   onward and remaining demand. An arrival between harbor pulses keeps a
   reachable hull free for each ready expedition that still lacks one.
   This prevents a continuous queue of short hauls from taking the only
   ship before each expedition assignment. All queue and cargo items
   count exactly once in the settlement overview.
4. A loaded ship retains its ID, endpoint, route and individual items.
   At discharge an eligible consumer can receive an ordinary road order
   with the same ware ID and one inbound unit. If the consumer disappeared,
   or its demand became full, the cargo can enter admitting storage.
   Depot personnel are counts in the existing game. A passenger's active
   ID ends at storage, and a subsequent ordinary hire allocates an active
   ID. A ranking soldier remains that rank.
5. Loss of the destination invalidates its route. Remaining cargo can seek
   another friendly harbor on that sea, including after a period with none.
   A staged ware in a destroyed harbor is a demolition loss. A waiting
   worker leaves the ruins under the existing homeless-worker rules.
   Goods already aboard a surviving ship stay aboard.

### Intentional engineering differences and limits

The native scheduler uses age, existing distribution weights, reachability,
land-leg costs, wrapped distances and stable IDs. It avoids candidate-scoring
side effects, truncated proportional shares, duplicate pickups, lost-route
loads and allocating phantom replacement workers. It leaves idle hulls at
their current positions and handles an empty return trip only when another
load needs collection. Exact Gold destination scoring, idle placement, ship
traffic conflicts and original retry cadence are unverified. Inputs at the
consumer are reserved on the final road leg. A maritime claim prevents a
duplicate sea order, while a newly available local supplier can still win
before the ship arrives. An admission refusal can keep items aboard until a
reachable port accepts them. Automatic orders use a single sea crossing.
Multi-hop transshipment through a third island, computer naval planning,
and overseas routing of short-lived player-ordered scout or geologist
missions remain outside the verified behavior.

## Synthetic transport checks

The [freight tests](../src/logistics/campaign/ships/freight/tests.rs)
create completed depots, open water and initial inventories on a private
96 × 64 test map. Three ports share one sea. A fourth, isolated port
cannot receive supplies from those ships. The scenarios below exercise
engine behavior. They provide no evidence for the state of a campaign
save, campaign progression, mouse controls or visual fidelity.

```sh
cargo test --locked --lib ships::freight -- --nocapture
S2_MARITIME_SOAK=1 cargo test --locked --lib ships::freight::tests::inland -- --nocapture
```

In the production run two ships serve two new sawmills on separate
islands. All four boards at the inland headquarters are needed for these
sites. The builders, carpenters, construction goods and logs must cross
the sea. At tick 4,000 the replay orders a shipyard and connects a road
on the original island. Only the overseas sawmills make boards and the
only shipwright starts across the sea. Normal hiring and freight continue
without manual shipping orders. The isolated sawmill remains unstaffed.

| Ticks | Initial logs | Boards made | Distinct boards staged for return | Rowboats made | Total road deliveries | Debug elapsed |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 15,000 | 24 | 24 | 14 | 5 | 109 | 4.70 s |
| 100,000 | 300 | 300 | 122 | 113 | 1,153 | 42.73 s |

The test checks every material against opening stock, output, equipment,
construction, consumption, losses and current stock including transit.
It checks the total population against arrivals, and checks cargo IDs
for multiple ownership. Sampling runs every 37 ticks and at the end.
An independent continuation starts from an encoded save at the first
inland, queued, pickup and loaded states, at the first road reservation
using an unloaded board's original ID, and again every 2,000 ticks.
Both runs must agree on subsequent commands and checkpoints. All ten
targeted tests and the extended production run passed. Wall times
include both simulations, validation and repeated save encoding, with
competing builds on the same host. They are unsuitable for estimating
single-game release throughput.

Road loss can occur after the harbor phase during border calculation.
When this cancels inland orders the territorial update now removes
obsolete maritime claims in the same tick. This keeps the save validator
strict. One test retires an approach road at that point and immediately
round-trips the save. It simulates the retirement directly, without
running a battle. Another cuts a builder's road, saves on the cut, saves
again on the tick the same worker turns back toward headquarters, and
verifies that the old shipping claim is absent. After reconnection the
overseas expedition receives a builder. This test tracks the original
worker ID until storage and checks population on every tick.

The military replay starts with just two boards for an overseas barracks.
During the inland leg the replay removes the road under a carried board,
encodes a save two ticks after detecting the carried load, and reconnects
the approach roughly 800 ticks later. At tick 15,000 the uninterrupted run
and resumed run agree. Both soldiers traveled as privates, both places
are occupied, at least four distinct coins entered the transport system,
and training produced at least four promotions. No board was lost.

Separate queue tests exercise a ready expedition competing with a
41-item freight backlog and a canceled overseas preparation sharing its
departure warehouse, item and inland destination with a live order.
The first ship becomes available for the expedition while another hull
can finish the haul. The canceled order releases its exact reservation
without changing the other order.

The congestion fixture stages 23 fish, five donkeys, seven hammers and
20 swords. Two ships clear the queue. One manifest reaches 40 and each
item category balances on every step. An independent test opens a fifth
harbor and launches another ship on the southern sea. Both fleets work
concurrently without transferring goods between seas.

The destruction cases remove a harbor while freight is under way. Loss
of the source destroys a waiting ware and evacuates a waiting minter with
its original worker ID. The general aboard still arrives at the other
harbor as a general. Loss of the destination leaves a loaded coin at sea
with no admitting port. The test saves in that state, resumes, reopens
another port through its storage policy and verifies the single coin at
the new destination and identical checkpoints.

## Previously stranded coin

The supplied private slot 7 copy matched the sidecar number 24, map
`DATA/MAPS/MISS202.WLD`, tick 63,124, 895,470 bytes and payload CRC32
`3eec356a`. Before the maritime changes the existing release regression
`miss202_both_stranded` passed. IDs 3470 and 3605 reached stock at ticks
63,567 and 65,442 after five and thirty pickups respectively. The
[previous correction](M013_FREIGHT.md) already handles these missing road
hops. Reuse its recall and redistribution paths. This result alone says
nothing about shipping.
