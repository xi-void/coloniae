# Deliberate departures from Gold

## Playtest 1 host support

**Intentional engineering deviation.** On Windows, minifb presents CPU
pixels and the host switches to a borderless monitor-sized window.
The folder dialog precedes Gold startup. Linux keeps X11, EGL and shared
memory. No new Gold controls or gameplay rules were added. Windows uses
inherited user-directory permissions and lacks the Unix directory flush
after rename. Crash durability during power loss remains unverified.
The Windows pack reader checks components for reparse points, then checks
containment. It lacks Linux openat2's atomic resolution against concurrent
directory swaps. Use trusted local packs. See [release checks](PLAYTEST_BUILD.md).

The preservation target is recognizable gameplay, including economic constraints. This log separates intentional decisions from incomplete coverage. Historical observations are in [ARCHAEOLOGY.md](ARCHAEOLOGY.md).

For the effects in play, see [continuous workshop supply](PLAYER_GUIDE.md#keeping-workshops-supplied),
[player-defined shipping routes](PLAYER_GUIDE.md#ships-and-trade-routes),
[the Military Academy](PLAYER_GUIDE.md#military-academy) and
[computer opponents](PLAYER_GUIDE.md#computer-opponents). These rules
apply in both visual styles. Earlier entries describe their milestone's
scope and can be superseded by later entries.

## Coloniae II identity and storage

**Intentional engineering deviation.** The Linux window, desktop entry and
Cozy menu identify Coloniae II. The installed Gold title screen and in-game
art remain original. [XDG migration](MIGRATION.md) keeps existing profiles
and saves usable without writing into the installation. These host changes
introduce no new rules or simulation commands.

| ID and status | Evidence and decision | Expected effect and verification |
|---|---|---|
| D01 · M001 | `game/main.cpp:319–340` polls a 60 Hz timer and discards residual time. `game/controls.cpp:3630` uses eight units per game second. Use an exact 125 ms accumulator with at most eight steps per pump and retained debt. Start at tick zero. | Consistent speed across redraw rates and stalls. Compare frame partitions, threshold, backlog and original poll calculation in sim tests. |
| D02 · M001 | Drawing and sound call the shared generator in `game/mapdraw.cpp:692,918` and `game/sfx.cpp:150–175`. Isolate the seeded gameplay stream. Cosmetic animations use deterministic phase or independent effect state. | No view-dependent economic draws. Identical seeds and commands must agree with and without redraws. Exact DOS draw histories may diverge. |
| D03 · M001 | Replace DOS IRQ, VGA/VESA and device dependencies with a native monotonic host and CPU framebuffer. Preserve indexed art, grid and shade inputs. Use independent triangle rasterization. | No DOS runtime. Exact clipping, interpolation, palette output and animation cadence may differ. M002 verifies three native camera sequences against M001. Original DOS frame comparisons remain open. |
| D04 · M001 | `game/bbfile.cpp:181–211`, `game/resfile.cpp:129–179`, `game/world.cpp:190–241`. Open only read-only inputs. Bound allocations and reject inconsistent plane sizes, unknown tags and truncated data. | A malformed map may fail where DOS behavior is unclear. Synthetic corruption tests and installed corpus checks. No speculative repairs. |
| D05 · M001 | Use a wide native tick count alongside the recovered 11,520-frame phase. `include/player.hpp:142` declares a DOS unsigned long. | Avoid late-game 32-bit rollover. Verify counter crossing and phase independence. Legacy adapters must handle representability explicitly. |
| D06 · M003 | `game/trans.cpp:134–168`, `game/g_flag.cpp:509–516`, `include/panel.hpp:8,61`. Use monotonic 64-bit IDs, dynamic storage and checked edit capacity in place of DOS pool and point buffer ceilings. | A 250-step land road is legal on the test grid. Keep the four-step water maximum and eight-place loading bound. Verify stale IDs, splits, undo and cancellation. Allocation failure at the host level remains outside gameplay. |
| D07 · M003 | `game/range.cpp:149–288`, `game/recarray.cpp:123–175`. Use a sparse ordered frontier with reusable temporary slots and wider costs. Avoid clearing the whole flag pool and sweeping empty distance levels. | Preserve source direction order, inclusion of cost 250 and strict tie handling. The independent graph oracle checks distances. A separate tie fixture checks slot reuse. Building search remains future work. |
| D08 · native v1 | `game/trans.cpp:965–1066`, `game/gamefile.cpp:369–460`. Use a native versioned state format. | Preserve deterministic resume. Legacy save import is optional and isolated. Check state equality before and after reload. |
| D09 · M002 | `game/sites.cpp:213–416,483–503` stores a site byte and refreshes neighbors in passes. Compute local eligibility on demand, retaining only the footprint mark as an input from that byte. Reject an unknown decoration ID for placement because its blocking property is unavailable. | Avoid stale southeast eligibility and out-of-range data access. Compare against all stored sites. Document the nine editor border differences separately. Unknown decoration behavior is unverified. |
| D10 · M002 | Ordered replay probes apply after the tick and phase increment. `DrawForTest` consumes the gameplay stream only on explicit fixture requests. | Native diagnostic ordering is a testing convention. Use trace and checkpoint comparisons across input order, frame wrap, stalls and redraw counts. No assumptions about future actor command phases. |
| D11 · M003 | `game/roadpanel.cpp:78–139`, `game/cursorpanel.cpp:83–155`, `game/trans.cpp:242–263`. Keep the draft outside live links. Validate ownership, occupancy, loops and the incoming edge before any split. Apply a joined split in one edit. | A rejected construction attempt cannot leave a stray flag or consume a persistent ID. Preview drawing is separate from route and site queries. Check cancel, blocked edits, branch joins and replay snapshots. Direct DOS ordering in unusual cases remains open. |
| D12 · M003 | `game/trans.cpp:599–610` can select an edge by neighbour alone. Keep the actual road chosen during relaxation. Return an explicit zero-cost path for identical endpoints with no next hop. | Preserve the route's physical cost and water eligibility. The effect of parallel links on original actor dispatch remains unresolved. No actor is dispatched here. |
| D13 · M003 | `game/mapview.cpp:780–895`, `game/maproad.cpp:41–144`, `game/flagpics.cpp:16–66`. Composite road triangles over cached ground, use the newest surviving incident segment for a shared cap and derive phase from native flag IDs. | Edge coverage, blend masks, caps after removal and ID reuse phases can differ. The native regression suite covers land, water, shadows and cached redraw. Matching DOS captures are still needed. |
| D14 · M003 test mode | Fresh WLD files have unclaimed owner bits. `--roads` assigns those nodes to player zero at startup in memory for a single Roman construction cursor. Keyboard directions expose individual steps. | Allows controlled network tests before territory simulation. Normal viewing and inspection keep the original snapshot. No claims, art or map edits persist. |
| D15 · M004 demonstration | Gold orders ultimately serve a building. The demonstration supplies a stamped request for a board to a friendly land flag. MISS200 supplies the landscape and player start. Use normal unlimited stock, independent of mission scripts. | The board remains owned, visible and counted against the eight-slot limit. No receiving inventory is credited. Verify the same ware ID with a porter and two road carriers, then a completed destination slot. |
| D16 · M004 conservation | `game/figures.cpp:168–200` can destroy interrupted cargo. Keep a worker on its physical path, finish any step already begun and retain the load until a legal handoff. Protect the HQ entrance and flags with goods or incoming orders. | A disconnected carrier can stay blocked indefinitely. Removal and immediate or delayed reconnection tests verify identity and count. Some demolitions must be rejected until there is an alternative destination policy. |
| D17 · M004 helper cap | `game/trans.cpp:1190–1251` subtracts helpers from the limit even when starting stock exceeds 100. Saturate available space at zero. | High stock starts with 104 helpers. Training still consumes real workers and supplies. A synthetic above-cap start with no arms keeps all 104 through two recruitment cycles. |
| D18 · M004 scheduling | `game/orders.cpp:256–330,407–546` handles competing orders. For the one-depot fixture, service reachable vacant land roads by stable ID before waiting boards in request order. Use persistent actor IDs for the poll phase. | Simultaneous orders, reuse of DOS IDs and traffic conflicts can change timing. Unstaffed waterways are excluded from physical freight searches. A full endpoint blocks the carrier until it has room. No two-way swap yet. Test replay, failed claims, return journeys and a ninth board. |
| D19 · M004 rendering | `game/mapdraw.cpp:985–1112` and `game/mapview.cpp:898–930` guide placement. Draw the available Roman poses, using a fixed standing pose between steps and deterministic pennant phases. | Idle gestures, border details and overlap order may differ. Nine hashes check the native path against fresh and cached redraws. Direct DOS comparison is open. |
| D20 · M005 order selection | `game/orders.cpp:338–546,603–651` and `game/buildings.cpp:1370–1422` include competing priorities and reservations. With one depot, service roads first, vacancies by gate ID and available site materials in board then stone order. Refill a mill below six once per request opportunity when it has no incoming log. | The order and timing of simultaneous requests can differ. The original reserve policy, priority controls and cross-ware rankings remain open. Check missing tools and stone, completed work, inbound limits and indexed demand against a full scan. |
| D21 · M005 access and tree claims | `game/buildings.cpp:2008–2060` and `game/mapaimer.cpp:49–103,320–332` guide local work. Claim a selected tree before departure and find a shortest passable path in fixed direction order, bounded to 60 steps. Reject water entrances and protect attached flags. | Early exclusion prevents duplicate harvests. Ties, transient blocking, cut timing and simultaneous terrain edits can differ. Verify tree exhaustion, seeded replay, the seven-node survey and conservation across ten workplaces. |
| D22 · M005 output and interruption | `game/buildings.cpp:1027–1083` and `game/transport.cpp:175–215` include cancellation and unassigned freight. Hold output with its producer at a blocked gate until a recipient and slot are available. Cancel invalid pickup claims on edits. Keep the actual ware. | Unreachable output can block further work. A disconnected mill retains one board through repair. A separate grid test removes all links together and reconciles every worker and material. Building demolition and full-flag exchange remain outside this model. |
| D23 · M005 tracking | Gold inventories count interchangeable goods. For test visibility, remember the source tree through storage and a batch. Withdraw the earliest tagged log before untagged starting stock. Retire transport IDs on admission and assign new IDs to later departures. | Only diagnostic attribution changes. Quantity, timing, recipient and tool use are independent of the tag. Verify a trace through HQ and separately a zero-log start with a single harvestable tree. |
| D24 · M005 presentation | `game/figures.cpp:643–726` and `game/mapdraw.cpp:518–636` guide the builder. Draw a deterministic walk between six original anchors and approximate work pose selection without advancing gameplay RNG. Run field effects from simulation. The optional 16× host playback preserves every step. | Hammering, travel between anchors, door overlays and partial rows may differ. Sound commands are silent. Check 13 native frames, redraw equality, headless checkpoints and the accelerated window demo. No matched DOS capture yet. |
| D25 · M006 activity windows (layout superseded by D33, road search by D45) | Gold has nested action pages, cursor path search, message windows and more building controls. Show one row of supported actions, a compact workplace readout, two read-only HQ pages and a confirmation for destructive edits. Use adjacent steps, current-tip actions and explicit reverse steps. | Layout, German text, timing, pointer capture and hit testing differ. A bounded opaque-sprite hit test supplements the projected node. Space toggles aid in interactive HQ mode and P pauses. Compare real mouse edits with keyboard checkpoints. |
| D26 · M006 map viewing | Gold selects one active mission list through the script. The standalone viewer has no script machine or fog of war. Resolve supported decorations by the record's file number and treat the map as seen. | Verified the list against scripts for the supplied campaign maps with these objects. Non-campaign placement is inferred. Other missions could override the list. Recheck when scripts and visibility exist. Retain the M003–M005 base-only reference frames and separately test the corrected scenery. |
| D27 · M006 flag targeting (superseded by D33) | Gold selects the first eligible action in the active page and restores the old pointer on close. The compact menu prioritizes the available flag or landing action, including at a road tip. Center the pointer only on opening that context. | A building page can take precedence in DOS. No repositioning for other actions, closing or redraw. X11 or XWayland may limit motion. Manual targeting remains available. Check opening release, drag, cancellation, re-entry and repeat placement. See the [control trace](ARCHAEOLOGY.md#flag-button-positioning). |
| D28 · M007 demand | Gold `ORDERS::RequestWares` considers the least filled slot even when storage cannot supply it. With one depot, rank available inputs by stock plus inbound, resolve contested stock by setting and gate ID, and allow a reachable construction reservation to join a busy FIFO. | Supplies can arrive in a different order. A missing input still blocks the recipe. No additional gate capacity. Check the two grain consumers, missing coal and sustained mill traffic. |
| D29 · M007 tools | `BUILDINGS::Finish` and `RANDOM::Chance` can choose zero-weight tongs. The carrier job mapping can change a bow into a rolling pin. Use one modulo draw on a half-open interval of positive weights. Keep the chosen ware through delivery. | Zero weights exclude tools. All zero stops before charging or holds an already paid batch until re-enabled. Compare full replay state and test mid-batch disabling and bow return. Exact DOS draw sequence can differ. |
| D30 · M007 outdoor work | `game/mapaimer.cpp:447–468,665–669` contains two fish withdrawals. Charge one unit per catch. Reuse bounded off-road travel, with exclusive claims and revalidation when work starts. Fish from the last land node. | Avoid underflow of the resource byte and competing workers spending the same fish or field. Exact DOS walking paths and failed-search retries need direct comparison. Check a single remaining fish, row growth through repeated cycles and both farm products. |
| D31 · M007 exchanges | `FIGURES::RunCarrier` can fail to mark a return load on a full-flag swap as carried. Record that transfer explicitly and keep both identities and reservations. Resolve initial transport ranks from the installed order and group records, avoiding the uninitialized index in `PRIORITY::SetOrder`. | Prevent stranded goods after a swap. Check equal ranks, mixed ranks, blocked ninth delivery, reverse load and 100,000 ticks of congestion. Transport rank editing and donkey service are outside M007. |
| D32 · M007 distribution | `pageDefs` labels water rows three and four as pig farm and donkey breeder. `groupInfo` reverses their targets. Keep the original label order and route the setting to the named workplace. Retain the F4 shortcut alongside the original main selector. | Test release, held presses, cancellation, re-entry, six pages, per-category reset and owner validation. Preferences without implemented consumers are inert. Main selector actions outside distribution and tools are visible but unavailable. See the [DOS comparison](M007_VERIFICATION.md) for graphics coverage. |
| D33 · M007 contextual windows | Gold has campaign unlocks, multiple information windows, military reserves, storage policies and building commands that require simulation support. Keep the installed Roman catalogue and the original size, road, flag and display hierarchy. Apply the Gold disabled shading to unsupported actions. Keep a single active building or activity context plus separate settings and help. | Avoid controls that appear to succeed without an economic effect. Keep the physical test delivery on B and diagnostic waterway on F6. Test the actual page order, command release, right dismissal and DOS window regions. The two stock pages use real inventory. M008 adds independent warehouses. Military reserves remain unmodeled. |
| D34 · M007 input and speed | Use V at 1× and 2× with the retained accumulator. Tab remains a diagnostic 16× option. Use a two-pixel motion tolerance for the right drag. Apply the complete displacement at three map pixels per pointer pixel after crossing it. | DOS uses two pixels to disqualify a click. Immediate tiny-drag behavior and hardware acceleration may differ. The 3× response is measured at normal zoom. Verify on a controlled X11 display, including recentering, release and pause. Compare checkpoints after changing playback rates. |
| D35 · M008 stores | Gold gives each store a local inventory and recruits from it. Keep independent gates and bind every reservation to a source. Prefer an eligible open store by route cost then flag ID. The original native one-departure limit was superseded for freight in [M014](#m014--independent-production-inputs). | Equal-cost assignment, reordering and throughput with many stores need DOS traces. Never move a reservation across an outage to make progress. Check local quarry deliveries, a cut and reconnection, a busy gate and an unavailable worker. If a breeder loses all routes, hold the finished batch at the building until a donkey can walk home. Gold can release a wanderer in this case. |
| D36 · M008 hunting | Gold animals roam, flee and can be claimed during pursuit. Model a stationary target and reserve its node through approach, shot and dressing. Start forest replenishment when the first hunting site is ordered. Keep the editor rabbit appearance without the optional dark-rabbit draw. Ignore invalid or off-sheet animal records. | Game distribution, hunt duration, simultaneous hunts and RNG consumption differ. This avoids inventing movement or changing pre-hunting replay draws. Check a kill and a surviving duck, four ducks in a forest, identical seeded runs and malformed records. |
| D37 · M008 occupation | Apply the unthreatened default of one resident. Claim neutral land locally on arrival, stop at foreign owners and leave the sandbox fully visible. Keep earned sight separate from ownership. | No contested influence, military sliders, fog or harbor claim. Keep a loaded catapult idle without a target. Check the four exclusion rings, lack of a private, occupation, four coin promotions, scout sight and retained ammunition. |
| D38 · native file access | Keep Gold F1/F2, direct row activation and the running clock. Add Ctrl+O/S while paused, keyboard focus with explicit Enter and a separate atomic snapshot per slot. Preserve pause on load. Only switch maps at startup. | In DOS the arrows can pan beneath the window and loading clears pause. The native window consumes gameplay input. Check keyboard focus, right dismissal, paused load, rejected replacements and exact continuation. See [native saves](NATIVE_SAVES.md). |
| D39 · native playback | Gold V toggles 1× and 2× when running. Extend it to 4×, 8× and 16× and show the multiplier beside IO 146 using the installed font. Keep fixed 8 Hz steps with all accumulated time. | Faster play retains every worker, production and command update. Gold's accelerated visual phase may differ. Verify all 25 save/resume speed pairs through a phase wrap and report actual throughput and debt. |
| D40 · autosave and recovery | Gold calls AutoTick before repopulation and may mark an entry before successfully saving. Write at a completed tick instead. Keep road drafts and leave the pointer alone for autosaves. Store the number and interval beside each snapshot. Back up the last valid manual save before an overwrite. | A missing or mismatched record disables autosaving on load. Never replace an unrecognized automatic file. Compare uninterrupted and restored economies, test corrupt slots and verify the [dedicated load row](GOLD_SAVE_INTERFACE.md). |
| D41 · campaign profile | Gold `CheckHQs` can set completion after a computer win. Credit the surviving human only. Keep unlock masks outside Gold and allow numbered chapters for reproducible inspection. | Check all nine World records, loss and profile replacement. |
| D42 · chapter IX | The installed placement command points beyond the 112-row map. Apply the other nine chapters' closed-to-open decoration change at the verified ownership target only when both the malformed tuple and closed gate match. | Test all ten graphs. This is inferred intent. |
| D43 · campaign actors | Use a repeatable local planner and bounded searches. Retain economic orders, path travel, actual material debit and hit rolls. Single sorties, timing, capture, geologist choice and sea steering remain approximations. | Test supply, casualties, travel, landfall and restored continuation. |
| D44 · presentation | The diary uses the original language, portrait, panel size and buttons. Text wrapping, the normal frame, fog coverage and campaign key orders are provisional. Load just two local effects with optional host playback. | Regression frames and archive checks do not establish DOS parity. |
| D45 · automatic roads | `game/cursorpanel.cpp:83–137` can stop partway through a computed path. Validate incoming edges during the flood. Require owned interior nodes and exclude earlier flags and junctions. Keep the four-step water limit and the 19-step land search per click. | An invalid click cannot spend RNG, lay a partial road or leave a split. The path may detour around a cell Gold would attempt. An unsuccessful click leaves the draft visible without toggling the action window. Check blocked terrain, ownership, crossings, water and untouched checkpoints. |
| D46 · road picking | `game/gamewin.cpp:210–244` chooses the nearest ground node. During drafting, also accept an opaque flag pixel, as the normal native flag menu already does. Continue filtering hints through actual legal moves, including valid split targets. | On uneven ground a click on the cloth may otherwise create a waypoint behind the flag. Gold can hint at an unusable water endpoint or omit a valid split. Check cloth and base clicks, rapid repeats and the installed marker fixtures. |
| D47 · starting flag | [German Gold](M009_VERIFICATION.md#starting-flag-cancellation) opened the stop menu at zero steps and reversed one edge at one step. The requested single click exits at every length. Identify the origin before path search, even on water or if a return route is blocked. | Cancellation spends no route RNG. This may change subsequent draws relative to a DOS return search. Suppress fast repeats on the same flag for 20/60 s, including clicks on different pixels of its sprite. Test manual steps, waypoints, pending orders, preserved roads and paused frames. |
| D48 · startup and profiles | Keep native unlocks, wins and saves outside the installation. Offer Roman I and II immediately. Suggest the highest recorded Roman chapter (initially I) and first open unfinished World region. Keep numbered CLI starts and same-page launch errors. Add arrow and Enter navigation on the main, Roman and chapter pages. | DOS persists additional menu state. No chapter arrow selection was observed in DOS. Older unlocks alone cannot establish wins. Test [fresh choices, sparse profiles and restarts](M010_ROMAN_VERIFICATION.md), locked regions, completed markers, empty and damaged slots and return. |
| D49 · menu display | Present loading art at 640 × 480, rotate eligible pictures by launch count and use X11 status. Omit DOS memory reporting. The [display correction](DISPLAY_VERIFICATION.md) restored actual mode-dependent game rendering and persisted the selection. | DOS uses timer-selected loading pictures. Check the original menu, camera center, pointer transforms and save bytes. |
| Display extension · optional | Extend the world at 854 × 480, 960 × 540 and 1280 × 720. Repeat VGA mask segments. Scale the final image in a resizable window or desktop fullscreen. | Gold supplies no matching widescreen mask. Sharp fit treats 854 × 480 as nominal 16:9, a 0.078% adjustment. Integer scaling keeps square pixels. Only explicit stretch allows unrestricted distortion. Confirm matching view centers, retained fog and exact 2× pixels. |
| D50 · available starts | M010 used a single settlement. M013 supersedes the player and rule restrictions in D76. Intro and Credits remain disabled. Bound the picker at its last scroll page. Permit keyboard selection and compatible plain SWD identifiers. | Players can choose map and starting inventory. No local SWD sample established full compatibility. Check the original file categories, stock cycle, malformed maps, menu cancellation and equivalent CLI starts. See [startup evidence](M010_STARTUP.md). |
| D51 · audio clock and effects | Miles uses driver timing and some cues share random calls. Use a frame clock, a private effects stream, bounded deduplication and UI priority. | No tick or RNG feedback. At high speed sounds can be suppressed or missed. See [measurements](M011_VERIFICATION.md). |
| D52 · audio controls | Gold gates F8–F12 and Alt+Q on UNPAUSED. Allow access during player pause. Shift+F8–F11 retain provisional orders. Shift+F12 reloads host-only TOML. | No gameplay command or implicit resume. The original installed help describes DOS bindings. Check pause, load, restart and cancellation. |
| D53 · synthesis | The installed Miles Sound Blaster driver points to SETT_SND. Use its external patches with independent two-operator mapping. Optional OPL3 and FluidSynth are explicit preferences. | Pitch, voice stealing, panning, level and bank fallback can differ. [Playback guide](M011_AUDIO.md) records the policy and evidence. |
| D54 · worker safety | Gold can discard a load, order a random walk or kill a lost worker. Return displaced people with their equipment and cargo. Allow successive rescue legs and an interrupted interior load to wait until the next 240-tick boundary for a rebuild. | [Recovery tests](M012_RECOVERY.md) cover reconnecting, returning without rebuilding, blocked admission and long journeys. Congestion can persist. |
| D55 · demolition, revised in M013 | Release unfinished sites immediately. For completed buildings replace the old instant clearance with the Gold fire and ash countdown. Permit passage through ashes and hold construction, road placement and adjacent building clearance until the last visit. | Gold recalculates at final clearance, but a separate site refresh may ignore ash earlier. The explicit hold protects the site in the native on-demand queries. Verify both visit extremes, helper visibility, rebuilt sites, stock and worker recovery. |
| D56 · depot decisions | Use available, unreserved local kits and safe arithmetic. Limit outstanding goods exports at a busy gate, avoid export loops, retain the M012 policy-derived page toggle only for previously stamped orders and keep previously sourced orders. | Compared with Gold, export cadence and the recipient of an interrupted load can change. Test competing kits, a stopped paid batch and blocked transfers. See [management](M012_MANAGEMENT.md). |
| D57 · specialist orders | Resolve orders on a 16-frame pulse with stable IDs and command order within the flag queue. Gold ages and ranks mixed requests in a bounded pool. Reserve dig targets and filter unreachable candidates within a bounded field search. A lost flag terminates the job even during digging. Import simple signs with minimum size and a fresh lifetime. | Competing launches, candidate sequence and RNG consumption may differ from Gold. Check repeated orders, simultaneous surveys, lost routes and [migration](M012_EXPEDITIONS.md#compatibility). |
| D58 · exploration, revised in M013 | Retire the native current-observer requirement. Use permanent explored nodes for live detail and targeting. Respect Aufklärung and leave standalone sandbox maps open. | Gold stores triangle coverage. Check node-edge approximations, scout departure, ownership changes, restoration and [ordinary mouse attacks](M013_PLAYTESTING.md). |
| D59 · military | Use validated per-post attack quotas, stable distance and node order, one melee per target and a fixed rendezvous for field defense. No stale-target attack. Soldiers in transit follow the existing journey model. | [Field defense](FIELD_DEFENSE.md) now walks Gold rings for every owner. Only the leading attacker can call an interceptor. Native routes, pursuit and combat timing can differ. Tests cover strength preference, reserves, return trips and compulsory doorway defense. |
| D60 · player panels and navigation | The [construction correction](M012_CONSTRUCTION_WINDOWS.md) retired the hover counts, progress bar and automatic workplace transition. In the campaign register, aim twelve steps along the chosen heading, then use the existing reachable-port search. | Full site crops match the documented DOS samples including hover. Some controls are unavailable. The [fleet check](M012_VERIFICATION.md) verifies ship identity and landing cargo, leaving course choice and recall provisional. |
| D61 · warehouse personnel | Gold checks flag capacity across both voluntary export turns in `INVENTORIES::SendOut`. Apply capacity and outstanding goods reservations only to goods exports. Keep a physical outbound worker and an independent inbound walk. Converting a local harbor builder leaves exactly one builder for embarkation. Ordinary Gold recruitment already ignores the eight-slot limit. | Workers can leave an exporting depot sooner. Goods still need a genuine slot. See [binary and source evidence](M012_DISPATCH_EVIDENCE.md) and [full-flag, concurrent return and save checks](M012_VERIFICATION.md). |
| D62 · traffic scheduling | [Gold orders](M012_ROAD_USAGE.md) use a ranked subset. The native 16-frame pass visits eligible improved roads by stable road ID after ordinary carrier requests. A missing donkey assignment is a standing request. Reuse physical displacement and recovery on splits. | Competition for one exit and split reassignment timing can differ. Verify a busy exit, exhausted stock, eight occupied slots, a single pack debit, both loads and removal. Exact equal-priority arbitration remains open. |
| D63 · animal movement and presentation | [Gold movement](ARCHAEOLOGY.md#production-and-wildlife) can exceed its 20-entry direction array. Store weights per direction instead. Use stable actor IDs, the existing hunter claim boundary and separate presentation phase inputs. | No overflow or rendering RNG. Movement changes the simulation RNG sequence relative to M012. Hunt targets may pause earlier than in Gold. Flag IDs and fleet indexes approximate original visual offsets. Test rest, movement, shooting and resume. |
| D64 · legacy campaign resources | [Shared resource evidence](ARCHAEOLOGY.md#shared-world-and-campaign-presentation) requires one amount per node. Import earlier independent withdrawals cumulatively and stop at zero. Retain all previously produced goods. | A previously contested deposit may run out sooner. The migration and two-player extraction tests verify the last unit is consumed once and resource class is preserved. |
| D65 · interrupted reinforcements | Check the next road edge on the soldier's own network and the current owner of its destination. On loss, use the existing physical return path from the current node with the same rank. | Replaces indefinite waiting by rivals. Gold's exact interrupted soldier timeout and fallback store choice remain unverified. Test both destination loss and a broken route. |
| D66 · contested destruction | Mirror new fires in each settlement view unless an existing structure, road or flag conflicts. Keep a captured garrison. Reuse evacuation and demolition for exposed workplaces after loss of an influence origin. Retain protected gates, loads, active shipwrights and contested targets. | Gold replaces the captured gate and also removes foreign roads and flags. Native player economies remain separate. Full takeover and severance of every border crossing are open. Check both players’ site queries after capture. |
| D67 · occupation playback | Sample each inbound journey at its existing 16-tick pace with the same signed position calculation as ordinary workers. Keep stable dispatch order for shared destinations. | Fixes node jumps with unchanged checkpoint bytes on the private replay. Exact Gold gate speeds and separation within a crowd remain unverified. No host-frame interpolation or additional scheduling rule. |
| D68 · window lifetime and modal safety | Identify native inspections by location and current building or depot identity. Shield the whole desktop during a demolition or quit question. Only invalidate the affected inspection and its own confirmation. | Gold uses numeric building IDs. `DESKTOP::CloseBld` can also close an unrelated demolition question. Keep independent native dialogs safe when an object disappears. Compare overlapping windows, input during removal, capture, normal dismissal and loading. No serialized desktop state or gameplay change. |
| D69 · military window rank order | The recovered Gold window traverses ranks from private to general. Show generals first at the player's explicit request. Group all stationed soldiers in one read-only view, keeping Gold icons, spacing and tint. | The order changes only in the window. Installed icon comparisons check descending groups and unchanged simulation state. The DOS observation used a single rank. |
| D70 · garrison response | Gold reviews up to 40 records every 32 frames. Reconcile changed occupation bands at the command tick and keep the regular pass for retries. Drop the native one-success limit and the DOS batch ceiling. Recompute shortages from current journeys, serving the least committed posts by stable flag ID at available stores. Gold has a separate order scheduler. | Earlier departures and altered competition for stores can change later outcomes relative to older binaries. Keep normal travel, destination checks and the last soldier. Version 6 stores additional troops by rank, so an equal-rank reinforcement leaves before the numbered resident. [Tests and timings](M013_VERIFICATION.md#military-occupation-and-selection) cover both preferences, reserves, disconnection, repeated commands and restoration. |
| D71 · Desktop bindings | German Gold C and S are independent and pause-gated. Preserve native held-arrow panning, paused inspection, Ctrl+S/Ctrl+O file access and the five requested V speeds. F6 remains the existing water-road shortcut on the single-pointer desktop. The DOS second-mouse reopening operation has no native equivalent. | M remains the menu with diagnostics enabled. Gate manual building and freight shortcuts behind F3 and Shift in interactive play. Verify all four label combinations, H/B, paused commands, file shortcuts, overlapping panels and anchored scrolling. |
| D72 · Productivity history | Use deterministic native flag order for the pairwise averages. Count active shipwright board journeys on work visits. Credit output dispatch and away visits without inserting a final empty-output visit into the native batch scheduler. Native versions 1–6 have no saved player sample. | Percentages can differ after staffing, output return or a legacy import. Older saves retain workplace counters and use zero for missing history until the next sample. Keep work cadence and gameplay RNG independent of the display. Test exhausted, idle, stopped, staffed and restored sites. |
| D73 · Export eligibility and recovery | Preserve D56 preflight. Pass over an unreachable or refused choice in the same warehouse turn. Exclude another exporting depot from deliberate personnel transfers to prevent cycles. Ordinary returns check only Stop. Gold can send first and seek a store later. On demolition prefer a reachable accepting depot immediately, otherwise keep the load in hand or on its flag until a new order. | Competition, dispatch time and the first recipient after demolition may differ. No freight bypasses the gate, carrier or flag. Test all items, all-refusing stores, cut roads, in-transit edits, the ninth blocked product, reserves and the [training route](M013_VERIFICATION.md#building-information-and-warehouse-management). |
| D74 · Historical statistics | Use bounded 40-point series, wider interval counters and a shared settlement census at the end of each due tick. Keep the Gold periods and coarse cap. | Same-tick recruitment, projectiles or AI can move a count across one sample boundary. Import old sessions with no fabricated history. Check all four periods, mid-interval resume and screen independence in [the history tests](M013_HISTORY.md). |
| D75 · Mail and saving | Keep location and image identity after demolition. Stamp read, delete and host save reminders. Restart the host interval only after successful replacement or load. | A failed write cannot silence a later reminder. A notice due after the autosave check appears at the next command boundary. Verify filter changes, held clicks, missing subjects and replay. See [Post](M013_MAIL.md). |
| D76 · Single-player setup | Replace D50's single start with a validated roster and a recorded shuffle seed. Keep native installation and save validation. Reuse the campaign planner and omit the DOS memory estimate and second mouse. | Exact random permutations can differ from DOS. The M013 evacuation follow-up checks all three store kinds on loss. Compare team boundaries, start identity and computer profiles after restoration. See [Freies Spiel](M013_FREE_PLAY.md). |
| D77 · Personnel exports | By request, check mixed and worker exports every four frames, skip unusable categories and favor the other category after a departure. Retain the single physical gate, D56 and D73. | Gold alternates on the 48-frame pass even when one category is empty. Competing orders and later economic outcomes can differ. Check the [departure measurements](M013_PLAYTESTING.md), simultaneous freight, stock and worker identity. |
| D78 · Expired reminders | Remove save notices and pending warnings on a successful manual or automatic slot write, retaining unrelated letters and serials. | Gold resets warning timing before I/O. Deletion of delivered reminders was not established. Test cancellation, failed replacement, both intervals, immediate Post refresh and reload. |
| D79 · Display cadence | Gold has independent cursor callbacks. Keep the original software hand, poll after sleeping and sample the free hand again before drawing it. Yield between ticks while retaining debt. Scale the completed image with integer OpenGL sampling or use shared X11 images and minifb fallback. | The host caps at 60 Hz. Slow steps and uploads can still delay input. Compare exact scaled pixels, callback handling, drag anchors, pause and accelerated replay. [Timing investigation](M013_PERFORMANCE.md) separates X11 readback from physical latency. |
| D80 · Freight recovery | Supersedes the demolition preference in D73 and the unsent coin exception in D56. Use the actual deposit flag, including local demand. Release disconnected source reservations and repair older stranded orders after validation. On edits check for missing routes beyond the two endpoints. Keep carried stock through road removal and keep local warehouse collection gate-limited. | Gold can destroy interrupted cargo and deliver directly into a local store. Native reservation release, competition, porter timing and later production can differ. The existing land-only search and absence of a military threat bonus remain limitations. Verify [two Roman III deliveries, interrupted handoffs and repeated cuts](M013_FREIGHT.md). |

Missing systems are milestone gaps. Record a new entry before deliberately changing a gameplay rule. Include the observed issue, alternatives, expected player impact, a regression test and any uncertainty.

## M016.8 follow-up · Construction and forestry

The [AKARTE06 playtest](PLAYTEST_AKARTE06.md) introduces two intentional
gameplay changes in campaigns and Free Play. The
[original site test](ARCHAEOLOGY.md#foresters-and-new-garrisons)
leaves a gap beside a forester's hut. Allowing planting to its west,
northwest and northeast fills that gap without relaxing the farmer's
site test. Newly completed human garrisons start with coin deliveries
off so the player can reserve coins for the Academy. Previously every
new post accepted coins immediately. Native tests cover planting and
both switch states across saves.

If a non-Roman construction icon is missing, the gallery fits the
national map building inside the button. A matched DOS comparison
of these sites and windows remains open.

## M016.8 follow-up · Academy funding

The [coin allocation review](M016_8_COINS.md) extends the blocked default
to newly completed computer posts and to captured posts for every new
owner. Gold normally enables new posts. Captured stock survives, and
restoring a saved switch leaves it as set. A computer may opt in using
the normal control. Its existing low-stock rule now includes watchtowers
and fortresses. This can delay local promotions and change later decisions.
The [Gold handlers](ARCHAEOLOGY.md#foresters-and-new-garrisons) still
inform ordering and delivery. The Academy and its funding policy are
native additions.

## M013 · Scrolling and capture latency

* **Engineering deviation.** Share projected terrain corners and restrict
  redraws on sight changes. Use an exact integer reciprocal where its
  rounding bound holds. Build the same ordered territory overlays from
  temporary indexed cells when occupation changes. Keep the 8 Hz command
  sequence, military rules, saved state and software hand. See the
  [profiling and equivalence checks](M013_SPIKES.md).

## M013 · Conquest and engagement timing

* **Cross-player scenery.** Gold has one physical map. Native saves
  store each settlement's edits separately. A [derived view](M013_ROAD_OCCUPANCY.md)
  reconciles earlier clearances with live growth and preserves active
  structures. Old files lack timestamps for contradictory edits.
  Resolving these conflicts deterministically is an engineering choice.
  Future routes and resource use can differ from the affected build.
* **Follow-up attacks (D59, D70).** A sortie opens a vacancy as soon as
  the soldier leaves the roster. Keep the existing warehouse response
  before any casualty. A player can send another wave against the same
  defender during the march or duel. Each order uses the current garrison
  and attack quota. Replacements count only after arrival, so shorter
  supply routes can sustain an attack. Gold counts soldiers expected back
  from sorties in its occupation total. The native response deliberately
  fills these vacancies sooner. Computer launch policy is unchanged.
* **Defender on duty.** Gold takes the defender out of the roster at
  the gate. The native quota counts the defender as the one soldier
  kept on duty. Subtracting another soldier before applying the
  percentage would reduce counterattacks. Reserve the actual fighting
  rank when selecting troops.
* **Captured garrison capacity.** Honor warehouse journeys already
  committed to the new owner, including a dispatch during a follower's
  entry step. A surplus soldier returns from the gate with the same rank.
  This resolves a native overfill. The precise DOS ordering remains open.
  See [source evidence](ARCHAEOLOGY.md#follow-up-orders-and-the-soldiers-at-the-door)
  and the [regression checks](M013_FOLLOW_UP_ATTACKS.md).
* **Corrected defect.** Claim-only conquest left the building and its
  network in the losing economy. The owner now changes in the simulation,
  and other economies see physical obstructions through a derived index.
  The independent Rust data layout and new local identifiers are deliberate.
  Keep stock and rank accounting separate from worker identity. The
  marching orders still carry ranks and allocate a new workplace ID on
  occupation. A continuous personal ID across a sortie remains unresolved.
* **Deterministic interpretation.** Resolve one pair per target. Let
  the first soldier reaching a free gate engage, preserving dispatch
  order among the others. Retry a crossing obstruction after the
  original 20 blocked checks using the current terrain search and
  occupied approach vertices. Gold also checks for nearby opponents
  during a march. Independent passing columns do not initiate all of
  those spontaneous fights yet. Use 16 logical ticks per approach step, eight for readiness
  and exchanges and twelve for a fall. The shorter reaction holds its last
  frame and longer reactions end at the next attack. These choices follow
  the current journey cadence and measured script lengths. The precise
  Gold scheduling, facing changes and collision resolution need direct
  comparison. Resolving the alternate miss in gameplay changes the draw
  stream relative to the old abstract battle. Old replays can diverge.
* **Presentation.** Crossing activity and staffing drive the installed
  door overlay, alongside existing depot and production rules. Exact
  frame thresholds remain open. Observation follows visible worker IDs.
  Rank-only marches are visible but lack individual follow targets.
  Fast playback may pass a sound-bearing frame between two renders.

## M013 · Pennants and storage loss

* **Presentation.** Use the stable entrance ID for the pennant phase of
  a workplace and zero for the HQ. DOS uses its building pool index.
  Frame order, relative phases and offsets agree. Absolute phases can
  differ after creation or transfer. The host does not emulate DOS
  low-memory frame reduction or torn scanlines.
* **Evacuation.** Keep an inactive record for player identity after HQ
  destruction. The physical building, gate service, stock and influence
  are removed. A native reserve held outside the free stock is released
  exactly once. Workers in physical transit retain identity and loads.
  Gold's conversion of some carried-job forms to a base job can discard
  a ware. Native cargo recovery retains the lot and never creates an
  additional helper from a porter token. A stranded worker carrying a
  load waits for recovery instead of dying with that lot unaccounted for.
* **Routing and timing.** Use a bounded search for an admitting,
  reachable gate rather than reproducing the nearer-island failure in
  Gold. One shared search is allowed per 24-frame interval in stable
  settlement and worker order. Draw the lifetime at the first idle
  decision. Original pool traversal, time of the draw and initial facing
  can produce different paths, survival and subsequent RNG outcomes.
  Older replays involving displacement may diverge. Existing physical
  return trips use the native road and recovery logic.
* **Decay.** Use sparse scheduled row visits. The first visit is strictly
  after placement. A same-frame DOS growth pass might count one visit
  sooner. No independent cosmetic lifetime is introduced. See
  [verification and scope](M013_RECONNAISSANCE.md).

## HQ entrances and objectives

**M013 decision.** A hostile HQ loss always removes its entrance and
incident segments, including when a second garrison protects that tile.
The explicit project requirement resolves an uncertain overlap case.
The reconstructed land-release path tests ownership and border status.
It does not establish unconditional flag removal in protected territory.
Ordinary warehouse demolition still permits a separate flag to survive.
Only cargo actually at a lost junction is charged there. Carried goods
are handled by normal route recovery.

**Evidence and limits.** The native claim solver uses strength and
incumbency for equal influence. Gold replays nearby sources by occupation
order. Close contested boundaries can differ. The native inactive-side
bit is derived after territorial losses from remaining completed buildings.
This is an engineering interpretation of the original building totals.
The World campaign treats a lost human HQ as defeat and avoids granting
a successor to a losing human when a computer wins. Exact notification
timing and multiplayer elimination remain open. Roman objectives continue
through the script. Existing valid saves retain their serialized state.
Already demolished buildings cannot be reconstructed from past snapshots.
See [evidence](ARCHAEOLOGY.md#m013--hq-loss-and-the-roman-ii-catapult)
and [verification](M013_SAVE_INTEGRITY.md).

## M013 · Competition for a warehouse exit

**Intentional engineering deviation from Gold, revising D70.** Keep
the immediate command response and retry staffed posts at frames 12
and 28 of each 32-frame period. Gold can enqueue several soldier orders
on a single review. Native demand is computed from real occupants and
journeys. A previously busy store can now send a soldier in the unused
part of its cycle. The first step also excludes competing departures,
including explicit transfers. Promotion timing, travel and admission
of returning settlers are unchanged.

**Intentional engineering deviation for ordinary orders.** Rotate first
access by simulation tick and let other ready work use every unused gate.
The two-pass turns span a typical exit crossing. Two of seven turns go
to road workers since a delivery also depends on staffed roads. Gold
ranks individual orders in a bounded pool. Native sites share the existing
freight queue, with one reachable construction request kept pending and
stable flag order across board and stone demand. Gold can request the
full cost on finding a builder source. See the [source trace](ARCHAEOLOGY.md#m013--the-warehouse-exit-and-the-roman-iii-fortress).

**Impact and checks.** A porter can leave before the next specialist,
and an expanding road network may accumulate unfilled segments. Event
order, later combat and old replay outcomes can change. Restore retains
the saved journey, worker and ware identities and uses the same scheduler
as uninterrupted play in this version. See [the two openings, Roman III
and the Free Play checkpoint](M013_DISPATCH.md).

## Intermediate shipping milestone · Revisions to D60 and D61

* **Shore work.** Authorize a debit only for an achievable dispatch.
  Check reachability and competing workers before choosing a shore.
  Finish the committed product when the selector changes. Put the
  launched ship on adjacent open water. The candidate order, period
  before the first board and first ship position can differ. See
  [shipyard evidence and checks](M013_SHIPYARD.md).
* **Geometry.** Retire the twelve-step aim in the register. Compare
  hexagonal sectors on the map from a fixed origin. Do not retain the
  reconstructed search cursor's displacement during a coastal probe.
  End on reachable all-water vertices on ring two instead of moving
  the vessel onto an adjacent mixed shore. The final visible offset,
  travel time and choices between competing markers can differ from
  Gold. Count each marker once, avoiding repeat sightings after two
  wraps on very small maps. Test the six sector boundaries, a wrapped
  water route, multiple components and Roman IV landfalls.
* **Assignment and failures.** Use native reservation IDs, oldest
  unmet requests, stable ties and a shared cargo limit. Keep idle ships
  in place. Do not recruit during candidate scoring. Recheck on pickup
  and retain loaded goods and people on failed delivery. Return a
  canceled expedition to the nearest reachable friendly harbor by water.
  Loss of its original port cannot consume the load. Gold's idle moves,
  proportional allocation and some stranded states can differ. An
  ordinary stock admission ends the active ID and a new hire gets a
  new one. See [interruption and conservation checks](M013_MARITIME_LOGISTICS.md).
* **Register names.** Assign the 39 installed names in launch order.
  Starting with the fortieth ship, display the first name followed by
  2, 3 and so on. This keeps ships distinguishable without drawing
  from the simulation RNG. The original order and overflow convention
  remain unverified. Only the displayed name depends on this rule.

The entrance correction and national uniform fix restore the intended
selections. Neither changes the road builder or the military state machine.

### D81 · Player-defined maritime service

**Explicitly authorized gameplay and presentation deviation, 26 December
2026.** The [Gold scheduler](M013_TRADE_EVIDENCE.md) chooses freight
destinations. Players may now create [two-port routes](M013_TRADE_ROUTES.md)
through **Handelsrouten** on ships and in the ship register, choose goods
or workers independently per direction, set optional ceilings and
departure conditions and dedicate ships. The German editor, actual
cargo totals, assignment and status fields are native additions.
The design takes the idea of player-defined connections from Anno.
The 40 places, sailing pace and expedition supplies come from Gold.

The first route controls ordinary freight on its sea. Suspension retains
that control. Deleting the last route there restores automatic dispatch.
This prevents unrelated demand from moving excluded goods or taking a
dedicated ship. The trade-off is that an island previously supplied
automatically may need another explicit route. Partial shipments do
not require a receiving order. A full leg with any unrestricted item
waits for 40, otherwise for its finite total. Existing workers can
travel individually up to the space left. No recruitment occurs while
scoring. Ships can stay at the last dock when both legs are empty.
Import history suppresses repeated automatic re-export around a loop.
See [campaign, mouse and synthetic checks](M013_SEAFARING_VERIFICATION.md).

### D82 · Landkarte and harbor lights

**Intentional engineering deviations, 26 December 2026.** The
[original click path](M013_GOLD_MINIMAP.md) leaves the selected point
28 pixels to the right of center on even rows and 56 on odd rows.
For accurate navigation between ports, center the actual graded node
with its row stagger. Keep the original rectangular sampling, center
arrows and clipping. Keypad 5 follows the existing single-desktop
convention for the second player's Post shortcut. Gold directs it to
the second desktop. L remains the primary binding.

Apply the persistent native discovery mask from D58. The frontier
can differ from Gold's triangle mask. Stop refreshing after completing
a sweep without a new tick. The camera marker remains independent.
Keep the [harbor light](M013_HARBOR_BEACON.md) on the existing stable
entrance ID and saved tick phase. DOS uses a building ID and its own
animation counter. Neither the low-memory reduction of animation frames
nor the low-memory exclusion of the magnifier applies to native play.
See [wrapped navigation, visibility and continuation tests](M013_SEAFARING_PRESENTATION.md).

### Bottom toolbar input timing

The [presentation correction](M013_VERIFICATION.md#bottom-toolbar) retains
the existing native Bauhilfe toggle on mouse-down. Gold sends the command
on release inside the button (`game/controls.cpp:216–237`). Dragging out
before release can therefore leave different map markers. The temporary
highlight follows the Gold press and release sequence in both cases.

## M014 · Display sampling and recovery

**Intentional engineering deviation, 26 December 2026.** The native
display samples an already committed civilian walk between the 8 Hz
ticks. Gold's signed projection, discrete animation and speed debit still
define each tick. The display interpolates the two projected endpoints
in sixteenths, rounding once per axis. This adds no history buffer or
extra tick of input delay. A turn, a pickup, an idle actor and a missing
next step cannot generate a speculative leg. The first debit can still
be visible and nearest-pixel motion can repeat. The [movement tests](M014_VERIFICATION.md)
compare a held pose, delayed history and bounded forward sampling.
Exact DOS subframe equivalence remains unresolved.

**Intentional native recovery policy.** Keep the existing reconstruction
grace and displaced-carrier rules. A returning worker holding a load
at an admitting home gate with eight occupied slots can look outward
in bounded land walk order. Require a real vacancy and either an
unassigned load, its target, or a feasible onward freight path. Walk the
actual steps and retry placement at flags. A candidate is never a capacity
reservation. A full chosen flag can require another trip. A failed search
keeps custody. A free home slot wakes the actor immediately, otherwise
use the existing revision, management and periodic recovery checks.
Ordinary carriers still wait or exchange on their own segment. Indoor
porter tokens cannot use this detour. The change can alter the delivery
and later actor order in formerly blocked games. It does not authorize
a new good, storage slot, transport rule or change to a ship's schedule.

The derived adjacency, component labels, heaps, generation tags and
outdoor scratch replace internal search representations. They must retain
exact native route and supplier decisions. A disconnected failure now
reports zero expanded vertices. No new save field or gameplay RNG draw
is needed. See [Gold evidence](ARCHAEOLOGY.md#m014--routing-and-motion).

**Intentional engineering deviation.** The [frame cost follow-up](M014_FRAME_COSTS.md)
uses ordered scratch storage during conquest, smaller terrain redraws,
incremental texture and light sampling and an occupied-tile list during
interpolation. These change computation
cost only. The acceptance checks compare the capture ticks and encoded
saves, rendered pixels and animation cues. No simulation work is deferred
to a later tick to meet a display budget.

**Intentional engineering deviation.** [M014 pacing](M014_PACING.md)
moves the final lookup to the optional GL presenter. Readback checks
preserve the native CPU colors and scaling. The worker search also
rejects a fixed goal with no possible last step before allocating or
clearing its search queue. This happens after selection, preserving
the draw, failed attempt, blocker and retry schedule. No new rule
excludes water or other closed destinations.

## M014 · Ordered maritime routes

**Authorized gameplay extension.** Gold selects freight automatically.
The [manager](M013_TRADE_ROUTES.md) offers one chart with named harbors,
routes and ships, numbered calls, editable cargo by receiver, explicit
assignment and departure policy. The first committed route on a sea
takes over automatic ordering. Drafts have no effect. Other seas and
expeditions keep their schedulers. Through loads occupy the same 40
places and keep their original receipts. Inland orders protect finite
shipments from unrestricted dock supply. A site may occur once in each
cycle. Stop numbers on screen are positions. Stable IDs preserve intent.

**Intentional engineering deviation.** The host can replace a live world
from a native slot after full candidate validation, including a different
terrain set or session. The strategic chart can fit the fleet and place
its seam away from the busiest ports. The resolution selector includes
1920×1080. See [verification](M014_MARITIME_VERIFICATION.md).

## M014 · Manual vessels

**Authorized gameplay extension.** Gold makes the freight decisions.
The [individual ship window](M013_TRADE_ROUTES.md#one-off-transport)
adds explicit loading, a single destination, optional discharge, partial
unloading and dedicated idle ships. It shares the verified 40 places,
inventory and navigable sea with ordinary shipping. Existing expedition
actions remain in the register. A direct order can leave the other
vessels on automatic freight. There is no implicit return trip. A busy
ship must finish its commitments, and manual cargo must be discharged
before assignment. A refused load stays aboard for a player decision.

**Presentation extension.** Ship clicks open the compact ship window.
The register links back through its cargo button. Both shipping workflows
start from the ship window. The register also opens the route manager
directly. The harbor keeps Gold's stock tip at y=305 and both rows of
controls. An extra 26 pixels below them hold the name editor button. Names
can be reset and are keyed by site, ship index or route ID. The route
action row uses the regular installed font at every supported size.
See [original capacity evidence](M013_TRADE_EVIDENCE.md) and
[verification](M014_MANUAL_VERIFICATION.md).

## M014 · Independent production inputs

**Intentional engineering deviation from Gold and revision of D28.**
Gold selects a single least-filled input on its 240-frame order scan.
For top-ups, an outstanding order can block the whole workplace.
On the [Roman IV road to the smelter](M014_REPLENISHMENT.md) a single
ore journey spans several such scans. The initial M014 correction
checked independent production inputs on each 16-frame order pass.

**Authorized gameplay and engineering change.** The
[follow-up](M014_CONTINUOUS_SUPPLY.md) checks changed demand on even
frames. Independent gates launch freight together on the existing order
turn, revising D35. One ordinary unsent industrial request stages at
each store. Earlier loads can still be on the road. Mines request up to
two meals across the alternatives, preserving older holdings and the
existing choice at consumption. Scheduled ship pickups leave connected
workplaces their uncovered requirements. Automatic shipments for a
specific workplace cover input slots before physical discharge.

An uncovered input precedes a top-up. Prefer staffed sites, distribution
and fill score, then an observed input block, with rotating ties.
Protect unpaid boards for reachable construction. These choices can
change delivery order, productivity and the rate at which stores run
down. They leave recipes, capacities, consumption timing, exit and
carrier mechanics, coin orders and defensive stone orders intact.
See the [Gold evidence](ARCHAEOLOGY.md#m014--warehouse-pull-and-harbor-controls)
and [other engines](M014_WIDELANDS_COMPARISON.md#production-input-queues).

## M014 · Ship portraits

**Requested presentation change.** Center the visible ship on the
register parchment. The original [fixed hotspot](M013_TRADE_EVIDENCE.md#ship-portrait-alignment)
left the hull high and to the right in native play. Reserve space below
for the existing sixteen-place rows, from the bottom up at 12 pixels
apart. In the individual vessel view, center the ship between the
activity and port labels. The installed sprite, size, inventory counts,
world position and map projection stay unchanged.

## M014 · Waterway service

**Intentional engineering deviations.** [Gold evidence](ARCHAEOLOGY.md#m014--boatmen-on-short-waterways)
shows an origin order and a change of shore after an unsuccessful search.
Check the opposite shore in the same recruitment pass when the first
has no reachable equipped supplier. Preserve the selected store's gate
and ordinary stable source ties. Reserve by withdrawing the worker and
boat together only at departure. A boat waiting on a different freight
order cannot also leave with a worker.

Gold's ware search allows water and charges an idle penalty. The requested
native behavior admits only staffed crossings to economic routes. This can
send a load on a land detour before deployment. An arrival reconsiders
waiting loads and production demand. Workers, soldiers and animals still
require land. No ship or shipping order is allocated.

A demolished crossing retains its last physical leg for the boatman only.
Finish the current step and row to the nearest end with a return route,
breaking equal distances in construction order. Prefer a surviving flag
when no store is reachable. Keep the same cargo, honor flag capacity and
restore equipment only after actual warehouse entry. A stranded equipped
helper keeps custody and retries instead of expiring in open water.
The [M014 checks](M014_VERIFICATION.md#waterway-regression) cover
interrupted approaches, service, returns and restored cargo.

## M015 · Catapults

**Intentional gameplay change.** The original bounded military search
could stop after five posts and an own pick could abort the attempt.
Search the complete 12-ring disk, exclude own buildings before the draw,
deduplicate wrapped positions and retain the original one-draw indexing.
Distant posts can be selected even in a dense frontier. A lone foreign
post is never masked by friendly ones. Defend ownership again at impact
so a change of hands or drift cannot destroy the shooter's own post.
Alliance independence itself is verified Gold behavior. See
[the evidence](ARCHAEOLOGY.md#m015--catapults).

**Intentional engineering deviations.** Apply M014 continuous input
supply to ammunition, retaining physical travel and construction demand.
A stocked route can now sustain fire with several incoming stones.
Use a dynamically sized set of active shots, stable player and entrance
order, short wrapped direction and projection, and fractional display
samples. Simultaneous hits read the updated map. The border pass sees
the complete volley. No DOS allocation limit governs shots.

Gold has a single map-object slot. Native settlements have separate
overlays for local roads and objects. A landed decoration is mirrored
and replacements clear the other copies within the same tick.
[Placement and restoration checks](M015_VERIFICATION.md#impact-and-population-audit)
cover this representation. The fixed stone graphic, permanence and
absence of a dedicated sound follow the original handlers.

If a target burns during a duel, settle a committed fall once and recall
survivors from the field or gate. Gold can leave paired fighters engaged.
The native policy avoids a dangling battle for a nonexistent target.
Keep a resume button solely for catapults stopped in older native saves.
Retain existing paid, delayed hits from those saves with their original
deadline and ownership guard. Do not infer missing misses or create stock.
[Regression checks](M015_VERIFICATION.md) exercise these boundaries.

## M015.5 · Interface size and translation

**D79 follow-up.** Fullscreen OpenGL requests synchronized swaps. While
the driver paces frames, the host enforces only a sustained 60 Hz ceiling.
The request can add input latency through the driver's swap queue. The hand
still uses the latest pointer sample in software. The [timing report](M015_5_FRAME_PACING.md)
measures completed host submissions. The [worker and display audit](M015_5_PATHFINDING_AUDIT.md)
moves the remaining synchronized wait to submission. It can add time
between sampling a pointer and displaying it. Physical input latency
remains unmeasured. The panel cache, terrain checks and first-leg freight
queries are native implementation choices. They introduce no new worker
priority, route limit, acceptance rule or retry interval.

**Intentional presentation changes.** Automatic sizing uses a 480-line
reference desktop instead of shrinking the controls at higher game
resolutions. Optional relative factors, fixed size and language selection
share the original option panels. Full-width masks repeat their straight
interior sections. The launcher retains its original canvas. These settings
are per host. They do not appear in command streams, campaigns or saves.

Primary controls keep the normal face when a label is long. The UI can use
wider columns, balanced lines or a small reduction in inter-glyph spacing.
The legacy compact face still serves numerical and secondary roles. Live
language changes retain the game and use an independent original text source
when available. Newly supported Latin name bytes use existing name storage.

The corrected ornament positions follow Gold. The built-in theme assigns
the same art to every nation. No new national appearance, brightness filter,
terrain lighting rule or gameplay rule is introduced. See [source evidence](ARCHAEOLOGY.md#m0155--edition-and-desktop-evidence),
[layout](M015_5_INTERFACE.md) and [verification](M015_5_VERIFICATION.md).

## M015.6 · Independent world scale

Players can change the world scale at the pointer or viewport center.
The default remains 100%. Drag displacement keeps its on-screen response.
The Landkarte uses a wrapped footprint at changed scales and on chart hover
at original scale. The trade chart has no such overlay. This is a deliberate
addition to the [Gold controls](ARCHAEOLOGY.md#m0156--world-view-and-input).

A reduced sprite pixel selects a covered source index with priority for
owner colors. This can thicken a narrow feature. Terrain and roads use
map-locked point samples. No simulation object, frame, scheduler or map
coordinate is simplified. See the [rendering decisions](M015_6_CAMERA_ZOOM.md)
and [controls and regression checks](M015_6_VERIFICATION.md).

The [follow-up](M015_6_RENDERING_PROFILE.md) changes the cost of those
steps. A conservative occupancy filter and a bounded cache of indexed
terrain leave the visible result unchanged in the paired captures.
They hide no class of object and carry no authoritative state.

## M016.1 · Permanent computer alliances

**Intentional engineering deviation.** Gold's conventional dispatch can
invoke a broad `Unally` even after a candidate filter. See the [source
trace](M016_1_GOLD_AI.md#alliance-boundary-for-all-m016-work). The native
engine at M016.1 permitted secession only after validating an explicit
human order in a free game with nation teams. [M016.8a](M016_8A_VERIFICATION.md)
also handles human attacks on one-way campaign partners. All remaining computer pairs keep
their links. An AI in any slot must refuse an allied conventional target.
Neither AI pressure nor M015 friendly fire, demolition or territorial
loss changes diplomacy. The [regressions](M016_1_VERIFICATION.md) cover
these consequences and native restore.

**Original behavior restored.** Active nonhuman World slots begin
allied, including on rebind of an earlier native save. This can change
which HQ the planner aims toward. No new command, wire field, reciprocal
Roman bit or siege rule is introduced.

## M017.1 · Optional Cozy artwork

The revised roadmap authorizes one new launcher option and an explicitly
selected visual pack. Original stays selected on a fresh launch. Cozy
paints a repeating projected meadow, steppe and sand, with continuous
light and independent masked shadows. M017.1b adds transparent colors,
shared-node material weights, four separately painted Greenland meadows,
face-local flower details and a new oak family with growth, animated
blossom, petals, embedded shadows and scripted falling pictures. Variant
and standing phase offsets depend only on the canonical node. Installed
pictures remain for the minimap, depletion, stump and omitted roles. No
input rules, occupancy, timing, event or save fields change. Compare the
[paired continuations and images](M017_1_VERIFICATION.md). The [DOS
review](ARCHAEOLOGY.md#m0171--color-and-placement-at-the-roman-camp)
does not motivate a palette correction for Gold.

## M017.2 · Greenland materials and developer inspection

**Intentional presentation difference.** Cozy now separates the two
sand IDs, paints the mountain variants and mountain meadow separately,
and adds wetlands, snow and volcanic terrain. The wetland pools and
small plants have no object identity. The 10 hex lava tile covers the
installed cycling colors with static artwork. The three unused lava
regions have original interpretations and unidentified 11 has a
temporary image. Installed water, edge masks, lighting inputs and
minimap swatches remain dependencies. The [mapping and review
record](M017_2_GREENLAND.md) distinguish this work from Gold behavior.

**Developer diagnostic.** Optional source tints, hover IDs and counts
are available only through explicit flags and shifted keys. They can
obscure animation and add frame cost while enabled. Switching modes
invalidates cached pictures. The diagnostic has no simulation, save
or persistent preference field. Compare matched Gold renders and
exercise enable, filter and disable in both profiles.

## M017.3 · Cozy shoreline

**Intentional presentation difference.** The optional Greenland
coast replaces triangular edge wedges and cycling water with rounded
contours, a depth ramp and ambient surf. The exposed and submerged
bank can move across a map edge. The original interaction grid,
border posts, ship routes and cursor stay put. Pausing gameplay leaves
the surf running. Original and packs without coastal colors keep their
previous water rendering. See the [limits and checks](M017_3_SHORELINE.md).

## M017.3 · Cozy lava

**Intentional presentation difference.** In opted-in Greenland packs,
[volcanic material colors](M017_1_COZY_PROFILE.md#lava-colors) enable
slow current, exposed basalt, glowing seams and occasional bubbles
over the static artwork. A rock in the current has no object, hit box,
resource or collision. Adjacent ground can pick up reflected warmth.
An absolute visual timestamp keeps the flow moving during pause and
independent of game speed. The [downhill refinement](M017_3_DOWNHILL.md)
uses local elevations to orient and pace highlights. It changes no
terrain, stores no fluid volume and creates no simulation events.
The [magnification optimization](M017_3_LAVA_PERFORMANCE.md) keeps
the same phases, sampling precision and visual clock. See the
[map controls and limitations](M017_3_LAVA.md).

## M017.4 · Cozy Greenland vegetation

**Intentional engineering deviation.** Only the opt-in Greenland pack
samples standing foliage on the ambient presentation clock with a stable
node offset. The installed phase still drives Gold and fallback pictures.
Independent silhouettes, fruit, blossoms, violet contact shadows and
variant rows have no economic meaning. Correcting the earlier pink oak
moves the same sheets to cherry. Existing saves therefore display their
original object kind with the current profile. No migration occurs.
See the [audit and verification](M017_4_VEGETATION.md) for editor identities,
coverage and worker recordings.

## M017.4b · Cozy Greenland surface granite

**Intentional presentation difference.** The opt-in Greenland sheets
use the supplied rose-grey stone, moss and flowers. Four arrangements
per family replace the single installed drawing for each amount.
A contact shadow projected from each arrangement replaces the matching
installed shadow. CC06 retains one peak, CD06 two. Both lose the
summit on the first cut. The [quarry checks](M017_4B_GRANITE.md)
cover physical output and mid-depletion saves. No placement, amount,
extraction rule or worker timing changes.

## M017.4b.1 · Cozy Greenland small scenery

**Intentional presentation difference.** At the installed ground
anchors, Cozy uses the supplied [atlas artwork](M017_4B_1_SCENERY.md).
Pebbles and skeletons have two stable arrangements each. Each stone
has one. Shadows follow the supplied silhouettes, including a contact
shadow for C823 where the installed list has no mask. The asymmetric
skeletons retain their original registration even when the head points
the other way. The same fixed C803 follows a miss or map placement.
The Roman IV replay compares restored frames and save bytes. No change
to projectile timing, construction, removal or quarry work is implied.

## Forest wildlife playtest

**Intentional gameplay difference.** The optional `forest-wildlife`
build [scales new births with mature tree cover](FOREST_WILDLIFE.md).
It skips occupied or claimed trees when placing new animals. Version 3
halves the wait in small groves and raises the local birth limits
to six prey at 65 mature trees and eight at 128. Dense
woods keep the 32-second refill even after the first pair. Hunters
skip reserved prey before picking a target. Hunt timing, recipes and
physical delivery stay the same.
The default build keeps the original visit schedule, threshold and
first tree. It still stops at the first claimed candidate. The
[original hunter search](ARCHAEOLOGY.md#production-and-wildlife) tests
individual animals. V3 skips the whole claimed node, so a second
animal sharing it also waits. Native saves do not encode the feature
or rule version. Extra roaming can change unrelated worker timing
and random draws, including in the [AKARTE07 replays](FOREST_WILDLIFE.md#version-3-installed-replays).

## M017.4b.2 · Wildlife continuity

**D36 update.** Fresh play now makes Gold's one coat draw per accepted
WLD rabbit, in file order. RTX explicitly selects the species. The
signed figure-layer wrap restores all 72 off-sheet records on GREEN
and SASIA. The species filter and record limit remain. Older WLD saves
retain their existing huntable population to avoid introducing prey
during play. Fresh starts apply the full Gold roster.
D63 still governs the deterministic eight-Hz actor updates, stable ID
order and hunter claims.

**Intentional migration.** For [older Roman IV saves](NATIVE_SAVES.md#traffic-and-wildlife-v6),
restore the six animals at the mission starts because those saves have
no bear history. Preserve all prior draws and positions. Later gameplay
draws can change as the bears take turns. New play also consumes the
previously omitted WLD draws on affected maps. Keep historical baselines
dated and compare the [new trace](M017_4B_2_CAMPAIGN.md) separately.

## M017.6 · Cozy launcher

**Intentional engineering deviation.** Explicit Cozy selection replaces
the installed title and main page with a [localized launcher](M017_6_COZY_MENU.md).
It groups campaigns, offers Continue after native resume preflight, omits
Intro and Credits, confirms Quit and uses the system pointer. It follows
the selected framebuffer and defaults to English when the language is
unset. Gold retains the installed title, nine rows, VGA coordinates,
software pointer and original language default. Existing setup controls
remain authoritative for chapter unlocks, world selection, rosters and
save slots. Verify profile round trips, saved settings, compatible slot
selection and the fixed Gold region checks before accepting the artwork.

## M017.7 · Cozy setup screens and slot thumbnails

**Intentional engineering deviation.** The [Cozy browsers](M017_7_COZY_BROWSERS.md)
combine campaign pages and open map search before the roster. They add
favourites, scrolling, enlarged terrain, translated introductions,
names and timestamps, sorting and preview pictures. The World campaign
retains its mask as a clickable region selector. Human placement, fixed
colour slots, team rules and computer policies stay with FreeConfig.
Gold keeps its installed menu and in-session save controls. Successful
interactive writes can produce a private auxiliary picture in either
visual profile. Removing it has no effect on load or continuation.
The Cozy browser refreshes stale entries if the slot changes between
selection and loading. This prevents a different settlement from
opening under the old label.

## M017.5a · Cozy in-game HUD

**Intentional engineering deviation.** [Original evidence](ARCHAEOLOGY.md#m0175a--in-game-panel-and-pointer)
supports the existing target rectangles, post count and pointer modes.
The opt-in [Sakura group](M017_5A_SAKURA_HUD.md) supplies a common
ornamental border, active and disabled control treatments, standard glove
and host speed plaque. Terrain is usable through clear gaps left by the
branches and cats. Visible decoration blocks map actions. Gold keeps
its installed masks, rectangular exclusions, pointer and rate display.
Presentation never advances the replay or acknowledges mail.

## M017.5b · Sakura windows and cursor states

**Intentional engineering deviation.** The opt-in [window set](M017_5B_SAKURA_WINDOWS.md)
changes window art and type, including a localized label on the existing
wide Game menu control. Press feedback stays on the control. Pointer and
Pressed share the M017.5a hand. Captured scrolling uses a centered flower.
Right-button dismissal acquires no scrolling image. Focus loss cancels a
Cozy gesture without committing its release. The installed default keeps
the [six original roles](ARCHAEOLOGY.md#m0175b--in-game-windows-and-captured-gestures).
The Roman IV checks compare matched frames, input, cursor pixels and replay
state. No timing, stock, order, navigation or save rule changes.

## M017.5c · Cozy stock and placement

**Intentional engineering deviation.** [Cozy](M017_5C_COZY_INVENTORY.md)
uses the supplied stock art and small independent policy overlays.
The launcher uses the same ivory hand as the HUD. Post and building
windows center each static building by its visible body and move the
shadow with it. The garrison shows coins between sword and shield and
stationed ranks just above the controls. Workshop input rows follow the
staffing line. Only these display rows move. Controls keep their targets.

The Cozy breeder shows the animal as in the
[original handler](ARCHAEOLOGY.md#m0175c--stock-order-and-building-illustrations).
The existing Gold renderer retains its generic output field. Matched
Gold frames, policy commands and replay checkpoints guard the boundary.

## M017.5c.1 · Cozy window actions

**Intentional engineering deviation.** The opt-in [window set](M017_5C_1_WINDOW_ICONS.md)
distinguishes keyboard help from ReadMe and page scrolling from line
scrolling. Paired tool and military controls compose the supplied signs
over their pictures. The common group pictures distinguish combined
food, tools and arms from individual materials. Cozy raises distribution
row captions by four logical pixels. These changes leave the installed
Gold layout and all input rectangles in place. The [handler evidence](ARCHAEOLOGY.md#m0175c1--window-actions-and-pictures)
and matched native checks cover this boundary.

## M017.5d · Cozy roads and construction

**Intentional engineering deviation.** The opt-in [construction set](M017_5D_ROADS_AND_HELPERS.md)
uses translucent site aids, highlighted replacements, signed chevrons,
a survey pin and an hourglass. The source pin has different pressed and
released hotspots. It uses the physical pointer. The installed hands keep
their existing logical offsets. Greenland uses alpha coverage from the
supplied strips and patches, with a single blend on the triangle seam.
The changes affect pixels only. The existing road permissions, promotion,
travel, building access and saved state remain authoritative.

## M017.5d.1 · Cozy production controls

**Intentional engineering deviation.** [Cozy](M017_5D_1_PRODUCTION.md)
retains the gears beneath a small upper-right cross when production
stops. The installed stopped picture uses a large cross. Gold and packs
without window icons retain the installed pictures. The existing native
resume action for a stopped legacy catapult shares the stopped picture
until the player resumes it. A running catapult has no switch.

## M017.5d.2 and M017.5e · Cozy controls and typography

**Intentional engineering deviation.** [Cozy](M017_5D_2_E_CONTROLS_AND_TYPE.md)
shows a boat or ship for the selected order. A crossed coin shows
disabled deliveries. Nunito Bold replaces selected bitmap text and
uses an outlined, scale-dependent map layout with separate name and
status rows. The three productivity bands retain their thresholds.
These changes affect only presentation. Gold retains installed button
pictures, glyphs, palette indices and baselines.

The [Cozy text baseline](M017_5E_BASELINES.md) uses the selected outline
font's capital and descender metrics. Its placement preserves the original
Cozy road and scout captions. Gold continues to use its bitmap font height.

## Campaign computer strategy

**Intentional engineering deviation.** The independent controller can
outperform Gold within the [mission rules](ARCHITECTURE.md#campaign-rules-and-computer-strategy).
Do not imitate poor decisions or compensate for better play. Judge scripted
pacing by action legality and event conditions. Exact territorial and
combat outcomes may differ.

The [barrier correction](CAMPAIGN_BARRIERS.md) removes the old hex and
civilian exclusions. Gold's AI checked the ground request. Native placement
also checks at commit to protect other planning paths. Squared integer
comparisons preserve the strict result on Gold maps and avoid floating
point and intermediate overflow. The legacy reader honors the active
Gold records without imposing a ten-barrier limit on native scenarios.

**M016.2 · Intentional engineering deviation.** Native siting ranks
observable surface yield, space and prospective territorial gain. It can
reject a legal but unproductive quarry and try another project immediately.
Gold's regional information, random plan gates and historical construction
sequence do not constrain these preferences. The [regressions](M016_2_VERIFICATION.md)
check ordinary site and road legality, worker access, staffed expansion,
hidden inputs, physical stone delivery and continuation. A saved game
can develop differently after the next review. Costs, land claims,
campaign events and treaties retain their shared rules.

**M016.3 · Intentional engineering deviation.** The controller uses
actual backlogs, crew cost and demand destinations to decide whether
to split a segment or add a bypass. It can reconnect working groups
with internal links, and remembers closed approaches until relevant
observations change. These strategic choices can change order timing
and subsequent gameplay RNG consumption. Construction permissions,
staff dispatch, transport cost, route choice for goods, promotion and
diplomacy retain their existing rules. The [road tests](M016_3_VERIFICATION.md)
compare latency, throughput, staffing, cuts and saved continuations.

**M016.3 follow-up · Intentional engineering deviation.** Computer
settlements require straight two-step east–west or northeast–southwest
links from the HQ grid. Farms reserve double-width blocks. Computers
can close a block before a queue forms. A second path may
leave the shortest walk unchanged. It still costs real carriers and
can increase handoffs. The [matched runs](M016_3_GRID.md) measure
both effects. This changes future computer orders in existing saves.
Human building controls, road editing, freight limits, staffing and
the simulation clock retain their shared rules.

**M016.4 · Intentional engineering deviation.** Use observed vacancies,
accessible unreserved supplies, physical orders, construction bills and
two intervals of the player's production statistics when choosing
additional capacity. Focus the ordinary tool weights on an unmet job.
A dry well or empty fishing ground can justify a different catchment
without consulting hidden deposits. Keep the existing recipes, mine meal
alternatives, worker conversion, dispatch, draw and travel rules. Changed
projects can change later RNG consumption. See the [capacity controls](M016_4_VERIFICATION.md).

**Tool supply follow-up.** Gold leaves existing weights when it finds
no positive deficit. The [native planner](M016_4_TOOLS.md) clears the
weights when idle and uses the ordinary stop switch to avoid filling
unused shops. It selects one shop at a time because a single lottery
governs every completion. This can delay simultaneous shortages.
Workers still draw tools from their own depot and paid work finishes.
The [iron follow-up](M016_4_IRON.md) temporarily favors one shop
using the ordinary distribution controls and closes orders when both
ingredients have left their sources. A surveyed replacement for a
district's last exhausted fuel or ore producer can use a single
available meal when its staffed smelter has no local depot supply.
With kits waiting, meals at or bound for the mines can also justify
sparing grain for beer. These are native planning choices. The mines
still pay for their meals and the brewery must receive its inputs.
With no kit and no free coal, the mint can also yield fuel to the
armory or smelter. The response to a stranded replacement miner is
narrower than Gold's exhausted workplace sweep. Remove a spent pit
only for a blocked crew, preferring the least remaining stock. Keep
the road and flag. The usual demolition losses and return travel apply.

**M016.5 · Intentional engineering deviation.** Replace the privileged
mineral totals available to Gold's strategic planner with dated evidence
from the same geologist order available to the player. Keep a record
of visits after signs disappear. Mine placement scores the strength
and location of observed signs. An unobserved deposit may be missed,
and an old report may be stale. Rivals now advance real expeditions,
which can change subsequent gameplay draws, traffic and battle outcomes.
Recruitment, terrain rules, construction costs, extraction, meals and
delivery use the existing simulation. See [survey tests](M016_5_VERIFICATION.md)
and [save compatibility](NATIVE_SAVES.md#surveys-v17).

**M016.6 · Intentional gameplay extension.** The Military Academy is a
large civilian producer with a target of zero to twelve soldiers and
up to four individual advances per coin. Its addition to
normal play is explicitly authorized for all human and computer players.
Charge four boards and five stones, the watchtower stone bill with a large
military building's board bill. Accept six coins including reservations.
Waiting for every delivery before ordering again left the Academy with
at most two coins on the six-step Gold test road. Allow one warehouse
order per coin pulse even with deliveries underway. Direct mint output
can fill another free slot. This can commit more warehouse stock to
training. Garrison orders retain their single-delivery rule.
Require both fortress and mint permission in classic scripts.
All nations use the supplied Roman gateway and timber frame. Only
this building uses a [tilted stop sign](ARCHAEOLOGY.md#academy-coin-stock-and-stop-sign)
on the right wall. The installed sign remains unchanged.
It adds no post, sight, claim or exclusion ring. A dedicated class can
outperform a neglected garrison. Actual warehouse stock, travel and
training time still limit graduates. Computer planning may change later
draws and outcomes through real projects and movements. See the
[controls and measurements](M016_6_VERIFICATION.md).

## M016.7 · Early construction freight and computer expansion

[Gold evidence](ARCHAEOLOGY.md#m0167--eligibility-and-labor--30-december-2026)
separates warehouse orders after finding a builder from direct output
after his arrival. The requested native rule lets both paths supply an
unassigned construction site. Leveling still precedes delivery. This
can commit scarce stock sooner. A demolished site's delivered stock is
still lost. No warehouse, worker, recipe, soldier or coin receives a bonus.

The [construction planner](M016_7_VERIFICATION.md) anticipates demand,
prices overlapping claims and compares affordable post types. This is
a native strategy choice. The old scripted permissions, barriers,
occupation settings and military commands remain authoritative.

The [M016.7 follow-up](M016_7_RECOVERY.md) limits concurrent construction
by connected district. After a cut, total unfinished sites can therefore
exceed three. Reconnection can put a district temporarily above its
planning target. It keeps all existing sites and deliveries. A large
post can delay another military order while a civilian opening sits
unused. Earlier prospecting can occupy a geologist and add a real road
before a builder is free. Reserving more privates at an established HQ
leaves fewer for expansion and training. These are computer decisions
through existing orders. No combat, occupation or recruitment rule changed.

## M016.8 · Computer military economy

**Intentional engineering deviation.** An AI may retire an abandoned
empty economic foundation after a border loss. A surviving friendly
door remains eligible for repair. This is a planner decision under the
normal ownership, demolition and cargo protections. The [Gold border
handler](ARCHAEOLOGY.md#m0168--military-supply-and-territorial-cuts)
alone does not settle the stranded-site case.

The district's stock thresholds, use of past production, temporary
production stops, choice of school occupancy, reserve orders and
priority among competing frontier vacancies are computer policy.
They confer no production, visibility or travel advantage. Academy
capacity, training costs, conventional promotions and combat remain
as in M016.7. The [verification report](M016_8_VERIFICATION.md) separates
the two original failures and measures the policy against the same
starts.

## M016.8a · Knowledge, commitment and campaign hostilities

**Intentional engineering deviation.** Gold's attack master reads
foreign counts and targets without requiring discovery. The native
planner uses explored nodes and capped pennants. It counts only the
victim's exposed land, buildings, flags and roads, guards the sources
and bounds field searches. Free Play commits the feasible column
up to the leader limit. Campaigns retain the cast intervals, chances,
troop variation and the existing home-only opponent set. Automatic
scouting through the ordinary flag service is a native planning choice.
A missed approach, an underestimate or a slower attack is possible.
No combatant, information reveal, rate or supply is granted to the AI.

**Original behavior restored, with authority checks.** A legal human
attack removes the direct campaign protections described in
[the Gold trace](ARCHAEOLOGY.md#m0168a--attack-orders-and-directed-promises).
Gold calls its treaty routine even before finding the first attacker.
Here the target, authority, frontier, routes and requested count have
to pass first. A computer cannot initiate a break. A human cannot
break a fixed team by exploiting slot ownership or a stale selection.
Bombardment, a kill and a territorial change have no treaty side effect.
[Tests and measurements](M016_8A_VERIFICATION.md) separate protected
campaigns from competitive games.

## M016.8b · Computer offensive doctrine

**Intentional engineering deviation.** Computer players use generals
exclusively for new offensive orders. A strong-rank preference in Gold
can select another soldier. Here a shortage postpones the order.
This can materially change the pace of a hostile mission and can
prevent combat indefinitely in a poor economy. Existing columns,
human orders, promotions, minimum guards, defense and settlement of
new territory retain their normal rules. Only competitive Free Play
adds training priorities and deliberate frontier rotation. No actor
receives equipment, movement, sight or combat advantages.

The [investigation and comparison](M016_8B_VERIFICATION.md) cover
the opportunity cost, the public graph, bounded battle memory, support
and ordinary road repair. Scripted restrictions still take precedence.

## M016.8c · Competitive siege policy

**Intentional engineering deviation.** Gold's investment score protects
own assets. In competitive Free Play a commander looks for an observed
post that its available generals cannot readily take, allows for local
building bills, and avoids known allied positions. The AI can suspend
an obsolete weapon or hold fire for a conventional attack. These are
computer decisions using existing commands, with no change to the
weapon, the human's controls or the original campaign scripts. An
automatic shot can still hit an ally. The [comparison](M016_8C_VERIFICATION.md)
separates direct siege losses from subsequent captures.

## M016.8d · Counter-siege warfare

**Intentional engineering deviation.** The [Gold attack master](ARCHAEOLOGY.md#m0168d--capturing-the-land-beneath-a-catapult)
values nearby holdings. The competitive Free Play computer also estimates
whether taking an observed garrison will undermine a visible catapult,
coordinates pressure on positions supporting one another and prioritizes
repair of an exposed conquest. It can concentrate generals through the
ordinary sortie setting after losing ground or reconsider committing
to the same exposed objective. These priorities affect target order,
troop distribution and later consumption of gameplay RNG. A previous
save can therefore develop differently after loading. The existing
diplomatic rules, campaign policy, physical deliveries, finite deposits,
shared stone budgets, M015 weapon and combat rules still apply. See
the [matched replay report](M016_8D_VERIFICATION.md).

## M020.1 · Optional external campaign books

**Intentional engineering deviation.** One **Kampagnen** control opens
a shared browser. The eight main controls start at y=150 with 35 pixels
between rows and Quit last. Roman and World retain their original
selection screens and return to the browser. The browser and custom
mission lists use Roman chapter controls with scrolling after ten rows.
Custom books open only chapter I on a fresh profile and skip explicit
placeholders when granting earned access. The two opening choices in the
original Roman campaign are unchanged. Native missions use their own
objective, paged text, ordered triggers, receipts and victory rules.
The Gold loader, RTX graph, stock, construction, transport and military
rules retain their existing paths. Only an explicit native reward credits
new stock. It goes to one accepting depot and participates in normal
supply thereafter. The extension requires no replacement files.
See [evidence](ARCHAEOLOGY.md#m0201--native-campaigns-and-gold-boundaries)
and [verification](M020_1_VERIFICATION.md).
