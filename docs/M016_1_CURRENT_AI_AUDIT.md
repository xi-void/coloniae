# M016.1 · What the native computer actually does

27 December 2026 · [Tournament and definitions](M016_1_AI_BENCHMARKS.md) · [Gold evidence](M016_1_GOLD_AI.md) · [Design](M016_AI_ARCHITECTURE.md)

The computer is an automatic construction list plus two attack routines.
It can employ real workers, deliver goods and conquer a post. It cannot
decide to open a mine, expand a production chain, find a new source of
stone or establish a shipping service. An army that grows for a while may
simply be consuming the weapons, beer and coins it started with.

## Scope and evidence

**Native source findings** refer to `685abb2cabc2fdfd49254a18565144a8eb667e53`
and explicitly identified M016.1 changes. Paths below are relative to
`src/logistics/` unless prefixed with `src/`. A working engine mechanic
and a planner decision are separate entries. **Verified original behavior**
comes from the [Gold investigation](M016_1_GOLD_AI.md). Measurements are
[native runtime observations](M016_1_AI_BENCHMARKS.md). A predicted
failure below is an inference unless tied to an observed run.

## Assignment and authority

* **Functional, scenario dependent.** `src/assets/mission.rs` builds
  `Mission` and ordered `Start` records. Roman `scripted/parse` processes
  the two RTX sections, actor index and cast, HQ and site requests, people,
  wares, permissions, barriers, directed alliances and event graph.
  `apply_map_starts` gives a present map HQ precedence over the script.
  The World loader takes the chapter record, map header and cast IDs,
  with the supplied start inventory. M016.1 restores the World computer
  team from `MENU::StartWorld`. Roman scripts remain directional.
* **Functional, free play.** `src/render/interface/paint/startup.rs`,
  `campaign/free.rs::FreeConfig` and `src/assets/free.rs::mission`
  resolve one human in either of the first two slots into index zero,
  preserve gaps in color slots, enforce distinct active portraits among
  12, limit active participants to the map and seven slots, collect
  distinct starts, optionally make 100 seeded swaps and take them in
  roster order. The installed cast record supplies nation and one of four
  parameter indices. Nation drives art and the same-nation team option.
  Low, normal and high are shared start scales 1, 2 and 4 in
  `src/assets/stock.rs`. There is no separate AI difficulty command.
* **Partial profile support.** `src/assets/free.rs::policy` validates
  358-byte records at runtime. It reads six groups of five distribution
  weights (water order adjusted), 12 tools, seven military settings and
  attack parameters. `ComputerPolicy::apply`, `Priorities::computer_items`
  and `Management::computer_mood` set these once. Rival mood is rebound
  from the same fingerprinted profile on restore. No adaptive changes,
  build ratio, economic difficulty multiplier or personality module.
  Roman and World cast assignments do **not** load this policy. They use
  the common economy defaults including the seven military percentages
  100, 50, 100, 50, 10, 30 and 100. No executable tables are distributed.
* `campaign/mod.rs::Campaign::start` establishes all HQ rings before
  preparing walk regions. It creates a separate `Network` and
  `Logistics` for each owner, applies scenario inventory and policy, tries
  scripted sites, counts rejections, installs permissions and establishes
  borders. The first pair belongs to `Replay`. Each remaining `Rival`
  owns a `Topology`, economy and serialized `Planner`. The latter contains
  just two integers, `reconsider` and `attempts`.

## One decision from observation to consequence

1. `src/sim/replay.rs::Replay::step` advances the 8 Hz simulation, applies
   stamped commands in order, advances home, then calls `Campaign::advance`.
   The latter checks survivors, synchronizes foreign occupancy and visits
   rivals in fixed order. `Rival::on_map` swaps in that player's topology
   and borrows the same depleted resource overlay for each turn. The next
   player sees prior withdrawals. This does not imply a common road graph.
2. After `advance_economy`, a surviving rival with a depot gets a planning
   opportunity when tick modulo 40 equals its color slot. Free-game slots
   can differ from dense owner IDs. `campaign/computer.rs::Planner::think`
   returns early until due. On entry it schedules the next review 240 ticks
   later, **including after failure**. At most one connection or new project
   succeeds per review. There is no background job queue.
