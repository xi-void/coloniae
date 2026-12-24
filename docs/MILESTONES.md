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
| Next · native persistence | Versioned native saves and replay. Check deterministic resume, command order, RNG state and interrupted jobs against continuous runs. Repeat long-duration stability and profiling checks across save and replay boundaries. |
| M009 · deferred | Territorial rules, military, ships, AI and mission events with observed campaign fixtures. Verify victory/defeat, progression and full-session stability. Extend original graphics and sound coverage. |
| Optional compatibility track | Investigate read-only original save translation after the native state model is stable. Preserve originals, report uncertain fields and decline unsupported versions. Public releases require independent provenance and license review. |

## Next priority · native saves and reproducible debugging

M008 closes with [three open playtest reports](KNOWN_ISSUES.md). Schedule
native persistence before M009 so a complex settlement can be preserved
immediately before a failure. The save work is unnumbered. M009 and the
later extension proposals retain their scope and have not started.

The following are acceptance criteria for future work.

1. **Complete snapshots.** At a tick boundary, persist versioned,
   platform-independent state. Record scenario, map and installation identity
   plus mutable terrain, resource, ownership, sight and building changes.
   Preserve stocks, gates, occupations, construction and production progress,
   worker roles, movement, assignments, roads, flags, carriers, ware IDs,
   reservations, slot order, queues, pending orders, priorities, wildlife,
   timers and due work. Include the logical tick, scheduling phase, gameplay
   RNG state, future commands and their sequence, stable references and next
   IDs. Do not recreate in-flight jobs on load.
2. **Safe files.** Use independently copyable files with explicit versions,
   bounded decoding and integrity checks. Reject incompatible formats,
   missing or mismatched installation data, invalid references, inconsistent
   state and truncation without disturbing the current settlement. Write
   atomically and test failure during replacement. Reference original data
   externally. Keep all writes out of the installation and DOS save paths.
3. **Player access.** Provide a small file chooser or dialog during play.
   Check shortcut conflicts with German Gold before assigning familiar
   save/load keys. Document actual keys, location, backup and recovery in
   the README when implemented.
4. **Exact continuation.** Run to tick N, save, then run M ticks uninterrupted.
   Load independently and replay those M ticks with identical inputs.
   Compare canonical state and ordered event outcomes, including the first
   tick after loading. Repeat across seeds, save points and frame wraps
   with walking workers, loaded carriers, full flags, construction, active
   batches, demolition, disconnected routes, multiple stores and linked
   production chains. Include round trips, corrupted saves, repeated
   save/load cycles and sustained large-settlement tests. Measure cost
   and memory alongside ordinary gameplay.
5. **Bug reproduction.** Use a pre-failure save, scenario, tick, steps,
   diagnostics and canonical checksums to reproduce an open issue. Follow
   the [report workflow](KNOWN_ISSUES.md#collecting-a-reproducible-report).
   Store private fixtures outside the project. Original DOS save translation
   remains a separate optional compatibility track.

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
