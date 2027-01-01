# Coloniae II project conventions

## CRITICAL: Testing & Token Discipline
- **No Full Suites:** NEVER run the full test suite (`npm test`, `pytest`, `cargo test`, etc.) unless explicitly instructed in the prompt.
- **Surgical Verification Only:** For edits under 20 lines, run ONLY the single test file or specific test case (`-k` / `-t`) directly covering the modified function.
- **2-Strike Retry Cap:** If a targeted test fails twice after an edit, STOP immediately. Do not run more tests or guess further fixes—report the exact error output and ask for direction.
- **Quiet Output:** Always pass quiet/minimal flags (e.g., `pytest -q`, `--silent`) so terminal logs do not bloat the context window.

*Vexilla · Viae · Vici*

Coloniae II is an independent native Rust strategy game engine compatible with The Settlers II Gold Edition. Use `coloniae` for the Cargo package, executable and application directories. Preserve the [user data migration](docs/MIGRATION.md), existing `S2_*` environment variables and the native `.s2rs` format.

Reproduce the Settlers II Gold experience on native Linux. Preserve gameplay semantics while removing implementation defects and bottlenecks. The reconstructed German Gold code is evidence for mechanics. Its data structures, polling artifacts, unsafe behavior and ceilings are not requirements.

## Development priorities

