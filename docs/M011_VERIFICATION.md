# M011 verification · German options and native playback

**Native release verified on Debian 13 amd64.** The substantive remaining
checks are human listening, exact Miles synthesis and individual DOS work
and combat cue timing. [Audio guide](M011_AUDIO.md) covers controls,
resources, provenance, dependencies and architecture.

## Build and regression results

The X270 has an i5-6300U, Intel HD 520 and 16 GB of RAM. Rust and Cargo
1.100.1 produced `target/release/settlers2-rs` (4,223,384 bytes). SHA-256
`6cd1489b8b39bb7296cad5fd7d781ffa503e9bbeb395ab979ade942cf7401e5e`.

`pkg-config --modversion fluidsynth sdl2` returned 2.4.4 and 2.32.4.
Both header sets, runtime libraries, the FluidSynth executable and QSynth
1.0.3 were present for verification. The game used the libraries directly.
The external SC-55.sf2 was 137,664,302 bytes. Its SHA-256 and that of the
DOSBox Staging configuration matched their preflight values. No additional
bank was installed.

| Check | Result |
|---|---|
| `cargo fmt --check` | Pass |
| `cargo clippy --all-targets --locked -- -D warnings` | Pass |
| `cargo test --locked` | 145 pass, 50 opt-in |
| `cargo test --release --locked` | 145 pass, 50 opt-in |
| `cargo build --release --locked` | Pass |
| Release with `-- --include-ignored --nocapture` | 195 pass, zero failures or skips |
| Same release run with `--all-targets` | Pass, including examples |
| Large linked mills, clustered cancellation, 19 campaign starts and 100,000-tick chapter II | Pass |

