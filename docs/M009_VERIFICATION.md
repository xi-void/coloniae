# M009 campaign verification · 2026-12-24

Native Debian 13.8 x86_64 on an Intel Core i5-6300U, Rust and Cargo 1.100.1.
Use the [campaign guide](../README.md#campaign-play) for controls and
[archaeology and limitations](M009_CAMPAIGN.md) for the scope of each claim.
The milestone has a runnable campaign build. No claim of an uninterrupted
playthrough of all nineteen missions or exact DOS behavior is made.

## Reproduction

```sh
export S2_DATA="$HOME/Games/siedler2"
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release
cargo test --release --locked -- --include-ignored --nocapture
cargo test --release --all-targets --locked -- --include-ignored --nocapture
cargo test --release --locked --lib clustered_cancellation_and_demand -- --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture
cargo build --release --example campaign --locked
S2_SESSION_TICKS=5000 target/release/examples/campaign
S2_SESSION=2 S2_SESSION_TICKS=100000 target/release/examples/campaign
S2_SESSION=11 S2_SESSION_TICKS=100000 target/release/examples/campaign
./target/release/settlers2-rs --campaign 1 --silent
```

## Build and checks

The release executable is `target/release/settlers2-rs`, a 3,590,400-byte
native x86-64 ELF. SHA-256
`ccf01f3c1ee13a7fbf8afc8c9c6d96a3b82b9d99f7c032dbb471c3e18aba35a9`.

* Formatting and strict all-target Clippy passed. The default test run
  passed 120 tests, with 38 local tests opt-in. The release run passed
  all 158 including installation tests, with no ignored tests or failures.
  The all-targets pass repeated those tests, and all examples built.
  The separate cancellation test and timber, delivery, baseline, replay,
  routing, viewport and economy example runs passed.
* Release build and the Xvfb checks below passed. The second release
  smoke opened Roman II, accelerated to 16×, paused and saved with a
  running opponent at tick 604. A separate process restored tick 604
  at 1× and advanced to tick 612 before the next pause.
* A read-only audit found 99 project files outside build and Git directories.
  All are text. Comparison with the Blue Byte reconstruction, German install,
  s25client and libsiedler2 found no identical files or matched runs of
  four substantial source lines after whitespace removal. The two long
  numeric lists flagged for inspection are existing IO and text resource
  identifiers. This check is a guard against accidental inclusion, with
  no licensing conclusion. Original and installed file checksums matched
  the local baselines.

## Verification scope

* Roman chapter I checks the original initial stock, three available
  building types, first diary at tick 13, a geologist leaving and returning
  after 15 signs, and equal live and restored checkpoints. Chapter II
  compares an active rival after a further 5,500 ticks from a tick-2,500
  restore. Regular sandbox, playback, save corruption and atomic replacement
  checks remain in the suite.
* The ten Roman tests isolate each installed ownership event and its final
  counter, inject ownership in the fixture, then check victory, unlocks and
  the object's transition from closed to open. The nine World fixtures
  vary surviving HQs around the scheduled check and verify loss and
  successor masks. These are controlled event tests. They do not prove
  every victory condition can be reached through normal play.
* Synthetic terrain tests exercise frontier ownership, an ineligible
  attack, travel and capture, an attack on a defended HQ, loss accounting,
  a rejected invalid overlay, cross-seam water routing and a blocked
  land path. The shipping test supplies two test buildings, charges 13
  separate boards, blocks loading without a builder and checks the actual
  builder and construction stock after founding. No duplicate unloading.
* The German archive test reads distinct click and message records without
  invoking a player. Sound quality and latency on an actual device remain
  unverified. A visual inspection of native X11 output caught and corrected
  overlap between portrait and text. At camera (33, 39), palette step 3,
  seed 1234, the native hashes at ticks 0 and 13 are 10017236381745298477
  and 10810484702246270776. The fixture also compares a fresh renderer and
  checks that drawing leaves the checkpoint unchanged. Matching DOS
  campaign captures were unavailable.
* X11 smoke uses Xvfb, a temporary XDG state directory, the actual release
  executable and keyboard and pointer events. Open the diary, save slot 2
  at tick 13, check the v2 header, continue with Enter, change speed, exit,
  reopen with `--load`, dismiss by click and pause/resume. Also open World
  Europe at 16× and the separate sandbox. The smoke uses `--silent`.

## Headless measurements

The example uses seed 1234, the installed maps and no player input except
acknowledging diaries. The example's indices 1–10 mean Roman I–X and
11–19 mean World 1–9. It checks an encode/decode/resume cycle against the
complete live checkpoint at tick 13, every 5,000 ticks and the end. Ticks
include AI, events and gameplay work. Timing samples exclude snapshot I/O.
Measurements are baselines under concurrent CPU load, with no speed target.

| Run | Result | Median / p95 per tick | Peak RSS |
|---|---|---|---|
| All 19 chapters, 5,000 ticks apiece | 95,000 ticks, no rejected starting sites | Per chapter in example output | 9,784 KiB |
| Roman II, 100,000 ticks | 27 completed rival buildings, 50 workers | 7.539 / 43.254 µs | 7,164 KiB |
| Europe, 100,000 ticks | Five opponents, 199 completed buildings and 428 active workers | 115.221 / 1,318.820 µs | 35,464 KiB |

The long runs each cover 3 h 28 min 20 s at 8 Hz and ended in play.
They test stability independently of the victory fixtures. The separate
100,000-tick linked-mills soak reached 1,213 workers, 1,104 staffed roads,
1,160 deliveries, 418 stored flour, 20 snapshots and zero reported
2,400-tick stalls. The linked-mills soak preceded the final presentation
changes. Both campaign runs and the full 19-chapter check were repeated
after the changes. The counts of buildings, workers, rejected starts and
the outcome matched in each pair of runs. The table shows the second run.

## Open verification

The principal risks are interaction between independently updated national
resource overlays, interrupted military journeys, transfer of captured
economies, naval routing and incomplete computer priorities. Use the
original German game to compare real mission transitions, combat timing
and diary frames before claiming graphical or mechanical parity. The
original installation, reference trees, captures, state files and test
fixtures are excluded from the project. Publication remains disabled.
