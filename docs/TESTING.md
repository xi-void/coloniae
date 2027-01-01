# Testing Coloniae II

[Build on Debian](PLAYTEST_BUILD.md) · [Installation checks](#installation-checks) · [AI](#ai-and-campaigns) · [Graphics](#display-benchmarks) · [Movement](#movement-and-logistics) · [Visual packs](#visual-packs) · [Sources and license](#references-and-licensing)

For the playtest, follow [targeted verification](PLAYTEST_BUILD.md) and the full-suite restriction in AGENTS.md. Run commands from the repository root. The [project conventions](../AGENTS.md)
cover development and review. For design decisions, see the
[engine architecture](ARCHITECTURE.md), [deviations from Gold](DEVIATIONS.md)
and [milestones](MILESTONES.md).

## Default checks

You can build the game and run the default tests without game files. With rustup,
install the extra tools using `rustup component add rustfmt clippy`.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --locked --test migration
cargo build --release --locked
cargo run --release --locked --example baseline
cargo run --release --locked --example routing
```

The [migration tests](MIGRATION.md#verification) run the binary in disposable
home directories. The final two commands run the headless clock and routing benchmarks.
For audio development, install `libfluidsynth-dev` and `libsdl2-dev` and check
the versions with `pkg-config --modversion fluidsynth sdl2`.

## Installation checks

Use your own [Gold installation](PLAYER_GUIDE.md#run-with-an-original-installation).
The installed tests expect the German map collection documented in the
[M001 report](M001_VERIFICATION.md), even though you can play with English
GOG alone. Run these checks from the repository root in the same shell.
Leave the display benchmark variables unset for a headless run.

```sh
export S2_DATA="$HOME/Games/siedler2"
./target/release/coloniae --inspect 33 38
cargo test --release --locked -- --include-ignored --nocapture
```

Check for `MISS200.WLD` and the start at (33, 38). Some tests return early
when optional inputs are absent. A passing count alone doesn't establish
coverage of those cases. Set the relevant variables below before running
the suite and keep private saves outside the repository.
The [native save reference](NATIVE_SAVES.md) describes the format and
version history. See [visual packs](#visual-packs) for focused checks.

### Native smoke test

On an X11 or XWayland desktop, use temporary state and settings to avoid
changing your normal slots, campaign progress or preferences.

```sh
(
  scratch=$(mktemp -d) || exit 1
  export XDG_STATE_HOME="$scratch/state" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
  ./target/release/coloniae --campaign 1 --windowed --resolution 640x480 --silent
)
```

Press **Enter** to dismiss the diary, **Space** to show building sites
and **P** to pause. Press **Ctrl+S**, **1**, **Enter**, then **Ctrl+O**,
**1**, **Enter**. Check that the settlement reloads paused. **Escape**
exits the direct session after closing any windows. For normal menu
startup and the English data path see the [player guide](PLAYER_GUIDE.md#run-with-an-original-installation).

### Optional audio and save fixtures

For the FluidSynth regression, set `S2_SOUNDFONT` to the path of your
own SF2 bank. For save regressions, export each available variable as a
path to an isolated copy of the specific native save. Checksums below
identify the save payload. These files are private and are never required
for the default suite.

| Variable | Roman chapter | Tick | Fixture |
| --- | --- | ---: | --- |
| `S2_SOLDIER_SAVE` | II | 24,570 | Fortress occupation |
| `S2_DISPATCH_SAVE` | II | 49,396 | Dispatch, `d87cf08a` |
| `S2_DEFEAT_SAVE` | II | 53,567 | Follow-up attacks and HQ loss, `89e39c5e` |
| `S2_OCCUPATION_SAVE` | III | 8,201 | Occupation, `45e6de2e` |
| `S2_STRANDED_SAVE` | III | 63,124 | Stranded freight, `3eec356a` |
| `S2_SEAFARING_SAVE` | IV | 6,733 | Seafaring, `b4776bde` |
| `S2_EXPEDITION_SAVE` | IV | 21,629 | Expedition, `96d879d2` |
| `S2_SERVICE_SAVE` | IV | 36,363 | Two routes, `4c74b2bc` |
| `S2_TRADE_SAVE` | IV | 38,637 | Four ports with idle ships, `3684b870` |
| `S2_INPUT_SAVE` | IV | 69,972 | v14 production supply, `ab58276d` |
| `S2_WATER_SAVE` | IV | 83,561 | v14 waterways, `a9933438` |
| `S2_SIEGE_SAVE` | IV | 112,386 | v15 siege, `8c2b15dd` |
| `S2_GUARDHOUSE_SAVE` | IV | 309,066 | [Guardhouse road](M013_ROAD_OCCUPANCY.md), `474a3f8b` |
| `S2_ARCHIPELAGO_SAVE` | IV | 316,004 | v12 five-port continuation |
| `S2_DIRECT_SAVE` | IV | 316,234 | v13 three-service continuation |

With `S2_WATER_SAVE`, `S2_INPUT_SAVE` and `S2_SIEGE_SAVE` set, repeat
the respective Roman IV traces below. The final example needs
`S2_MARITIME_SAVE` pointing to a Roman IV copy with operating services.

```sh
cargo test --release --locked --lib roman_iv_waterway_trace -- --ignored --nocapture
S2_INPUT_TICKS=100000 S2_INPUT_TRACE=1 cargo test --release --locked --lib roman_iv_input_trace -- --ignored --nocapture
cargo test --release --locked --lib roman_iv_siege_trace -- --ignored --nocapture
S2_MARITIME_TICKS=100000 cargo run --release --locked --example maritime
```

### Headless examples and extended runs

The viewport example includes a fully visible 256 × 256 sheet with the
Landkarte closed and open. The [interactive examples](EXAMPLES.md)
show how to inspect roads, deliveries and production on screen.

```sh
S2_MARITIME_SOAK=1 cargo test --release --locked --lib sustained_iron_ore_route -- --nocapture
S2_MARITIME_SOAK=1 cargo test --release --locked --lib inland_orders_cross -- --nocapture
S2_MARITIME_SOAK=1 cargo test --release --locked --lib trade::cycles -- --nocapture
cargo run --release --locked --example replay
cargo run --release --locked --example viewport
cargo run --release --locked --example delivery
cargo run --release --locked --example timber
cargo run --release --locked --example economy
cargo test --release --locked --lib clustered_cancellation_and_demand -- --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib congestion_soak -- --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib repeated_freight_cuts -- --ignored --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture
cargo run --release --locked --example campaign
S2_FREE_TICKS=100000 cargo test --release --locked --lib free_settlements_resume_and_develop -- --ignored --nocapture
S2_SESSION=2 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign
```

### M016.8c verification on 31 December 2026

The [siege checks](M016_8C_VERIFICATION.md#verification-and-continuation)
passed 593 default and 808 installed tests. The six separate historical
failures reproduced unchanged. The [comparison procedure](M016_8C_VERIFICATION.md#verification-method)
uses the same 48 short games and nine extensions as M016.8b.
[Seat results](M016_8C_COMPARISON.csv) distinguish guns built, stone
received, shots, losses, captures and subsequent destruction. Enable
`S2_AI_LATENCY=1` for the extra observation and site timing samples.

### M016.8b verification on 31 December 2026

The [offensive doctrine checks](M016_8B_REVIEW.md#final-checks)
passed 587 default tests and 802 installed tests. The six separate
private comparisons still fail as in M016.8a. See the [reproduction
commands](M016_8B_VERIFICATION.md#reproduction-and-measurement-definitions)
and [seat data](M016_8B_COMPARISON.csv) for 48 matched short games,
nine extended games, the protected control and the definitions of
offensive losses, retention and road access.

### M016.8 verification on 30 December 2026

The [military economy checks](M016_8_VERIFICATION.md#verification)
passed 564 default and 773 installed tests. The [six private failures](M016_8_VERIFICATION.md#separate-historical-failures)
matched M016.7. The [reproduction commands](M016_8_VERIFICATION.md#reproduction)
cover the 48 matched starts, the two long continuations, the Roman IV
delivery trace and the [per-seat comparison](M016_8_RECRUITMENT.csv).

### M016.7 verification on 30 December 2026

The [expansion checks](M016_7_VERIFICATION.md#build-and-installation-checks)
record 554 default passes and 763 German Gold release passes with five
optional save inputs. A separate set of six private comparisons failed
on both the control and the new build. See the [fixture details](M016_7_VERIFICATION.md#historical-private-continuations)
before interpreting those counts or updating a historical expectation.

The [M016.7 follow-up](M016_7_RECOVERY.md#verification) passed 559
default and 768 installed tests. It retains the [six separate historical
failures](M016_7_RECOVERY.md#separate-historical-failures). Five added
tests cover a connected civilian opening, an isolated site,
HQ reserve conservation, surveying with a full construction queue
and mineral delivery from the outer part of a Fortress claim.
The Free Play loss test now restores both the first live v19 defense
record and the v18 state at the subsequent demolition. Continue to
check each wrapper against the record present at that event.

### Verification on 29 December 2026

On Debian 13, engine revision `5586c2d` built from a fresh clone with
`cargo build --release --locked`. The default suite passed 525 tests.
The German Gold release suite reported 729 passes, including tests
that return early without private inputs. Separate runs used nine of
the fourteen saves above. The fortress occupation, dispatch, four-port,
five-port and three-service checkpoints were unavailable.

The Free Play, Roman II and maritime runs each reached 100,000 ticks.
The maritime run restored 21 times. Launch and save checks used both
editions on Xvfb. The OpenGL pixel check used software rendering.
Physical display testing and full campaign playthroughs remain open.

## AI and campaigns

The [M016.1 investigation](M016_1_AI_COMPARISON.md) and
[baseline measurements](M016_1_AI_BENCHMARKS.md) predate the current
controller. See the [verification reports](MILESTONES.md#ai-stages-and-review-gates)
for controlled scenarios, matched runs and outstanding work.

| Implemented stage | What to check |
| --- | --- |
| [M016.2 · Construction](M016_2_VERIFICATION.md) | Compare [campaign barriers](CAMPAIGN_BARRIERS.md) and follow stone from the first Roman X quarry to its recipient. |
| [M016.3 · Roads](M016_3_VERIFICATION.md) | Check flag spacing, staffed routes, bypasses and recovery after a cut. See the [grid replay](M016_3_GRID.md) for civilian spacing, redundancy, traffic and fixed-view captures. |
| [M016.4 · Production](M016_4_VERIFICATION.md) | Distinguish tool and input shortages from capacity limits. Track sustained meal and board production. Run `cargo test --locked --lib one_batch_per_missing_tool`, the [tool supply comparisons](M016_4_TOOLS.md#reproduction) and the [one-axe continuation checks](M016_4_IRON.md#reproduction). |
| [M016.5 · Mining](M016_5_VERIFICATION.md) | Follow geologists, signs, mine placement, deliveries and replacement after depletion. |
| [M016.6 · Military](M016_6_VERIFICATION.md) | Account for recruiting supplies, Academy attendance, promotions, coin use, reserve protection and frontier reinforcements. |
| [M016.7 · Expansion](M016_7_VERIFICATION.md) | Compare freight and worker arrivals, construction capacity, civilian plots, military choices and land gained per soldier. |
| [M016.8 · Military supply](M016_8_VERIFICATION.md) | Compare physical kit and coin receipts, blocked recruitment, reserves, vacancies, access interruptions and construction outcomes by seat. |
| [M016.8a · Offense and diplomacy](M016_8A_VERIFICATION.md) | Compare opening columns, casualties, retained land, supply interruptions, scout departures, bows, meals and CPU. Test one-way promises, human orders and bombardment separately. |
| [M016.8b · Sustained offensives](M016_8B_VERIFICATION.md) | Run `cargo test --locked --lib offense::`. Pair the full tournament folders with `python3 -B tools/ai_sustain.py 100000 BEFORE AFTER`. Use a 5,000 tick sample period. Repeat at 300,000 for the named extended runs. Compare general readiness, losses, repeat attacks, retention, strength and economy by seat. |
| [M016.8c · Coordinated siege](M016_8C_VERIFICATION.md) | Use `tools/ai_siege.py` for the M016.8b to M016.8c comparison. Check diplomatic protections, physical ammunition, automatic hits, losses and occupation separately. |
| [M016.8d · Counter-siege](M016_8D_VERIFICATION.md#matched-measurement) | Run `cargo test --locked --lib offense::tests::siege`. Use `python3 -B tools/ai_counter_siege.py 100000 BEFORE AFTER` with M016.8c and M016.8d folders. Repeat at 300,000. For retrospective analysis only, enable `S2_AI_SIEGE_TRACE=1` on the open-map competitive extensions and run `tools/ai_conquests.py` on those folders. |

For [matched expansion runs](M016_7_VERIFICATION.md#reproduction), give
each build a fresh output directory and use identical cases and seeds.
Summarize directories with `python3 tools/ai_expansion.py 100000 "$runs/base" "$runs/c"`.
Each must include the initial sample and the requested tick.

For the [survival and mining comparison](M016_7_RECOVERY.md#reproduction-and-evidence),
use `python3 tools/ai_mining.py 100000 "$runs"/{b,c,d}`. The per-player
report follows ordered mines through loss, completion and exhaustion.
Compare receipts as well as staffed mines. To check a lost HQ use
the victim in the event value. The player field identifies the attacker.
Repeat with `300000` and `"$runs"/{b,c,d}-long` for the two extended games.

With German data, run the focused Academy tests and a short, single-seed
tournament. The runner creates a new directory. Use Python 3.10 or later
to generate cumulative and interval rows from an uninterrupted run.

```sh
cargo test --release --locked --lib academy -- --include-ignored --nocapture
runs=$(mktemp -d)
S2_AI_CASES=solo S2_AI_SEEDS=1234 S2_AI_TICKS=25000 S2_AI_INTERVAL=25000 \
  S2_AI_DIR="$runs/solo" cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
python3 tools/ai_military.py "$runs/solo" > "$runs/military.csv"
```

The tournament can automate the human seat for tests. The offline
observer reads recorded data. Neither is a player mode. See the
[full comparison commands](M016_6_VERIFICATION.md#repeating-the-measurements)
for additional seeds, checkpoints and long runs.

Run `cargo test --locked --lib follow_up` without game data to check
[human follow-up attacks](M013_FOLLOW_UP_ATTACKS.md). The installed
mouse checks use the Roman II saves above. See [campaign verification](M009_VERIFICATION.md),
[Roman chapter selection](M010_ROMAN_VERIFICATION.md) and
[Free Play](M013_FREE_PLAY.md) for scenario checks. Automated starts and
scripted encounters leave [complete playthroughs](MILESTONES.md#current-limits) open.

## Display benchmarks

Set `S2_TIMING=1` to see the presentation method, tick rate and pending
work. Simulation runs at 8 Hz, targeting 128 ticks per second at 16×.
The host limits sustained presentation to 60 FPS. Fullscreen requests
synchronized swaps. OpenGL presentation uses `libEGL.so.1` and
`libOpenGL.so.0`. With `S2_PRESENT=cpu` or without acceleration, the
CPU scales the image and uses MIT-SHM or minifb. See the [fullscreen
measurements](M015_5_FRAME_PACING.md) and [worker and management window
audit](M015_5_PATHFINDING_AUDIT.md).

See [M015.6 verification](M015_6_VERIFICATION.md) for the six camera scales,
pixel controls and physical frame measurements, and [M015.5 verification](M015_5_VERIFICATION.md)
for the bilingual checks.

The separate [M013 display benchmark](M013_PERFORMANCE.md) opens a
fullscreen X11 client. Set the installation variables above and use a
1920 × 1080 desktop to reproduce the 854 × 480 sharp comparison. Without
`S2_DISPATCH_SAVE` the combat case is skipped. Omit `S2_CASES` to run
all available cases. The normal installation checks open no window.
For the [M015 siege benchmark](M015_VERIFICATION.md), set
`S2_CASES=siege` and `S2_SIEGE_SAVE` as in the [fixture table](#optional-audio-and-save-fixtures).
Each rate starts at the same first airborne stone.
For [scrolling and conquest traces](M013_SPIKES.md), select speeds
with `S2_RATES=1,8` and set `S2_TRACE_FRAMES=1` to print per-frame
timings and simulation ticks after each sample. Set `S2_PAN_SAVE` to a
copy of a native campaign save for `campaign-pan` and `minimap-pan`.
Both start at the home headquarters and pan seven pixels per frame.
The second opens the Landkarte before measuring. For the individual
ship, set `S2_PAN_SAVE` and `S2_DOCK_SAVE` to the same copy with an idle
manual ship in port. Use `S2_CASES=campaign-pan,ship-pan,load-pan,course-pan`
to compare [manual freight windows](M014_MANUAL_VERIFICATION.md).
The [first warehouse trace](M014_REPLENISHMENT.md) and
[continuous supply comparison](M014_CONTINUOUS_SUPPLY.md) use the
same Roman IV save. The second report includes the five-speed X11 runs,
per-material reservation times, production and a separate matching profile.

Keep the window unobscured for `gl_pixels`. On a virtual X11 display
without an input method, set `XMODIFIERS=@im=none` for the session.
Use `S2_PRESENT=gl` to allow software OpenGL for a functional check.

```sh
S2_FRAMES=120 S2_CASES=fresh,medium,pan cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
S2_GL_VERIFY=1 S2_TIMING=1 cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
```

The [M015.6 rendering profile](M015_6_RENDERING_PROFILE.md) covers
all six scales, the two rapid zoom sequences and the 1,049-worker
overview. Run `S2_RENDER_PROFILE=1 cargo test --release --locked --lib
rendering_profile -- --ignored --nocapture` for the fixed-tick breakdown.

## Movement and logistics

The [M013 dispatch report](M013_DISPATCH.md) gives the two opening
command streams, the military tests and the interpretation of their timings.
Run `cargo test --locked --lib continuous_construction -- --nocapture`
to repeat the opening comparison without a local installation.

The [M014 measurements](M014_VERIFICATION.md) include pre-staffed
two-step roads, competing suppliers and sub-tick movement. Set `S2_DATA`
as above. The motion example samples synthetic display schedules and optionally
uses the occupation, expedition and service copies listed above. The
[frame cost comparison](M014_FRAME_COSTS.md) replays the medium
economy with eight display samples per tick. With `S2_DISPATCH_SAVE`
set, the same driver measures the three Roman II captures instead. Only
the last command opens a fullscreen X11 window. Repeat with
`S2_BENCH_SIZE=800x600` and `S2_BENCH_SIZE=1920x1080` for the other
benchmark surfaces.

The [M014 pacing investigation](M014_PACING.md) uses
`S2_TRACE_CPU=1` alongside `S2_TRACE_FRAMES=1` for per-stage thread
time and individual simulation ticks. The optional `service_ticks`
check replays 800 ticks headlessly from the Roman IV service copy.
The GL readback test above covers RGB, indexed pixels and palette rotation.

```sh
cargo run --release --locked --example motion
S2_TRIALS=9 cargo run --release --locked --example frame_cost
S2_LARGE_SOAK=1 cargo run --release --locked --example economy
S2_PROFILE=1 cargo test --release --locked --lib scale::movement -- --ignored --nocapture
S2_BENCH_SIZE=854x480 S2_CASES=medium S2_RATES=1,2,4,8,16 S2_FRAMES=120 cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
```

## Visual packs

The [artist guide](M017_1_COZY_PROFILE.md#authoring-contract)
covers full-color PNGs, alpha, masks and custom resolutions. Edit the PNGs in
[visuals/cozy](../visuals/cozy/profile.toml)
and select Original, then Cozy in the launcher to reload. Use
`--visual-pack DIR` to point Cozy at another copy. This flag alone never
activates a pack.

For [Greenland terrain and developer coverage](M017_2_GREENLAND.md),
add `--asset-coverage` or `--asset-filter terrain`. Shift+F3 toggles
the overlay in play. Shift+F4 advances the category. The [artist
guide](M017_1_COZY_PROFILE.md#coverage-and-inspection) covers
inspection and CSV reports.

### Profile checks

With `S2_DATA` set as in [installation checks](#installation-checks), run

```sh
cargo test --release --locked --lib visual_ -- --include-ignored --nocapture
```

The [artist guide](M017_1_COZY_PROFILE.md) and [installation inventory](M017_1_ASSET_INDEPENDENCE.md)
cover pack requirements. The following reports describe private comparisons,
paired 100,000-tick continuations and physical rendering measurements.

| Area | Reports |
| --- | --- |
| Profiles | [Architecture](M017_1_VISUAL_ARCHITECTURE.md) · [Verification](M017_1_VERIFICATION.md) |
| Maps | [Greenland](M017_2_GREENLAND.md) · [Shorelines](M017_3_SHORELINE.md) · [Lava performance](M017_3_LAVA_PERFORMANCE.md) · [Vegetation](M017_4_VEGETATION.md) |
| Scenery | [Granite](M017_4B_GRANITE.md) · [Small scenery and catapults](M017_4B_1_SCENERY.md) · [Campaign objects and wildlife](M017_4B_2_CAMPAIGN.md) |
| Windows | [Baseline checks](M017_5E_BASELINES.md) · [Icons](M017_5C_1_WINDOW_ICONS.md) · [Inventory and cursors](M017_5C_COZY_INVENTORY.md) |
| Controls | [Construction](M017_5D_ROADS_AND_HELPERS.md) · [Production](M017_5D_1_PRODUCTION.md) · [Building controls and type](M017_5D_2_E_CONTROLS_AND_TYPE.md) |
| Menus | [Launcher](M017_6_COZY_MENU.md) · [Browsers](M017_7_COZY_BROWSERS.md) |

## References and licensing

The [source archaeology report](ARCHAEOLOGY.md) records evidence from the
reconstructed Blue Byte engine and the installed game. The Rust implementation was
written after consulting that material. This project makes no clean-room claim.

[Return to the Roots](https://github.com/Return-To-The-Roots/s25client) and
[libsiedler2](https://github.com/Return-To-The-Roots/libsiedler2) provide independent
engineering references for routing, scheduling, determinism and file formats.
The [comparison](RTTR_COMPARISON.md) records the revisions, license notices
and differences from Gold. [Widelands](M014_WIDELANDS_COMPARISON.md)
also informed the movement and scheduling review. Gameplay changes need
separate evidence and review.

The Coloniae II engine, including the OpenGL presentation crate, is licensed
under the [GNU General Public License, version 3 only](../LICENSE)
(`GPL-3.0-only`). Third-party dependencies retain their own licenses.

This repository includes no Blue Byte or RttR source trees. The engine license
does not cover the original game executable, graphics, maps, music or other
game data. These files come from your own installation.

Cargo publishing is disabled. The [playtest review](PLAYTEST_BUILD.md#distribution-review)
covers source availability, dependency notices and the
[Academy sprites](../packaging/notices/Academy.txt). The separate
[Cozy artwork review](KNOWN_ISSUES.md#m0175ae--sakura-review) remains open.
The playtest archives exclude that pack.
