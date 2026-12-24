# Milestone roadmap

Each completed milestone must leave a tested native release executable and a concise, dated verification report. Include commands, results, data provenance, known gaps and a headless baseline for available systems. Apply the checks in [AGENTS.md](../AGENTS.md). Compare performance on reproducible workloads before choosing targets.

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
| [M009 follow-up · automatic roads](M009_VERIFICATION.md#automatic-road-construction) | Click a friendly flag to complete a terrain route, extend through waypoints or split at a legal junction. [Click the starting flag to cancel](M009_VERIFICATION.md#starting-flag-cancellation). Verify grade markers, backtracking, rejection, duplicate clicks, pause, recruitment and restored replay. |
| Optional compatibility track | Investigate read-only original save translation after the native state model is stable. Preserve originals, report uncertain fields and decline unsupported versions. Public releases require independent provenance and license review. |

## Native saves and reproducible debugging

This unnumbered milestone sits between M008 and M009. See the [player
guide](../README.md#save-and-load), [v1 format and limitations](NATIVE_SAVES.md),
[initial verification](NATIVE_SAVES_VERIFICATION.md) and [Gold interface verification](GOLD_SAVE_INTERFACE.md).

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
  The mill observation has a repeatable checkpoint. All three M008 reports
  remain open. No M009 work is included.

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

Future stages are proposals. See [architecture](ARCHITECTURE.md) for scenario design and [decisions](DEVIATIONS.md) for planned differences.

## Future extension work

These stages follow M009. They leave the M006–M009 requirements and numbering intact. The [modding architecture](MODDING_ARCHITECTURE.md) describes the proposal. Each stage must preserve the default Gold profile and its independent regression suite.

| Stage | Scope and exit evidence |
|---|---|
| M010 · Content definitions and profiles | Evaluate TOML and RON with the same fixtures. Define versioned manifests, namespaces, dependency resolution, explicit patches and immutable catalogs. Shuffle discovery order and prove identical results. Reject cycles and conflicting writes. Keep vanilla independent of installed packs. |
| M011 · Economy and presentation extensions | Exercise a custom resource, profession, building, recipe and economic policy through normal placement and logistics. Add independent graphics, animations, terrain and UI bindings. Verify conservation, unchanged gameplay under cosmetic changes, profile identity checks, interrupted saves and deterministic replay using the future native save foundation. |
| M012 · Maps and scenarios | Test larger native worlds, condition-driven events, objectives and scenario state across save and resume. Verify seam geometry, route limits, performance and long-run stability. Preserve the original WLD reader and installed assets. |
| M013 · Optional scripting evaluation | Proceed only with a use case outside declarative events. Compare bounded Lua and WebAssembly candidates for isolation, reproducible execution, state restoration and cost. Document whether any candidate meets the requirements, including the option to defer scripting. |

Use the [RttR comparison](RTTR_COMPARISON.md) for experiments and bottleneck hypotheses. Keep upstream balance and optional extensions out of the default rule set.


For all future graphics work, follow the [two fidelity policies](ARCHITECTURE.md#two-fidelity-policies). Check reconstructed Blue Byte behavior against the German Gold installation. Preserve the terrain, network, HQ and worker regression fixtures, investigate differences and add matched DOS comparisons when practical.
