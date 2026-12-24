# M008 verification · 24 December 2026

**Passed for the single-settlement building scope.** The 16 new types bring
the construction catalogue to 31, plus the starting HQ. The
[building guide](M008_BUILDINGS.md) separates verified mechanics from
remaining behavior and visual questions. The [three M008 playtest reports](KNOWN_ISSUES.md)
remain open. [Native saves](MILESTONES.md) are the next implementation
priority. M009 was not started.

Debian 13.8 x86-64, Rust 1.100.1, German Gold V1.51. The release executable
`target/release/settlers2-rs` is a dynamically linked 64-bit Linux ELF,
2,060,144 bytes. SHA-256
`b5a9bd508643fa5176de36562fb592c09578387415465cbcae5d82de44102501`.
Installation files are required separately. No dependency changes.

## Reproduce

From the project directory with the German Gold installation available, run

```sh
export S2_DATA="$HOME/Games/siedler2"
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release
cargo test --release --locked -- --include-ignored --nocapture
cargo test --release --all-targets --locked -- --include-ignored --nocapture
for example in timber delivery baseline replay routing viewport economy
do
    cargo run --release --locked --example "$example"
done
S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture
./target/release/settlers2-rs --play --data "$S2_DATA"
```

Formatting, strict Clippy, release build and all seven examples passed.
The ordinary test run passed 99 tests and skipped 27 opt-in tests. Each
release run passed all 126 tests with zero ignored, including 98 library,
10 executable, 17 installation and one routing integration test. The
second invocation also compiled and ran the example test harnesses.

## Building checks

- The installed-data test `all_new_buildings_use_gold_icons_real_construction_and_live_windows`
  checked all 31 picture lookups. Each addition used a separate 32 × 32
  meadow, a marked harbor location, HQ at (16, 16), six eastward steps,
  site at (22, 16), seed 1234 and installed high stock. It clicked the
  size tab and icon, applied the order and advanced 14,000 ticks. All 16
  finished and were staffed. Site and completed windows, both local store
  pages, right-click closure and unchanged checkpoints were checked.
  At phase 3, 16 pinned frame hashes also matched fresh renderer output.
  These are native regressions. Direct DOS visual parity for those windows
  remains unverified.
- The 12 logistics tests in `src/logistics/tests/buildings.rs` exercise
  placement, sapling timing and usable timber, depletion, hunting, duck
  exclusion, linked production, donkey travel, gates, local inventory,
  interrupted supply, occupation, promotions, sight and idle artillery.
  A separate reader test covers record order, invalid coordinates, duplicates,
  truncation and trailing bytes.
- The linked armory and brewery trained two privates from four iron, four
  coal, two grain and two water. Checks every 100 ticks accounted for the
  ingredients, beer, swords, shields and construction stock. A quarry
  delivered three stones to a new store. After a cut, its carrier delivered
  two stones to a mill site. The mill waited for HQ boards until reconnection.
- The first M007 fixture rerun caught an obsolete disabled-forester assumption
  and a juvenile tree that can now mature. The input fixture checks release
  outside the active control. The one-tree test uses a non-timber juvenile
  and the new growth test separately verifies maturity at tick 34. A forest
  with four ducks reproduced a population-count error before the correction.
  Two 10,000-tick hunting runs now agree in full state.
- Both pre-existing 50,000-tick installed economy runs still agree. The map
  alignment test still gives zero lighting and site differences for the
  front correction versus 7,056 and 919 for the alternative.

## Native X11 smoke checks

Two isolated Xvfb displays ran the actual 1024 × 768 release window with
normal stock on MISS200. Both processes exited normally. With the pointer
at the HQ flag, build two steps southwest, finish, and select **Förster**
at (32, 40) from the small tab. The test used **R 3 3 F Home** from the
initial position, then clicked the site and icon. **Tab** accelerated
playback. The title showed one completed building by the tick 1,101 sample.
Pause and right dismissal preserved one order. The second run checked V,
HQ pages, flag targeting, a disconnected woodcutter, help, settings and
anchored right drag. It ended paused with the camera at (12, 40) and no
accidental placement. Hardware pointer acceleration was not measured.

## Headless measurements

All rows used seed 1234. Times are sampled microseconds in p50 / p95 / p99
order. Results are baseline observations on this host.

| Run | Tick time (µs) | Route probe (µs) | Observed progress |
| --- | --- | --- | --- |
| Installed economy, 50,000 ticks | 1.081 / 5.138 / 34.604 | 630 customer searches | 12 buildings, 858 deliveries, 53 extractions, 26 tools returned, peak 29 workers, 4,872 KiB process high-water memory |
| Connected mills, 30,000 ticks | 15.259 / 70.450 / 142.313 | 47.155 / 65.680 / 72.007 | 16 of 16 built, 112 staffed roads, 492 deliveries, 203 flour stored |
| Connected mills, 100,000 ticks | 342.002 / 1,146.587 / 1,979.445 | 725.236 / 1,061.816 / 1,876.400 | 46 of 100 built, 1,104 staffed roads, 1,160 deliveries, 418 flour stored, peak 1,213 workers, 7,188 KiB process high-water memory |

The large run took 46.94 s. It checked demand and conservation every 5,000
ticks. At the end 21 requests were queued, 204 deliveries had occurred
in the last 10,000 ticks and no ware had waited 2,400 ticks without
progress. The single HQ spent much of the early run staffing roads.
This measures one store under load. It cannot establish many-store scaling
or completion time for the 54 unfinished sites.

## Acceptance review

A second run after the playtest reports reproduced the release SHA-256,
all 126 release test results in both configurations, both X11 smoke checks
and the 100,000-tick simulation counts above. The three
[open issues](KNOWN_ISSUES.md) are outside those pass criteria. In
particular, the two demolition tests verify specific recovery paths.
They cannot classify the worker seen standing in the reported session.
No gameplay or rendering changes were made during acceptance.

## Scope and provenance

The new state and tests use the existing deterministic 8 Hz engine. See
[architecture](ARCHITECTURE.md#m008-logistics) and [D35–D37](DEVIATIONS.md).
Checksums matched the pre-work manifests for all 321 reconstruction files
and 364 installation files. The 78 project files outside build and Git
directories were text. No exact reference-file match or normalized four-line
source match was found against the reconstruction or either RttR tree.
The two long sequences flagged for manual review were resource identifiers
used to load icons and labels from the installation. These checks cannot
settle licensing or prove independent authorship. Publishing remains disabled
pending provenance and license review. Nothing was staged, committed or pushed.
