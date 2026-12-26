# Ship construction, seafaring and maritime logistics

Intermediate milestone between M013 and M014, December 2026.
[Player controls](M012_PLAYER_INTERACTION.md#campaign-shipping) ·
[Verification](M013_SEAFARING_VERIFICATION.md) ·
[Direct DOS comparison](M013_DOS_SEAFARING.md) ·
[Landkarte and harbor lights](M013_SEAFARING_PRESENTATION.md) ·
[Shipyards](M013_SHIPYARD.md) ·
[Freight and Widelands](M013_MARITIME_LOGISTICS.md) ·
[Player routes](M013_TRADE_ROUTES.md) ·
[Capacity and timing](M013_TRADE_EVIDENCE.md) ·
[Native saves](NATIVE_SAVES.md#maritime-extension-v11)

## Why the whole menu went grey

**Verified native defect.** The private Chapter IV save already has the
occupation unlock. At (8,36), the map, territory and large-site query all
pass. The vacant southeast entrance at (8,37) has both walkable and
swimmable edges. The general house validator rejected every plot whose
entrance touched navigable water. The button builder used this same
validator for each choice. It therefore showed a full set of unusable
pictures. Separately, planting a flag through the general road code could
make the entrance a landing flag.

**Observed in German Gold.** On the same map the original program offered
the harbor alongside ordinary large buildings after occupation. Both
a farm and a harbor created an ordinary flag. Manually planting a
landing flag first removed eligibility until that flag was removed.
The [DOS record](M013_DOS_SEAFARING.md) details the independent
settlement, flag types, script progression and map comparison.

**Verified in reconstructed Gold.** The references below are relative
to the supplied source tree.

| Decision | Source and native treatment |
|---|---|
| Terrain and footprint | `game/sites.cpp:235–418` evaluates the six faces, blocking objects, nearby trees, the entrance and the west, northwest and northeast footprint. Check adjacent height differences up to three, the entrance no more than one higher, and the large site's twelve outer neighbors within two. Trees and nearby buildings can reduce the available size. The existing native site query remains authoritative. |
| Marker and water | `game/sites.cpp:740–753` tests bit 6 of the lower triangle. The harbor alone needs the marker. `game/terrain.cpp:543–590` concerns generating markers. Do not recalculate them at runtime or require an available ship. Water connectivity is a separate navigation test. |
| Ownership and permission | `game/actwin.cpp:134–215,443–481`, `game/sites.cpp:704–730`. Check the player, site and gate, catalogue size, locked entries, HQ exclusion, campaign permission, military exclusion within four rings and the harbor bit. Filter unavailable types before allocating buttons. Preserve temporary refusal when the live site cannot accept the command. |
| Gate and placement | `game/trans.cpp:702–745`, `game/buildings.cpp:288–292`. Keep the walkable gate, ownership, road connection, footprint and existing landing checks. A successful house creates a normal entrance. A manually planted shoreline flag still follows the separate landing rule. Harbors bypass leveling. |
| Native command | The menu previews `Logistics::plan_site`. `Command::Found` rechecks before `found_site` mutates the topology. `Network::attach` makes the new entrance ordinary. The road builder still determines legal land and water paths. Scripted starting houses retain their separate entry point. |

## Mission and mode

**Verified installed evidence.** `DATA/MISSIONS/MIS_0003.RTX` selects
map 203, two computer players, four computer barriers and directed
alliances. All houses become available except types 23 and 16. Event 1
requires ownership of (10,37) and enables both. Event 2 requires
exploration at (36,47). Event 30 checks ownership at (97,68), with the
existing victory counter, gateway change and unlock downstream. Reaching
the first new port has no special victory effect. The campaign retains
the original diary subscriptions, persistent exploration and live
visibility. The fleet posts ship completion, expedition readiness and
landfall through existing mail.

A read-only scan of 48 installed WLD files with the native map reader
found marker bits in MISS203 (13), MISS205 (15) and MISS207 (8).
Roman VI and VIII enable all houses at the start. The installed Free
Play and World Campaign maps in this scan contained none.
`game/setupmenu.cpp:650,691,720` and `game/bldwin.cpp:396–417` restrict
the ship selector to Roman campaign mode. The harbor preparation
button itself is attached to the warehouse kind. Free Play supports the
waterway boat product. No new naval attack or shipyard mode was added.
The rival planner does not build fleets. The original military target
handling in `game/military_master.cpp:152` recognizes harbors, which
does not establish computer expedition planning.

## Changes to the earlier implementations

M009 already supplied the campaign graph, ship list, field travel,
visibility and a way to send and found an expedition. Its separate
shipwright journey spent boards early, could create an invisible worker
and made no use of ordinary road freight between ports. M012 added the
register, directional orders and warehouse controls. The direction was
a point twelve steps away and the player needed a free ship before
requesting supplies. M013 supplies the existing employee and goods
recovery, settings, reinforcement, mail, 8 Hz clock and rendering paths.

* The [physical yard](M013_SHIPYARD.md) uses the employee, tool,
  stock, outdoor path and installed work script. The first of thirteen
  board deliveries creates a hull. Each later delivery advances it.
  The ship is available only after launch.
* A port has at most one preparation. The yard can still be building
  its ship. Remove available uncommitted stock, order the shortfall
  through real roads or another port, and dispatch a builder through
  the ordinary gate. The harbor button is disabled while preparing.
  The required four boards and six stones come from the harbor cost.
  The same one builder and ten units belong to the vessel only after it
  docks. See `game/harbors.cpp:605–666,809–843` and
  `game/bldwin.cpp:647–654,1034–1054`.
* `game/continent.cpp:45–85`, `game/harbors.cpp:190–234,349–370`
  and `game/ships.cpp:443,618–709,759–827` establish sea identity,
  coastal approaches, travel, reveal and directional search. The native
  chart indexes connected all-water vertices once. Check reachable,
  unowned large markers on the six sides of rings 3 through 129. The
  direction indexes name the traversal of each side. The first side
  starts northwest and proceeds east. `game/cursor.cpp:431–466` tracks
  edge crossings and `include/map.hpp:161` reports them. The compass
  omits the wrapped copy of a marker. Using the shortest wrapped
  displacement here incorrectly added two western arrows in Roman IV.
  The original register at the first port offered northeast, southeast
  and south. Water travel itself wraps. A breadth-first search in fixed
  direction order finds a shortest approach on that sea.
  Ships spend 16 ticks per edge and reveal a radius of three underway
  and six at landfall. Render-time substeps do not advance the clock.
* A player can explore further, found or recall. A failed landing keeps
  every item aboard. A successful one transfers the builder and stock
  to an ordinary construction site. Recall preserves the committed
  crossing and seeks a reachable friendly harbor for the expedition.
  An idle vessel can resume ordinary shipping. See
  `game/ships.cpp:368–415,840ff`. The shortcut and mouse orders use
  the same reachable destinations.
* `game/shipwin.cpp:70–237,379–433` and `game/desktop.cpp:1295–1330`
  inform selection, register layout, cargo, compass, center, harbor
  and cancel. Click at the ship or a neighboring node. Read names from
  the installed text bank starting at entry 200. Native assignment
  uses stable ship order. The suffix after the first 39 names is an
  approximation. `game/mapdraw.cpp:731ff` and the installed national
  anchors at file offset 0x1c9940 supply the preparation artwork.
* [Automatic transport](M013_MARITIME_LOGISTICS.md) bridges real road
  economies, sharing 40 places between personnel and goods. The
  investigation records Widelands, s25client and libsiedler2 revisions,
  licenses, handler locations and trade-offs. Automatic service is the
  default. The first [player-defined route](M013_TRADE_ROUTES.md) takes
  over freight on its sea. Both modes use the same physical ships, stock
  and road actors. The [architecture](ARCHITECTURE.md#maritime-simulation)
  explains ownership at transfer and save boundaries.

## Confidence and limits

The [deviations](DEVIATIONS.md#intermediate-shipping-milestone--revisions-to-d60-and-d61)
cover native shore selection, docking, sector comparison, assignment
and recovery. Precise cursor drift, ties, name order, timing under
contention and artwork at every interpolation phase remain unresolved.
The [verification record](M013_SEAFARING_VERIFICATION.md) distinguishes
on-screen play, automated campaign commands and synthetic evidence.
This work does not close M013 or start M014.
