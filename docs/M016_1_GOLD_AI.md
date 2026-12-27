# M016.1 · German Gold computer players

27 December 2026 · [Comparison](M016_1_AI_COMPARISON.md) · [Native audit](M016_1_CURRENT_AI_AUDIT.md) · [Campaign source map](M009_CAMPAIGN.md)

Gold combines recurring strategic checks with a queue of small construction
tasks. A timber plan can succeed as soon as its sites and connections exist.
A military expansion waits for actual occupation. That difference matters
when measuring progress. The original computer also sees undiscovered ore
and exact foreign troop counts. Those shortcuts would invalidate a fair
comparison between future planners.

## Evidence boundary

**Verified original behavior** below means a traced path in the local
reconstruction for German S2, release 3, game build. Paths such as
`game/trans.cpp` are relative to `/home/anon/Work/settlers2decompiled/sources`.
The supplied tree has no Git revision. Its full sorted manifest SHA-256 is
`09e384a823fefb2f0e73e6ce871111b6b769d4cf2b1a9f71b563a56c02e82e13`,
rechecked using the [archaeology procedure](ARCHAEOLOGY.md#evidence-and-scope).
The reconstruction and installation are restricted evidence. No reuse
license was established for them. This investigation uses neither source
imports nor distributed game data.

**Installed file evidence.** The read-only reference is
`/home/anon/Games/siedler2`, German Gold V1.51. The SHA-256 of `S2.EXE` is
`9af818e837b1b34db72fe2e055e54f111a5258465d347915835488ad73051392`.
I checked all twelve cast profile indices and portrait keys and all 744
scalar parameter values against the reconstructed initializers. All matched.
To repeat, use the field order in `include/player.hpp:38–135`, fixed array
extents, little-endian 1/2/4-byte char/short/long and signed building bonuses.
Read four packed 358-byte records at file offset `0x1ce274` and compare
fieldwise with `game/aiparams.cpp`. Cast records start at `0x1c81e0` with
stride 12, as in [the native reader](../src/assets/free.rs).
For scenario evidence I counted commands by current player in all ten
`DATA/MISSIONS/MIS_0000.RTX` through `MIS_0009.RTX` files, starting at
player 0. I counted jobs 22 through 26 as soldiers.

**Limits.** There was no DOS runtime trace in this pass. Installed parameter
agreement does not establish instruction equivalence, delivered throughput,
wall-clock cost, attacks actually launched or match outcomes. Intervals
below are logical tick counts derived from the handlers at nominal 8 Hz.
Performance implications and proposals are identified separately.
The native comparison point is `685abb2cabc2fdfd49254a18565144a8eb667e53`.

## Setup, scenarios and difficulty

- `game/setupmenu.cpp:644–742`, `game/gamefile.cpp:706–741` and
  `game/settings.cpp:47–67,136–144,191–232` resolve starts, player types,
  cast, nation, profile and initial teams. Free play assigns teams by
  controller, by nation or leaves them separate. World maps use the header's
  nation bytes as cast identifiers. `StartWorld` allies the nonzero slots,
  with slot 0 human. Roman setup loads the chapter's settings, sets player
  0 as human and resolves casts. A nation can have leaders with different
  parameters. The profile does not follow from national graphics alone.
- `game/main.cpp:264–307` handles new starts, including 100 optional swaps
  for free play. In other modes the map HQs precede Roman map commands.
  `game/missions.cpp:191–270,558–606` selects the active recipient, places
  buildings through the simulation and adds specified goods and people to
  the recipient's HQ. Map commands and initial stocks are scenario data.
  `game/trans.cpp:747–817` gives free starts the common stock multiplier
  1, 2 or 4 and World starts the normal multiplier 2. Starting goods are
  excluded from production. I found no recurring profile-based endowment
  in this path.
- All four parameter sets share the initial goods and tool priorities,
  site search batch size, road spacing parameter and request interval.
  They differ in expansion timing, mineral preferences, military settings,
  attack gates, target values, defenses and other weights. Profile 3 also
  raises a range of inventory thresholds and land requirements. Profile 1
  checks garrison attacks most frequently but requires at least three
  available attackers. Profile 3 can consider just one and rejects more
  random draws. This prevents a simple interpretation as four ascending
  difficulty levels. I found no separate difficulty switch in this setup
  path or evidence of training or learning. Gold's random military setting
  changes are described below.
- `game/trans.cpp:1122–1134` schedules checks at frame 14 modulo 20 for
  Roman events and 159 modulo 160 for World HQs or free goals.
  `game/events.cpp:222–330` evaluates player 0's event graph, including
  discoveries and permissions. `game/playerst.cpp:425–509` counts other
  HQs for World and respects alliances for free land and domination checks.
  The original World completion write can credit a computer win. Retain
  [the native correction](DEVIATIONS.md) and never write campaign unlocks
  from an evaluation.

### Interpreting scenario results

**Installed file evidence.** Roman I has no scripted computer. Roman II
sets a one-way promise from side 1 to 0. Its computer receives four
non-HQ placement commands but starts with fewer boards and soldiers than
the human. Roman III, IV and V all ally the two computers to each other
and both to player 0 in the outgoing direction. III and IV specify two
and four computer barriers respectively. In V each computer receives
twice the human's opening boards. These asymmetric starts are legitimate.
A count that treats starting troops as recruits or a quiet Roman II–V
front as proof of tactical ineptitude will mislead.

Roman VI has no such alliance commands. VIII and X each have a reciprocal
computer pair and only one outgoing computer promise to the human.
IX has the reciprocal computer pair alone. Use these as additional cases
for directional permission tests. An experiment making the Roman human
seat autonomous needs a stated policy for that seat. Its outgoing row
alone does not describe promises made **to** it.

**Verified original behavior.** The script command at
`game/missions.cpp:603–606` sets one cell. Automatically reflecting it
would change campaign behavior. The computer barriers at lines 591–602
occupy the first empty slots. Roman VI issues eleven commands against
ten slots (`include/cntrl.hpp:19`). `game/mapquery.cpp:292–304` tests
distance strictly below the radius. `game/houseground.cpp:60–69` applies
that test to military sites. The chapter check in
`game/military_master.cpp:166–170` separately suppresses computer
catapult requests in zero-based chapter 1, Roman II.

**Native differences to review.** At the comparison revision,
`src/assets/mission.rs` retains all barriers and directed Roman rows.
`Mission::world` populated casts but left alliance masks empty, while
the campaign war loop aimed only at side 0. M016.1 restores the World
coalition for active rivals, excluding self-links. `Planner::think` in
`src/logistics/campaign/computer.rs` excludes every candidate at or
inside a barrier, including civilian sites. Gold's `allowed` bits are
initialized across players and can change for player 0 through events.
They filter the human build menu (`game/actwin.cpp:459`). I found no
equivalent test in the Gold AI ground request or `TRANS::NewBuilding`.
The native planner consults the mission permission mask. Review campaign
gates explicitly during placement work and keep scenario-authored
placements distinct from autonomous requests. No placement change is
proposed for M016.1.

## Scheduling, memory and work limits

`game/gamefile.cpp:101–138` constructs `COMPUTER` after map or world load.
`game/computer.cpp:19–44,73–93` creates one shared `REGIONMAP` and a
`BLACK_BOARD` per active player, including the human
(`game/gamectl.cpp:663–666`). Only computer slots get turns.
`game/bbfactory.cpp:63–134` supplies typed agents. The final four types
in `game/s2_74350.cpp`, `s2_743e8.cpp`, `s2_74480.cpp` and
`s2_74560.cpp` have persistence and empty registrations. They provide no
evidence of additional strategic planners.

| Work | Timing and mechanism | Evidence |
|---|---|---|
| Map cache | Full initial scan, then four 8×8 regions per simulation tick in rotating order. The center determines regional ownership. | `include/region.hpp`, `game/regionmap.cpp:81–90,116–251,281–309` |
| Player turn | Increment game time first. After recruitment, growth, shot updates, any tool reprioritization and regional refresh, call the board whose slot equals game time modulo 10, if active as a computer. | `game/trans.cpp:1096–1182` |
| Master sweep | On that turn, low three time bits must also equal the slot. The combined period is 40 ticks per player. Agent type order runs expansion, roads, stores, build planning, attacks, plan requests, military surveying and military settings. | `game/blackboard.cpp:238–256,336–346,476–483,586–591`, type IDs in `include/blackboard.hpp` |
| Task execution | Each board turn drains new notes, including children created during the drain, then advances one active work note via a rotating cursor. Callbacks can schedule more work. Removal recursively clears children. | `game/blackboard.cpp:151–182,195–233,271–308,390–433,446–483,651–684` |
| Persistence | `CNTRL` stores game time and alliances. `COMPY` stores region data, board queues, cursor, agent counters and typed notes. The plan-request load resets its defaults flag, so the next request pass can reapply profile settings. | `game/gamefile.cpp:546–560,670–692`, `game/computer.cpp:119–147`, `game/blackboard.cpp:82–138`, `game/request_master.cpp:50–56` |

For example, slot 1 gets its first master sweep at tick 1. Its fifth sweep
at 161 runs the first plan-request pass. The regional planner already ran
that sweep and can first consume those newly queued requests at 201.
Other independent actions can occur earlier. A request interval of five
therefore means 200 ticks in steady state. A work note's next turn also
depends on how many other notes are active. Tool reprioritization uses
the separate wrapped frame counter, initialized to 1.

**Engineering inference.** Four regional rescans touch 256 cells per tick,
shared by all players. At 256×256 a full refresh takes 256 ticks. A
master sweep can still do a great deal of work. `PlanRegion` can try
128 regions, `PlannedNear` scans 300 note slots, a radius-20 ring pass
visits 1,260 positions and a flood can clear a whole map scratch plane.
These counts follow from loop bounds. Preserve
staggering, explicit plan state and incremental refresh. Replace the
fixed note pools, unreported insertion failure and potentially out-of-range
full work cursor with deterministic work budgets, stable IDs and an
explicit deferred result. Do not copy redraw-dependent randomness or
DOS polling loss. See [the clock and RNG investigation](ARCHAEOLOGY.md#execution-and-clocks-s-high).

## Economic decision to execution

### Demand and supply

1. **Request.** `game/request_master.cpp:77–192` installs default
   distribution, tools and the initial military setting on the first
   due pass. It advances per-plan timers and examines one rotating ready
   store, including HQ and harbor (`game/mapquery.cpp:182–201`). Above
   600 land units, surplus raw gold suggests a mint and low coal can add
   a mine. Surplus iron ore suggests smelting plus a weighted choice of
   armory or metalworks. Flour suggests a bakery and possibly a well,
   grain suggests a mill. Excess logs can prompt a sawmill even below
   that land threshold. Local counts and nearby plans constrain duplicates.
2. **Scale.** There is an HQ timber request at zero sawmills and extra
   targets of two, three and five beyond 300, 800 and 1,400 land units.
   Early food is requested strictly between 280 and 800. The first
   quarry is requested before the zero-sawmill return. Further timber,
   stone, arms, mint, metalworks and donkey requests use land divided by
   profile factors. `PlayerAllCount` includes sites
   (`game/playerst.cpp:232–235`). The rule can treat stalled sites as
   future capacity.
3. **Match.** `Request` and `TakeRequest`
   (`game/request_master.cpp:210–310`) track pending counts, timers,
   waits, coordinates and unlocalized requests. The DOS implementation
   holds 100 requests, at most ten pending per kind. Most plans must fit
   a land-based site budget. Wood and gold are exempt. Anchored requests
   use squared coordinate distance with limits of 25, or 30 for beer.
   Accepting weapons, tools or gold posts coal and food needs. Coal posts
   food. Some direct construction requests bypass this plan budget.
4. **Select a district.** `game/plan_master.cpp:65–226` scans owned
   regional centers in rotating order, stopping at the first successful
   proposal. Suitable meadow, limited forest and at least one large-site
   percentage point open a delayed beer, donkey, then food choice.
   Other branches test timber, gold, iron, coal, stone or fish, with
   regional thresholds, nearby counts and random gates. The iron branch
   favors tools only after two completed armories and fewer metalworks
   than armories. Direct opportunities include quarry, cutter, fishery,
   hunter, mines and a farm when grain is low. `SkipPlan`
   (`game/mapquery.cpp:444–472`) traverses surrounding buildings but
   discards the result. Its decision comes from the profile chance.
5. **Execute a chain.** `game/buildplan.cpp:83–365` retains a step and
   previous positions. The wood plan requests a sawmill, two cutters and
   optionally a nearby forester. Food uses fish or farm-based bread or meat
   chains with extra support sites. A weapons plan starts with an iron
   mine and smelter, adds armory and coal, can guard the district and
   requests beer when brewery coverage and stocks warrant it. Tools use
   metalworks instead. The gold plan pairs a mine with a mint, coal and
   optional defenses. Failed child requests can requeue the plan. Some
   supporting sites are independent notes. Successful placement alone
   is sufficient to move past many steps.

**Actual feedback.** `game/trans.cpp:1168–1172` calls
`PRIORITY::UpdateTools` for active computers every 480 frames.
`game/priority.cpp:367–409` compares relevant workplaces including sites
with existing workers and tool stocks, excluding military and stores.
When any shortage exists, the largest need sets the scale for relative
priorities. Without a positive need it leaves the previous weights.
This can respond to missing tools while missing a worker who exists
across a broken network. Aggregate counts, local stocks and selected
productivity triggers are real signals. I found no general delivered-rate
forecast, component-level reserve model or input-versus-transport diagnosis
in these agents.

### Placement, authority and material payment

`T_DO_BUILD_HOUSE_AGENT` → `HOUSE_REQUEST_AGENT` → ground and local
ware requests (`game/tdobuildhouse.cpp:81–142`,
`game/houserequest.cpp:78–135`). The local ware child grants a nominal
one-log request without checking stock (`game/localware.cpp:69–85`).
It reports a successful answer and creates no physical ware. The totals
keeper in `game/housekeeping.cpp:17–44` competes for the same single
subscription slot already taken by the local work agent
(`include/blackboard.hpp:17`, `game/blackboard.cpp:238–256`).
Do not infer an effective material reservation system from the class names.

`game/houseground.cpp:31–152,233–285` tries ten positions per work
activation in a spiral ending when the ring reaches 12. The requested
radius is stored but the loop uses the common bound. It checks owner,
building size, military separation and barriers, kind-specific clearance,
nearby resource totals for mines and the southeast flag position. It
defers while checking a prospective connection. A failed connection
reactivates the search and skips the rejected spot. The action creates
the building before executing the connection. Most failures other than
site exhaustion allow retries up to the five-try limit. A failed link
can thus follow a successful site mutation.

`game/trans.cpp:702–746` rechecks size and obtains the flag.
`game/buildings.cpp:239–317,1241–1265,1449–1530` distinguishes a ready
starting HQ from an ordinary site. Leveling or builder orders, a present
builder, consumption from actual site stock, waiting on missing costs,
completion and staffing follow the ordinary paths. The local ware shortcut
does **not** make construction free. A newly completed store keeps the
builder through its inventory path. There is no separate AI-only worker
grant here.

### Network maintenance and recovery

- `game/transnet.cpp:54–131,137–280,338–379` checks ownership, probes a
  connection and searches again on commit. It masks the house footprint,
  floods from the proposed entrance with depth parameter 24 and scores
  candidate flags by twice the new distance plus network distance to a
  ready store, preferring the lower combined cost. The store walk has a
  limit of 200. This is a geometric and network estimate. It does not
  measure queue delay. The non-flag step direction test is suspect in
  the reconstruction, and the flag branch has fewer checks.
- `Connect` and `game/flagconnect.cpp:57–123` follow scratch marks,
  reuse encountered flags and attempt an intermediate flag after two
  unflagged intermediate points, nominally a **three-step segment** in
  all four installed profiles. Legal flag positions and endpoints can
  change actual lengths. `game/mapquery.cpp:49–59` calls the ordinary
  road manager. `game/trans.cpp:338–409` checks endpoints and orders a
  carrier. The AI path does not replay the full human road cursor.
  `ConnectFlags` can return failure even after edits. Verify topology,
  staffing, net throughput and material latency independently before
  choosing a native spacing policy.
- Every third sweep `game/trans_net_master.cpp:146–229` advances one
  owned flag. It can remove a manned exhausted workplace and its flag,
  retry depleted mines, sometimes replace fishing with a food request,
  or remove a cutter at productivity at most 30 with no trees within six
  and no forester within eight. It prunes empty dead ends, asks to
  reconnect when no store is seen and considers shortcuts. The scoring
  callbacks at lines 94–144 compare walked network distance divided by
  two for store origins or three otherwise against wrapped component
  distance (`game/cursor.cpp:233–246`). A bounded scan can miss a distant
  reachable store.
- Every fifth sweep `game/store_master.cpp:67–106` considers another
  region if fewer than two storehouse sites exist. It requires ownership,
  a flag nearby, at least 40 percent meadow and spacing from planned and
  existing storehouses. Open ground may trigger another timber cluster.
  Donkey breeding is an economic plan. Road promotion and donkey orders
  come from shared use and age logic (`game/trans.cpp:875–893`,
  `game/g_way.cpp:90–99,327–337`).
- A harbor participates as a store and as an asset to protect or value.
  I found no shipyard, port founding, geologist deployment, scouting
  order, ship construction switch or overseas settlement sequence in the
  registered masters and note handlers. Ordinary ship and expedition
  support elsewhere in the game does not demonstrate autonomous use.

## Territory, intelligence and warfare

**Expansion.** `game/expand_master.cpp:67–106` schedules separate HQ,
other-store and resource attempts. The store interval changes at five
stores. `game/globalexpand.cpp:112–225` either samples up to twenty
spaced, foreign or unowned small-site candidates in a same-continent
flood, or picks a resource objective by profile and searches nearby
regions. Gold, iron or coal quantity above ten, distance and a random
gate influence selection. The regional square clips at map edges.
`game/expandtopos.cpp:57–241,302–375` searches back to an owned flag
with store access, repeats a reachability check and traces the border.
It chooses barracks, guardhouse or watchtower based on chance and
nearby foreign buildings. It records building identity and waits for
readiness and occupation before advancing. Changed identity or planning
failure can kill the task.

**Privileged intelligence.** `REGIONMAP::Scan` reads terrain, vegetation,
build size, underground resources, fish and water without a player's
visibility filter. `game/mapquery.cpp:229–255` sums actual ore at the
center and in two rings. This is used directly for mine siting, with an
installed minimum of twelve. Expansion can deliberately head toward
undiscovered deposits. `EnemyStrengthFn` at lines 309–351 sums weights
by foreign building type within a depth-30 search for expansion, including
HQ and catapults. It has no ally filter. This differs from the garrison
attack test below. A future planner needs player-specific exploration
memory even if static geometry caches are shared.

**Defense and siege investment.** `game/military_master.cpp:69–178`
surveys batches of eight or twelve regions every two or three sweeps.
Nearby completed own economic assets build a tower score. Mints, stores,
harbors, towers and fortresses can contribute to the catapult score.
At 100 or above, profile chance and local duplication checks can request
a battery or tower-class post. This logic protects investment without
requiring an observed target. It is separate from the firing rules.

**Force generation.** `game/trans.cpp:1164–1165,1190–1253` runs common
recruitment every 240 frames. Each store converts the recruitment share
of the limiting combination of helpers, swords, shields and beer. It then
adds helpers under the common land/store formula. Military settings come
from the request defaults and `game/mil_settings.cpp:20–26,65–120`.
After 120 non-pullback sweeps it samples a weighted setting set. A
separate randomized timer switches to pullback settings for 30 sweeps
before restoring the mood. These are timed changes, with no demonstrated
response to casualties in that code.

`game/buildings.cpp:1264–1286` increments training by building size on
staffed military passes. `game/garrison.cpp:223–291,331–403,498–520`
reviews up to 40 garrison slots per 32-frame pass. Above 20 training it
attempts promotion, then resets training. One coin promotes one soldier
from each occupied eligible rank, highest eligible rank first, if any
can advance. Occupation uses same-continent proximity to foreign posts
or HQs, including allies, and the corresponding setting, with a minimum
target of one. Adjustment accounts for incoming soldiers and sends back
surplus or requests more. No AI-only rank grant appeared here.

**Offense.** `game/attack_master.cpp:71–217` has independent post and
HQ counters. Garrison checks recur every 200–320 ticks by profile,
considering up to 12 or 20 foreign garrisons with a rotating cursor.
They filter threat, staffing, self, allies, chance and available force.
The planner reads the **actual defender count** and adds a signed
building modifier. It does not use the rank-weighted
`GARRISONS::Strength` percentage at `game/garrison.cpp:297–310`.
It values nearby foreign buildings in six rings, halves incomplete
values and rewards recapture (`game/mapquery.cpp:378–439`). After
choosing the first highest score it rechecks availability, caps the
requested force, varies commitment relative to the estimate and chooses
strong or weak troops. The unsigned difference after capping deserves a
bounds check in any comparison. `RANDOM::Chance(100)` includes 100
(`game/random.cpp:76–79`), so strict and inclusive tests differ.

HQ attempts advance **one** of eight player slots every 3,200 or 3,840
ticks, including skipped slots. They check activity, alliance and available
force. `PlayerFindHQ` searches the building pool
(`game/playerst.cpp:331–352`). Neither attack path requires explored
knowledge here. I found no enemy inventory query in target scoring.
The simulation checks actual troops and reserves on arrival.

`game/garrison.cpp:201–218,441–493,551–616` estimates attackers using
border proximity, continent, distance through 42, remaining residents
and sortie share. Dispatch searches rings 2 through 47, leaves at least
one resident, and sends real figures. Estimate and dispatch apply
different distance tests. `game/army.cpp:790–891,937–1001` attempts
an interception as an attacker approaches, draws a defender from the
target or nearby holdings and handles arrival, defense or entry. Combat
rolls depend on ranks (`ARMY::Roll`, lines 296–309). The masters can
later reconsider an occupied building or prefer recapture. I found no
dedicated campaign-wide casualty model, coordinated multi-target wave
or learned defeat response in these paths.

## Alliance boundary for all M016 work

**Verified original behavior.** A search for `allied`, `AlliedRow` and
`Unally` across the supplied game, headers and assembly separates the
following paths.

| Operation | Source and effect |
|---|---|
| Initialize or restore | Setup modes and Roman commands above write rows. `game/gamefile.cpp:670–692` saves and restores the control block including the matrix. |
| Select | `game/attack_master.cpp:125,201` skips outgoing allies for both target classes. `game/army.cpp:335–375,415–428` checks the same row for field engagement. `game/actwin.cpp:356–377,529–543,1024–1029` allows human selection of occupied manned foreign targets and issues an attack without a fresh ownership check at the click. |
| Break | `game/garrison.cpp:567` calls `Unally` before dispatch, regardless of controller. `game/settings.cpp:166–174` clears the pair in both directions and cuts the attacker's links to the victim's outgoing allies. In a non-transitive graph even an attack on a non-ally could therefore remove another link. This is a code consequence, not a witnessed DOS incident. |
| Fire and resolve | `game/buildings.cpp:1622–1664,1720–1754`, `game/shots.cpp:56–76` select military candidates, reject own targets before firing, then resolve at the impact coordinate. A hit can remove the weakest resident and destroy an emptied post. No alliance test or treaty write occurs here. |
| Consume | Goal checks, winner display and statistics read relationships (`game/playerst.cpp:453–509`, `game/missionwin.cpp:196–204`, `game/statswin.cpp:703`). Loss of buildings can change player type (`game/playerst.cpp:162–184`) without clearing alliances. |

**Permanent intentional engineering deviation.** Only a legal explicit
human action may end a treaty, subject to scenario locks. Preserve scenario
initialization and restored relationships. Filter conventional AI targets
and check authority again when executing an order, including for a computer
in the usual human seat. Never let an AI order, failed command, stale target,
projectile, casualty, demolition, ownership change or threat score break a
link or provoke conventional retaliation against an ally. This includes
AI–AI and multi-member alliances. Preserve [M015](M015_CATAPULTS.md)
selection and impact exactly, including its deliberate removal of DOS
candidate limits. Siege eligibility and diplomatic permission for a
conventional attack are different decisions.

## What to carry forward

**Engineering recommendations.** Use readiness and actual deliveries as
progress signals. Keep a reason and retry condition for each outstanding
project. Record separate times for proposal, legal placement, connection,
staffing, first output and sustained output. Test geometric shortcuts with
carrier costs, latency and disconnected stores. Preserve paid recruitment,
coin promotion, scenario starts and permissions. Replace hidden-resource
and enemy-state reads with knowledge acquired in play. Measure controller
work separately from common logistics and combat. Benchmark Roman
progression and hostile free games separately. Recheck DOS cadence,
military barrier edges, changes after a human campaign attack and outcomes
under load before claiming runtime parity.
