# Coloniae II engine architecture

Coloniae II is an independent native Rust strategy game engine compatible
with The Settlers II Gold Edition. The `coloniae` package builds the engine
library and Linux or Windows executable. The `coloniae-gl-present` workspace member
exposes frame types everywhere and builds its EGL implementation only on Linux.

The goal is the Settlers II experience without its engine limitations. The German Gold reconstruction describes the interactions players should recognize. A rule such as a flag's ware capacity changes logistics. An exhausted DOS allocation pool does not establish a gameplay rule. Use [source evidence](ARCHAEOLOGY.md), controlled observations and behavior tests to tell them apart. Record engineering decisions and unresolved differences in [DEVIATIONS.md](DEVIATIONS.md).

## Interface boundary

[Public Playtest 1](PLAYTEST_BUILD.md) adds a Windows host. Win32 handles,
monitor placement, capture and DPI awareness stay in the executable. The
existing viewport and CPU scaler drive minifb. The Windows host retains
the last buffer for repaint. It resolves the one host-selected random
Free Play seed via the OS before constructing the same replay.

Windows stores config and campaign books under the local app directory,
with progress and slots in its state subdirectory. Save map components
are joined with forward slashes. Files are flushed before replacement on
both systems. Unix additionally syncs the containing directory. See
[limitations](DEVIATIONS.md#playtest-1-host-support).

The Linux host resolves XDG paths and [imports legacy data](MIGRATION.md) in
`src/user_data.rs` before reading preferences, campaign progress or slots.
The host copies files without decoding them. Storage paths, window identity
and menu branding stay outside the replay, RNG and save format.

[Desktop layout](M015_5_INTERFACE.md) maps host input through the physical
viewport and then into a shared reference canvas. Terrain picking stays
in camera coordinates. Indexed coverage and the palette are independent.
A [verified installation](LOCALIZATION.md) supplies gameplay data, while
the selected text source, theme roles and scale belong to presentation.
Changing language reloads display resources and invalidates translated
drawing caches. Loading a replacement builds its desktop against the new
local player before swapping sessions. Save version and command ordering
are unchanged.

### M017.5a · In-game Sakura HUD

The [HUD group](M017_5A_SAKURA_HUD.md) belongs to the selected visual
profile across all landscapes. Graphics passes shared art into the
desktop theme, including when preparing a replacement save. Layout
changes rebuild filtered pieces at framebuffer density. The renderer
paints them after map markers and before the indexed window layer.
The standard glove uses the final physical sample in framebuffer
coordinates. Contextual hands use the same final pass with the
construction set. Filtered silhouettes gate map selection, zoom,
hover and scroll capture.
Control identity and mouse capture stay with the existing desktop.
The coverage catalogue tracks roles across resizes. No HUD resource or
state is serialized into a game or included in a settlement thumbnail.

### M017.5b · In-game windows

The optional [window set](M017_5B_SAKURA_WINDOWS.md) extends the same HUD
group. Window geometry, focus and commands still come from the desktop.
The Cozy painter bypasses the indexed panel snapshot cache. It caches
premultiplied slices and fitted lettering, keyed by source and target
size or text and style. Scale and language changes rebuild the painter.
The stack redraws live values, graphs, minimaps and previews each frame.
Indexed writes clear the corresponding full-color samples.

The interface grid still determines the footprint of each control.
Large illustrations and headings use the exact physical bounds selected
by that grid. Later frames clip earlier detail, including under dialogs.
The software hand draws last. Only an acquired map gesture owns the
flower. It follows the original screen anchor through relative motion.
Pointer restoration distinguishes a screen anchor from a window
target. UI scaling reprojects only the latter. The Watch inset clears
the frame under its map before copying the indexed pixels and any
optional color layer.
No visual resource, cache or gesture is part of the save or replay.

### M017.5c · Stock, building illustrations and launcher pointer

The [inventory binding](M017_5C_COZY_INVENTORY.md) extends the window
set. A stock cell uses the same material or installed job key as the
existing quantity, tooltip and policy. Each layout filters individual
atlas cells once at output density. Empty input places reuse a dim copy.
The window stack clips these details. Policy marks occupy independent
quadrants of the original well. Counts and policy remain live.

Post and building painters pass the space between text, content rows
and controls to a shared portrait painter. It measures the opaque runs
of the static national picture at the largest fitting cached scale and
translates its shadow by the same amount. Map anchors stay independent.

The launcher shares the HUD glove filter and hotspot. It samples the
focused viewport independently of menu selection. Software draws the
hand over the completed frame and OpenGL appends a final decal. Cached
pages contain no hand. The display changes system cursor visibility
only when ownership changes.

### M017.5c.1 · Window actions

The [optional action sheets](M017_5C_1_WINDOW_ICONS.md) depend on the
existing inventory and window bindings. A control resolves its picture
on each paint. Merchandise and Transport share the ware group lookup.
Stock identities use the inventory cell mapping. Building buttons retain
a semantic picture key even when their command becomes disabled.

The Sakura cache keys each filtered cell by sheet, index, physical
output size and dim state. Each cell has one fixed crop. Step marks and
mute overlays are separate draws inside the same face. Scaled pictures
receive the same rectangular tints as their logical backgrounds, in
paint order. A later window clips only the pixels it covers. The
pointer is drawn last.

### M017.5d · Construction

The [construction sheets](M017_5D_ROADS_AND_HELPERS.md) separate shared
map and interface art from landscape-specific road materials. The world
cache key includes the eligible hover node when assistance is on. The
object pass omits its passive helper so the later highlighted cell has a
single background. Grades, the draft tip and endpoint rings still follow
the road builder. The minimap has its own marker.

The road pass selects one strip or junction from the existing forward
fields and node field. It interpolates on quarter-pixel coordinates
and blends premultiplied samples onto the animated ground before object
occlusion. The first triangle owns the diagonal. Tile comparison and
the existing terrain cache handle edits, grade changes, zoom and pan.
Only the opt-in Greenland pack supplies RGBA roads. Neither map picking
nor the network reads a visual binding.

### M017.5d.1 · Production controls

The [workshop switch](M017_5D_1_PRODUCTION.md) reads
`management().producing(flag)` when the menu refreshes. The shared
picture key identifies the current state and retains the installed IO
number. The release command requests the opposite state. The gauge reads
productivity independently. The Cozy painter reuses the gear picture
and, when stopped, the existing inventory badge. Both use the same
logical press offset before scaling. No new pack binding is needed.

### M017.5d.2 and M017.5e · Building controls and type

The [shipyard and military pictures](M017_5D_2_E_CONTROLS_AND_TYPE.md)
read the campaign order and delivery setting respectively. The shipyard
keys retain their IO discriminants. The full military sprites have a
separate fallback. Neither control reads the production rate or stock.

The optional HUD reading face uses physical output pixels. Window text
uses the existing detail queue so a later window can cover or dim it.
The object pass paints building text into the world before the desktop.
The live frame key includes language and UI scale while labels are on.
The preferred scale sets the map type even when a tall window changes
the temporary desktop size. Bounded caches retain rendered text across
frames. The compositor clips the cached image to the map inset in place.

Cozy [window captions](M017_5E_BASELINES.md) share a physical baseline
per face, nominal size and sampled height. The capital height and lower
bearing set the reference position before width fitting. The line reserves
room for descenders even when the current caption has none. Both caches
key on the sampled height. Numerals in gauges and stock cells retain
their compact, centered images.

### M015.6 · World camera

The [camera](M015_6_CAMERA_ZOOM.md) stores its center in sixths of a native
map pixel. Input uses the inverse zoom after physical viewport conversion.
The world raster snaps once to the output grid, shares unrounded native
vertices between faces and samples into fixed-size indexed surfaces.
Immutable sprite runs and up to three inactive terrain images survive
scale changes. Each image needs an exact camera match. Grading and new
exploration invalidate inactive images. A bounded candidate map avoids
ordered lookups on unmodified nodes while preserving wrapped drawing
order. A replacement session creates its own renderer. Independent
campaign snapshots recheck visibility even when explored counts match.
See the [cost and invalidation tests](M015_6_RENDERING_PROFILE.md).
Desktop coverage, the trade map, watch windows and physical presentation
keep their existing coordinate spaces.

### M017.4b.2 · Campaign graphics and wildlife

[Mission art](M017_4B_2_CAMPAIGN.md) has two different lookups. The
unbound catalogue can inspect a decoration's nominal file. During play
the renderer uses the session's single selected list, which can be absent.
The map word continues to control the site, removal and event checks.

The raw WLD positions retain signed coordinates. `World::animal_starts`
wraps them at the figure layer and can reproduce the pre-restoration
selection for validating an older save. WLD records precede explicit
RTX orders in the base map. Only WLD rabbits request a coat draw.
Settlement startup makes those draws
in record order before play, keeping the installation fingerprint and
raw species list stable. The human settlement owns all roaming animals.
Polar bears use the destination's incident terrain. The renderer projects
body and shadow together from saved motion, using the same fractional
step as walkers. Profile, visibility and redraw rate never enter a roll.

The [forest playtest](FOREST_WILDLIFE.md) reuses the saved wildlife
cursor and the world owner's once-per-second update. In v3, eight
staggered checks per second allow 32–64 mature trees to refill every
128 seconds, 65–127 every 32 or 64 seconds depending on local prey,
and denser woods every 32 seconds. The respective birth limits are
two, six and eight per block. Roaming crosses block boundaries.
The hunter skips claimed nodes before taking the first candidate.
If all prey are claimed the search reports `NoField` without drawing
a target. An empty search gives `NoGame`. Each birth takes one
species draw and updates both the actor list and the node index. Animal
steps and ordinary worker steps share the four-position slope speed
cycle. Extra roaming can therefore shift delivery ticks even on a map
without hunters. The build selects the rule independently of the visual
profile.

### M017.4b.1 · Small scenery

The [public catalogue](../src/world/scenery.rs) identifies eleven static
decorations by class and low byte. It exposes the map word, family and
texture-set independent name. Gold resolves its installed DECOR record
as before. In a selected pack the [adapter](../src/assets/visual.rs)
looks up one frame and uses the existing wrapped-node hash for variant
rows. The same catalogue drives the inventory and the offline packer.
Coverage registers each active picture and suppresses an installed mask
only when the replacement carries its own shadow.

Both a placed C803 and a catapult miss resolve to the single
`stone.chips` cell. There is no origin flag. Shooting, damage, dust,
object lifetime, worker access and serialization have no visual inputs.
The [private review](M017_4B_1_SCENERY.md) checks those boundaries.

### M017.4b · Surface granite

[Granite](M017_4B_GRANITE.md) uses the existing projected scenery pass.
The loader builds a separate optional pack per texture set within
one bounded manifest. Terrain, coast, lava and plant roles remain
Greenland-only. The two granite IDs resolve within their own set.
No declarations for a set means no pack on its graphics adapter.

The high byte selects the strip. The low three bits select a one-based
amount and the wrapped node selects the row. The same anchor applies
to every column, including its composited shadow. The coverage catalog
checks the same selectors before hiding each installed picture and
shadow independently. Gold, the network object overlay, the stonemason
and the native save layout have no dependency on these rows.

### M017.4 · Greenland vegetation

[World identities](../src/world/vegetation.rs) expose named plants, category,
base word and decoded stage to read-only map tools. The [visual adapter](../src/assets/visual/vegetation.rs)
groups those stages into named strips. Neither registry contains pixels,
worker eligibility or scheduling logic. The opt-in pack resolves only set
zero. A missing strip keeps the installed picture and shadow.

The host samples standing foliage every eight ambient frames. An inland
wind change reuses the prepared ground and repaints objects in projected
order. Watch windows inherit the same timestamp. The simulation owns
growth, felling, yield and decay. [Coverage and cache limits](M017_4_VEGETATION.md)
apply to diagnostics and compiled pictures independently of saves.

### M017.3 · Opt-in coast

The [Greenland coast](M017_3_SHORELINE.md) belongs to the renderer.
Cozy builds wrapped shore distances from the projected faces and
caches per-pixel wave parameters alongside each terrain image. The
host supplies the visual timestamp. Recompose the water before roads,
border stones and objects. Neither the resulting surface nor the
cosmetic time is accessible to terrain queries, commands or saves.

The [lava pass](M017_3_LAVA.md) shares the terrain cache and visual
clock. Each sample stores one material at a time. An optional lava
palette works even when the pack keeps the installed water. Only
the terrain pass reads the lava shares at projected corners. It fits
[local gradients](M017_3_DOWNHILL.md) from masked heights and the
renderer’s construction grades. When a grade changes within two steps
of a volcanic face, invalidate the view to include neighbouring slopes.
Later frames reuse the banks, rocks, texture coordinates and projected
velocity. Two overlapping samples of a shared heat pattern travel
with that velocity. Flat pools have no imposed drift.

At 150% and 200% zoom the [molten pass](M017_3_LAVA_PERFORMANCE.md)
can reuse a prepared sample within its native pixel and a final colour
for matching flow records. Rock and water still read each pixel’s own
substrate. The renderer prepares the heat phases and colour ramp on
the first visible molten sample in each frame.

## Reference hierarchy

1. **German Gold.** Use `/home/anon/Work/settlers2decompiled/sources/`
   and `/home/anon/Games/siedler2/` for gameplay semantics, movement timing,
   economic rules, presentation and interaction. Separate reconstructed
   evidence from observed behavior and open questions.
2. **Return to the Roots.** Consult `/home/anon/Work/s25client/` and
   `/home/anon/Work/libsiedler2/` for engineering comparisons involving
   road representation, routing, logistics, deterministic execution and
   infrastructure management. Its interface and extensions cannot define
   vanilla behavior.
3. **Widelands.** When available, evaluate `/home/anon/Work/widelands/`
   for movement smoothness, interpolation, synchronized animation and
   large-scale navigation and economics. It has no authority over Gold
   mechanics or presentation. Compare techniques independently and record
   applicability, costs, revisions and license notices. See the [pinned
   movement review](PATHFINDING_AND_MOVEMENT.md#widelands-engineering-review).

Treat reference trees as read-only. Write independent Rust. Never copy
external implementations or package game data. Record deliberate differences
in [deviations](DEVIATIONS.md).

## Engine boundaries

| Owner | Responsibility | Boundary |
|---|---|---|
| `src/sim.rs` | Integer tick, scheduler phase, seeded gameplay generator, duration accumulator | No window, assets, host clock or file paths. Pacer is driven by the host. A step takes exactly one logical unit. |
| `src/sim/replay/save.rs` | Versioned native snapshot, validation, atomic replacement | Rebind original data through a compatible settlement. No host settings or raw asset data in the payload. |
| `src/files.rs`, `src/render/interface/files.rs` | Slot paths, file actions and modal input | Keep the old replay alive until validation succeeds. |
| `src/sim/replay.rs` | Tick-stamped edits and probes, ordered outcomes and comparable checkpoints | Owns the optional settlement, advances it after commands and snapshots it on demand. |
| `src/world/query.rs` | Local terrain, site capability and forward land or water steps | Immutable map and rule inputs. Read live network facts or isolated fixture facts. No topology writes. |
| `src/world.rs` | Wrapped six-way topology, typed layers, elevation, object identity | Raw imported planes are a map snapshot. Flags and roads have separate stable IDs. |
| `src/assets/` | Bounded read-only WLD, IFF, landscape, Roman buildings, WALKER/ABOB, work scripts and build-specific metadata adapters | Decode and validate once. Return owned Rust data. No DOS process, writable installation, transmuted structs or build-time asset generation. |
| `src/render/` | Projection, indexed terrain, sprites, palette presentation and debug overlay | Read immutable terrain and phase. Render effects can be skipped or repeated without changing gameplay. |
| `src/assets/interface.rs` | Read bounded IDX/DAT records, tiles, fonts, pointers, Roman icons and inventory references | Installed game only. No desktop data in snapshots. |
| `src/render/interface.rs` and `interface/paint.rs` | Pointer, activity window, [bottom toolbar](ARCHAEOLOGY.md#bottom-toolbar), Bauhilfe, grade markers and stock pages | Inspect immutable replay state and return a command or a local UI change. Toolbar press feedback stays local to the interface and independent of the Bauhilfe toggle. |
| `src/roads/mod.rs` | Owned flags, six directional links, indexed physical paths and a construction draft | Validate and commit edits locally. No assumption of available carriers. |
| `src/roads/routing.rs` | Bounded backward route search, forward customer selection and statistics | Read immutable topology and optional loads. No global marks or cache. |
| `src/logistics/depot.rs` | HQ placement and territory, inventory by Gold ID, store admission and replenishment | Only startup mutates the owned map. Uncontested land gains use a sparse overlay. |
| `src/logistics/stores.rs` | Store selection, local reservations and gates, helper supply, donkey returns and promotion | Stock and worker identity stay local. Select reachable stores by cost and stable ID. |
| `src/logistics/mod.rs` and `travel.rs` | Staffing, worker motion, reservations, slots, actual freight and handoff | No presentation, external data reads or job completion on timeout. |
| `src/logistics/industry.rs` | Construction, staff, inputs, demand, work pulses, output and accounting | 31 construction kinds plus a separately founded HQ. Calls transport for every external transfer. |
| `src/logistics/economy.rs` and `fields.rs` | Recipes, workers, priorities, batch counts, field growth, harvests and extraction | Gold IDs are local to the current content model. Store changes to deposits in the network overlay. |
| `src/render/interface/settings.rs` and `paint/settings.rs` | Main selection, distribution, tools and help | Use one set of hit rectangles for drawing and input. Only confirmed adjustments and defaults reach replay. |
| `src/logistics/forestry.rs` | Site preparation, off-road travel, tree claims, work steps and stump decay | Reads the loaded scripts. Changes only affected nodes. |
| `src/main.rs` and `src/construction.rs` | CLI, window, camera, construction controls and host time | Resolve one queued mouse command or keyboard action per tick. Only stamped commands change the network. |
| `tests/` and `examples/` | Headless reproducibility and cost measurement | Default tests require no display or game files. Opt in to installed data. |

Use the library directly from tests. Keep the executable a host of the library. Later module names below describe responsibility boundaries. Implement them when there is testable behavior.

### Query boundaries

The executable can inspect a wrapped node without loading sprites or opening a display. `WorldRules::load` decodes ground kinds and decoration blocking and removal flags from the verified installation once. The graphics adapter shares this metadata. The ordinary viewer keeps the imported planes intact. The optional HQ start initializes its own in-memory planes before any replay commands. `Queries` evaluates terrain and site properties on demand from a fixed neighborhood. A site may depend on the southeast entrance, adjacent obstacles and a second ring. Derive entrance availability directly from local flag constraints to avoid recursive site queries and stale editor caches.

Keep potential size, permission to plant a flag, passage, growth, road blocking and player ownership separate. A site can support a house even when a neighboring flag prevents another flag there. `road_step` checks a single proposed forward step for a supplied player. The caller provides the number of preceding water steps. A flag input is a read-only fact indexed by wrapped position, with owner and landing status. The network handles origin checks, path validation and splitting. Military restrictions and changes to established territory remain open.

### M003 construction and routing

The standalone viewer keeps the imported world unchanged. In the explicit `--roads` scenario, `World::with_fixture_owner` assigns only unclaimed low owner bits to player zero at setup. Other bits, existing claims and files remain intact. This is a test setup for maps that predate HQ placement. The model accepts players 0–6, while the interactive fixture uses one player and one construction cursor. A raw WLD road byte blocks building there. Reconstructing arbitrary existing graphs from map or save data is outside M003.

`Network` owns the mutable overlay. A flag has a wrapped position, owner, landing type and six road IDs in clockwise order. A segment records both endpoints, every wrapped node, each direction and the travel kind. Position and interior indexes avoid searching all roads. Each interior maps to its road and offset. A draft also indexes visited nodes. The first step reserves no live exit. Backtracking pops a step. Only a legal endpoint promotes the draft to a route. A split retires the old ID and links two new paths through the new flag. Joined branches can do this in one change. Removing a flag disconnects all its exits. Removed IDs stay invalid. A sparse set hides replaced objects and cleared removable decoration without altering the map.

A distant click emits one `Command::RoadTo` with a wrapped destination.
At the scheduled tick, `src/roads/construction.rs` works back from that
node on the terrain grid. It records a distance and a six-bit mask of
shortest legal successors for each reached cell. Each candidate uses the
same forward edge checks as manual drafting. Only the clicked endpoint may
join or split. The existing preview is excluded from the search. Work is
bounded to 19 edges per click on land or the remaining waterway allowance.

The replay follows decreasing distances using Gold's clockwise order and
a trial copy of the gameplay generator. It applies the validated path
through ordinary step edits within one command. Only the last edge can
change live topology, trigger carrier recruitment or invalidate freight
reservations. Rejection retains the initial draft and RNG. No temporary
search data, render operations or host timing enter the replay.
[Source evidence](ARCHAEOLOGY.md#automatic-construction-on-terrain-s-high-dos-spot-checks)
and D45 describe the original flood and the stricter failure checks.

Each committed operation advances a topology revision once. Draft changes, rejected commands and route probes leave it unchanged. The revision is local to a single history. Do not compare it between worlds or use it as a congestion version. `Search` returns the revision, complete path if any and counters. Invalid IDs and incompatible owners are errors. A valid search with no path in budget returns an empty result. A zero-length route has cost zero and no next hop.

Walking uses land step count. Ware routing also permits water and charges road and flag loading at each expansion. `Load` supplies measurements for a query. Its default represents idle roads and empty flags. No inventory or carrier is implied. The cost-ordered frontier uses the lowest free temporary slot as its secondary key. Strict improvement retains the discovered slot. Equal scores retain the current predecessor. The [Gold routing trace](ARCHAEOLOGY.md#m003-flag-and-road-network) explains why sorting by persistent ID or insertion time changes outcomes.

The search visits only the reached part of the network. Ordered collections give logarithmic lookup and a deterministic work order. The explicit path and statistics make this uncached implementation a reference for later profiling. No per-tick map scan, global mark reset, connectivity rebuild or eager rerouting is needed. The test oracle uses separate forward edge relaxation. Profile disconnected searches first. Any cache must consider added shortcuts, owner, water access, search bound and load changes.

The renderer keeps projected corners for visible cells, then overlays road faces and node caps on the indexed terrain before drawing scenery, shadows and flags. The draft is visible only to this display path. It reads no simulation RNG. The optional Roman list is decoded once for the current landscape. No scene cache depends on a topology revision.

### M004 headquarters and physical transport

`Replay::with_hq` consumes a validated `GoldStart`. The loader reads stock and slope speeds once. Placement verifies the site, gate, neutral ring and unopposed spread before writing. It removes editor start markers, updates the owner, border and site layers, and installs the building and stub. The entrance is a protected network flag. Only the startup pass touches the whole map. The original viewer and `--roads` remain isolated.

Gold groups the HQ with stores. `Depot` owns its position, entrance ID, owner, inventory, departure gate and door. HQ placement and starting goods are separate from transport. The scheduler considers the HQ and all completed stores. A ware reservation names its supplier. Pending worker requests carry a target and profession. See [M008 logistics](#m008-logistics). Workers travel through the same links used for construction and pathfinding.

1. Apply stamped edits and requests after the clock increment. Visit existing workers in stable ID order. A step sets the destination node and retains the origin, direction, speed and remaining fraction. Drawing interpolates from that state. Transfers require the worker to have finished the step.
2. On frames divisible by 16, try to staff unfilled land roads from the depot. A successful departure removes one helper from inventory, holds the gate and keeps the assignment pending until settlement. A helper can walk across other roads to reach the job. The same gate admits a stock porter when a board can leave. Replenishment and training run after orders when the next frame is divisible by 240.
3. `DispatchBoard` validates owner, target, available quantity and a land freight route. A reservation still counts in stock. Only a successful porter departure debits the board. A board ID subsequently points to one worker or one of eight numbered slots. Pickup claims reserve that slot's content without moving it. Completed deliveries remain in the destination slots. The demonstration does not credit a fictitious consumer.
4. Use physical occupancy and active road usage for the weighted search. Recheck waiting boards on graph edits, preserving a claim if its next road survives unchanged. Recompute at handoff. The M003 ware probe remains able to inspect water routes. Transport excludes those until boatmen exist. Rechecking waiting boards and scanning active workers are baseline implementations to profile before scaling.
5. On removal, retire the assignment and preserve a step already in progress. Walk a cancelled recruit home on a surviving approach. A disconnected carrier waits with its load or deposits at a legal flag. A rebuilt segment can reuse that carrier. Full flags can block deposits. They do not consume pedestrian capacity. The host can inspect waits and the age of a stalled board. Neither age nor a redraw repairs a route.

The exact checkpoint includes the inventory, gate, jobs, worker motions, cargo, reservations, slot order, delivery ticks, load, movement phase, counters and next IDs. The [native adapter](NATIVE_SAVES.md) persists this state between sessions. See [evidence](ARCHAEOLOGY.md#m004-headquarters-and-first-delivery) and [scope decisions](DEVIATIONS.md).

### M005 construction and production

`Command::Found` addresses a building center. Validate the site, ownership and southeast gate before committing. A new workplace uses its protected flag ID as the key. It may wait for a road. A separate position index serves local queries. The network overlays object and elevation changes on the imported map. Site checks, walking speeds, projection, picking and lighting see live heights. A change to the sparse height overrides invalidates the cached ground. Only terrain near changed elevations needs new illumination.

The settlement retains its 8 Hz step. After stamped commands, run workers in ID order, then use the wrapped Gold frame for the following opportunities.

| When | Action |
|---|---|
| Frame divisible by 240 | Check coin and defensive stone demand. |
| Even frame | Match changed industrial inputs. On a freight turn this runs after construction orders and before porter dispatch. |
| Frame divisible by 16 | Rotate first access to warehouse exits. Each eligible store can launch one freight porter on its turn. |
| Frame plus two divisible by 48 | Advance construction and production in gate ID order. A builder also attempts work on arrival. |
| Every tick after building work | Process due field growth and decay buckets. Run the existing HQ replenishment when frame plus one is divisible by 240. |

A leveler, builder and permanent worker take successive assignments. A flat site or small hut skips leveling. Each job requires a trained worker or a helper and the correct tool. Staff travel on the network and temporary workers return to HQ. `Task` separates the commute, survey, building, harvesting, hauling and doorway steps. `Blocker` records missing inputs, tools or workers, failed access, tree availability, flag pressure and unavailable recipients. Agents waiting for a disconnected land approach retry after topology changes. Local congestion can resolve between edits.

A reservation reduces availability without removing stock. The porter withdraws on departure. Carriers use physical slots and the last carrier enters the building before inventory credit. At receipt, retire the transport ID, decrement the incoming count and increment stored units. At work start, debit one input. A mill owns at most one current batch or pending board, then the carpenter takes the board to the gate. If there is no route or slot, the worker retains the actual ware. The original `DispatchBoard` fixture still ends in a destination slot.

A producer searches **forward** for a customer using live freight costs. Admission uses an ordered index per material keyed by gate ID. Update it when staffing, demand, stock or reservations change. Cap construction by required quantities and mill inputs by six including inbound. A test rebuilds these sets from all buildings. Route selection still traverses the freight graph. The index avoids a separate all-building search per output. Every 48 frames the production pass visits existing buildings. The worker pass remains linear in active figures. Measure both before introducing additional scheduling machinery.

**M014 warehouse replenishment.** The reverse search in
`industry/inputs.rs` uses the same per-material index as forward output.
A ready building's desired stock is its existing input capacity. Subtract
physical units, land inbound units and valid automatic workplace imports,
once each. Mine foods compete for two shared places. An older surplus
can drain naturally. Construction uses the remaining bill. Military coin
and stone requests keep their separate pass.

Reindex the affected workplace on a grant, receipt, cancellation, change
of staffing or consumption. Resume wakes its inputs. Stopping or exhausting
a site cancels its unsent production orders. A porter returning from a full
flag rechecks eligibility before restoring the order. A depot receipt wakes
that material. Freeing a staging position or flag slot can expose more than
one offer. A topology revision or cold restore checks all materials.
The derived wake mask coalesces changes and can skip an idle opportunity.

When a material has demand, project store stock less unsent commitments,
excluding full departure flags and stores with a production porter queued.
Group offers by operating freight component and material. Protect unpaid boards for
reachable construction. Rank wholly uncovered inputs first, then staffed
workplaces, weighted fill and distribution score, and finally a recorded
shortage. Rotate ties in flag and material order using the saved dispatch
count. Query current freight cost and stable source ID. Reserving one unit
removes its store from this pass and immediately reduces remaining room.
See [Roman IV results and limitations](M014_CONTINUOUS_SUPPLY.md).

The loader compiles bounded Roman work programs into immutable steps. Felling and leveling advance in simulation with the window closed. In the timber chain only tree selection draws from the gameplay generator. Builder gestures, saw poses and rendering consume no gameplay draws. Checkpoints include the work state, claims, paths, cargo provenance, site edits, scheduled decay and all outstanding demand. The tree coordinate can cross storage and milling for validation. It has no effect on travel, recipes or priorities. See [the trace](M005_VERIFICATION.md), [Gold evidence](ARCHAEOLOGY.md#m005-construction-and-timber) and [D20–D24](DEVIATIONS.md).

### M006 desktop and mission scenery

`--play` and `--hq` share the selected logical indexed desktop.
The host applies a speed factor to elapsed time before feeding the fixed
125 ms accumulator. V cycles 1×, 2×, 4×, 8× and 16× while running. Tab
toggles 16× diagnostics. Every due tick executes and keeps its command slot.
F6 replaces the provisional waterway binding. No speed enters a replay.
The host owns pointer transitions. Right-button motion scrolls and suppresses left
actions. Pointer positions translate into the existing wrapped, elevation-aware
camera search. Keyboard selection stays at screen center. Pointer commands carry
world coordinates or stable IDs so later scrolling cannot redirect them.
For road steps, distant clicks and finishes, the queue captures the starting flag, road kind
and visible tip. Drop a stale click before allocating a replay stamp. A fresh
click behind it can still take that tick. Keyboard directions stay relative.

The resolved starting flag takes precedence over tip actions, backtracking
and path search. A pointer cancellation withdraws unstamped mouse edits to
the draft. It targets the flag ID and road kind even if a previously stamped
step moves the tip. Discard it if that draft is gone. Only the existing
`Edit::Cancel` enters replay. The double-click guard is local to the desktop
and resets on load. See [D47](DEVIATIONS.md) for the short-draft differences.

Pausing retains accrued ticks. Escape closes a menu first. A starting-flag
click, Escape, X and the stop button coalesce into one pending cancellation.
The host hides the preview, markers and road hand while the command waits.
The replay stays frozen until P resumes the simulation.

The Gold action window in `src/render/interface/context.rs` builds controls
from local site and entrance queries. Each button carries one rectangle for
hit testing and drawing. The page identifies the terrain category, the
installation supplies type order and picture indices, and the authority to
issue a command comes from the live network and workplace plan. A disabled
entry has no command. A second press and an inside release activate a control.
Gold road and flag actions submit on release without an extra dialog. The
tick handler rechecks protections before changing the network.

The same window model displays the HQ's inventory and one building's live
state. Use actual depot counts, local stock, staffing and the installed
building metadata. The existing production pass observes starts, activity
and output for the original smoothed productivity gauge. The counters never
feed production decisions or advance a random stream. A site can finish
while its information window stays open. The help window uses the existing
settings stack. All window state is local.

The right press establishes ownership before picking terrain. A window
consumes the gesture through release. A terrain grab retains the screen
anchor while relative movement pans the camera. `src/pointer.rs` uses an
X11 Button3 passive grab on this window alone, drains motion and release
in order and recenters near an edge. Request sequence numbers separate
earlier physical motion from warp feedback. The software hand stays fixed
even while the physical pointer is being recentered. A one-shot, source-
window-checked warp returns the pointer on release. The same adapter
positions the first activity control on opening and restores the original
spot on closing. It never injects a button. The ordinary minifb path is
the bounded fallback. See [the trace](ARCHAEOLOGY.md#m007-gold-desktop-review).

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

### M007 settlement, resource use and distribution

The two starts on AKARTE07 share `Replay::with_hq`. The interactive economy plan in `scenario.rs` schedules a tick of player commands including two changes to the grain setting. The host checks each result before accepting input. A plain game has no plan. No map changes or economic actions depend on a render or on the number of frames drawn.

- **Placement and work.** Large farms reserve three additional footprint nodes. A site has a construction stock, a permanent job and separate quantities on hand and in transit for each supported ware. A trained specialist has precedence over a helper who needs equipment. The tool is charged once on conversion. Vacancies retry at normal gate opportunities. An exhausted workplace leaves the demand index. An arriving load still belongs to the intended building.
- **Production.** Validate every required input before charging the batch. A mine first needs a meal, then a matching deposit. An unsuccessful search consumes no meal. Store the finished batch at the producer until its worker can carry it to the flag. Fresh goods select a customer by the Gold missing-stock and distribution score, subject to transport cost. The single HQ also supplies stock requests. It keeps one reachable construction request in the same FIFO as other requests so a continuous queue of food orders cannot prevent construction from joining. See [D28–D32](DEVIATIONS.md).
- **Fields and deposits.** Read imported growing fields once at startup and schedule each next stage in a due-tick bucket. Sowing, harvesting and fishing use local wrapped searches, physical off-road travel, resource claims and the loaded Roman work sequences. Mature fields leave the growth queue. Stubble uses the decay queue. The original resource bytes remain unchanged. Live queries combine them with per-node depletion. Gameplay draws select spots, sow variants and tool output.
- **Congestion.** Unclaimed freight on a road is ordered by the installed transport rank and then queue age. At a full intermediate flag, probe for an eligible reverse load on that same segment. Recheck on arrival, take it, then fill the freed slot with the incoming load and return on foot. Each ware keeps its own ID, owner, destination and reservation. Without reverse freight the carrier waits. Report a sustained lack of progress without fabricating a delivery.
- **Presentation.** `InterfaceArt` parses the installed German text arrays, packed page and tool descriptions, named icons, border states, fonts and help. Buttons capture a press and commit on release inside. Window order, position, roll-up, selected category, help, hover and drag stay in the desktop. `Adjust` and `ResetPriorities` are ordered simulation inputs. A page reset affects just that category. Preferences for absent consumers cannot create economic demand. The bars on the six pages use the original palette thresholds and integer widths. The earlier combined list was removed.
- **Verification.** `Production` records output, recipe use, equipment, mining and returns into storage separately from construction and delivery counters. The installed test compares independently initialized headless and rendered settlements. The synthetic grid checks conservation even for cargo held by a carrier or inside a workplace. Timing and RSS live in the driver. See [measurements](M007_VERIFICATION.md) and [the Gold trace](ARCHAEOLOGY.md#m007-food-mines-tools-and-distribution).

### M008 logistics

The [building evidence](M008_BUILDINGS.md) covers the 16 additions. Earlier
milestone examples use a single HQ. The rules below apply when another
store joins the settlement.

- **Identity and dispatch.** The HQ remains the startup anchor. A completed
  storehouse or harbor creates an empty `Depot` keyed by its entrance flag.
  Its builder walks inside before becoming available. Each store has a gate,
  stock, porter service and a queue of log origins. A worker remembers its
  home. A reserved ware remembers its source even if the roads change.
- **Allocation.** Staffing selects a reachable store with a worker or suitable
  free equipment and helper, then checks the outgoing gate. Freight checks local stock less local reservations and uses the
  loaded freight cost. Ties use flag ID. A blocked door, no route and a missing
  worker are distinct. A cut does not release reserved cargo to another source.
  Output can terminate at any reachable admitting store. See the M014
  [per-store dispatch rules](#warehouse-departures) for independent exits.
- **Local changes.** Index growth by due tick and animals by node. A scheduled
  visit rechecks the current object. The first soldier entering a garrison adds
  reachable neutral territory to the network overlay. Update affected border
  nodes and edges. Live placement, rendering and routing read the same queries.
  Scout sight records observations separately from ownership.
- **Replay.** The simulation owns the growth schedule, animal claims, pending
  carcasses, alternating armory output, training, rank and sight. These are
  checkpoint data alongside depot state, workers and freight. The save adapter also retains the
  gameplay RNG and all pending commands. The UI
  binds stock pages to a position and reads the resident and local counters.
  Redrawing, switching pages and dismissal cannot request goods or consume RNG.
- **Scale.** Match from indexed consumers and a pass-local snapshot of
  store offers. One reverse search considers the eligible sources for a
  consumer. Local availability checks elsewhere still scan outstanding
  reservations. Keep large mill, competing store and cut tests separate.

### Two fidelity policies

**Presentation** covers graphics, sound and interaction. Reproduce the
German Gold screens, input transitions, cursor behavior and audio timing.
Compare actual player actions with DOS. Keep tests of command outcomes
separate from checks that the original interface can issue those commands.
Both are needed for a fully integrated mechanic.

For graphics, start with reconstructed Blue Byte C++ and assembly, then check the installed German Gold data and behavior. RttR is useful for independent hypotheses. Validate them before adoption. The [shifted map experiment](M002_VERIFICATION.md) illustrates why. Preserve observable integer and indexing behavior, including peculiarities that affect pixels. Require evidence before replacing a rendering path.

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

| Option considered | Assessment through M013 |
|---|---|
| minifb with only X11 enabled | Supplies a native window, input and CPU pixel presentation. X11 or XWayland required. No shader support or discrete GPU needed. |
| SDL2 software surface | Suitable if native Wayland, audio and input integration justify it. Adds a system development dependency or bundled C build. |
| x11rb (X11 protocol) | M006 added pointer positioning. The host now also handles window management, presentation capability queries and optional shared X11 images on the existing window. No system development headers are required. |
| OpenGL presentation | The [M013 measurements](M013_PERFORMANCE.md#xfce-results) justify offloading final scaling on the HD 520. The indexed software renderer remains authoritative. EGL and GL are optional at runtime. |

Fullscreen entry requests EGL swap interval one. Leaving requests zero.
With synchronized swaps the host gives the driver up to three intervals
of lead before it throttles submissions to 60 Hz. Apply any residual
delay immediately before the GL upload. Input polling and painting can use
the remaining time. A late start discards unused display deadlines.
Windowed presentation, the shared image path and input-only drains wait
before polling. The 8 Hz accumulator always receives actual elapsed time
while running, including waits. See the [timing audit](M015_5_PATHFINDING_AUDIT.md).

The main, distribution, tools and military windows cache their opaque
indexed backgrounds and controls per open window. The key covers view,
page, rectangle, focus, press, hover and passive state. Folding bypasses
the cache and replacing interface art drops it. Restore coverage as well
as indices on a scaled layer. Values, bars, contextual text and the
pointer remain live. A palette change only changes the final lookup.

Keep indexed pixels through lighting, sprites, shadow remapping and palette cycles. Expand to RGB at the display boundary. Restrict traversal to the viewport plus a margin for elevation and sprite extents. Palette and sprite updates reuse indexed terrain. During a pan, move the overlapping rectangle, rasterize only newly exposed strips and composite the visible sprites again. A headless regression test compares these frames to independent full redraws. Input polling and rendering cadence do not control simulation frequency.

The viewport shares projected vertices between adjacent faces. On a
reveal or grading change, compare visibility, position and light at the
four corners of each old tile. Repaint both footprints of changed faces,
including the expanded edge, translated by any simultaneous pan. The
[spike investigation](M013_SPIKES.md) covers exact integer interpolation
and comparisons with fresh redraws.

M013 keeps a second indexed layer for the roads and stones. The terrain
cache invalidates this layer on camera, grading or exploration changes.
At a fixed view, compare every visible road byte, mountain texture choice,
border mask and relevant owner, plus the national art, terrain set and
color of the roster. A difference redraws the layer in tile order.
This covers draft edits and road promotions without relying on a change
to the network graph. In a live session a second frame at the same tick
can reuse the complete object layer and cues if the camera and tile
overlays still agree. A moving military arrival also requires the same
substep. The host replaces the renderer on load. Independent snapshots
use `draw_play` for fresh object draws. Selection, windows, the hand and
palette expansion remain live on every frame. [Cargo](M013_DONKEYS.md)
and [stones](M013_BORDERS.md) use the original indexed runs.

When military origins change, a temporary cell per map node holds
influence, visit sequence, border and edge bits. The queue drains once
per post in stable radius order. Sort and deduplicate only affected
nodes, including old influence disks and outstanding claims. Publish
the usual ordered overlays, then prune infrastructure in player order.
The temporary grid never enters a checkpoint or a save.

### Deterministic time, commands and randomness

1. The host samples monotonic elapsed time and adds it to the pacer. Each 125 ms yields one step. Drain batches of up to eight steps per redraw until caught up or a completed step reaches the 6 ms host budget. Return unused steps from the batch immediately. Retain all whole-step debt and the fractional remainder. Headless runs count steps directly. Host time never enters the state transition.
2. Maintain a long-lived logical tick separately from the Gold scheduling phase. Advance the latter before due work. Reproduce observable work order and test boundary coincidences, including the 11,520-frame cycle. Keep the original poll arithmetic as a reference test only.
3. Order input by (target tick, sequence), reject duplicates deterministically and record the applied order. Order simultaneous actions by subsystem phase then stable entity/order sequence informed by traces. Use integer quantities, explicit rounding, checked boundaries and reproducible tie-breaks. No dependency on hash iteration, elapsed CPU time or host scheduling.
4. Initialize the gameplay stream from an explicit seed. Only simulation decisions may draw from it. Cosmetic animation is currently a pure function of phase, object and map data. If a later effect needs randomness, derive its independent stream from its own seed. An animation script operation that changes the world is a scheduled gameplay action. A redraw never triggers a production step.
5. Compare canonical state across redraw counts and command chunk sizes. Repeat through save/reload boundaries. Cross-host comparisons remain future work. Include gameplay generator state, pending orders, phase and entity allocation state. Exclude presentation, metrics and reconstructible caches. Any cache influencing future choices must retain deterministic semantics across rebuilds.

### Replay contract

`Replay::schedule` accepts strictly future ticks, starting at 1. Sequence numbers are unsigned and unique per tick. The ordered map rejects duplicate keys without replacing accepted input. Treat any rejection as an invalid fixture. The simulation increments its clock and phase, then drains only the commands due at that tick, in increasing sequence. Each step returns stamped inputs and outcomes. Callers decide how much trace to retain. The host can render zero or more frames between steps.

`Build` applies an edit to the current network. `BeginLand` resolves its starting flag by node. `Route` reports the next flag and total cost using the live load in HQ mode and the default load otherwise. Site and road probes observe earlier edits in sequence and are read-only. `DrawForTest` is explicit instrumentation to compare the exact order and value of seeded gameplay draws. The viewer never issues it. The order of future gameplay actions relative to actor phases still needs evidence.

A checkpoint retains the full simulation value, including both generator words and feedback, the ordered pending commands and immutable query inputs. Equality compares typed values directly, including world dimensions, input planes, site marks, owner IDs, rules and fixture flags. Shared world references avoid rescanning identical inputs. Separate worlds are compared only at requested checkpoints. Exclude stored lighting, sight, editor figure hints, recomputable site results, scratch, camera, host accumulator, host metrics and history. Compare the returned trace separately. These checkpoints borrow immutable inputs. The disk adapter separately records their fingerprints. Checkpoints also clone the complete topology, IDs and counters, revision, cleared nodes and any unfinished draft. That work runs only when a caller asks for a checkpoint. The camera, route selection and unsubmitted keyboard events belong to the host.

### Native persistence and playback

The [native formats and validation contract](NATIVE_SAVES.md) distinguish the
immutable installed world, serialized simulation and transient desktop. At
a tick boundary capture logical state, including unfinished drafts and future
stamped orders. Never serialize host gestures. Defer a new player input if
an existing order owns sequence zero on that tick. The file window owns input.
An explicit pause, campaign diary or defeat stops the clock. After each completed tick the host checks the
autosave counter. When due it takes the same validated snapshot as a
manual save. It never submits an order, changes a draft or consumes gameplay
randomness. The ten manual slots and separate autosave have optional
per-file metadata for numbering and interval selection.
See [Gold file windows](GOLD_SAVE_INTERFACE.md).
Successful loading discards old input and time debt, resets rendering
caches and preserves the current speed and pause preference. Every other outcome retains the live
settlement. A fresh process starts at 1×.

### M009 campaign sessions

`Replay::mission` loads a bounded, typed mission graph and prepares all HQs
before creating network views. The player's original logistics API remains
the desktop entry point. Each opponent owns a topology, inventories, workers,
production queues and a planner. Keep road and worker IDs local to a player.
`Campaign` holds the shared political and exploration state, combatants,
expedition manifests, diary, event subscriptions and completion result.
The immutable mission definition is rebound on load. The [save format](NATIVE_SAVES.md)
retains v1 and v2 for older settlement and campaign state. A pending
`RoadTo` can require v3. New player settings and active field work use v4. Pending flag requests require v5.

Advance player commands, player economy, rival economies in player order,
field journeys, military, maritime work, border publication and finally events.
The simulation supplies the single gameplay RNG. Never let the camera,
audio renderer, unlock profile or choice of speed determine those rolls.
Strength propagation runs on origin changes. Keep the two concepts of land
ownership and explored nodes separate. Surveyors, ships and soldiers have
physical positions and ordered steps. Each staffed garrison has a worker
assigned to its workplace. Any stationed rank can occupy that slot.
Campaign and standalone posts share the extra rank and reinforcement model.

At a diary boundary the host returns outstanding ticks to the accumulator
and stops adding elapsed time. Continue is a command on the next tick.
The host records victory outside the installation and selects installed
effects on input, visible poses and campaign transitions. `--silent` and headless simulation
need no audio device. The [M009 source map](M009_CAMPAIGN.md) describes the
first campaign build. See [the shared world](#m013--one-physical-map-across-settlements)
and [follow-up attacks](M013_FOLLOW_UP_ATTACKS.md) for later changes to
resource ownership, capture and combat orders.

### Campaign rules and computer strategy

**Permanent M016 principle.** The scenario owns the starting conditions,
scripted actions, event timing, permissions, directed alliances and site
restrictions. The independent native AI chooses how to use the legal
opportunities. It may improve production, logistics, infrastructure,
military preparation and expansion. Tune competitive play in Free Play.
Retain the campaign's uneven starts, directed protections, progression
and leader pacing. Never add artificial delays, free resources or
compensating handicaps to reproduce a particular outcome.

Enforce each restriction at the shared simulation operation that commits
the action. Previews and speculative searches use the same test. A new
planner, fallback, cached candidate or restored order must pass it again.
Keep authored starting orders separate from autonomous work. Free Play
inherits only the rules its own scenario supplies.

For [computer barriers](CAMPAIGN_BARRIERS.md), the Gold reader resolves
the active records. Once each rival's starting buildings are in place,
its economy shares that immutable slice. The home economy has none.
`Logistics::check_site_rules` checks the canonical military building
node on both `plan_site` and `found_site`. The [construction planner](#m0162--construction-and-expansion)
uses wrapped resource searches and estimates non-wrapping territorial spread. Rebind the
slice from the validated scenario on load, without serializing a second
copy or retroactively removing earlier buildings.

### M010 startup and session lifetime

A bare invocation enters `startup::run`. Explicit CLI modes and a standalone
map bypass the launcher. `render::Startup` owns the 640 × 480 menu, button
rectangles, pressed control, World selection, map browser and load dialog.
The typed `StartAction` carries a selected chapter, map and stock, or a
save request. No replay, host clock or gameplay RNG exists on these pages.
The desktop paints installed page indices into a dedicated 640 × 480
surface, then converts it through each picture's DAC palette. The [screen guide](M010_STARTUP.md) records
the filter, resource and event evidence.

Both entry paths feed `main::session` with `startup::Session`. The catalog
reads bounded headers. Launch reopens the selected file and validates the
map, chapter, HQ and optional native snapshot. The loading illustration
uses a host counter. A failed launch leaves the caller on the same page
and reports details on stderr. A successful launch drains held menu input
and retains the same X11 window, keyboard callback and placement. The
session starts with cleared press events, a fresh camera, pacer and clock.
The [display host](DISPLAY_VERIFICATION.md) owns the following boundaries.

* `render::Resolution` fixes the logical extent for each scene. The
  terrain cache and indexed drawing surfaces own their pitch. Camera
  projection and picking use the same center, even after jumping to an
  entrance or ship. The interface positions and clamps windows in that
  space. The classic masks come from the installed archive. Wide masks
  repeat straight sections once during initialization.
* `display::Viewport` is the physical-to-logical mapping shared by minifb
  and raw X11. `Presenter` samples the final RGB image with the same rule.
  Black bars have no input targets. A captured right drag may continue
  through them. Warps aim at the center of the target pixel.
* `display::output` selects the final transfer once per window. On X11
  with DRI3 it first tries the small `host/gl` adapter. This isolates the
  dynamic EGL 1.5 and desktop GL 3.3 calls from safe engine code. The
  adapter matches the X11 visual, rejects known software drivers in
  automatic mode and keeps one context, program and texture. Live play
  sends the composited indices including the hand as tightly packed R8,
  plus the rotated 256-color palette. The shader selects the exact source
  pixel at each destination center, then looks up its RGB. Menus and
  debug overlays use the same mapping with an RGB upload. Changing
  logical size or format reallocates the texture. Window resizing only
  changes the viewport. If GL fails, expand the same frame on the CPU
  without resampling the pointer or drawing twice. No graphics state
  enters a save.
* The CPU path checks the client visual and MIT-SHM
  support. A compatible local server can read an anonymous file descriptor
  containing the complete 32-bit RGB surface. The host compares **final**
  logical RGB rows after palette cycling and cursor drawing. Only changed
  rows need scaling and writing. A changed viewport resets storage including
  the bars. A checked request for the entire image fences reuse and handles
  exposures. Fall back to the existing minifb path on any setup or upload
  error. See the [timing and memory measurements](M013_PERFORMANCE.md).
* `display::wm` leaves desktop mode selection and placement to the window
  manager. Resize and fullscreen only change the final presentation.
  The window, geometry, display settings and pointer are absent from
  simulation, replay and save data.

`Exit::Back` and `Exit::Won` return after the game session has dropped.
The host refreshes native progress. A victory can show its own page before
the main menu. `Startup::progress` combines the two Roman opening choices
with the recorded ten-bit `roman.progress` mask for hit testing, drawing
and keyboard focus. The suggestion and CLI `continue` use the highest
recorded chapter, defaulting to I. The base choices never imply a win.
World selection uses its own nine-bit profile and completion markers.

Only a victory writes progress. Merge the winning chapter and the
mission's successors into the existing unlock mask. Set just the winning
chapter in the separate `roman.completed` or `world.completed` mask.
Absent win history is unknown and receives no inferred credit. Validate
both masks before replacing either. Each six-byte S2P1 file is written
atomically. An interruption between writes can leave a new unlock without
a completion record. The launcher reports unreadable progress and uses
the opening choices. No profile writes occur on selection, save or load
of an unfinished mission. Loading an older game cannot roll back unlocks.
The simulation, replay and save formats are unchanged. DOS saves and
progress are never updated.

### M011 options and playback

One host-owned audio session spans startup, gameplay and return to menu.
The in-game window stack draws installed resources and emits host requests
for files, playback and exit. Volume, resolution and instrument preferences
belong to XDG configuration. The launcher and settlement share this state.
The save codec, replay commands and 8 Hz simulation remain unchanged.

`audio::xmi` bounds external data and produces intervals.
`audio::clock` turns these into frame spans, durations and events.
`backend` selects `opl` or `fluid`. `mixer` combines music and cached PCM.
`output` owns SDL and its callback. The device requests samples independently
of rendering. A fixed mask and compact settings word transfer host events.
The binary isolates unsafe audio calls in the SDL2 and FluidSynth ABI
adapters. A separate host crate isolates optional EGL and GL calls. The
engine library forbids unsafe code. No device handle, asset path, sample clock
or effects RNG enters canonical state. Explicit bank reload builds the
replacement before locking, then releases the previous synth after unlocking.

The [audio guide](M011_AUDIO.md) lists resource formats and failure modes.
For M018–M021, the sequence and timbre loaders are possible consumers of
namespaced presentation resources. Keep playback preferences host-local.
No registry, manifest runtime, gameplay callback or mod dependency is added.

### M012 player interaction

The [control guide](M012_PLAYER_INTERACTION.md) describes the playable
surface. These boundaries apply equally to startup, free play and campaigns.

* **Construction windows.** An unfinished order displays the full building
  and caption, including on hover. The [DOS comparison](M012_CONSTRUCTION_WINDOWS.md)
  distinguishes map stages from the window. Completion closes the order
  and discards any captured button. The player can reopen the building.
* **Window ownership.** [The shared desktop](#concurrent-windows) orders
  building inspections, the transient action window and settings together.
* **Intent and execution.** Context, settings and paint share the hit
  rectangles in `src/render/interface/`. Selection, hover, attack count,
  ship index, warehouse edit mode and the demolition question are local.
  Release produces a typed intent. `Replay::step` applies it by tick and
  sequence, rechecking ownership, target, staffing and capacity as
  applicable. `Command::Manage` covers persistent settings,
  `Command::Demolish` identifies the site and gate, and campaign orders
  include survey, scouting, sorties and ship selection. A refused flag
  removal after confirmed building demolition reports the remaining flag.
  No cursor or sound callback owns a gameplay state transition.
* **Economy.** `logistics/management.rs` holds transport order, stopped
  workplaces, coin restrictions, storage policy, military settings and
  reserves. Allocation checks unreserved stock. Exports enter the normal
  transport system. A stopped batch can finish if already paid. An
  evacuation retires the building indexes, footprints, demand and intake
  claims. Account for burned goods explicitly. Keep moving cargo in its
  current slot or hands. [Recovery](M012_RECOVERY.md) uses existing worker
  IDs, steps, receiving gates and a bounded leg of a wrapped rescue path.
  An unresolved journey can retry. A carrier can rejoin a rebuilt road.
* **Dispatch.** A flag click names a job and a stable flag ID. The
  [order phase](M012_DISPATCH_EVIDENCE.md) runs after movement every 16
  frames. Rotate first access among the request classes as described
  [below](#warehouse-departures). Each ready depot has its own outbound
  worker. A busy selected source keeps the request for a future pulse.
  Route cost and stable IDs determine the source. Never debit workers or
  equipment at click time. The v5 queue carries no stock reservation.
  Explicit exports have a separate schedule under D77. Pending
  goods, occupied slots and inbound footsteps are distinct from personnel
  scheduling. The door image cannot grant or deny an order.
* **Routing and movement.** Keep road assignment and weighted network
  routing separate from a worker's terrain route, step interpolation and
  the simulation schedule. Test topology edits, stranded work and
  unnecessary detours with deterministic traces and profile representative
  economies. Preserve one human per staffed land segment. See the
  [road use investigation](M012_ROAD_USAGE.md) for the separate donkey role.
* **Field work.** Both modes dispatch through `campaign/field.rs`. The
  worker owns movement. Its expedition record owns the requested flag,
  phase and remaining attempt count. Targets are reserved locally and
  validated again before use. Signs have a row-based expiry. The actual
  resource is sampled at work completion. In `territory.rs` a permanent
  explored set gates terrain, live activity, audio and player targeting.
  First contact is checked on reveal and when ownership changes on an
  explored node. Free Play can expose the whole map without filling that
  set. Scout movement can reveal terrain. Painting the scout cannot.
* **Military.** A resident, extra ranks and inbound journeys are distinct.
  Campaign and standalone garrisons use the same `Posts` code. A standalone
  settlement uses interior occupation. Check demand on an occupation
  change and at the regular reinforcement phase. Dispatch from reachable stores. A lost
  connection or removed post can put a marching soldier into recovery.
  Each target has at most one active field defender. The alarm decision
  belongs to the attacker. If a faster soldier reaches the gate first,
  preserve the original attacker's decision until that soldier leads again.
  Expedition ships share the [maritime scheduler](#maritime-simulation) with freight.
* **Persistence.** The host calls `Replay::initialize_reserve` on new
  settlements. Headless comparisons to a new host session must do likewise.
  A restored save supplies its own values. The
  [v5 extension](NATIVE_SAVES.md#pending-specialist-requests-v5) preserves
  accepted specialist requests before departure. The [v4 extension](NATIVE_SAVES.md#player-interaction-extension-v4)
  keeps transient UI, rendered poses and pointer capture outside the file.
  Rebind scripts on load and use the saved exploration immediately.
* **Costs.** Long rescue searches are triggered by interruption or a retry
  opportunity. Searches for signs and scout goals start on phase changes.
  Ownership changes revisit the affected influence disks. A large
  simultaneous evacuation can repeat overland searches. Compass orders
  scan the map for port sites on demand. The [stress results](M012_VERIFICATION.md)
  measure ordinary economics separately from these costs.

## M013 · Vanilla integration in progress

The [verification record](M013_VERIFICATION.md) tracks acceptance. The
following paths are implemented. See also the [M014 changes](#m014--pathfinding-movement-and-logistics-optimization).

* **Road use.** `roads/usage.rs` holds a sparse, ordered set of positive
  ages, permanent improvements and upgraded flag IDs per topology. The
  routing load in `roads/routing.rs` still prices a search. It neither
  measures road age nor counts cargo. A staffed normal segment accrues one
  use for a new walking leg or an ordinary pickup. Promotions apply before
  decay on the same tick. Derive a grade-2 edge during surface composition.
  A split inherits grade and age on each child. Removing a road retires its
  counters while surviving flags keep their appearance.
* **Staffing.** `logistics/pack.rs` tracks a second assignment by road ID.
  A missing assignment on a staffed upgraded road represents demand.
  At an orders pulse, search for a reachable stocked store from the first
  endpoint, debit one donkey and send a physical recruit. The human slot
  and helper statistics remain independent. Both use the same pickup,
  exchange, reservation, walking and recovery paths. One load can have only
  one claimant. A removed segment releases the assignments, retaining
  existing workers and their loads. Validate both directions on restore.
* **Living scenery.** `logistics/wildlife.rs` updates stable actor IDs in
  order. The spatial species index is also used by hunters. A claim pins
  one huntable ID. Steps, rests, population changes and weighted choices
  belong to the simulation. Rendering looks up direction, progress and
  walking phase without drawing random values. The human settlement owns
  the moving population. Rival hunting remains a separate limitation.
* **Startup.** [Roman map starts](ARCHAEOLOGY.md#roman-campaign-starts)
  take precedence over redundant scripted HQs. A missing map start can
  still come from the script. `Save::mission_base` selects the old script
  layout only for a matching roster. Reconstruct the base from installed
  records before applying ordinary validation.
* **Campaign.** Each rival borrows the same sparse resource changes for
  its economic turn. Mine and fish depletion is visible to the next side.
  Roads and buildings remain per settlement. Reinforcements check their
  own road and territory before stepping. Disruption sends the rank back
  from its current location. Ships stay underway through the final movement
  countdown. The destination node alone cannot authorize disembarkation.
* **Presentation.** Load the four national building lists and anchors from
  the installation. Use the Roman mission cast for opponent buildings
  and flags. Pair mill sail and shadow frames, shade smoke through the
  palette, attach cargo to the walking donkey and draw ships and wildlife
  using remaining step distance with signed height correction. None of
  these views participates in a checkpoint.
* **Persistence.** The [v6 envelope](NATIVE_SAVES.md#traffic-and-wildlife-v6)
  binds use records, pack assignments and animal motion to their owners.
  Replay compares actual pending work and game RNG at tick boundaries.

#### M013 post-display corrections

* **Soldiers.** A garrison journey exposes a read-only motion sample.
  The renderer groups all arrivals at a node in dispatch order and
  projects each from its own incoming edge using worker door and grade
  arithmetic. Combat delays never pass through this calculation. The
  shared 8 Hz simulation owns the arrival time.
* **Destruction.** Removal retires the building and settles its economy
  once. A completed building leaves a static map object. The existing
  sparse decay queue carries the next row visit across checkpoints.
  Site, road and helper queries read the same object. Capture retains
  the post and tests previously exposed workplaces when land changes.
  The campaign mirrors remains at otherwise unoccupied nodes. Dynamic
  flames, smoke and sound require explored ground. Pausing or redrawing cannot
  change the countdown.
* **Stop sign.** Read the same management predicate used to admit orders.
  Installed national building offsets place map sprite 46. There is no
  second persistent display toggle.

### Warehouse departures

On each 16-frame orders pass, `Logistics::orders` derives a preferred
class from the saved simulation tick. Each turn covers two passes because
a single worker normally occupies the exit through the following pass.
The seven turns give roads two opportunities and workplaces, freight,
donkeys, field workers and return collection one each. The two road
turns support sites that depend on new carriers. The other classes still
run once in their usual order at unused gates. No class can hold an empty
turn for future use. See [measurements and trade-offs](M013_DISPATCH.md).

Vacancies include first occupation, leveling, construction and production.
Construction demand joins the existing freight queue even during a busy
door phase. Merge board and stone demand by flag ID and prefer boards
within a site. Keep a reachable outstanding construction reservation in
the queue. Actual shipment needs the source, a free exit, flag space and
a freight route. The order pass leaves the ware ID and destination intake
claim intact while waiting. The freight turn inspects the existing FIFO
once, preserving relative order among deferred shipments. The first
successful launch at a store occupies its exit. Other stores can still
launch on this turn.

### Freight recovery

A physical ware owns either a slot or a carrier. Its recipient owns a
separate inbound unit unless it is an open store. A waiting pickup links
the ware and worker in both directions. On an invalid order, release
that link and the consumer unit, update indexed demand and retain the
physical record. Preserve the slot's age for transport priorities.
An undeparted reservation instead releases availability in its source
inventory. A diagnostic delivery to an explicit flag retains that goal.

`Logistics::route_at_flag` handles both edit-time routing and successful
deposits, including full-flag exchanges. Removal recalls the deleted
next leg. Splitting recomputes the hop. Carriers in motion use their
actual deposit flag. A blocked deposit cannot allocate a ninth slot.
If the destination has been demolished, the moving load is already
unassigned. Outbound porters with interrupted orders use the existing
evacuation state to avoid recreating an obsolete reservation.

The 80-frame dispatch phase visits the ordered set of unassigned IDs,
skips moving cargo and shares failed searches by flag and material for
that pass. Each success updates inbound counts before the next search.
Eligible local and remote recipients compete in `Network::customer`.
A same-flag store uses its existing porter. Other local consumption
removes the slot and adjusts waiting cost before receipt. Recovery
adds no per-tick route scan, timer, random draw or host dependency.
See [Roman III](M013_FREIGHT.md) and [save recovery](NATIVE_SAVES.md#management-and-productivity-v7).

### Garrison management

`Works::register_garrison` registers the flag and blocks new coin orders
when a post finishes construction or changes hands. This applies to every
owner. Building supplies can flow until completion and captured stock
stays inside. The Academy uses its own enrollment and production controls.
Restoring an existing post preserves the saved switch.

`Replay::step` samples the three occupation percentages once before
the first relevant military command or reset. After the tick's ordered
commands and normal logistics work, `occupation_changed` compares the
final percentages. Opposite presses that cancel in the same tick create
no journeys. A strength change alone affects subsequent choices without
swapping stationed soldiers. A regular review on frame 12 modulo 16
already covers every band, so it replaces the extra pass on that tick.
There is no per-tick dirty queue or new save field.

On a change, classify the player's staffed garrisons in flag ID order
against opposing HQs and military posts on the same continent. Use
wrapped distance and current capture ownership. Only changed bands
require an adjustment. Local play uses the interior band. Count journeys
by destination once. Departures leave the roster on commitment and
become available in the store only on arrival. A stopped or disconnected
store cannot take a withdrawal. The regular review retries blocked work.

`Logistics::stationed` counts five ranks across the workplace worker
and arrived reinforcements. Display, defense and withdrawal can query
the same population without reordering it. When a numbered resident
leaves for home, the returning worker keeps that ID. A reinforcement
already inside can take over the job without a new hire. Version 6
represents extras as ranks, so they acquire a worker ID when needed.
Ties consume an extra first. Field combat still has rank-based journeys.

Process deficits by fewest soldiers committed, then flag ID. The normal
hiring search, stock and physical exits constrain dispatch. A soldier
crossing the store doorstep still occupies that exit on a second press.
Before ordinary orders or explicit transfers, derive occupied exits from
the current side's reinforcement journeys. A southeast step from a depot
uses the gate through its final movement tick. The temporary flag set is
cleared in the same economy pass and omitted from saves. Entry needs no
such check. Promotion retains its separate clock.
One busy exit cannot prevent withdrawals elsewhere. For evidence and
differences from Gold's order cycle see [D69 and D70](DEVIATIONS.md)
and the [M013 measurements](M013_VERIFICATION.md#military-occupation-and-selection).

### Building information and depot commands

The local interface holds separate name and status bits, the map return
position and a per-inspection stock mode and select-all switch. No bit
travels in a replay. The visible-node pass calls
`src/render/interface/paint/labels.rs` with the same projected position,
ownership and exploration data as the building. It uses the installed
font and indexed surface before scaling. The sampler runs even with no
renderer. Each settlement maintains its own history for newly staffed
workplaces. See [the v7 extension](NATIVE_SAVES.md#management-and-productivity-v7).

Stock cells submit a single `Manage::Storage` on press. The captured
release cannot issue a second order. The page button records an explicit
boolean on release. This prevents a different page, mode or intervening
order from changing its interpretation. The original `StoragePage`
variant remains readable for already scheduled commands. The simulation
owns both policy masks and validates the store again on execution.

Goods-only exports retain the 48-frame pass. With personnel export enabled,
check the door every four frames. Use profession order, alternating with
reachable freight when both categories are ready. Keep a pending freight
turn until a porter leaves. A missing or blocked category cannot consume
an otherwise usable departure. Recruitment and porter orders retain their
16-frame phase. Goods use ordinary reservations, gate and flag capacity. A walking transfer uses the existing return and admission
rules. The reserve is separate. Refused output can occupy one of the
eight flag slots. An ordered set of its ware IDs allows the 80-frame
transport pass to retry physical, unaddressed loads without scanning
every flag. Failed flag/material searches are shared within that pass.
A successful assignment updates inbound demand before considering the
next load. Rebuild the ID set from the authoritative records on load.

### Economic history, notices and unscripted sessions

`Replay::step` samples [settlement history](M013_HISTORY.md) after the
economic work for the tick. Production increments counters at the producer.
The 180-tick sample consumes the partial counters. Coarser samples reuse
the previous scale and share one census for the general values. No chart
owns a timer. The stock and building reports share a desktop cache keyed
by completed tick. Loading replaces that desktop even at an equal tick.
At rest, a graph reads at most 40 rows per displayed series. Sampling
and displaying totals visit settlement records without walking every
terrain node.

`Logistics` owns the human player's [mailbox](M013_MAIL.md). Producers
submit facts with stable positions and picture identifiers. A letter
survives demolition. The desktop holds the filter and selected serial.
Read and delete are ordered inputs. The host tracks unsaved ticks after
the autosave check. A due reminder enters the next tick as a command
using a sequence distinct from placement and diary inputs. A successful
slot write publishes the same removal of save notices and queued reminders
in memory and on disk. Checkpoints, backups and failed writes retain them.
The mixer
tracks the last heard serial independently and resets on restore.
UI activity never changes production rates, battle decisions or game RNG.

`FreeConfig` separates [single-player setup](M013_FREE_PLAY.md) from
campaign progression. `assets/free.rs` validates the installed map,
leaders and computer profiles and creates the roster. A dedicated seeded
shuffle fixes starts before the first tick. The campaign engine shares
its independent economies, ownership, vision, warfare and fleet handling
with these sessions. Chapter events, diaries and unlocks stay out of this
branch. Leader settings are rebound from fingerprinted data on restore.
See [v8](NATIVE_SAVES.md#statistics-post-and-free-play-v8) for persisted
records and checks.

**Secondary engineering comparison.** The [Widelands assessment](M013_HISTORY.md#widelands-engineering-comparison)
covers sampling commands, event counters, timed message deduplication,
economy request generations and bounded AI turns. A shared census is
useful when multiple reports are due. A whole-map sweep, unbounded
series and generic timeout-based suppression would either cost more or
merge independent Gold events. Reconsider scheduling changes only with
tick profiles and equivalent replay results. No external code, timing
policy, art or balance data has been imported.

### M014 · Pathfinding, movement and logistics optimization

**Roads.** The authoritative topology still owns IDs, geometry, exits,
occupancy and revision. A lazy index maps live flag IDs to dense slots,
retains holes for reuse and stores up to six directed edges per vertex.
It starts cold after deserialization or cloning and is excluded from
equality, checkpoints and save bytes. Insert, split, unlink and deletion
update incident adjacency. A land edge change invalidates both land and
mixed connectivity. Water changes invalidate mixed connectivity alone.
The next query for those labels floods the graph once. Adding an isolated
flag only needs a singleton label. A disconnected pair returns without a
frontier. Connectivity is necessary but the live cost and range still
decide reachability.

**Search.** Each query borrows independent reusable scratch on the calling
thread. Nested scorers cannot disturb the outer heap. A generation marks
visited slots, with a full clear on wrap. Heap order is cost then the same
recycled discovery slot as M003. A strict improvement keeps its slot,
and a stale heap record can neither score nor release that slot. The
predecessor includes the actual road, including for parallel roads.
Staffed freight queries read the first leg and cost when the sender is
settled in the reverse scan. Later legs will be chosen against live
loads at the next flag. Walkers and public route queries can still request
the full chain.
One reverse scan tests eligible suppliers and finishes the winning cost
band for the lowest persistent flag ID. The busy-door check still follows
selection. The producer's forward search, its ten-customer limit and
priority function remain separate. No saved route cache can hide a change
to traffic, ownership, a shortcut or reservation.

**Individual movement.** Outdoor searches reuse a FIFO and a dense array
of incoming directions, reconstructed through wrapped neighbours. Each
search clears the active area. Passability uses the same occupancy and
terrain rules without the separate checks for placing construction.
This does not change automatic road construction or its RNG. See the
[engineering comparison](M014_WIDELANDS_COMPARISON.md) for the cost model.

**Outdoor worker paths.** Once starting depots are in place, the world
labels connected regions of potentially passable terrain. The six wrapped
neighbors and the terrain exclusion predicate are shared with normal
movement. Objects, footprints, flags and ownership do not split these
regions. A single-target walk can reject an approach in another region
before exploring the worker's entire shore. Unknown or excluded starts
use the existing search. The check uses neighbors of the target because
a fisher can finish beside a closed water tile. The search checks every
intermediate step. Direct and zero-step walks remain legal. Multi-target
rescues use the original traversal. Scouts and geologists must enter the
target, so they check the target itself before including it in the set of
pending survey goals. Military and naval travel retain their own edge and
occupancy policies. A growth query skips house sizing. A hunter can prove
there is no prey from the current sparse species index. An inconclusive
probe falls through to the complete ring. See the [audit](M015_5_PATHFINDING_AUDIT.md).

All settlements share the derived labels. Editing either triangle plane
clears the index. Queries with a different ground table bypass it. It costs
four bytes per node plus the ground table, with a temporary stack at setup.
Neither labels nor stack enter commands, checkpoints or save data.

**Freight.** Before an edit, capture the affected road IDs from the
flag's exits or the road being cut or split. Process actual retirements in
ID order and keep the existing wider next-hop check for new shortcuts.
An empty, uncommitted carrier skips the road lookup between its service
turns. Moving actors, pickup owners and loaded actors keep their existing
order. A returning worker blocked by eight occupied home slots can walk
a connected path to a free flag while retaining the same load. See the
[scope and retry rules](DEVIATIONS.md#m014--display-sampling-and-recovery).

**Display.** The host accumulator supplies a fraction from 0 to 15.
A visible civilian step can invalidate the frame when that fraction
changes. Interpolate the projected pixel offsets of the current debit
and the next one clamped at arrival. Apply the door correction and
separate signed height shift before sampling. The same anchor feeds
body, shadow and pose-relative load. Animation, arrival, turns and
transfers remain tick events. Pausing holds the fraction. Loading starts
from a fresh host clock. Military and ship paths keep their existing
sampling conventions. There is no actor history in the renderer.

**Repeated samples.** A live renderer belongs to one replay. A tick,
camera or map-overlay change rebuilds its list of occupied projected
tiles, including duplicate views across a seam. Between samples of that
scene, restore the indexed ground and redraw those tiles in their original
order. Mark a tile whenever its branch can draw or emit a cue, even if a
sprite happens to be clipped. Labels belong to building tiles. Repaint
the desktop and apply the current palette on every sample. When discovery
or grading changes, bound the old and new projected footprints separately
within horizontal strips. Replay intersecting faces in each strip. Within each triangle, advance
the signed texture and light numerators by a constant per-pixel delta.
Normalize at the original coverage test to avoid cumulative rounding.

**Occupation.** When origins change, a scratch bit mask collects the
union of claims and affected disks in x-major `Node` order. The existing
row-major flood field also holds previous overlay values. Absence falls
back to the imported planes. Explicit owner 7 and false border entries
override them. Compare interior loss only after marking both ends of all
edges. Publish the sparse overlays before removing exposed buildings and
pruning roads. Neither scratch representation survives the operation.

**Outdoor work.** A worker can start on a closed node and finish on a
closed target. For a fixed target, check its six wrapped neighbors
before starting the queue. At least one must be the start or permit
passage, unless the worker is already at the target. Recheck against
the live topology on every attempt. Keep the original breadth-first
walk, direction order and step bound for all remaining cases. Rescue
searches with several possible destinations still use the full queue.

See the [pacing investigation](M014_PACING.md),
[frame cost follow-up](M014_FRAME_COSTS.md) and
[verification record](M014_VERIFICATION.md) for measured costs
and unresolved checks. [M015](M015_CATAPULTS.md) covers siege mechanics.
[M016](MILESTONES.md#ai-stages-and-review-gates) covers computer strategy.

## Future extensions

For both terrain orientations the visual adapter resolves raw map
material within the selected biome. A shared substrate participates in
edge blending. Its optional detail layer stays on the authored triangle.

[M017.1b](M017_1_VISUAL_ARCHITECTURE.md) adds an optional premultiplied
RGBA plane for independently compiled six-level terrain and sprite art. Gold retains the original byte surfaces
and cycling palette. A validated, immutable pack belongs to the host.
Only the graphics adapter sees the selected roles. New renderers start
with empty caches and use the same pack after a save load. Native
fingerprints and command streams exclude the profile.

[M017.2](M017_2_GREENLAND.md) adds opt-in runtime resource inspection
and reproducible inventory exports. The [coverage design](M017_1_VISUAL_ARCHITECTURE.md#m0172--land-transitions-and-resource-tracing)
keeps source identity attached to clipped draws and preserves the
existing terrain cache, UI and replay boundary.

The optional [M017 work](MILESTONES.md#visual-overhaul) is paused. The [M018–M021 proposal](MODDING_ARCHITECTURE.md) covers
general packages, gameplay extensions, maps and scenarios, then evaluation
of optional scripting. The cosmetic loader does not settle those formats.

## Scaling to large economies

Design scenarios for thousands of settlers, hundreds to thousands of buildings and extensive networks. M004 measures a single delivery. M005 adds ten linked workplaces with a simultaneous network cut and repair. The following are design constraints and candidates for later profiling.

- **Roads and flags.** Retain the monotonic handles. If storage is ever recycled, add generations to reject stale references. Maintain endpoint incidence and a reverse index of jobs using each segment. Distinguish topology changes from mutable load costs. An edit invalidates affected reachability and cached paths. Every cached next hop must match ownership, travel mode, graph revision and relevant congestion costs. If dependency coverage is uncertain, recompute. Validate against a simple reference search including equal-cost paths before optimizing.
- **Transport.** A ware occupies exactly one state, for example store, flag queue, carried or delivered. Track order, destination, next hop, carrier, reserved space and last progress tick. Make transfers atomic at legal handoff points. Preserve segment travel time, eight-slot flag capacity, owner priorities and land/water restrictions. Validate per-ware conservation against production and consumption events.
- **Settlers.** Model jobs and movement as explicit state machines keyed by stable IDs. Update active movers and due work. Inactive actors can subscribe to inventory/queue/route changes. Preserve logical polling times where visible. Use a spatial index for local queries. Keep player strategy separate from individual job behavior.
- **Buildings and resources.** Keep verified recipes, workforce requirements, stocks, reservations and work remaining explicit. Use a deterministic due queue for scheduled actions and dirty sets for changed dependencies. Preserve production ratios and the order in which simultaneous demands claim goods. Trace a simple chain before adding general policies.
- **Work control.** Prefer local invalidation, bounded-degree graph traversal, incremental route searches and event-driven wakeups over repeated map sweeps. Work budgets, if needed, are reproducible logical counts. Compare completed route costs and availability times with reference behavior. Benchmark first. Stay single-threaded until profiling shows a concrete bottleneck and tests demonstrate a deterministic alternative.
- **Saves.** Version the native schema whenever field or variant order changes. A future legacy reader may translate verified fields with explicit warnings about missing data. DOS pointer layouts, unknown unions, incomplete RNG state and record ceilings cannot dictate native storage. Never overwrite an original save.

### Logistics diagnostics

For each active order retain the last successful transition, next expected opportunity and current waiting reason. Observe transitions and targeted rechecks. Separate legitimate blocked states (full flag, missing material, staffing, carrier in flight) from topology loss and invalid references. Test reachability after edits and revalidate reservations on cancellation. Follow order → resource → supplier dependencies to report cycles, absent sources and impossible inputs. A long wait is a signal for inspection, not proof of a defect. Emit a reproducible trace of job, ware, node, tick and dependency chain. Only normal legal actions may move a ware. Never synthesize progress to satisfy a watchdog.

## Measurement plan

Record build, host, seed, scenario version, sizes, command stream and run length. Start from the release headless baseline. Current measurements cover clock bookkeeping, replay, CPU rendering, process RSS and uncached routing. The delivery and timber examples separately time individual ticks up to the first arrival and first newly harvested board in HQ. The economy example and linked mill grids now exercise sustained production and physical returns. Do not extrapolate bookkeeping cost to a settlement.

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

### Concurrent windows

`Interface` owns one local `Desktop`. The last entry in its `Vec<Pane>`
is in front. A pane contains either a contextual `Menu` or a settings
`Window`. Each retains its position, fold state, page and controls.
The action menu follows terrain selection. Opening a different building
creates a separate inspection. Settings retain their per-kind toggles
and last closed positions. Population is limited by the windows opened,
with no fixed slot budget for inspections.

* **Drawing.** Paint the map and panel, traverse the stack from back to
  front, then draw any campaign or file dialog and the original hand.
  Read ranks, wares, staff and policy from the current replay. An
  occupation setting requests a change. The garrison row shows the
  current stationed counts with generals first. Only the terrain action
  window owns a map selection mark. Inspections can coexist with it.
* **Picking.** Search the same clipped logical rectangles in reverse
  order, including blank areas. A left press raises its target and a
  pressed control keeps the gesture until release or cancellation.
  Only the exposed control can supply hover text. Each eligible information
  field reads that same control through the desktop hit test. Painting uses
  the receiver's text rectangle, font and tint and holds no global text after
  pointer exit. The military map flag reads the occupation classifier using
  opposing posts collected once per side per frame. See the [M013 playtest](M013_PLAYTESTING.md).
  A right press cancels pending
  controls and dismisses one hit window. Only uncovered terrain can
  start map scrolling. The title grip and frame positions are in
  logical pixels. The X11 viewport already converts host coordinates
  when a window resizes or fullscreen changes.
* **Lifetime.** Check each inspection against the current building at
  the node, its flag, type, completion record and campaign capture
  state. The HQ uses its depot flag. A site closes upon completion.
  Dropping a window drops any button it held. Consume a press aimed at a
  window that vanished on that sample. Validate again before asking to
  demolish from a flag. The simulation remains responsible for accepting
  the resulting command.
* **Dialogs.** Demolition and quit confirmations own the desktop while
  open. Save/load and campaign messages keep their dedicated input paths.
  Background inspections still expire as the simulation advances. A
  successful load replaces the desktop, retaining host audio settings.
  No focus, grip, hover, position or window state enters saves, gameplay
  randomness, replay or the fixed tick schedule.

See [the Gold handlers](ARCHAEOLOGY.md#desktop-and-window-management)
and [verification](M013_VERIFICATION.md#concurrent-windows).

## M013 · One physical map across settlements

Each economy owns its flag and road IDs. A land claim grants no right to
reuse another settlement's ID or to ignore its infrastructure. Campaign
occupancy synchronizes sparse projections of the other settlements'
building nodes, reserved vertices, entrances, road interiors and military
locations. Topology generations invalidate these projections. Rebuild
before subsequent computer decisions, after transfers and frontier
changes, and after restore. A foreign building takes precedence over
a local cleared-object record. The same Queries and site planning rules
serve helpers, menus, road drafts and simulation commands. Route searches
can enter only the local transport graph.

The [scenery projection](M013_ROAD_OCCUPANCY.md) includes explicit zero
overrides for cleared objects. Rebuild it from sparse settlement edits
on load and infrastructure changes. Between those changes, propagate only
the nodes touched by each economy, before the next economy runs. A new
writer retires the previous resource record so a later clear cannot
uncover an older tree. Growth and decay stay with their scheduled
objects. The viewport, minimap, road builder and site checks all read
`Queries::object`. The derived index and pending changes stay outside
the save format and road revision counter.

A surviving post moves between the real building, staffing and management
indexes. Retire the losing gate, interrupt its traffic and register a new
gate before exposing the post. Keep its original builder separately for
art and correspondence. The new settlement must construct a link before
it can supply the garrison. Burning and ruin state still use the destruction
path. A claim-only record from an older save is migration input.

A battle owns its journey and health. A single active pair at a target
owns a timed exchange. Use the first arrival at a gate and preserve
the order of the remaining column. Append a player's follow-up orders
to the same target's column so arrival checks see one contiguous group
even when the player alternates targets. Keep an active pair or called
interceptor bound to the same attacker. When two different approaches
block each other, retry the military route around occupied vertices
after 20 consecutive blocked checks. Persist those checks. The host
samples journeys and timed poses, interpolates a fraction of a tick
and resolves the national animation resources locally. The observation
window renders a clipped, independent camera. Neither the second view
nor display refresh generates simulation orders, draws gameplay randomness
or advances the fight. See [save boundaries](NATIVE_SAVES.md#combat-extension-v9)
and [verification](M013_CONQUEST.md).

Each human order rechecks the owner, opposing side, route and current
per-post quota. The quota leaves one soldier on duty before applying
range and percentage. A gate defender fills that place and cannot
march, train, intercept or withdraw during the duel. On a fatal hit
charge the recorded rank when present, even after a preference change
or a new arrival. Older saves
can have a different rank on the roster. In that case retain the existing
preference fallback.

[Field defense](FIELD_DEFENSE.md) resolves the defending side from the
battle. Use its own topology, actual garrison and management settings.
Search the target first and nearby rings in map order. Count only soldiers
inside for dispatch. A defender leaving a post is debited immediately.
Reserve the place through the encounter and walk back. The alarm owns
the soldier until a loss or handoff to a homebound journey. The latter
shares rendering and troop counts with reinforcements but walks over
land. Source loss detaches the commitment before ownership changes.
A detached survivor uses the same owner's ordinary field recovery.
See [save boundaries](NATIVE_SAVES.md#field-defense-v19).

After capture, check capacity at both ends of a follower's entry step.
The new owner may already have connected the road and dispatched a
replacement. Reserve its place and return excess marchers from the gate.
See the [follow-up order tests](M013_FOLLOW_UP_ATTACKS.md).

## M013 · Visible strength and the last depot

`Logistics::garrison_inside` reads the stationed resident and arrived
ranks once. A gate defender temporarily held on the native roster is
excluded during its outdoor poses. The field response is accounted for
separately. The map pass uses existing visibility, national building
art and current owner colour for each side. Rendering adds no order,
RNG draw, persistent count or simulation scan.

The first depot record retains player identity, economic totals and the
original map anchor after its physical building is gone. Use
`has_headquarters`, `depots`, `depot_at` and `controls_store` for live
destinations. An inactive HQ has zero stock, reserve and gate activity.
Loss of the last store ends replenishment. Each occupied post still
projects influence, even without roads. Collect the remaining sources,
rebuild claims, then remove newly exposed infrastructure. Only after that
pass can the loss of the last completed building retire a side. Evacuees
continue to advance. A live warehouse or harbor can receive personnel
and anchor the computer planner in place of the HQ. Roman event graphs,
World HQ checks and Free Play goals have separate completion conditions.

Capture removes the HQ entrance and its incident links. Ordinary demolition
can leave a valid independent junction. When losing a junction, discard
its routing wait count in the same operation as removing its cargo slots.
A snapshot must already satisfy the per-side load invariants when the
tick ends. See [save integrity](M013_SAVE_INTEGRITY.md).

`empty_store` accounts for resident stock once. Outstanding requests
are still part of that stock. Flag lots and carried loads have already
left it. Cancel their invalid destinations, release stale claims and
keep the physical lots for redirection. A porter token cannot add a
helper. A displaced worker without a load can enter `Duty::Homeless`.
Use the movement fraction, job and decision counter on that worker.
The main economy passes the shared search opportunity through the
ordered rivals. A successful search hands a path to ordinary walking
and door entry. The map owns a single fading object and a scheduled
row visit per death location. Rival deaths submit locations to the
primary map. Occupied locations stay unchanged.

See [save v10](NATIVE_SAVES.md#evacuation-extension-v10) and the
[M013 field checks](M013_RECONNAISSANCE.md).

## Maritime simulation

See [Gold rules and map evidence](M013_SEAFARING.md),
[shipbuilding](M013_SHIPYARD.md), [freight and the Widelands investigation](M013_MARITIME_LOGISTICS.md)
and [save compatibility](NATIVE_SAVES.md#maritime-extension-v11).

* A completed harbor is an ordinary depot with a protected road entrance.
  Site eligibility and creation share the same validation for an empty
  mixed entrance. A manually planted landing flag is a different object.
* A yard records the selected recipe and shore. Its employee owns a normal
  movement path and a single board during a trip. A hull is a world object.
  The campaign consumes the production and launch events before the tick
  ends. The ship index is stable and survives reassignment.
* A lazily built chart labels all-water components and indexes possible
  approaches to marked sites. It depends only on immutable terrain. The
  component filter precedes route search. Vessel movement consumes the
  ordered route one edge at a time. Interpolation, the camera, name
  lookup, register page and chart initialization are outside replay state.
* A preparation belongs to its port, separate from a ship assignment.
  A completed expedition owns one fixed manifest through exploration,
  refused landfall and recall. Founding creates the normal construction
  site on a trial topology and transfers ownership of its resources only
  after validation succeeds.
* Before land movement, project valid automatic workplace shipments from
  inland bookings, waiting dock cargo and holds. Manual and scheduled
  deliveries to a port have no workplace claim. On discharge, use the
  same automatic cargo ID for an eligible onward road reservation.
  Uncommitted imports wake ordinary demand as soon as they enter stock.
  A scheduled pickup checks expedition commitments and connected local
  production needs at the dock as well as during inland procurement.
* The harbor phase consumes actual receipts from ordinary road movement.
  On the 100-frame pulse, match remaining local needs to eligible sources,
  respect existing claims and rank by waiting age and priority. Cache
  land-leg costs for this allocation only. Dispatch on the pulse and
  arrival, preserving ready expedition capacity. The current scheduler
  plans a single crossing with ordinary roads on either end. A staged
  order, loaded ship and delivered item have distinct custody. Shipment
  IDs let a cut or demolition retire just the affected claim.
* The normal evacuation and road recovery systems own shore losses and
  recalled inland loads. The fleet owns cargo at sea, including a manifest
  waiting for any usable friendly dock. Revalidate claims if territorial
  changes cut roads after the harbor phase. No transient receipts, yard
  events, chart or pathfinding scratch data belong in a checkpoint.
* For [player routes](M013_TRADE_ROUTES.md), the original two-port commands
  remain readable. A boxed replay command carries an entire revisioned
  draft, a rename or a checked assignment. Each cyclic plan has distinct
  sites and monotonic stop IDs. A transfer names a destination stop.
  Reordering remaps the service cursor by ID. The common sea must admit
  every call, including the return. A ship has at most one assignment. Committed
  deliveries own their original destination independently of that
  assignment. Landward bookings refer to existing road actors. Port
  stock, held loads and imports are credited once per scheduling pass.
  Visited ports travel with a load and are grouped by count on admission.
* [Manual transport](M013_TRADE_ROUTES.md#one-off-transport) uses
  `MaritimeOrder::Transport`. Each occupied ship index owns one hold,
  current berth or voyage and unloading policy. Automatic dispatch and
  expeditions consult the same busy check. The desktop holds the proposed
  quantities. On acceptance the simulation validates the whole list and
  builds any required course before moving inventory. It reuses withdrawal,
  import history, admission, worker identity and log provenance. A manual
  course creates no service, warehouse demand or inland bookings.
  The arrival event attempts automatic discharge once. A failed delivery
  stays aboard for an explicit new order. [Save v14](NATIVE_SAVES.md#manual-vessels-v14)
  carries both stationary and sailing custody.
* A ship on its way to load an expedition is already committed. Exclude
  it from the test for available automatic freight lanes. At discharge,
  leave room in each stock counter for exports still waiting on the quay.
  Recheck after each ware or worker. An automatic or scheduled ship
  unable to fit the rest at an admitting dock keeps its voyage and
  retries the arrival without another sea search. A manual ship awaits
  the player's decision. These cases use existing voyage records.
* A derived active set tracks course changes, new hulls and sight updates.
  Rebuild once after load. Between port phases only moving ships and
  changed observers need movement work. Arrival indices wake the
  corresponding freight calls. The set, chart, views and editor selection
  are excluded from equality and [v13 saves](NATIVE_SAVES.md#maritime-itineraries-v13).

A delivery discharges its due freight before collecting more. Through
loads remain in the same manifest. Its destination flags survive edits,
reassignment and deletion. The dock allocator credits finite requirements
separately before unrestricted cargo and protects space for intermediate
pickups whose receivers admit them. The berth itself is shared. Losing a stop releases obsolete
bookings even for a transfer between two surviving docks.

The manager reuses Landkarte sampling and the sea component index.
The fitted viewport puts the seam in the largest gap between owned
markers along each axis. Cached paths change with the selected geometry.
Only the desktop holds provisional edits. Press and release use the
same control layout as painting. The window painter copies contiguous
texture spans and reuses completed rows one tile height above, keeping
the original pattern aligned with the frame at every resolution.

For an in-game load the host builds an owning candidate from the target
map, installation assets and startup mission. Resume checks the replay
against that exact base. Prepared state reattaches immutable world and
rule references once, with fresh renderer, camera, desktop, input and
timing state. Failed preparation cannot mutate the live replay.

### Landkarte and harbor lights

The [map window](../src/render/interface/minimap.rs) belongs to the
desktop stack. A picture press resolves a node and repositions the
camera directly. This leaves the previous B destination, orders and
route selection alone. Drawing checks the campaign's persistent sight
before querying objects, roads, player colors or terrain. The two
views share the same light calculation around leveled ground, including
neighbors across either map seam. The desktop
paints the clipped camera marker after copying the indexed picture.
Scrolling, cursor movement and palette changes need no new survey.

The live window retains one byte per sample. Opening, resizing,
restoring, changing filters or rewinding rebuilds it. A new tick
requests one sweep starting at the current row. Each draw updates at
most four consecutive rows, wrapping at the bottom. Repeated ticks
keep the sweep moving. With time stopped it finishes once and idles.
The largest normal picture after a resize is 256 × 257. Loading resets
the desktop. Independent `draw_play` snapshots discard cached pixels
even when two replays share the same tick.

The [harbor painter](../src/render/settlement.rs) uses one phase for
the shared flame and the national light. Both share the graded
building origin and draw between door and expedition supplies.
The map list supplies type 4 spans. The building record supplies
the signed placement and enable flag. The visibility margin includes
the tip 141 pixels above a Roman harbor. No window, cache or animation
clock enters the simulation, gameplay RNG or save format.

## Waterway service

A completed segment owns one primary staff slot. A vacant slot is pending,
an assigned recruit is walking and a serving carrier has a load entry.
A helper on a water segment owns one equipped boat. The recruitment goal
records the selected flag, independently of the current walking leg.
Both shores use the ordinary land supplier search. Stock and the door
token change in one operation. Water segments cannot age into donkey roads.

The graph distinguishes walking, construction inspection and operating
freight. Only freight depends on boat deployment. Link edits invalidate
the affected component labels. Arrival invalidates freight labels even
without a topology edit. After the worker pass, reconsider waiting loads
with all workers available for claim cancellation, and wake input demand.
Local supply, warehouse transfers, producer searches, congestion costs,
port commitments and interrupted reservations use the same service graph.
A connectivity check ignores congestion while retaining the step budget.

On removal the worker retains the remaining directions of a physical
shore approach. This short path survives the removal of its road ID.
On land the normal return and cargo routines take over. Equipment is
separate from cargo, so the same worker can return both. See
[native persistence](NATIVE_SAVES.md#waterway-service-v15).

## M015 · Siege

[Automatic catapults](M015_CATAPULTS.md) use the ordinary building,
helper, demand, freight, stock and consumption records. Keep construction
payments separate. Reindexing a committed shot wakes the same continuous
input scheduler as any other ready production input. There is no separate
ammunition warehouse, dispatcher or transfer queue.

`Campaign::war` admits arriving reinforcements, runs bombardment and
then advances conventional orders. The 48-tick work pulse filters loaded,
operational launchers in settlement and building order. A ring iterator
visits 468 positions per search, independent of world area. Query each
foreign economy's live building index and draw once from all matching
positions. Only active cycles need per-tick processing. A player and local
entrance key scopes the timer, while the projectile owns its coordinates
independently of either building's lifetime. [Version 16](NATIVE_SAVES.md#siege-v16)
persists that distinction.

Resolve landings against current ownership once, in stable order. Siege
shares roster removal, front-line recovery, demolition, fire propagation
and the end-of-tick influence comparison with the existing military
engine. It bypasses attack orders, treaty mutation and melee victory
credit. Rendering takes read-only poses and flight samples. Lighting,
camera position, audio and fractional projection have no effect on work,
gameplay RNG or the impact deadline.

An impact reads the current landing object across settlement views,
including flags and surveyed nodes maintained separately from scenery.
An occupied object in any view takes precedence over an old clearing.
An empty landing writes ordinary decoration 3 into the existing map
overlays. A flag or building replaces it during occupancy synchronization.
Growth and signs also report the specific nodes they displace, so the
same pass retires stale copies without searching the world. The change
list is transient. It carries no lifetime, stock or replay state.

A garrison has one numbered resident and additional stationed ranks.
A tied extra rank is removed first. If the resident dies, roster removal
unlinks the worker before generic demolition can evacuate anyone.
An admitted survivor can take the workplace under a fresh worker ID.
Reinforcements still travelling are tracked separately. For a soldier
entering the destroyed post a siege loss transfers the remaining doorway
step from the journey to the returning worker. The map uses the same step
calculation for both representations.

## M016.1 · Computer authority and observation

`Campaign` owns the static directed scenario rows and the validated
free-game secession bit. Conventional military dispatch takes an
explicit issuer. Only a legal human action may set that bit. Loading
a battle against an outgoing ally is invalid. The independent M015
siege path still resolves an eligible foreign building by position.

The [evaluation runner](M016_1_AI_BENCHMARKS.md) is a library test.
It reuses the normal planner, campaign and replay. A separate controller
can play the free-game home seat in tests. It has computer authority.
Metrics and CPU clocks live in test-only thread-local state. Spatial
and route probes run on snapshots outside authoritative decisions.
Private checkpoints wrap a native save, home controller and deterministic
counters. The observer adds no fields to normal saves. The optional GTK
viewer reads CSV only. The [M016.1 proposal](M016_AI_ARCHITECTURE.md)
predates the planner changes below. See [AI checks](TESTING.md#ai-and-campaigns)
for the current tests and [native saves](NATIVE_SAVES.md#surveys-v17)
for persistent survey and management state.

## M016.2 · Construction and expansion

[Planner](../src/logistics/campaign/computer.rs) retains its saved review
tick and attempt counter. One eligible owner reviews every 240 ticks at
its existing color offset. The counter rotates through the supplying
depot and staffed military origins. Each review discards its temporary
[local observations](../src/logistics/campaign/computer/siting.rs).
The planner receives no scenario roster. A review can sample the rotating
district and its supplying depot for processors. A warehouse without
its own sight contributes owned land only. The controller does not use
the human's exploration set, foreign starts, concealed deposits or fish
amounts for placement.

Deduct reservations and uncovered construction bills before comparing
the opening projects. Consider alternatives in the same review, including
a barracks if a guardhouse is unaffordable. Require an available soldier
for expansion. Actual settlement code owns reservations, dispatch,
supplies, employment and occupation. Estimate gain from unowned terrain
within the prospective post's spread and visible from the current origin.
Only occupation changes the frontier.

The survey uses the ordinary site validator. Trial edits place flags
and roads first, then the building, then check worker access with all
obstacles present. A small project must leave the last legal farm plot
usable. Commit through `Logistics::edit` before `found_site` reuses the
connected entrance. Failed probes consume deterministic work without
advancing the RNG or changing the map. The [measurements](M016_2_VERIFICATION.md)
distinguish search visits from full review CPU time. No save extension
or host inputs are required. Existing buildings retain their positions.

## M016.3 · Roads and transportation

[Transport planning](../src/logistics/campaign/computer/transport.rs)
runs in the existing settlement review before siting. Reuse the walking
index for crew access. Every ready depot counts, including a warehouse in
a component without the HQ. A deployed boat can move freight but cannot
deliver a land carrier. Price outstanding staffing orders in the source
component. Rank detached groups by their buildings, unfinished projects
and waiting goods. Try a high-priority attachment and rotate the second
slot over alternative gates.

Reverse land searches test edges in construction order on owned ground.
A failed search records the closed boundary and ineligible terminal flags.
Recheck those dependencies even if the topology revision has not changed.
A structural edit invalidates the memo. It is absent from save bytes and
equality, and skipping a proven failure consumes the same trial slot.

The [grid](../src/logistics/campaign/computer/grid.rs) fixes all new
computer entrances relative to the original HQ's southeast entrance.
In odd-row coordinates, two steps east add (2, 0) and two northeast
add (1, −2). Every search transition covers one straight pair. Its
middle vertex must be passable and the endpoint must accept a flag.
A detour uses more pairs, never a turn between flags. Connecting a
store, surveying a mine, repairing a cut and relieving a queue share
this search. Existing incompatible roads and gates stay in place.

Rank only compatible foundations. Review pending large civilian
projects before workshops. Check remaining construction quality on
the trial topology after all flags, footprints and roads. A farm uses
the southeast corner of a four-by-four cell. Its eight perimeter links
must be possible together. Derive the nine reserved interior vertices
from the actual farms, including unfinished sites, on each review.

The planner prepares an edit list on a private topology, charging one
helper per missing side after outstanding assignments. Each new pair
terminates immediately at a flag. Commit through `Logistics::edit`.
Ordinary dispatch, walking and the depot door can delay staffing.
Physical queues, recipients and export commitments still guide bypasses.
Otherwise idle reviews inspect a rotating window of flags to close
sides and corners near active buildings, even on equal-cost paths.
See the [original controls](M016_3_VERIFICATION.md) and
[mandatory-grid comparison](M016_3_GRID.md).

## M016.4 · Production and capacity planning

The [economic review](../src/logistics/campaign/computer/production.rs)
runs in the existing construction turn after road maintenance. Review a
rotating depot and its walking component. Count the unreserved stock
there and deduct outstanding construction bills once. A cut, blocked
door, incoming worker, exhausted source, paid shipment and missing
tool imply different actions. Keep an existing investment in the count
even across a cut. Let the road planner handle the disconnected group.

Observe normal hiring eligibility and typed inputs. A missing tool can
lead to a smelter, metalworks and ordinary tool priority commands.
Weight changes use the same owner-checked steps as player orders.
Additional capacity needs observed pressure, staff, supply, mature
working sites and two completed output samples. Production history and
workplace rates are existing gameplay records. UI sampling, host time
and benchmark counters provide no decision inputs.

All observations are transient. The two saved planner counters, campaign
rules and native save layout are unchanged. Recheck the combined
project and its road through the [siting and transport checks](M016_3_VERIFICATION.md).
See [capacity measurements and limits](M016_4_VERIFICATION.md).

The [tool supply follow-up](M016_4_TOOLS.md) reviews the ordered
vacancy index before road work can take the construction turn. Tool
weights are global to a player. Demand and the choice of a shop use
walking components. A paid batch keeps its selection while the ordinary
stop switch prevents another start. Idle shops stop ordering inputs.
Budget for the initial mining crews. The [iron review](M016_4_IRON.md)
considers the future trade of an actual site after present vacancies.
The selected shop can temporarily receive higher iron priority. An
empty armory can also yield a bar to a connected, blocked metalworks.
Between construction turns the existing 40-tick pulse checks the iron
consumer index for a paid order or departing inputs. Restore the
scenario's two iron weights from the same profile used at startup and
reload. No job, order, delivery or batch needs a second saved queue.
If the last local fuel or ore producer needs a pickaxe and production
cannot restart, the review can release a miner by demolishing a spent
pit. The regular evacuation, storage and hiring paths handle his return.

## M016.5 · Survey and extraction

The [planner](../src/logistics/campaign/computer/mining.rs) reviews
one local district after road repair on a due construction turn.
[Production review](../src/logistics/campaign/computer/production.rs)
supplies allowable mine types, actual inputs, workers and commitments.
The controller sees owned mountain terrain and its own dated reports.
Only the field worker interprets a buried resource for a sign. The
existing mine batch consumes the matching deposit and a meal.

A survey can reuse a reachable flag or create a legal road connection
at a prospective entrance. The ordinary order queue, specialist hiring,
warehouse door, walking and digging determine the result. Rival field
actors run in their owner's network after the economy step. They have no
access to home campaign triggers or discovery letters. Arrival records
the search area. Sign creation supplies mineral evidence. Expiration
removes the public marker while the owner remembers the report.
A mine's actual exhaustion clears reports of that type within reach.
Temporary inactivity, a lost road and missing food do not clear them.
Territorial losses can remove a survey flag after the field pass.
The next field pass recalls active specialists before using a missing
destination. A checkpoint in between retains the historical flag ID
and the worker's motion, preserving the timing of the return.

[Version 17](NATIVE_SAVES.md#surveys-v17) carries the per-owner records.
The [verification](M016_5_VERIFICATION.md) matches ware IDs between
extraction and receipt, checks the hidden-information boundary and
accounts for bounded work. Diagnostics run only in test builds.

## M016.6 · Recruitment, promotion and defense

The Military Academy is an intentional gameplay extension. It uses a
large civilian footprint, southeast door, leveling, construction and
ordinary coin deliveries. It has no territorial or garrison role. The
new catalogue entry follows all Gold IDs. Maps keep their original
permission mask. The Academy requires permission for both the fortress
and mint. The shared [Roman artwork](../src/assets/academy.rs) uses a
120 × 100 house and timber frame with a common entrance at (77,87).
The map and its hit test use the larger house. Panels keep the 96 × 80
portrait and the catalogue keeps its 32 × 27 icon. The renderer loads
a separate tilted stop sign for this building from Gold shape 46.

[Classes](../src/logistics/academy.rs) index existing workplace journeys
by flag and worker ID. An approach claims a position immediately. The
ordinary warehouse dispatch pass considers the least represented available
rank in the connected district, counting both present and incoming
soldiers. A school has up to twelve places. Each additional class
gets a chance to fill its first four positions before a larger class
claims more replacements. A school can enroll without a coin. The
first dispatch can also reserve a coin through the normal delivery
queue. Each 240-frame coin pulse can request one more delivery while
space remains. Stored coins, warehouse reservations and direct mint
shipments share six slots. The workshop highlights only delivered coins.
Garrisons still wait for outstanding deliveries. No class can
draw an HQ reserve or recruit a helper. The local occupancy command
immediately releases excess orders and sends residents home, preferring
to keep distinct ranks. Zero releases everyone. The production switch
pauses both training and enrollment while retaining the class.
A porter who cannot deposit a coin at a full departure flag returns it
to stock. If the class has since been paused or set to zero, the porter
releases its reservation. Coins already on the road can still arrive.

The 48-frame practice pass and 32-frame review share the existing clock.
A descending promotion pass returns the ranks advanced. A nonempty
result charges one coin for at most four distinct rank advances.
Garrisons retain their gate exception. A class
changes the jobs of indoor workers in place and releases a general
through the door on a return journey. Disrupted orders, returns and
loss of the workplace use ordinary route repair and evacuation. On
[load](NATIVE_SAVES.md#military-academy-v18) rebuild the index from the
workers, validate occupancy and restore rival management switches.

The controller extends the existing district review. Check accessible
stocks, competing food, tools, actual crews, mining reports and mature
output before opening or duplicating a line. Maintain a private at HQ
when industry can support recruitment. Release trainees for vacant
posts and close enrollment without funding or a mint. Require a mature
class with at least eleven inside, additional soldiers, a funded
mining and minting chain and one full refill in free warehouse stock
per existing school before expansion. Use local production and coin
switches to limit surpluses and favor Academy training. When
a general is available to reinforce a computer garrison, prefer exposed
vacancies. Respect the ordinary staffing target, rank preference,
dispatch checks and road walk. When a contested post loses its resident
and territorial claim, the census can still attribute reinforcements to
the surviving physical post. Counting those ranks has no effect on the
claim, garrison staffing or promotion. Attack selection remains separate.

The [verification](M016_6_VERIFICATION.md) counts new generals at
promotion, coin receipts at the destination and arrivals at the post.
Only test builds record events. The [reporter](../tools/ai_military.py)
joins them with the existing tournament samples outside the simulation.

## M016.7 · Construction freight and expansion

[Site placement](../src/logistics/industry.rs) publishes the unpaid bill
to the material indexes immediately on flat sites. The leveler's last
survey publishes it on uneven sites. A route is still necessary to
reserve or send anything. Both stores and producers count delivered,
inbound and already built units against the same bill. Completion
switches the index to the workplace's inputs. The warehouse allocator
uses staffing to break ties between demands. A missing builder or
specialist prevents work. Military coins retain their separate rules.
Rebinding an old save fills only missing demands of unassigned sites
in the construction phase, then validates the complete index.

[Economic review](../src/logistics/campaign/computer/production.rs) counts
local capacity separately from settlement-wide commitments. Estimate a
reserve for the next three bills, compare recent output with historical
use and consider expansion since the previous statistics samples.
Scale timber and stone independently. Hire through the existing depot
checks. Keep pending jobs, stalled producers and exhausted sources
distinct. The [survey](../src/logistics/campaign/computer/siting.rs)
discounts overlapping harvest and planting areas, values new milling
capacity near underserved cutters and tests access after a trial road.
It gives foresters no credit for a farm's sowing ground. Competition
for grain between bread and recruitment can prompt another farm after
two productive samples.

The four territorial posts share one project in the existing sixteen
trial budget. Free soldiers are discounted by outstanding local
occupation targets, including the first soldier of an unfinished post.
The same occupation calculation applies to a candidate. Only visible
unclaimed land outside pending claims can justify expansion. Within
that area, count potentially buildable interiors, surface resources,
nearby enemies and constrained approaches. A separate geometric estimate
subtracts the union of friendly disks from each candidate's reach.
It uses the map dimensions and friendly orders alone. Its 23 row masks
fit the largest post and follow the non-wrapping claim calculation.
The value of reinforcement space is limited by the soldiers left
after paying for the new garrison. Congestion increases the preferred
board reserve for a large post.
Only the normal occupation pass settles foreign competition and changes
ownership. No planner cache, observation, scoring weight or timing
counter enters the save. See the [matched runs](M016_7_VERIFICATION.md).

The [M016.7 follow-up](M016_7_RECOVERY.md) charges a construction
opening and the unpaid bill to the same walking component. A disconnected
site still exists, owns any delivered goods and counts as a commitment
to its chain. Road maintenance still precedes investment. With two of
three local openings taken and a Watchtower or Fortress under construction,
the last opening stays available for the economy. No post of any size
can spend it until capacity frees up.

The [mining review](../src/logistics/campaign/computer/mining.rs) can
send a geologist while all builders' openings are taken. The check for a
free opening applies to founding a mine. Survey candidates still need a
feasible mine, equipment, meals and legal access. Rotate a single center
per review. Search nine rings at stores and smaller posts, ten around
staffed Watchtowers and eleven around staffed Fortresses. This raises the
maximum from 270 to 396 survey positions. The two-ring mineral catchment
and three road trials are unchanged. Only reported finds on owned ground
can justify a mine.

An economy with a military supply or training building can raise its HQ
private reserve by one normal order per review. Above the existing first
private, require two full complements free in the HQ before increasing
the target toward the largest committed post (six for a Watchtower,
nine for a Fortress). The AI does not cancel a reserve after a loss.
Existing management code fills it from real stock. Neither a post nor
the Academy can dispatch the held soldiers.

## M017.6 · Cozy launcher

The host owns the profile, language preference, menu epoch and file
preflight. [CozyMenu](M017_6_COZY_MENU.md) holds a scene and cached
foreground. It delegates to the existing Startup object for campaign
selection, free play and files, sharing one transform for the installed
pages and pointer coordinates. Continue uses the native resume path to
check compatibility on entry, on return, when opening Load Game and
after a failed slot launch. Keyboard focus follows the action when the
list changes. Language changes replace Startup while the scene retains
its time origin. A profile switch prepares any required translation
resources before changing the active pack or language.

The background module evaluates
ordered sprites, wave bands and bounded particle slots at an explicit
elapsed duration. The software renderer produces a complete RGB frame.
For the animated shell, the OpenGL presenter can instead receive a base
frame and the final run of branch and rotor layers, followed by the UI.
The host supplies every pose and falls back at the same timestamp if
submission fails. A weak reference to each immutable pixel allocation
identifies cached uploads. Changing the UI invalidates its allocation
identity. A regular frame releases the texture slots. The optional
program is linked on the first layered menu frame.
Scene resources stay outside the terrain registry, coverage
ledger, simulation, gameplay generator, save files and replay.

## M017.7 · Cozy browser foreground

[Browser](../src/render/interface/paint/startup/cozy/browser.rs) owns
transient choices, active dropdown, list offsets, pointer capture and
per-map drafts. The shared painter records the targets of visible controls
as it composes a premultiplied foreground. One centered transform drives
both paint and hit tests. Resizing, language, interaction and page changes
invalidate this layer. Background time continues independently. Both
software and layered output reuse the same foreground. The loading
picture uses a separate VGA source viewport so the Cozy window keeps
its size even if session construction fails.

The map catalogue opens headers and lazily caches up to 16 terrain rasters.
The campaign catalogue checks installed sources. The launcher keeps the
native progress bits and revalidates every launch. The host supplies
read-only slot summaries and checks the chosen snapshot against the
displayed fingerprint before resuming. A separate world renderer
captures the committed tick. Save bytes and replay state never contain thumbnails,
UI choices, pack paths or cache keys. See [the file contracts](M017_7_COZY_BROWSERS.md).

## M016.8 · Military supply

The [district review](../src/logistics/campaign/computer/production.rs)
uses existing site and warehouse indexes on the scheduled construction
turn. It distinguishes deployable troops, promotable warehouse ranks,
HQ defense and orders already en route. The occupation setting for an
interior post supplies a lower bound for future demand. The garrison
still calculates actual threat and exact vacancies. Rank selection,
travel, occupation caps and the single departure gate remain authoritative.

Road maintenance has first call. The economic planner counts a severed
producer with a friendly door against replacement. A foreign door with
no access releases the capacity claim. An unstarted empty site can be
cancelled through normal demolition after its worker and incoming
materials clear. The planner leaves paid work in place. The mining
search uses the geologist's recorded findings within extraction range.
Ownership and construction checks apply to the mine, entrance and path.
Only an actual extraction failure withdraws a spent report.

A mill can yield grain while brewing is the limiting step. Production
controls preserve dispatched freight and allow ordinary cancellation
of unlaunched reservations. Surplus minerals, stocked weapons and
local food determine when to rest competing mines. Expansion of
workshops needs local productivity, past output, spare inputs, workers,
materials and a construction slot. The existing smelter, armory,
brewery and mint do the work. Training decisions inspect actual coins
and mint inputs. A staffed local mint with staffed gold and coal mines
can keep its class open between deliveries. Lowering a class target
sends people home on foot.

The [coin allocation follow-up](M016_8_COINS.md) uses the same district
and review schedule. A working Academy with a positive target and either
trainees or available lower ranks gets priority below four uncommitted
warehouse coins. All four post types then receive the ordinary stop order
if enabled. Otherwise the planner can enable a blocked post when the
district has a free coin or evidence of mint supply. A temporary gap
in supply does not by itself disable a post. The switches govern both
direct output and warehouse requests. No special route or stock is
reserved for a class.

The [tournament observer](../src/logistics/campaign/evaluation/military.rs)
adds a private military ledger. Warehouse measurements precede helper
growth. Delivery measurements occur before a physical ware is removed.
Road access uses a cloned topology outside decision timing. The ledger
travels in the test harness checkpoint only. No native save version,
simulation timer, random stream or player command changed. See the
[measured results and limits](M016_8_VERIFICATION.md).

## M016.8a · Reconnaissance, first columns and diplomacy

The [offensive planner](../src/logistics/campaign/army/offense.rs)
runs in the existing color-slot pass. Campaign starts load the cast's
attack parameters separately from applying Free Play economy settings.
Roman and World rivals retain the home-only target set. In Free Play
a computer can consider every unprotected rival. The tournament pilot
uses the same authority as a rival, even in slot zero.

Filter territorial origins through permanent exploration **before**
rotation, scoring or random draws. With exploration disabled the map
is open. The home pilot uses campaign sight. Each rival uses its own
HQ disk and the settlement's persistent discoveries from occupied
posts, lookouts, captures and physical scout steps. A post exposes its
type and up to four pennants. An HQ never exposes its inventory.
Score the victim's visible holdings within six rings. Use the existing
frontier test with explored cells and the ordinary field walk with
unknown nodes excluded. Validate distance, sortie share, owner, treaty
and busy source before submitting one column to the common dispatcher.
Successful routes survive evaluation without a second path search.
Human route selection, reinforcement authority and combat remain separate.

[Reconnaissance](../src/logistics/campaign/computer/recon.rs) is
event-driven. A newly occupied frontier can submit one flag request
when a hostile player exists and unexplored approaches remain. In
campaigns it must also observe human land near the new flag. The
ordinary order pass rechecks the walking district, stamped flag,
available professionals, helper demand, bow commitments and gate.
The field worker chooses the destinations and discovers the terrain.
No headquarters stock or invisible world layer enters a target score.

The scenario retains its original alliance rows. The [live row](../src/logistics/campaign/free.rs)
applies human Free Play secession or a campaign mask shared by
construction, targeting and save validation. Only an accepted human
sortie can clear a campaign promise. See [v20](NATIVE_SAVES.md#campaign-diplomacy-v20)
and the [evidence](ARCHAEOLOGY.md#m0168a--attack-orders-and-directed-promises).

## M016.8b · Sustained offensives

The [strategy review](../src/logistics/campaign/army/offense/sustain.rs)
compares only completed public strength samples for the two seats. Local
resistance still comes from observed buildings and pennants. Each
computer remembers its eight latest commitments, recording exchanges
only in battles it initiated. [Native v21](NATIVE_SAVES.md#offensive-history-v21)
saves this history separately from troops, training and diplomatic authority.

At each source the ordinary range, sortie share and guard limit bound
the number that can leave. Intersect that allowance with the count of
generals inside. The dispatcher checks the entire column before taking
any soldier, then withdraws that exact rank. An army can support its own
live battle once, using the existing contiguous column and arrival order.
Human orders retain the normal rank selector. The combat exchange,
defender selection, credit for victories and physical journeys are shared.

The road planner weights the disconnected component of an occupied
capture by the garrison it can supply. It retains its second rotating
repair opportunity. Ordinary occupation dispatch and actual arriving
survivors fill the post. New operations wait for the road and a viable
guard, with a bounded delay for impossible connections. See the
[controlled battles and competitive runs](M016_8B_VERIFICATION.md).

Only the per-review source list is shared across target evaluations.
Check reach and headcount before searching the frontier. When both road
repair attempts fail, competitive Free Play periodically checks a longer
grid approach for a cut military district. The former branch from the
interior of a segment would make adjacent flags under two-step spacing. The
[review](M016_8B_REVIEW.md) records the costs and limitations.

## M016.8c · Siege investment

A due Free Play construction review takes a temporary observation of the
other settlements before the acting settlement borrows its topology.
The tournament home pilot supplies the same information. It contains
visible military objectives and places to avoid. At most twenty targets
per review receive a new investment score based on the same eligible
generals as a sortie. A settlement with no room for a new position
skips the column estimates. No siege estimate lives beyond the review.

[Site ranking](../src/logistics/campaign/computer/siting.rs) uses the
existing survey, trial roads, queue penalties, construction budget and
foundation command. [Operation](../src/logistics/campaign/computer/siege.rs)
uses ordinary production switches. Guns in the same walking component
share one estimate of available stone. Conventional openings also
consider the risk of fire from the defender's observed catapults after
occupation. A successful dispatch can stop a gun covering the objective.
Work orders, soldiers and committed shots
still belong to their original systems. No new native save field,
version, stateful timer or combat RNG draw is needed by planning.
See the [verification report](M016_8C_VERIFICATION.md).

## M016.8d · Counter-siege and consolidation

[Counter-siege estimates](../src/logistics/campaign/army/offense/counter.rs)
are local to a Free Play review. Each possible new assault uses the
defender's visible guns and sites in the wrapped firing disk. At the
launcher, compare the proposed capture's remaining influence with that
of the defender's other visible origins. Use direct distance for spread,
retain ties for the incumbent and leave actual border resolution to
`Campaign::borders`. Occupied and currently attacked positions can
increase urgency. The planner never issues a direct shot or reads enemy
magazines, crew, switches, traffic or plans.

[Offensive history](../src/logistics/campaign/army/offense/sustain.rs)
uses existing v21 records. A previous win, current possession and the
public frontier answer different questions. A nearby win can move a
weak gate ahead in the queue. A lost gain under an observed gun can
justify a higher ordinary sortie share for the review. The previous
share is restored before the tick ends. Each source still needs its
guard, generals and a route. A column in the field cannot be recalled.
The decision to withdraw concerns further commitments. After two
columns perish at the same enemy post with unfavorable exchanges,
promotions elsewhere no longer justify repeating the same force
against an equally strong gate. A visible decline in its pennants
or a larger local force can justify another attempt.

The construction review receives at most one new, threatened gate
for early branch repair. The same [repair search](../src/logistics/campaign/computer/transport.rs)
checks the walking district, available helpers and the trial network.
A restored route allows the normal warehouse and garrison review to
send reinforcements. Neither a proposed route nor a soldier on the
road counts as a defender inside. No additional authoritative state
or save extension is required. [Investigation and measurements](M016_8D_VERIFICATION.md)
separate the optional test observer from live decisions.

## M020.1 · Native campaign boundary

The [book loader](../src/assets/native.rs) discovers external directories
and compiles a selected v1 mission against its WLD/SWD and Gold edition.
It resolves coordinates, nation casts, team masks, inventory names,
predicates and text before replay. It returns an ordinary Mission with an
optional immutable story. RTX and World keep their own interpreters.
The host owns the list of accessible chapters and atomically writes a
per-mission completion marker only after victory. Earned access has its
own marker keyed by the successor ID. Discovery reconciles old victories
with newly implemented chapters, skipping explicit placeholders. Inserting
or moving a chapter therefore keeps earlier access. Restoring a placeholder
to playable status reuses its ID. No profile writes occur in simulation.

The [launcher](../src/render/interface/paint/startup.rs) receives one
listing per book with the campaign title, ordered chapter labels, stable
keys and unlock flags. The two fixed rows open the existing Roman setup
and World atlas. Custom rows open a separate mission list. It uses the
same geometry, caption renderer, bevel and disabled tint as Roman chapters.
Only unusually wide captions need horizontal fitting. Roman numerals
come from the full book order. Neither numbers nor scroll offsets enter
mission identities, profile files or saves.

The [native scheduler](../src/logistics/campaign/native.rs) samples
finished human construction on completion ticks before combat, then
observes ownership, sight, contacts and surviving buildings after the
border pass. Its first sample follows HQ placement. Each tick finishes
observing all matching events before attempting any rewards. Warehouse
acceptance, storage arithmetic and production wakeups use Logistics.
The pending list, delivery debts and presentation cursor have separate
lifetimes. Only a Continue order advances the current page. Rendering
and audio read the result. [v22](NATIVE_SAVES.md#native-campaigns-v22)
persists the dynamic state and binds it back to the exact source book.

Future narrative predicates can observe more world facts at the same
boundary. A terrain-changing effect would need an explicit version,
ordered simulation mutation after observation, invalidation of affected
navigation, ownership and production data, and save/replay tests.
Version 1 has no such effect, general scripting VM or mod dependency.
