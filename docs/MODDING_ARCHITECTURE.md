# Modding architecture

[M017.1](M017_1_VISUAL_ARCHITECTURE.md) implements a single selected
cosmetic TOML pack. The general package model below remains a proposal.
After M016.1, finish [visual work through M017.5](MILESTONES.md#visual-overhaul),
resume [M016.2–M016.9](MILESTONES.md#upcoming-vanilla-work), then start M018.
The former M017–M020 general stages become M018–M021. Gold never requires
pack discovery. Selecting Cozy loads validated pixels into the host and
binds them to new scenes, including reloaded saves. No rules catalog,
script engine, dependency solver or save identity is involved.

## Extension milestones

The [roadmap](MILESTONES.md#future-extension-work) sets the exit checks.
The [engine architecture](ARCHITECTURE.md) continues to govern gameplay,
presentation and persistence in every profile.

| Planned stage | Design to exercise |
|---|---|
| M018 · Modding infrastructure and profiles | Compare TOML and RON. Resolve [versioned manifests, namespaces, load order and conflicts](#package-identity-order-and-conflicts) into immutable catalogs for an explicit profile. |
| M019 · Economy, gameplay and presentation extensions | Use the [content contracts](#content-contracts) for custom resources, professions, buildings, recipes and policies. Bind graphics, animation, terrain sets and interface assets separately. |
| M020 · Maps and scenarios | Extend [maps and scenarios](#graphics-maps-and-scenarios) with larger native worlds, objectives, ordered custom events and campaign progression. Resume from a save without repeating an event or losing an unlock. |
| M021 · Optional scripting evaluation | Only for a demonstrated gap in declarative events, [evaluate bounded Lua and WebAssembly](#formats-and-optional-scripting). A decision to defer both remains valid. |

Use M014's versioned vanilla scenarios, timing and route comparisons as
controls for M018 profile isolation and M019 content experiments. Cosmetic
bindings must preserve movement timing and leave interpolation out of save
identity. Re-run the M014 seam, invalidation, reachability and scale cases
on M020's expanded maps. M021 may expose only deterministic simulation
queries to scripts, never presentation phase, cache contents or wall time.
These dependencies select no catalog format, runtime or pathfinder.

## What a player can rely on

- **Vanilla is the default.** Starting a normal game uses the verified Gold rules
  and graphics from the player's installation. It never searches a mod directory,
  runs third-party code or inherits the last modded session. The existing
  [documented deviations](DEVIATIONS.md) still apply.
- **Extensions require an explicit profile.** A profile names the chosen packages,
  exact versions, settings and allowed overrides. Show the resolved list, changes
  to Gold rules and any scripting permissions before starting. Loading a save
  cannot silently activate a profile. Switching profiles starts a new session.
- **The installation stays read-only.** Gold adapters resolve logical references
  to installed files locally. A pack can reference a Gold image by logical ID.
  The engine, packs, saves and replays must never bundle proprietary assets,
  decoded sheets, executable extracts or reconstructed sources. Require provenance
  and distribution terms for independently supplied content. Keep package
  metadata separate from any license for the engine.

## Load once, then run a fixed session

1. **Resolve** a selected profile against local packages. Read only manifests
   until version, dependency and ordering checks succeed. No downloads or code
   execution during discovery.
2. **Decode and validate** the selected content in isolation. Bound file count,
   input size, nesting, decompressed size, pixels and memory. Reject absolute
   paths, traversal, escaping links, duplicate paths and ambiguous case variants.
   Validate types, units, references, ranges and version support. Report each
   error with package, source location, field and target.
3. **Compile** two immutable catalogs. Gameplay definitions describe rules,
   action timing, maps and scenarios. Presentation definitions describe graphics,
   animation frames, strings and controls. Resolve IDs to typed local handles and
   build demand and event indexes here. Keep string lookup, parsing and file I/O
   outside the tick loop. Publish neither catalog until all checks pass.
4. **Freeze** the resolved profile and catalogs for the session. Hold mutable
   quantities, actors, orders, reservations and events in simulation state.
   Reloading changed definitions requires a restart. A headless replay needs
   only gameplay inputs and the same simulation contract.

The public extension interfaces are versioned records, queries, events and
commands. Internal Rust layouts, enum ordinals, pointers, executable offsets,
sprite slots and map-layer numbers remain private to the engine or adapters.

## Package identity, order and conflicts

An illustrative manifest for a synthetic test pack follows. These fields and
versions are proposals. Only the separate [visual schema](M017_1_COZY_PROFILE.md) is supported today.

```toml
schema = 1
id = "example.weaving"
version = "1.0.0"
engine_api = "1"
kind = "gameplay"
definitions = ["workshop.toml"]
requires = { "example.fibre" = "1.2.0" }
after = ["example.labels"]
conflicts = ["example.other-weaving"]
```

- **Identity.** Reserve `gold` for the base catalog. Use lowercase ASCII package
  IDs and typed keys such as `example.fibre:resource/reed` and
  `example.weaving:building/workshop`. Reject duplicates, unknown kinds and
  references to undeclared dependencies. Keep translated display names separate.
  A building definition and a placed building instance have different identities.
- **Versions.** Version manifest syntax, content schemas, package releases,
  engine extension API and save format independently. Start with exact package
  pins and a supported API major. Reject unknown gameplay fields. If version
  ranges are later needed, record the exact resolution before simulation.
- **Order.** Put Gold first. A required dependency precedes its consumer.
  An optional ordering hint adds an edge only when both packages are selected.
  Topologically sort the graph, taking the lexicographically smallest ready ID
  each time. Reject duplicate package versions, missing requirements, declared
  incompatibilities and cycles. Print the cycle or conflicting dependency chains.
  Directory order, locale and hash-map iteration have no effect.
- **Overrides.** Adding a definition grants no permission to edit another
  namespace. Require an explicit patch naming the target, field, expected
  baseline value or digest, and replacement. The profile must authorize it.
  Reject stale expectations, overlapping writes and deletion of referenced IDs
  before publishing. Report both writers and the field. For example, two
  changes to the same sawmill output count require the player to choose one.
  Ordering alone never settles that conflict.

Preserve verified Gold priority and tie order explicitly. Assign compact
extension handles in canonical identifier order within each type. A handle
is valid only for its frozen catalog. Changing package order must never change
how vanilla actors break a routing tie.

## Content contracts

| Definition | Declarative fields | Engine responsibility |
|---|---|---|
| Resource | Storage class, transport eligibility, stack or slot units, icon | Own every ware, reservation and physical handoff. Enforce flag capacity and distinguish shortages from unreachable routes. |
| Profession | Recruitment source, worker prerequisites, tools, permitted tasks and appearance | Verify availability, reserve tools, dispatch workers and track travel and return. |
| Building | Site category, footprint, entrance, construction bill, staffing, input and output buffers, supported recipes | Validate through live world and road queries. Use the same command path from UI, replay and scenarios. |
| Recipe | Typed input and output counts, work phases in ticks, start and completion conditions, buffer limits | Reserve, consume and produce exactly once at defined phases. Preserve blocked output, interruption and recovery semantics. |
| Economic rule | Named policy, integer priorities, limits and explicit tie order | Expose reviewed policy parameters. Keep order assignment, conservation checks and physical delivery in the simulation. |

For a test workshop, a weaver could require two reeds for one mat. The
workshop requests both inputs through the normal economy. If a carrier loses
its road, its reed stays with the carrier. If the output gate fills, the
finished mat waits. A save at either point must resume without repeating
consumption or creating an extra output. This fixture would belong exclusively
to the modded test suite.

Validate positive quantities and durations, checked arithmetic, known tools,
legal entrances, task compatibility and achievable buffer sizes. Reject
unbounded same-tick event loops. Diagnose production cycles separately from
package cycles. An economic cycle can be valid given starting stock. Update
only active jobs and affected demand indexes. Profile large content sets before
changing storage or scheduling.

## Graphics, maps and scenarios

**Graphics.** Resolve image, shadow, animation, terrain material, palette,
font and UI references through typed asset IDs. Allow independent artwork
with explicit dimensions, signed hotspots, frame order, clipping, palette
mapping, cycle ranges and draw layers. Preserve the existing Gold decoding
and indexed rendering path. Bind interface actions to validated commands.
A new icon does not grant a construction permission.

**The timing boundary matters.** A replacement tree animation may change its
frames while preserving felling events. Changing the tick when the tree falls
or the time a leveler spends working changes gameplay. Extract authoritative
work events and durations from the Gold adapter before accepting cosmetic
replacements. Apply the same rule to terrain textures versus passability,
slopes, mining and build eligibility. Reject any gameplay field in a
presentation-only pack.

**Maps.** Keep WLD parsing, bounds and recovery evidence intact. Introduce a
separate versioned native map schema for larger worlds with explicit dimensions,
wrapping, elevation, triangle materials, objects, resources and player starts.
Preserve the staggered geometry and even-height seam rule. Check area, layer
sizes, index widths, projection products, wrapped distances and route costs
before allocation. Measure memory, visible-region drawing, transport throughput
and route reachability above the legacy dimensions. Increasing map size must
not implicitly raise Gold's route-cost limit.

**Scenarios.** Reference a specific map and rules profile. Declare initial
stocks, ownership, seed, objectives and ordered triggers. Prefer bounded
conditions and scheduled actions such as a message after a delivery. Validate
initial placement and later actions through the same engine rules. Distinguish
scenario setup from in-progress logistics. Record which one-shot events fired.

### Interface themes in M015.5

The [interface](M015_5_INTERFACE.md) resolves a validated built-in `gold`
theme once per desktop. The internal registry associates stable theme IDs
with local nation IDs. An explicit registered choice takes precedence,
then the local nation mapping, then Gold. Menu desktops have no nation.
Language, scale, hovered objects and diplomatic ownership cannot select
a theme. An omitted or invalid optional role falls back individually.
There are no alternate production themes.

A future presentation pack could register an ID and a partial mapping of
ornaments and panel tiles at profile activation. Validate dimensions, caps,
hotspots, palette compatibility and memory budgets before installing a
mapping. Keep translated display names separate from IDs and retain shared
hit regions. A pack that changes commands or rules belongs to a different
contract. No directory discovery, external theme format, installer or theme
selector is provided here.

## Saves, replay and determinism

Preserve the [native save contract](NATIVE_SAVES.md). Ordinary settlements
use v1 and campaigns use v2. A future stamped `RoadTo` requires v3 while
pending. Keep all three readable and preserve their existing vanilla write
rules. Profile metadata is a future, independently versioned extension.
Never infer a mod selection from an existing vanilla file. Test earlier
vanilla saves alongside modded fixtures from M018 onward.

A future save or replay header should distinguish a vanilla run from a modded
run and include the following information.

| Record | Purpose |
|---|---|
| Compatibility | Save or replay schema, simulation rules version, extension API and any script execution contract |
| Resolved profile | Ordered package IDs, exact versions, content digests, overrides, resolved settings and dependency list |
| Simulation identity | Canonical gameplay definitions, map and scenario identities, gameplay-relevant Gold inputs, initial seed and tick frequency |
| Presentation identity | Separate digest of cosmetic packages and visual settings for reproducing frames |

Use a versioned canonical encoding with explicit integer widths, byte order,
lengths, defaults and sorted keys. Preserve ordered lists where order matters.
Compute a stable digest over the resolved gameplay inputs, including any
script bytes and metering rules. Keep cosmetic bytes out of that digest.
Use separate gameplay and presentation digests even for a package containing
both. Record the full package identity for diagnosis. Exclude host paths,
timestamps and machine-specific settings.

A replay supplies the initial state plus ordered external commands. Derive
scheduled effects again during playback. Compare state digests at agreed ticks
and report the first divergent tick. A save additionally preserves live actor
IDs and counters, ownership, stock, transit, reservations, drafts, due work,
pending commands, scenario state, RNG positions and any persistent script state.
Store stable content keys or an embedded dictionary of those keys. Rebuild
runtime indexes deterministically and check conservation after restoration.

On load, compare profiles before mutating state. Missing packages, identical
version strings with changed gameplay bytes, unsupported APIs and unresolved
keys fail with an actionable diff. A verified cosmetic-only difference may
permit explicit playback with a visual warning. Exact frame comparison
requires matching presentation. Never silently remove a missing ware or
substitute a vanilla building. Future migrations must be versioned, explicit,
tested on a copy and preserve the original save. Keep historical replays
bound to their original rules unless equivalence has been demonstrated.

Retain the single-threaded **8 Hz** simulation, integer arithmetic, stable
entity ordering and existing tick/sequence command ordering. The simulation
owns every gameplay random draw. Any future per-extension streams must have a
versioned derivation from the session seed and stable namespace, persist their
state and leave the vanilla stream untouched. Rendering, input polling and
wall time cannot drive script decisions.

## Formats and optional scripting

| Candidate | Why evaluate it | What to test before adoption |
|---|---|---|
| [TOML](https://toml.io/en/v1.0.0) | Readable tables, comments and arrays of records suit manifests, settings and small recipes. | Check diagnostics for nested phases and cross-file references. Reject floats and dates in integer rule fields. |
| [RON](https://github.com/ron-rs/ron) | Structured variants, tuples and nested records suit typed tasks and event conditions. | Test author usability, schema evolution and round trips for tagged variants. Avoid coupling external field names to internal Rust types. |
| [Sandboxed Lua](https://www.lua.org/manual/5.4/manual.html) | Short event handlers may be easy for scenario authors to write. | Evaluate restricted libraries, integer semantics, allocation limits, instruction hooks and state serialization. [Table traversal order](https://www.lua.org/manual/5.4/manual.html#pdf-next) cannot define game order. |
| [WebAssembly](https://webassembly.org/docs/security/) | Isolated modules with declared imports allow multiple authoring languages. | Measure runtime size, startup, ABI overhead, memory limits and metering. Examine [determinism constraints](https://docs.wasmtime.dev/examples-deterministic-wasm-execution.html) including host imports, floating point, relaxed SIMD and memory growth. |

Try TOML first in the M018 schema experiment. Compare the same nested recipe
and event in RON before deciding whether another syntax earns its maintenance
cost. Use one validated internal model. **No scripting runtime is selected.**
Require a concrete behavior that declarative events cannot express before
evaluating a runtime for integration.

For either scripting candidate, require explicit opt-in and a narrow, versioned
host API. Offer a read-only snapshot, ordered queries and bounded requests for
future commands. Deny direct state mutation, native modules, files, network,
processes, clocks, threads and uncontrolled randomness. Require deterministic
instruction, memory, output and event limits. Meter host calls too. A runtime
sandbox alone does not establish replay safety.

Invoke handlers in a documented order by tick, phase, resolved package order,
handler ID and event sequence. Collect results before applying any. Validate
requests, assign unique sequence numbers in simulation order and schedule
accepted commands no earlier than the next tick. Persist explicit typed
handler state. On a trap or exceeded budget, discard staged effects, stop the
modded run at a defined boundary and report package, handler and tick.
Never continue with a silently disabled handler.

## Where today's implementation constrains extensions

The original M006 review found two building choices, three materials
and three-entry workplace arrays. The catalog has grown since then.
The fixed sizes below describe the M009 baseline. Keep the current code
until a specific fixture demonstrates the need for a change.

| Current boundary | First evidence needed before changing it |
|---|---|
| `src/logistics/economy.rs` defines 31 construction kinds. `src/logistics/industry.rs` indexes stock, inbound quantities and consumers by 31 ware slots. `src/logistics/depot.rs` stores 31 wares and 30 worker types. | Add a synthetic transported good and profession beyond the existing capacities in an isolated fixture. Check capacity, staffing, delivery and replay before generalizing storage. |
| `Command` and `Checkpoint` in `src/sim/replay.rs` carry a Rust building enum, a board-specific dispatch and borrowed world inputs. | Round-trip a namespaced building and an interrupted shipment with different internal handle assignments. Keep existing typed checkpoint comparisons as the oracle. |
| `src/assets/scripts.rs` combines poses and effects. `src/logistics/forestry.rs` reads the leveling sequence length and tree stages. | Change only artwork and show identical felling ticks, RNG, output and checkpoint digests. Then change one work event and require a gameplay mismatch. |
| `src/assets/terrain.rs`, `src/world.rs` and `src/world/query.rs` use three terrain sets, dimensions through 256 and fixed ground and decoration tables. | Test a larger synthetic world across both seams, including a new terrain material with independently specified movement and site rules. Keep WLD rejection tests. |
| `src/assets/interface.rs`, `src/render/interface.rs` and its `context.rs` and `paint.rs` modules bind Roman slots, German labels and fixed page sizes. The building menu resolves installed choices against `BuildingKind::ALL`. | Select an additional workplace and display a larger inventory without unbounded layout or changing vanilla frames. |
| `src/roads/routing.rs` uses a cost cutoff of 250 and load-dependent ordering. | Compare route outcomes on a larger map before proposing any opt-in policy. Preserve the vanilla cutoff, queue limits and ties. |

## Regression policy

Run vanilla tests with extension discovery disabled, including when unrelated
packs exist on disk. Keep existing Gold frame hashes, scripted delivery ticks,
stock totals and interruption cases. Put synthetic content and modded expected
results in separate fixtures. Require explicit profiles in those tests.

Repeat with shuffled directory order, different host paths, headless and
rendered playback, different presentation packs, save and resume during work,
and fixed seeds. Reject malformed packs, cycles, conflicting writes, missing
content and script overruns before they can leave partial state. Measure tick
cost, route cost, memory and throughput alongside replay equality. A modded
baseline can never justify changing a vanilla expectation.
