# Native engine architecture

The goal is the Settlers II experience without its engine limitations. The German Gold reconstruction describes the interactions players should recognize. A rule such as a flag's ware capacity changes logistics. An exhausted DOS allocation pool does not establish a gameplay rule. Use [source evidence](ARCHAEOLOGY.md), controlled observations and behavior tests to tell them apart. Record engineering decisions and unresolved differences in [DEVIATIONS.md](DEVIATIONS.md).

## M006 boundaries

| Owner | Responsibility | Boundary |
|---|---|---|
| `src/sim.rs` | Integer tick, scheduler phase, seeded gameplay generator, duration accumulator | No window, assets, host clock or file paths. Pacer is driven by the host. A step takes exactly one logical unit. |
| `src/sim/replay.rs` | Tick-stamped edits and probes, ordered outcomes and comparable checkpoints | Owns the optional settlement, advances it after commands and snapshots it on demand. |
| `src/world/query.rs` | Local terrain, site capability and forward land or water steps | Immutable map and rule inputs. Read live network facts or isolated fixture facts. No topology writes. |
| `src/world.rs` | Wrapped six-way topology, typed layers, elevation, object identity | Raw imported planes are a map snapshot. Flags and roads have separate stable IDs. |
| `src/assets/` | Bounded read-only WLD, IFF, landscape, Roman buildings, WALKER/ABOB, work scripts and build-specific metadata adapters | Decode and validate once. Return owned Rust data. No DOS process, writable installation, transmuted structs or build-time asset generation. |
| `src/render/` | Projection, indexed terrain, sprites, palette presentation and debug overlay | Read immutable terrain and phase. Render effects can be skipped or repeated without changing gameplay. |
| `src/assets/interface.rs` | Read bounded IDX/DAT records, tiles, fonts, pointers, Roman icons and inventory references | Installed game only. No desktop data in snapshots. |
| `src/render/interface.rs` and `interface/paint.rs` | Pointer, activity window, Bauhilfe, grade markers and stock pages | Inspect immutable replay state and return a command or a local UI change. |
| `src/roads/mod.rs` | Owned flags, six directional links, indexed physical paths and a construction draft | Validate and commit edits locally. No assumption of available carriers. |
| `src/roads/routing.rs` | Bounded backward route search, forward customer selection and statistics | Read immutable topology and optional loads. No global marks or cache. |
| `src/logistics/depot.rs` | HQ placement and territory, inventory by Gold ID, store admission and replenishment | Only startup mutates the owned map. One uncontested player, one store. |
| `src/logistics/mod.rs` and `travel.rs` | Staffing, worker motion, reservations, slots, actual freight and handoff | No presentation, external data reads or job completion on timeout. |
| `src/logistics/industry.rs` | Construction, staff, inputs, demand, work pulses, output and accounting | One store and two workplace kinds. Calls transport for every external transfer. |
| `src/logistics/forestry.rs` | Site preparation, off-road travel, tree claims, work steps and stump decay | Reads the loaded scripts. Changes only affected nodes. |
| `src/main.rs` and `src/construction.rs` | CLI, window, camera, construction controls and host time | Resolve one queued mouse command or keyboard action per tick. Only stamped commands change the network. |
| `tests/` and `examples/` | Headless reproducibility and cost measurement | Default tests require no display or game files. Opt in to installed data. |

Use the library directly from tests. Keep the executable a host of the library. Later module names below describe responsibility boundaries. Implement them when there is testable behavior.

### Query boundaries

The executable can inspect a wrapped node without loading sprites or opening a display. `WorldRules::load` decodes ground kinds and decoration blocking and removal flags from the verified installation once. The graphics adapter shares this metadata. The ordinary viewer keeps the imported planes intact. The optional HQ start initializes its own in-memory planes before any replay commands. `Queries` evaluates terrain and site properties on demand from a fixed neighborhood. A site may depend on the southeast entrance, adjacent obstacles and a second ring. Derive entrance availability directly from local flag constraints to avoid recursive site queries and stale editor caches.

Keep potential size, permission to plant a flag, passage, growth, road blocking and player ownership separate. A site can support a house even when a neighboring flag prevents another flag there. `road_step` checks a single proposed forward step for a supplied player. The caller provides the number of preceding water steps. A flag input is a read-only fact indexed by wrapped position, with owner and landing status. The network handles origin checks, path validation and splitting. Military restrictions and changes to established territory remain open.

### M003 construction and routing

