# M013 · Shipwrights and seagoing hulls

**A completed ship requires thirteen successful board deliveries.** The
first creates the hull. The next twelve advance it through three stages
of four work increments each. A boat for a waterway remains a one-board
indoor product. This report separates the evidence for those rules from
the native tests. The tests below use generated maps and installed art.
They do not establish interactive acceptance on Roman IV.

## Evidence from reconstructed German Gold

Paths are relative to the reconstructed Blue Byte sources. These findings
describe code behavior. No shipyard timing here was measured in DOSBox.

| Question | Handlers and verified behavior |
| --- | --- |
| Which game exposes the switch? | `game/setupmenu.cpp:650,691,720` and `game/bldwin.cpp:405–417,612–621` distinguish the Roman campaign from the world campaign and unlimited play. The Roman workshop button shows the current mode, `io201` for boats and `io200` for ships. The player can change it during work. |
| What does the yard cost? | `game/gametabs.cpp:238–240,319,359–360` specifies a medium building, two boards and three stones, six board storage places and fourteen work passes. Equipping a new shipwright uses one hammer. The board and boat carrying jobs both resolve to the shipwright profession. |
| When does work start? | `game/buildings.cpp:792–811,1505–1510,2243–2280` initializes boat mode. In ship mode the worker first searches for a shore. A later work visit can dispatch a board. Starting requires the worker at home and production enabled. The last work pass waits for the worker's return. Failure to find a shore resets boat mode and posts a message. |
| How often does work advance? | `game/trans.cpp:1107–1120`, `game/figures.cpp:426–449` and `game/mapaimer.cpp:218–223` advance figures every tick and call building work on frame 46 modulo 48. Entering the animation runs its first step immediately. The next dispatch can occur on the work visit after the fourteen passes finish. |
| Which shores qualify? | `game/buildings.cpp:146,1597–1617,2008–2057`, `game/continent.cpp:69–96` and `game/random.cpp:96–99` give a same-continent ring search out to eight steps. A passable, unflagged land point must neighbor at least one all-water point. The search stops after five candidates. A single gameplay draw selects among the results. A harbor marker is unnecessary here. |
| When is the board used? | `game/buildings.cpp:2263–2277` subtracts stock on dispatch. `game/mapaimer.cpp:386–390` charges the player on beginning the work animation. `game/aimer.cpp:427–441` creates the first hull or works on an existing one. `game/owner.cpp:1615–1658` clears the object after the final increment. |
| How is it drawn? | `game/sites.cpp:280`, `game/mapview.cpp:1146–1159` and `game/objpics.cpp:92–94,147–149` make a partial hull impassable and draw the previous stage in full, then the current stage from the bottom in quarter-height increments. The current shadow is complete. `game/mapdraw.cpp:951–960` draws a standing shadow beneath the worker's scripted figure. |
| Where does the ship go? | `game/ships.cpp:192–212,422–438,715–739` chooses an adjacent sea starting northwest, places the figure at the shore and initializes an empty idle ship. `game/aimer.cpp:432–440` releases the yard's shore and issues the ship message. |

**Verified in the installed German data.** The entry identified by
`include/romanim.hpp:43` in `DATA/ANIMDAT/ROM_ANIM.DAT` expands to 56
visible steps. All referenced work pictures exist. There are six sound
cues, alternating IDs 28 and 22 at zero-based steps 15, 20, 22, 27, 43
and 48. The BOOT pairs at slots 24–29 contain the three stage images
and their shadows. The Roman shipwright carrying a board has distinct
walking art from the empty worker and the boat carrier across all six
directions and eight phases. The installation test checks asset selection.
Playback through an audio device requires a separate check.

## Native simulation and saved work

The [yard handler](../src/logistics/campaign/shipyard.rs) uses the normal
assigned employee, southeast entrance, off-road movement, cargo ID and
return through the gate. The production pass requests a dispatch. The
campaign consumes those requests within the tick and handles a completed
launch. The worker's outdoor task records the selected shore and current
script step. A board remains an identifiable carried ware until work
begins. A blocked first delivery can bring that same board back through
the gate with an inbound reservation, or offer it for ordinary distribution
if replacements filled the store. A paid hull stays in the map overlay
between visits, including when the yard is stopped or making boats.

On resume the scripts come from the installation. The existing save
fingerprint remains usable because the asset reader requires exactly 56
steps and the art and sounds are excluded from the saved simulation.
Validation checks the employee, workplace, claim, shore, carried board,
stationary work position, pose bounds and hull encoding. The legacy yard
record retains its original field order. An old partial hull moves from
the campaign overlay into a passable, unflagged map location. A legacy
outbound journey had already charged its board, so migration moves that
unit from cumulative usage into the existing worker's hands until arrival.
The worker replans from the saved position. A returning trip has no board.

### Intentional engineering differences

* `game/buildings.cpp:1198–1215` can fall through to indoor consumption
  when the ship dispatch failed or only selected a shore. The native
  search spends no board. `game/buildings.cpp:841–845` reads the current
  mode at completion. Native completion follows the job that actually
  began. Changing modes or stopping affects subsequent work and cannot
  turn an outdoor delivery into an extra boat or discard an indoor batch.
* The native search checks the route from the entrance and excludes
  another worker's claim or yard's shore before selection. This avoids
  simultaneous yards choosing the same spot. It can change the selected
  shore and the timing of a retry. A temporarily inaccessible paid hull
  remains assigned.
* Native ships enter the fleet on the adjacent all-water node. Gold first
  places the figure on the hull node. This can change the initial displayed
  position and distance to the first pickup. Existing paid hulls imported
  from earlier native saves can require a second-ring water search.
* Demolition releases the employee through ordinary worker recovery and
  preserves a carried board. An existing partial hull remains on the map.
  Recovery of an abandoned hull by a different yard and the exact Gold
  destruction sequence remain unresolved.

## Repeatable checks

Run the [shipyard tests](../src/logistics/campaign/shipyard/tests.rs)
with the read-only installation root in `S2_DATA`.

```sh
cargo test --locked --lib 'campaign::shipyard::tests' -- --include-ignored --nocapture
```

The two-yard test uses a generated 64 × 48 Roman campaign coast, seed 42,
an HQ at (12, 14) and yards at (8, 11) and (17, 11). It issues construction,
road and recipe commands. Normal crews build, deliver stock, equip two
shipwrights and work two distinct hulls concurrently. In the focused run
both ships had launched by tick 11,944. Four boards and six stones built
the yards. The hulls consumed 26 more boards and produced no waterway
boats. The test visits all twelve partial states and checks save round
trips while carrying, working, returning, waiting, building two hulls and
after a launch. A resumed simulation from simultaneous construction has
the same final checkpoint as uninterrupted play.

Smaller diagnostic tests supply an already staffed yard to isolate missing
shore, switching modes, suspension, demolition during a trip, invalidated
delivery, old saves and rejected worker states. A separate world campaign
test checks the absence of the seagoing recipe. These fixtures contain no
campaign save data, installed artwork or executable bytes.
