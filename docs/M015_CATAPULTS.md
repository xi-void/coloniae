# M015 · Catapults and territorial destruction

German Gold, native default profile. See [source investigation](ARCHAEOLOGY.md#m015--catapults),
[departures from Gold](DEVIATIONS.md#m015--catapults) and [verification](M015_VERIFICATION.md).

## In play

Place **Katapult** on a medium building plot where the mission permits it,
connect the flag to the road network and supply four boards and two stones.
A helper operates it without a tool. After completion, open the building
to see the helper and four stone spaces. A lit stone is inside the building.
A dark space can already have a stone on the way. The normal information,
demolition and navigation buttons remain available. Targeting is automatic.
There is no selection dialog, manual aim, range overlay or efficiency gauge.

**Alliances have no effect on catapults.** A ready, manned foreign barracks,
guardhouse, watchtower or fortress can be bombarded, including a treaty
partner's. This is original Gold behavior. Neither side changes diplomatic
state when a weapon aims, fires, misses, kills, burns a post or causes
neighboring property to be lost. Establishing an alliance during the
flight or reload has no effect on that shot or the next. Allies can fire
at each other at the same time. Ordinary military orders retain their
own rules, including rejection of an allied attack in campaign play and
the treaty change on a valid conventional free-play attack.

## From stone to shot

Construction uses the building's unpaid costs and builder ledger.
After completion the four slots are ordinary production stock. The
[M014 scheduler](M014_CONTINUOUS_SUPPLY.md) reopens demand as soon as a
place becomes available. The installed stone weight is 80. Preserve
unpaid local construction demand, competing consumers, reachable sources,
source dispatch limits, door and flag capacity and physical travel. A
quarry can send output directly. Warehouse deliveries and sea imports
use existing reservations. Coin orders remain separate.

For a ready gun, `stock + inbound <= 4`. A reservation represents a ware
somewhere on the route, counted once. On entry the ware ID retires,
inbound falls by one and stock rises by one. Committing a shot decreases
stock, increases production use by one and wakes demand. There is no
second debit at release or impact. Over an interval without demolition,
opening stock plus receipts equals final stock plus commitments. On
demolition add stock recorded in the existing loss ledger to the latter
side. Recover or redirect outstanding cargo using the normal freight
rules. A broken route can leave a carrier waiting, and a repaired route
can reopen demand. A stopped gun makes no new commitment. Stop releases
unsent requests, preserves physical deliveries and allows paid work to
finish. An older native save with a stopped gun exposes a one-way resume
button. The running Gold window has no production switch.

### Target draw

On a building work pass, consider each settlement in player order and
each weapon in stable entrance order. Require a completed, staffed gun
with its operator inside, enabled production and no active cycle. Empty
weapons wait for a delivery. Loaded weapons search rings **1 through 12**
on the wrapped odd-row hex map. Start a ring to the northwest and walk
east, southeast, southwest, west, northwest and northeast. Look up live
buildings by position. Exclude the center, the shooter's own buildings,
construction sites, empty posts, demolished posts, headquarters, ports,
civilian buildings and other catapults. Land connectivity and discovery
do not constrain the search.

**Use every eligible foreign post once.** The original search could
stop at five and could draw an own post before rejecting it. M015
deliberately removes both effects. There is no scoring, distance weighting,
strength comparison, treaty preference or reservation of targets. Multiple
guns may choose the same post. With no candidate the gun retains its stone
and consumes no gameplay random numbers. Otherwise take one Gold-style
gameplay draw modulo the complete candidate count, even for one post.
The ring order makes this repeatable. Duplicate wrapped images on tiny
worlds do not get extra entries.

Use Gold's nominal **70%** check on the next draw. The implementation
takes the remainder modulo 101 and accepts 0 through 70 inclusive
(71 of 101 residues). A larger value draws one of the six neighbors
of the intended post. Both outcomes commit exactly one stone and store
the two positions. A miss can land outside the initial search disk.
Angle is derived from the landing position.

### Clock and presentation

The simulation advances eight ticks per second at 1×. The building
pass occurs every 48 ticks at frame remainder 46. Two subsequent passes
advance and finish work. The next possible start is 144 ticks after
the previous start (18 seconds). No extra timer starts at impact.

| Age in ticks | Observable behavior |
|---|---|
| 0 | Choose target, roll accuracy, charge and start the directional animation. The shot also receives its first update this tick. |
| 0–20 | Aim and load. A paid shot is independent of its launcher. |
| 21–68 | Stone and shadow travel for 48 ticks. The launcher finishes its animation independently. |
| 69 | Resolve the live landing tile exactly once. |
| 69–72 | Show the four impact poses at the last flight projection. |
| 73–143 | Finish the work cycle. No second stone can be committed yet. |
| 144 | Re-evaluate the current stock, building and entire target set. |

The native renderer uses the installed directional scripts, signed launch
offsets and terrain heights. It projects the nearby wrapped image, draws
the shadow on the straight projected path and lifts the stone by up to
50 pixels. Sixteen fractional positions per tick smooth motion without
changing the authoritative clock. Like Gold, the overlay can cross fog
without revealing a post.

### Sound

**The launcher and projectile are intentionally silent.** The installed
directional animations have no sound instruction or subroutine call.
Gold schedules no dedicated sound for aim, release, flight, dust or stone
placement. A bombarded player can hear the ordinary military letter cue
64. Visible fire can play cue 46 on its animation cycle. Neither cue is
attached to every shot. See [the handler audit](ARCHAEOLOGY.md#impact-scenery-and-sound).

### Stones on the ground

At age 69 the simulation checks the actual landing node again. With no
building and a free object slot it places the small stones decoration
(3, map word `0xc803`). Every such landing uses graphic **503** and
shadow **603** from the installed map set. There is no random variant.
Dust at the last flight sample can briefly cover the stones. They sit
at the map node, under normal fog, animation and depth ordering. A nearby
flag can partly obscure them.

* Empty road interiors and water can receive stones. Road edges, traffic
  and underground resources are independent of the object slot.
* A flag, sign, tree, crop, other scenery, granite, fire, ashes or a
  previous stone prevents placement. Repeated misses do not stack.
  A building takes the building-hit path instead.
* The decoration has no decay timer. A road crossing the node leaves it
  in place. Construction, a flag, new growth or a survey sign can replace
  it. Removing the replacement does not uncover the old stones.
* The object is ordinary saved scenery. It yields no quarried stone,
  ammunition, inventory or refund. No random draw or extra save record
  is needed.

### Impact, combat and land

Read the **current** object at the actual landing node, even on drift.
A vanished target leaves no dangling victim. A post taken by the shooter
is immune. A different foreign occupant is evaluated in place. There
is no refund, pursuit or second draw. A nonmilitary building can receive
a hit notice without losing a soldier or being destroyed by a direct hit.

Remove the weakest soldier inside the post, including reinforcements
already admitted. Exclude an outside gate fighter. Record a casualty
without a melee victory. Remove one rank entry or unlink the resident
worker before demolition. The last casualty is already dead when the
generic evacuation handler runs. An incoming reinforcement still on the
road is a separate living soldier. If no soldier remains inside, interrupt
affected battles, settle already committed losses once, recover survivors
and withdraw inbound relief. A reinforcement crossing the doorway finishes
that step before starting the return trip. Soldiers farther away use the
ordinary road recovery schedule. Demolish using normal building, stock, worker,
freight and fire handling. Remove occupation and builder references.
Resolve simultaneous impacts in player and entrance order against the
updated map. The ordinary border pass then compares all surviving claims
and removes exposed infrastructure where required. Overlapping influence
can keep a destroyed post's tile under its former owner. A shot never
transfers a building, civilian workforce or warehouse inventory to the
shooter.

[Native v16](NATIVE_SAVES.md#siege-v16) stores the active cycle. Target
coordinates survive capture, road removal and launcher demolition. Saving,
rendering or changing playback rate does not reroll a shot.