3. Try every building whose entrance has zero exits in stable building
   order until one can be linked. This includes scripted and unfinished
   sites. Otherwise require nonzero raw board stock at the HQ if present,
   or the first qualifying surviving depot. This ignores reservations and
   other stores while the HQ survives. Stop at three unfinished buildings.
4. Subtract one matching entry per existing building, including sites,
   from **sawmill, woodcutter, woodcutter, forester, quarry, guardhouse,
   farm, well, mill, bakery, fishery** in that order. Choose the first
   permitted remainder. Then repeat guardhouses forever, falling back to
   barracks only when guardhouses are forbidden. No fallback for the
   first permitted but impossible project. `Mission::permitted` uses
   the initial mask. Later Roman event unlocks affect home separately.
5. Increment attempts. Reverse the depot plus staffed garrison centers
   and index by attempts modulo center count. Enumerate six-sided
   rings 1–9 around that anchor, 270 visits before wrapping duplicates.
   Skip distance ≤ radius of **any** scenario barrier, even for industry.
   Gold's narrower military-only test is a documented difference.
   `industry.rs::plan_site/check_site_rules` checks permission, ownership
   of site and southeast gate, draft, occupancy, size, harbor eligibility,
   border and flag legality. Military proximity includes other military
   sites and HQ within four steps. The scripted setup path alone omits
   this proximity test and runs before the initial mask is applied.
6. Civil score is wrapped distance to anchor. Military score is minimum
   distance to a non-allied foreign **starting HQ**, even after loss or
   before discovery. Without such a goal maximize distance from the
   chosen depot. Stable ascending sort preserves ring order on ties.
   Only the first 16 legal candidates reach road trials. No resource,
   leveling cost, arable land, occupation cost or haul-time score.
7. `road` runs multi-source breadth-first search from existing junctions
   other than the target. Seeds include the HQ (or controlled stores
   after HQ loss) and every junction with an exit. It tests directions in
   native order, ownership, the proposed house obstacle and land step,
   skips other flag interiors and clones growing path prefixes. An
   existing but disconnected road island can seed the search. No explicit
   node budget or remembered failed search. A connected component without
   a depot will not necessarily be recognized as isolated.
8. Clone the topology and economy for a trial foundation. `link` clones
   topology again and requires the last step to build to exactly the
   target. On success call real `found_site` then `connect` via
   `Logistics::edit` with Begin and successive Step. This is a synchronous
   internal order during the AI phase, outside the human replay command
   queue. It uses ordinary validators, entrance, workers and freight.
   No deliberate intermediate split, relinking of a connected network,
   redundancy score or deletion policy.
9. Ordinary economy passes supply and build the project. Completion,
   staffing, casualties and territory feed the next scans. There is no
   retained intent, measured service objective, assessment of why a project
   failed, or check that a finished sawmill has sawed anything. The
   test-only recorder observes these consequences separately.

## Engine capability versus deliberate control

