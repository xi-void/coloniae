# M012 settlement management

This note covers the decisions that the player sends to the simulation. See [the interaction report](M012_PLAYER_INTERACTION.md) for the controls and [verification](M012_VERIFICATION.md) for the full run. Source names below are relative to the read-only reconstructed German Gold tree.

**M013 follow-up.** [Freight recovery](M013_FREIGHT.md) supersedes the
earlier policy for undeparted coins. Stop cancels these reservations.
Existing dispatched loads keep valid orders through a switch change.

## Findings

| Gold evidence | Behavior used in Settlers2-RS |
|---|---|
| `game/bldwin.cpp` · `BLDWIN::Event`, `Command` | Clicking a warehouse cell toggles its current stop or export bit. The two bits are independent. Job cells map through the displayed profession order. Production and coin delivery have separate controls in the simulation. |
| `game/buildings.cpp` · `BUILDINGS::Work`, `BUILDING::Prio`, `CancelCoins` and `game/orders.cpp` · `ORDERS::RequestWares` | Stopping blocks new work, input requests and direct demand. A paid batch finishes and a pending product can leave. Stopping coins blocks new demand. Gold cancels unsourced coin requests. Native requests already have a source and keep their reserved units. Delivered coins can still pay for promotions. |
| `game/inventory.cpp` · `INVENTORIES::SendOut`, `INVENTORY::CanMake` | Alternate between goods and people on eligible building pulses. Gold applies both a free exit and a free ware slot to this voluntary export routine. Ordinary figure orders have a separate path. Goods compete in transport order, then by ware ID. Workers use profession order. A requested soldier may be filled from available ranks in the preferred direction. Issuing a tool cannot create a soldier or donkey. |
| `game/range.cpp` · `FoundWareDest`, `FoundFigureStore` | Stop and export both exclude ware storage. Returning workers check stop. Stores start at score 5. For beer, swords and shields, give five more points per missing unit relative to the truncated average of the other two stocks, capped at 100. Existing distance, congestion and tie rules in `Network::customer` apply. |
| `game/priowin.cpp` · `TRANSPORTWIN::Command`, `MILITARYWIN::Command`, `game/priority.cpp` · `PRIORITY::Group`, `SetOrder`, `game/gametabs.cpp` · `wareCarry`, `groupDefs` | Transport is a permutation of 14 groups. Moving to either end shifts intervening groups, preserving their relative order. A change affects exports and subsequent carrier choices. Flag arrival order breaks ties. The six distribution pages and tool weights retain their existing paths. Military percentages range from 0 to 100. Recruitment and the three occupation rows step by 10, the other three rows by 25. |
| `game/buildings.cpp` · `BUILDINGS::Tick`, `FillReserve`, `RaiseWanted`, `LowerWanted` and `game/army.cpp` · `ARMY::TakeSoldier` | A new player HQ requests one of each rank. Every building pulse moves up to one available soldier of each needed rank into reserve. Raising a target also tries to fill it immediately. Decreasing below the held count releases one. Targets range from 0 to 15. HQ defense uses free soldiers first, then the weakest held soldier. |
| `game/garrison.cpp` · `GARRISONS::Adjust`, `Request`, `GARRISON::Promote` | A garrison requests at least one resident, otherwise the truncated product of capacity and the applicable occupation percentage. At 50% strength preference or higher it requests the strongest available soldier. One coin promotes one present soldier of each non-general rank, evaluated highest first. The same soldier cannot advance twice on one coin. |

The supplied German Gold V1.51 executable independently confirms the seven setting defaults at file offset `0x1cb140`, five HQ targets at `0x1cb16c` and 31 transport group memberships in the five-byte records at `0x1cb4b8`. The loader already obtains the initial transport ranks from `0x1cb31b`. These are installation checks. A paired DOS interaction trace has not established equivalent timing for competing orders, overlapping depot selections or every mouse sequence.

## Why an apparently equipped store can wait

`game/trans.cpp` · `TRANS::Tick` and `Recruit` establish a recruitment pulse when the incremented frame plus one is divisible by 240. This is every 30 simulated seconds at 8 Hz, independent of host speed. The initial frame is 1, so a fresh settlement first recruits at logical tick 238. There is no recruitment RNG.

Each depot computes available kits from the smallest local count of helpers, beer, swords and shields. It multiplies by the recruitment percentage, divides by 100 and truncates. At 90% a single kit waits. At 100% a complete free kit recruits on the pulse. New helpers arrive after this calculation. A soldier can then enter the HQ reserve or leave for a garrison. Check both the free and held counters.

