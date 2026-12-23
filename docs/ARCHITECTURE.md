# Native engine architecture

The goal is the Settlers II experience without its engine limitations. The German Gold reconstruction describes the interactions players should recognize. A rule such as a flag's ware capacity changes logistics. An exhausted DOS allocation pool does not establish a gameplay rule. Use [source evidence](ARCHAEOLOGY.md), controlled observations and behavior tests to tell them apart. Record engineering decisions and unresolved differences in [DEVIATIONS.md](DEVIATIONS.md).

## M001 boundaries

| Owner | Responsibility | Boundary |
|---|---|---|
| `src/sim.rs` | Integer tick, scheduler phase, seeded gameplay generator, duration accumulator | No window, assets, host clock or file paths. Pacer is driven by the host. A step takes exactly one logical unit. |
| `src/world.rs` | Wrapped six-way topology, typed layers, elevation, object identity | Raw imported planes are a map snapshot. Future live entities use independent stable IDs. |
| `src/assets/` | Bounded read-only WLD, IFF, map sprite and build-specific metadata adapters | Decode and validate once. Return owned Rust data. No DOS process, writable installation, transmuted structs or build-time asset generation. |
| `src/render/` | Projection, indexed terrain, sprites, palette presentation and debug overlay | Read immutable terrain and phase. Render effects can be skipped or repeated without changing gameplay. |
| `src/main.rs` | CLI, window, input, camera, monotonic clock and frame submission | The camera is view state. Future gameplay input becomes ordered commands. |
| `tests/` and `examples/baseline.rs` | Headless reproducibility and cost measurement | Default tests require no display or game files. Opt in to installed data. |

Use the library directly from tests. Keep the executable a host of the library. Later module names below describe responsibility boundaries. Implement them when there is testable behavior.

### Presentation choice

| Option considered | Assessment for M001 |
|---|---|
| minifb with only X11 enabled | Selected. One direct dependency supplies a native window, keyboard and CPU pixel presentation. X11 or XWayland required. No shader support or discrete GPU needed. |
| SDL2 software surface | Suitable if native Wayland, audio and input integration justify it. Adds a system development dependency or bundled C build. |
| Xlib directly or x11rb | More event, image-format and keyboard plumbing. Reconsider only for a measured issue with presentation. |
| GPU renderer | Additional driver/API requirements for older Intel hardware. Consider only after measuring the CPU path. |

Keep indexed pixels through lighting, sprites, shadow remapping and palette cycles. Expand to RGB at the display boundary. Restrict traversal to the viewport plus a margin for elevation and sprite extents. Palette and sprite updates reuse indexed terrain. During a pan, move the overlapping rectangle, rasterize only newly exposed strips and composite the visible sprites again. A headless regression test compares these frames to independent full redraws. Input polling and rendering cadence do not control simulation frequency.

### Deterministic time, commands and randomness

1. The host samples monotonic elapsed time and adds it to the pacer. Each 125 ms yields one step. Limit a single pump to eight steps for responsiveness, retaining whole-step debt and fractional remainder. Headless runs count steps directly. Host time never enters the state transition.
2. Maintain a long-lived logical tick separately from the Gold scheduling phase. Advance the latter before due work. Reproduce observable work order and test boundary coincidences, including the 11,520-frame cycle. Keep the original poll arithmetic as a reference test only.
3. At the command milestone, order input by (target tick, sequence), reject duplicates deterministically and record the applied order. Order simultaneous actions by subsystem phase then stable entity/order sequence informed by traces. Use integer quantities, explicit rounding, checked boundaries and reproducible tie-breaks. No dependency on hash iteration, elapsed CPU time or host scheduling.
4. Initialize the gameplay stream from an explicit seed. Only simulation decisions may draw from it. Cosmetic animation is currently a pure function of phase, object and map data. If a later effect needs randomness, derive its independent stream from its own seed. An animation script operation that changes the world is a scheduled gameplay action. A redraw never triggers a production step.
5. Native replay tests will compare canonical state at checkpoints across hosts, redraw counts, command chunk sizes and save/reload boundaries. Include gameplay generator state, pending orders, phase and entity allocation state. Exclude presentation, metrics and reconstructible caches. Any cache influencing future choices must retain deterministic semantics across rebuilds.

## Scaling to large economies

Design scenarios for thousands of settlers, hundreds to thousands of buildings and extensive networks. M001 contains no economy. The following are design constraints and candidates for later profiling.

