# M009 campaign source map

The [player guide](../README.md#campaign-play) describes the native controls.
[Verification](M009_VERIFICATION.md) distinguishes exercised behavior from
the open work below. Paths beginning with `game/` or `include/` refer to
the reconstructed Blue Byte tree. Paths beginning with `DATA/` refer to the
separately installed German Gold edition. This report contains observations
and references. No original script, executable table, save, sample, diary
text or screenshot belongs in the source distribution. Existing provenance
and license restrictions still apply.

## Scenario inputs and progress

**High confidence.** `game/missions.cpp:94–130,166–608`, especially
`LoadMission`, identifies the two RTX sections and the meaning of house,
worker, ware, animal, AI, barrier, alliance and event arguments. The first
ten installed scripts are `DATA/MISSIONS/MIS_0000.RTX` through
`MIS_0009.RTX`. They select `MISS200.WLD` through `MISS209.WLD`.
`src/assets/mission.rs` limits record sizes and validates the active graph.
The current reader targets these files. Do not treat it as a general map
scripting language.

* The first chapter places the HQ at (33, 39). Its inventory includes
  40 helpers, 4 geologists and 15 boards. Woodcutting, stone cutting and
  sawing are available immediately. New permissions are distinct from
  terrain suitability. The starting inventory comes from the script.
* In chapter X a fortress at (61, 68) lies near the rival HQ. The script calls
  `TRANS::NewBuilding` directly (`game/missions.cpp:213–221`,
  `game/trans.cpp:702–737`). It checks building size. Sending this order
  through the activity menu's exclusion radius rejected a legitimate site.
  The mission entry point retains normal placement and road validation but
  omits the extra spacing rule. The installed fixtures accept all sites.
* For the World Campaign, cross-check the nine 63-byte records starting
  at German `S2.EXE` offset 0x1ca1f4 with `game/missions.cpp`,
  `game/settings.cpp:265–294` and the files under `DATA/MAPS2`.
  The first three fields are successor indices, followed by a map name.
  Read the WLD player count at byte 35 and the two arrays of little-endian
  HQ coordinates at 56 and 70. Normal stock and Roman graphics for all
  sides are provisional. National casts and difficulty settings are incomplete.

**Event timing.** `game/trans.cpp:1121–1134` schedules Roman events at
frame 14 modulo 20 and the World headquarters check at 159 modulo 160.
The existing initial frame and pre-increment put those first calls at ticks
13 and 158. `game/events.cpp:155–169,222–330` inserts in the first free
slot, counts dependencies and checks position, sight, contact, land,
mineral discoveries, buildings and wares. Active slots are visited in order.
A text event waits for the current text to close. A newly inserted lower
slot waits until the next scan. The Rust session serializes both the active
slots and counter values. Installed scripts fit the 40 Gold slots. The
adapter rejects unrecognized command forms. No arbitrary code runs.

**Inferred correction.** All ten ownership objectives have decoration 22
in the WLD object layer. Nine scripts replace that decoration with 23.
Roman IX tests ownership at (127, 48) but its placement arguments describe
(19, 127) and decoration 48. MISS208 has only 112 rows. Wrapping the latter
position finds open water at (19, 15). The native correction recognizes
only this malformed chapter, tuple and closed gate. It opens the objective
at (127, 48) without writing out of range. See the ten-graph regression and
D42. No claim is made about what a particular DOS memory layout displays.

**Outcome.** The final Roman event signals victory and supplies unlock bits.
`game/playerst.cpp:425–449` can award World completion to a computer winner.
Credit a human only after the opposing HQs fall. Losing the human HQ means
defeat in this build. Roman defeat outside the scripted graph is inferred.
The local profile uses two independent six-byte records with a magic and
a little-endian open-chapter mask. The host writes through a temporary file
and rename, using the save system's installation guard. Direct chapter
selection remains a testing aid. A result screen and campaign selection
map are outstanding. The gate ends the session as in
`game/missionwin.cpp:152–166`. Use `continue` to open the highest unlocked
chapter. Multiple World successors can be selected explicitly by number.

## Territory, logistics and combat

* **Confirmed basis.** `game/owner.cpp:584–597,634–810,829` and
  `game/gametabs.cpp` distinguish occupation, protected building and
  entrance footprints, strength and sight. The HQ has radius 10 and sight
  12. `territory.rs` recomputes finite influence disks on changes to
  occupied sources, preserves an incumbent at equal strength and publishes
  the resulting borders to every side. A change of sight or occupation
  checks contact. Do not use the renderer to discover an opponent.
* **Military evidence.** `game/garrison.cpp:201–307,331–403,441–490`
  covers frontier range, threat, strength and eligible attackers.
  `game/army.cpp:211,296–309,703,790,1072` covers fight rounds, rolls,
  taking a soldier and attacking. The native model retains one resident,
  adds road reinforcements, tests continent and frontier, uses the default
  half sortie share and a 42-node cutoff, and keeps integer truncation.
  Distance stays wide. A byte wrap at 256 would allow implausible attacks.
  Ranks have three to seven hit points. A miss consumes one gameplay
  draw. A successful attack roll draws again for the parry check.
  `game/buildings.cpp:1644–1755` informs stone use, range and miss testing.
* **Limits.** Per-post staffing, the fixed journey cadence, weapon flight,
  alternating attacks and one attacker per target approximate Gold.
  Field travel is a deterministic breadth-first search. No exact crowd
  avoidance, free-field interception, coordinated waves, retreat, full
  reinforcement rerouting or garrison settings panel. A capture transfers
  influence and retains the occupying soldier. Economic ownership of all
  surviving roads, buildings and stores is not migrated. Defeated sides
  stop planning but their remaining logistics can finish work. Catapult
  targeting is limited to human batteries. Loss of territory does not
  replicate every demolition, burn or evacuation rule.
* **Economy boundary.** Each side uses existing gates, staffing, carriers,
  reservations and economic updates. They share the original landscape
  and published claims. Changes to supplies, trees, hunting, grading and
  deposits remain local overlays. Near a contested frontier independent
  harvesting or overlapping features can still diverge. Event counts
  approximate Gold accounting with ready workplaces, stock and physical
  wares. Validate these against played missions before claiming parity.
* **AI.** `game/trans.cpp:1175`, `game/blackboard.cpp:476` and
  `game/buildplan.cpp:145–171,213,236` inform player slots and the wood
  economy. `computer.rs` staggers a deterministic local planner, tries
  orphaned sites, evaluates short legal road plans, then places and
  connects projects through the same construction checks. The retry
  interval, priorities beyond timber, tie breaks and frontier score are
  engineering choices. The planner lacks Gold's full blackboard, naval
  planning and computer-versus-computer warfare. A blocked preferred site
  can stall expansion. Computer speed or difficulty parity is unverified.

## Field work and shipping

`game/aimer.cpp:114–270,326,426`, `game/owner.cpp:295–311` and
`game/objpics.cpp:77–78,138–139` describe geologists, spot selection and
mineral signs. F5 uses a stocked geologist or a helper and hammer, routes
through a connected flag, tests the resource layer at a visited node and
returns the worker after up to fifteen surveys. The local search, result
timing, sign aging and recovery after a broken road remain incomplete.
Signs are a campaign overlay. They do not consume the deposit.

`game/buildings.cpp:133,146,1597,1823,2243–2280`,
`game/aimer.cpp` and `game/owner.cpp:1615–1658` distinguish boat production
from walking boards to a hull. The first board starts it. Twelve more
complete it. Each board is charged separately. `game/harbors.cpp:432,
605–666,827` and `game/ships.cpp:368,618,675–702,759–827` distinguish
loading, steering, arrival and founding. A builder and the harbor's cost
travel as a fixed manifest. The ship keeps its cargo when founding fails.
The landing site receives that builder and those materials, then uses
ordinary construction. Ship movement updates explored tiles.

The existing waterway carrier and boat recipe remain separate. F10 ranks
marked destinations by proximity to the requested point. Gold scans
directions in rings and has a documented cursor drift. This build
approximates docking with reachable water near the marker and uses the
first available expedition. No scheduled inter-harbor freight, naval AI,
return-to-port command, ship naming or full ship windows. Interrupted
marching parties can wait or retain a previously planned route. They do
not synthesize a replacement worker or a second load.

## Presentation

* `game/gamectl.cpp:607,630–638` selects BOOT_Z and the mission list.
  `game/mapdraw.cpp:610–621,910–940` gives the special HQ, shadow, open
  door order, ship poses and pennants. `game/mapview.cpp:1146–1157` and
  `game/objpics.cpp:92–94` give partial hull stages. Read these pictures
  locally. Rival flags use the four-color ramp in `include/player.hpp`.
  National art, troop combat poses, exact ship interpolation, signs and
  fog edges need DOS comparison. `game/owner.cpp:1307–1332,1373–1462`
  distinguishes lower and right sight. `game/mapview.cpp:588–626` draws
  neighboring faces at quarter light. The native renderer uses the three
  explored vertices of each face to classify full, partial and hidden
  terrain. This approximates the original per-triangle reveal bits.
  Exploration is persistent.
* `game/missionwin.cpp:34–166` gives the centered 600 × 440 Gold diary,
  `back_05`, `cast_01`, the pair of German texts and 100 × 20 controls.
  `include/gametext.hpp` supplies label IDs 144, 145 and 180. Native
  buttons require the same press and release target. After the first native
  capture showed an overlap, check `game/controls.cpp:1209` for centering
  the bitmap within its rectangle. `game/textwin.cpp:383,445,564,574,584`
  and `game/textout.cpp:168` give paired marker breaks, an eight-pixel
  cell, a four-column allowance, 14-pixel pitch and a 26-line viewport.
  The normal frame and right-click convenience are provisional. Very
  long entries may truncate. Native hashes protect two fixed frames.
* `include/sound.hpp`, `game/sfx.cpp:26,90–117` and
  `game/mailbox.cpp:51–61` identify click and message effects.
  `src/missions.rs` reads records 111 and 114 of the installed
  `DATA/SOUNDDAT/SOUND.LST`. Use unsigned mono PCM at 22000 and 11000 Hz
  respectively. A busy host device may suppress a cue. No pitch variation,
  spatial mixing, guaranteed device output, background score or embedded
  audio. Simulations and tests never require an audio device.