- Build on the [M016.1 audit](docs/M016_1_VERIFICATION.md) for [M016.2 construction and expansion](docs/M016_2_VERIFICATION.md). The optional [M017 visual overhaul](docs/MILESTONES.md#visual-overhaul) is paused until further notice. Keep [later AI milestones](docs/MILESTONES.md#upcoming-vanilla-work) separate. [General extensions M018–M021](docs/MILESTONES.md#future-extension-work) follow AI verification. Continue protecting the vanilla milestones and their unresolved checks.
- [M016.6](docs/M016_6_VERIFICATION.md) intentionally adds the Military Academy to the normal rules for all players and nations. The supplied Roman gateway is the temporary shared art exception. Preserve the 0–12 occupancy setting, four distinct rank advances at most per coin, Gold promotion timing, warehouse recruitment, non-territorial siting and [v18 compatibility](docs/NATIVE_SAVES.md#military-academy-v18). No general visual overhaul is authorized.
- German Gold is the default. Select [Cozy](docs/M017_1_COZY_PROFILE.md) explicitly. Keep visual packs external, bounded and separate from gameplay, saves and Gold regression fixtures. Permit independently authored artwork only in opt-in profiles. Keep additional civilizations, modified rules and experiments behind future explicit extensions.
- [Continuous production supply](docs/M014_CONTINUOUS_SUPPLY.md) is an approved M014 exception to Gold's warehouse polling. Preserve independent input demand, shared alternative meals, source-specific gates and physical delivery. Keep military orders, recruitment, recipes and production timing separate.
- Distinguish a tested simulation feature from player access. A mechanic is fully integrated only when players can find and operate it through the intended Gold interface. Keep CLI modes and diagnostic shortcuts for development. Verify ordinary play without relying on them.
- Reuse working systems. In particular, preserve the M009 road builder, origin cancellation, geologist orders and [native save compatibility](docs/NATIVE_SAVES.md). Check the [known issues](docs/KNOWN_ISSUES.md) and milestone evidence before scheduling replacements.

## Reference hierarchy for all milestones

1. Investigate the relevant handlers before implementation. Use the reconstructed Blue Byte sources at `/home/anon/Work/settlers2decompiled/sources/` and the installed German Gold Edition at `/home/anon/Games/siedler2/` as primary references. German Gold is authoritative for presentation, interaction and gameplay semantics. Compare observable behavior under DOSBox where practical, with writes confined to a disposable copy. Use the available reverse-engineering skill when useful.
2. Consult Return to the Roots at `/home/anon/Work/s25client/` and `/home/anon/Work/libsiedler2/` as secondary engineering references for road networks, routing, infrastructure management, logistics and determinism. Identify extensions, interface conventions and balance changes before drawing conclusions. Never treat RttR as the behavioral specification, use it to fill gaps in DOS evidence or implicitly adopt its presentation or gameplay additions.
3. Where available, evaluate Widelands at `/home/anon/Work/widelands/` for smooth movement, render-time interpolation, animation synchronization, navigation and scaling large economies. It has no authority over gameplay or graphical fidelity. Record revision, licensing, trade-offs and applicability before drawing conclusions.
4. Audit the Rust implementation against the evidence. Classify significant findings as **verified original behavior**, **observed original behavior**, **inferred behavior**, **secondary-reference behavior**, **intentional engineering deviation** or **unresolved uncertainty**. Investigate gaps further before proposing a substitute. Record findings in the archaeology, [architecture](docs/ARCHITECTURE.md), comparison and deviations reports as appropriate.

## Decisions and evidence

- Trace mechanics to sources and observations in [the archaeology report](docs/ARCHAEOLOGY.md). Protect original geometry, economic ratios, costs, travel, capacity, congestion, settler roles and meaningful timing. Mark uncertainty and isolate disputed behavior. Record deliberate differences, evidence, impact and verification in [DEVIATIONS.md](docs/DEVIATIONS.md).
- Verify recruitment and dispatch, road occupation and donkey assignment, warehouse logistics, distribution, production requirements, military behavior, exploration, prospecting, construction, demolition and economic priorities before changing them. Do not invent restrictions, cooldowns, capacity limits, availability checks or other gameplay rules for implementation convenience.
- Read the reference tree, installation and saves in place, read-only. Write independent Rust. Never copy implementation code from external projects. Never package proprietary code, executable data, copied tables, assets, saves, screenshots or private fixtures. Keep publishing disabled pending provenance and license review.

## Presentation fidelity

- Preserve how German Gold communicates state, including on hover. Only show counters, percentages, progress bars, status labels and explanatory text where the original interface uses them. Access to a simulation value does not justify adding it to a player window. Keep extra measurements in explicit developer diagnostics.
- Match Blue Byte graphics, audio and interaction. Trace input handlers, menu transitions, cursor placement, cue timing and loops. Compare with the installed German edition. Keep host settings and audio output independent of simulation state. Verify equivalent command streams with audio enabled, muted and absent.
- Preserve the original bitmap fonts, typography, German terminology, cursor behavior, window layouts, contextual menus, button states, interaction semantics, sound effects and music behavior. Keep RttR presentation conventions, graphics shortcuts and replacement artwork out of Gold. Keep provisional diagnostics in developer tools. Introducing modern controls, explanatory status messages or fallback fonts into normal play requires explicit authorization.
- Trace projection, height, triangle alignment, texture selection and blending, terrain lighting and shading, shadows, transparency, palette cycling, fog of war, building and worker animations, sprite placement, scale, clipping and order, vegetation, water, environmental animation and palette timing. Check integer widths, signed operations, division and rounding, index bounds and lookup order. Preserve visible effects of original arithmetic even when internal storage changes.
- Before a graphics change, identify the Gold functions, capture a reproducible baseline, then test fixed map, camera, phase and palette inputs. Compare original DOS output when available. Distinguish file evidence, native regression checks and direct DOS comparisons. Record uncertainties and deliberate differences. Keep captures and fixtures containing original data outside the repository. Avoid rewriting verified paths without evidence.
- Simulation engineering preserves gameplay semantics while modernizing algorithms, determinism, reliability and performance. Presentation fidelity never permits a rendering call to alter gameplay state.

## Engineering and movement quality

- Improve pathfinding, worker navigation, congestion management, economic scheduling, spatial indexing, memory use, rendering performance, large-map support, simulation scalability, determinism and save reliability while preserving observable gameplay.
- Treat road-network routing, individual navigation, movement animation and simulation scheduling as separate concerns. Optimize movement and pathfinding with reproducible benchmarks. Aim for smooth, consistent movement, stable deterministic routes, efficient congestion recovery and local recalculation after infrastructure changes. Avoid unnecessary oscillation or backtracking. Preserve road occupancy and economic rules even when they complicate routing. Keep render-time interpolation outside authoritative ticks, RNG, replay and saves.

## Engine rules

- Simulation is single-threaded, integer-based and deterministic at **8 Hz**. Retain all elapsed time in an accumulator. A host pump may limit work while retaining debt. Apply commands by tick and agreed sequence. Use stable IDs and deterministic tie-breaking.
- Give simulation exclusive ownership of the gameplay RNG. Rendering, cosmetic animation, sound and UI cannot advance it. Give effects independent streams if needed. No wall clock, display, filesystem, host input or unordered traversal in gameplay decisions.
- Use due work, local changes and measured cache strategies for large economies. Avoid full-world scans per tick. Profile before optimizing, including before introducing threads. Never select simulation work by wall time.
- Detect stalled jobs, invalid routes, unreachable targets and unsatisfied economic dependencies. Preserve ware identity, physical position and reservations. Diagnose shortages and backpressure separately from defects. No teleportation, free goods or capacity bypass.
- Keep bounded endian-aware readers outside gameplay. Legacy saves are optional adapters. Never give DOS packing or allocation limits control of the native state model. Prefer small dependencies and CPU-friendly native rendering on Debian x86_64.
- Use [RTTR_COMPARISON.md](docs/RTTR_COMPARISON.md) for comparisons. Pin reference revisions and examine license notices before evaluating reuse. Keep unreviewed mechanics outside this project.

## Milestone verification and Git

1. Keep implementation within the authorized milestone. Trace relevant original sources, document uncertainties and add automated tests for behavior, regressions and deterministic continuation.
2. Run `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, the [installation checks](README.md#verify), `cargo build --release` and a native release smoke test. Record unavailable checks as outstanding. Exercise the intended player workflow for interface changes.
3. Update the roadmap, architecture, deviations and known issues. Preserve dated reports. Record commands, results, limitations, executable and repeatable headless measurements. Extend deterministic stress and soak coverage as actors, routing and economies land. Set performance targets only after representative baselines.
4. Review the file list and diff for source provenance, copied code, embedded data, proprietary assets, local fixtures, credentials and build artifacts. Check the exact staged contents again when staging is authorized.
5. Keep a linear history on the single `main` branch. No mandatory feature branches or pull requests. Only initialize a repository, create branches, stage, commit, push or otherwise integrate Git changes with explicit developer authorization. When authorized, identify the milestone and verified scope in the commit. Use verified commits as recovery points, prefer `git revert` for published changes and use `git bisect` to locate regressions.
