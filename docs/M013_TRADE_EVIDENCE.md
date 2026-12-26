# M013 intermediate work · Ordinary ship capacity and voyage timing

26 December 2026. Paths in the evidence tables are relative to the
reconstructed German Gold sources. The route amendment identifies
page 37 of the English manual as the initial lead. The capacity below
was checked directly against the German implementation.

## What occupies a ship

**Verified original behavior.** One ordinary voyage carries at most
**40 units in total**. A ware and a passenger each use one place.
Thirty-five wares leave room for five people. Nothing in the transfer
charges extra space for a particular ware, profession or rank.

| Source | Finding |
| --- | --- |
| `game/harbors.cpp:27–29,554–600` | `MAX_LOAD` is 40. `Transfer` starts a single count, charges wares, then continues with jobs against the same limit. Each accepted quantity is subtracted from the departure inventory and added to the ship. |
| `include/expedition.hpp:9–47`, `include/harbor.hpp:13–30` | Ships keep separate per-type counts of goods and passengers. Harbors keep separate outstanding wants, requests and expedition provisions. These counters describe contents and demand, not independent cargo holds. |
| `game/harbors.cpp:447–548`, `game/inventory.cpp:416–433` | The automatic scheduler compares supply and demand in both directions. Item values, harbor idle age and expedition readiness affect destination choice. The value of a ware never enters the space calculation. The original figure query can train a specialist even during scoring. |
| `game/shipwin.cpp:396–432` | The register draws the loaded goods followed by the people using one continuing position index. Sixteen pictures per row is a display dimension. |

Gold protects wants at the source. It truncates a ware batch to the
remaining room. When a proposed batch of one profession is too large,
the original skips that batch. Thus two available places and a proposed
batch of three people can leave room unused. This is separate from the
forty-place physical limit. The player's requested flexible quantities
allow taking just the people who fit. The route loader must account for
each person once and must never train a specialist while merely checking
what would fit.

## Docking, departure and arrival

**Verified original behavior.** A completed harbor identifies the sea
touching each of its six neighboring nodes. For a particular sea the
original prefers a matching neighbor without a flag. It can fall back
to a matching neighbor with a flag. Ownership, access to the same sea
and a navigable path all matter. The reconstruction has an undefined
fallback if there is no matching neighbor. Native navigation uses actual
reachable water. See `game/harbors.cpp:190–235,344–407,694–736` and
`game/ships.cpp:478–539,577–613`.

At arrival Gold credits the receiving inventory and clears all ship
counts. It first attempts a prepared expedition. Otherwise it chooses
an ordinary destination and transfers goods and people in the same
arrival handler. It can sail empty to reach supply. Without a useful
destination it can move offshore. There is no per-slot loading timer,
minimum shipment or mandatory full hold. Arrival at a port and the
next road delivery are separate events. See `game/ships.cpp:225–241,545–613`,
`game/harbors.cpp:412–427,447–512,741–804` and
`game/orders.cpp:408–467,510–560`.

**Inferred timing from verified original arithmetic.** The following
intervals count simulation updates. Seconds assume the native 8 Hz clock
at normal speed. The DOSBox comparison used fast-forward, so it cannot
establish real-time throughput.

| Event | Interval | Derivation |
| --- | --- | --- |
| Successive sailing steps | 16 ticks, 2 s | `game/ships.cpp:32–35,630–632,685–710`, `game/figures.cpp:101–107,420–465,497–505`, `include/figure.hpp:24–25`. A new step moves the logical position and sets the remaining fraction to 240. Fifteen subsequent updates subtract 16 each. The next update can choose another node or process arrival. |
| First harbor search for a ship with no port | Every 120 ticks, 15 s | `game/ships.cpp:478–516`. The game checks the shared time modulo 120, so a newly launched vessel may wait less than a full interval. |
| Idle retry for an existing port | Every 30 ticks, 3.75 s | `game/ships.cpp:515–539`. Ship index offsets the retry phase. A through voyage can already have been scheduled at arrival. |
| Harbor balancing | Every 100 ticks, 12.5 s | `game/trans.cpp:1104–1119`, `game/harbors.cpp:412–427`. The harbor phase occurs at frame 99 modulo 100. Figures move first. Ordinary road orders have their own 16-tick phase. |

The original loads before confirming the next path and has incomplete
lost-port handling (`game/ships.cpp:246–266,597–610`). These are recovery
hazards. They provide no justification for destroying cargo aboard a
surviving ship.

## Expeditions and player routes

