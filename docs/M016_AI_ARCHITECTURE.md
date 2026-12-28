# M016 · Proposed computer player architecture

27 December 2026 · [Current behavior](M016_1_CURRENT_AI_AUDIT.md) · [Engineering comparison](M016_1_AI_COMPARISON.md) · [Acceptance gates](MILESTONES.md#m016--ai-development-economic-planning-and-expansion)

**Proposal for review.** M016.1 changes treaty enforcement and supplies a
test instrument. No replacement controller runs in the game. Keep the
existing campaign, physical economy, shared resource overlay, military,
shipping, renderer and saves. Extend the controller in small steps.

## Boundaries that apply in every milestone

* **Permanent scenario rule.** Preserve authored starts, events, pacing
  and constraints in the [simulation validators](ARCHITECTURE.md#campaign-rules-and-computer-strategy).
  Check them in every plan and again when applying any action, including
  retries and restored orders. Use [CPU barriers](CAMPAIGN_BARRIERS.md)
  as the construction regression. Free Play uses its own scenario.
  Improve economy, infrastructure, logistics, military production and
  expansion within those limits. Stronger opposition is welcome. Never
  add handicaps, waste, bonuses or difficulty compensation to match
  historical AI choices, territory, speed or combat outcomes.
* **Permanent diplomacy rule.** Only explicit, successful, scenario-legal
  human action may end an established alliance. Never let a computer leave
  a team, clear another player's links, change a treaty or target an ally
  in conventional warfare. Check the directed relation during candidate
  generation, immediately before dispatch and on restore. If a target
  changes owner, re-resolve its current identity and authority. Do not
  turn a stale enemy order into a human request to secede. Preserve
  scripted one-way protection. AI–AI links survive human secession.
  An M015 stone remains eligible against any qualifying foreign post.
  Its selection, flight, impact, death, territory and infrastructure
  effects never authorize retaliation against an ally or edit diplomacy.
* **Fair play.** Give the controller the same economic, geographic and
  logistical preconditions as the player. Preserve scenario starts and
  ordinary helper growth. No new goods, worker conversions, tools, coins,
  troops, construction exemptions, instant roads around obstacles or
  privileged dispatch. A need for a tool is a request to obtain it. A
  logistics reservation remains owned by the physical simulation. No
  private copy of combat, production or routing rules.
* **Offline and deterministic.** Use integer scores and monotone ticks,
  explicit saturation or checked sums, ordered iteration and stable
  identifiers. Never use thread timing, addresses, hash iteration, UI
  visibility or diagnostics to resolve a decision. Prefer a deterministic
  tie. Any required game draw belongs in an agreed simulation phase,
  outside failed speculative searches. Preserve RNG order in unchanged
  behavior. Never feed an oracle metric from the benchmark into play.

## A small controller per settlement

Retain `Rival` and the existing campaign phase initially. Add a private
module with plain Rust state and functions. A planner is a function that
proposes work, not an independent simulation, actor thread or plugin.
Only introduce a shared interface when a second use needs it.

| Responsibility | Shared inputs and results | Private or transient state |
|---|---|---|
| Observation and memory | Owner, mode, permissions, treaty row, owned depots, staffed components, visible buildings, sightings and dated sign evidence | Last known position, age and confidence by opponent. Never expose a raw rival economy, unrestricted mission roster or the resource layer |
| Economic review | Per component, count available unreserved goods by depot, equipped workers, vacancies, orders, cargo en route, delivery ages, starts, completions, utilization and output deltas | Previous sample ticks and counts, outstanding needs by product, consecutive shortage intervals |
| Strategic selection | Compare recovery, expansion, production, protection and exploration proposals by urgency, expected benefit and actual cost. Select one consistent next action | Current objective, origin component, prerequisite chain, progress evidence and abandonment reason |
| Production | Use existing typed recipes, alternatives, worker/tool and construction cost queries. Publish input bottleneck and feasible capacity increment | Cycle detection, marginal demand, supporting chain, confidence in measured capacity |
| Construction and siting | Read local legal sites, catchments, flag feasibility, visible enemy pressure, terrain access and opportunity cost of using a large site | Short list of candidates, cursor and provisional footprint. A preference cannot reserve real land or exclude player actions |
| Roads and depots | Share the same graph, observed traffic, gates, sources, demand sinks, cargo age and staffed component labels | Proposed intermediate flags and alternatives, detour and staffing trade-off, unresolved cuts, last failed dependency versions |
| Survey and mining | Scout unknown boundaries, order a real geologist at a reachable flag, use observed signs and production history | Survey frontier, assignment IDs, visited tiles, evidence expiry, replacement search after exhaustion |
| Military | Share known border, threats, troop availability, recruit kit and promotion needs. Check alliances in every stage | Reinforcement priorities, estimate intervals, designated target, force retained, results and reassessment conditions |
| Maritime | Share port and land component deficits, ship availability, eligible route endpoints and reserved cargo | Expedition stage, return requirements, landing evidence, actual sailing progress and proposed service. No changes to player-defined trade routes |
| Scheduler and executor | Input changes, tasks due, allowed operations per category, typed request and result | Continuations, stable serial, pending acknowledgement, expected object and topology generation |
| Observation tools | Test-only command reasons, counters, outcomes, timings and periodic CSV | Host memory and files. No contribution to decisions, game saves, replay or RNG |

Common immutable map geometry and prepared movement labels can be shared.
Keep visibility, economic samples, priorities, enemy memory, failure
records and goals separate by player. Start from the observations that
exist. `Domain::seen` currently represents home. Before using new target
policies implement an independent view per owner. Filter unseen dynamic
changes before they enter the queue, including invalidation signals.
Prove this by changing hidden resources and enemy stock while holding
observable state constant and comparing proposed commands. Known ally
locations are not automatic shared vision.

## From changed state to a checked action

1. Use a short ordered list of deltas emitted at existing mutation points,
   for example a gate becoming free, loss of a route, new occupation or a
   building completing. Coalesce only replaceable state keyed by owner,
   object and generation. Preserve ordered lifecycle transitions and
   arrivals. Reconcile a bounded subset periodically to detect drift.
2. Update the affected component and spatial rings. Recompute just the
   dependent proposals. A mine waiting for food can request the common
   meal group once. Apply distinct board, stone, water and coal needs
   independently. Supply, recruitment and military orders retain their
   existing dispatch rules. A provisional construction bill discounts
   available planning surplus without taking ownership of wares.
3. Rank feasible proposals by a stable tuple such as emergency class,
   older due tick, higher integer benefit net of opportunity cost, player,
   site, kind and serial. Set class and scaling using measured fixtures.
   Preserve minimum service for each due category. Measure the age of
   deferred work and reject starvation. A failed quarry search must not
   prevent a reachable sawmill repair.
4. Commit through a side-aware executor at the agreed tick and sequence.
   Recheck visibility, treaty, current owner, identity, game permissions,
   entrance, live footprint, stock and path as applicable. Preserve
   `plan_site`, `found_site`, `Logistics::edit`, M009 draft cancellation,
   ordinary survey, management, sortie and M014 shipping semantics. Do not
   impersonate a human by feeding an arbitrary player into a home command.
   Record the typed outcome including rejection. Revalidate each road
   segment independently if execution spans turns.
5. Track requested → accepted → connected → staffed → first delivery →
   effective output or a specific failure. Military work instead tracks
   issued force, engaged, return, gain and loss. A timeout asks for a fresh
   diagnosis. It neither discards cargo nor adds a cooldown to gameplay.
   Retry on changed evidence, switch prerequisites or explicitly report
   an irrecoverable start. Separate lost, exhausted and temporarily idle.

## Diagnosis before increasing capacity

Use a common interval in ticks. For a component and ware, reconcile starting
stock plus outputs and imports against current holdings, uses, equipment,
construction, losses and exports. Count reserved units once. Carry-in
receipts and material already in local buffers are distinct. Compare
completed batches with demand actually served. A zero denominator is
unknown. Use at least two measured windows before scaling a working line,
except when a missing prerequisite is directly observed. Window length
must account for production cycle and physical route latency.

| Symptom | Evidence to separate causes | Candidate next decision |
|---|---|---|
| Builder waiting for boards | Check local stock minus commitments, staged loads, staff, full flags, disconnected gates, usable logs and saw activity | Reconnect or relieve a loaded link first. Add saw capacity only with accessible logs, tool and builder. Protect the materials for recovery in project selection |
| Timber piles up | Locate it by component. Check saw workers, log input, pending output, demand and throughput | Fix saw or delivery first. Avoid starting another cutter with no receiver |
| Mines starve or cease | Separate exhausted flag, busy worker, missing alternative meal, blocked product and reserve in another district | Supply one acceptable meal, clear output, or survey a replacement. A failed walk does not prove exhaustion |
| Coal short, ore plentiful | Compare coal production, deliveries, smelter duty and competing mint, smith and tool needs | Restore coal or rebalance ordinary distribution before adding furnaces |
| Iron accumulates | Check smith availability, coal, output alternation and actual missing recruiting goods | Prioritize tools or weapons as justified. A shield surplus cannot replace beer |
| Unstaffed shop | Distinguish tool and helper available together, skilled worker elsewhere, occupied door, terrain cut and blocked arrival | Request the missing tool, restore gate access or revise site. Detect a closed prerequisite cycle such as no pick, no metal and no accessible initial miner |
| Stocks high elsewhere, district empty | Compare staffed freight components, port waits, ship holds, unload space and net imports | Connect land or provide a real service. Never satisfy the deficit with global stock arithmetic |

## Roads, spatial caches and cost control

The [M015.5 audit](M015_5_PATHFINDING_AUDIT.md) measured 154 failed
site scans in 168 and 36 failed road searches in 38 in earlier private
twins. This motivates invalidation and budgeting before parallelism.
The [M016.1 baseline](M016_1_AI_BENCHMARKS.md#computation-and-the-cost-of-unsuccessful-work)
adds a reproducible public case. Use `ffa`, seed 1234, seat 2 and a
100k checkpoint. That seat visited over 151 million additional nodes
in the next 150k ticks with no further attack or completed project.
Trace the inputs that changed for each search before deciding which
failed requests can safely share a cached answer.

* Reuse `World::prepare_walk_regions` and `Queries::can_approach` for
  conservative early rejection only. A matching terrain component does
  not prove a buildable land road, a staffed crossing or access through
  current obstacles. Use `Network::freight_component`, `freight` and
  ordinary walk checks for their respective modes. Preserve water and
  cost bounds. Respect movement and military path semantics separately.
* Cache static terrain suitability separately from effective ownership,
  object, claim, slope, gate and road versions. Update candidate masks
  around a new obstacle, harvested tree, new field or shifted border.
  Key an impossible result by search purpose, origin, destination or
  goal set, allowed mode and all relevant versions. A new depot, nearby
  exit, improved traffic, resource sign, stock, occupation, changed
  objective or revealed passage can invalidate different failures.
  Never call a budget interruption “unreachable”.
* For each connection compare unsplit and feasible two- and three-step
  portions, preserving short legal tails and valuable building sites.
  Price carriers, donkey availability, junction storage, transfer delay,
  working space and total walk. Compare parallel routes to the actual
  relevant consumer or store, including the cost of sending everything
  through HQ. Only add an alternative when measured demand can use it.
  Inspect traffic again after commissioning. A new geometrical edge may
  simply move the bottleneck to a depot gate.
* Reuse scratch arrays, predecessor indices and generation counters.
  Budget field visits, candidate validations, graph expansions and
  command attempts separately per tick. Meter failed branches too.
  Share the simulation allowance deterministically by rotating eligible
  owners and saving cursors. A search that stops mid-frontier must resume
  identically or restart for a documented invalidation. The X270 is the
  reference. Measure wall and thread CPU separately, and include peaks,
  resident memory, p95/p99 and starvation age with instrumentation off
  and on. A 125 ms simulation period is not a frame-time budget.

## Save, rollout and extension decisions

Keep legacy planner fields readable. Add a versioned per-owner extension
only when new authoritative state exists. Save due ticks, stable serials,
pending commands, measurements that influence scores, survey knowledge,
observation age, goals and any cursor that changes the next budgeted
choice. Either serialize in-progress search state or reconstruct its exact
frontier deterministically without spending a different number of later
turns. Rebuild pure indexes without advancing time or consuming a draw.
Check bounds, owner and cross-references, and rebind to the scenario's
permissions and immutable profiles. Test migrations from the current save
version with an active attack, cut network and unfinished survey. Document
any one-time conversion policy before changing legacy decisions.

Keep the German setup as default. Later difficulty may vary foresight,
search effort or risk tolerance on the same permitted information and
economy. Keep human-facing settings outside authoritative planner state
until agreed at setup. A future extension may supply versioned data-only
weights or optional leader preferences through the existing extension
boundary. Neither mod support nor later diplomacy may weaken the alliance
invariant. No personality system, online service, runtime training,
random mutation or autonomous negotiation is proposed here.