Set `S2_DATA` to the external installation and `S2_SOUNDFONT` to the
external SF2 when repeating the opt-in commands in the
[README](../README.md#verify). The latter variable is for tests only.
Use the TOML setting for the executable. To repeat the full suite, run

```sh
cargo test --release --locked -- --include-ignored --nocapture
cargo test --release --all-targets --locked -- --include-ignored --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture
S2_SESSION=2 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign
```

The tests cover parser bounds and truncations, multiple sequences,
event order, overlapping releases, tempo, nested repetition, breaks and
restarts. All 14 installed sequences reached two loop boundaries. Tests
also cover the Miles timbre index, channel count, missing and malformed
banks, repeated synth creation and destruction, track reset, independent
volume and mute, priority replacement, bounded coalescing, cosmetic
script instructions and configuration round trips.

The seeded AKARTE07 test ran at 1×, 2×, 4×, 8× and 16×, comparing
equal output-frame hashes across speeds. An extra audio block during
player pause left the encoded save identical. Each run restored mid-session,
restarted playback and produced the same save bytes at tick 1,024 as the
headless control. Existing economy, replay, campaign, map alignment,
road construction and native restoration suites passed. Unavailable-device
recovery was exercised through the host separately.

## DOS and native interaction

Original S2.EXE ran on an isolated copy in DOSBox 0.74-3, 55,000 fixed
cycles. Original files stayed read-only. The first run used the provided
MDI settings and no digital driver. A second scratch run enabled SB16
digital output. The native release ran under isolated X11 displays with
fresh XDG state. Compare centered unscaled 640 × 480 DOS window crops
with the same logical pixels from the native 1024 × 768 desktop.

| German panel | RGB CRC32 | Observation |
|---|---|---|
| F12, music on, effects unavailable | 86de7aef | All 244 × 434 pixels match |
| F12, music stopped, effects on, both levels 119 | be5caa4b | All pixels match after mouse input |
| F11 MIDI | bb33e631 | All 222 × 152 pixels match |
| F10 CD without media | cc79dddb | All 222 × 62 pixels match |
| F8 keys | 5086d7e7 | First 440 × 400 page, excluding ten columns on the left |
| F9 README | 23c1b748 | Same crop |

Each full document image differed by 47 pixels in the leftmost six
columns where the DOS hand intruded. The ten-column exclusion includes
no document text. Initial comparisons exposed incorrect backdrop tiles,
plain-button colors, overhanging settler pixels, cell clipping and a
misplaced ß. The regression uses only checksums and runtime resources.
Normal labels, the language line, titles and fixed-cell documents use
the installed font. The small native diagnostic glyphs in
`src/render/overlay.rs` and the host window title remain separate.

In X11, M and the bottom icon opened options. Toggled both audio channels,
changed levels to 119, selected track 2, scrolled the key list and dismissed
windows by right click. Saved while paused at tick 7, advanced at 4×,
paused and restored tick 7 at 4× without resuming. Cancelled the end-game
prompt, reopened it and returned to the launcher. A fresh process retained
track 2, both levels and the disabled effects setting. With a deliberately
unavailable SDL driver, loading tick 7 worked and simulation advanced to
tick 52 while the host retried audio. An explicit missing SF2 produced
a diagnostic and switched to OPL2. A separate paused desktop exercise
selected each of the 14 numbers and Stop on all three renderers, checking
the persisted selection after each click. It remained at tick 3.

A bare launch also passed the ordinary mouse route from the title through
Freies Spiel and KARTE01, the lower desktop panel, the options button,
a level change, Spiel beenden, confirmation and exit from the main menu.
In four isolated sessions the same paused checkpoint was reloaded and
saved to another slot with output enabled, both levels muted, `--silent`
and an invalid SDL driver. All four snapshots were byte-identical to the
input (CRC32 `8a0955c6`). The muted session emitted only zero samples.

## Timing, output and performance

**DOS timing.** A private 121.09-second recording of the authorized
installation at 44.1 kHz gave a stereo RMS-envelope correlation of
0.9227 at 57.60 s, versus 0.4502 at 58.20 s, using 10 ms bins. The
first song wraps at interval 6,984 back to interval 72. The sequencer
test requires this 6,912-interval repeat. A separate DOS control click
correlated at 0.711 with installed effect 61 sampled at approximately
half the capture rate. That supports the click identification, without
establishing exact gain or interpolation.

**Device signal.** Used SDL's PulseAudio output on PipeWire 1.4.2,
48 kHz stereo S16, the unmuted default Bluetooth sink and isolated
X11 sessions. Measured only the game process's stream via
`parec --monitor-stream` at a reduced music level of 22. FluidSynth used
SC-55.sf2, gain 0.18, reverb and chorus off. No other application's
audio was sampled. Both instrument selection and actual PCM delivery
were checked. These are digital signal measurements. No human listening
assessment, speaker measurement or historical hardware comparison is implied.

| Backend | Monitored stereo frames | Peak absolute sample | RMS |
|---|---:|---:|---:|
| OPL2 | 113,280 | 1,497 | 239.04 |
| OPL3 | 109,440 | 1,019 | 210.57 |
| FluidSynth | 109,440 | 579 | 95.73 |

**Latency.** The requested 512-frame buffer spans 10.67 ms. With only
effects enabled, nine synthetic X11 presses on a volume control produced
nine clicks. Time from dispatch to first non-silent monitor block ranged
from 39.8 to 101.2 ms, median 61.8 ms. This includes host input polling,
process scheduling, a 10 ms monitor latency request and 5 ms read blocks.
The Bluetooth codec, speakers and acoustic path are outside that measurement.

**Cost.** On a release `--economy` session, sampled the SDL output thread
using Linux per-thread schedstat CPU time divided by wall time (one core
equals 100%). Took 4–6 s windows and sampled process VmRSS. The thread
includes mixing and driver work. PipeWire service and UI CPU are separate.
These short runs on a shared machine are indicative.

| Mode | SDL thread | Process RSS, KiB |
|---|---:|---:|
| Idle music off, 1× | 1.07% | 84,772 |
| OPL2, 8× | 2.89% | 85,796 |
| OPL2, 16× | 3.25% | 85,796 |
| OPL3, 16× | 5.31% | 86,192 |
| FluidSynth, 16× | 3.70% | 232,308 |

The FluidSynth process added roughly 143 MiB versus FM including the bank
and library state. Repeated OPL2 → OPL3 → FluidSynth → OPL2 → FluidSynth
→ OPL3 → OPL2 exposed an unsafe library-unload assumption in the first
prototype. Retaining the module fixes GObject re-registration on the
second load. The second FluidSynth sample was 232,520 KiB and the final
OPL2 sample 96,176 KiB. Most of the bank memory was released. The resident
module and allocator retain some memory. This short cycle cannot rule
out smaller long-term leaks.

**Under load.** During one release run with compilation and a separate
large economy active, OPL2 played 3,278,848 frames, completed one loop,
mixed 789 cues and suppressed 448. The session advanced through 8×
and 16× to tick 7,777, reaching food, iron and tools. RSS held at
86,228 KiB in four samples. The SDL thread used 3.20–3.51% of a core.
Two callbacks exceeded 10.67 ms, maximum 13.317 ms. All sampled
`pw-top` game rows reported ERR 0. No continuous hardware underrun counter
was available. A late callback alone does not establish an audible dropout.

A repeat with the final binary and a simultaneous complete 100,000-tick
linked-mills test used separate processes. The game reached tick 7,209
and reported 58 FPS at exit. One of 6,060 callbacks took more than its
budget (10.846 ms maximum). The concurrent test passed in 56.77 s with
the same delivery and worker totals as the standalone baseline. This
measures CPU contention. The large synthetic world was headless, while
the live client ran the smaller AKARTE07 scenario.

**Separate headless baselines.** The 100,000-tick linked-mills run used
576 flags, 1,104 roads, 100 sites, 1,213 peak workers, 1,160 deliveries
and 20 snapshots. There were zero 2,400-tick stalls. Tick p50/p95/p99
were 0.406/1.304/2.073 ms, routing 0.712/1.249/1.487 ms, peak RSS
12,372 KiB. The 100,000-tick second Roman mission had 27 ready AI
sites, 50 workers, zero rejected commands and tick p50/p95 of
4.50/15.69 µs. The economy example returned its first tool at tick
6,284 and first meal at 7,629. Baseline, routing, replay, viewport,
delivery, timber, economy and campaign examples all exited successfully.

## Source and packaging review

Inspected the changed paths, dependencies and generated lockfile. A local
scan compared project file hashes against the installation and the three
reference trees, and checked source excerpts, embedded data patterns and
credential patterns. The numeric lists flagged for inspection were resource
identifiers and a silent synthetic loop-control test. No proprietary assets,
instrument banks, captures, saves, upstream implementation files or local
configuration were included. Legal clearance remains open.
Publishing remains disabled.

## Remaining checks

Compare individual builder, production and battle cues against longer
German DOS sessions, verify additional loop boundaries and listen on
the target speakers or headphones. Also check physical unplug/reconnect,
long-duration comfort and additional document pages. These are recorded
in [known issues](KNOWN_ISSUES.md). No gameplay milestone beyond M011
is part of this verification.