The default viewer keeps the imported world unchanged. In the explicit `--roads` scenario, `World::with_fixture_owner` assigns only unclaimed low owner bits to player zero at setup. Other bits, existing claims and files remain intact. This is a test setup for maps that predate HQ placement. The model accepts players 0–6, while the interactive fixture uses one player and one construction cursor. A raw WLD road byte blocks building there. Reconstructing arbitrary existing graphs from map or save data is outside M003.

`Network` owns the mutable overlay. A flag has a wrapped position, owner, landing type and six road IDs in clockwise order. A segment records both endpoints, every wrapped node, each direction and the travel kind. Position and interior indexes avoid searching all roads. Each interior maps to its road and offset. A draft also indexes visited nodes. The first step reserves no live exit. Backtracking pops a step. Only a legal endpoint promotes the draft to a route. A split retires the old ID and links two new paths through the new flag. Joined branches can do this in one change. Removing a flag disconnects all its exits. Removed IDs stay invalid. A sparse set hides replaced objects and cleared removable decoration without altering the map.

Each committed operation advances a topology revision once. Draft changes, rejected commands and route probes leave it unchanged. The revision is local to a single history. Do not compare it between worlds or use it as a congestion version. `Search` returns the revision, complete path if any and counters. Invalid IDs and incompatible owners are errors. A valid search with no path in budget returns an empty result. A zero-length route has cost zero and no next hop.

