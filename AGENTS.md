# Settlers2-RS project conventions

Reproduce the Settlers II Gold experience on native Linux. Preserve gameplay semantics while removing implementation defects and bottlenecks. The reconstructed German Gold code is evidence for mechanics. Its data structures, polling artifacts, unsafe behavior and ceilings are not requirements.

## Decisions and evidence

- Trace mechanics to sources and observations in [the archaeology report](docs/ARCHAEOLOGY.md). Protect original geometry, economic ratios, costs, travel, capacity, congestion, settler roles and meaningful timing. Mark uncertainty and isolate disputed behavior. Record deliberate differences, evidence, impact and verification in [DEVIATIONS.md](docs/DEVIATIONS.md).
- Read the reference tree, installation and saves in place, read-only. Write independent Rust. Never package proprietary code, executable data, copied tables, assets, saves, screenshots or private fixtures. Keep publishing disabled pending provenance and license review.
- Keep Git under manual developer control. Do not initialize a repository, create branches, commit or push.

## Engine rules

- Simulation is single-threaded, integer-based and deterministic at **8 Hz**. Retain all elapsed time in an accumulator. A host pump may limit work while retaining debt. Apply commands by tick and agreed sequence. Use stable IDs and deterministic tie-breaking.
- Give simulation exclusive ownership of the gameplay RNG. Rendering, cosmetic animation, sound and UI cannot advance it. Give effects independent streams if needed. No wall clock, display, filesystem, host input or unordered traversal in gameplay decisions.
- Use due work, local changes and measured cache strategies for large economies. Avoid full-world scans per tick. Profile before optimizing, including before introducing threads. Never select simulation work by wall time.
- Detect stalled jobs, invalid routes, unreachable targets and unsatisfied economic dependencies. Preserve ware identity, physical position and reservations. Diagnose shortages and backpressure separately from defects. No teleportation, free goods or capacity bypass.
- Keep bounded endian-aware readers outside gameplay. Legacy saves are optional adapters. Never give DOS packing or allocation limits control of the native state model. Prefer small dependencies and CPU-friendly native rendering on Debian x86_64.
- For each milestone, update the roadmap, architecture and deviations. Run `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, `cargo build --release` and a native release smoke test. Run the ignored local tests in README.md when assets are available. Record results, limitations, executable and repeatable headless measurements. Set performance targets only after representative baselines. Extend deterministic stress and soak coverage as actors, routing and economies land.

- Use [RTTR_COMPARISON.md](docs/RTTR_COMPARISON.md) as an engineering reference. Pin revisions and examine notices before reuse. No upstream code or unreviewed mechanics in this project.