The existing linked brewery and armory scenario yields two privates from two complete sets. The reported failure with complete stock in one depot was not reproduced at the default setting. A total across disconnected depots can look sufficient when no one store holds a complete set. The earlier uniform warehouse score also missed Gold's preference for stores short of one recruiting good. The restored score affects newly routed supplies. Use export and a connected receiving store to move already stored goods.

## State, ownership and limits

- Gold's defender percentage applies to field interception. In `game/army.cpp`, `ARMY::Advance` checks the target when an attacker is fewer than ten nodes from its flag, then searches nearby posts in rings 2 through 11. `Send` requires a spare defender. A mandatory fight at the door skips the interception chance. The native military settings store the percentage. An abstract battle at a building cannot reproduce this field behavior by simply skipping a defending soldier.
- `src/logistics/management.rs` applies typed decisions to owned sites and inventories. The active UI page and pressed buttons stay outside simulation state. Old snapshots retain zero reserve targets and their original free soldiers. New player games initialize Gold targets explicitly. Nondefault management is in the native save extension, including alternation, reserve counts, admission bits and transport order. Decode validates target types, ranges and permutations. Demolition removes local controls.
- `industry.rs` keeps the demand index as a measure of available capacity. It filters stopped destinations at allocation time. `stores.rs` accounts for source reservations before hiring or recruiting. Large helper totals and scores use wide arithmetic. Gold's above-cap helper subtraction can wrap. The native engine preserves excess workers and waits for room before admitting new helpers.
- M012 used the 48-frame production phase for all exports. [M013](M013_PLAYTESTING.md) checks personnel and mixed exports every four frames. A goods export creates a normal source reservation for a porter. Workers physically leave the source gate and use the normal return walk. A blocked or absent destination leaves the item in place. Explicit worker exports also skip stores exporting the same profession to prevent cycles. A returning worker can still re-enter an exporting store unless admission is stopped.
- The native scheduler distinguishes queued, assigned and moving cargo. It defers another goods export while the flag is full or a previous source request waits. These conditions never suppress a personnel turn. This [intentional difference](M012_DISPATCH_EVIDENCE.md) preserves stock and capacity while avoiding a worker deadlock. An active reservation retains its source across policy changes. This ordering and the idle alternation phase can differ from Gold. M012 computed the page's actual state. [M013](M013_VERIFICATION.md#building-information-and-warehouse-management) restores Gold's transient window toggle across page changes and skips blocked export choices.
- The [secondary reference](RTTR_COMPARISON.md) at the recorded `s25client` revision uses event-driven recruitment with a random rounding path and a separate collect option. See `libs/s25main/buildings/nobBaseWarehouse.cpp` · `handleRecrutingEvent`, `handleCollectEvent` and `handleSendoutEvent`. Gold's deterministic arithmetic, two policy bits and group ordering determine the native behavior. No reference code or installed records are included.

## Campaign and standalone troops

Both modes implement reinforcement and withdrawal using the same ordered
roster and movement. A staffed garrison always keeps one resident. A
standalone settlement uses the interior slider. Campaign threat uses
distance to another side's nearest post on the continent, with boundaries
at 18 and 24 tiles. This is a working approximation, including the treatment
of allied posts. Excess soldiers take the ordinary recovery path. Inbound
soldiers count toward the target. Stock in transit cannot be sent twice.

In campaigns the player can select a currently visible enemy post or HQ
on the frontier. For a reachable source up to 42 tiles away, the quota
takes the spare ranks times attacking percentage times the smaller of 42
and 55 minus distance, divided by 4,200 with integer truncation. Use stable
distance and node order. Recheck availability when the command executes.
The F7 shortcut sends a one-person strong sortie through the same sight
test. Old queued attack tags retain the M009 exploration test for replay
compatibility. There is no post-launch withdrawal action.

A human target can send a spare soldier from its own or nearby occupied
posts when an attacker gets within ten tiles of the door. The HQ can
commit free soldiers. The defense percentage influences interception.
The defender walks to the meeting point while the attacker waits. A
survivor returns physically. The result never suppresses required defense
at the door if an attacker continues. This is a simplified encounter,
with one melee per target. Capture administration, moving pursuit, unit
timing and exact parity with the Gold source rings remain unresolved.

## Repeating the checks

Run `cargo test --locked --lib logistics::tests::buildings` for the headless building and management fixtures. With `S2_DATA` pointing to the German Gold installation, add `-- --include-ignored` for the local executable check. The focused `logistics::tests::buildings::management` run passed all ten cases, including the installation check. Tests exercise blocked, disconnected and reconnected warehouse traffic, a saved transfer in progress, repeated recruitment under competing reservations, transport order, stopped production, coin delivery, rank promotions, page selection, invalid orders and identical continuation after save restoration.