| Subsystem | Native status and evidence | Limitation for an AI player |
|---|---|---|
| Strategic and economic planning | Hardcoded opening and frontier rotation above | No demand forecast, district plan, depletion response, chain capacity or opportunity cost |
| Flags, roads, warehouse management | Partial connections. `stores.rs`, `management.rs` and `pack.rs` provide local hiring, stocks, exports and real pack animals | No new stores, admission orders, redistribution strategy, route improvement, congestion response or donkey production decision |
| Resource exploration | Absent. `campaign/field.rs` handles ordered scouts and geologists, `Campaign::command` operates on home | No expedition, sign memory, scouting objective or survey retry |
| Mines | Scripted or absent. `fields::extract` searches center and radius two against shared deposits | No mine in list, no relocation. A scripted mine can consume meals and exhaust its resource |
| Forestry and stone | Functional fixed 1 sawmill to 2 cutters to 1 forester, 1 quarry. `forestry.rs`, `fields.rs` handle real work | No stand management, tree or granite scoring, extra capacity or replacement of an exhausted but standing quarry |
| Agriculture and meals | Partial. One farm, well, mill, bakery, fishery. Real field work and recipes in `fields.rs`, `economy.rs`, `industry.rs` | No crop space reservation, nearby fish test, hunter, pig farm, slaughterhouse, mix or output target |
| Industry, tools and weapons | Automatic recipes when present. Tool weights fixed, armory alternates its outputs | Never requests smelter, metalworks, armory, brewery or mint. No missing-tool response or recruiting kit replacement |
| Recruitment | Functional engine. `stores::replenish_stores`, `Depot::replenish` require one free beer, sword and shield per pre-existing helper converted at the local military percentage, truncated | No planned recruiting chain. Each store also receives ordinary helpers based on land / 200 / store count, minimum one up to 100. This common population rule applies to humans too |
| Promotion | Functional engine. `promote_garrisons` checks training above 20, uses one coin for up to one resident of each eligible rank in descending order | No mint plan or strategic coin targeting. A general in initial inventory is not a promotion |
| Occupation and defense | `army.rs::reinforce`, `Posts::adjust/march`, `Management::occupation` use local ranks and real trips. Review at frame modulo 16 = 12. Same-continent foreign HQ and garrisons including allies give near below 18, middle below 24 and far otherwise. Capacity times band percentage truncates with minimum one | Static settings. No independent reserve or reinforcement policy. `army/combat.rs::interception` and `respond` give home the field-response path. Rival gate/HQ defense and combat still work |
| Catapults | M015 automatic weapon. `army/siege.rs` uses work cadence 48, radius 12, charged stone, position-bound shot and impact at age 69. `army/impact.rs` resolves live occupant and territory | No AI construction request. An existing eligible weapon can shoot a foreign ally. No diplomacy side effect |
| Ships, harbor and overseas expansion | Absent controller. `campaign/shipyard.rs`, `ships.rs` and `ships/freight` provide home services, commands, expeditions and routes | No rival fleet planner, island-local ledger, transport orders, port founding or overseas operations |
| Recovery | Partial. Revisit zero-exit sites, replace vanished list entries, use a surviving store after HQ loss. Shared evacuation, freight redispatch and supply wakeups remain functional | Cannot choose a different site type when blocked, dismantle a stranded shop, ration the last board, bypass a cut, establish a new store or escape a missing input cycle |

**Shared timing.** `Logistics::advance_economy` runs orders every 16
frames, balances inputs on the other even frames, reviews nonindustrial
requests every 240, production at (frame + 2) modulo 48 = 0, transfers
on the four-frame phase, redispatch at (frame + 3) modulo 80 = 0 and
replenishment at (frame + 1) modulo 240 = 0. Campaign promotion uses
(frame + 4) modulo 32 = 0. These are simulation schedules, separate
from planner review. M014 `industry/inputs.rs::match_inputs` matches
component-local offers, protects construction material, shares alternative
meals and respects departure gates. It cannot supply an industry the
planner never creates.

## Conventional military decisions

* `Campaign::war` advances reinforcements, automatic siege, rival attack
  checks and engagements. In Roman and World play, every 40 ticks at
  the owner's offset, an active rival whose outgoing row allows attack on
  zero scans home influence origins in deterministic map order and tries
  **one strong** soldier against the first valid target. No rival-versus-rival
  campaign offensives. Roman I has no rival. II–V all forbid their
  computers from initiating attacks against zero.
* Free play uses `army/free.rs::free_attacks`, round = tick / 40 + 1.
  At multiples of the installed attack interval `choose_post` rotates
  through up to the profile's try count of foreign garrison origins.
  Reject allies, defeated owners, insufficient threat and a draw modulo
  101 above the attack chance. Estimate resistance as exact reserves plus
  the owner/builder equality indicator plus signed kind bonus, floored
  at one. The local lookup uses the settlement currently holding the
  building as builder, which can obscure original provenance after
  transfer. Require available force at least the larger of that estimate
  and minimum attackers.
