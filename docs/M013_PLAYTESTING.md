# M013 · Warehouse departures, military interaction and visibility

M013 remains open. See [source evidence](ARCHAEOLOGY.md#m013--dispatch-sight-attacks-and-information-fields)
and [D58, D77 and D78](DEVIATIONS.md). No new movement model, save format,
artwork or gameplay shortcut is required.

## Which save was tested

**Observed locally.** Slot numbers are reusable. The requested Roman II
snapshot was number 8, tick 40,222, CRC32 `030b8fa6`. The available slot
5 was number 12, tick 49,396, payload CRC32 `d87cf08a`, map `MISS201.WLD`.
The previous generation was also different. The results here refer to
number 12 only. Recheck number 8 if an archived copy becomes available.

Make a private working copy of the slot. Use a separate state and
configuration directory, outside the project. Set `S2_DISPATCH_SAVE` to
the copy. For the independent L03 regression use the archived tick 24,570
copy described in [known issues](KNOWN_ISSUES.md#l03-fortress-occupation).
The current slot 4 has already advanced. Neither slot is an installation
dependency of the game. With the optional variables absent the two private
scenarios cannot supply evidence even if the remaining suite passes.

## Departure measurements

The north store at (17,47), flag 103, has two free generals. The receiving
store at (16,57), flag 77, refuses generals. Clear that refusal and choose
**Auslagern** for generals at the source. Keep the HQ's original policy.
For repeatability submit both changes in that order on the first tick.
Record the first appearance of each worker ID physically leaving on
`Duty::Transfer`, before arrival. Use the same save and orders on both
versions. No attack is needed to reproduce the delay.

| Native build | First departure | Second departure | Gap | 1× | 2× | 4× |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Before this change | 49,485 | 49,581 | 96 ticks | 12 s | 6 s | 3 s |
| Revised | 49,397 | 49,417 | 20 ticks | 2.5 s | 1.25 s | 0.625 s |

Times convert measured tick differences at the specified playback rates.
They assume the host keeps pace. The 20-tick gap is specific to this
route. Other gates can take longer.

**Root cause and intentional deviation.** A free door could wait through
an entire empty goods turn. For active personnel exports, check every
four frames after normal work. A person uses the existing gate through
the exit walk. Try eligible staff when goods cannot leave. A queued
reachable ware gets its turn through the normal porter scheduler. Mark
the next personnel preference on actual porter departure. Pure goods
exports remain on the 48-frame cycle. Recruitment, orders, stock held in
reserve, reinforcement travel, walk speed and the 8 Hz clock are unchanged.
Outcomes competing for the same people or door can change. Fulfilment
still requires an accepting connected store. A full ware flag blocks new
goods. The [existing M012 distinction](M012_DISPATCH_EVIDENCE.md) permits
a person to walk out without consuming a ware slot.

**Regression checks.** Five generals leave individually, with and without
competing freight. Check the occupied door, distinct IDs, conservation on
each step, both deliveries and the exact resumed result. The private
mouse test repeats the two transfers during a sortie and compares the
restored run from tick +32 through +1,200 with uninterrupted play.
It compares final checkpoints at 1×, 2× and 4×. In a separate X11
session, open the two Lagerhaus books. Hovering the last soldier shows
General in both windows. Clear the receiving stop mark and select the
source export. The source showed two, one and zero. Two generals appeared
on the road. After changing from 1× to 2× and 4×, the receiver showed two
and the source zero at tick 49,961.

**Secondary engineering comparison.** Widelands at
`c5ceba048802cea09929a668f1750eca3ea051f9` separates acquisition
(`src/logic/map_objects/tribes/warehouse.cc:1038,1649`) from a queued,
timed building exit (`building.cc:49,641–701`). A queue avoids repeated
busy-door searches but requires wakeup and removal bookkeeping. The
existing native gate already models occupation. A short deterministic
retry reuses it without adopting the Widelands one-second interval,
copying implementation code or adding serialized queues. See the
[license and comparison notes](M013_HISTORY.md#widelands-engineering-comparison)
and [RttR comparison](M012_DISPATCH_EVIDENCE.md). Only Gold specifies
the original interaction.

## Exploration, territorial flags and attacking

**Native defect.** Terrain was remembered while current observer counts
hid actors and blocked orders. At (36,31) on the copy, the previous
renderer and attacker query reported explored land, no current sight
and zero attackers. The revised query finds ten. The same distinction
applies at (33,27). The unmanned (33,36) barracks and the unexplored HQ
remain unavailable.

* Exploration is permanent. Reuse it for enemy buildings, construction,
  workers, soldiers, wildlife, fire, battle audio, interaction and player
  command validation. A scout must walk before revealing its route. Tests
  move it beyond the four-node disk, then check live visibility. Contact
  works whether exploration or ownership comes first. Removing a post or
  lookout cannot subtract known cells. Free Play with Aufklärung off
  exposes the map. The original minimap uses the same visibility option.
  The native minimap control was inactive during this run. The later
  [Landkarte checks](M013_SEAFARING_PRESENTATION.md) cover both settings.
* A fixed flag frame group ignored occupation. Reuse the current threat
  classifier and fetch four installed animation frames per group. Test
  all three groups, two cycles, four building types and four nations.
  Moving a rival between bands and removing it changes the indicator.
  The coin stop sign reads its own policy independently.
* Click the occupied barracks. On **Aktionsfenster** increase 1/10 to
  2/10, select strength and confirm with crossed swords. The normal
  command path rechecks occupancy, target owner, campaign alliance
  rules, frontier, active battles, strength and routes. Only eligible
  posts and HQs qualify. Harbor influence alone grants no target. The
  quantity choices and weak/strong selector use the same sortie path.
  Keep a defender at each source. Existing garrison reconciliation
  replaces missing soldiers when stores and roads permit. No F7 or
  diagnostic attack command was used in the mouse run.
* In the 854 × 480 release session, two mouse-selected attackers took
  the post. Its flag changed from yellow to blue, with two nearby
  buildings burning after the territory changed. The automated test
  separately checks two launched journeys, off-origin movement,
  casualties, save restoration and speed independence. The capture was observed in this run. Other battles can end differently.

**Unresolved.** Node-based discovery approximates Gold's triangle edges.
The existing native search checks terrain reachability within 84 steps
and chooses sources by distance and stable coordinates. Equivalence to
the DOS ring scan, entrance approach, same-distance ties, reinforcement
timing, interception and post-capture administration is unproven.
The game does not reproduce the DOS long-distance byte wrap.

## Shared contextual information

**Direct comparison.** German Gold 1.51 in DOSBox 0.74-3, 640 × 480,
50,000 cycles, private installation copy. Move Militär aside and hover
over the last three rows. The Hauptauswahl information field at
(237,287), 166 × 12, matches native RGB fingerprints for **Landesinnere**,
**Landesmitte** and **Grenzgebiete**. The second of those names is in the
supplied image. Both buttons on each row give the same label. The
regression checks all 1,992 pixels of that field for each label.

**Native checks.** Leave Hauptauswahl, Gebäude, Produktivität and Militär
open together. A single exposed control supplies the text for each
eligible field. Verify immediate change, background restoration on exit,
and a covering title blocking the control underneath. The installed
bitmap font, palette shading, alignment and dimensions belong to the
receiving field. This also covers the existing inventory, tools, warehouse
and action-window information lines. There is no floating tooltip. Full
DOS comparisons for every receiver, long clipped captions and capture
during drags are still outstanding.

## Save notices

In a private copy schedule the normal 30-minute notice two steps after
load for interactive testing. The automated interval tests cover the elapsed wait. Open Post, click the disk, cancel and confirm the warning remains.
Choose a slot on the second attempt. Post changes from 2/2 to 1/1,
showing the earlier military occupation letter. Loading the new file and
opening Post again shows that letter without the obsolete warning.

The slot tests check both reminder types, the 14,400-tick restart,
automatic and manual success, cancellation, corrupt targets and a queued
warning at a save boundary. Other letters, serials, read state and other
pending commands survive. Plain replay checkpoints preserve the original
state. A replay of host mail
must include successful save boundaries. Timing and letter removal follow
the [documented distinction](M013_MAIL.md).
