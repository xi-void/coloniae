# Return To The Roots comparison

## Scope and provenance

The supplied Blue Byte reconstruction is the primary mechanics reference. The installed German Gold files establish observed layouts. RttR is an independent engineering comparison. This review used read-only GitHub source snapshots outside the project. Revisions come from their archive commit identifiers. The supplied local `/home/anon/Work/s25client/` checkout has the same revision. All 1,381 inspected source, license and supporting text files from the client snapshot matched their local counterparts byte for byte. Its external/libsiedler2 directory was empty. The submodule revision recorded in the local index matches the separately inspected libsiedler2 archive exactly. The standalone checkout at `/home/anon/Work/libsiedler2/` reports this revision too. All 151 selected source, license and supporting text files matched. No upstream source was incorporated, built or benchmarked.

| Repository | Exact revision studied | License observations |
|---|---|---|
| [s25client](https://github.com/Return-To-The-Roots/s25client/tree/ae98f3f488e688a8d0826e9306087fd374a3c23e) | `ae98f3f488e688a8d0826e9306087fd374a3c23e` | Settlers Freaks. Reviewed simulation sources carry GPL-2.0-or-later. See [LICENSE](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/LICENSE), [SPDX texts](https://github.com/Return-To-The-Roots/s25client/tree/ae98f3f488e688a8d0826e9306087fd374a3c23e/LICENSES) and file headers. Other licenses occur in the tree. |
| [libsiedler2](https://github.com/Return-To-The-Roots/libsiedler2/tree/62d848dfcfc9d6be715953377b838ac24f995106) | `62d848dfcfc9d6be715953377b838ac24f995106` | Settlers Freaks. The reviewed loaders and [README](https://github.com/Return-To-The-Roots/libsiedler2/blob/62d848dfcfc9d6be715953377b838ac24f995106/README.md) identify GPL-2.0-or-later, while [COPYING](https://github.com/Return-To-The-Roots/libsiedler2/blob/62d848dfcfc9d6be715953377b838ac24f995106/COPYING) contains GPLv3. See also [LICENSES](https://github.com/Return-To-The-Roots/libsiedler2/tree/62d848dfcfc9d6be715953377b838ac24f995106/LICENSES). Preserve this distinction in any reuse review. |

Keep implementation independent. Before any reuse, check each file's notices and dependencies, determine applicable GPL version and compatibility, retain attribution and required license and change notices, and review corresponding-source obligations for distribution ([GPLv2 §§1–3](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/LICENSE#L79-L172), [GPLv3 §§4–6](https://github.com/Return-To-The-Roots/libsiedler2/blob/62d848dfcfc9d6be715953377b838ac24f995106/COPYING)). No conclusion here grants rights to Blue Byte code or assets. No RttR binary compatibility or protocol support is proposed.

The Gold references below are relative to the supplied sources. See [archaeology](ARCHAEOLOGY.md) for confidence levels. The comparisons are static observations. Performance concerns are hypotheses unless explicitly identified as observed structure.

## Road search and dispatch

**Gold.** `game/range.cpp:149–248,271–289` WalkTransNet / NextFlag resolves a hop by searching backward. Cost includes segment length and mode-dependent road and flag load. `game/transport.cpp:175–220,277–318` uses a bounded search and owner priorities. `game/road_carrier.cpp:109–245` staggers idle checks by ID and game time. `game/trans.cpp:875–893` ages roads toward donkey service.

**RttR.** [RoadPathFinder::findPathImpl](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/pathfinding/RoadPathFinder.cpp#L107-L321) uses A* with visit generations, a geometric estimate, separate constraints for wares and walkers, optional forbidden segments and harbor links. [noFlag::getPunishmentPoints](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/nodeObjs/noFlag.cpp#L225-L261) charges per outbound ware and applies specific costs for incoming or missing carriers. The 50/500 penalties differ from Gold's cost model. [GamePlayer::findCarrierForRoad](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/GamePlayer.cpp#L662-L694) considers both endpoints and excludes the new segment. Water service requires a boat and helper.

[noFlag::addWare/selectWare](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/nodeObjs/noFlag.cpp#L137-L195) hands ownership to the flag before notifying a segment and preserves the first equal-priority match. [RoadSegment::addWareJob](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/RoadSegment.cpp#L242-L283) randomizes which of two carriers gets first refusal. [nofCarrier::handleDerivedEvent/addWareJob](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/figures/nofCarrier.cpp#L722-L798) uses productivity for promotion and state-dependent wakeups for waiting, mid-road and exchange cases. [Ware::recalcRoute](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/Ware.cpp#L105-L145) notifies a lost goal and can seek storage. Its carried-ware branch has an unresolved replay note.

**Rust.** Preserve effective queue age and priority through tests of insertion order as well as comparison direction. Start with a Gold-cost reference solver and stable deterministic ties. Compare distance buckets, a heap and a short vector on actual frontier widths. Keep search scratch local and reusable. Cache topology separately from load-sensitive routing. Include travel eligibility, owner and forbidden edge in cache keys. Removing a road invalidates dependent jobs. Adding a cheaper alternative can invalidate routes that never used the edited edge. Test both. Reconsider a waiting carrier only at a lawful opportunity. Trace reservation loss, target deletion, split-under-carrier and full-flag exchange. Retain the ware at its physical location until a legal handoff. Do not adopt productivity upgrades, new penalties or extra RNG draws without a gameplay decision.

## Demand and production

**Gold.** `game/orders.cpp:256–328,603–651` ages requests and balances held plus ordered input. `game/buildings.cpp:1167–1344` processes staffed sites in scheduled passes. The sawmill has a five-step production entry (`game/gametabs.cpp:204–206`). Output still travels to the flag.

**RttR.** [nobUsual::handleEvent and addWare](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/buildings/nobUsual.cpp#L243-L319) schedule orders and notify a worker on delivery. [calcDistributionPoints](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/buildings/nobUsual.cpp#L435-L469) excludes stopped or full consumers and accounts for incoming inventory. [GamePlayer::findClientForWare](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/GamePlayer.cpp#L1018-L1175) ranks potential clients using estimated priority, tries bounded routes and stops when the best remaining estimate cannot win. Its score and goal rotation are RttR choices. [nofWorkman::startWorking and completion handlers](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/figures/nofWorkman.cpp#L29-L83) consume inputs when work starts and model waiting, producing and carrying out as distinct stages.

**Rust.** Index unsatisfied demand by owner, ware and eligible region. Update on reservations, arrivals, cancellation and staffing changes. Preserve Gold dispatch order, consumption boundaries and ratios. Only prune with a bound proven against the reference ranking including ties. Compare indexed choices with exhaustive choices in scarce-input and split-network tests. Log upstream missing suppliers separately from a blocked exit.

## Actors and event scheduling

**Gold.** `game/trans.cpp:1096–1182` orders phases. `game/figures.cpp:420–505,559–590` walks active records and branches by state. Some animation script steps mutate the economy (`game/anims.cpp:138–170`).

**RttR.** [EventManager](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/EventManager.cpp#L50-L152) appends events to a [map of per-frame lists](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/EventManager.h#L58-L67), invokes due handlers and defers destruction. [nofBuildingWorker::tryToWork/gotWareOrProductionAllowed](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/figures/nofBuildingWorker.cpp#L174-L205) distinguishes timed waiting from a worker waiting for supplies. [Event tests](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/tests/s25Main/integration/testGameEvents.cpp) exercise event removal and invalid events.

**Rust.** A stable key of due tick, Gold phase, actor order and sequence allows deterministic event processing. Use generation-checked handles. Test cancellation during dispatch, slot reuse and simultaneous delivery and consumption. Trigger script effects from simulation, independent of presentation. Profile clustered wakeups before choosing a heap or timing wheel. Preserve the 8 Hz logical model.

## Reproducibility and synchronization

**Gold.** `game/random.cpp:22–98`, `game/gameglobals.cpp:80` and `game/mapdraw.cpp:692,918` reveal global gameplay and sound draws. The inspected display supports local desktops. No equivalence to RttR network frames is assumed.

**RttR.** [Random.h](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/random/Random.h#L61-L105) selects XorShift. [Random::rand/getAsyncLog](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/random/Random.cpp#L25-L98) records the invocation, bound, generator state and context. [GameClient](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/network/GameClient.cpp#L1313-L1346) gates advancement at network frames. [executeNWF](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/network/GameClientGF_Game.cpp#L13-L53) snapshots a checksum, iterates player command lists and records replay inputs. [GameServer::checkForAsync](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/network/GameServer.cpp#L773-L819) checks disagreement. [AsyncChecksum::create](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/AsyncChecksum.cpp#L46-L50) covers RNG and object/event counts and IDs. Those counters alone cannot prove two inventories or queues agree. [Carrier initialization and animation](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/figures/nofCarrier.cpp#L75-L82) and [animation timing](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/figures/nofCarrier.cpp#L298-L307) show why each cosmetic draw needs classification.

**Rust.** Keep the independently implemented Gold gameplay generator private to simulation. Use separate cosmetic state. Add optional bounded draw traces keyed by tick, actor and decision. Replay ordered commands and compare canonical checkpoints including goods, queues, reservations and future events. Test two headless instances with different render schedules and identical inputs. Networking is outside M001. A future protocol could gate synchronized steps on complete input frames, without changing simulation APIs.

## Map and asset loading

**Gold.** `game/gamefile.cpp:146–181,707–724`, `game/world.cpp:190–241`, `game/starray.cpp:269–306` and `game/imagefile.cpp:372–439` describe tagged worlds and lists plus indexed images.

**RttR.** [ArchivItem_Map_Header::load](https://github.com/Return-To-The-Roots/libsiedler2/blob/62d848dfcfc9d6be715953377b838ac24f995106/src/ArchivItem_Map_Header.cpp#L33-L102) considers a 24-byte title when possible header dimensions do not match the later world dimensions. That explains a plausible alternative to interpreting all seven discrepancies as corrupt sizes. [ArchivItem_Map::load](https://github.com/Return-To-The-Roots/libsiedler2/blob/62d848dfcfc9d6be715953377b838ac24f995106/src/ArchivItem_Map.cpp#L47-L134) validates plane headers, allows unused planes, and handles an extra zero word in Das Dreieck by realigning after the first plane and repeating the preceding elevation twice. [testMap](https://github.com/Return-To-The-Roots/libsiedler2/blob/62d848dfcfc9d6be715953377b838ac24f995106/tests/testMap.cpp#L35-L59) includes the exceptional format. The supplied AKARTE08.WLD has matching symptoms. The replacement values are a recovery policy, not verified historical heights.

[loadLST](https://github.com/Return-To-The-Roots/libsiedler2/blob/62d848dfcfc9d6be715953377b838ac24f995106/src/LoadLST.cpp#L21-L80) preserves unused indices and delegates typed decoding. [loadLBM](https://github.com/Return-To-The-Roots/libsiedler2/blob/62d848dfcfc9d6be715953377b838ac24f995106/src/LoadLBM.cpp#L29-L181) separates PBM chunks, palettes and runs. [Bitmap_RLE::load](https://github.com/Return-To-The-Roots/libsiedler2/blob/62d848dfcfc9d6be715953377b838ac24f995106/src/ArchivItem_Bitmap_RLE.cpp#L45-L114) handles sprite decoding. The client [MapLoader::load](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/world/MapLoader.cpp#L45-L89) builds gameplay objects and initializes shadows separately from file parsing. [Resource setup](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/world/MapLoader.cpp#L111-L209) includes conversion and repair logic.

**Rust.** Treat the world rectangle as authoritative for terrain, retain the earlier bytes as hints and keep indexing stable. Preserve light and resources on input. M002 evaluated the shift in memory. The upstream tail policy mismatched 7,056 light and 919 site bytes. Restoring alignment at the start matched both entire planes. See the [Gold evidence](ARCHAEOLOGY.md#independent-map-checks-f-high-for-these-files-dos-execution-open). Keep the loader strict. Both upstream projects remain secondary references for presentation. Keep ordinary malformed input tests. No automatic RttR resource fixes.

## What to measure before scaling

| Static evidence | Risk and experiment |
|---|---|
| [RoadPathFinder selection](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/pathfinding/RoadPathFinder.cpp#L17-L34) instantiates the vector implementation. [OpenListVector::pop](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/pathfinding/OpenListVector.h#L18-L66) scans for the minimum. | A comment describing logarithmic search does not establish a heap here. Pop is linear in frontier width. Record widths, comparisons, equal-cost paths and tick tails on rings, hubs and disconnected graphs. Check which ties actually win. |
| [GamePlayer::newRoadConnection/roadDestroyed](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/GamePlayer.cpp#L525-L659) traverses roads or wares. [Client scoring](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/GamePlayer.cpp#L1123-L1157) explicitly handles duplicates and the cost of failed paths. | Repeated edits can cause bursts. Count rerouted jobs, failed expansions and invalidations per edit. Compare affected-only work to full recomputation. |
| [Event cancellation](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/libs/s25main/EventManager.cpp#L233-L258) locates the time bucket then searches that bucket. | Synchronized producers can cluster events. Vary cancellations and due-list size. Measure p99 step time, pending work, allocations and RSS. |
| [Open-list microbenchmarks](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/tests/s25Main/benchmarks/openlist.cpp) and [real-map benchmarks](https://github.com/Return-To-The-Roots/s25client/blob/ae98f3f488e688a8d0826e9306087fd374a3c23e/tests/s25Main/benchmarks/RealWorld_MapTests.cpp) isolate operations and paths. | Neither demonstrates a sustainable settler count. Add seeded end-to-end scenarios at thousands of settlers. Measure deliveries per simulated minute, stalled-job age, route cost, memory and long-run conservation before defining targets. |

Unresolved questions include how Gold resolves contention under equal-cost edits, which stalled orders legitimately wait through a disconnect, how demand aging interacts with incremental work, and whether event clustering or routing dominates on the target hardware. Revisit these with reproducible traces. Keep the simulation single-threaded pending evidence.

### M004 cross-check

At the pinned client revision, `libs/s25main/GamePlayer.cpp:662–694` considers both ends in the search for a carrier. `RoadSegment.cpp:242–266` illustrates notifications to carriers and a random choice. `buildings/nobHQ.cpp:322` leads to the client’s own starting inventory setup. These suggest useful tests for reversed roads, competing workers and initialization. The [Gold trace](ARCHAEOLOGY.md#m004-headquarters-and-first-delivery) determines the M004 path. Request a helper at the construction origin, distinguish a direct exit from a completed approach, poll in figure order, and read the supplied German stock records. The one-carrier fixture needs no random tie selection.

## M012 · Interaction and recovery

This comparison uses the [same two pinned revisions](#scope-and-provenance)
in the read-only local trees. Paths below refer to `libs/s25main/` in
s25client. libsiedler2 supplies useful file-format comparisons. It does
not decide gameplay, button layout or dispatch eligibility. The original
evidence and degree of confidence are in the [M012 source map](ARCHAEOLOGY.md#m012-player-interaction).

| Question | German Gold | Secondary evidence | Native decision |
|---|---|---|---|
| Flag actions | Two specialist actions on ordinary flags. A stock building's entrance is special. | `ingameWindows/iwAction.cpp` · `msgButtonClickTabFlag` calls specialists. Its UI also has road upgrade and sea attack paths. | Use the installed German controls. Mouse and replay share one dispatch implementation. Do not infer extra actions from upstream tabs. |
| Field search | Sample candidates around a flag with different radii and counts for each job. Reveals follow actual steps. | `figures/nofScout_Free.cpp` 37–46, 85–162 uses a randomized walking budget and radius 16. `figures/nofGeologist.cpp` 201–217, 300–333 has reservation logic and different candidate ranges. | Gold range 15 for scouts and 12 for geologists. Reserve targets deterministically. Keep finite signs and a derived live sight index. No persistent-sign option. |
| Displaced workers | Release workplace and approach claims. A lost worker can wander or die. | `buildings/nobBaseWarehouse.cpp::DestroyBuilding` arranges evacuation. `figures/noFigure.cpp::goHome` and `startWandering` separate travel and fallback. | Retain active identity, profession and carried stock. A reachable accepting store is required. Retry after reconnection. Handle stacked evacuees and congested gates without deregistering them. |
| Depot policy | Separate export and stop. Recruitment uses truncated local kit percentages on a periodic pulse. | `buildings/nobBaseWarehouse.cpp` · `handleSendoutEvent`, `handleCollectEvent` and `handleRecrutingEvent` include collection and random rounding. | Do not add a collection setting or a rounding draw. Preserve source commitments. Exclude export cycles and reevaluate admission on return. |
| Attacks | Choose count and rank preference. Posts keep defenders. | `ingameWindows/iwAction.cpp` · `addAttackControls`, `msgButtonClickTabAttack` and `msgButtonClickTabSeaAttack` separate control display from dispatch. | Recheck sight, target and forces on execution. Keep the existing land encounter and expedition boundaries. |

No upstream code or data was imported. Multiple workers losing the same
route can still repeat searches. The linked-mills soak measures transport
under load. It gives no upper bound for evacuation cost or scouting on
large islands.

### M012 warehouse dispatch

| Decision | German Gold | RttR secondary evidence | Earlier native | Corrected native |
|---|---|---|---|---|
| Specialist order | Register on a qualifying flag. Test stock and reachability later. | `iwAction` calls the specialist service. The chosen store can debit before release. | Required an immediately available employee and exit. | Queue by flag ID and job. Resolve on a 16-frame pulse, retry a busy supplier and debit at departure. |
| Exit and goods | Ordinary workers ignore ware slots. Voluntary exports check fullness for either kind. | `nobBaseWarehouse::handleLeaveEvent` prioritizes people. Only wares need space. | A return claimed the outgoing gate. Even a reserved export ware could block people. | Incoming personnel walk independently. Goods still need capacity. Voluntary personnel exports are deliberately exempt under D61. |
| Congested roads | One human. Promotion after 100 qualifying uses net of decay requests a donkey. | `nofCarrier` evaluates productivity over 6,000 frames. | One human per segment, no promotion. | Staff independent roads from their eligible depots. Promotion and donkey work remain research findings. |
| Labels | German action tips and bitmap fonts from the installation. | Separate UI, translations and assets. | A provisional diagnostic used the small numeric font. | No synthetic disabled reason. Use the original specialist tips and normal font. |

See the [dispatch source map](M012_DISPATCH_EVIDENCE.md), [road use
evidence](M012_ROAD_USAGE.md) and [UI comparison](M012_UI_AUDIT.md).
The pinned revisions and notices above apply. No upstream code was used.

## Freight interruption

**Secondary-reference behavior, 25 December 2026.** The local RttR and
libsiedler2 revisions and notices match the table above. In
`libs/s25main/GamePlayer.cpp:525–653` and `Ware.cpp:105–144,260–270,315–344`,
RttR revisits player freight on edits, changes road jobs, releases a lost
goal and checks for storage. `figures/nofCarrier.cpp:377–445,582–615,891–903`
rechecks handoffs and exchanges but can lose cargo on job loss. Player-wide
edit work avoids polling every tick. Its collection and coin scoring and
destructive interruption do not apply here. libsiedler2 covers file formats.

Local Widelands `c5ceba048802cea09929a668f1750eca3ea051f9` has
GPL-2.0-or-later notices in the reviewed files. Under `src/economy/`,
`road.cc:290–366` and `flag.cc:711–810` refresh affected endpoints.
`transfer.cc:120–155`, `ware_instance.cc:311–371,576–581` and
`request.cc:474–484` distinguish arrival, a failed transfer and idle
supply. `economy.cc:142–210,1370–1388` defers split checks and balancing,
which can still cost a component search. The useful distinction is between
physical custody and an order that can end independently. Native dispatch
retains Gold's schedule, cost and stock policy. No district mechanism,
code or data was imported.

## M014 · Complementary routing evidence

The [M014 comparison](M014_WIDELANDS_COMPARISON.md) uses the revisions
and license review above for Settlers-specific context. It follows
Widelands separately for search workspaces, task transitions, capacity
wakeups and timed walking. Native regression oracles retain Gold exit
order, loading terms, carrier turns, projection and sprite cadence.
See [results](M014_VERIFICATION.md) for the Rust measurements.

## M015 · Secondary siege references

Reviewed locally at s25client `ae98f3f488e688a8d0826e9306087fd374a3c23e`
(GPL-2.0-or-later). `nofCatapultMan.cpp:107–146` filters visibility and
attackability. `CatapultStone.cpp:95–122` separates flight and exact-hit
handling. A miss there creates a random environmental graphic 502 or 503
at a free destination. Gold writes decoration 3 (503 with shadow 603)
on the empty-object branch, including a vanished target. The native
implementation follows Gold and spends no extra draw.
`nobMilitary.cpp:1509–1541` includes survival logic. Separating
a projectile from the launcher is useful engineering precedent. The
diplomatic and visibility restrictions and extra survival checks do
not apply to the [Gold model](M015_CATAPULTS.md). No code was reused.

The local libsiedler2 revision `62d848dfcfc9d6be715953377b838ac24f995106`
(GPL-2.0-or-later headers, GPLv3 COPYING) supplies no targeting authority.
The [Widelands comparison](M014_WIDELANDS_COMPARISON.md) at
`c5ceba048802cea09929a668f1750eca3ea051f9` (GPL-2.0-or-later) is relevant
to demand and display scheduling. Its request tracking in `request.cc:412–510`
is useful for distinguishing in-transit and missing goods. Native siege
uses the existing M014 reservations and interpolation, with no imported
economy, timing or presentation rules.

## M015.6 · Camera engineering

**Secondary-reference behavior.** Rechecked the revisions in the provenance
table. In s25client, `libs/s25main/world/GameWorldView.cpp:66–155` separates
a target zoom from an effective zoom, interpolates the scale and inverts
it for input. Its DPI-adjusted view would couple two choices that M015.6
keeps separate. libsiedler2 supplies file formats and has no authority
over these controls. Widelands at `c5ceba048802cea09929a668f1750eca3ea051f9`
(`COPYING` and GPL-2.0-or-later header in `src/ui/wui/mapview.cc`) uses
floating views, animated transitions and a jump around the last mouse
position at lines 616–624. Anchoring is applicable. Fractional transitions
would introduce additional sampling phases for indexed art. The native
implementation uses exact discrete steps. No reference code was imported.

The [detailed Widelands inspection](M015_6_WIDELANDS_COMPARISON.md)
follows wheel events through field selection, atlas sampling, draw
queues and SDL presentation. The [native measurements](M015_6_RENDERING_PROFILE.md)
evaluate field indexing and raster reuse on the X270.

## M016.1 · Opponent development

The [local RTTR investigation](M016_1_RTTR_AI.md) traces the factory,
difficulty settings, planners, commands and aftermath. Compare the
[Widelands scheduler and economic decisions](M016_1_WIDELANDS_AI.md)
and [native recommendations](M016_1_AI_COMPARISON.md). In particular,
a maximum job count cannot bound several path searches inside one job.
Neither RTTR alliance expiry nor attackable-only catapult filtering
belongs in the native policy. See the [measured corridor cases](M016_1_AI_BENCHMARKS.md)
before choosing a flag spacing.

## M017.4b.2 · Bears and decorative objects

**Secondary-reference behavior.** At the revisions and licenses above,
RttR `MISS203.lua:209–214` agrees with the installed RTX on six starts.
Its `noAnimal.cpp:285–288` tests the shared edge for snow. Gold checks
the entire destination node. That difference matters on the edge of a
snowfield. RttR `MapLoader.cpp:372–428` associates extra words starting
at C833 with MIS5. There are no matching initialized Gold descriptors
or shipped placements. The [editor catalogue](M017_4B_2_CAMPAIGN.md)
keeps the artwork separate. The libsiedler2 map reader in
`src/ArchivItem_Map.cpp:125` also distinguishes extra animal records.
Gold's load order determines which ones become actors.

[Widelands comparison and license](M015_6_WIDELANDS_COMPARISON.md)
apply to `src/logic/map_objects/bob.cc:707–742` at the same revision.
Render-time interpolation avoids display-rate dependence. Native play
retains Gold's destination-relative step, elevation rounding and sprite
phase, reusing the existing walker projection. No external code was used.

## Campaign CPU barriers

**Secondary-reference behavior.** The local revisions and license
observations [above](#scope-and-provenance) apply. In s25client
`ae98f3f4`, paths below are relative to `libs/s25main/`.
`lua/LuaWorld.cpp:101–104` delegates to `world/GameWorldBase.cpp:724–732`.
The set includes the center and complete rings through the requested
radius. `world/MapBase.h:83–86,118–165` and `world/MapBase.cpp:32–84`
use staggered, wrapping neighbors. The result is an inclusive hexagon.

[Merri's distance reference](https://v5.settlers2.net/reference/concepts/distance/)
correctly distinguishes this geometry and the Borderland resource check
from Gold. There is an important consequence for actual construction.
`ai/aijh/AIResourceMap.cpp:97–100` filters Borderland scores, and
`AIPlayerJH.cpp:958–963` in that directory uses this resource for the
four military types. It can therefore influence military selection.
`Jobs.cpp:95–153` also supports a supplied position without a search,
including the Lua route in `AIPlayerJH.cpp:2109–2128`. A scoring filter
alone cannot enforce an invariant on every placement.

In `data/RTTR/campaigns/roman/`, `MISS209.lua:153–176` reinstates the two
zones on start and restore. `MISS205.lua:192–202` specifies all eleven
VI records. Gold activates ten. The libsiedler2 checkout at `62d848df`
has no equivalent AI check. No code, team conventions or campaign
changes were imported. See the [German evidence](ARCHAEOLOGY.md#campaign-cpu-barriers--28-december-2026)
and [native rule](CAMPAIGN_BARRIERS.md).

## M013 · Accounting for troops away from a post

**Secondary-reference behavior.** At the pinned s25client revision
`ae98f3f4` (GPL-2.0-or-later file header),
`libs/s25main/buildings/nobMilitary.cpp:84–90,907–912,1157–1164,1209–1255`
tracks troops on missions, ordered soldiers and distant capturers in
addition to the garrison. Separating those counts is useful when checking
overlapping deliveries and attacks. The native game preserves its
[proactive replacement policy](M013_FOLLOW_UP_ATTACKS.md) and its own
capture queue. No RttR code or balancing rules were imported.

## M016.8 · Production and training

**Secondary-reference behavior.** Rechecked s25client `ae98f3f48`
(GPL-2.0-or-later headers) under `libs/s25main/ai/aijh/`.
`BuildingPlanner.cpp:329–345` considers miners and food producers,
including an optional charcoal industry. `AIPlayerJH.cpp:1397–1410`
concentrates training and schedules frontier connections.
`Jobs.cpp:236–247` requests prospectors and secondary roads. Fixed
industry counts, intentional disconnection and the optional industry
are inappropriate here. libsiedler2 `62d848d` concerns data formats.

Widelands `c5ceba0488` (GPL-2.0-or-later) distinguishes present and
associated soldiers in `src/logic/map_objects/tribes/trainingsite.cc:225–252`.
Accounting for journeys avoids duplicate requests. The native engine
already tracks its own incoming reinforcements. The resource tally in
`src/ai/defaultai.cc:1490–1507` reads deposit amounts directly. Native
planning depends on survey reports, failed extractions and stores.
Neither reference supplied code, economic ratios or timing.

## M016.8a · First conventional attack

**Secondary-reference behavior.** Rechecked the [AIJH investigation](M016_1_RTTR_AI.md#selecting-an-attack)
at s25client `ae98f3f488e688a8d0826e9306087fd374a3c23e`
(GPL-2.0-or-later AI source), with the same map-library checkout
libsiedler2 `62d848dfcfc9d6be715953377b838ac24f995106` (GPL v3
COPYING, individual notices). `AIPlayerJH::tryToAttack` samples
military buildings, requires visibility and permission and aggregates
attackers. Sampling reduces expected work but offers no strict bound
on route probes. Empty-HQ inspection, difficulty tests and team
visibility do not describe Gold's player knowledge.

Widelands `c5ceba048802cea09929a668f1750eca3ea051f9`
(GPL-2.0-or-later, `src/ai/defaultai_warfare.cc`) rotates observations
around military sites. See the [earlier comparison](M016_1_WIDELANDS_AI.md).
A remembered target list can amortize discovery but requires invalidation
after transfers and save restoration. The native implementation reads the
current ordered origin index through owner sight, rotates only visible
targets and limits evaluated targets and walks. No outside code, AI
parameters, difficulty bonuses, naval attacks or alliance rules were used.

## M020.1 · Die Schuhe

The local [xi-void/rttr-tyrannus revision 3488bde5412c3760be784db661ba869b3ba0e2ab](https://github.com/xi-void/rttr-tyrannus/tree/3488bde5412c3760be784db661ba869b3ba0e2ab)
is the user-selected scenario reference. Its README and REPORT credit
Peter Wiem for the map and story. No license file was present in that
checkout. The map and supplied narrative remain user-installed content.

Inspected the setup and mission handlers for the six slots, Roman stock,
five allied opponents, ownership versus sight, cumulative harbor counts,
arrival-order side events, earned diary order, storage retries and the
last enemy depot condition. The native implementation uses Gold stock
presets for the computers, the supplied explicit human stock, native
construction completions, 15 native ticks between dialogs and the Gold
post office. The reference samples increases in harbor count and embeds
Lua in its saves. Coloniae rebinds a verified external book. No Lua,
RttR artwork, lobby, AI policy or engine code is imported.