**Verified original behavior.** The harbor window's expedition button
reserves a new harbor's cost and one builder, ordering missing inputs.
An expedition needs four boards, six stones and the builder. Once
loaded, its ship waits for steering commands. The separate expedition
path does not fill the other 29 places with commercial freight.
See `game/gametabs.cpp:259–261`, `game/bldwin.cpp:371–420,647–654,1039–1052`,
`game/harbors.cpp:432–442,605–638,807–844` and
`game/shipwin.cpp:145–175`.

**Observed original behavior.** In [the German DOSBox comparison](M013_DOS_SEAFARING.md)
the player ordered an expedition before a ship was available. The
builder left available inventory. Neptun later showed the eleven cargo
icons, sailed southeast and founded a second harbor at (40,46).
The forty-unit ordinary transfer limit is source-verified. This
DOSBox observation did not include a full ordinary freight hold.

**Authorized gameplay deviation.** Persistent directional manifests,
explicit assignment, departure policies and their controls come from
the route amendment. A selected item without a maximum can use all
remaining space. A full-load order waits for 40 if any item is
unrestricted, or for the configured finite quantities otherwise.
The default allows smaller loads. Neither policy changes the sailing
pace or expedition supplies. For engineering comparisons, see
[automatic freight](M013_MARITIME_LOGISTICS.md). No capacity or timing
constant was taken from those secondary projects.

## Repeating the synthetic checks

The [route tests](../src/logistics/campaign/ships/freight/tests/trade.rs)
drive campaign commands on a synthetic map. They run without any private
save, graphics or installation.

```sh
cargo test --locked --lib 'freight::tests::trade::'
S2_MARITIME_SOAK=1 cargo test --locked --lib sustained_iron_ore_route -- --nocapture
```

The shared-capacity test follows 20 boards, 15 stones and five helpers
outward, then 20 coal and 20 iron ore on the return voyage. It compares
consecutive changes of position at 16-tick intervals and resumes a native
checkpoint at the first receiving tick. Separate tests follow a partial
load on both sides of a policy change, an empty return and harbor loss
during boarding or transit.

An 18,000-tick production check starts a sawmill across the sea. The
first voyage carries four boards, four stones, three helpers, a builder
and a carpenter. During that crossing the test switches the outward
manifest to logs and enables boards and a shipwright on the return.
The overseas sawmill produces 18 boards from the 18 supplied logs.
The test observes carriers bringing logs to the mill and returned boards
to the home shipyard, where the shipwright produces boats. The second
ship stays free. A copy restored after the manifest change reaches the
same final checkpoint.

The extended run lasts **100,000 ticks** (3 h 28 min 20 s at 8 Hz).
Two ships deliver iron ore in full holds on one route and bring back
up to 17 coal each. A third ship waits at the same export harbor for
eight boards per trip, supplied by road, for another destination. Finite
initial reserves sustain the run. There are no additional player orders
or injections of stock. In the debug run, the receiving stores gained
9,600 iron ore, 4,080 coal and 480 boards. All three ships were observed
sailing loaded at once. The test checks forward progress every 2,500
ticks in both directions, checks inventory throughout and compares the
final checkpoint with a copy restored 1,500 ticks before the end.
These figures describe the test map and its stockpiles. They do not
measure Chapter IV mining output, DOS throughput or mouse interaction.

## M014 · Scope of direct control

**Verified original behavior.** The reconstructed `game/ships.cpp`
arrival sequence around lines 587–599 unloads before asking the harbor
for a new transfer. `game/harbors.cpp` lines 554–600 establish the
shared space. The selection and register references in
`game/gamemenu.cpp` around line 977 and `game/shipwin.cpp` around lines
140 and 197–241 inform vessel selection and expedition access.

**Authorized extension.** The [one-off controls](M013_TRADE_ROUTES.md#one-off-transport)
stop after the chosen call, allow retention, and give the player direct
control over the manifest. The ship portrait, warehouse cells, fonts and
chart come from the existing native presentation. The additional controls
have no matched DOS screen. The original installation and reconstructed
sources remain private, read-only references.

## Ship portrait alignment

**Verified original behavior.** In `game/shipwin.cpp:374–432`,
`SHIPPIC::Draw` centers the scroll background, draws the east-facing
sailboat from its hotspot at panel offset (126,97), then places up to
16 goods or people in each cargo row. This is a fixed anchor. The
visible artwork extends unevenly around it.

**Observed native behavior.** With no cargo at 854×480, the register
placed the visible ship about 19 pixels right of the parchment center
and 20 above. The mast could reach the name. The individual ship view
used a different horizontal offset. The [updated placement](M014_REPLENISHMENT.md#harbor-and-vessel-controls)
uses the actual extent of the visible runs in the installed sprite
in both windows. The world anchor and movement are unchanged.