- **Roads and flags.** Store explicit segment geometry and bounded directional adjacency. Use stable handles with generations to reject stale references. Maintain endpoint incidence and a reverse index of jobs using each segment. Distinguish topology changes from mutable load costs. An edit invalidates affected reachability and cached paths. Every cached next hop must match ownership, travel mode, graph revision and relevant congestion costs. If dependency coverage is uncertain, recompute. Validate against a simple reference search including equal-cost paths before optimizing.
- **Transport.** A ware occupies exactly one state, for example store, flag queue, carried or delivered. Track order, destination, next hop, carrier, reserved space and last progress tick. Make transfers atomic at legal handoff points. Preserve segment travel time, eight-slot flag capacity, owner priorities and land/water restrictions. Validate per-ware conservation against production and consumption events.
- **Settlers.** Model jobs and movement as explicit state machines keyed by stable IDs. Update active movers and due work. Inactive actors can subscribe to inventory/queue/route changes. Preserve logical polling times where visible. Use a spatial index for local queries. Keep player strategy separate from individual job behavior.
- **Buildings and resources.** Keep verified recipes, workforce requirements, stocks, reservations and work remaining explicit. Use a deterministic due queue for scheduled actions and dirty sets for changed dependencies. Preserve production ratios and the order in which simultaneous demands claim goods. Trace a simple chain before adding general policies.
- **Work control.** Prefer local invalidation, bounded-degree graph traversal, incremental route searches and event-driven wakeups over repeated map sweeps. Work budgets, if needed, are reproducible logical counts. Compare completed route costs and availability times with reference behavior. Benchmark first. Stay single-threaded until profiling shows a concrete bottleneck and tests demonstrate a deterministic alternative.
- **Saves.** Design versioned native snapshots around the logical state. A future legacy reader may translate verified fields with explicit warnings about missing data. DOS pointer layouts, unknown unions, incomplete RNG state and record ceilings cannot dictate native storage. Never overwrite an original save.

### Logistics diagnostics

For each active order retain the last successful transition, next expected opportunity and current waiting reason. Observe transitions and targeted rechecks. Separate legitimate blocked states (full flag, missing material, staffing, carrier in flight) from topology loss and invalid references. Test reachability after edits and revalidate reservations on cancellation. Follow order → resource → supplier dependencies to report cycles, absent sources and impossible inputs. A long wait is a signal for inspection, not proof of a defect. Emit a reproducible trace of job, ware, node, tick and dependency chain. Only normal legal actions may move a ware. Never synthesize progress to satisfy a watchdog.

## Measurement plan

Record build, host, seed, scenario version, sizes, command stream and run length. Start from the release headless baseline. M001 can measure tick bookkeeping and process RSS. Routing and throughput remain unavailable until real systems exist. Do not extrapolate bookkeeping cost to a settlement.

| Scenario family | Checks and measurements as systems arrive |
|---|---|
| Clock and replay | Equal state for equal steps, simulated stalls, varied redraws, frame wraps, duration and peak RSS |
| Road network | Seeded grids with branches, overloaded flags, partitions and reconnects. Record route calls, expansions, cost, latency distribution, cache hit and invalidation rates against uncached results. |
| Economy | Seeded interconnected stores and chains at increasing sizes, scarce inputs, lost links and competing orders. Measure tick median/p95/p99/max, resident memory, delivered wares per simulated minute, queue age and unresolved dependencies. |
| Stability | Extended headless runs spanning multiple scheduler cycles, edits and snapshot round trips. Check conservation, stale IDs, reproducible checkpoints, unbounded queues and RSS growth. |

Collect representative results before choosing numerical targets. Compare identical scenarios and separate startup, simulation, rendering and instrumentation costs. Track machine noise and repeat samples before calling a change a regression.

### Reference-driven checks

[The pinned RttR comparison](RTTR_COMPARISON.md) informs the following tests. Its costs, upgrade criteria, network timing and map repairs do not set defaults.

- M002 checks replay with different redraw counts and records the ordering of gameplay draws. Keep binary input and any compatibility repair as distinct stages.
- M003 measures frontier width, repeated edits, failed searches and equal-cost choices. An added shortcut may improve a path even if no previously cached segment changed. Use conservative invalidation until a tighter rule is verified.
- M004–M005 compare indexed and exhaustive demand, exercise lost reservations and measure event cancellation cost when many producers wake together. Validate queue and inventory contents in checkpoints alongside event counts.
