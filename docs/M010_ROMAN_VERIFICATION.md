# M010 · Roman chapter selection verification

**The opening choices are I and II.** Chapter I remains the initial
selection. III through X stay disabled until earned. Opening, starting
or loading a chapter awards no victory. The [source map](M010_STARTUP.md#roman-chapter-availability)
traces the Gold handlers and mission files. This correction supersedes
the chapter difference in the [initial M010 report](M010_VERIFICATION.md).

## Direct Gold and native comparison

German V1.51 ran under DOSBox 0.74-3 with 55,000 fixed cycles, audio off
and a private copy containing only the supplied `MISSION.DAT` under
`SAVE`. No prior save or World profile was needed. Gold initially showed
I. Clicking III left the list open. Clicking II selected **Erster Kontakt**.
Play opened its diary. Down followed by Enter had no visible effect on
the DOS chapter list. Native keyboard navigation is an extension.

The comparison uses a 640 × 480 X11 capture with the pointer outside
the list. Crop x = 170 through 469 and y = 125 through 369, including all
ten rows. Compare the 73,500 RGB pixels in row order.

| Capture | RGB CRC32 | Pixels differing from DOS |
|---|---|---:|
| DOS | `9539a10e` | 0 |
| Native before correction | `2018f8b1` | 2,174, confined to II |
| Corrected native release | `9539a10e` | 0 |

Only the expected digest is in the installation test. No capture, game
data or private profile is needed for the regular tests.

## Regressions and release smoke

- The menu tests check all ten mouse targets, locked clicks, repeated
  Down at II, Escape without selecting, keypad confirmation, focus
  transfer to the mouse and skipping gaps in an existing profile.
- The keyboard path starts II on `DATA/MAPS/MISS201.WLD`. The installed
  test checks diary index 0 and the two German record checksums at tick
  13. Menu and direct starts agree at ticks 0, 1 and 64 and after native
  save restoration. No save format, simulation or replay code changed.
- The existing gate test exercises the installed final event in every
  Roman chapter with the ownership objective isolated. It verifies
  I → II, II → III and so on through IX → X, then no successor for X.
  This is event coverage. A ten-chapter playthrough remains unverified.
- Temporary-file tests record II first, repeat the win, finish I, reopen
  old sparse progression, finish X and reject corrupt completion data
  before replacing either file. Only actual victories add completion
  bits. Preexisting unlocks stay available without inferred wins.
- Xvfb and xdotool drove the release with temporary XDG state. A keyboard
  start of II saved at tick 17. On restart a simulated older-format
  profile had I, III and V recorded. Loading the save returned to II at
  tick 17. IV stayed locked, II and V both launched, and the save and
  profile retained their SHA-256 digests. No completion file appeared.
- In a second fresh profile, the release saved and reopened II at tick
  16 across a process restart. The ten rows still matched DOS exactly.
  No progress or completion file appeared. A two-chapter legacy profile
  also started II, visited World II and restored the Roman save.
  Direct `--campaign continue` chose I
  with no history, II with I and II recorded, and III with I and III.

**Remaining visual difference.** The opening narrative and character
match the chapter II reference. The native diary shows part of the task
near the lower edge where the DOS capture has blank space.
`game/missionwin.cpp:116–123` adds a separate double line break and
`game/textwin.cpp:383–431` splits added records. The native diary helper
in `src/render/interface/paint.rs` inserts one empty line. The precise
scrolling and visibility of the rest of the task are unverified. This
selection fix leaves the existing in-game diary layout unchanged.

## Release verification

Debian x86-64, Intel Core i5-6300U, German Gold files supplied through
`S2_DATA`. Run the [development checks](../README.md#verify) from the project root.

| Check | Result |
|---|---|
| `cargo fmt --check` | Passed |
| `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 138 passed, 45 ignored |
| `cargo test --release --locked -- --include-ignored --nocapture` | 183 passed, zero ignored |
| `cargo test --release --all-targets --locked -- --include-ignored --nocapture` | 183 passed, example harnesses built |
| `cargo build --release` | Passed, native x86-64 ELF at `target/release/settlers2-rs` |
| Release SHA-256 | `24c3d9e6aa54d51013dce5bdda1bc9d8303ab8617c02e98414269f3d26e4a2cd` |

## Repeatable headless checks

The README commands for baseline, routing, replay, viewport, delivery,
timber, economy, campaign and the clustered demand test all passed. All
19 starts advanced 160 ticks with zero rejected sites. Two extended runs
also passed. These are measurements on a shared host.

- `S2_SESSION=2 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign`
  completed 100,000 ticks on MISS201 in 1.66 seconds. Median tick time
  was 5.05 µs and p95 was 27.91 µs. All 27 AI sites were ready with 50
  workers and zero rejected sites.
- `S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture`
  ran 100,000 ticks with seed 1234. Peak workers reached 1,213 on 1,104
  staffed roads. There were 1,160 deliveries, 418 stored flour, zero
  jobs stalled for 2,400 ticks and a 12,556 kB process high-water mark.
