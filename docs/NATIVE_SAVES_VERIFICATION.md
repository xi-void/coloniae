# Native saves and playback verification · 2026-12-24

This report describes the initial build. See the [Gold interface follow-up](GOLD_SAVE_INTERFACE.md)
for the current executable, ten manual slots, dedicated autosave, dialog timing
and direct DOS comparisons. The v1 snapshot format is unchanged.

Unnumbered milestone after M008. [Player controls](../README.md#save-and-load) ·
[Format and constraints](NATIVE_SAVES.md) · [Open reports](KNOWN_ISSUES.md).

## Release

Debian 13.8 x86_64, Core i5-6300U, Intel HD Graphics 520, Rust 1.100.1.
The native release is `target/release/settlers2-rs`, a 2,817,048-byte
Linux x86-64 PIE. SHA-256
`792366e2edc333a165e52eb4d7d1d6e7b1f784590070b873c0d2c6699690ebcd`.
Run with the German Gold installation supplied separately. The lockfile
adds bincode 1.3.3 and crc32fast 1.5.6. Serde 1.0.230 is now a direct
dependency with derives.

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
```

Formatting and strict Clippy passed. Debug ran 105 tests with 30 opt-in
checks skipped. Both release configurations ran all **135 tests** each,
with 102 library, 14 executable, 18 installation and one routing test.
No failures. All seven headless examples and the extended soak passed.
The two release configurations exercise the same cases.

## Continuity and errors

- `tests/installation.rs` compared independent prepared worlds for seeds
  1234, 3735928559 and 91. Each run checked 111 snapshots through 14,000
  ticks, including startup, in-flight work and both sides of the 11,520
  phase boundary. All 333 re-encodings were byte-identical. Command
  outcomes matched every tick, including the first after each restore.
  Typed checkpoints matched at restore, periodic intervals and the end.
- `src/main.rs` simulated four redraws per second. Saved at 9,216 and ran
  to 12,288 with a future RNG probe at 12,000. Every pair of the five
  save and resume speeds matched continuous execution in outcomes, final
  bytes and state. A separate variable-redraw run changed speeds during
  real settlement activity. Host tests covered fractional time, retained
  debt, pause and the warning for slow playback.
- `src/construction.rs` exercised R and F6 on a coastal flag, a restored
  order occupying the player command slot, a save inside each draft and
  cancellation at all five rates. Logistics tests covered walking with
  cargo, the full flag and ninth reservation, road removal and rebuilding,
  a detached secondary store, quarry deliveries, promotions and wildlife.
- `src/sim/replay/save.rs` rejected every truncated prefix of a synthetic
  save, altered header and payload bytes, trailing data, invalid phase,
  stale command time, invalid map hints, world changes and incompatible
  installation inputs. Logistics tests rejected dangling workers, cargo
  and duplicate reservations. Fifteen injected failures after partial writes
  left the prior slot readable and no temporary files. An installation
  symlink was refused and a copied file worked after deleting its source.

## Native window and hardware

Separate Xvfb runs exercised keyboard and mouse save/load, switching F1/F2,
slot selection, overwrite confirmation and cancellation, right-click
dismissal, the priority menu, all V transitions and a paused save at 16×.
A truncated file left the paused 2× game intact. Reloading the good slot
restored tick 133, retained 2× and pause, then advanced. Starting from the
same file restored tick 133 at 1×. MISS200 rejected an AKARTE07 slot at
tick 5 without losing the paused session. Startup with a missing map or
an incorrect map override failed with a diagnostic. A copy of the pre-mill
save opened at tick 7,520 and saved again at tick 7,551. In a separate
MISS200 playthrough, a road and forester site were placed manually through
the native controls. Saving at tick 45, reloading at 4× and accelerating
to 16× produced one completed site by tick 1,102 and a clean paused exit.

**Physical X11 measurement.** The 1024 × 768 CPU renderer ran on the
1920 × 1080 Xorg desktop with the HD 520. Start the default AKARTE07
economic plan with seed 1234, advance to tick 13,000 without further
commands, save and launch with `S2_TIMING=1` and `--load FILE`. The
workload started with 12 completed buildings and 26 active worker records.
The private snapshot measured 10,904 bytes, payload CRC32 `81cc8dac`.
Select the speed with V. Aggregate four consecutive three-second samples
at each rate using total completed ticks divided by measured seconds.

| Speed | Ticks | Seconds | Achieved ticks/s | Target | Recent FPS samples | Debt at each sample |
| --- | ---: | ---: | ---: | ---: | --- | ---: |
| 8× | 773 | 12.077 | 64.006 | 64 | 52, 53, 44, 52 | 0 |
| 16× | 1,539 | 12.024 | 127.994 | 128 | 51, 51, 59, 49 | 0 |

External key-down to observed title transition took 82 and 81 ms entering
8× and 16×, and 88 and 71 ms pausing at those speeds. This includes
process startup for the input driver, X11 dispatch and polling. It is
a small sample. Actual display latency remains unmeasured. The rates tracked the
targets within tick quantization. No sustained debt was observed. This
does not measure a large economy on screen or different graphics hardware.

## Headless performance

All times below are release observations on a shared host. Timing excludes
snapshot work from individual tick samples. The linked scenarios use a
synthetic map and a single store. The installed economy uses AKARTE07.

| Scenario | Tick µs, median / p95 / p99 | Outcome |
| --- | --- | --- |
| Installed, 50,000 ticks | 2.108 / 10.789 / 69.013 | 12 buildings, 858 deliveries, 26 tools stored, peak 29 workers, 4,780 KiB process high water |
| Linked mills, 30,000 ticks | 19.161 / 82.809 / 169.324 | 16 mills, 112 roads, 492 deliveries, 203 flour stored, peak 134 workers |
| Linked mills, 100,000 ticks | 441.119 / 1,822.943 / 3,130.200 | 576 flags, 1,104 staffed roads, 46 of 100 mills built, 1,160 deliveries, 418 flour stored, peak 1,213 workers |

The 100,000-tick test took 71.88 s including measurement, checks and
snapshot comparisons. The test process reported 11,732 KiB high-water
memory. The 128 sampled routes took 727.508 / 1,696.799 / 1,982.494 µs
at the median, p95 and p99. The last 10,000 ticks produced 204 deliveries.
There were 21 queued requests and no ware past the 2,400-tick stall check.
The single HQ spends much of the early run staffing roads. This workload
does not establish eventual completion of the 54 unfinished sites.

The linked-mill test verifies demand and conservation every 5,000 ticks.
It also round-trips the live snapshot at those boundaries and checks equality
immediately. Where another 250 ticks remain, the test steps each replay
in turn on a single thread, checking outcomes and the resulting checkpoint. The final in-memory capture through validated resume took
0.806 ms for 45,339 bytes in the small run and 8.989 ms for 385,565 bytes
in the large run. These are individual samples.

A separate local release harness advanced the installed economy from tick
13,000. Every 43 ticks it wrote the same slot through preflight and atomic
replacement, read it back, resumed from the resulting file and compared
against a continuously advancing replay. All 100 cycles agreed. Both runs
also matched for the next 250 ticks through 17,550. Median and p95 were
4.287 and 6.021 ms for saving, 0.419 and 1.053 ms for loading. The last
file measured 10,906 bytes. This includes local filesystem behavior.
The harness and installation-derived files stayed outside the project.

## Reproduction and limits

The [mill report](KNOWN_ISSUES.md#g01--stationary-mill-sails) has a new
private reproduction. The loaded run matched the continuous run at every
tick from 7,521 through 7,773. With a fixed camera and palette, a 75 × 90
region above the worker remained unchanged while the grain became flour.
The nearby worker pixels did change. The visible mill issue remains open,
as do bakery and armory smoke and the reported stranded carrier. This test
does not verify DOS graphic offsets or timing.

The native dialog uses Gold assets in a new five-slot layout. Its visual
fidelity to the DOS file windows remains unverified. Only same-map in-session loading is supported.
Use a trusted backup with compatible rules and a working original installation.
There is no DOS save conversion, automatic recovery of damaged slots,
cross-version migration or automatic recording of host inputs.

No M009 work or Git integration. Private saves, captures and measurement
harnesses remain outside the source tree. The original source and installation
manifests matched all 321 and 364 files respectively. A scan of 85 project
files outside build and Git directories found no game assets, saves, secret
patterns, whole-file reference matches or matching four-line source excerpts.
The two longer numeric lists flagged in `src/assets/interface.rs` are existing
icon and text identifiers resolved against the installation. These checks
cannot establish licensing clearance. Publishing stays disabled pending a
separate provenance and licensing review.