Walking uses land step count. Ware routing also permits water and charges road and flag loading at each expansion. `Load` supplies measurements for a query. Its default represents idle roads and empty flags. No inventory or carrier is implied. The cost-ordered frontier uses the lowest free temporary slot as its secondary key. Strict improvement retains the discovered slot. Equal scores retain the current predecessor. The [Gold routing trace](ARCHAEOLOGY.md#m003-flag-and-road-network) explains why sorting by persistent ID or insertion time changes outcomes.

The search visits only the reached part of the network. Ordered collections give logarithmic lookup and a deterministic work order. The explicit path and statistics make this uncached implementation a reference for later profiling. No per-tick map scan, global mark reset, connectivity rebuild or eager rerouting is needed. The test oracle uses separate forward edge relaxation. Profile disconnected searches first. Any cache must consider added shortcuts, owner, water access, search bound and load changes.

The renderer keeps projected corners for visible cells, then overlays road faces and node caps on the indexed terrain before drawing scenery, shadows and flags. The draft is visible only to this display path. It reads no simulation RNG. The optional Roman list is decoded once for the current landscape. No scene cache depends on a topology revision.

### M004 headquarters and physical transport

`Replay::with_hq` consumes a validated `GoldStart`. The loader reads stock and slope speeds once. Placement verifies the site, gate, neutral ring and unopposed spread before writing. It removes editor start markers, updates the owner, border and site layers, and installs the building and stub. The entrance is a protected network flag. Only the startup pass touches the whole map. The original viewer and `--roads` remain isolated.

Gold groups the HQ with stores. `Depot` owns its position, entrance ID, owner, inventory, departure gate and door. HQ placement and starting goods are separate from transport. The current scheduler has exactly one source depot. Future stores will need an explicit source choice and identity on orders. Workers travel through the same links used for construction and pathfinding.

1. Apply stamped edits and requests after the clock increment. Visit existing workers in stable ID order. A step sets the destination node and retains the origin, direction, speed and remaining fraction. Drawing interpolates from that state. Transfers require the worker to have finished the step.
2. On frames divisible by 16, try to staff unfilled land roads from the depot. A successful departure removes one helper from inventory, holds the gate and keeps the assignment pending until settlement. A helper can walk across other roads to reach the job. The same gate admits a stock porter when a board can leave. Replenishment and training run after orders when the next frame is divisible by 240.
3. `DispatchBoard` validates owner, target, available quantity and a land freight route. A reservation still counts in stock. Only a successful porter departure debits the board. A board ID subsequently points to one worker or one of eight numbered slots. Pickup claims reserve that slot's content without moving it. Completed deliveries remain in the destination slots. The demonstration does not credit a fictitious consumer.
4. Use physical occupancy and active road usage for the weighted search. Recheck waiting boards on graph edits, preserving a claim if its next road survives unchanged. Recompute at handoff. The M003 ware probe remains able to inspect water routes. Transport excludes those until boatmen exist. Rechecking waiting boards and scanning active workers are baseline implementations to profile before scaling.
5. On removal, retire the assignment and preserve a step already in progress. Walk a cancelled recruit home on a surviving approach. A disconnected carrier waits with its load or deposits at a legal flag. A rebuilt segment can reuse that carrier. Full flags block movement. The host can inspect waits and the age of a stalled board. Neither age nor a redraw repairs a route.

The exact checkpoint includes the inventory, gate, jobs, worker motions, cargo, reservations, slot order, delivery ticks, load, movement phase, counters and next IDs. Persistence here means simulation state across ticks and in-memory checkpoints. No save format is implied. See [evidence](ARCHAEOLOGY.md#m004-headquarters-and-first-delivery) and [scope decisions](DEVIATIONS.md).

### M005 construction and production

`Command::Found` addresses a building center. Validate the site, ownership and southeast gate before committing. A new workplace uses its protected flag ID as the key. It may wait for a road. A separate position index serves local queries. The network overlays object and elevation changes on the imported map. Site checks, walking speeds, projection, picking and lighting see live heights. A change to the sparse height overrides invalidates the cached ground. Only terrain near changed elevations needs new illumination.

The settlement retains its 8 Hz step. After stamped commands, run workers in ID order, then use the wrapped Gold frame for the following opportunities.

| When | Action |
|---|---|
| Frame divisible by 240 | Request one stock log for each eligible mill without inbound logs. |
| Frame divisible by 16 | Share the HQ exit between unstaffed roads, vacant workplaces and the porter. Dispatch at most one departure. |
| Frame plus two divisible by 48 | Advance construction and production in gate ID order. A builder also attempts work on arrival. |
| Every tick after building work | Process the due stump bucket. Run the existing HQ replenishment when frame plus one is divisible by 240. |

A leveler, builder and permanent worker take successive assignments. A flat site or small hut skips leveling. Each job requires a trained worker or a helper and the correct tool. Staff travel on the network and temporary workers return to HQ. `Task` separates the commute, survey, building, harvesting, hauling and doorway steps. `Blocker` records missing inputs, tools or workers, failed access, tree availability, flag pressure and unavailable recipients. Agents waiting for a disconnected land approach retry after topology changes. Local congestion can resolve between edits.

A reservation reduces availability without removing stock. The porter withdraws on departure. Carriers use physical slots and the last carrier enters the building before inventory credit. At receipt, retire the transport ID, decrement the incoming count and increment stored units. At work start, debit one input. A mill owns at most one current batch or pending board, then the carpenter takes the board to the gate. If there is no route or slot, the worker retains the actual ware. The original `DispatchBoard` fixture still ends in a destination slot.

A producer searches **forward** for a customer using live freight costs. Admission uses an ordered index per material keyed by gate ID. Update it when staffing, demand, stock or reservations change. Cap construction by required quantities and mill inputs by six including inbound. A test rebuilds these sets from all buildings. Route selection still traverses the freight graph. The index avoids a separate all-building search per output. Every 48 frames the production pass visits existing buildings. The worker pass remains linear in active figures. Measure both before introducing additional scheduling machinery.

The loader compiles bounded Roman work programs into immutable steps. Felling and leveling advance in simulation with the window closed. Only tree selection draws from the gameplay generator. Builder gestures, saw poses and rendering consume no gameplay draws. Checkpoints include the work state, claims, paths, cargo provenance, site edits, scheduled decay and all outstanding demand. The tree coordinate can cross storage and milling for validation. It has no effect on travel, recipes or priorities. See [the trace](M005_VERIFICATION.md), [Gold evidence](ARCHAEOLOGY.md#m005-construction-and-timber) and [D20–D24](DEVIATIONS.md).

### M006 desktop and mission scenery

`--play` and `--hq` share a 1024 × 768 indexed desktop on the native surface.
The viewer, isolated roads fixture and scripted demos keep their existing controls.
The host owns pointer transitions. Right-button motion scrolls and suppresses left
actions. Pointer positions translate into the existing wrapped, elevation-aware
camera search. Keyboard selection stays at screen center. Pointer commands carry
world coordinates or stable IDs so later scrolling cannot redirect them.
For road steps and finishes, the queue captures the starting flag, road kind
and visible tip. Drop a stale click before allocating a replay stamp. A fresh
click behind it can still take that tick. Keyboard directions stay relative.
Pausing retains accrued ticks. Escape closes a menu first. During a paused
draft, Escape, X and the stop button queue a single cancellation until P resumes
the simulation. The host cannot edit a frozen replay.

`Menu::flag_action` supplies the actual button rectangle for a new flag or a
road endpoint. `Interface::reposition_pointer` consumes the request once at
menu opening. A second press on that button arms it. Only a release inside
the same button can submit the action. Closing the menu discards its state.
The original hand sprites follow local pointer coordinates. Menu drawing has
no window system access.

`src/pointer.rs` uses a separate X11 connection for the fixed 1:1 window.
The server checks that the pointer is still in the source window. A successful
position query lets the software hand follow immediately. On failure the
regular mouse samples still work. No button events are injected, and pointer
positions, motion requests and platform results stay outside the replay.

A local activity window exposes only implemented actions. It consults the same
site plan as `found_site`, flag checks as placement, and immutable direction
plan as `Network::step`. Destruction has a second confirmation. Changing the
camera, toggling aid, switching inventory page or closing a window issues no
gameplay command. The host queues actions in order. At 8 Hz the replay receives
the next stamped command and revalidates it against current occupancy, routes
and cargo protections. No menu holds a mutable network reference.

For each visible vertex with aid enabled, use the live site size for the local
owner. This includes changed objects, grades, entrances and road occupancy.
No second classification algorithm or world-sized cache is needed. Draw the
marker at the terrain vertex after the node's object and before workers.
Then draw road marks, hover, desktop, window and pointer. The normal palette
pass remains last. The renderer never advances simulation or randomness.

The scenery table now distinguishes terrain-list offsets from direct mission
indices. Validate all five referenced mission lists at load and use the same
shadow and image passes as ordinary objects. The standalone map viewer resolves
the record's file number without running a mission script. The installation tests
cross-check campaign list selection and compare old base-list-only frames with
corrected rendering. See [source evidence](ARCHAEOLOGY.md#m006-desktop-and-mission-scenery)
and [verification](M006_VERIFICATION.md).

### Two fidelity policies

**Graphics.** The visual target is the installed German Gold Edition. Start with reconstructed Blue Byte C++ and assembly, then check actual data and behavior. RttR is useful for independent hypotheses. Validate them before adoption. The [shifted map experiment](M002_VERIFICATION.md) illustrates why. Preserve observable integer and indexing behavior, including peculiarities that affect pixels. Require evidence before replacing a rendering path.

**Simulation.** Preserve gameplay semantics while modernizing storage, scheduling, algorithms and reliability. The simulation owns time and random decisions. Animation can read phase and object state. An animation action that changes gameplay belongs to the simulation even with no display.

| Presentation boundary | Gold reference and validation priority |
| --- | --- |
| Projection and triangle geometry | `game/mapview.cpp:285–343,405–455,505–629,1492–1514`. Check row parity, wrap, height multiplication, one-pixel edge expansion, clipping and integer rounding at negative coordinates. |
| Texture selection, blending and shading | `game/groundtab.cpp`, `game/mapview.cpp:549–893`, `asm/s2asm_obj03.asm:686–752,847–881`. Preserve set-dependent indices, 8.8 UVs, winding, transparent edges, scan endpoints and lookup order. Compare indexed pixels before RGB expansion when possible. |
| Height and light | `game/terrain.cpp:909–977`. Use stored lighting outside the affected stencil. Apply the validated integer stencil locally after leveling. Test cached redraw against a fresh frame. |
| Objects and environment | `game/mapview.cpp:1104–1170,1624–1650`, `game/objpics.cpp:21–135`, `game/bob.cpp:196–260`, `asm/s2asm_obj11.asm`. Verify hotspot signs, scale, clipping, overlap and shadow order, tree phase, vegetation and water at fixed times. |
| Palette and time | `game/display.cpp:68–71,124–136`, `game/palette.cpp:198–220,626–694`. Check DAC precision, rotation direction, tick thresholds and cadence against original output. Keep cosmetic time separate from the gameplay clock. |

Use fixed original map identifiers, terrain sets, camera paths, animation phases and palette steps. Compare fresh and cached redraws and store deterministic pixel checksums only. When practical, compare a matching original DOS scene at the same scale, visible area and phase. Record build, inputs and any unmatched conditions. Investigate differences before updating expectations. Keep reference frames local. Log intentional differences in [DEVIATIONS.md](DEVIATIONS.md) and unresolved evidence in [ARCHAEOLOGY.md](ARCHAEOLOGY.md).

### Presentation choice

| Option considered | Assessment through M006 |
|---|---|
| minifb with only X11 enabled | Supplies a native window, input and CPU pixel presentation. X11 or XWayland required. No shader support or discrete GPU needed. |
| SDL2 software surface | Suitable if native Wayland, audio and input integration justify it. Adds a system development dependency or bundled C build. |
| x11rb (core X11 protocol) | M006 uses it only for pointer positioning, which minifb 0.28 lacks. The safe Rust adapter uses the existing window ID. No additional display backend or system development package is needed. |
| GPU renderer | Additional driver/API requirements for older Intel hardware. Consider only after measuring the CPU path. |

Keep indexed pixels through lighting, sprites, shadow remapping and palette cycles. Expand to RGB at the display boundary. Restrict traversal to the viewport plus a margin for elevation and sprite extents. Palette and sprite updates reuse indexed terrain. During a pan, move the overlapping rectangle, rasterize only newly exposed strips and composite the visible sprites again. A headless regression test compares these frames to independent full redraws. Input polling and rendering cadence do not control simulation frequency.

### Deterministic time, commands and randomness

1. The host samples monotonic elapsed time and adds it to the pacer. Each 125 ms yields one step. Limit a single pump to eight steps for responsiveness, retaining whole-step debt and fractional remainder. Headless runs count steps directly. Host time never enters the state transition.
2. Maintain a long-lived logical tick separately from the Gold scheduling phase. Advance the latter before due work. Reproduce observable work order and test boundary coincidences, including the 11,520-frame cycle. Keep the original poll arithmetic as a reference test only.
3. Order input by (target tick, sequence), reject duplicates deterministically and record the applied order. Order simultaneous actions by subsystem phase then stable entity/order sequence informed by traces. Use integer quantities, explicit rounding, checked boundaries and reproducible tie-breaks. No dependency on hash iteration, elapsed CPU time or host scheduling.
4. Initialize the gameplay stream from an explicit seed. Only simulation decisions may draw from it. Cosmetic animation is currently a pure function of phase, object and map data. If a later effect needs randomness, derive its independent stream from its own seed. An animation script operation that changes the world is a scheduled gameplay action. A redraw never triggers a production step.
5. Compare canonical state across redraw counts and command chunk sizes. Extend to multiple hosts and save/reload boundaries once those paths exist. Include gameplay generator state, pending orders, phase and entity allocation state. Exclude presentation, metrics and reconstructible caches. Any cache influencing future choices must retain deterministic semantics across rebuilds.

### Replay contract

`Replay::schedule` accepts strictly future ticks, starting at 1. Sequence numbers are unsigned and unique per tick. The ordered map rejects duplicate keys without replacing accepted input. Treat any rejection as an invalid fixture. The simulation increments its clock and phase, then drains only the commands due at that tick, in increasing sequence. Each step returns stamped inputs and outcomes. Callers decide how much trace to retain. The host can render zero or more frames between steps.

`Build` applies an edit to the current network. `BeginLand` resolves its starting flag by node. `Route` reports the next flag and total cost using the live load in HQ mode and the default load otherwise. Site and road probes observe earlier edits in sequence and are read-only. `DrawForTest` is explicit instrumentation to compare the exact order and value of seeded gameplay draws. The viewer never issues it. The order of future gameplay actions relative to actor phases still needs evidence.

A checkpoint retains the full simulation value, including both generator words and feedback, the ordered pending commands and immutable query inputs. Equality compares typed values directly, including world dimensions, input planes, site marks, owner IDs, rules and fixture flags. Shared world references avoid rescanning identical inputs. Separate worlds are compared only at requested checkpoints. Exclude stored lighting, sight, editor figure hints, recomputable site results, scratch, camera, host accumulator, host metrics and history. Compare the returned trace separately. These checkpoints borrow the immutable snapshot for this milestone. They are unsuitable for saving to disk. Checkpoints also clone the complete topology, IDs and counters, revision, cleared nodes and any unfinished draft. That work runs only when a caller asks for a checkpoint. The camera, route selection and unsubmitted keyboard events belong to the host.

## Future extensions

The [modding architecture](MODDING_ARCHITECTURE.md) proposes explicit profiles,
versioned content definitions and deterministic replay across extensions.
Vanilla remains the default. Keep the Gold adapters and existing regression
fixtures intact. The proposal adds no runtime, loader or M006 dependency.

## Scaling to large economies

Design scenarios for thousands of settlers, hundreds to thousands of buildings and extensive networks. M004 measures a single delivery. M005 adds ten linked workplaces with a simultaneous network cut and repair. The following are design constraints and candidates for later profiling.

- **Roads and flags.** Retain the monotonic handles. If storage is ever recycled, add generations to reject stale references. Maintain endpoint incidence and a reverse index of jobs using each segment. Distinguish topology changes from mutable load costs. An edit invalidates affected reachability and cached paths. Every cached next hop must match ownership, travel mode, graph revision and relevant congestion costs. If dependency coverage is uncertain, recompute. Validate against a simple reference search including equal-cost paths before optimizing.
- **Transport.** A ware occupies exactly one state, for example store, flag queue, carried or delivered. Track order, destination, next hop, carrier, reserved space and last progress tick. Make transfers atomic at legal handoff points. Preserve segment travel time, eight-slot flag capacity, owner priorities and land/water restrictions. Validate per-ware conservation against production and consumption events.
- **Settlers.** Model jobs and movement as explicit state machines keyed by stable IDs. Update active movers and due work. Inactive actors can subscribe to inventory/queue/route changes. Preserve logical polling times where visible. Use a spatial index for local queries. Keep player strategy separate from individual job behavior.
- **Buildings and resources.** Keep verified recipes, workforce requirements, stocks, reservations and work remaining explicit. Use a deterministic due queue for scheduled actions and dirty sets for changed dependencies. Preserve production ratios and the order in which simultaneous demands claim goods. Trace a simple chain before adding general policies.
- **Work control.** Prefer local invalidation, bounded-degree graph traversal, incremental route searches and event-driven wakeups over repeated map sweeps. Work budgets, if needed, are reproducible logical counts. Compare completed route costs and availability times with reference behavior. Benchmark first. Stay single-threaded until profiling shows a concrete bottleneck and tests demonstrate a deterministic alternative.
- **Saves.** Design versioned native snapshots around the logical state. A future legacy reader may translate verified fields with explicit warnings about missing data. DOS pointer layouts, unknown unions, incomplete RNG state and record ceilings cannot dictate native storage. Never overwrite an original save.

### Logistics diagnostics

For each active order retain the last successful transition, next expected opportunity and current waiting reason. Observe transitions and targeted rechecks. Separate legitimate blocked states (full flag, missing material, staffing, carrier in flight) from topology loss and invalid references. Test reachability after edits and revalidate reservations on cancellation. Follow order → resource → supplier dependencies to report cycles, absent sources and impossible inputs. A long wait is a signal for inspection, not proof of a defect. Emit a reproducible trace of job, ware, node, tick and dependency chain. Only normal legal actions may move a ware. Never synthesize progress to satisfy a watchdog.

## Measurement plan

Record build, host, seed, scenario version, sizes, command stream and run length. Start from the release headless baseline. Current measurements cover clock bookkeeping, replay, CPU rendering, process RSS and uncached routing. The delivery and timber examples separately time individual ticks up to the first arrival and first newly harvested board in HQ. Sustained throughput needs a representative economy. Do not extrapolate bookkeeping cost to a settlement.

| Scenario family | Checks and measurements as systems arrive |
|---|---|
| Clock and replay | Equal state for equal steps, simulated stalls, varied redraws, frame wraps, duration and peak RSS |
| Road network | Seeded grids with branches, overloaded flags, partitions and reconnects. Record route calls, expansions, cost, latency distribution, cache hit and invalidation rates against uncached results. |
| Economy | Seeded interconnected stores and chains at increasing sizes, scarce inputs, lost links and competing orders. Measure tick median/p95/p99/max, resident memory, delivered wares per simulated minute, queue age and unresolved dependencies. |
| Stability | Extended headless runs spanning multiple scheduler cycles, edits and snapshot round trips. Check conservation, stale IDs, reproducible checkpoints, unbounded queues and RSS growth. |

Collect representative results before choosing numerical targets. Compare identical scenarios and separate startup, simulation, rendering and instrumentation costs. Track machine noise and repeat samples before calling a change a regression.

### Reference-driven checks

[The pinned RttR comparison](RTTR_COMPARISON.md) informs the following tests. Its costs, upgrade criteria, network timing and map repairs do not set defaults.

- M002 checks replay with different redraw counts and records the ordering of instrumented gameplay draws. Keep binary input and any compatibility repair as distinct stages.
- M003 measures frontier width, repeated edits, failed searches and equal-cost choices. An added shortcut may improve a path even if no previously cached segment changed. Use conservative invalidation until a tighter rule is verified.
- M004 exercises lost reservations. M005 compares indexed demand with an exhaustive check and measures a tick with 22 simultaneous road removals. Check queue and inventory contents alongside event counts.
