# Coloniae II milestone roadmap

**[Public Playtest 1](PLAYTEST_BUILD.md)** freezes gameplay at the recent
M016.8d, tool supply, HQ road grid and M020.1 work. Scope covers Windows
host integration, Linux preservation, distribution and verification.
The [distribution review](PLAYTEST_VERIFICATION.md#release-preparation-review)
covers the two planned packages. Native Windows 10 and 11 testing remains
an objective for the experimental Windows playtest.

See the [player guide](PLAYER_GUIDE.md) for playable features and
[testing guide](TESTING.md) for installation checks and benchmarks.

The [Coloniae II migration](MIGRATION.md) changes the Linux host and
project identity. The simulation milestones, open verification gates and
pause on the visual overhaul remain in effect.

**[M020.1 · Native TOML campaigns](NATIVE_CAMPAIGNS.md)** brings the
declarative campaign work forward independently. [Verification](M020_1_VERIFICATION.md)
covers the external Die Schuhe book, the unified **Kampagnen** browser,
numbered mission lists, persistent unlocks, events, rewards and v22
continuation. Tyrannus II–X are declared placeholders. A full military
playthrough remains open. M016 verification continues independently. M017 and general modding retain
their existing scope and order.

**[M015 siege warfare](M015_VERIFICATION.md#final-review) is implemented.**
[M014 movement and logistics](M014_VERIFICATION.md) is complete.
[M013](M013_VERIFICATION.md) campaign acceptance and outstanding presentation
checks continue independently, including [shipping](M013_SEAFARING_VERIFICATION.md).
The [Roman IV road correction](M013_ROAD_OCCUPANCY.md) extends the M013
physical map checks to cleared and regrown terrain across settlements.
[M016.6 recruitment, promotion and defense](M016_6_VERIFICATION.md) adds
the [Military Academy](PLAYER_GUIDE.md#military-academy) as an intentional
gameplay extension. It holds [six coins](M016_6_VERIFICATION.md#six-coin-academy-follow-up)
and trains up to twelve soldiers, with up to four promotions per coin.
See the [Roman IV artwork checks](M016_6_VERIFICATION.md#academy-artwork-on-roman-iv)
for the shared gateway and frame. It builds on
[M016.5 survey and extraction](M016_5_VERIFICATION.md),
[M016.4 production and capacity](M016_4_VERIFICATION.md),
[M016.3 roads and logistics](M016_3_VERIFICATION.md),
[M016.2 siting](M016_2_VERIFICATION.md) and the [M016.1 audit](M016_1_VERIFICATION.md).
The [M016.3 grid follow-up](M016_3_GRID.md) checks two-step road loops,
carrier costs and the delayed one-crucible bakery.
The optional [visual overhaul](#visual-overhaul) is paused until further notice.
[M016.7](M016_7_VERIFICATION.md) covers early freight, construction supply
and the choice of territorial posts. Its [follow-up](M016_7_RECOVERY.md)
checks survival, district capacity and mining under expansion.
[M016.8](M016_8_VERIFICATION.md) investigates supply interruptions,
recruitment, Academy capacity and frontier staffing.
The [coin allocation follow-up](M016_8_COINS.md) checks competition
between Academies and all four garrison types in both builds.
[M016.8a](M016_8A_VERIFICATION.md) covers reconnaissance, the first
coordinated attack and campaign treaty changes.
[M016.8b](M016_8B_VERIFICATION.md) uses generals for offensives and
tests recovery, reinforcement and consolidation. See the [final review](M016_8B_REVIEW.md).
[M016.8c](M016_8C_VERIFICATION.md) adds competitive siege planning.
[M016.8d](M016_8D_VERIFICATION.md) investigates counter-siege warfare
and consolidation of occupied territory.
The [M016.4 tool supply follow-up](M016_4_TOOLS.md) tests depleted
openings and competition with armories through 300k ticks.
The [one-axe investigation](M016_4_IRON.md) traces iron distribution,
replacement mines and recruitment in the same openings.
Shipping and [integration](#upcoming-vanilla-work) remain separate stages before
[general extensions](#future-extension-work).

The proposed [M017 launcher and gameplay profiles](#m017--native-launcher-gameplay-profiles--mod-configuration)
follow M016.9 verification. Current game rules and startup paths stay in effect.

| Priority | What counts as complete |
|---|---|
| Presentation | Match Blue Byte graphics, sound and interaction. A player can find and operate each mechanic through its intended original interface without diagnostic commands. |
| Simulation | Preserve gameplay rules, timing, travel, capacity and conservation. Use deterministic, scalable algorithms with measurable costs and reliable recovery. |
| Extensibility | Keep German Gold the default. Require explicit profiles for other content and independent tests for vanilla behavior. |

Use the [milestone checklist](../AGENTS.md#milestone-verification-and-git)
for each implementation. Leave a tested native release executable and a
dated report with commands, results, provenance, open questions and a
reproducible headless baseline. Distinguish source evidence, automated
fixtures, interactive runs and direct DOS comparisons. Compare performance
on representative workloads before choosing targets.

## Delivered scope and evidence

The reports below describe what each build verified. A completed milestone
can still leave gaps in the full game.

| Stage | Scope and exit evidence |
|---|---|
| [M001 · complete](M001_VERIFICATION.md) | Native terrain viewer, fixed 8 Hz simulation clock, separate gameplay RNG, real read-only map and graphics adapters, camera, overlay, geometry/timing tests and a headless clock baseline. No economy. |
| [M002 · complete](M002_VERIFICATION.md) | Verified incident terrain, height flags, local site and road-step queries. Tick-stamped replay probes, exact checkpoints and headless measurements. Three native visual regression fixtures. Evaluated the shifted map against stored lighting and sites. Direct DOS frames remain unavailable. |
| [M003 · complete](M003_VERIFICATION.md) | Flag placement and physical roads with stable IDs, splits, cancellation and removal. Deterministic backward walking and ware searches. Confirmed costs on seeded partitions and edits, tie order, water restrictions and shortcut invalidation. Uncached baseline on 2,304 flags. Native construction fixture with installed art. |
| [M004 · complete](M004_VERIFICATION.md) | Found one Roman HQ on a valid player start. Read Gold stock, recruit helpers, dispatch a porter and relay one board across two staffed land roads. Retain the delivery in a real flag slot. Check reservations, full flags, interrupted and restored paths, conservation, frame fingerprints and replay. Run `--delivery` or the headless delivery example. |
| [M005 · complete](M005_VERIFICATION.md) | Level and construct two workplaces from HQ supplies. Staff them, fell a tree, process the log and carry the new board into storage. Verify material conservation, script timing, interrupted transport, replay and 13 native frames. Measure simultaneous road removals and demand selection across ten linked sites. Run `--timber` or the headless timber example. |
| [M006 · complete](M006_VERIFICATION.md) | First classic desktop with original UI assets and construction controls. Verify Bauhilfe, one-shot flag button targeting, rapid road clicks, paused cancellation, HQ stock, road and flag demolition, matching keyboard replay, mission scenery and clipped redraw. Run `--play`. |
| [M007 · complete](M007_VERIFICATION.md) | Play one Roman settlement with farms, food, four mines, smelting, tools, original distribution and tool controls. Verify the Gold activity and building windows, right-click dismissal, anchored X11 scrolling and V playback against DOS captures and deterministic replay. Run `--economy` on AKARTE07. Check physical handoffs, meal and deposit accounting, two 50,000-tick replays, native frame checks and 100,000 ticks on 1,104 connected roads. Report throughput, stalls, route cost, memory and tick time. |
| [M008 · complete](M008_VERIFICATION.md) | [All remaining Roman buildings](M008_BUILDINGS.md). Verify selection, sites, staffing and live panels for 16 additions. Test growth, hunting, quarry depletion, production and recruitment, local store deliveries under isolation, promotion, sight and uncontested occupation. Limit ports to land service, shipyards to boats and artillery to waiting for a target. |
| [Native saves · complete](NATIVE_SAVES_VERIFICATION.md) | Ten manual slots, a dedicated autosave, atomic v1 saves, deterministic resume, command order, RNG, interrupted jobs and [five playback speeds](#playback-during-normal-play-and-resume). |
| [M009 · campaign build](M009_VERIFICATION.md) | [Territorial rules, military, ships, AI and mission events](M009_CAMPAIGN.md). Check installed campaign fixtures, victory, defeat, unlocks, extended sessions, original graphics and local effects. Full interactive campaign playthroughs and DOS comparisons remain open. |
| [M009 follow-up · verified](M009_VERIFICATION.md#automatic-road-construction) | Automatic flag connections, manual steps, waypoints, legal junction splits and [starting-flag cancellation](M009_VERIFICATION.md#starting-flag-cancellation). Checks covered grade markers, backtracking, rejection, duplicate clicks, pause, recruitment and restored replay. |
| [M010 · verified](M010_VERIFICATION.md) | [German startup and main menu](M010_STARTUP.md), free-play map and stock selection, unlocked campaigns, load and resume, game size and session return. The CLI retains explicit starts and the viewer. |

The two verified M009 recovery points on `main` are `e40989a` for the campaign
build and `10e60d6` for automatic roads and starting-flag cancellation.
They were reviewed and committed separately before M010.

### Current limits

- **Victory and defeat.** [HQ loss](M013_SAVE_INTEGRITY.md#territorial-survival-and-objectives)
  ends the human player's World Campaign game. Roman chapters use scripted
  objectives. Free Play domination counts remaining opposing completed
  buildings, including isolated posts.
- **Partial integration.** Intro and Credits are disabled. Players can
  [reinforce an attack](M013_FOLLOW_UP_ATTACKS.md). Eligible Roman missions
  also support [ships and trade routes](PLAYER_GUIDE.md#ships-and-trade-routes).
  Fleet navigation and combat timing still need comparison. [M011](M011_AUDIO.md)
  adds the options panel, playback and visible work sounds. Per-cue
  timing and hardware fidelity still need comparison.
- **Unverified in full play.** [Campaign fixtures](M009_VERIFICATION.md#verification-scope)
  exercise scripted events, unlocks and selected encounters. Progression
  through all 19 chapters by ordinary play remains open. See the
  [campaign source map](M009_CAMPAIGN.md) for combat, AI and shipping limits.
- **Reported issues.** [G01, G02 and W01](KNOWN_ISSUES.md) await matching
  DOS comparisons. M012 addresses the displaced-carrier case of L01.
  The original L01 save was unavailable. The [post-display reports](KNOWN_ISSUES.md#post-display-playtesting)
  have [native fixes and verification](M013_VERIFICATION.md#post-display-corrections).
  L03 has a private replay fixture. Keep the remaining differences
  separate from the corrected symptoms.

## Native saves and reproducible debugging

The original unnumbered save milestone sits between M008 and M009. See
the [player guide](PLAYER_GUIDE.md#save-and-load), [format and validation](NATIVE_SAVES.md),
[initial verification](NATIVE_SAVES_VERIFICATION.md) and [Gold interface verification](GOLD_SAVE_INTERFACE.md).

- Preserve native v1–v21 compatibility. Select extensions only when needed,
  including [v3 for pending road orders](NATIVE_SAVES.md#pending-road-command-extension-v3),
  [v17 for surveys](NATIVE_SAVES.md#surveys-v17), [v18 for Academies
  and rival management orders](NATIVE_SAVES.md#military-academy-v18),
  [v19 for field defense](NATIVE_SAVES.md#field-defense-v19),
  [v20 for campaign diplomacy](NATIVE_SAVES.md#campaign-diplomacy-v20) and
  [v21 for offensive history](NATIVE_SAVES.md#offensive-history-v21).
  Keep host settings separate from replay state.
- Save at a tick boundary. Retain the complete mutable settlement, future
  orders, identifiers, timers, scheduler and gameplay RNG. Rebind the
  installed map, scripts and rules after checking their fingerprints.
- Preflight the snapshot and atomically replace a selected file outside the
  installation. Validate a separate candidate before changing the live game.
  Check partial writes, missing or incompatible data, corrupt files and backups.
- Match German Gold file windows at native pixel scale. Keep one manual
  recovery copy. Schedule autosave on completed ticks at 15, 30, 60 or
  120 simulated minutes. Verify pause, continuation and slot isolation.
- Compare exact state and ordered outcomes with uninterrupted runs. Exercise
  construction, production, carrying, full flags, demolition, disconnected
  networks, additional stores and sustained large-settlement work.
- Preserve a pre-failure save privately. Follow the [report workflow](KNOWN_ISSUES.md#collecting-a-reproducible-report).
  The mill observation has a repeatable checkpoint.

Read-only DOS save translation remains an optional compatibility track once
the native state model is stable. Preserve originals, report uncertain
fields and decline unsupported versions. Public releases require independent
provenance and license review.

### Playback during normal play and resume

The [Gold input trace](ARCHAEOLOGY.md#input-and-host-pacing) verifies V at
1× and 2× and clock icon 146. The native host adds 4×, 8× and 16×.
Count the previous interval at the previous rate, preserve sub-tick time
and debt across pause, and expose any lag. The 8 Hz logical step is constant.
Check every pair of save and load rates across the scheduler wrap, including
slow redraws, road drafting, queued orders, and pause. Measure release
throughput on the installed economy and the headless linked-mill workload.
The [measurements](NATIVE_SAVES_VERIFICATION.md) distinguish physical X11
from virtual-display checks.

## Vanilla Gold Edition

Use the [two fidelity policies](ARCHITECTURE.md#two-fidelity-policies).
Trace reconstructed Blue Byte functions and verify against the read-only
German installation. Keep comparisons and original resources outside the
repository. Record deliberate differences in [DEVIATIONS.md](DEVIATIONS.md).

### M010 · Original main menu and game startup

The [startup source map](M010_STARTUP.md) follows the first launch,
session return and victory paths. The original German installation supplies
the indexed pictures, World mask, controls, type and labels. The launcher
uses the same session initialization as CLI starts. `--viewer` preserves
direct access to the default map.

**Exit check passed.** The [release verification](M010_VERIFICATION.md)
covers the no-argument title, selected free game, Roman and World play,
native saves, cancelled and failed loads, resume, return and quit.
The [Roman selection correction](M010_ROMAN_VERIFICATION.md) verifies
that I and II open immediately, that wins are recorded separately and
that II starts the correct mission and diary by mouse or keyboard.
Compare menu and CLI checkpoints at ticks 0, 1 and 64. Captured victory
presentation in a full DOS playthrough, multiplayer setup, intro playback
and the credits sequence remain outside this result.

### M011 · In-game options, sound and music

- Trace the options window in `game/gamemenu.cpp` and the sound paths
  from startup to playback. Reproduce the installed art, typography,
  navigation and right-click dismissal. Connect the existing
  [save and load windows](GOLD_SAVE_INTERFACE.md), README, documentation
  and help. Persist configuration outside the installation.
- Investigate the installed MIDI/XMIDI sequences, original timing,
  transitions and loop points. Use a suitable native software synthesizer
  to play the user's sequences directly. Preserve sequencing and avoid
  substituting pre-rendered recordings. Verify separate music and effects
  enablement and volume controls.
- Build on the [existing click and message effects](M009_CAMPAIGN.md#presentation).
  Verify interface, construction, production and military cues against
  German DOS gameplay. Keep audio device state and timing outside replay.

**Native implementation and verification.** The [audio guide](M011_AUDIO.md)
covers the 120 Hz sequencer, default Sound Blaster-style FM, optional
stereo FM and FluidSynth, the native effects mixer and XDG settings.
[Release verification](M011_VERIFICATION.md) covers the German windows,
pause, save/load, repeated backend changes, live signal and checks at each
simulation speed. Direct DOS timing comparisons for all individual work
and military cues and subjective listening acceptance remain open.

### M012 · Complete player interaction

- Complete original contextual building and warehouse controls, construction
  cancellation, demolition, worker dismissal, recovery and return to an
  appropriate reachable store. Preserve worker identity, goods and claims
  through interruption. Exercise both connected and isolated cases.
- Expose military occupation, recruitment, attacks, shipyard and expedition
  orders, and remaining economic settings through their Gold controls.
  Route gameplay actions through existing tick-stamped commands.
- Connect the flag action to the [M009 geologist expedition](M009_CAMPAIGN.md#field-work-and-shipping).
  Verify departure, survey results, discovery signs, associated sounds,
  interactions and return. Keep one expedition implementation.
- Audit road controls and context actions for fidelity. Preserve existing
  automatic flag connections, waypoints, manual steps, backtracking and
  starting-flag cancellation. Fix demonstrated defects only. Retain the
  [documented short-draft behavior](M009_VERIFICATION.md#starting-flag-cancellation).

**Exit check.** Manage a settlement and issue campaign orders through the
mouse interface without diagnostic shortcuts. Verify disabled and cancelled
actions, pause, repeated clicks and save/resume. Compare the resulting
ordered commands and checkpoints with equivalent headless runs.

**M012 release scope.** [The player guide](M012_PLAYER_INTERACTION.md)
covers the controls and the [verification record](M012_VERIFICATION.md)
identifies the separate X11, replay, economy, exploration and battle
scenarios. [Recovery](M012_RECOVERY.md), [management](M012_MANAGEMENT.md)
and [field work](M012_EXPEDITIONS.md) describe their source evidence.
Current sight is separate from remembered terrain. The v4 extension
preserves assignments and policies. The M012 [warehouse correction](M012_DISPATCH_EVIDENCE.md)
separates freight capacity and personnel, saves pending requests in v5
and restores [Gold specialist tips](M012_UI_AUDIT.md). The [road usage
investigation](M012_ROAD_USAGE.md) documents the separate donkey role.
One continuous campaign demonstration
covering every acceptance step remains unverified. No M013 work is included.

The [construction window correction](M012_CONSTRUCTION_WINDOWS.md) covers
the Gold order panel and the transition at completion.

### Intermediate · Fullscreen and logical resolution scaling

The [display report](DISPLAY_VERIFICATION.md) covers the classic and
widescreen game desktops, 640 × 480 launcher, sharp and integer scaling,
explicit stretch, shared input mapping, XFCE fullscreen and native checks.
This presentation milestone leaves the numbered sequence unchanged.

### M013 · Vanilla fidelity, stability and refinement

[The verification report](M013_VERIFICATION.md) separates implemented work,
installation checks, direct DOS evidence and the remaining campaign gate.
The preceding [M012 release](M012_VERIFICATION.md) remains the comparison point.

Start from [open reports](KNOWN_ISSUES.md) and compare the affected states
with Blue Byte handlers and German DOS behavior before changing them.
Keep this milestone focused on the original game.

| Priority | Evidence required |
|---|---|
| [Bottom toolbar](M013_VERIFICATION.md#bottom-toolbar) | Compare all four flat controls with German Gold, including hover, press, Post and Bauhilfe. Check that the Festung buttons stay raised. |
| [Stranded freight](M013_FREIGHT.md) | Verify both Roman III coins through receipt, restore after cuts, distinguish full-flag waits from broken orders and reconcile stock across repeated network edits. The matching DOS freight trace remains open. |
| [Donkey loads](M013_DONKEYS.md) and [border stones](M013_BORDERS.md) | Check all poses and all four owners with the installed art. Extend the DOS comparisons to obscured stones, fog and missing traffic directions. |
| [Frame pacing and pointer input](M013_PERFORMANCE.md) | Compare CPU and accelerated presentation at 854 × 480 sharp fullscreen across simulation speeds. Keep original hand placement and verify redraws and deterministic continuation. Physical input-to-light timing remains open. |
| [Scrolling and conquest](M013_SPIKES.md) | Repeat pans and three concurrent attacks on the X270. Track 1% lows, capture ticks, redraw cost and retained debt. Compare the rendered frames and saved states against the pre-change release. |
| [Occupation and construction under load](M013_DISPATCH.md) | Revisit the Roman III three-soldier fortress without touching the sliders. Compare sustained road building with the same quiet opening. Keep shared exit, reserve, reclassification, travel and material checks across restore. |
| [Economic reports](M013_HISTORY.md) | Compare Gold controls, production groups and 40-point periods. Check histories through replay and v7 import. |
| [Playtesting corrections](M013_PLAYTESTING.md) | Check warehouse departures against gate availability, all three flag groups, permanent exploration, mouse attacks, shared information fields and reminder cleanup across restore. Keep the missing original fixture and exact Gold comparisons open. |
| [Save integrity and territorial survival](M013_SAVE_INTEGRITY.md) | Required for M013. Reproduce the loaded entrance loss, restore combat, evacuation and ashes, retain isolated garrisons and their protected economies after HQ loss, and continue the Roman gateway objective. Check replacement depots, Free Play and national defender art. |
| [Military conquest and combat](M013_CONQUEST.md) | Keep one physical footprint across all economies. Verify recapture, road disconnection and reconnection, real supplies, [follow-up orders during combat](M013_FOLLOW_UP_ATTACKS.md), combat restore, observation controls and separate HQ defeat. Track the [computer planner](KNOWN_ISSUES.md#m013--captured-posts-and-the-computer-player) for its own later review. |
| [Garrison strength and evacuation](M013_RECONNAISSANCE.md) | Compare pennants with actual occupants. Verify storage loss, walking survivors, casualties at flags and restoration during both skeleton stages. |
| [Player mail](M013_MAIL.md) | Verify senders, silence during temporary shortages, filtering, cue selection, camera, retention and restore. Verify the emergency program before enabling its sender. |
| [Freies Spiel](M013_FREE_PLAY.md) | Exercise supported maps, human seat, leader profiles, stock, starts, sight, alliances and both goals. Revisit HQ loss and full AI decisions against DOS. |
| Automatic traffic upgrades | Count successful enlistments and pickups net of decay. Change land surfaces and ordinary flags at 100. Verify one human and one physical donkey, busy and empty stores, splits, interruption, conservation and restored service. See [Gold evidence](M012_ROAD_USAGE.md). |
| G01 and G02 | Compare working and idle mill sails, bakery smoke and armory smoke (`Waffenschmiede`) at matched production phases. Check the original offsets, cadence and shadows. |
| W01 | Compare native roaming with the original. Follow an individual animal between nodes, distinguish motion from new spawns and verify hunting interactions. Run the [optional forest playtest](FOREST_WILDLIFE.md) separately and compare hunter deliveries and animal counts with and without hunting. |
| L01 | Reproduce the worker report after road removal. Distinguish legitimate isolation from failed recovery despite a usable route. Account for the worker and any carried ware. |
| [L03 · Fortress occupation](KNOWN_ISSUES.md#l03-fortress-occupation) | Replayed the two-fortress save at 1×, 2× and 4×. Keep the shared-node and isolated controls for the later movement review. |
| [B01 · Building destruction](KNOWN_ISSUES.md#b01-building-destruction-lifecycle) | Verify fire, ashes, clearance and mid-stage restoration against the row clock. Compare collateral losses and exceptional site refreshes in Gold. |
| [G03 · Coin delivery stop sign](KNOWN_ISSUES.md#g03-coin-delivery-stop-sign) | Keep the Roman fortress DOS pixel check and all four garrison toggle fixtures. Extend matched comparisons to other national artwork. |
| [U01 · Concurrent windows](M013_VERIFICATION.md#concurrent-windows) | Keep inspections live alongside settings. Verify overlap, folding, dismissal, invalidation, modal isolation and input through fullscreen and resize. |
| [U03 and L05 · Building information and warehouse management](M013_VERIFICATION.md#building-information-and-warehouse-management) | Verify independent C/S, German Gold glyphs and policy marks. Exercise real shipments, a blocked first choice, promoted soldiers and mid-transfer restoration. Keep contested cases open for campaign play. Test maritime storage in the [intermediate milestone](M013_SEAFARING.md). |
| [L04 and U02 · Garrison management](M013_VERIFICATION.md#military-occupation-and-selection) | Check occupied slots, rank preference and physical returns on consecutive inland clicks. Preserve independent windows, generals-first grouping and activity-only selection marks. Recheck contested dispatch and capture during campaign play. |
| Other presentation gaps | Compare matched DOS frames, including diary text, fog, national artwork and combat. Recheck [nation and rank during engagement](M013_COMBAT_FRAMES.md). Preserve the existing terrain, HQ, worker and road fixtures. |
| Campaign behavior | Check combat timing, reinforcement and retreat, AI priorities, contested resources, transfer of captured economies and interrupted land journeys against the [M009 limitations](M009_VERIFICATION.md#open-verification). |

**Exit check.** Complete interactive Roman campaign playthroughs across
all ten chapters and verify progression through the nine World Campaign
maps, including unlocks, victory, defeat and restored sessions. Run extended
large-economy stress and stability tests. Compare uninterrupted and restored
commands, RNG and checkpoints, check worker and resource conservation, and
profile tick time, route cost, throughput, memory and stalls. Report any
remaining discrepancies and their player impact. Establish a stable, visually
faithful and substantially complete vanilla release before extension work.

**M016.8 follow-up.** Verified [foresters, national construction art and
coin defaults](PLAYTEST_AKARTE06.md) on AKARTE06 with the German data.
Matched DOS captures remain open.
The [v3 forest food comparison](FOREST_WILDLIFE.md#food-comparison)
is a separate opt-in experiment. It leaves the default rules and W01
acceptance checks in place.

## Intermediate milestone · Ship construction, seafaring and maritime logistics

**Native build available for M014.** M013 remains open for campaign and
presentation acceptance. Track shipping here, including the outstanding
M009 and M012 work. See the [implementation report](M013_SEAFARING.md)
and [verification record](M013_SEAFARING_VERIFICATION.md).

| Area | Acceptance |
|---|---|
| Ship construction | Switch a Roman Werft between waterway boats and ships. Follow each board, the worker, the partial hull and launch. Check several yards, interruption, sound and restore. |
| Ports and exploration | Match the Gold site menu and entrance, occupation unlock, builder and material orders, ship register, compass, recall and landing. Preserve the script and live explored world. |
| [Landkarte and harbor lights](M013_SEAFARING_PRESENTATION.md) | Navigate between Roman IV islands with L or the globe. Check discovery, filters, wrapped jumps, national lights and restoration. Compare fullscreen panning with the map open and closed on the X270. |
| Automatic transport | Supply real construction, production and garrisons across roads and seas. Verify personnel, return cargo, admission and export, competing customers, simultaneous expeditions, disjoint networks and lost destinations. |
| [Player-defined routes](M013_TRADE_ROUTES.md) | Create two-port services, configure independent optional limits, unrestricted cargo and departure policies, dedicate several ships, supply an island in advance and recover interrupted cargo. Verify v12 continuation, mine and brewery shipments and the German controls in native play. |
| Stability and presentation | Compare DOS and native play, checkpoint identities and inventories across disruptions. Profile simulation, queues, routes, frame pacing and memory. Keep the private Roman IV regression outside the checkout. |

**Exit check.** Demonstrate sustainable overseas settlements from ordinary
controls through extended demand, route failures, harbor loss and reload.
Keep staged tests and complete campaign acceptance distinct.

## M014 · Pathfinding, movement and logistics optimization

The [maritime follow-up](M014_MARITIME_VERIFICATION.md) extends the M013
two-port service to named cyclic routes with through cargo, a strategic
chart, draft editing and v13 continuation. It also covers validated
in-game replacement across maps and campaigns.
The [manual transport follow-up](M014_MANUAL_VERIFICATION.md) adds
independent holds and orders, ship controls and v14 saves.
The [warehouse follow-up](M014_REPLENISHMENT.md) lets production
inputs replenish independently over long roads and restores a compact
harbor window. [Review checks](M014_REPLENISHMENT.md#final-review)
cover competing arrivals and expedition pickups.
[Automatic waterway service](M014_VERIFICATION.md#waterway-regression)
is required for M014. Verify automatic staffing from existing saves,
mixed freight in both directions, physical recovery and v15 continuation
independently of maritime routes.
The [M014 supply comparison](M014_CONTINUOUS_SUPPLY.md) checks
independent warehouse launches, event-driven matching, shared mine meals,
competing routes and v14 continuation before the M015 siege work.

**Native release complete.** The control is the M013 toolbar revision, including maritime
trade. See the [design](PATHFINDING_AND_MOVEMENT.md), [Widelands comparison](M014_WIDELANDS_COMPARISON.md)
and [verification record](M014_VERIFICATION.md).
The release uses reusable search storage, mode-specific connectivity,
shared supplier searches and display-time civilian movement. It retains
8 Hz timing, economic priorities, road occupancy and the maritime trade
implementation. Physical X11 results, synthetic movement comparisons
and remaining acceptance checks are recorded separately. The
[frame cost follow-up](M014_FRAME_COSTS.md) compares the first M014
release with the optimized occupation and interpolation paths on the
same X270. The [pacing follow-up](M014_PACING.md) measures indexed GL
presentation and the cost of unreachable outdoor work in Roman IV.

The original private copy for the [L03 fortress occupation trace](KNOWN_ISSUES.md#l03-fortress-occupation)
from M013 remains outstanding. The Roman III occupation check and
Roman II combat timings exercise other traces. Compare the original
individual tracks and entrance queues against the recorded ticks when
that copy becomes available. Keep private saves outside Git.

| Required evidence | Exit check |
|---|---|
| Route stability and recovery | Compare exact routes, costs, ties, edit invalidation and recovery across cuts, splits, ownership changes, reconnection and interrupted journeys. Track every worker and consignment. |
| Movement and presentation | Verify slopes, entrances, junctions, carrying, wrapping and transitions at several frame rates, at 1× through 16× and across pause. Compare annotated native runs and matched German Gold frames. |
| Scale and congestion | Profile small through industrial economies, multiple warehouses, saturated flags, synchronized edits and long runs. Attempt synthetic 5,000- and 10,000-worker cases. Record limits and measure the physical X270 before fixing targets. |
| Simulation and compatibility | Compare timing, economic results, RNG, checkpoints, in-flight saves and replay with the M013 baseline. Require conservation, independent rendering and no demonstrated campaign regression. |

**Exit check.** Supply the full benchmark record, profiling and visual
evidence, automated regressions, interactive verification and tested native
release specified in the plan. Investigate unexplained route, timing or
economic differences before sign-off. Keep extension development separate.

## M015 · Catapults, siege warfare and territorial consequences

[Automatic catapults](M015_CATAPULTS.md) use physical stone supply,
random selection from all eligible foreign posts within twelve rings,
independent airborne shots, weakest-rank casualties and normal destruction
and territorial loss. Alliances neither protect posts nor break under
bombardment. Empty landing nodes retain inert stones until replacement.
[Verification](M015_VERIFICATION.md) tracks actual military population,
the last defender and the scenery across saves. It uses Roman IV save 34
as the primary continuation and a controlled Roman V *Im Ödland* frontier
as an additional check. Manual acceptance and remaining DOS comparisons
are open. Civilian capture and inventory transfers remain outside vanilla.

## M015.5 · Interface fidelity and localization

[Proportional UI and the Gold theme](M015_5_INTERFACE.md) share a reference
desktop for painting and input. Both [German and English](LOCALIZATION.md)
installations are supported. Language, scale and theme stay outside the
simulation. See [verification](M015_5_VERIFICATION.md) for private fixtures,
measurements and remaining DOS comparisons. No new national artwork or
theme loader is enabled.

The [fullscreen follow-up](M015_5_FRAME_PACING.md) measures synchronized
OpenGL presentation and the cost of unsuccessful walks across water
during Roman IV production updates. The [worker and display audit](M015_5_PATHFINDING_AUDIT.md)
covers the 30 native professions, freight reconstruction, sparse wildlife,
survey reachability, management windows and the five-speed X270 matrix.
The [intermittent OpenGL stalls](KNOWN_ISSUES.md#intermittent-fullscreen-opengl-stalls)
remain documented for investigation if they become reproducible.

## M015.6 · Independent camera zoom

[Camera controls and rendering](M015_6_CAMERA_ZOOM.md) cover six map scales,
cursor anchoring, wrapped selection and the Landkarte footprint. The M015.5
interface keeps its own reference canvas. See the [verification report](M015_6_VERIFICATION.md)
and [initial physical runs](M015_6_FRAME_TIMES.csv). The follow-up
[compares Widelands](M015_6_WIDELANDS_COMPARISON.md), profiles the native
[renderer](M015_6_RENDERING_PROFILE.md) and records [paired X270 runs](M015_6_RENDERING_BENCHMARKS.csv).
Manual camera and motion review remains open.

## Visual overhaul

The M017 visual overhaul remains paused. Its M017.1–M017.7 identifiers
stay with the visual work. Preserve the original presentation by default
and test the same saves with optional artwork.
The [installation inventory](M017_1_ASSET_INDEPENDENCE.md) tracks the
remaining dependencies. Numbered historical reports keep their original scope.

| Stage | Work and evidence |
|---|---|
| M017.1 · Visual extension infrastructure and Cozy presentation profile | [Schema 1](M017_1_VISUAL_ARCHITECTURE.md), [artist workflow](M017_1_COZY_PROFILE.md), selectable Greenland meadow and blossom tree, [comparisons and verification](M017_1_VERIFICATION.md). |
| M017.1b · Full-color layers and high-density artwork | [Premultiplied rendering](M017_1_VISUAL_ARCHITECTURE.md), [animation sheets, masks and four illustrated meadows](M017_1_COZY_PROFILE.md), [terrain identity audit](M017_1_VERIFICATION.md#greenland-material-audit), [fixed-input comparisons and X270 results](M017_1_VERIFICATION.md#m0171b--full-color-follow-up). |
| M017.2 · Terrain, palettes, lighting and ground textures | [Greenland land studies, 23-ID audit and developer coverage](M017_2_GREENLAND.md). Review the temporary 11 treatment, lava cycling, slopes, shore edges and remaining zoom costs. Animated water remains separate. |
| M017.3 · Greenland water and lava | [Cozy shoreline and surf](M017_3_SHORELINE.md) and [lava](M017_3_LAVA.md) cover Greenland water and volcanic terrain. [Downhill currents](M017_3_DOWNHILL.md) use the local height gradient. [Measured magnified lava](M017_3_LAVA_PERFORMANCE.md) preserves the full loop. The remaining environmental work is split below. |
| M017.4 · Complete Cozy Greenland Vegetation | [Identity audit, artwork and verification](M017_4_VEGETATION.md). Check growth, felling, field harvest, fading, profile coverage and ordinary play at 100%. |
| M017.4b · Greenland surface granite | [Single and twin peaks, depletion and coverage](M017_4B_GRANITE.md). Two families, four rows each and six amounts with matching shadows. |
| M017.4b.1 · Greenland small scenery | [Three pebble types, six decorative stones and two skeletons](M017_4B_1_SCENERY.md). Check the supplied artwork, independent shadows and the fixed stone left by a catapult miss. |
| M017.4b.2 · Campaign objects and wildlife | [Archive inventory, polar bears and save continuity](M017_4B_2_CAMPAIGN.md). Original graphics in both profiles. Private review prepared for manual acceptance. MIS5 remains separate for editor research. |
| M017.4b · Future Wasteland granite | Author a separate set-one collection for both families. Verify the six amounts, shadows, bare-ground contact and quarry runs against Wasteland maps. Retain installed art until then. |
| M017.4b · Future Winterland granite | Author a separate set-two collection for both families. Verify snow contrast, shadows, depletion and quarry runs on Winterland maps. Retain installed art until then. |
| M017.4b · Remaining environmental artwork | Other non-vegetation scenery, animals, environmental variants, shadows and biome reviews remain separate. |
| M017.4c · Buildings, workers, professions and animations | Carry forward the original M017.4 scope. Bind cosmetic frames to authoritative events. Check doors, progress, carried loads, player masks, military cues and occlusion. |
| M017.5 · Civilization-specific interface themes | Extend the existing theme roles for the existing nations. Check both languages, UI scale, picking and Gold fallback. |
| M017.5a · Cozy Sakura HUD | [Shared frame, controls, glove and clock](M017_5A_SAKURA_HUD.md) passed visual review. |
| M017.5b · Cozy in-game windows | [Sakura skin, Post controls and captured scrolling](M017_5B_SAKURA_WINDOWS.md). Ready for manual review. Road and wait hands, content artwork and national variations remain separate. |
| M017.5c · Cozy inventory and illustrations | [Stock pictures, launcher glove and building placement](M017_5C_COZY_INVENTORY.md). Ready for manual review. Installed national buildings and contextual hands remain in use. |
| M017.5c.1 · Cozy window icons | [Game menu, charts, settings and depot controls](M017_5C_1_WINDOW_ICONS.md). Manual review pending. Portraits remain separate. |
| M017.5d · Cozy roads and construction | [Greenland surfaces, helpers, activity buttons and cursors](M017_5D_ROADS_AND_HELPERS.md). Manual review pending. |
| M017.5d.1 · Cozy production controls | [Workshop gears and stopped badge](M017_5D_1_PRODUCTION.md). Both states verified at 1×, 2× and 3×. The shipyard selector, coin delivery and depot policies remain separate. |
| M017.5d.2 · Cozy building controls | [Shipyard order and coin delivery](M017_5D_2_E_CONTROLS_AND_TYPE.md). Reuses stock and window art. Manual check passed. |
| M017.5e · Cozy typography | [Nunito Bold reading face](M017_5D_2_E_CONTROLS_AND_TYPE.md). Eczar headings, independent C and S overlays. The initial typography and [window baseline correction](M017_5E_BASELINES.md) passed manual review. Dense map labels can overlap at 25% zoom. |
| M017.6 · Cozy main menu and living background | [Native launcher, scene format and X270 checks](M017_6_COZY_MENU.md). Opt-in review build. Manual visual acceptance pending. Earlier environmental, interface and AI checks remain open. |
| M017.7 · Cozy setup and save browsers | [Four native screens and settlement previews](M017_7_COZY_BROWSERS.md). Includes failed launch recovery and checks for changed slots. Individual chapter art and community campaign execution remain open. |

## Upcoming vanilla work

### M016 · AI development, economic planning and expansion

**[M016.8d](M016_8D_VERIFICATION.md) matched runs verified.** Computer players manage roads, production,
mining, recruitment, training and defense. [Field interception](FIELD_DEFENSE.md)
uses the same dispatch and return rules for every player. The construction
planner reviews local supply and compares four types of territorial post.
It can keep an opening for civilian construction, survey during construction
and hold additional privates at headquarters. All four kinds of post can
yield scarce coins to an active [Academy](M016_8_COINS.md). Free Play
opponents can supply catapults and coordinate fire with an assault.
The [siege matches](M016_8C_VERIFICATION.md#results-at-300k) show
how often bombardment undoes a capture. Opponents now weigh the
chance of taking the ground under a visible gun, try to reconnect
exposed gains and reconsider an offensive after a loss.
See [what opponents can do](PLAYER_GUIDE.md#computer-opponents) and the
[current limits](KNOWN_ISSUES.md#m016--computer-economies-and-combat).
Remaining work includes maritime expansion, difficulty and integration. The [tournament and observer](TESTING.md#ai-and-campaigns)
are development tools.

**Scenario authority applies at every stage.** Keep scripted constraints
and pacing in the [shared simulation checks](ARCHITECTURE.md#campaign-rules-and-computer-strategy).
The native AI can play more effectively within them. The
[Gold CPU barrier correction](CAMPAIGN_BARRIERS.md) remains in force for
all autonomous garrison placements.

**Permanent rule for all stages.** A computer never leaves a team or
attacks an outgoing ally with conventional forces. Only explicit human
action under the scenario's rules may dissolve an alliance. M015 fire
can destroy an allied post and change ownership of land without changing
any diplomatic relation. A legal human campaign sortie can
release the victim and its direct outgoing allies from their promises to
the human. Preserve unrelated directed protections, fixed teams and
computer pairs across combat, defeat and save restoration.

#### M016.1 · Investigation and evaluation

The [native audit](M016_1_CURRENT_AI_AUDIT.md) and investigations of
[Gold](M016_1_GOLD_AI.md), [Widelands](M016_1_WIDELANDS_AI.md) and
[RTTR](M016_1_RTTR_AI.md) inform the [comparison](M016_1_AI_COMPARISON.md)
and [original proposal](M016_AI_ARCHITECTURE.md). The [runner and
observer report](M016_1_AI_BENCHMARKS.md) records the M016.1 baseline.
Review the [per-seat baseline](M016_1_AI_BASELINE.csv), controlled road
experiment and [verification](M016_1_VERIFICATION.md). Acceptance requires
all 16 cases at 25k and 100k on three seeds, selected 250k continuations,
repeatable non-timing CSV, save/resume equality, legal human secession
and zero AI treaty changes during allied bombardment and extended play.

#### AI stages and review gates

[Siting verification](M016_2_VERIFICATION.md) covers the active construction
planner, observation boundary and work counts. Keep later stages separate.
The [production controls](M016_4_VERIFICATION.md) use explicit material
observations and scripted mines. All four feasible shortages recovered
and all three solo seeds produced boards and meals in both late windows.
The [survey controls](M016_5_VERIFICATION.md) start without signs,
survey flags or mines and follow the actual shipments from two ridges.
A military or naval fixture may supply a legitimate scenario start to
isolate a later stage.

| Stage and prerequisites | Separate exit test |
|---|---|
| [M016.2 · Siting and expansion](M016_2_VERIFICATION.md) | Pass the [mandatory Roman X quarry regression](#m0162--roman-x-quarry-placement). On each of the three seeds, the workable timber control must saw new boards by 25k. A blocked site must yield to a second feasible project. On a constrained pass fixture gain staffed usable land without occupying the only viable large plot with a small house. Reject every illegal foundation. Hidden-state twins must issue identical new placement orders. Count visits and bound them per tick. |
| [M016.3 · Roads and logistics, after .2](M016_3_VERIFICATION.md) | Replay all 56 corridor cells. Match or beat unsplit bulk completion on each staffed control and report single-load latency and staffing costs. Demonstrate a useful parallel path, depot access without the HQ and recovery after a cut with no lost, duplicated or teleported goods. An unchanged impossible link must not trigger repeated full searches. |
| [M016.4 · Production and capacity, after .3](M016_4_VERIFICATION.md) | Separate a cut route, missing tool, exhausted source and genuine capacity limit in four matched fixtures. Each feasible shortage must return to positive deliveries and output by 100k. A stalled producer must not induce duplicate factories. Show positive board and meal increments in each of the last two 25k windows of a sustainable economy. |
| [M016.5 · Survey and extraction, after .4](M016_5_VERIFICATION.md) | On each viable mining fixture, record a physical survey, sign, legal mine and delivered ore by 100k. After exhaustion deliver from a second discovered deposit by 250k. Hidden ore changes may not change pre-survey orders. An ore-free map must stop repeating failed searches until new evidence appears. |
| [M016.6 · Recruitment, promotion and defense](M016_6_VERIFICATION.md), after .4–.5 | From no spare recruiting kits, produce and consume real kits, replace casualties and train at least one new general with accounted coins by 250k in a supplied fixture. Prove a threatened border receives reinforcement without stripping the required home garrison. Repeat with swapped seats. |
| [M016.7 · Construction logistics, economic scaling and territorial expansion](M016_7_VERIFICATION.md) | Verify worker-independent delivery and leveling, bounded planning on poor and productive terrain, overlapping claims and affordable choices among all four posts. Compare the three changes independently and check continuation. |
| [M016.8 · Military economy and recruitment](M016_8_VERIFICATION.md) | Trace both Roman IV shortages, replace inaccessible supply, fund training from physical deliveries and verify army reserves. Repeat the 48 matched games and extended continuations against M016.7. |
| [M016.8a · Offensive planning, reconnaissance, strategic target evaluation, troop concentration and coordinated attacks](M016_8A_VERIFICATION.md) | Capture a reachable weak post with a coordinated column. Vary hidden targets, supplies and defenses independently. Preserve frontier guards, HQ reserves and every diplomatic protection. Trace real scout trips, bow and food costs. Compare 48 matched games, extended runs, planning CPU and reloads. |
| [M016.8b · Sustained offensives, reinforcement and territorial consolidation](M016_8B_VERIFICATION.md) | Compare public strength trends and track losses. Commit only generals, including on counterattacks and reinforcement waves. Verify training and measure inactivity where gold is scarce. After a repulse preserve the reserve, recover and reassess before retrying. Supply and hold captured ground across a reload. |
| [M016.8c · Coordinated siege warfare](M016_8C_VERIFICATION.md) | Build and position a legal catapult, deliver stone and coordinate real fire with an assault. Repeat the allied lethal-shot regressions. Require zero hostile conventional orders against protected players on every seed. |
| [M016.8d · Counter-Siege Warfare & Territorial Consolidation](M016_8D_VERIFICATION.md) | Reconstruct the 51 M016.8c siege losses. Test territorial counterattacks, reinforcement, repairs and recovery using observable intelligence and physical generals. Compare initiative, retained land, attrition, supplies, treaties, reloads and planning CPU in 48 matched starts and nine extensions. |
| Deferred · Ships and island economies, after .3–.8 | On a viable two-island fixture build a ship, found an overseas port and complete a physical outbound and return shipment by 250k. Restore mid-voyage and after a service cut. Reconcile all cargo and crews, preserve manual routes and detect a stranded island separately from a global shortage. |
| M016.9 · Difficulty, optimization and integration, after .2–.8d (deferred) | Replay the full baseline and swapped seats at each proposed level, all ten Roman and nine World starts, treaty tests and interrupted saves. Verify player access through normal German setup. Publish competence distributions, failures, tail CPU and memory on X270 for one, four and seven seats. Demonstrate sustained 8 Hz without growing debt, no starvation, no difficulty grants or hidden knowledge and identical future commands across reload and display/audio variants. |

For each stage keep a reviewable diff, old-save migration evidence where
applicable, a fixed replay, a failure case and a comparison against .1.
Use documented fixtures with feasible starting resources for positive
gates. Preserve negative controls and report every stalled or defeated
seat. The gates are test targets, never gameplay deadlines or bonuses.

#### M016.2 · Roman X quarry placement

**Mandatory regression for resource-aware site selection.** Replay
[Roman X](CAMPAIGN_BARRIERS.md#reproduce-the-checks) with seed 1234,
passive human and the corrected CPU barriers for 100,000 ticks. In the
[failing run](CAMPAIGN_BARRIERS.md#observed-native-expansion), player 1
placed a legal quarry at (55, 67). The nearest outcrop was ten steps
away, beyond the quarry's eight-ring search. The quarry produced no
stone and the settlement used all 120 starting stone by tick 50,000.

To pass, the first quarry player 1 orders must have a legal site with
known, reachable stone on the same continent within the normal work
radius. Verify production and delivery of newly cut stone from that
quarry during the replay. Keep military barriers in force and civilian
placement legal inside them.
Any productive site qualifies. The earlier (49, 67) site with 37 stone
in range is a comparison point, never a scripted choice.

## M017 — Native Launcher, Gameplay Profiles & Mod Configuration

**Planning only.** M017.L1–L7 cover built-in rules and an optional
launcher. They depend on M016.9 verification and leave M016.8c, the
[AI review gates](#ai-stages-and-review-gates) and open vanilla checks
unchanged. The [visual overhaul](#visual-overhaul) stays paused.
The Academy remains part of normal play under M016.6 until gameplay
profiles are implemented.

### M017.L1 · Persistent profiles and rule selection

For new games, offer **Classic** by default for original rules wherever
supported. Recommend **Coloniae II** for players who choose native
enhancements. Create **Custom** from either preset and let players change
each setting independently. Review Classic against [documented deviations](DEVIATIONS.md)
and preserve [continuous production supply](M014_CONTINUOUS_SUPPLY.md).
Test Classic independently with external packs present and discovery disabled.

| Proposed new-game defaults | Classic | Coloniae II | Custom |
|---|---|---|---|
| Forest Wildlife v3 | Off | On, subject to playtest review | On or off |
| Military Academy | Off | On | On or off |
| Coin delivery at new or captured garrisons | On | Off | On or off |
| Advanced AI siege warfare | Off | On in competitive Free Play | On or off where permitted |
| Granite mines | Finite | Infinite | Finite or infinite |
| Granite without natural deposits | Off | On | On or off |
| Coal mines | Finite | Finite | Finite or infinite |
| Iron mines | Finite | Finite | Finite or infinite |
| Gold mines | Finite | Finite | Finite or infinite |

Store one versioned TOML file per profile under the platform's
`coloniae` configuration directory (`profiles/` beside `config.toml` on
Linux). Give each a stable ID, editable name, schema version and explicit
values in `[rules]`, `[mines]` and `[ai]`. Keep four independent depletion
flags and a separate granite placement flag. Copy the chosen defaults so
later preset edits cannot change a Custom profile. Let players create,
duplicate, rename, import and export profiles. Give duplicates fresh IDs.
Validate imports and resolve ID collisions before writing files atomically.
Keep local paths, campaign progress, saves and assets out of exports.

Use one registry of built-in modules with stable IDs, versions, typed
settings, dependencies and conflicts. Reject unknown gameplay fields,
unsupported versions, missing dependencies, cycles and conflicting choices
before launch. Resolve in stable order. Apply [scenario permissions](ARCHITECTURE.md#campaign-rules-and-computer-strategy)
to every seat and report incompatible choices before starting. Keep
scripted unlocks, barriers, alliances and pacing authoritative throughout play.

Freeze the effective rules at session creation. Resolve module choices
once into policies for building eligibility, extraction, training and AI.
Previews, commands, planners and replay use the same policies. Keep TOML,
profile names, file access and module discovery outside the tick loop.
Move suitable Cargo switches to runtime settings, starting with
[`forest-wildlife`](FOREST_WILDLIFE.md). Compare both runtime choices
with their respective builds, including hunting and RNG draws.

### M017.L2 · Saves, replay and compatibility

Establish the [native save](NATIVE_SAVES.md) contract before enabling
configurable games. Add a bounded, versioned `.s2rs` extension containing
the resolved simulation settings, rule and module versions, and gameplay
content fingerprints. Include AI settings and any mutable module state.
Record the same initial rules in replays. A profile name or hash alone
cannot restore a game.

- **Continue and Load** rebuild the session from the saved rules even
  after a profile is edited, renamed or removed. Leave the selected
  new-game profile alone. Validate map, campaign, rules, orders and
  checksums in a separate candidate. Report missing or incompatible
  gameplay content and retain the live session on failure.
- **Legacy saves.** Retain all existing readers, including v1–v21 and
  [v18 Academy state](NATIVE_SAVES.md#military-academy-v18). Use a fixed
  set of pre-profile rules regardless of launcher selection. Preserve
  finite deposits, Academy availability even without a built Academy,
  saved coin switches and existing Free Play siege planning.
  Older files omit the experimental wildlife build choice. Document the
  standard-build assumption and allow explicit recovery with known matching
  experimental rules. Exact continuation cannot be inferred from those bytes.
- **Future multiplayer** compares a canonical digest of the simulation
  contract, effective rules, ordered gameplay modules, map and scenario
  before play. Reject mismatches with a field-level explanation. Exclude
  display, shoreline, audio, language and host paths from saves, replay
  identity and peer checks. Networking remains future work.

### M017.L3 · Military economy with and without the Academy

Apply the same rules to every nation, human and computer. With the Academy
off, remove it from construction menus, reject its orders and omit it from
AI site selection, budgets and production plans. Disable Academy recruitment,
trainee dispatch, class promotions and all Academy coin requests, reservations
and [funding priority](M016_8_COINS.md). Verify warehouse recruitment, physical
mint and store deliveries, and ordinary promotions at all four garrison
types through to a general without any Academy dependency.

With it on, preserve [M016.6](M016_6_VERIFICATION.md), including fortress
and mint permissions, non-territorial siting, 0–12 occupancy, six coin
slots, Gold timing and at most four distinct rank advances per coin.
The independent [coin default](ARCHAEOLOGY.md#foresters-and-new-garrisons)
initializes posts on completion or change of owner. Preserve captured
stock, subsequent player and AI orders, in-flight deliveries and restored
switches. Verify the Classic capture default against Gold. Test both
initial settings with each Academy choice.

### M017.L4 · Mine depletion and granite placement

Keep the [Gold mine site and extraction checks](ARCHAEOLOGY.md#m007-food-mines-tools-and-distribution)
distinct. Mountain terrain, entrance, ownership and scenario permissions
govern construction. A natural source means a matching deposit within the
normal two-ring search, with no hidden mineral test in the build menu.
For each mineral, infinite extraction changes only depletion. Retain
construction costs, staffing, work cycles, food consumption, transport
and blocked output. Coal, iron and gold always need their own deposits.

| Granite placement option | Finite extraction | Infinite extraction |
|---|---|---|
| Natural deposit required for output | Consume accessible granite until exhausted. | Require accessible granite and leave it intact. |
| Any otherwise valid mountain mine site | Use natural granite where present. For sites originally without any in reach, draw down a separate finite reserve tied to the site. | Produce on the normal cycle even without granite. Leave the mineral layer intact. |

The finite reserve is a **proposal**. Review its size against finite mine
yields before choosing a value. Persist depletion by map node across
demolition, rebuilding, ownership changes and reloads. Exhausting natural
granite must never create a fresh reserve. Neither mode may consume, replace
or destroy underlying coal, iron or gold. Surface quarries stay separate.

**Zero-stone recovery.** The Gold construction bill (`game/gametabs.cpp:253–255`)
and [native cost](../src/logistics/economy.rs) agree on four boards and
zero stone. Test a settlement with no accessible stone or working quarry.
Trace boards, road access, builder, miner, tools and meals through the
first delivered stone. Check whether a prerequisite or AI budget still
requires stone. Repeat with a missing input to distinguish shortages
from planning deadlocks. Preserve the construction bill.

### M017.L5 · AI integration

Build on [survey and extraction](M016_5_VERIFICATION.md) and
[M016.8c](M016_8C_VERIFICATION.md). Use ordinary observations and orders.
Plan food from observed prey and hunter deliveries under either wildlife
rule. Fund training at eligible garrisons when the Academy is disabled.
Replace exhausted finite sources, keep productive infinite mines supplied
and consider legal granite sites without a survey when deposits are optional.
Budget actual stone deliveries and competing construction and ammunition
needs even with renewable granite. Exclude disabled mechanisms throughout
planning, including fallback orders. Grant no resources or hidden knowledge.

The siege switch controls advanced investment and coordination. Preserve
unrestricted catapult construction under ordinary site, cost and scenario
rules, [M015 firing](M015_CATAPULTS.md) and diplomatic protections in both
modes. Add no artificial catapult cap. Use only difficulty settings verified
by M016.9. Compare matched seeds, swapped seats and worlds differing only
in hidden resources or opponents.

### M017.L6 · Optional native launcher

Plan a lightweight, cross-platform Rust launcher inspired by OpenMW's
tabbed setup. Keep it separate from the Gold and [Cozy](M017_6_COZY_MENU.md)
game menus. Consider Roman inscription lettering and a legionary standard
for Coloniae II. Evaluate toolkits for startup time, memory, packaging and
accessibility. Keep UI dependencies optional and avoid Electron, embedded
browsers and unnecessary runtimes.

| Tab | Player actions |
|---|---|
| Play | Choose the active gameplay profile, launch a new game or continue a validated save. |
| Game Data | Select a read-only original installation, maps and supported [custom campaigns](PLAYER_GUIDE.md#legacy-fan-campaigns). |
| Graphics | Set resolution, fullscreen, scaling, visual packs and enhanced shoreline effects independently. |
| Audio | Configure music, ambient soundscape and sound effects separately. |
| Gameplay | Edit economic, mining and military choices in a Custom profile. |
| AI | Select difficulty and optional strategies, including advanced siege warfare. |
| Mods | Enable and configure available modules, inspect dependencies and resolve conflicts. |

Reuse [session startup](ARCHITECTURE.md#m010-startup-and-session-lifetime),
data checks and save preflight. Remember the launcher's active profile ID
in host preferences. Bare `coloniae` still opens the game menu. Direct
CLI and headless starts can select a profile through the same resolver
without opening the launcher. Preserve [XDG migration, existing flags and `S2_*`](MIGRATION.md).
German Gold presentation stays the default. Keep Cozy and
[enhanced shores](M017_3_SHORELINE.md) opt-in under every gameplay profile.

### M017.L7 · Acceptance and extension boundary

- Exercise profile management, failed imports, all seven tabs, new games
  and Continue through normal controls. Compare launcher, menu and CLI
  starts. Verify startup without the launcher or any external packs.
- Run all 32 mine combinations, including mixed deposits, exhaustion,
  rebuilding and interrupted deliveries. Repeat military and wildlife
  controls for human and computer seats. Check campaign restrictions and
  retain independent Classic, enhanced and pre-profile regression fixtures.
- At fixed seeds compare uninterrupted and resumed 8 Hz runs across
  profile changes, legacy loads, headless play, visual choices and audio
  enabled, muted or absent. Require identical ordered commands, RNG,
  inventories and checkpoints for the same rules. Test corrupt saves,
  dependency failures and simulated peer mismatches before session replacement.

Limit M017 to built-in modules and supported local content. M018 can reuse
the profile model for community mods. TOML for settings leaves the package
format comparison open. M019 covers custom buildings, production chains,
alternative economic and military rules, graphics and sound packs.
The [M020.1 campaign format](NATIVE_CAMPAIGNS.md) stands alone.
M021 retains its separate decision on executable scripting.

## Future extension work

Apart from M020.1, M018–M021 follow M016.9 verification. The former general stages M017–M020 move forward one number. The [modding architecture](MODDING_ARCHITECTURE.md)
remains a proposal. Each stage preserves the default Gold profile, original
asset adapters, native save compatibility and independent vanilla regressions.

| Stage | Scope and exit evidence |
|---|---|
| M018 · Modding infrastructure and profiles | Evaluate TOML and RON with the same fixtures. Define versioned manifests, namespaced IDs, explicit profiles, dependency resolution, stable load order, explicit patches and configurable content catalogs frozen per session. Shuffle discovery order and prove identical results. Reject cycles and conflicting writes. Keep vanilla independent of installed packs. |
| M019 · Economy, gameplay and presentation extensions | Exercise a custom resource, profession, building, recipe and economic policy through normal placement and logistics. Add independent graphics, animations, terrain and UI bindings. Verify conservation, unchanged gameplay under cosmetic changes, profile identity checks, interrupted saves and deterministic replay using the existing native save foundation. |
| M020 · Maps and scenarios | Extend the [M020.1](M020_1_VERIFICATION.md) campaign foundation. Test larger native worlds, future environmental storytelling, terrain transformations and more scenario definitions across save and resume. Verify trigger order, seam geometry, route limits, performance and long-run stability. Preserve the original WLD reader and installed assets. |
| M021 · Optional scripting evaluation | Proceed only with a use case outside declarative events. Compare bounded Lua and WebAssembly candidates for isolation, deterministic execution, resource limits, save compatibility, replay and cost. Document whether any candidate meets the requirements, including the option to defer scripting. |

Use the [RttR comparison](RTTR_COMPARISON.md) for experiments and bottleneck hypotheses. Keep upstream balance and optional extensions out of the default rule set.
