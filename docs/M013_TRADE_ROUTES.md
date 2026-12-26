# Player-defined maritime routes

26 December 2026 · [Player controls](M012_PLAYER_INTERACTION.md#campaign-shipping) ·
[German evidence](M013_TRADE_EVIDENCE.md) · [Verification](M013_SEAFARING_VERIFICATION.md) ·
[Save v12](NATIVE_SAVES.md#trade-routes-v12)

**Authorized gameplay deviation.** Gold makes its own freight decisions.
The intermediate milestone also lets the player design a network. The
first route on a sea puts that sea under player control, including when
the route is being configured, suspended or interrupted. Existing loads
finish. Unclaimed automatic orders on that sea are released. Other seas
continue normal service. Delete the last route there to restore automatic
shipping. A paused or unstaffed route can therefore interrupt supply to a
previously automatic settlement. Plan connections for the other islands.

## From the first ship to a supply line

1. Complete two owned **Hafengebäude** on the same navigable sea.
   Open **Handelsrouten** in a harbor or the **Schiffsregister** under
   **Hauptauswahl**. The first visit opens **Neue Handelsroute**.
2. Use the arrows beside **Abfahrtshafen** and **Zielhafen** to choose
   the two coasts. The coordinate buttons locate them on the map.
   Select **Route anlegen**.
3. Choose **Hinreise**. Click the **Eisenerz** picture once to take as
   much as fits. A star means unrestricted. Clicking the picture again
   excludes it. The field below a picture selects it for editing without
   toggling it. Use the arrows or 5, 10, 20 and 40 for an optional maximum.
   **Unbegrenzt** removes the maximum. A dash excludes the item.
4. Use **Rückreise** for the other direction. Leave it empty to return
   without cargo. For a mine, bring food back. Select **Alle Waren**
   to toggle all goods or **Berufe** to choose individual people.
   **Alle Waren** leaves the profession page unchanged.
5. Keep **Verfügbare Waren laden** for normal service. Choose **Auf volle
   Ladung warten** on either leg when the ship should assemble a batch.
   Change it back at any time to let a partial load depart.
6. Return to **Handelsrouten**, browse ships with the lower arrows and
   select **Schiff zuweisen**. Repeat for more ships. Click the ship name
   for the actual load and sailing status. The route buttons show the
   maximum in each direction. The register shows actual usage out of 40.
7. Use the top arrows to browse routes. Change ports with **Häfen ändern**.
   **Anhalten** holds the assignment. **Fortsetzen** restarts it. To switch
   a ship to another route, select that route and **Neu zuweisen**.
   **Schiff freigeben** releases the selected ship. The demolition icon
   opens a separate confirmation for route deletion. Right-click dismisses
   the window. Applied orders survive dismissal.

For an unbuilt settlement, choose five boards, four stones and two
helpers with full loading. Eleven units complete this order. The receiver
needs no existing construction request. To carry up to fifteen boards
with the remaining room available to stones, cap boards at 15 and
select stones without a number. Full loading then waits for 40 units.
A maximum limits **each voyage**, not the receiver's total stock.

## Scheduling and custody

* A route has a monotonic number and two sites. Each departure site
  owns its own cargo rules. Each assignment pairs one stable vessel
  index with a route and next side. Several ships and overlapping
  routes can serve a dock. The next stop is determined separately from
  the immutable destination of a voyage already at sea.
* The command checks actual completed depots, ownership, distinct sites,
  water connectivity and the reachability of assigned vessels. A ship
  loading or carrying an expedition cannot be assigned. An assigned
  vessel cannot be called for an expedition, including while paused.
  Preparing a harbor still needs one builder, four boards and six stones.
* Goods and people share 40 places. A finite manifest cannot exceed
  40 or use all 40 and also specify unrestricted cargo. Configured
  finite items load first, followed by unrestricted items. Within each
  group explicit people use the first priority class and goods use
  settlement transport order, with stable inventory order for ties.
  With only finite items, full means their sum. Any unrestricted selection
  makes full mean 40. An unavailable item can keep a full order waiting.
* When both legs lack stock, a ship waits. An empty trip is useful only
  to pick up available cargo. A partial hold waiting for a full load
  remains aboard at the quay. It occupies no exclusive berth. Existing
  partial loads have first call, with the first ship rotating between
  harbor phases. A receipt, assignment, arrival or accepted storage
  order can trigger service between phases. A rejected storage order
  leaves dispatch timing unchanged. The 100-frame phase reviews inland
  supply and blocked routes. Movement consumes the same 16 ticks per
  water edge as before.
* The landward scheduler budgets at most one future load per direction
  per ship. Dock stock and existing transfers reduce the remaining
  request. It protects current reservations, local needs and expedition
  supplies, checks admission, then uses reachable stores by road cost
  and stable flag order. A ware stays in source stock until physical
  collection. A requested worker leaves through the normal exit.
  Explicit routes use existing people. They do not train a profession
  merely to fill the hold.
* A booking tracks a road actor. It is never extra inventory. The quay
  withdraws only available stock into the common ship manifest. Arrival
  transfers goods to a real depot in one operation. Subsequent consumers
  use the existing land economy. Unloading has no independent timer.
  Snapshots immediately before and after the arrival cover this boundary.
* A successful edit releases obsolete uncollected reservations. Road
  actors already in transit finish or recover normally. A held load
  can return to its own loading quay. If that quay is destroyed, the
  surviving ship keeps its load. A vessel already committed to delivery
  finishes the crossing or diverts by water to a friendly accepting
  store. If none exists, the items remain aboard. Rebuilding at the
  same site restores its interrupted routes without reassigning ships.
* At sea a shipment remembers previous ports. At a warehouse identical
  imports with the same history form a count. A unit may move on to a
  third port but cannot be sent back around a maritime cycle. Consumption
  reduces these counts against real inventory. This tracks aggregate
  stock at docks, not permanent identity after local consumption,
  storage elsewhere or transformation into another product.

See the [simulation](../src/logistics/campaign/ships/freight/trade.rs),
[inland orders](../src/logistics/campaign/ships/freight/trade/supply.rs),
[input](../src/render/interface/trade.rs) and
[painting](../src/render/interface/paint/trade.rs). The editor reuses the
warehouse grid, installed inventory pictures, text bank and bitmap forms,
Gold settings buttons, arrow art, help text, title bar, dragging, folding
and click handling. The layout, quantities, capacity readout and German
route actions are additions. The [comparison](M013_MARITIME_LOGISTICS.md)
explains the engineering references for custody and interruption.
