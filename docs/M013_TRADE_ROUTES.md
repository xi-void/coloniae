# Player-defined maritime routes

26 December 2026 · [Player controls](M012_PLAYER_INTERACTION.md#campaign-shipping) ·
[German evidence](M013_TRADE_EVIDENCE.md) · [Verification](M013_SEAFARING_VERIFICATION.md) ·
[M014 verification](M014_MARITIME_VERIFICATION.md) · [Save v13](NATIVE_SAVES.md#maritime-itineraries-v13)

**Authorized gameplay deviation.** Gold makes its own freight decisions.
The M014 extension lets the player design a network. The
first committed route on a sea puts that sea under player control, including when
the route is unstaffed, suspended or interrupted. Existing loads
finish. Unclaimed automatic orders on that sea are released. Other seas
continue normal service. Delete the last route there to restore automatic
shipping. A paused or unstaffed route can therefore interrupt supply to a
previously automatic settlement. Plan connections for the other islands.

## One-off transport

Click an owned ship or select **Ladung** in the **Schiffsregister**.
Choose **Waren verschiffen**, then click the loading port on the chart.
The list favors an eligible ship already there and keeps your selected
ship when equally suitable. Full ships and ships with a current destination
remain unavailable for a call. If the ship is elsewhere, **Schiff
anfordern** brings it to this harbor with its hold intact. Wait for it to
dock. The call claims no stock. A shaded ship may have an expedition,
a service or an outstanding freight commitment.

1. Choose **Schiff beladen**. The pictures show the available stock.
   Click a picture to add one. Click the number beneath it to select the
   item without adding anything. Use **+**, **−**, 5, 10, 20, 40 or
   **Alle dieser Art**. **Berufe** switches to people without losing the
   goods selection. Positive quantities mark the proposed load. The right
   panel shows the selected type aboard, available and requested, along
   with the projected total and free places.
2. **Alles laden** fills available space in inventory order beginning with
   goods and continuing with people. **Auswahl löschen** clears both pages.
   For ten boards, select the board and click **10**.
3. Choose **Zielhafen wählen**. Click a plus on the chart. An X marks
   the current port or a port outside the available sea. Choose
   **Automatisch entladen** (default) or **Ladung behalten**. Click
   **Hafen anlaufen** to submit the load and voyage together. Until then
   **Abbrechen** or right-click backs up without touching the inventory.
   The simulation checks stock, vessel, both docks and navigation again.
4. Click the vessel on the water, or its **Ladung** button in the
   **Schiffsregister**. The arrows switch ships. Click its name to edit
   it, **Karte zentrieren** to locate it, or **Ladung anzeigen** to
   inspect quantities. Here **Schiff beladen** and **Übernehmen** load
   immediately at the dock. **Hafen anlaufen** moves even an empty ship.
   **Zielhafen wählen** can redirect a voyage without resetting its unloading policy. **Auftrag abbrechen**
   ends the course after the committed movement step. Cargo stays aboard.
5. For a split delivery, keep the load at the first destination. Choose
   **Schiff entladen**, select quantities marked with a minus and click
   **Übernehmen**. **Alles entladen** selects everything admitted here.
   Send the rest to the next harbor with automatic unloading. Refused
   cargo remains aboard. Resolve the storage policy and unload again or
   choose another harbor.
6. The ship stays under manual control until **Schiff freigeben** or
   **Route zuweisen**. Both require an empty, stationary ship.
   **Route verlassen** preserves committed deliveries. Wait for
   those to finish before giving manual orders. The register keeps the
   existing expedition commands.

Click **Umbenennen** in any completed harbor or click the selected harbor
name under the route chart. **Standard** removes the custom name. The
default is **Hafen x,y**. A name belongs to the chart site and reappears
on reconstruction. Orders refer to the current dock and do not resume
automatically at its replacement. Renaming a harbor is independent of
the route draft.

## Managing an archipelago in M014

1. Open **Handelsrouten** on a ship or in the **Schiffsregister** under
   **Hauptauswahl**. A ship selects its assignment. When it has none,
   opening from the ship favors a service at its current dock. The first
   visit with no routes opens a draft.
2. Choose **Neue Handelsroute**. The selected harbor can be the first call.
   Click the other harbors in sailing order. A plus marks an available
   harbor and X marks one outside the common sea. The number is the call
   order. Use **Ganze Karte** and **Flotte zeigen** to change the view.
   **Karte zentrieren** folds the manager and moves the landscape camera.
3. Click the route name in the draft to edit it. In ordinary overview use
   **Umbenennen** for the selected route. Select a port or ship and click
   its name below the chart to rename it. Typing replaces the selection.
   Home, End, arrows, Backspace and Delete edit it. Enter accepts and
   Escape cancels. Installed glyphs, 32 bytes and the 238-pixel entry
   width bound a name. The small labels shorten wide names.
4. Choose a numbered stop and **Ladung**. **+ Beladen** selects what to
   collect here and **Nach** identifies the final receiver. **− Entladen**
   shows the same instruction from the other end. Use the arrows by
   **Aus** to select a supplier. Switch partners to split the same good
   between destinations. Select **Berufe** for people.
5. Click a picture to toggle a shipment. A star means unrestricted and
   a dash excludes the item. The field below a picture selects it without
   changing it. Use plus, minus or a preset for a maximum per call.
   Minus at one removes the shipment. Use **Unbegrenzt** to remove a cap.
   **Alle Waren** toggles goods for that pair and leaves people alone.
   Choose **Verfügbare Waren laden** or **Auf volle Ladung warten** at
   the departure stop. **Zur Karte** returns to the draft.
6. **Hoch** and **Runter** reorder calls. **Ersetzen** takes a free port
   from the chart. **Entfernen** also drops instructions to that call.
   Use **Übernehmen** to submit the full plan or **Abbrechen** to discard
   it. Live ships continue working during editing. With P paused, resume
   before issuing orders.
7. Select **Schiff hinzufügen**, a ship and **Schiff zuweisen**. Repeat
   for each hull. Check **Ersetzt** before **Neu zuweisen**. A ship on an
   expedition is unavailable. **Freigeben** affects the selected ship
   on this route. **Anhalten** retains assignments. **Fortsetzen** resumes.
   **Löschen** opens a second confirmation.
8. Select a row to compare routes. S counts ships, H counts harbors.
   The three lists scroll independently. Each stop shows outgoing (+)
   and incoming (−) cargo. The strip below the chart pages through the
   selected stop's cargo with the other stop number, or a selected ship's
   actual hold. A highlighted destination shows where that ship is heading.
   Right-click backs out of a subwindow. Closing the window discards
   unsubmitted changes.

### Example with three stops

| Stop | Unload | Load |
| --- | --- | --- |
| 1 Alexandria | Ore from 2 and coal from 3 | 20 bread to 2 and 20 fish to 3 |
| 2 Eiseninsel | 20 bread from 1 | 20 ore to 1 |
| 3 Kohleinsel | 20 fish from 1 | 20 coal to 1 |

The fish stay aboard at Eiseninsel. No duplicate Alexandria stop is
needed. For a service delivering 120 items per circuit, send 40 boards
from 1 to 2, 40 ore from 2 to 3 and 40 fish from 3 to 1. Leave a stop
without outgoing cargo for an empty departure or a through crossing.

For an unbuilt settlement, choose five boards, four stones and two
helpers with full loading. Eleven units complete this order. The receiver
needs no existing construction request. To carry up to fifteen boards
with the remaining room available to stones, cap boards at 15 and
select stones without a number. Full loading then waits for 40 units.
A maximum limits **each voyage**, not the receiver's total stock.

## Scheduling and custody

* A route has a monotonic number and two or more distinct sites. Each stop
  owns its own cargo rules. Each assignment pairs one stable vessel
  index with a route and next call. Several ships and overlapping
  routes can serve a dock. The next stop is determined separately from
  the immutable destination of a voyage already at sea.
* The command checks actual completed depots, ownership, distinct sites,
  water connectivity and the reachability of assigned vessels. A ship
  loading or carrying an expedition cannot be assigned. An assigned
  vessel cannot be called for an expedition, including while paused.
  Preparing a harbor still needs one builder, four boards and six stones.
* Goods and people share 40 places. A finite manifest cannot exceed
  40 at one stop or use all 40 and also specify unrestricted cargo. Configured
  finite items load first, followed by unrestricted items. Within each
  group explicit people use the first priority class and goods use
  settlement transport order, with stable inventory order for ties.
  With only finite items, full means their sum. Any unrestricted selection
  uses the remaining usable space. Through loads occupy real slots.
  Finite pickups at intermediate calls reserve through space only when
  their receivers admit the item. Missing stock for an accepted item can
  keep a full order waiting.
* When all stops lack stock, a ship waits. An empty trip is useful only
  to pick up available cargo. A partial hold waiting for a full load
  remains aboard at the quay. It occupies no exclusive berth. Existing
  partial loads have first call, with the first ship rotating between
  harbor phases. A receipt, assignment, arrival or accepted storage
  order can trigger service between phases. A rejected storage order
  leaves dispatch timing unchanged. The 100-frame phase reviews inland
  supply and blocked routes. Movement consumes the same 16 ticks per
  water edge as before.
* The landward scheduler budgets at most one future load per stop
  per ship. Dock stock and existing transfers reduce the remaining
  request. It protects current reservations, local needs and expedition
  supplies, checks admission, then uses reachable stores by road cost
  and stable flag order. A ware stays in source stock until physical
  collection. A requested worker leaves through the normal exit.
  Explicit routes use existing people. They do not train a profession
  merely to fill the hold.
* A booking tracks a road actor. It is never extra inventory. The quay
  withdraws only available stock into the common ship manifest. Arrival
  transfers only due items to an admitting depot before new loading. Subsequent consumers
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
