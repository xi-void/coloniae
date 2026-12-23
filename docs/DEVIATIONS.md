# Deliberate departures from Gold

The preservation target is recognizable gameplay, including economic constraints. This log separates intentional decisions from incomplete coverage. Historical observations are in [ARCHAEOLOGY.md](ARCHAEOLOGY.md).

| ID and status | Evidence and decision | Expected effect and verification |
|---|---|---|
| D01 · M001 | `game/main.cpp:319–340` polls a 60 Hz timer and discards residual time. `game/controls.cpp:3630` uses eight units per game second. Use an exact 125 ms accumulator with at most eight steps per pump and retained debt. Start at tick zero. | Consistent speed across redraw rates and stalls. Compare frame partitions, threshold, backlog and original poll calculation in sim tests. |
| D02 · M001 | Drawing and sound call the shared generator in `game/mapdraw.cpp:692,918` and `game/sfx.cpp:150–175`. Isolate the seeded gameplay stream. Cosmetic animations use deterministic phase or independent effect state. | No view-dependent economic draws. Identical seeds and commands must agree with and without redraws. Exact DOS draw histories may diverge. |
| D03 · M001 | Replace DOS IRQ, VGA/VESA and device dependencies with a native monotonic host and CPU framebuffer. Preserve indexed art, grid and shade inputs. Use independent triangle rasterization. | No DOS runtime. Exact clipping, interpolation, palette output and animation cadence may differ. Verify real scenes now and compare reference frames in M002. |
| D04 · M001 | `game/bbfile.cpp:181–211`, `game/resfile.cpp:129–179`, `game/world.cpp:190–241`. Open only read-only inputs. Bound allocations and reject inconsistent plane sizes, unknown tags and truncated data. | A malformed map may fail where DOS behavior is unclear. Synthetic corruption tests and installed corpus checks. No speculative repairs. |
| D05 · M001 | Use a wide native tick count alongside the recovered 11,520-frame phase. `include/player.hpp:142` declares a DOS unsigned long. | Avoid late-game 32-bit rollover. Verify counter crossing and phase independence. Legacy adapters must handle representability explicitly. |
| D06 · planned | `game/trans.cpp:134–168`, `game/g_flag.cpp:509–516`. Separate mechanical capacities from memory pool limits. Use stable, checked storage. | Keep eight-slot flags and road constraints. Prevent invalid slot access. Stress splits, cancellations and exhausted allocations. |
| D07 · planned | `game/range.cpp:149–223`, `game/buildings.cpp:1241–1294`. Replace expensive scans where profiling justifies it. | Prove equal path costs, ties, goods flow and completion timing against simple reference scenarios. Unreachable jobs produce evidence and remain physical. |
| D08 · planned | `game/trans.cpp:965–1066`, `game/gamefile.cpp:369–460`. Use a native versioned state format. | Preserve deterministic resume. Legacy save import is optional and isolated. Check state equality before and after reload. |

Missing systems are milestone gaps. Record a new entry before deliberately changing a gameplay rule. Include the observed issue, alternatives, expected player impact, a regression test and any uncertainty.
