# M012 · Playing and managing a settlement

Start the release without arguments. Select **Freies Spiel** for one settlement or
choose a campaign to explore unknown land, fight rivals and sail. These controls
use the installed German artwork, fonts, strings and help. For the evidence
behind each interaction see [the source map](ARCHAEOLOGY.md#m012-player-interaction)
and [verification](M012_VERIFICATION.md).

## Mouse and pause

Click the object itself. A building and its southeast entrance flag have
different actions. A window takes precedence over terrain beneath it. Right-click
inside to close it. Right-drag the map to scroll with the hand anchored. The
opening click must be released before activating a control. The original
one-time pointer placement over the flag button or the first size tab still
applies. Close returns the pointer where the X server permits it.

Use **P** to pause and **V** to cycle 1×, 2×, 4×, 8× and 16×. You can inspect
windows and save or load while paused. Resume before issuing world orders.
The existing exception is cancellation of a pending road draft, applied on
the next tick. **F12** or the options button opens the Gold options window.
The camera, help, speed, music and window stack stay outside the replay.

## Buildings and roads

| Selection | What the player can do |
|---|---|
| Eligible site | Open the size or mine tab and choose a building. A greyed icon can reflect a mission restriction even on suitable terrain. |
| Construction order | The [order](M012_CONSTRUCTION_WINDOWS.md) shows the commissioned house. Watch deliveries and construction on the map. The burning house asks for confirmation. Click the building again after completion. |
| Woodcutter, forester, quarry, hunter, fishery and mines | Check staffing and output. Stop or restart new work. A worker already out in the field can finish a trip. A geologist sign describes the last survey, with no promise that a deposit is still available. |
| Well, farm, pig farm, donkey breeder, mill, bakery, slaughterhouse and brewery | Check the worker and supplies. Use the switch to stop new batches and input requests. Existing consignments can still arrive. |
| Sawmill, smelter, armory, metalworks and mint | Inspect stock and production. Manage competing inputs using distribution and choose tool weights under tools. The armory supplies the sword and shield for recruitment. |
| Shipyard and catapult | Stop production or firing. Roman campaign shipyards can switch between boats and ships. A loaded catapult needs a target. |
| Lookout | Check for a scout. An occupied lookout contributes sight. It has no production recipe. |
| Barracks, guardhouse, watchtower and fortress | Check occupation and control coin deliveries. Use the military panel for desired strength. Occupation and promotion take time. |
| HQ, storehouse and harbor | Click the book to switch between goods and workers. HQ has a third page for reserves. Use the harbor's ship button to prepare an expedition. |

The **i** button opens installed help. The arrow centers the entrance. Some
help describes features beyond this build. A burning house opens a separate
confirmation window. Choose the tick to proceed or the cross to abandon the
request. The HQ cannot be demolished. A captured post, a battle target and
a yard with its worker out building a hull are protected.

**Export valuable stock first.** Stored wares burn and spent materials are
not refunded. A committed consignment in motion keeps its identity. The
building button leaves the flag and roads. The entrance action can request
removal of both. If the flag still has protected freight or destinations,
the building can be gone while the flag remains. Check the result before
rebuilding. [Demolition and recovery](M012_RECOVERY.md) explains the loss
ledger, interrupted orders, evacuation and temporary waits.

Choose **Straße bauen** at a flag. Click a connected set of buildable steps
manually, an intermediate tile for a waypoint or a distant friendly flag for
automatic completion. Click the originating flag to abandon the draft. A
staffed segment can be removed from its road window. Watch the carrier walk
back or resume on a rebuilt segment. An interrupted load can wait until the
next 240-tick boundary. A disconnected path, cargo awaiting a slot or stopped
worker admission can delay recovery. Returning personnel can enter while
another worker is leaving.

## Sending specialists

Click a friendly **ordinary flag** connected by land to a store. Select
**Gelehrten rufen** for a geologist or **Erkunder aussenden** for a scout.
The HQ and working stores' own flags omit these orders. You can issue
several requests while another worker leaves, even at a full entrance
flag. A stored specialist needs no new tool. Training uses a helper with
a hammer or bow respectively. If the order phase finds no reachable
supplier, reconnect or restock and order again. Waiting for an occupied
exit needs no second click. [How dispatch works](M012_DISPATCH_EVIDENCE.md).

The geologist samples around the flag and leaves temporary signs for iron
ore, coal, gold, granite, groundwater or a dry or depleted site. There is
no mineral selector. A scout must walk to reveal ground. A campaign retains
explored terrain and live enemy activity after observers leave. In Freies
Spiel, Aufklärung controls whether exploration is required. See [field examples
and sign lifetime](M012_EXPEDITIONS.md) for two precise survey locations on
AKARTE07 and an exploration route in Roman I.

## Economy and military

Open the second bottom button or press **M** with diagnostics off.

* **Top row** — Distribution controls the six supply groups including mine
  food. Transport orders 14 freight groups. Select a group and move it one
  position or to an end. Tools controls the metalworks weights. Reset
  restores the selected panel's defaults.
* **At a store** — Select export or admission stop, then click a ware or
  profession. Each bit can be toggled separately. The circular arrows
  apply the selected operation across the displayed page. Export needs
  another suitable store and physical transport. Stop can prevent a worker
  returning. The book opens the HQ reserve page after workers. Use the
  rank buttons to adjust targets. Held soldiers are separate from free ones.
* **Military, lower middle** — The seven rows control recruitment, rank
  preference, field defense, attacking strength and occupation in the
  interior, intermediate area and frontier. Each depot needs a free helper,
  beer, sword and shield together. At 100% a complete kit recruits on the
  next 30-second pulse. At 90% one kit rounds down to zero. A new recruit
  can go straight into reserve or march to a post. See [management and
  recruitment](M012_MANAGEMENT.md) for the calculation and reservations.
* **Enemy post or HQ** — Click a currently visible hostile frontier target.
  Check available attackers, select a count and prefer stronger or weaker
  ranks. The group buttons choose preset quantities. Close before sending
  to cancel. The attack button commits a sortie. There is no recall after
  dispatch. A post keeps a defender. Troops must be able to march.

## Campaign shipping

In Roman IV, occupy the southwest coast and read the diary. On the marked
large plot, select **Hafengebäude** before placing any flag in its doorway.
Connect the new flag to your road network. A manually planted landing flag
there prevents construction. The same plot can also take ordinary houses.

* At the **Werft**, click the boat in the bottom row to switch to ships.
  The shipwright needs a nearby usable shore and thirteen boards for one
  ship. The gear controls production separately. Freies Spiel and the
  World Campaign retain the boat recipe.
* At the completed **Hafengebäude**, click the ship next to the stock
  controls. The button goes grey while one builder, four boards, six
  stones and a ship are being assembled. The order can precede launch.
* Click the vessel and choose **Schiffsregister**, or open the register
  under **M**. The **Ladung** button returns to the individual ship.
  For [one-off freight](M013_TRADE_ROUTES.md#one-off-transport) use **Waren
  verschiffen** on the ship and choose a loading port. For expeditions, browse the register
  with the arrows and center the view with the yellow pointer. Select a
  compass arrow to sail to an available coast. At landfall choose the
  anchor to found a harbor, explore onward or cancel to return the load.
  A blocked landing keeps the expedition aboard.
* Press **L** or click the globe to follow the newly explored coast on
  the **Landkarte**. Click the island, then the home port to travel back.
  The red buttons toggle territory, buildings and roads. The magnifier
  changes the map size. Right-click the picture to dismiss it. The
  [harbor light](M013_HARBOR_BEACON.md) starts at completion and stays
  lit during expedition preparation.
* Once the new port is built, place a workplace and connect its road.
  Ships automatically bring eligible staff and goods from connected
  settlements. The warehouse admission and export buttons still apply.
  Export sends existing stock away and prevents further admission of the
  selected item. Leave a store accepting local output.

* For [player-defined shipping](M013_TRADE_ROUTES.md), select
  **Handelsrouten** on a ship or in the register. Committing the first route
  takes control of freight on that sea. Pick the ports in order on the
  chart. At each stop use **Ladung** to choose a partner and goods.
  Click **Zur Karte**, **Übernehmen** and **Schiff hinzufügen**. A star
  means unrestricted, a number is a maximum per voyage and a dash excludes
  the item. **Alle Waren** selects goods only. Use **Berufe** for people.
  Leave the return empty for a one-way supply line.
* **Verfügbare Waren laden** takes available stock. **Auf volle Ladung
  warten** waits for the selected quantities or 40 with unrestricted
  items. On a busy road, high-priority water can continually overtake
  grain. For a brewery, try three of each with full loading to let grain
  clear the queue. Select a ship to inspect the hold and open its register.
  Free a ship before using it for an expedition. Deleting the last route
  on a sea restores automatic dispatch.

See [seafaring](M013_SEAFARING.md) for the evidence and remaining limits.

## Repeating the AKARTE07 session

Use **Freies Spiel → Szenario → Alte → akarte07**. Build the roads in the
[field guide](M012_EXPEDITIONS.md#in-play). After surveying, try these
building coordinates. They refer to the workplace, one step northwest of
its entrance. Save a separate checkpoint before each expansion.

1. Choose **Kohlebergwerk** at (6,54) by the western flag. Place **Wachstube**
   at (18,51) and connect its flag to the eastern route. Raise the fifth
   military row to fill the guardhouse. Check occupation after the recruits
   have walked there.
2. Place **Eisenschmelze** at (10,56) and connect its entrance directly
   to the HQ flag. Place **Eisenbergwerk** at (8,56) and connect its
   flag to the smelter's entrance. Pause, save and reload.
3. Save enough food for iron mining or stop coal extraction while the
   food chain develops. Put the **Mühle** at (15,51), **Brunnen** at
   (11,54), **Bäckerei** at (14,54) and **Bauernhof** at (16,48).
   Connect bakery to well and farm to mill. An automatic path may differ.
   Make sure every entrance joins the network.
4. Add **Schlosserei** at (9,51). Watch bread travel from the bakery to
   the mine and tools travel back to HQ. Available boards and initial ore
   affect the first batches. This example eventually needs more timber.

## Limits of this build

The statistical windows are inactive. Controls for unsupported actions are
hidden, shaded or inert. A changed situation can still invalidate a command
between drawing and its tick. Some rejection details are in the native title
or terminal and some remain English. Combat uses a fixed interception point
and one active melee per target. Exact Gold pursuit, contested posts, fog
edges, survey timing and naval behavior need more comparison. See
[open issues](KNOWN_ISSUES.md) and [the acceptance record](M012_VERIFICATION.md).
