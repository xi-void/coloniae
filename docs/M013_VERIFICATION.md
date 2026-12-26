# M013 · Vanilla fidelity, stability and refinement

**25 December 2026 · Native release candidate, campaign acceptance open.**
The [graphics and responsiveness review](#graphics-and-responsiveness)
covers [donkey cargo](M013_DONKEYS.md), [territorial stones](M013_BORDERS.md)
and [frame and input measurements](M013_PERFORMANCE.md).
The [scrolling and conquest follow-up](M013_SPIKES.md) isolates the
three ownership transfers and reports the repeated X270 measurements.
See [occupation and economic dispatch](M013_DISPATCH.md) for the Roman III
save, rapid construction comparison and release checks on 25 December.
See [statistics, Post and Free Play](#statistics-post-and-free-play),
[building information and warehouse management](#building-information-and-warehouse-management), [military occupation](#military-occupation-and-selection)
and [concurrent windows](#concurrent-windows) for the earlier passes.
The automatic upgrade and donkey cycle is playable. The [roadmap](MILESTONES.md#m013--vanilla-fidelity-stability-and-refinement)
also requires end-to-end interactive campaign runs. Opening every map,
exercising its triggers and continuing a saved simulation cover different
risks. None demonstrates that all objectives can be reached in normal play.

The base was M012 (`8c4f5b8`). The primary references were the supplied
Blue Byte reconstruction and German Gold 1.51. The original executable's
SHA-256 was `9af818e837b1b34db72fe2e055e54f111a5258465d347915835488ad73051392`.
The original installation, saved worlds and reference trees were read only.
DOSBox 0.74-3 ran a disposable copy under Xvfb at 50,000 cycles. Captures,
private save files, external artwork and SoundFonts remain outside this
repository. See [source evidence](ARCHAEOLOGY.md#traffic-and-carrier-service)
and [engineering deviations D62–D65](DEVIATIONS.md).

## Automatic upgrades and assistance

**Verified original rules.** A successful walking enlistment or an ordinary
carrier pickup on a staffed normal land segment adds one use. A reservation,
failed enlistment, direct exchange or full flag alone adds none. An
outstanding staffing order prevents aging. After figures, subtract one
from positive ordinary ages on frames 499, 999 and so on through 11,499.
The frame wraps at 11,520. Reaching 100 immediately improves the road and
ordinary flags. Water routes do not promote. A split inherits grade and
age. Removing the road retires its counter. Remaining flags keep their
appearance. See the [function trace](M012_ROAD_USAGE.md).

**Native implementation.** `src/roads/usage.rs` keeps age separate from
route load. `src/logistics/pack.rs` requests one real animal from a
reachable store on the 16-frame orders pass. It must leave the store,
reach the road, claim a ware and walk it to the other end. The human
carrier remains assigned. The two workers share capacity and reservation
rules. Splitting a road cannot duplicate its donkey. A missing animal or
busy departure leaves an outstanding need. Native road ID order and
split recovery can differ from Gold's ranked requests. Exact latency
under simultaneous competing requests is open. In a German DOS session
on *Der Fladen*, freight was visible on pack animals on busy roads.
The image alone cannot identify the promotion tick.

### Reproduce a normal-stock road

1. Set `S2_DATA` as in [Verify](../README.md#verify) and launch
   `target/release/settlers2-rs --play --map DATA/MAPS3/AKARTE07.WLD`.
   Use normal stock, HQ (12,51) and entrance (13,52).
2. Build two steps east from the entrance and finish with a flag.
   Build **Lagerhaus** at (14,51). Wait until the store can accept goods.
3. Set the HQ goods page to export. Leave the receiving store open.
   Use **V** to accelerate and **P** to pause for inspection. Watch the
   surface, flags, human carrier, donkey stock and animal's moving cargo.
   A manual run depends on command timing.
4. For fixed timings, run the following installed regression. The test
   gives the construction commands on tick 1 and exports on tick 6,000
   with seed 1234. It does not set age or add animals.

```sh
cargo test --release --locked --test installation akarte07_ordinary_store -- --ignored
```

| Native observation | Tick |
|---|---:|
| Age 99, checkpoint before promotion | 20,455 |
| Improved road, surface value 2 | 20,683 |
| Donkey carrying a ware in motion, stock down from eight to seven | 20,710 |
| Restored and uninterrupted checkpoints equal | 21,000 |

**Automated interruption checks.** The longer six-step export case in
`src/logistics/tests/buildings/management.rs` uses synthetic stock. It
promoted at 48,400, had moving pack freight at 48,439 and finished all
236 deliveries at 54,366. It checks simultaneous loads, one pack debit,
split while carrying, removal, return and conservation. The dispatch,
recovery, economy and road tests cover a busy exit, exhausted animal
stock, eight occupied slots, travel interruption, lost approaches,
L01 idle and loaded recovery, a full-flag exchange, a wrapped split,
counter decay and water exclusion. Workers with no reachable route can
still be legitimately isolated. The original L01 report had no save
to distinguish that case from a failed return on a usable route.

**Native X11 check.** On the release executable under Xvfb with temporary
profile directories, open a checkpoint from the ordinary export test at
20,455. Press **V** four times, cross promotion at 16×, pause and save.
Reopening the slot restored tick 20,890. In another run open the moving
load at 20,710, pause and save at 20,712. A separate headless continuation
from 20,455 matched both native saves by full checkpoint. Worker 145
held ware 136 at 20,712 with 135 deliveries and had no load at 20,890
with 139 deliveries. Inspection showed the changed road and flag plus
human and pack traffic. Capture timing varies with the host.

## Campaigns and persistence

For the subsequent M013 schedule, see the [new Roman I plan and native
timings](M013_DISPATCH.md#installation-regressions-and-economic-trade-offs).
The measurements below describe the earlier build.

**Roman I through normal commands.** Run the regression below. It uses
the installed mission, normal reserves, seed 1234 and no injected land,
stock, discoveries, finished buildings or event counters. It founds a
woodcutter, quarry and sawmill, waits for permission to build a forester,
then establishes seven staffed barracks on the route north and west.
Each entrance connects via the normal automatic road command.
Diary entries 0, 2, 4, 6 and 30 appear. Ownership reaches (14,8).
Victory occurs at tick 49,593 with successor mask 2. A continuation
restored at 22,000 with pending construction and one restored at 49,560
match live orders, periodic checkpoints and the final outcome.

```sh
cargo test --release --locked --test installation roman_one_reaches -- --ignored
```

A separate route through two extra posts exhausted available privates
while one was reserved. The successful shorter route required no reserve
change. For the interactive check, start the native release with a
private save from the shorter route at 49,560. Acknowledge the diary
and victory. The client reported 12 flags, 11 roads and mask 2. The
temporary profile stored selection mask 3 and completion mask 1.
Restarting with `--campaign continue` opened MISS201. Only the closing
sequence used the live client. The earlier orders were headless.

**Placement and compatibility.** Comparing the Roman I tent against DOS
revealed a one-node error. [Gold's map-first placement](ARCHAEOLOGY.md#roman-campaign-starts)
changes five HQs across I, IV, VI and IX. The scripted fallback is
necessary in VII. The roster regression rebuilds both initial layouts
on a fresh map, restores and advances each pair by 50 ticks. Previous
native settlements keep their original coordinates. The MISS200 road
click regression now expects southwest followed by four west steps to
(29,40) from the same gate in both new sessions. No route preference
changed.

**Scope of campaign coverage.** The installed tests resume all ten Roman
and nine World sessions at tick 481 and compare through tick 540 across
decay. Check orders, final checkpoints and bytes. Separate tests exercise
Roman trigger graphs and World survival, defeat and successor masks
with test-controlled conditions. They do not prove a full playthrough.
The [v6 envelope](NATIVE_SAVES.md#traffic-and-wildlife-v6) retains
traffic, ship and actor continuity using the existing atomic writer.
The old fingerprint remains readable for v1–v5. New movement consumes
gameplay RNG and therefore can change later outcomes relative to M012.

**Military and resources.** Tests cover interrupted rival reinforcement,
return of the same rank, the final ship travel countdown and disembarkation,
and two players competing for the last unit of a deposit. The shared
sparse resource delta prevents duplicating fish or ore. Earlier withdrawals
are combined on import and exhausted amounts stay at zero. Legacy goods
already delivered remain in the economy.

## Visual evidence

**DOS comparison.** German Roman I at 640 × 480 and native X11 at
1024 × 768 both use a 600 × 440 diary. Compare at (20,20) and (212,164)
respectively, without scaling. Count a pixel as different if any RGB
channel differs by more than four. After correcting fixed-cell sharp S
spacing and the three empty rows between text and hint, 292 of 264,000
pixels differed, concentrated at the panel edges and title. The cursor
was outside the panel. Local crop coordinates are relative to its top left.

| Region | x, y, width, height | Differing pixels |
|---|---|---:|
| Story | 21, 30, 430, 200 | 0 |
| Objective | 20, 280, 400, 28 | 0 |
| Portrait | 452, 180, 136, 250 | 0 |
| Lower control | 246, 380, 110, 40 | 2 |

The post-diary tent, tree and rock now agree on one viewport translation
of (+136,+116). For example, 3,390 of 3,999 pixels matched at that
tolerance in the tent crop (280,206,93,43). This is a placement check.
Viewport centering, visible border markers, fog edges, lighting and
moving sprites still prevent a whole-frame match. The installation
regression checks the new HQ and gate, two native frame hashes, a
blank gap, 1,480 bright pixels in the hint region and unchanged simulation
state across repeated draws.

**G01 and G02.** In the installed AKARTE07 economy plan, use seed 1234,
palette step zero and the normal 1024 × 768 renderer. Center each
building and compare x 483–557, y 274–363 inclusive on successive ticks.
The mill (15,51) showed eight distinct crops at 6,573–6,580 and repeated
the first at 6,581. The batch ended with flour at 6,813. The bakery
(14,54) showed eight distinct crops at 7,293–7,300, repeated at 7,301
and returned to idle with bread at 7,533. The installed
`national_production_phases_shadows_and_transport_art` check covers
three terrain sets, four national lists, paired sails and shadows,
working and idle smoke, cargo and ship art. The Roman bakery and armory
use the installed smoke anchors. The metalworks has no smoke flag.
The armory check uses isolated production phases. Matched DOS production
sessions and equal phase offsets remain unverified.

**W01.** Actor 0, species 2 in Roman I started at (28,37). The logical
step destination changed to (29,38) at tick 1, (28,39) at 20,
(29,40) at 49 and (28,41) at 69. Rendering uses remaining movement.
A separate regression tracks one actor over 1,100 ticks including rest
and save/load. Hunter and duck tests distinguish claimed prey and water
movement. Check exact rest cadence, hunter attachment and roaming against
DOS. Opponent hunts still lack a single shared moving population.

## Release verification

Debian x86_64, ThinkPad X270, i5-6300U, 16 GB RAM. Release executable
`target/release/settlers2-rs`, SHA-256
`e6609e64b7bb189335ca58904dc82f4b40ee2edb3ba79c5cfcb5188ef8e594c4`.
Use the external German installation and SC-55 bank as in the
[installation instructions](../README.md#verify).

| Command | Result |
|---|---|
| `cargo fmt --check` | Pass |
| `cargo clippy --all-targets --locked -- -D warnings` | Pass |
| `cargo test --locked` | 191 passed, 61 opt-in |
| `cargo build --release --locked` | Pass |
| `cargo test --release --locked` | 191 passed, 61 opt-in |
| `cargo test --release --locked -- --include-ignored --nocapture` | 252 passed, none skipped |
| `cargo test --release --all-targets --locked -- --include-ignored --nocapture` | 190 library, 38 executable, 23 installation, one routing. All passed, including external FluidSynth checks. |

**Release smoke.** Launch with `--silent` in isolated Xvfb profiles.
Open each `--campaign 1` through 10 and `--world-campaign 1` through 9,
use **V**, **Enter** and **Escape**, and open `--economy`. All 19
sessions advanced and exited. In Roman II save at tick 37 paused at
4×, then restart via `--load`. Tick 37 restored at the startup rate
of 1×. Load an M012 v5 settlement at tick 94 and save at 100. The
new v6 reopened at 100. The separate promotion and victory runs above
used the same binary. Xvfb verifies client events and native drawing.
It does not measure the physical panel, GPU or audio output.

**Reproducible measurements.** Run the [README examples and soaks](../README.md#verify)
in release mode. For the extended campaign sweep also run
`S2_SESSION_TICKS=5000 cargo run --release --locked --example campaign`.
All examples completed. These samples include other host activity.
The long economy and grid runs preceded the final Roman start correction.
They use standalone worlds. The campaign sweep was repeated afterward.

| Scenario | Results |
|---|---|
| Baseline, routing, replay, viewport, delivery and timber | All ran. Board delivery tick 253, newly sawn board returned at 3,360. |
| Clustered timber cancellation | 10 buildings finished, 39 boards stored. |
| AKARTE07 economy, 50,000 ticks | 12 buildings finished, 838 deliveries, 26 tools returned, zero final stalls at 2,400 ticks. Tick p50/p95/p99 2,493 / 17,867 / 65,490 ns. VmHWM 5,364 KiB. |
| Congestion, 100,000 ticks | Matched continuation, freight drained and specialists recovered. |
| Linked mills, 100,000 ticks | 576 flags, 1,104 staffed roads, 46 of 100 sites finished, peak 1,212 workers. 104 exchanges, 1,170 deliveries including 209 in the last 10,000 ticks. 424 flour stored, 21 queued at end, zero final stalls at 2,400 ticks. |
| Linked mills measurements | Tick p50/p95/p99 439,538 / 1,684,268 / 3,273,347 ns. 128 route queries, 61,166 expansions, p50/p95/p99 1,003,396 / 1,659,164 / 7,922,263 ns. VmHWM 13,188 KiB. Twenty snapshots, last 386,792 bytes in 12,988 µs. |
| All campaigns at 160 and 5,000 ticks | 19 running, zero rejected starts. No claim of victory from these checks. |
| Roman II, 100,000 ticks | Opponent with 28 sites ready and 51 active workers. Tick p50/p95 16,414 / 93,361 ns. |

**Provenance.** Reviewed the changed paths and new Rust modules. The tree
outside Git and build output contains only project text, manifests and
lockfile. Checked for credentials, embedded payloads, exact file matches
and normalized four-line source matches against the reconstruction,
installation, s25client and libsiedler2. The numeric sequences flagged
for review were existing asset index references and a synthetic XMI
parser test. No proprietary assets, local saves, screenshots, SoundFont
or reference sources were added. These checks do not establish publishing
rights. Keep the existing provenance review and publication restrictions.

## Post-display corrections

**24 December 2026 · Follow-up to the earlier candidate.**
The following measurements supersede its executable and test counts for
this worktree. The older checks above remain historical. See the
[original handlers and data](ARCHAEOLOGY.md#fortress-occupation-destruction-and-stop-indicators),
[known issues](KNOWN_ISSUES.md#post-display-playtesting) and departures
D55, D66 and D67.

### L03 · Occupation

The private copy of slot 4 opens Roman II at tick 24,570 with twelve
reinforcements and two reserve soldiers at each of (18,57) and (25,79).
The pre-change renderer drew a walking animation at the destination for
the entire 16-tick step. It also kept one figure per destination. Slot 4
shows the first defect. An independent two-direction fixture shows the
second. Neither requires changing dispatch or entrance cadence.

* Follow the westbound reinforcement from (20,58) to (19,58). At
  24,571–24,586 its residual distance goes from 240 to zero in steps
  of 16. The horizontal offset falls from 52 to zero across 16 rendered
  positions, with 3- or 4-pixel steps including departure. The shadow
  uses the same pose. The last step into a garrison uses its door anchor.
* The isolated and simultaneous trips have identical step histories.
  The private test compares composed images at common ticks at 1×,
  2× and 4× and reloads at 24,579. At 24,731 no reinforcements remain
  and both posts have eight reserve soldiers. Checkpoints agree after
  192 ticks. The old and corrected release libraries produced identical
  encoded saves at offsets 0, 1, 7, 9, 16, 17, 161, 256 and 700 from
  the untouched starting snapshot.
* Native X11 under a private Xvfb desktop used `--resolution 854x480`
  with `--fullscreen --scaling sharp` on 1920 × 1080. Each run reloaded
  the same copy, panned east to (22,78) and paused after the sample.
  The three short samples measured 8.03, 15.99 and 31.93 ticks per
  second with zero reported debt. Separate integer runs at 854 × 480
  and 1708 × 960 and the three paused 1080p samples all passed
  pixel-replication checks. One live X11 read during a panel change had
  inconsistent neighboring pixels. The mismatch did not recur on a
  stationary frame. An initial 1× check assumed 16:9 instead of 854:480
  and was repeated with exact source dimensions.
* These are functional checks under load. Fractional scaling can still
  vary the width of physical columns. The jump existed before scaling.
  There is no new smooth-between-ticks mode. No DOS-equivalent copy of
  the private native save exists. Exact DOS dispatch spacing and overlap
  priority in a crowd remain unverified.

Reproduce with a private copy whose digest matches [L03](KNOWN_ISSUES.md#l03-fortress-occupation).
The optional test reads only the path provided. It prints a skip reason
and returns when the private fixture is unavailable.

```sh
export S2_DATA="$HOME/Games/siedler2"
export S2_SOLDIER_SAVE="/path/to/private/copy.s2rs"
cargo test --release --locked --lib fortress_occupation_matches -- --ignored --nocapture
XDG_STATE_HOME="$(mktemp -d)" target/release/settlers2-rs --silent \
  --load "$S2_SOLDIER_SAVE" --resolution 854x480 --fullscreen --scaling sharp
```

### B01 · Destruction

In a fresh replay of that copy, disable and re-enable coin delivery on the
Wachstube at (20,77), then issue demolition on tick 24,573 with the flag
retained. The first visit is tick 24,654. The object passes through zero
fire time at 25,678, ashes at 25,934, zero ash time at 26,446 and
clearance at 26,702. The site goes from unavailable to small. Saves
captured during fire, each ash stage and after clearance reloaded to
equal checkpoints. An independent fullscreen mouse run confirmed
ignition via the building panel and demolition prompt. Separate fullscreen
loads confirmed the ash and cleared views.

A second run removed all six garrisons of the copied native settlement
in one tick. The two northern sites lost live visibility. Their fire
clocks still progressed with no audible cues submitted for hidden
nodes. The other four remained visible. All six survived encoded
round trips during burning, at +1,650 ticks in ashes and at +2,140
ticks after clearance.

**DOS comparison.** Under DOSBox at 50,000 cycles, demolish the
Fischerhütte in the installed German chapter II save using a disposable
copy. The original shows fire and a dark smoke plume while retaining
the road and the entrance flag. For one matched small-fire phase,
compare the 1,404 opaque flame pixels at DOS (208,311) and native
(427,240). Exactly 1,399 RGB values match. The five differences lie
under the animated blue flag at relative x = 30 or 32. On the ash frame
with the building helper enabled, 1,079 of 1,084 opaque pixels match.
The five differences are again in the blue flag overlap. The original
shows no construction marker on the ash tile. The yellow hut marker
returned on the first sampled frame without ashes. The same entrance
flag and road remained in place. The comparison does not measure the
smoke tint over different terrain.

The DOSBox run sampled fire at 261 seconds after confirmation, ashes
at 262 through 323 seconds and the restored marker at 324 seconds.
These are elapsed host times under load. A single `V` press about 249
seconds in switched Gold from speed 1 to 2 (`game/desktop.cpp:710–715`).
This run establishes the visible sequence and ordinary site release.
The native tick assertions above use the reconstructed row countdown.

The regular suite covers both first-visit extremes, the building helper,
failed early placement, rebuilding at the original gate, unfinished
sites, evacuation, physical loads and lost stock. The capture fixture
keeps the occupied guardhouse and burns a lost woodcutter on both sides
of the frontier. Site logic and effect playback are independent. In
fog the renderer gates the active effect and its sound on current sight.
The installed-art tests check both sizes, all eight phase pairs, three
terrain sets, ash art and one sound request per loop. An off-screen or
skipped animation phase can remain silent.

### G03 · Stopped deliveries

In German Gold 1.51 under DOSBox 0.74-3, load the installed chapter II
save from a disposable copy. The coin button in the Festung panel adds
and removes a sign on the right tower. The Roman national anchor is
(+20, −39) before the hotspot adjustment. With the DOS building base at
(544,77) and the native base at (427,240), all 60 opaque sign pixels
match exactly. The same 60 positions also match after re-enabling.
The comparison masks transparency and excludes changing flags and units.

The installation test independently composites the installed sign onto
the enabled frame. It verifies the whole result, both switch directions
and restored frames for barracks, guardhouse, watchtower, fortress and
stopped woodcutting. Separate tests check the actual order gate for all
four military types. The fullscreen Wachstube interaction was checked in
both directions with a closed panel. Existing sourced cargo is preserved.
The audit found the same missing marker for ordinary production. No
additional labels or replacement indicators were added.

### Verification of the corrected build

The native executable is `target/release/settlers2-rs`, SHA-256
`e19256d0d1ea8a1b3738f777c001cb6336241cf7e688b72ecadc0ac661d9006a`.
The original private slot and reference trees were excluded from the project.
The tests used the installed German data, an external SC-55 bank, the
temporary soldier fixture and isolated application state.

| Command | Result |
| --- | --- |
| `cargo fmt --check` | Passed |
| `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 202 passed, 69 opt-in |
| `cargo test --release --locked` | 202 passed, 69 opt-in after restarting an interrupted compile |
| `cargo test --release --locked -- --include-ignored --nocapture` | 271 passed, zero skipped |
| `cargo test --release --all-targets --locked -- --include-ignored --nocapture` | 200 library, 44 executable, 26 installation, one routing, all passed |
| `cargo build --release --locked` | Passed |

The [README checks](../README.md#verify) exercise the release examples.
The 5,000-tick sweep finished on each of the 19 maps without rejected
orders. Roman II ran for 100,000 ticks with 28 ready AI buildings,
51 workers, zero rejected orders, 18.819 µs median and 127.729 µs p95
per tick. These measurements describe a loaded host and set no performance target.

The extended congestion, sustained export, clustered cancellation and
linked mill checks passed. The large mill scenario reached 100,000
ticks with 576 flags, 1,104 staffed roads, 46 completed sites out of
100, peak population of 1,212 workers, 1,170 deliveries and 424 flour
stored. Its 2,400-tick stall counter was zero at the end.
The fire effect regression mixed the installed sound into a nonzero
buffer and checked duplicate suppression. Fullscreen checks ran muted.
No claim of a listening comparison or physical-panel frame pacing is made.

A read-only check covered 148 project files outside Git metadata,
ignored machine configuration and build output. It checked file types,
credential patterns, embedded data, exact reference-file matches and
normalized four-line source excerpts against the installation and
four reference trees. The long literal runs were existing sprite and
text selectors and a synthetic parser test. No proprietary resource,
saved world, SoundFont or reference file was included. Licensing review
remains required before public distribution.

## Concurrent windows

**24 December 2026 · U01.** The previous release candidate reproduced
the disappearing Festung with the private L03 copy on a 1920 × 1080 X11
desktop, using 854 × 480 logical pixels and sharp scaling. Before the
correction, opening Hauptauswahl and selecting Militär left only the
settings windows. [Gold](ARCHAEOLOGY.md#desktop-and-window-management)
kept all three windows open in an isolated German chapter II DOSBox run.

### Root cause and correction

`Interface` held one `Option<Menu>` for all map targets. Opening a second
inspection replaced the first. Settings shortcuts, mouse presses on
settings and an unrelated keyboard fallback could discard the inspection.
A help special case changed the paint order of the entire settings stack.
The settings hit test could also recognize the toolbar below a window.

[The desktop](ARCHITECTURE.md#concurrent-windows) now interleaves both
window types in one stack. Terrain actions remain transient. Inspections
refresh independently and retain their own controls, pages, positions
and fold states. Settings do not own building lifetime. No change was
needed to the grab, coordinate transform or release logic in
`src/pointer.rs`. The host dispatches an exposed map gesture only after
the desktop has declined it. The campaign supplies a read-only capture
query because a captured post can still exist in its original economy.

### Player workflow and X11 observations

Use the private copy and launch command in [L03](#l03--occupation).
Start with a fresh, disposable state directory. Keep test saves and
captures outside the checkout. The native runs used Xvfb with real X11
events and the installed fonts, artwork and pointers. They ran muted.

1. Pause and pan east to the fortress at (25,79). Open Festung and
   drag its title left. Click the second toolbar button and choose
   Militär, the center of the third row. Move it right. Close
   Hauptauswahl with M. The fortress stayed at its chosen position.
2. Resume. At tick 24,835 the first fullscreen run had nine soldiers.
   Press the decrease button in the fifth row twice while playing.
   The game accepted both orders. At tick 25,221 the panel showed
   seven soldiers and the setting had fallen from 100 to 80 percent.
   Neither window had to be reopened.
3. Overlap the two windows. Press each exposed title in turn. The
   foreground and visible controls followed each selection. A right
   click on Festung left Militär functional. Rolling it up and down
   affected only that panel. Opening Festung with Militär already open
   and dismissing Militär also worked.
4. Return the camera home. Open the HQ and Verteilung alongside
   Festung. Switch from fullscreen to an 854 × 480 window, resize to
   1200 × 800 and return to 1920 × 1080 fullscreen. The three inspected
   window regions had zero pixel differences between the two fullscreen
   samples. The animated map outside those regions changed.
5. Save at 25,221 with the three panels open and restore the slot.
   The loaded simulation remained paused with a fresh desktop. Open
   the HQ and the Wachstube at (20,77). Ask to demolish the latter.
   M and a right press on the background HQ left the question in front.
   Resume and confirm. The HQ stayed open while the post burned. A
   second save and reload at 25,233 restored the fire.

### Automated coverage

* `settings::hit_order_folding_and_confirmation_are_local_to_each_desktop`
  exercises all six logical sizes without installation files.
* `interface::concurrency::independent_inspections_and_controls_at_all_resolutions`
  uses a live HQ and a construction site, rapid reselection, edge
  clamping, roll restoration, overlapping controls and cancellation.
  A covered distribution control produces no order until the site is
  closed. A held press released over another pane produces no order.
  The same test checks file, quit and demolition dialogs.
* `fortress_updates_under_military_settings_and_drops_invalid_capture`
  compares a mouse-issued order with the same stamped headless command,
  compares soldier-row pixels and ranks after actual departures and
  invalidates a second building during a held demolition press.
  It requires the private `S2_SOLDIER_SAVE` copy. The resulting save
  restores to the same checkpoint with an empty desktop.
* The existing building catalogue test now covers the inspection with
  Verteilung, closes it and checks the restored frame, including stores
  and production buildings. The territorial capture test checks loss
  of control while the captured building record remains. The exact
  wartime capture sequence was not replayed interactively.

### Resolution and build checks

The reverse-order X11 sweep used F4 to open Verteilung on the right,
then opened the HQ and dragged it left. Right-clicking Verteilung left
the HQ visible and usable. For each paused fullscreen sample a readback
checked the viewport and each set of repeated physical pixels against
the logical sampling boundaries.

| Logical pixels | Physical viewport on a 1920 × 1080 desktop | Result |
| --- | --- | --- |
| 640 × 480, 800 × 600, 1024 × 768 | 1440 × 1080, 240 pixels on each side | Zero replication errors, black side bars |
| 854 × 480 and 1280 × 720 | 1920 × 1080 sharp | Zero replication errors |
| 960 × 540 | 1920 × 1080 integer | Exact 2 × 2 blocks |

The final release repeated the six-mode sweep with the HQ folded before
dismissing Verteilung. Each title remained accessible. A separate
854 × 480 fullscreen X11 run at 1:1 repeated the fortress interaction,
including both occupation changes, right-click dismissal of Militär and
restoration of Festung by selecting the building. At tick 25,534 the
captured frame showed seven soldiers. The requested screenshot is
delivered separately from the source tree. No physical panel latency
or audible cue comparison was performed.

### Verification of concurrent windows

The executable is `target/release/settlers2-rs`, SHA-256
`78f1839ce08841f00eb040c1e783188ad1aecaeb34757cbf563273cef6d64209`.
Repeat with the [local installation variables](../README.md#verify)
and the read-only L03 copy in `S2_SOLDIER_SAVE`. The two private
fortress tests report a skip reason if that variable is absent.

| Command | Result |
| --- | --- |
| `cargo fmt --check` | Passed |
| `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 203 passed, 71 opt-in |
| `cargo test --locked --all-targets -- --include-ignored --nocapture` | 274 passed, zero ignored |
| `cargo build --release --locked` | Passed |
| `cargo test --release --locked -- --include-ignored --nocapture` | 274 passed, zero ignored |
| `cargo test --release --locked --all-targets -- --include-ignored --nocapture` | 203 library, 44 executable, 26 installation, one routing, all passed |

The first combined release session ended with signal 15 during the
installation tests. Both full release invocations above subsequently ran
to completion. No fixture or test was dropped. The native release was
rebuilt and its checksum matched the binary exercised at 854 × 480.

The [headless examples](../README.md#verify) were run under host load.
The clock and MISS200 replay each processed 1,163,520 ticks. The replay
applied 3,490,560 commands with a median batch mean of 1,420.51 ns per
tick. The routing example exercised 256 walk and 256 freight queries on
2,304 flags and 4,464 roads. These measurements set no performance target.

The project review covered 149 files excluding build output, machine
configuration and Git metadata. No game files, reference sources, saves,
SoundFonts, captures or credentials were found in the candidate files.
The original slot 4 digest still matched L03. The screenshot belongs
outside the repository and release binary.


## Military occupation and selection

**24 December 2026 · L04 and U02.** In the marked Roman fortress
scenario the second slider is at minimum, the fifth is at 70%, two of
the six troops are generals and coins are stopped. One minus releases a
general. A second releases the other general, including the original
resident. The red sign stays up and both windows remain interactive.
The [Gold findings](ARCHAEOLOGY.md#garrison-management-and-map-selection)
and [decisions D69 and D70](DEVIATIONS.md) separate original mechanics
from the requested presentation and response time.

### What changed

* The old window drew the resident followed by arrival order. The new
  `Logistics::stationed` counts the workplace soldier and arrived ranks
  together. `Desk::soldier_row` draws those counts from general down
  at the original 22-pixel stride. Sorting cannot mutate a roster.
  The source visits lower ranks first. DOSBox confirmed grouping of six
  privates and then five, without a mixed-rank sample.
* The old adjustment only selected among extras. `Posts::select` and
  `take` let any eligible stationed soldier leave. Below 50 defensive
  strength, release the strongest. From 50, release the weakest. Apply
  the opposite preference to reinforcements and defense. A resident
  leaving for home retains their worker ID. Another existing occupant
  takes the workplace. Equal-rank ties use an unnumbered extra first.
  This preserves the version 6 representation of ranks inside buildings.
* The old 32-frame interval came from Gold. Stopping after one successful
  adjustment per player did not. The previous post could consume the
  entire opportunity. Reconcile changed bands once from final settings
  on the command tick and retain the background pass for retries.
  Count arrivals in progress by destination. Check the return path and
  rank policy before release. Earlier code entered field recovery without
  first proving a road home. Normal road and doorway movement now starts
  at the fortress. No stock credit until arrival.
* The map previously used the latest context for shape 20. `markers` now
  asks specifically for an activity window. Inspections do not select a
  node. Road endpoints, hover and helper paths, prospecting signs,
  military art and the independent coin stop sign retain their renderers.
  The DOSBox comparison showed the yellow mark during a terrain action
  and a clear entrance during inspection.

### Controlled before and after

A disposable copy of the L03 save, Roman II `MISS201.WLD`, was continued
in the concurrent-window build using only management commands. Starting
at 24,570, reduce inland at 24,771, 24,872 and 24,973. Reduce defensive
strength at 25,081, 25,083, 25,085 and 25,087, then stop coins for
(25,79) at 31,499. At 31,501 raise inland once. Raise strength four
times starting at 31,601 spaced ten ticks apart. Reduce inland once at
32,451 and lower strength four times starting at 32,951 with the same
spacing. Resume the resulting tick 33,500 version 6 checkpoint on both
binaries. No personal save or derivative is distributed. The synthetic
fixtures below need no local save.

The input boundary is when the host can enqueue the minus. Times are
simulation ticks. Selection, commitment and the new count are synchronous
within adjustment. The window column measures the first state available
to draw. X11 captures confirm the result separately from these timings.

| Event at (25,79) | Previous | Corrected |
| --- | ---: | ---: |
| Input queued | 33,500 | 33,500 |
| Command applied, 70% → 60% | 33,501 | 33,501 |
| Target recomputed for this fortress | 33,563 | 33,501 |
| General chosen and departure ordered | 33,563 | 33,501 |
| Window can show five | 33,563 | 33,501 |
| First move from fortress towards flag | 33,564 | 33,501 |
| First step finished at flag | 33,582 | 33,519 |
| General credited to HQ (14,77) | 33,864 | 33,800 |
| Reverse command applied, 60% → 70% | 34,341 | 34,341 |
| Sixth soldier back inside the inspected post | 34,651 | 34,619 |

The other fortress at (18,57) consumed the previous review at 33,531.
The inspected fortress took **63 ticks before and one tick now** to
publish the new count. At 8 Hz the difference is 7.75 simulated seconds.
First movement to stock took 300 and 299 ticks respectively. Both first
steps took 18 ticks on this slope. Travel speed was unchanged. These
measurements do not include host event polling or physical scanout.

In a separate two-press continuation at 33,501 and 33,525, the selected
fortress sent general 452 and then resident 428. An officer already
inside filled the job. At 50% the four lower ranks remained. Both
affected fortresses together returned four generals to the HQ by 34,160.
There were no inbound replacements during this reduction. The isolated
two-click test also restores between presses and during withdrawal.

The live slot had advanced before this pass. A separate read-only copy
at 25,429 showed a full fortress at (18,57) with general 392 as its
only top rank and its workplace occupant. One inland minus from 100%
sent that same worker out at 25,430. The other eight stayed. Coins were
enabled, so subsequent promotions could produce another general on
site. The returning general entered HQ stock at 26,044. This independent
case uses neither the prepared six-soldier state nor a rewritten slot.

### Settlement response cost

Run `cargo test --release --locked --lib simultaneous_fortress_response -- --nocapture`.
Two lines of real six-step land roads connect full fortresses to a
common HQ on synthetic meadow. Reduce interior from 100% to 90% on
tick 1. Each post must release one general. First and last refer to
the tick of withdrawal. Costs are in microseconds on the ThinkPad
X270, i5-6300U. Each cell reports the median of five sequential release
runs, each taking 31 samples of the complete command tick. Fixture
preparation and scheduling are outside the timer.

| Posts | Old first–last | New first–last | Old median / p95 (µs) | New median / p95 (µs) |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 27–27 | 1–1 | 0.379 / 1.129 | 1.037 / 2.385 |
| 2 | 27–59 | 1–1 | 0.404 / 0.495 | 2.970 / 4.491 |
| 10 | 27–315 | 1–1 | 0.991 / 2.256 | 14.162 / 31.957 |
| 30 | 27–955 | 1–1 | 1.804 / 3.863 | 149.756 / 232.945 |
| 40 | 27–1,275 | 1–1 | 1.569 / 4.229 | 211.867 / 340.456 |

The earlier command tick only changed the setting. The new one includes
classification, store searches and physical departures for all affected
posts. At 40 posts the median was 0.212 ms of a 125 ms logical interval.
These are measurements of one topology. Routes lengthen as the fixture
grows. Do not extrapolate to contested supply, distant islands or larger
campaigns. The extra work occurs on a changed command or regular
review. No new full-map or every-tick garrison scan is required.

### Interaction and persistence checks

* In a private 1920 × 1080 X11 session, run the release with
  `--silent --fullscreen --resolution 854x480 --scaling sharp` and the
  disposable checkpoint. Position Festung on the left and Militär on
  the right. Leave the pointer in the settings window after a single
  fifth-row minus. Verify six → five, the general on the exit and
  then on the road, and the remaining general at the left. Reverse with
  plus and wait for six. Repeat at maximum strength. The private leaves
  first there, both generals stay. Raise each panel and right-click
  Militär. Festung remains open. A separate live run of two minuses
  recorded six → five → four at minimum strength.
* Xvfb with scripted X11 pointer and keyboard events exercised the native
  executable. The same one-press test passed in 640 × 480 sharp (1440 ×
  1080 active, 240-pixel side bars), 854 × 480 sharp (full width) and
  960 × 540 integer (2 × 2 pixels). The physical framebuffer check found
  zero replication or bar mismatches in each mode. This verifies the
  X11 surface. Physical monitor refresh and hand-operated feel remain
  separate checks. The silent clips show departures, with HQ arrival
  measured in the tick trace. Captures are external to the repository.
* `src/logistics/tests/buildings/occupation.rs` checks defensive settings
  0, 25, 50, 75 and 100. It covers the four capacities at every inland
  step, an isolated highest resident, two consecutive clicks, opposing
  same-tick changes, inbound soldiers, blocked storage, a severed and
  restored road and ten fortresses competing for one HQ exit. Compare
  checkpoints from scheduled inputs, resumed runs and independent
  replays. Save boundaries include a pending change, physical returns,
  an inbound march and simultaneous withdrawals.
* Army tests check wrapped distances and continents, promotion, field
  and door defense, reserve protection and casualties. Installed tests
  compare the rank icons, the action marker and ordinary inspections.
  Rendering with only the old marker condition in a scratch build
  reproduced the previous inspection and HQ frame hashes. Updated
  those fixtures after isolating the affected pixels. Overlap, folding,
  capture invalidation, modal input and all four coin switches remain
  covered by the [window tests](#concurrent-windows) and G03.
* The native format remains version 6. Identical new-build runs agree.
  New decisions after an old checkpoint can diverge from an old binary.
  Gold's separate soldier order cycle, exact contested door timing,
  mixed-rank DOS visuals and economic takeover on capture remain open.
  Version 6 cannot identify individual rank-only extras through all
  field journeys. A captured building invalidates the old inspection.

### Build and regression results

The prior concurrent-window executable had SHA-256
`78f1839ce08841f00eb040c1e783188ad1aecaeb34757cbf563273cef6d64209`.
The updated `target/release/settlers2-rs` has SHA-256
`b32ca7d410526731d419e58b08fd10f01824810804c538ddeeb53eee7cf310fb`.
The X11 runs and final release used identical binaries. German game
data, a local SoundFont and an isolated copy of the slot 4 fixture
were supplied externally for the [installation tests](../README.md#verify).

| Check | Result |
| --- | --- |
| `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 212 passed, 73 opt-in |
| `cargo test --locked --all-targets -- --include-ignored --nocapture`, repeated with `--release` | 285 passed in each profile, zero failed or ignored (214 library, 44 application, 26 installation, one additional integration test) |
| `cargo test --release --locked -- --include-ignored --nocapture` | 285 passed, doc tests clean |
| `cargo build --release --locked` and native X11 smoke tests | Passed |
| Clustered timber cancellation and demand | Ten sites built, 39 fresh boards returned |
| Large congestion run | 100,000 ticks with a restored twin, freight drained, specialists recovered |
| Large linked mills | 100,000 ticks, 100 sites, 46 completed, 1,104 staffed roads, peak 1,212 workers, 1,170 deliveries, 20 snapshots and no 2,400-tick stalls |
| Roman II extended run | 100,000 ticks, 28 ready AI buildings, zero rejected commands, session still playing |
| All eight release examples | Passed. MISS200 replay ran 1,163,520 ticks with 3,490,560 commands. All 19 campaign starts exercised. |

The large runs use the [README commands](../README.md#verify) with
`S2_LARGE_SOAK=1` or `S2_SESSION=2 S2_SESSION_TICKS=100000`. The mills
tick median, p95 and p99 were 0.476, 2.229 and 5.237 ms under concurrent
host load. These are observations without a performance threshold.
The archived L03 snapshot and the newer live slot were checked against
their respective copies. Neither was overwritten. The project scan
covered 150 source, configuration and documentation files outside build
output and local metadata. It found no embedded assets, saves, reference
files or matching normalized four-line source excerpts. The long literal
sequences were existing icon and text selectors and a parser test.
Keep all captures, personal configuration and saves outside the repository.

## Building information and warehouse management

**M013 follow-up · 24 December 2026.** See [Gold source and executable
evidence](ARCHAEOLOGY.md#building-names-status-and-depot-policies), the
[save format](NATIVE_SAVES.md#management-and-productivity-v7) and
[deviations D71–73](DEVIATIONS.md). M013 remains open.

### Controls and observations

The German help file calls S house status. On the running 1.51 desktop
C and S are independent. In DOSBox and a 640 × 480 native window the
same sequence produced the following states.

| Input from the default | Names | Status |
| --- | --- | --- |
| None | Off | Off |
| C | On | Off |
| C S | On | On |
| C S C | Off | On |
| C S C S | Off | Off |

The magnifier page uses a combined switch. Neither mode changes Space
or F3. P blocks C/S, H/B and stock changes. File and diary input keep
priority. Ctrl+S is still Save. W, A, S and D no longer move the map.
The arrow keys and anchored right drag retain the existing scrolling
and pointer recentering at the edge. The starting implementation had
no separate idle-edge pan. No new scrolling gesture was added.

The keyboard audit found C and B could build a hut or request a board.
M could build a sawmill when diagnostics were on. Interactive play now
reserves H/B for HQ and return and M for Hauptauswahl. With F3 on, the
three test actions use Shift+C, Shift+B and Shift+M. The standalone
delivery and timber demos keep their diagnostic bindings. The Gold
options and file keys remain available. Unimplemented N, L, I and Z
features were outside this pass. F6 and accelerated playback remain
native choices. No new production-window counters were added.

**Pixel comparisons.** Use Roman II at 640 × 480, H then C and S, with
the camera unchanged. Open the HQ at (353,237), toggle the first goods
cell in both modes and move off the window. Captures used an isolated
German DOSBox copy and a private native Roman II checkpoint. The two
settlements have different buildings, activity, terrain changes and
inventory totals. Compare like regions in unscaled RGB. Coordinates
are zero-based logical pixels, with width and height in the last columns.

| Area | Origin | Size | Result |
| --- | --- | --- | --- |
| Sägewerk | 404,165 | 56 × 8 | 448 identical pixels |
| Its green 100% | 411,173 | 42 × 8 | 336 identical pixels |
| HQ name | 330,216 | 92 × 8 | 167 yellow and 296 black pixels at identical positions |
| Fischerhütte | 165,287 | 86 × 8 | 150 yellow and 267 black pixels at identical positions |
| HQ controls | 404,349 | 145 × 75 | 10,875 identical pixels |
| Log with both marks, including title boundary | 420,38 | 33 × 30 | 990 identical pixels |

The first comparison found a permanently depressed mode button. Applying
Gold's four interior shade passes fixed it. The next comparison exposed
the top three rows of io204 extending above BLDPIC. Clip the icon to the
picture before drawing the number. The installed tests retain only
numeric fingerprints of the name, item and mode crops. Updated the
native HQ, storehouse and harbor frame expectations for the independently
verified control change. The construction-order checks remain unchanged.

On the far left of the Roman scene a mine name shows through a different
part of the existing decorative frame near x=12–15. The border differs
there even with labels off. Whole-frame identity, live fog transitions
and every national sprite remain unverified. Ships' own names are outside
the building display. Keep the captures outside the source tree.

### Reproduce the training route

The installation test `akarte07_train_with_mined_gold_then_move_two_generals_to_front`
uses ordinary commands on AKARTE07, seed 1234, normal stock, no starting
coins, gold or generals. The clicked controls correspond to these orders.

1. From HQ (12,51) reduce the rank preference from 50 to 0 and raise
   inland occupation from 10% to 60%. Connect a store at (15,51). Wait
   5,000 ticks. Export privates from HQ for 1,950 ticks and turn that
   export off.
2. Connect a fortress at (12,46) to the rear store. After 10,000 ticks
   add a front store at (10,56) and mint at (9,51) connected to HQ.
   Connect a gold mine at (5,43) to the fortress. After another 14,000
   ticks eight coins have funded 20 promotions. All five soldiers are
   generals.
3. Lower the inland row to 50%. After 400 ticks one general is at the
   rear store. On the personnel pages of the HQ and rear store set
   **Einlagerung stoppen** and **Auslagern** for General. Leave both
   off at the front. Lower occupation to 40%.
4. At +100 ticks two generals are walking to the front, one released
   from the fortress and one exported from storage. Neither has been
   credited. Save, resume and return the setting to 50%. After 400
   more ticks the front holds two generals, the rear has used one
   private and the fortress contains three generals and one private.
   The HQ private reserve remains one of one. Restored and uninterrupted
   checkpoints agree. The controlled companion test compares identities
   and per-rank totals at the door and on the road.

**Interactive check.** With isolated configuration and save directories,
open the private checkpoint from step 3 before applying policies. Use
854 × 480 sharp fullscreen at 1920 × 1080 on X11. Open both stock
windows, switch to personnel and set the two marks independently by
mouse. Change the inland row with Militär open. Watch the fortress line
go from four to three, restore the setting, close Militär with the right
button and inspect the front store. The three live stock panels showed
two generals at the front, none in the other stores and 14 remaining
privates at the rear instead of 15. The fortress returned to four.
This manual run uses a different click cadence from the stamped test.

### Verification of labels and redistribution

* `src/render/interface/concurrency.rs` checks independent lines at
  y−24 and y−16, the combined action, paused input, occupied pixels,
  the absence of an HQ status, H/B, wrapped panning, foreground window
  coverage and unchanged checkpoints at all six sizes. The keyboard
  tests cover press edges, letter conflicts, arrows and file modifiers.
  Press and drag across stock cells emits just one command. A rejected
  all-on press during pause cannot invert the first press after resume.
* `src/logistics/industry/productivity/tests.rs` checks rate arithmetic,
  first staffing, transport, interrupted work, missing inputs, exhaustion,
  the distinct sample clocks, campaign history and invalid save records.
  The deterministic measurements run with the renderer absent.
* `src/logistics/tests/buildings/management/redistribution.rs` exercises
  every ware, profession and rank. A refused private no longer blocks
  the general. Competing goods retain transport priority among reachable
  choices. Stopping exports leaves existing reservations intact. When
  all stores refuse new output, eight beers fill the flag and the ninth
  remains with the brewer. Reopening admission after restoration delivers
  all nine. Tests include road cuts, demolition, simultaneous settings,
  waiting returnees, reserve isolation and reconnection.
* Existing saves keep their per-site progress. Importing an old slot
  cannot recover missing historical averages. Deliberate preflight,
  readdressing and native worker safety can change future outcomes
  compared with earlier versions. Toggling presentation alone never
  issues an order, changes a counter or advances gameplay RNG.

### Native verification for this follow-up

| Check | Result |
| --- | --- |
| `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 231 passed |
| `cargo test --locked -- --ignored` with private inputs | 76 passed |
| `cargo test --release --locked -- --include-ignored --nocapture` | All 307 passed, including 26 installation integration tests |
| `cargo build --release --locked` | Built `target/release/settlers2-rs` for Linux x86_64 |
| X11 controls | Roman II at 640 × 480 and the three-store exercise at 854 × 480 fullscreen passed |
| Display smoke tests | Six sizes, both windowed and fullscreen, 12 clean exits |

Release SHA-256
`1b281347f9801f472d1c0af80a615dd79c8875259228af25d9ce55fed64769ee`.

The X11 runs used Xvfb at 1920 × 1080 with isolated native settings,
private checkpoint copies, sound disabled and sharp scaling. At 640 × 480,
800 × 600, 1024 × 768, 854 × 480, 960 × 540 and 1280 × 720, send H, C,
S, held Right, W/A/D, P and a right drag. Verify the window geometry
and a clean exit. These checks cover native event handling and rendered
frames. Physical panel quality and perceived motion remain unmeasured.

**Headless checks.** Ran the release examples for delivery, timber,
economy, viewport, replay and campaign. The MISS200 replay handled
3,490,560 commands in 1,163,520 ticks. All 19 campaign starts ran.
With `S2_SESSION=2 S2_SESSION_TICKS=100000` the campaign example
reached 28 ready AI buildings and 51 workers with no rejected orders.
This is a startup and continuation check. Campaign completion is open.

Before the final warehouse shading and icon clipping adjustments, the
same logistics code passed both extended 100,000-tick runs. Repeat with
local inputs as in the README.

```sh
S2_LARGE_SOAK=1 cargo test --release --locked --lib congestion_soak -- --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture
```

The first drained freight and recovered specialists. Linked mills, seed
1234, peaked at 1,212 workers with 1,104 staffed roads, 104 exchanges,
1,170 deliveries and 20 snapshots. No load met the 2,400-tick stall
criterion. Median, p95 and p99 were 0.436, 1.640 and 3.094 ms per tick
and 0.643, 1.217 and 1.906 ms per search over 128 routing probes.
Peak resident memory was 13,592 KiB. These are local X270 observations under shared
load. They do not set performance targets.

The local review covered 155 project files outside build output and local
metadata. It found no embedded assets, save files, credentials, matching
reference files or matching four-line source excerpts after whitespace
normalization. Keep the comparison images and private sessions external.

## Statistics, Post and Free Play

**25 December 2026 · M013 remains open.** See the [report controls](../README.md#statistics-and-mail),
[history and Widelands analysis](M013_HISTORY.md), [event matrix](M013_MAIL.md)
and [Freies Spiel guide](M013_FREE_PLAY.md). The reference installation and
private saves were read only. DOSBox ran against a separate working copy.
The source tree contains neither the screenshots nor the saved test games.

### What changed

- **Hauptauswahl.** M opens the selector. Its four middle icons and
  bottom-left icon now open Statistik, Warenproduktion, Gebäude, Inventur
  and Produktivität. The book in Inventur shows people. All five windows
  share the existing window stack and use the original installed graphics.
- **Post.** N, keypad 4 and the fourth toolbar button open the queue.
  Depletion, exploration, stores, military, naval and permission letters
  follow producer events. The help, filter, arrows, jump, save offer and
  delete controls act on the displayed letter. A read command acknowledges
  through a specific serial. A held click cannot delete a different letter.
- **Freies Spiel.** Configure one human, computer leaders and five match
  rules after choosing the map. A session uses the normal economic, combat
  and observation code without chapter events, diaries or unlocks.
  Difficulty comes from the chosen leader. The first long resume test
  exposed a computer military setting missing after decode. Rebinding
  the installed leader profile fixed the mismatch.
- **Saves.** [The v8 extension](NATIVE_SAVES.md#statistics-post-and-free-play-v8)
  keeps every player's chart rows, partial counters, message state and
  optional free session. The v7 per-kind productivity values still load.
  Older saves start accumulating new graphs from their existing tick.
  A checksummed observation from the future is rejected.

### Independent visual checks

The direct comparison used German V1.51 in DOSBox 0.74-3, 50,000 cycles
and 640 × 480. The native executable ran under X11 on a separate Xvfb
screen. The *Der Ring* controls used the same selections. The Roman II
sessions used different saves. Compare the panel geometry and stable
controls separately from dynamic counts, graph data and the map behind them.
Pixel counts are RGB comparisons of the indicated regions with the pointer
outside. No DOS screenshot is required to run the regression tests.

| Region | Result |
| --- | --- |
| Der Ring at default, after all five rules and after leader and rule edits | Zero differences in x 0–639, y 0–218 and 318–434 for each pair. The cursor and DOS memory estimate are outside these rectangles. |
| Hauptauswahl, 190 × 238 | All 45,220 pixels matched. |
| Empty Post, 252 × 284 | All 71,568 pixels matched. The test fingerprints the inner scroll independently. |
| Statistik | All pixels matched for the 215 × 30 metric control strip, 211 × 28 periods, 66 × 58 player strip and 82 × 20 title sample. |
| Warenproduktion | The 186 × 28 period strip matched. 31 of 15,190 group-control pixels differed. Palette phase and item drawing are not fully isolated. |
| Inventur, goods and people | The 98 × 32 control sample matched on both pages. Stock, people and building counts differed between settlements. |
| Gebäude and Produktivität | Verified geometry, icons, locked states, hover areas and live values in native tests. Numeric and bar parity at equal DOS state remains unverified. |

Comparison corrected the patterned background, the chart title baseline
and centering of odd-width panels. The ordinary building and economy
frame checks still compare the previous full scene with the empty Post
button restored **only inside the test**. Separate checks verify exactly
when that button changes, and whole-frame hashes include populated mail
at ticks 15,000 and 50,000. The selector fixture now includes the active
report icons. Existing road cancellation still uses earlier envelopes
before samples exist and preserves v8 samples after 500 ticks.

### Acceptance runs

1. **Reports.** Exercise all six resolutions, open the five reports,
   switch all four periods, all metrics, production groups and both
   stock pages, open help, dismiss and compare the original checkpoint
   and save bytes. On AKARTE07 advance 23,039 ticks through 128, 32, 8
   and 2 boundaries. The production oracle compares physical lifetime
   increments, including an incomplete period across a restart.
2. **Depletion.** Start AKARTE07 with normal stock, seed 1234 and
   `schedule_economy`. The first empty mine was iron at (8,56), tick
   10,605. Coal at (6,54) followed at 33,069. A 50,000-tick headless
   snapshot resumed identically. In the release UI the player could open
   both letters, visit both locations and inspect production and rates.
   Other controlled tests exhaust all four mine types, a fishery, a
   quarry and a well. Missing labor and food leave the source untouched.
   The installed mixer produced nonzero samples for cues 60 and 64.
   X11 automation used silent playback. Speaker output was not assessed.
   In another interactive 16× run, the 30-minute letter displayed
   0:30:00. Clicking its save button and the first row wrote tick 16,092.
   An automated clock test also checks the 60-minute threshold.
3. **Desktop.** In 640 × 480 use M, the five report icons, the book, N
   and right-click. Start *Der Ring* by mouse. In 854 × 480 fullscreen
   on a 1920 × 1080 X11 screen, change all five rules, change two leaders,
   launch, inspect four participants, accelerate and pause. Save via the
   first row at tick 794, restart with the snapshot and check the same
   roster and graph. The three-computers alliance also reached the land
   threshold at the initial check in a separate run. A controlled mailbox
   allowed filtering, jumping to a coal discovery and deleting it. A real
   v7 AKARTE07 checkpoint opened independently at tick 31,480 in 640 × 480
   fullscreen. These virtual X11 checks do not measure physical panel latency.
4. **Free games.** Start all 29 supported installed maps with their HQs.
   Keep the existing AKARTE08 shifted-layer rejection. Check color gaps,
   valid human seats, shuffled and fixed positions, fog, starting inventory,
   allied attacks, victory and loss. Team tests use controlled ownership
   and capture fixtures. No long-run campaign victory is inferred.
5. **Parallel economies in one simulation thread.** Use the [long test](../README.md#verify)
   with `S2_FREE_TICKS=100000`. At tick 100,000, three AI economies on
   *Der Ring* had 40, 55 and 61 buildings, 81, 114 and 128 active workers
   and 6, 2 and 4 ware records. An independent world restored the checkpoint
   and matched every subsequent result for 512 steps and the final state.
   These are counts of active records, not lifetime production.

### Release and regression results

Debian Linux x86_64 on an i5-6300U, Rust and Cargo 1.100.1, with the
German installation, external SC-55 bank and a private copy of the soldier
fixture. The tests used isolated configuration and save directories.

| Command or scenario | Observed result |
| --- | --- |
| `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 243 regular checks passed |
| `cargo test --locked -- --ignored` | 86 passed with local inputs |
| `cargo test --release --locked -- --include-ignored --nocapture` | All 329 passed in one run. 255 library, 47 application, 26 installation and one independent routing check. |
| `cargo build --release --locked` | Native executable `target/release/settlers2-rs`. SHA-256 `d7e7810055d8bfc81565843572ac29c7d987abb722e248c159ba2cbdcf47541a`. The final rebuild matched the X11 binary byte for byte. |
| [Release examples](../README.md#verify) | Baseline, routing, replay, viewport, delivery, timber, economy and campaign passed. The replay example completed 1,163,520 steps and 3,490,560 commands. |
| AKARTE07 economy example, seed 1234 | 12 buildings, 838 deliveries and 26 returned tools by tick 50,000. No 2,400-tick stall at the final observation. Median, p95 and p99 tick times were 1,551, 11,893 and 39,647 ns. |
| All campaigns and extended chapter II | 19 short starts. MISS201 at 100,000 ticks remained in play with 28 completed AI buildings and 51 active workers. |
| Interactive AKARTE07 on Xvfb at 640 × 480, `S2_TIMING=1` | 15,800 ticks across 41 complete 16× intervals in 123.432 s, about 128 ticks/s. No debt at reported boundaries. This is a sample under concurrent build load. |

Both extended `S2_LARGE_SOAK=1` cases passed at 100,000 ticks. The
congestion test recovered specialists and drained freight. The linked
mill test staffed 1,104 roads, peaked at 1,212 workers and completed
46 of 100 sites. It recorded 104 exchanges, 1,170 deliveries and 424
stored flour, matching the prior M013 throughput counts. At the final
check 21 requests remained queued and no ware met the 2,400-tick stall
threshold. Twenty save checks ran. The last snapshot measured 397,693
bytes. Tick p50, p95 and p99 were 427,190, 1,494,290 and 2,537,514 ns.
Peak process memory was 13,680 KiB. These measurements describe this run.
They set no performance target.

The release contains no original archives, external source, SoundFonts
or private scenarios. A working-tree review excluded build directories,
checked file types and links, screened credentials and compared file
digests and normalized source excerpts with the local references. The
long numeric sequences were interface resource IDs and a pre-existing
synthetic XMI test. Publication still requires license review.
Keep installation-dependent screenshots and original files private.

### Outstanding comparisons

The emergency reserve sender depends on the missing board and stone
program. No ordinary woodcutter or scout exhaustion letter was established.
Compare populated DOS letters, exact border-loss batching, the first point
of chart divergence and animation phases. Confirm elimination with standing
outposts after HQ loss, dynamic leader decisions, tactical interception,
seaborne expansion and end-screen behavior. These are [open M013 items](KNOWN_ISSUES.md).
M014 routing and movement changes remain deferred.

## Dispatch, visibility and military interaction

This [playtesting pass](M013_PLAYTESTING.md) supersedes the earlier
current-observer restriction, including fire and battle cues. The
reported sequence 8 at tick 40,222 was unavailable. The copy of sequence
12 at tick 49,396 reproduced both the long export gap and the blocked
attack. The original slot was left untouched. Results do not establish
an exact sequence 8 replay.

| Check | Result |
| --- | --- |
| `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 247 passed, 89 installation or extended tests ignored |
| `cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture` | 336 passed, zero ignored. German installation, local SC-55 and both private regression variables supplied |
| `cargo build --release --locked` | Passed. Native executable `target/release/settlers2-rs` |
| German Gold 1.51 in DOSBox | The 166 × 12 Hauptauswahl field matched native pixels for all three occupation labels |
| Release on isolated 1920 × 1080 X11 (Xvfb) | 854 × 480 fullscreen, sharp scaling. Verified warehouse transfers, shared hover, mouse-only attack controls and capture, save cancellation, successful save and restart. Silent mode. No physical panel assessment |
| Roman II combined replay | Two departures at 49,397 and 49,417. Two attackers marched, losses went from zero to one. Restored at +32 and matched through +1,200 at 1×, 2× and 4× |
| 100,000-tick congestion replay | Passed. Every step matched the recovered run |
| 100,000-tick linked mills | 576 flags, 1,104 staffed roads, 1,212 peak workers, 46 completed sites, 1,170 deliveries, 424 flour in storage, 20 save round trips, zero wares stalled at the 2,400-tick threshold |

The eight release examples completed, including all 19 campaign starts.
The extended Roman II run reached 100,000 ticks with 28 ready AI buildings,
51 workers, zero rejected sites and the game still running. In the separate
100,000-tick *Der Ring* Free Play check the computer players had 40, 55
and 61 buildings. Its native save round trip passed.

Run the [verification commands](../README.md#verify) with the private
fixture variables described in the playtest. On the X270, linked mills
with seed 1234 measured tick p50/p95/p99 of 0.800/3.646/8.337 ms.
Route samples measured 0.717/1.121/1.271 ms. Peak process memory was
13,860 KiB. These timings include competing desktop and X11 work and
are descriptive only. The regression checks are count and state based.

A read-only review found no proprietary assets, saves, copied reference
files or matching four-line source excerpts. The existing numeric lists
were interface IDs and the synthetic XMI test. Slot 5 compared byte for
byte with the working copy after testing. No fixtures or captures belong
in the repository.

## Remaining M013 acceptance work

* Play the ten Roman chapters and nine World maps interactively through
  their objectives, including defeat, victory, restart and unlocks.
  Verify the other conflicting Roman HQs in DOS and compare actual AI
  economies and barriers during the campaign.
* Compare working and idle production, wildlife, fog, national graphics,
  combat and sailing at matched DOS phases. Check donkey order priority
  during contention and exact redistribution on a live road split.
* Verify engagement timing, pursuit, retreat, interrupted journeys and
  post-capture stock and order transfer. Native ownership can change
  without full economic takeover. Check sea trade, navigation and recall.
  The current rank recovery tests do not establish DOS combat parity.
* Review the [known issues](KNOWN_ISSUES.md) with reproducible player
  saves. Unreachable jobs and idle queues still require case-by-case
  diagnosis. No change to movement architecture or extension work is
  included in this milestone.

## Conquest and authoritative map occupancy

**25 December 2026.** See [M013 conquest](M013_CONQUEST.md) for the
original evidence, reproduction steps, native frame comparisons, ownership
checks, migration, combat and remaining acceptance work. Keep M013 open.

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `git diff --check` | Passed |
| `cargo test --locked` | 250 passed, 91 opt-in |
| `cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture` | 341 passed, zero ignored. 266 library, 47 desktop, 27 installation and one routing test. German Gold, local SoundFont and private soldier and dispatch fixtures supplied |
| `cargo build --release --locked` | Passed. Ran `target/release/settlers2-rs` on isolated X11 at 854 × 480 fullscreen with sharp scaling |
| `S2_LARGE_SOAK=1` congestion and linked mills release checks | Passed. At 100,000 ticks linked mills had 1,212 peak workers, 1,104 staffed roads, 1,170 deliveries and zero 2,400-tick stalls |
| `S2_FREE_TICKS=100000` free settlement test | Der Ring had 36, 55 and 60 computer buildings. Restored and compared another 512 ticks |
| `S2_SESSION=2 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign` | Playing, no rejected scripted sites. Rival had 28 ready sites and 51 workers. Tick p50 13,533 ns and p95 90,276 ns in this run |
| [Four-player Free Play combat](M013_CONQUEST.md#additional-free-play-checks) | Der Ring through tick 110,000. Six periods with active military orders and 62 successful checkpoint comparisons after restore |
| [Roman II mouse capture and promotion](M013_CONQUEST.md#interactive-checks) | Loaded during coin delivery. All four later checkpoints matched through promotion to general. Verified withdrawal, replacement and another desktop reload at 61,954 |
| Continued captured Roman II post | Another 100,000 ticks and 50 restore checks from the reconnected save at tick 57,270. Both generals, road and coin setting retained |

Run the opt-in commands with `S2_DATA`, `S2_SOUNDFONT`,
`S2_SOLDIER_SAVE` and `S2_DISPATCH_SAVE` pointing to external resources.
These measurements used the local i5-6300U, sometimes with other builds
running. They are observations, not performance targets.

## Garrison pennants, evacuation and skeletons

**25 December 2026.** See [M013 reconnaissance](M013_RECONNAISSANCE.md)
for the occupation table, DOS comparisons, staged native assaults,
save and replay checks, performance samples and remaining uncertainties.

| Check | Result |
|---|---|
| `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 258 passed, 94 opt-in |
| `cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture` | 352 passed, none ignored. 277 library, 47 desktop, 27 installation and one routing test. Same four external inputs as above |
| `cargo build --release --locked` | Passed. Ran `target/release/settlers2-rs` on isolated X11 at 1920×1080 with `--silent --resolution 854x480 --fullscreen --scaling sharp --load` and a temporary checkpoint. Also checked 640×480, pause, scrolling and resume |
| German Gold and DOSBox | All 72 count and animation phase combinations matched in the blue pennant comparison. Three of 197 samples required adjacent phases. Observed personnel leaving a demolished warehouse |
| Native evacuation and combat | Restored the simulated attack during the escape and checked the loss ledger. Observed two eligible field deaths and a clear flag tile. The isolated 256-person test reached 211 distinct sampled skeleton tiles and a maximum tick time of 15.59 ms |

The private comparison gallery stays outside the tree. Matched DOS
captures of mass HQ and harbor evacuation and precise casualty timing
are still outstanding. M013 remains open.

## Follow-up · MISS201 saves and territorial survival

The [save integrity report](M013_SAVE_INTEGRITY.md) records the first
failing transition at tick 54,173 and the independent HQ attack at
54,450. On the second branch seven occupied barracks and seven civilian
buildings survived without storage. Another barracks fell separately at
55,244. Free Play covers isolated posts, a protected road, construction,
a warehouse or harbor and a second opponent. A staged DOSBox run
confirmed hostile HQ fire, loss of the exposed gate and evacuation.
Overlapping friendly cover at the HQ gate remains a documented exception.

The report also covers national defender frames, the refusal cue,
the fullscreen manual and automatic slot round trips, external inputs,
repeatable stress runs and the release executable. These results supersede
the earlier totals for this working tree. M013 remains open.

Formatting, strict Clippy, 260 default tests and the release build passed.
The release suite passed 357 tests with zero ignored, including the three
private save regressions. The 256-person run peaked at 212 sampled
skeleton tiles. All 19 short campaign sessions and the 100,000-tick
Roman II, Free Play and large-economy runs passed.

## Graphics and responsiveness

**25 December 2026 follow-up.** The [cargo report](M013_DONKEYS.md)
compares the old flag art with the carried-ware bank for all 4,608
combinations of terrain, direction, phase and empty or loaded travel.
The road improved at tick 20,683 and the first moving load was at
20,742. All 56 loaded sightings in German DOSBox matched the original
cargo bank. Direct observation covers five loaded directions. The
broader shadow comparison has unresolved differences.

The [territory report](M013_BORDERS.md) identifies both the home-list
draw and the missing World roster. It compares all four nations,
including a same-nation opponent, sparse player colors, expansion,
loss, conquest and restore. The four-player DOS view had 2,280 differing
opaque samples before correction and zero among the 4,370 compared
samples afterwards. Partly covered stones and triangle visibility at
fog edges remain open.

[Frame pacing and input](M013_PERFORMANCE.md) records the release
profiles and the [full matrix](M013_FRAME_TIMES.csv). Run the [README
checks](../README.md#verify) with the external installation, sound bank
and four optional save copies. Use a separate state and configuration
directory for any interactive or automated session.

### Native smoke and controls

The release executable started from the ordinary launcher in 854 × 480
sharp fullscreen on a 1920 × 1080 Xvfb screen. Continue past the title,
click Römische Kampagne at (600,338), start at (960,607), continue the
diary and press P. Hold the right button at (500,520) and move to
(1905,477). The physical pointer recentered at (960,540) and returned
to (500,520) on release. After Home, a map press at (1213,667) focused
the hand at (1368,752). Right dismissal restored (1212,667), the same
logical pixel. Alt+Enter restored the original 640 × 480 launcher
client, then the full 1920 × 1080 screen. Resume and accelerate to 8×.
The test reached tick 94 and returned through the menu.

An independent launch on a second Xvfb server with MIT-SHM disabled
selected XPutImage. The same stationary main menu and hand produced
identical full-client RGB readbacks through both paths. SHA-256 was
`7f6cb1faa71797c0f0234f7d823814e1c81790d0e552bfa96e830d4aae9f2859`.
The original [display report](DISPLAY_VERIFICATION.md) records the
six resolutions and their pixel-center mapping.

Forcing OpenGL on the isolated server gave the same RGB hash as both
CPU paths. The HD 520 separately passed all 54 combinations in the
[window readback check](M013_PERFORMANCE.md#pixel-and-driver-verification).
Only the opt-in display check reads a window back into the client.

### Regression controls and stress

The previous whole-frame expectations changed in six installation
tests. In an isolated rebuild, restoring the old Roman marker pass in
object order reproduced the five previous MISS200 results. The remaining
AKARTE07 frame at tick 50,000 differed only in 66 pixels at x 551–561,
y 451–458. The westbound donkey at (13,55) had ware 812 in both runs.
The other two donkeys were empty. Updated the native expectations after
these controls. Retained the independent installed-art checks, recorded
DOS crops and simulation assertions. The live-frame test compares RGB,
audio cues and checkpoints with forced redraws while changing overlays,
camera, palette, windows and hand positions.

Repeated the eight [README examples](../README.md#verify) in release
mode, including 19 campaign starts. These stress checks ran on the
gameplay and graphics changes before adding the optional GL host.
The timings reflect a shared laptop, including concurrent builds.

| Release workload | Observations |
|---|---|
| AKARTE07, 50,000 ticks | 12 buildings, 811 deliveries, 26 tools returned, zero wares stalled 2,400 ticks |
| Roman II, 100,000 ticks | 27 ready AI buildings and 50 workers, zero rejected commands |
| Der Ring, 100,000 ticks | Three opponents with 104, 115 and 121 workers, save continuation passed |
| Linked mills, 100,000 ticks | Peak 1,209 workers, 1,104 staffed roads, 38 mills built, 1,459 deliveries, 58 exchanges, zero wares stalled 2,400 ticks |
| Mill timing | Tick p50/p95/p99 of 0.722/3.312/10.072 ms. Separate 128 route queries at 1.148/2.953/5.104 ms |
| Continuous construction, congestion soak, clustered cancellations, simultaneous fortresses | Passed. Hut complete at tick 1,053 under both opening command streams. All 10 clustered sites built. Checked up to 40 fortresses |

```sh
cargo test --release --locked --lib continuous_construction -- --nocapture
cargo test --release --locked --lib clustered_cancellation_and_demand -- --nocapture
cargo test --release --locked --lib simultaneous_fortress_response -- --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib congestion_soak -- --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture
```

The isolated GL launcher run repeated the same anchor, focus, dismissal
and Alt+Enter coordinates through tick 130. With llvmpipe forced during
compilation, 350 ms was insufficient for some pointer checks. Repeating
with longer holds and 950 ms for the release warp confirmed the positions.
This validates the sequence under slow presentation only. The physical
[device check](M013_PERFORMANCE.md#pixel-and-driver-verification) used the
native executable, automatic backend selection and a temporary Roman III
copy with no injected input.

### Release checks

| Check | Result |
|---|---|
| `cargo fmt --check` and `cargo fmt --all --check` | Passed |
| `cargo clippy --all-targets --locked -- -D warnings` and the same check with `--workspace` | Passed, including the GL adapter |
| `cargo test --locked` | 269 passed, 106 ignored |
| `cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture` | 375 passed, zero ignored. Includes the two desktop entry points that require separate environment variables to open a client. Ran those workloads separately |
| `cargo build --release --locked` | Native executable `target/release/settlers2-rs`, SHA-256 `184dbefddf2db42ccd2e66b57a34b757d27cc9425f0c964f9bf661d5265cfa51` |
| File integrity | All 30 pre-run checksums matched after the tests. External files, diagnostic builds and captures stayed outside the tree |

The [physical XFCE comparison](M013_PERFORMANCE.md#xfce-results) has
50 cases for each of the original, updated CPU and Intel GL paths.
Median average FPS was 34.17, 57.00 and 58.27 respectively. The
[Roman III hand test](M013_PERFORMANCE.md#roman-iii-on-the-physical-desktop)
separates input sampling from return of the presentation call. Peak
combat and mill steps, compositor behavior and actual device-to-panel
latency remain limitations. M013 stays open.

## 25 December 2026 · Stranded freight

The [Roman III investigation](M013_FREIGHT.md) records the two stalled
coin orders, the old and corrected continuations, source evidence,
ordinary load and save checks and repeated road-cut measurements.
M013 remains open.

## Bottom toolbar

**26 December 2026.** The [Gold control trace](ARCHAEOLOGY.md#bottom-toolbar)
explains the flat green strip and the stone lip. The native baseline at
`cbb935b` used raised buttons here. Only the four toolbar cells changed.
The [Bauhilfe command timing](DEVIATIONS.md#bottom-toolbar-input-timing)
and the shared button renderers remain unchanged.

**Visual comparison.** Compared the German Gold, native and Festung
screenshots with X11 release captures. For lossless measurements, ran
German 1.51 from a disposable copy under DOSBox 0.74-3, 50,000 cycles,
640 × 480, no scaler. Compared the 148 × 34 region at (246, 444) with
an empty Post in `--play --resolution 854x480 --scaling sharp`. For
fullscreen, sampled the DOS crop at the corresponding logical pixel
centers using the native sharp scaling rule. The JPEG references were
used only for visual checks.

| Native output | Crop origin and size | Different RGB pixels at rest before | After |
|---|---|---:|---:|
| 854 × 480 window | (353, 444), 148 × 34 | 1,754 | 0 |
| 1920 × 1080 fullscreen | (794, 999), 332 × 76 | 8,505 | 0 |

Hover, hold and release also matched for **each** control, including
the hand. To repeat, move to 33 logical pixels above the bottom and
use offsets −42, −4, +32 and +69 from center. Drag from Hauptauswahl
to +33 and back while held. Release, move away and check that Bauhilfe
still toggles the markers. In the launcher, use **Spiel laden** with
the private Roman IV tick 36,363 copy. Open Landkarte, Hauptauswahl,
Bauhilfe, Post and the fortress east of the HQ. The Festung window
was pixel-identical before and after at both sizes. At tick 21,629
in the other Roman IV copy, opening Post cleared the unread envelope
and left the count at three, including after closing the window.

**Headless regression.** With `S2_DATA` set, run
`cargo test --release --locked --test installation all_game_desktops -- --ignored`.
This compares the four cells to German DOS RGB fingerprints on all six
logical desktops. A separate fixed MISS200 check at tick zero, camera
(33, 39), palette step 3 found no changes outside the toolbar at
640 × 480, 854 × 480 or 1024 × 768. Checked the rest of 28 installation
frames independently and recovered all 16 previous building inspection
hashes by substituting the old strip alone. All captures stayed outside
the repository.

**Checks.** `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`,
`cargo test --locked` (332 passed, 123 ignored) and `cargo build --release`
passed. With the German installation, `cargo test --release --locked -- --include-ignored --nocapture`
reported 455 passes. Two of these returned early because the optional
Roman II tick 24,570 save (`S2_SOLDIER_SAVE`) was unavailable.
The native smoke tests used `target/release/settlers2-rs`, SHA-256
`5d68de986712eda2cdde98cbcce6cef9d54ea9047adf7528453673a2c204118a`.

All eight [README examples and the extended checks](../README.md#verify)
passed, including maritime and freight stress tests, 100,000 ticks each
of linked mills, free settlement and Roman II, and continuous construction.
The release `viewport` example measured desktop CPU medians of 1.28 ms
at rest and 1.70 ms panning seven pixels per frame. On Xvfb at 1920 × 1080,
`frame_matrix` passed all 15 fresh, medium and pan samples at 120 frames
each. The `gl_pixels` readback matched the CPU output with Mesa llvmpipe.
