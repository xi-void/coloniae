# Milestone roadmap

Each completed milestone must leave a tested native release executable and a concise, dated verification report. Include commands, results, data provenance, known gaps and a headless baseline for available systems. Apply the checks in [AGENTS.md](../AGENTS.md). Compare performance on reproducible workloads before choosing targets.

| Stage | Scope and exit evidence |
|---|---|
| [M001 · complete](M001_VERIFICATION.md) | Native terrain viewer, fixed 8 Hz simulation clock, separate gameplay RNG, real read-only map and graphics adapters, camera, overlay, geometry/timing tests and a headless clock baseline. No economy. |
| [M002 · complete](M002_VERIFICATION.md) | Verified incident terrain, height flags, local site and road-step queries. Tick-stamped replay probes, exact checkpoints and headless measurements. Three native visual regression fixtures. Evaluated the shifted map against stored lighting and sites. Direct DOS frames remain unavailable. |
| [M003 · complete](M003_VERIFICATION.md) | Flag placement and physical roads with stable IDs, splits, cancellation and removal. Deterministic backward walking and ware searches. Confirmed costs on seeded partitions and edits, tie order, water restrictions and shortcut invalidation. Uncached baseline on 2,304 flags. Native construction fixture with installed art. |
| [M004 · complete](M004_VERIFICATION.md) | Found one Roman HQ on a valid player start. Read Gold stock, recruit helpers, dispatch a porter and relay one board across two staffed land roads. Retain the delivery in a real flag slot. Check reservations, full flags, interrupted and restored paths, conservation, frame fingerprints and replay. Run `--delivery` or the headless delivery example. |
| [M005 · complete](M005_VERIFICATION.md) | Level and construct two workplaces from HQ supplies. Staff them, fell a tree, process the log and carry the new board into storage. Verify material conservation, script timing, interrupted transport, replay and 13 native frames. Measure simultaneous road removals and demand selection across ten linked sites. Run `--timber` or the headless timber example. |
| M006 | Playable single-player settlement loop with original UI assets, construction controls, distribution priorities, food, mines and tools. Versioned native saves and replay. Run long-duration stress tests, profile then optimize, and check deterministic resume. |
| M007 | Territorial rules, military, ships, AI and mission events with observed campaign fixtures. Verify victory/defeat, progression and full-session stability. Extend original graphics and sound coverage. |
| Optional compatibility track | Investigate read-only original save translation after the native state model is stable. Preserve originals, report uncertain fields and decline unsupported versions. Public releases require independent provenance and license review. |

Future stages are proposed engineering slices. See [architecture](ARCHITECTURE.md) for scenario design and [decisions](DEVIATIONS.md) for planned differences.

Use the [RttR comparison](RTTR_COMPARISON.md) for experiments and bottleneck hypotheses. Keep upstream balance and optional extensions out of the default rule set.


For all future graphics work, follow the [two fidelity policies](ARCHITECTURE.md#two-fidelity-policies). Check reconstructed Blue Byte behavior against the German Gold installation. Preserve the terrain, network, HQ and worker regression fixtures, investigate differences and add matched DOS comparisons when practical.
