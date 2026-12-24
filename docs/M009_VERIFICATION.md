# M009 campaign verification · 2026-12-24

Native Debian 13.8 x86_64 on an Intel Core i5-6300U, Rust and Cargo 1.100.1.
Use the [campaign guide](../README.md#campaign-play) for controls and
[archaeology and limitations](M009_CAMPAIGN.md) for the scope of each claim.
The milestone has a runnable campaign build. No claim of an uninterrupted
playthrough of all nineteen missions or exact DOS behavior is made.

## Starting flag cancellation

Follow-up to [automatic road construction](#automatic-road-construction),
2026-12-24. The earlier hashes and test totals below describe their respective
builds.

### Reproduce the input

1. Run `./target/release/settlers2-rs --play --silent` on MISS200. Select
   the centered gate at (512, 384), choose **Straße bauen**, then click
   that flag again. The normal hand returns without a menu or a new road.
2. Repeat with one southwest step at (484, 412), then with a second at
   (456, 440). From two steps, clicking the first step backs up by one.
   Clicking the flag cancels the entire preview at either length.
3. Use the same gate and click (652, 307) for an automatic waypoint. Click
   the gate again. Before the fix this reported `Rejected | Loop`. Expect
   one `Draft cancelled`, no temporary road, tip or grade markers, and
   the same flags and committed roads. A rapid repeat must leave the
   activity window closed. A later deliberate click selects the gate again.
4. Pause with **P** during the draft and click the gate. The preview
   disappears immediately. Resume with **P** to apply the single pending
   order at the selected speed. While paused, the replay stays unchanged.

### Evidence and limits

An isolated copy of the German Gold installation ran under DOSBox 0.74-3
on Xvfb. In Roman I at 640 × 480, I clicked the gate at (376, 268) after
choosing **Straße bauen**. The following observations apply to that start.

| Draft before the gate click | German Gold observation | Native result |
| --- | --- | --- |
| Empty | Opens the activity window with **Wegbau abbrechen** | Cancel and exit |
| One east step | Undo the step, remain in road mode | Cancel and exit |
| Two manual east steps | Exit and clear preview | Same |
| Four-step northeast waypoint | Exit and clear preview | Same |

The [Gold handlers](ARCHAEOLOGY.md#automatic-construction-on-terrain-s-high-dos-spot-checks)
explain the different outcomes. A direct reversal pops one edge.
Returning to a friendly flag through another edge stops the panel before
the transport layer rejects equal endpoints. A return across blocked
terrain or a waterway has no direct DOS observation here.

As requested, the native origin click always exits, including the first
two rows. This [deliberate difference](DEVIATIONS.md) also avoids running
a return search or consuming its random draws. Previously submitted
commands retain their stamps. A queued mouse destination that has yet
to enter replay is discarded on cancellation. Other flags still complete
valid roads and blocked destinations retain the preview. Rapid presses
on the same flag share a rolling one-third-second desktop guard. Gold's
timer threshold informs its duration. Matching the entire flag and
extending the guard on repeats are native input choices.

In RttR at `ae98f3f488e688a8d0826e9306087fd374a3c23e`, selecting
the current tip opens a window. A nonempty route's start maps to index 1
in `getIdInCurBuildRoad`. The `demolishRoad` branch rewinds the local
preview to the start, leaving mode exit to `GI_CancelRoadBuilding`.
This is secondary source evidence from
`libs/s25main/desktops/dskGameInterface.cpp:494–555,1030–1038,1087–1099,1344–1355`.

### Cancellation verification

The x86-64 Linux release at `target/release/settlers2-rs` is 3,611,744 bytes.
Its SHA-256 is `1f5808b7ae1e5216f251e3388d9ff7750ba9b0ad63e5956bdf7d7be9b85a82dc`.
The [verification commands](#reproduction) through the all-targets
pass succeeded. Formatting, strict Clippy and the release build passed.
The default run passed 130 tests with 41 opt-in. The installed release
suite and the all-targets rerun each passed 171 with none skipped.
The separate 100,000-tick linked-mills test passed with 20 native
snapshots, 1,104 staffed roads, 1,160 deliveries and no ware beyond the
2,400-tick stall threshold at the end.

* X11 release checks on Xvfb exercised the sandbox and Roman I. The
  original four-step reproduction now reports one cancellation and zero
  roads. At 8×, two rapid presses on the gate after two manual steps left
  the game paused at tick 553 with the normal hand and no draft visible.
  The pending cancellation ran at tick 554 on resume at 8×. Building a
  connection and cancelling another waypoint left both flags, the road
  and its working carrier intact. In Roman I, repeating the cancellation
  from the newly placed flag also preserved the two flags and one road.
* `cancellation_guard_is_local_to_one_flag_and_one_click_burst` checks
  the entire topology before and after cancelling zero, one and two steps.
  Injected host times check expiry and immediate selection of another flag.
* `origin_press_clears_empty_and_manual_drafts_even_while_paused` compares
  the complete paused frame with an idle game at the same tick, mouse,
  camera, 8× indicator and palette phase 3. It also checks the unchanged
  frozen checkpoint and equal post-resume state against the idle run.
* `distant_flag_and_waypoint_clicks_survive_replay_and_native_saves`
  exercises a rapid destination then origin before the next tick,
  normal automatic completion, and cancelling a later four-step draft
  via the cloth. Both settlement and campaign saves preserve the future
  cancellation and produce identical checkpoints on replay. The committed
  segment, origin ID and topology revision stay unchanged.
* `restored_orders_precede_land_and_water_drafts_at_all_rates` clicks
  the source after restoring an open coastal draft. All five rates give
  identical final saves within each road kind. Separate controls tests
  retain blocked steps, the non-origin tip menu and one-step reversal.

The project file list matched the preceding automatic-road build.
Changes were confined to five Rust files and six documentation files.
The cancellation pass added no assets, reference code or captures.
All 321 reconstructed source checksums matched the earlier manifest.

## Automatic road construction

Post-M009 verification on 2026-12-24. The earlier campaign build and its
measurements are preserved below. The follow-up executable is
`target/release/settlers2-rs` (3,614,160 bytes, x86-64 ELF), SHA-256
`21547cca34db098b9e75a96502618df8b803f5b0d79a66744827700a0b28fa9e`.

### Reproduce a connection

1. Run `./target/release/settlers2-rs --play --silent` with the German
   installation. On the initial MISS200 view, place a flag at (29, 40).
   Its base is at pixel (260, 397) on the 1024 × 768 desktop.
2. Select the centered HQ flag (33, 39), choose **Straße bauen**, then
   click the new flag. Expect two flags, one five-edge road, no open
   draft and a helper leaving the HQ for work. The baseline stopped at
   zero steps. Both the base and the opaque cloth now work.
3. Start another road at the gate and click (652, 307) once. A four-edge
   preview remains open. Follow a direction manually, undo on the back
   arrow, then cancel with Escape. The first road stays intact.
4. For `--campaign 1 --silent`, acknowledge the diary. The script puts
   the gate at (34, 40). The same destination flag is at pixel (232, 369)
   in this camera. The shortest road goes west five times.

Native X11 release checks on Xvfb exercised both starts. The sandbox
accepted a click on the cloth. Roman I constructed the link, recruited
a carrier and cancelled a separate four-step waypoint. The desktop
regression doubles presses on both targets before the tick. It compares
the resulting replay with a restored pending order, then runs a further
500 ticks after restoring the completed road. Both settlement and campaign
snapshots returned to their usual v1 and v2 envelopes. The new
[v3 envelope](NATIVE_SAVES.md#pending-road-command-extension-v3) applies
only while a future automatic construction command is stamped.

### Direct comparison with German Gold

An isolated copy of the installed German S2.EXE ran under DOSBox 0.74-3
on Xvfb with sound disabled. The executable checksum matched the installation.
In Roman I, placing a flag west of the gate, choosing **Straße bauen**
and clicking the flag once completed a road. Visible bends corresponded
to SW then four W, matching the native **sandbox** at seed 1234.
The native campaign entrance differs by a node from that sandbox.
These are visual observations. The DOS internal coordinates and RNG state
were not extracted.

A free click northeast of the gate left four steps and a back arrow in
both games. The bend differed among equal-length options. Native tie tests
verify the [Gold candidate order and draw count](ARCHAEOLOGY.md#automatic-construction-on-terrain-s-high-dos-spot-checks)
independently. Shared DOS presentation draws, mission setup and time spent
in the game can change the RNG phase. Exact choices across arbitrary DOS
sessions, invalid-click popups, split ordering and waterways remain unverified.

At native sprite scale, align the gate in the 640 × 480 DOS view at
(376, 268) with (512, 384) in the 1024 × 768 sandbox. All 631 sampled
opaque grade pixels agreed at that offset, comprising four flat green
markers of 118 pixels and one northeast yellow marker of 159. This
comparison excludes backgrounds and the rest of the scene. The installed
test exercises the seven signed grade slots, midpoint, target, tip,
reversal and blocked directions on all three landscape sets. Original
art and comparison captures stay outside the project.

### Checks and measurement

The commands in [Reproduction](#reproduction) through the all-targets
pass were rerun with the changes. Formatting and strict Clippy passed.
The default run passed 129 tests, with 40 opt-in. The release runs each
passed all 169, including installation and rendering checks. There were
no failures or skips in either release run.

The separate `S2_LARGE_SOAK=1` linked-mills run passed 100,000 ticks
with 20 save/load checks, 1,104 staffed roads, 1,213 peak workers, 46
completed sites, 109 exchanges and 1,160 deliveries. No ware exceeded
the 2,400-tick stall threshold at the end. These counts match the earlier
M009 run. This checks the existing economy on a prepared network.

The synthetic fixtures cover wrapping in both axes, steep but walkable
land, blocked and foreign nodes, a detour around a live segment, a valid
three-way split, a prohibited split, the 19-step click boundary, a manual
prefix, water-only interiors, undo, cancellation, seed ties and unchanged
state on failure. No installed data is needed for these fixtures.

For a headless measurement, create a 64 × 64 owned uniform meadow with
flags at (0, 0) and (d, 0), and begin a land draft at the origin. For each
of 500 fresh replays per distance, seed 1234, schedule `RoadTo` at tick 1,
sequence 0 and time only `Replay::step` in release mode. Verify the return
value outside the timed interval. Local observations include other host
activity. They establish no performance requirement.

| Distance | Result | Median | 95th percentile |
| --- | --- | ---: | ---: |
| 5 | Built | 0.214 ms | 0.402 ms |
| 19 | Built | 3.359 ms | 6.486 ms |
| 20 | Rejected | 3.468 ms | 4.722 ms |

The project audit covered 100 text files outside Git and build directories.
No bundled assets, exact reference files or matching four-line source
excerpts were detected. All 321 reconstructed files matched the previous
checksums. Only `DATA/RESOURCE.IDX` differed from the 03:35 installation
inventory, the same pre-existing 11:32 change noted in the
[save interface report](GOLD_SAVE_INTERFACE.md). No installation file
was modified during these checks. The disposable DOS copy was removed.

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
