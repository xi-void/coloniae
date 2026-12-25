# M012 · Demolition and worker recovery

**M013 follow-up.** [Freight recovery](M013_FREIGHT.md) supersedes the
earlier fallback destination below. A demolished recipient releases its
order. Reachable consumers and admitting stores compete at the actual
flag on the redistribution pass.

## Playing

Open a site or building, choose the burning-house button and confirm the
building shown. Cancelling leaves the settlement unchanged. Building removal
leaves the entrance flag and its roads. Removing the entrance through the
flag action also requests removal of the flag. Occupied freight slots and
live destinations can protect that flag. Headquarters has no demolition
control. A captured post, a battle target and a shipyard with its worker
out on a hull cannot be demolished through campaign commands.

**Stored goods are lost when you destroy the building.** Allow a store to
export goods before demolition if you want to keep them. A consignment
already on a flag or in somebody's hands survives the loss of its source.
There is no refund for construction materials already used. Warehouse
residents, builders and staff walk back. The stock count changes on entry,
so demolition does not make those workers immediately available.

## Reference audit

| Question | Evidence | Confidence |
| --- | --- | --- |
| Which command removes the flag? | Gold `game/bldwin.cpp:365–370,640–642,1067–1134` excludes HQ, opens the confirmation window and distinguishes building and flag confirmation. The installed German `DATA/TXT/ONGAME.GER` has the corresponding house, flag and road actions at byte offsets 0xf39, 0xf47 and 0xf56. | High for the branch and German labels. |
| Who leaves a removed building? | `game/buildings.cpp:332–499` covers doorway figures, outdoor work, resident professionals, builders, garrisons and stored job counts in `FreeWorkers`, `Evacuate` and `Clean`. | High for the affected classes. |
| Which goods survive? | `BUILDINGS::Remove` at 502–610 accounts for lost stores, inputs and finished goods, clears the stub and large footprint and releases land. `CancelRequests` at 2322–2385 separates pending orders from dispatched, carried and flag-bound transport. | High for stored stock and reservation cancellation. Exact reassignment among alternate consumers remains unresolved. |
| Why does a removed road affect other jobs? | `game/trans.cpp:414–518` interrupts figures on the segment and checks both endpoints and their doors. `game/figures.cpp:85–96,168–203` releases pickup claims, changes state and can destroy carried stock. | High for interruption and loss in Gold. |
| How does a displaced figure find shelter? | `game/chaot.cpp:68–122,154–266` chooses an owned store that permits the profession, targets its flag and attempts free movement. A failed search can lead to wandering and death. `include/figure.hpp:79` gives a 60-step walk limit. | High for the search and limit. Native failure handling deliberately differs. |

These are reconstructed-source and installation checks. They do not
establish frame-by-frame DOS timing. In the secondary reference, RttR
`libs/s25main/buildings/nobBaseWarehouse.cpp::DestroyBuilding` redirects
dependent figures, removes stock and creates a separate evacuation object.
`libs/s25main/figures/noFigure.cpp::goHome` searches along roads, then
`startWandering` can lead to eventual loss. The native implementation uses
its own worker and route machinery. It does not import either wandering
algorithm. See [RttR provenance](RTTR_COMPARISON.md).

## Native handling and differences

* The replay command checks the site and entrance. `Network::detach` clears
  the three extra footprint cells for a large building and the door stub.
  Prior leveling stays. The vacant-site, garrison, occupancy, demand and
  control indexes retire together. The campaign recomputes overlapping land
  from surviving posts. In a single settlement, surviving staffed posts
  expand from the HQ baseline. Previously explored terrain remains known.
* Unsent reservations release stock at the source. When the source itself
  burns, the stored stock is charged once and its live consumers regain
  demand. `Logistics::demolition_losses()` exposes cumulative losses by
  material, persisted in the M012 extension. Inputs already consumed by a
  recipe and embedded construction materials keep their existing accounts.
  An unfinished batch yields no new finished goods.
* A load in transit keeps its ID, owner, provenance and position. Its
  original gate ID can outlive that gate and is never dereferenced for
  dispatch again. A vanished recipient redirects the consignment toward
  reachable storage, falling back to an HQ destination if no eligible store
  is connected. The consignment waits for transport where necessary. A
  returning load at its destination gate still requires a porter to cross
  the doorway. The gate porter is a temporary store actor and never adds a
  helper to inventory.
* For **L01**, the old displaced-carrier branch could wait indefinitely on
  a retired road's interior until that exact tile was rebuilt. A carrier
  now finishes its current step, can resume on a replacement segment, or
  walks back. An interrupted interior load may wait until the next
  240-tick boundary for a rebuild. This grace period is a native choice to
  preserve rapid reconstruction and cargo identity. No duration was
  established for an equivalent Gold recovery. Removing an approach also
  releases unreachable worker assignments and their vacancies.
* Active workers retain their IDs and professions through recovery, including
  the tools represented by those professions. Stored workers and reserve
  soldiers are counts and receive active IDs when evacuated. Return uses
  ordinary land routing and an independent inbound step. If disconnected, a wrapped
  search walks to a flag with a route to an accepting depot. Ties use fixed
  direction order, then route cost and stable depot ID. A rescue beyond
  60 steps uses successive legs. Ordinary outdoor work retains Gold's
  bound. If no store accepts the profession or no path exists, the worker
  waits and retries on topology changes or the periodic order phase.
* Gold's destructive carrier interruption, random wandering and death are
  deliberately replaced by physical recovery. A full flag can delay cargo placement.
  An outbound departure leaves the return step available. Idle workers do not bypass the admission
  stop. Outdoor claims clear on cancellation. A partly felled tree returns
  to maturity without producing a log. The exact DOS appearance of this
  interruption, the burning-building animation and the timing of mass
  evacuation remain unverified. The native site is cleared immediately.

## Reproduction

Run `cargo test --locked --lib tests::buildings::recovery`. The synthetic
fixtures use ordinary player commands, inventory balances, native save and
resume checkpoints, and worker, flag and demand validation. They cover
cancellation at the door, pickup and delivery, interrupted construction,
live outdoor harvest, warehouse exports and evacuation, military withdrawal,
deleted staffed roads with and without cargo, stopped admission, broken
approaches, and long overland return. The older rapid-rebuild, split,
warehouse and congestion fixtures remain in `cargo test --locked --lib
logistics::tests`. See [milestone verification](M012_VERIFICATION.md) for
the integrated run.

The focused M012 run passed all 12 recovery tests, including the 84-step
return on a 192 × 32 synthetic map and reinforcement, withdrawal and save
restoration of a free-play garrison. The [full run](M012_VERIFICATION.md) includes the installation tests and
a separate 100,000-tick economy soak. No reference data is embedded in the fixtures.