* Score neighboring sites in radius six, excluding the target and
  attacker-owned ground. Use profile weights for catapult, gold mine,
  mint, iron mine, coal mine, armory, metalworks, smelter, store or
  harbor, HQ and other, halving unfinished site values. Apply own-building
  bonus where the lookup matches. Allies' surrounding property can
  contribute to a score. First maximum wins. Cap by maximum soldiers,
  interpolate from estimated resistance to cap using a modulo-101 draw
  if the cap exceeds it, otherwise use the cap. Strong preference uses
  a separate draw below the profile setting. The independent HQ interval
  rotates through seven colors, checks minimum force and sends up to
  the cap. No reconnaissance, grouping across successive orders, memory
  of failure, or valuation of economic consequences.
* `army.rs::marches/send` checks current target, authority, defeat, an
  existing battle, frontier and same-continent staffed origins on owned
  ground. Sort by distance then position. Beyond 42 there is no force.
  Otherwise leave one resident and scale the surplus by sortie percentage
  and min(42, 55 − distance), dividing by 42 then 100. Require a real
  gate path bounded by 84 steps. Strength estimation and dispatch can
  repeat this search. Accepted orders remove real ranks into `Battle`.
  `combat.rs::engagements/exchange` resolves journeys, duels and losses.
  `conquer` transfers a post or destroys the HQ, then `borders` and
  `check_survivors` recalculate claims, exposed assets and defeat.
  Field defense considers the target and home origins 2–11 away, routes
  up to 42 steps and uses the defense percentage. This asymmetry also
  applies to the benchmark's automated home slot.

## Diplomacy and persistence audit

**Permanent requirement.** Never initiate a conventional attack on an
outgoing ally or independently terminate a treaty, including against
another computer. No event, temperament, advantage, campaign progression,
friendly stone, casualty, demolition or border change authorizes this.
No inferred reciprocal pact is added to a directed Roman instruction.

| Write or validation boundary | Result |
|---|---|
| Setup | Roman parser ORs explicit outgoing bits. World now allies all distinct active nonzero slots. Free mode 0 has no links, 1 joins the computers, 2 joins same nations. Menu edits affect setup only |
| Planning | Construction excludes allied HQ goals. Campaign and free attacks check outgoing rows. M016.1 filters allied HQ candidates before strength evaluation too |
| Execution | At the starting revision genuine rivals could not secede, but authority implicitly followed side zero. M016.1 passes `Issuer::Computer(side)` or `Human` through force validation and dispatch. Only a successful explicit human Attack or Sortie on a visible allied target in mode 2 can set `FreeConfig.seceded`. Validation precedes mutation, including nonzero count and sufficient eligible troops |
| Effect | `FreeConfig::allies` removes the human's team links in both directions. All computer pairs retain their initial links. Victory masks, contact, defeat and casualties are separate. No reputation or betrayal state |
| Save | `src/sim/replay/save.rs` and `Campaign::rebind/validate_free` verify setup, fingerprint, roster, possible secession and winner masks. M016.1 rejects an outgoing allied battle on restore. The native format has no command history proving who set a historically valid secession bit. It cannot authenticate tampered saves |
| Siege | Acquisition, flight, impacts, `disband_column`, `release_site`, evacuation, conquest and territory do not write treaties. Tests cover continuing fire, lethal allied impact and restore. See [verification](M016_1_VERIFICATION.md) |

## Fairness conclusion

**No recurring AI-only grant found** in setup, planner, economy, war or
rebind. No free recruits, goods, construction completion, transport
shortcut or direct command to fabricate stock. Scripted sites and
asymmetric inventories are starting conditions. Scripted proximity relief
is unavailable to the planner. Shared replenishment, ordinary costs,
promotions, dispatch and physical delivery still apply.

**Information advantage confirmed.** The computer can aim at unexplored
HQ coordinates, iterate concealed origins, use real foreign reserves,
inspect surrounding hidden buildings and threat sources. No enemy depot
inventory read was found in the planner or target scoring. No hidden ore
lookup was found in planner decisions. Physical extraction accesses the
resource layer as it does for humans. The computer uses internal mutators
and can complete site and road commands in one turn. That bypasses UI
interaction time, without bypassing the actual site or freight rules.
Future planners must receive restricted observations. None of the
benchmark's omniscient counters should become decision inputs.
