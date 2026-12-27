# M016.1 · Verification and review

27 December 2026 · [Benchmark procedure](M016_1_AI_BENCHMARKS.md) · [Investigation](M016_1_AI_COMPARISON.md) · [Milestones](MILESTONES.md#m016--ai-development-economic-planning-and-expansion)

**Scope.** The working tree began at `685abb2cabc2fdfd49254a18565144a8eb667e53`
on main. This milestone audits the existing controller and equips it for
evaluation. Production changes are confined to treaty authority, World
setup, restoration validation and internal access for diagnostics.
Placement, economic priorities, pathfinding algorithms, recruitment,
siege behavior and the 8 Hz simulation remain unchanged.

**Machine.** ThinkPad X270, Intel Core i5-6300U, two cores and four logical
processors, 16 GiB, Debian x86_64, Linux 6.12.122, Rust 1.100.1.
Use the normal German installation in `S2_DATA`. An external SoundFont
was available for the installation checks. Neither original data nor
private continuation files are included here.

## Checks

```sh
export S2_DATA="$HOME/Games/siedler2"
export S2_SOUNDFONT="$HOME/.config/dosbox/soundfonts/SC-55.sf2"
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --locked --test installation -- --ignored
cargo test --release --locked
cargo test --release --locked -- --include-ignored --nocapture
cargo build --release --locked
```

| Check | Result |
|---|---|
| Format and strict Clippy | Passed |
| Debug | 404 library, 34 application and one routing test passed. 154 ignored by default |
| German installation, explicit debug run | All 28 passed |
| Default release | 439 passed, 154 ignored |
| Release including ignored tests | 509 library, 55 application, 28 installation and one routing test passed. Total 593, zero failed. Optional environment-gated fixtures are identified below |
| Release build | Passed. Rebuilt after running the tests and matched the original smoke-tested binary hash |

The release examples `baseline`, `routing`, `replay`, `viewport`,
`delivery`, `timber`, `economy` and `campaign` all completed. Use
`cargo run --release --locked --example NAME` with the environment above.
The campaign example checked all 19 starts and resumed the simulation
during play. Additional `S2_SESSION=2` and `S2_SESSION=4` runs with
`S2_SESSION_TICKS=100000` finished with zero rejected sites and equal
typed states at the checkpoint checks.

## Alliance regressions

* `only_a_successful_conventional_free_play_sortie_breaks_the_treaty`
  covers campaign lock, insufficient troops, friendly impact, failed
  dispatch from both computer slots including zero, a successful explicit
  human order, and rejection of the same engagement with the treaty
  restored. Both sides retain their links until successful human dispatch.
* `ai_alliance_survives_friendly_fire_land_loss_and_restore` runs 2,400
  ticks with all three seats allied, real AI artillery, native saves at
  70 and 300 and pairwise assertions every tick. One resident dies, the
  foreign post disappears and its owner loses land. No conventional army
  appears and all six directed links survive.
* Existing siege coverage includes target selection between foreign
  owners, an alliance established during flight, simultaneous allied
  bombardment, empty ground, gate defense, incoming soldiers, evacuation
  and territory cleanup. The World setup test checks the directed matrix
  for installed starts. The [Gold report](M016_1_GOLD_AI.md) explains the
  distinct Roman commands and World initialization.
* `alliance_endurance_and_observation_are_replay_safe` runs full allied
  cooperation and fixed 2v2 for 25,000 ticks each with a measured and
  unmeasured twin. Each tick checks the measured team's links and orders.
  Every 5,000 ticks it compares full checkpoints and the home planner.
  The other twin reloads at 12,500. All four players have to make
  decisions and exercise pathfinding. The cooperative seats must make
  zero conventional attacks.
* Ran `world1` through `world9` with seed 42, checkpoint and interval
  2,500 and end 5,000. Verified all 87 seat samples across 27 snapshots.
  Only distinct nonzero slots were allied to one another.

```sh
cargo test --locked --lib ai_alliance_survives
cargo test --locked --lib only_a_successful_conventional
cargo test --release --locked --lib alliance_endurance -- --ignored
```

## Extended runs

The [README](../README.md#verify) gives the individual commands. The
following combined selection covers the same long-running workloads.

```sh
S2_MARITIME_SOAK=1 S2_LARGE_SOAK=1 S2_FREE_TICKS=100000 \
  cargo test --release --locked --lib -- --include-ignored --nocapture --test-threads=1 \
  sustained_iron_ore_route inland_orders_cross trade::cycles \
  clustered_cancellation_and_demand congestion_soak repeated_freight_cuts \
  linked_mills free_settlements_resume_and_develop
```

All 15 passed. At 100k ticks the linked mills had 100 finished sites,
1,104 staffed roads, 1,299 deliveries, 429 stored flour, 20 native
snapshots and zero outstanding stalls of 2,400 ticks. The dynamic case
exercised 15 cuts over 44,010 ticks and finished with zero pending.
The three-service trade case delivered 9,600 ore, 4,080 coal and 480
boards. The cycle case recorded 5,200 units on each of its first three
counters. Free play at 100k showed 58, 55 and 61 rival buildings. These
are M014 regression workloads, separate from the AI tournament.

Three matching Roman IV fixtures were read from isolated copies only.
Set the corresponding local variables as described in the README and run

```sh
S2_INPUT_TICKS=100000 cargo test --release --locked --lib -- --ignored \
  --nocapture --test-threads=1 roman_iv_siege_trace roman_iv_waterway_trace roman_iv_input_trace
```

All three passed. Siege recorded 31 impacts, one destruction and 14
restores in 5,000 ticks. Waterway checks recorded 28 carried items.
The 100k input trace recorded 57 iron, 9,292 deliveries and 38 blocked
events. Other optional private fixtures were not supplied to this run.
A broad test that returns early for a missing optional path is not
evidence for the corresponding trace.

## Reference runs and limits

The [Widelands investigation](M016_1_WIDELANDS_AI.md#runtime-investigation--27-december-2026)
lists the exact missing dependencies, private configuration, remaining
build work and the separate Debian 1.2.1 matches. The newer source
revision did not finish compiling. Two normal Barbarian players ran
under a private X display for 60 and 15 game minutes in independent
sessions. Observations from that package cannot verify the newer code.
Gold was checked against the reconstruction and installed files. There
was no new original DOS behavior trace or RTTR binary matchup. No
cross-engine timing ranking is claimed.

## Tournament verification

See the [reproduction commands](M016_1_AI_BENCHMARKS.md#reproduce-the-baseline).
Several concurrent build and match processes received SIGTERM.
The separate library, native and application test builds completed. The resumed match
prefix and completed case files were checked before merging. No partial
match or placeholder row is included.

* The main matrix covers 16 cases × 3 seeds × 5 samples through 100k.
  It contains 540 per-player rows. The extra 6 samples for 13 players
  across five selected matches add 78 rows through 250k. The 93 fields
  have consistent widths. Every sample has a single state hash for its
  seats. The outgoing treaty mask stayed constant for every seat across
  all samples. All 776 accepted orders at 100k reconcile with the sum of
  captures, razed HQs, failed and pending attacks.
* Cases ran in batches. The first 15 used a release runner built before
  the separate archipelago control and extra stall and recovery log
  records. The deterministic summary logic was unchanged. All 48 starts
  and 25k samples were repeated with the final release runner. All
  summary, building and inventory rows matched bytewise. The final
  archipelago run supplied the three 100k endpoints. All 56 corridor
  measurements matched in debug and release.
* In the first four-player free-for-all the restarted prefix matched
  through 75k. The 250k extension used a private 100k checkpoint after
  interruption. The restored run reproduced the earlier 125k census.
  The merged table uses the prefix only once. Host counts are handled
  separately in the [timing notes](M016_1_AI_BENCHMARKS.md#computation-and-the-cost-of-unsuccessful-work).
* Final-binary repeat, immediate reload and fresh-process restore used
  seed 1234 on Roman III, free-for-all, fixed teams and the rich fixture,
  at 26k with a 15k checkpoint. The two full runs and the inline restore
  were identical across 84 summary, 864 decision, 2,604 resource and
  2,604 building records. The fresh-process suffix matched all 48 summary,
  461 decision, 1,488 resource and 1,488 building records. These counts
  exclude headers and nondeterministic host timing.
* Compared custom roster 9630 under ABAB and ABCD on the same map.
  The pairing tool retained all four seats, with outgoing masks
  4/8/1/2 and 0/0/0/0 respectively. The optional GTK viewer ran under
  Xvfb against growing reports. Inspected seat changes, playback, metric
  selection, project markers and a defeated seat. It is an abstract
  observer. It does not open a privileged game view.
* The [deterministic CSV](M016_1_AI_BASELINE.csv) has SHA-256
  `f43ba4382facd1e133d0df1b104a587332ab3b8cce958809ae2c71106523267e`.
  [CPU measurements](M016_1_AI_PERFORMANCE.csv) depend on hardware,
  system load and grouping. Never use them as a replay oracle.

## Native binary and ordinary execution

The release executable is `target/release/settlers2-rs`, 7,960,784
bytes, SHA-256
`61e8fcee0d8a6b511c85eab06fb435255bf8a9aa84f9f510637f182733bbea47`.
It remains an ignored local build product.

```sh
target/release/settlers2-rs --data "$S2_DATA" --inspect 33 38
target/release/settlers2-rs --data "$S2_DATA" --campaign 3 --silent --windowed --resolution 854x480
```

MISS200 reported a large build site with matching stored and computed
values. In an isolated Xvfb session the German Roman III diary opened.
Return exposed the HQ, terrain, fog and ordinary controls. The process
advanced through tick 53 and closed normally. A first X11 attempt failed
to open a window. The successful run used a non-resetting private server,
`XMODIFIERS=@im=none`, `LC_ALL=C.UTF-8`, software GL and empty private
home and XDG directories. This confirms startup and simulation progress.
It does not measure physical display pacing or certify every campaign
interaction.

## Diagnostic overhead in ordinary play

I preserved the ordinary release campaign example from the starting
revision before editing. Both runs used the same compiler, installation
and default non-test build. The release executable's dependency graph
contains no observer library. All instrumentation calls are conditional
at compilation. The campaign example uses the normal replay step and
performs its own identical save checks on each build.

```sh
cargo build --release --locked --example campaign
S2_SESSION=3 S2_SESSION_TICKS=25000 target/release/examples/campaign
```

Run one warm-up pair and then six alternating pairs, reversing which
build starts each pair. The example uses seed 1234. Measure user plus
system CPU of each child process and record the per-run median and
95th percentile of the wall-clock step times printed by the example.
Summarize each column by its median across the six measured runs.

| Ordinary Roman III | CPU seconds per run | Median tick, µs | p95 tick, µs |
|---|---:|---:|---:|
| Starting revision | 0.790 | 12.857 | 67.953 |
| M016.1 | 0.737 | 11.981 | 62.606 |

Final site, completion and worker counts matched in every run.
CPU seconds ranged from 0.630 to 1.064 before and 0.656 to 0.889
after. No material regression was observed. Shared-host variation
precludes a speedup claim. This comparison covers a normal two-rival
campaign without drawing. It cannot certify frame times or bound a
late four-way battle. The separate observation twin test checks gameplay
equality while the instrument is active.

## Provenance and review

The native controller, shared economy, issuer checks, setup masks,
restoration validation, test hooks and all new files were reviewed.
The normal build omits the tournament, clocks, counters, diagnostic
home controller and observer hooks through `cfg(test)`. The observer
has no channel back into the game. The two optional Python helpers use
local files. No Cargo dependency, game asset, parameter table, reference
implementation, user file or build product was added to the source tree.

Local reference revisions are pinned in the [comparison](M016_1_AI_COMPARISON.md).
No tracked change was found in Widelands, s25client or libsiedler2.
SHA-256 manifests matched across all 871 installation, configuration
and local data files and all 42 state files including saves and their
metadata. These are checks on file contents. The native application
smoke test used its own home and the original installation was read
in place. Cargo package publishing remains disabled.

## Final integration review

The final review repeated all 16 cases at seed 1234 through 25k and
compared the initial and final summaries with the baseline. All 72 rows
matched. Roman III, fixed teams and the rich control also reproduced
their summary, decisions, buildings and inventories after restoring at
15k in a separate process.

The original merge helper accepted an extension missing a defeated seat
at a later tick. The corrected helper verifies the full roster and the
shared state hash at each snapshot. The complete files still merged to
the recorded SHA-256. To repeat the missing-seat check after running
the [baseline commands](M016_1_AI_BENCHMARKS.md#reproduce-the-baseline),
remove player 3 from the final free-for-all snapshot in a temporary copy.
The merge must fail without writing a partial result.

```sh
awk -F, '!($1=="ffa" && $2==1234 && $3==250000 && $4==3)' \
  "$runs/long/summary.csv" > "$runs/incomplete.csv"
if python3 tools/ai_compare.py "$runs/main/summary.csv" "$runs/incomplete.csv" \
    --extend > "$runs/rejected.csv"; then
    exit 1
fi
test ! -s "$runs/rejected.csv"
```
