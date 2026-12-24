# M012 verification · 2026-12-24

The review tree is based on M011 `7417fef`. The native executable is
`target/release/settlers2-rs`. See [player controls](M012_PLAYER_INTERACTION.md),
[demolition](M012_RECOVERY.md), [expeditions](M012_EXPEDITIONS.md) and
[management](M012_MANAGEMENT.md). The acceptance evidence spans several
X11 sessions, mouse-to-command tests, installed scenarios and synthetic
fixtures. A single continuous campaign covering all fourteen steps remains
unverified.

## M012 correction · warehouse departures and interface

**Current release.** `target/release/settlers2-rs`, 4,710,248 bytes,
SHA-256 `1c29e3ed2ade6fd58adc1c371c1d39d6591f9b31dfde2e872339feb3929fa9ff`.
This section supersedes the earlier executable, immediate-dispatch
behavior and measurements recorded below. No earlier release report
was revised.

| Reference | Result |
|---|---|
| German Gold | An ordinary own flag accepts specialist requests. A busy exit delays an order. Ordinary figure dispatch ignores flag fullness. Gold's voluntary exports check fullness for people and goods. |
| RttR | Queues people at the warehouse and gives them priority when leaving. Shipment slots apply to goods. The recruitment clock and source accounting differ from Gold. |
| Earlier M012 | The UI queried immediate hiring and printed a gate diagnostic. A returning worker could occupy the dispatch gate. A pending goods export could block a worker transfer. |
| Corrected M012 | Queue specialist orders by stable flag and profession. Select the reachable equipped store on the 16-frame pulse, then check the exit. Retry a busy source, release an ordinary unsupplied request, charge on departure and allow simultaneous entry. Voluntary exports exempt people from the ware checks under D61. |

See the [source and executable trace](M012_DISPATCH_EVIDENCE.md),
[road use and donkey findings](M012_ROAD_USAGE.md), [font and control
audit](M012_UI_AUDIT.md) and [D56, D57 and D61](DEVIATIONS.md).
New worker orders have no artificial queue cap. Ready depots can staff
separate road segments in the same order phase. A segment retains one
human. Stock, reservations, workers in transit and deposited wares remain
distinct. Recruitment shares a single stock and tool debit path. Additional
military ranks keep their existing separate march. Expedition builder supply
checks the local profession or helper and hammer and charges once. The
original local builder duplication defect is deliberately avoided.

### Confirmation in German Gold and native X11

- **DOSBox.** Used a disposable copy of German V1.51 at 640 × 480,
  Roman I. Extended a road two steps east from the HQ, placed a flag,
  requested specialists, and reopened the flag in quick succession.
  Observed “Gelehrten rufen”, “Erkunder aussenden”, walking figures and
  the water discovery diary. Full-slot and stock rules come from code
  and executable checks. The DOS session did not time individual pulses
  or stage an eight-ware entrance.
- **Before and after.** Repeated one native MISS200 road and flag sequence
  in Xvfb at 1024 × 768. Two southeast steps from HQ, click the new flag,
  request the geologist and immediately reopen on the scout. Reproduced
  the shaded buttons and uppercase warning on the earlier release.
  The corrected release kept both buttons and original German tips.
  The small Gold font09 has identical ASCII upper/lower glyph pairs.
  Normal tips fit font11. The prior diagnostic is gone. Routine order
  messages stay in developer output.
- **Pause and continuation.** Saved both accepted orders at tick 105, with
  one worker out and one request waiting. Reloaded through the file window,
  clicked both again while paused and saved a second slot. Both v5 files
  were byte-identical. Resumed to tick 181 and saved v4 after the queue
  drained. A private headless check resumed tick 105 and advanced without
  commands. At 181 the typed checkpoint matched the X11 save, with worker
  1 a geologist at (34,43) and worker 2 a scout at (35,41). With enabled,
  muted, silent and missing audio output, paused reloads reproduced both
  the earlier v4 and the new v5 saves byte for byte. Audio used SDL dummy
  output. No speaker or physical display claim.
- **Image changes.** Two initial installed regressions flagged native
  frame hashes. In an isolated control build, restoring the old exclusive
  return gate restored the prior AKARTE07 frames at 6,500, 15,000 and
  50,000 ticks. Earlier departures change the timing of downstream work.
  Both simulations still agree at each sample. Reinstating hover after
  release restored the old HQ image. Gold `CONTROL::Event` clears the tip
  on a captured release. The test now checks the cleared state and retains
  the old hover hash on re-entry. No matched DOS crop was replaced.

### Correction checks and measurements

The build commands below and all [README examples](../README.md#verify)
passed with the local installation and external SC-55 bank. Formatting,
strict all-target Clippy and the locked native release build passed.
Ordinary debug and release runs each passed **184** tests with 56 opt-in
cases. Both release runs including ignored tests passed **240** with
zero failures and zero ignored (180 library, 38 application, 21 installation
and one independent routing test). The installed UI comparison matched
14 ordered commands through tick 18,078.

Run the additional long dispatch case with
`S2_LARGE_SOAK=1 cargo test --release --locked --lib congestion_soak -- --nocapture`.
The regular version uses 5,000 ticks. Tests in `src/logistics/tests/dispatch.rs`
cover empty, partial, fully occupied and reserved entrances, crossing a
returning baker and a departing helper, simultaneous repeated orders,
reconnection, removal, invalid pending jobs and missing flag IDs.
Management tests cover full-flag exports, uncollected reservations,
interrupted connections and a military reinforcement at full flags. A
full HQ and an empty warehouse entrance each send one helper on the
same pulse to staff two distinct segments. A separate branch of the shipyard
test verifies local builder conversion and embarkation without duplication.
A missing worker, a busy selected source and no road are distinct cases.

| Corrected release workload | Outcome |
|---|---|
| 100,000-tick dispatch test, seed 456 | Started with eight through consignments. All eight arrived. Twenty rounds produced 80 distinct specialist departures and recoveries with one continuing carrier. Compared restored and continuous runs, checked stock and custody, validated every 500 ticks. Release test elapsed 35.74 s including the second simulation. |
| 100,000-tick linked mills | 576 flags, 1,104 staffed roads, peak 1,212 workers, 46 mills built, 1,170 deliveries, 104 exchanges, 424 flour stored, 20 snapshots and zero wares stalled 2,400 ticks at the end. Tick p50/p95/p99 0.641/2.636/8.791 ms. Route probes 0.697/1.004/1.403 ms. Peak RSS 12,900 KiB. |
| AKARTE07, 50,000 ticks | First tool home at 6,207 and first meal at 7,533. 53 extractions, 830 deliveries, 26 tools, all 12 buildings staffed and no ware past the stall threshold. |
| Timber cancellation and road grid | 39 new boards stored after the cut and repair. Across 2,304 flags and 4,464 roads the walk and freight probes expanded 228,990 and 178,256 nodes respectively. |
| Roman II, 100,000 ticks | 28 ready rival buildings, 51 workers, zero rejected commands, still playing. Tick p50/p95 6.147/22.860 µs. |

These are single runs with concurrent host work. Changed throughput and
AI state are observable consequences to compare against the original.
The evidence establishes conservation and reproducibility on this build,
without establishing exact Gold order aging, harbor forwarding, combat
blocking, overlapping door poses or every economic outcome. Automatic
road promotion and donkey service were investigated only. The 137-file audit
includes the new dispatch tests, reports and movement plan. The reviewed
Widelands paths also passed a normalized four-line comparison. The only
long numeric sequences flagged were the interface resource IDs and the
existing synthetic audio control-flow fixture. Captures,
private saves and control builds remained outside the repository.

## Build and reproduction

**Earlier M012 baseline.** The following original run predates the warehouse correction.

Debian 13.8 x86_64, Intel Core i5-6300U, Rust and Cargo 1.100.1.
Set `S2_DATA` to an external German Gold V1.51 installation. Set
`S2_SOUNDFONT` to an external bank for the optional FluidSynth checks.
Use the [README verification commands](../README.md#verify) plus the
following release runs from the project root.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo build --release --locked
cargo test --release --locked
cargo test --release --locked -- --include-ignored --nocapture
cargo test --release --all-targets --locked -- --include-ignored --nocapture
cargo test --release --locked --lib settlement_controls_match_ordered_headless_and_restored_play -- --ignored --nocapture
cargo test --release --locked --lib clustered_cancellation_and_demand -- --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture
S2_SESSION=2 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign
```

Formatting, strict Clippy and the release build passed. Debug and release
each passed 176 ordinary tests with 55 opt-in cases. With the installation,
**231 passed, zero failed, zero ignored** in both release runs. The
breakdown was 172 library, 37 application, 21 installation and one
independent routing test. The additional example targets compiled and ran.
The executable is 4,685,488 bytes. SHA-256 is
`ee926926b9cc115871b6904ea45ec909d997ca840e3dbe164d4a4da0bce868ae`.

## Acceptance matrix

| Steps | Exercise | Observed result and limits |
|---|---|---|
| 1–3 | German launcher → Freies Spiel → KARTE01. Choose a quarry, confirm cancellation, connect its surviving entrance to HQ, build a woodcutter on the cleared site. | X11. The first flag survived. Construction consumed two boards. The worker arrived and felled trees. |
| 4–5 | Switch production, confirm destruction of the working woodcutter, remove its staffed road. | X11. The road and assigned carrier counts fell to zero. The helper count rose on return. The synthetic tests track the exact ID and cargo, including a severed approach and a closed store. The old player report lacked a save. |
| 6–7 | On AKARTE07 build west three, southwest three and west two from HQ, then east three from HQ. Dispatch from the west and east flags. | X11 and installed tests. Surveying on the mountain and meadow produced coal and water signs. The deterministic fixture checks original resource bytes, return inventory, cues and foreground pixels. All mineral classes and depletion have synthetic coverage. |
| 8 | In Roman I open the diary, build a road two steps southeast of the HQ entrance and send a scout. | X11. The scout crossed the flag and the coastline became visible, including after reload. The installed test checks that sight grows after travel and is retained after departure. Two simultaneous scouts and interruptions have separate fixtures. |
| 9 | Continue the woodcutter session. Run the installed AKARTE07 economy plan and the timber, mine and workshop tests. | X11 covered timber, grain, flour, water, bread, mining, smelting and tools. The installed plan covers the chains with fixed inputs as well. |
| 10 | Use the HQ book, stock controls, military and transport windows. Change weights and check against an ordered replay. | X11 and mouse tests. Separate depot tests verify actual transfers, delayed receiving, admission, lost routes and reconnection. |
| 11 | Observe the first recruitment pulse and change the military setting. Compare single-kit, competing-reservation, occupation, withdrawal and promotion tests. | The free-play HQ helper count fell at the first recruitment pulse. Tests verify kit consumption, rank, reserved stock, walking and arrival. The AKARTE07 guardhouse displayed three residents after raising interior occupation. Promotion and coin use have separate tests. |
| 12 | Select attack quantities and ranks, issue shipyard, loading, heading and landing orders. | Synthetic command tests verify quantities, marching, interception, casualties, capture, thirteen-board hull, builder and cargo. Selecting a nonexistent ship fails. No complete X11 invasion or sea voyage. The register course search remains provisional. |
| 13–14 | Save during field work, reload paused at 16×, resume and remove infrastructure. Check matched outcomes, checkpoints and bytes across recovery. | X11 and deterministic fixtures. No reproducible loss beyond the documented destruction of stored stock. No full campaign completion claim. |

## Direct comparison and input

German Gold ran under DOSBox 0.74-3, 55,000 cycles, in a disposable copy
with separate configuration. At 640 × 480 in Roman I the HQ entrance had
the road action. An ordinary connected flag also offered **Gelehrten rufen**
and **Erkunder aussenden**. Both specialists departed. Inspection covered
the military rows, transport arrangement, reserve page and right-click.
The native session used the 1024 × 768 logical surface. These observations
establish basic actions and relative layout. The reserve counters differ in
scale. There is no matched DOS trace for survey duration, evacuation,
combat, ship steering or a complete colony.

The initial release under test exposed changed native window checksums.
The original site crop is preserved. Extra requirements and progress now
appear when hovering the site picture. Updated native images cover stock
controls, operational building buttons and inactive menu choices. No DOS
crop expectation was changed. A subsequent X11 check revealed shadows
without sign faces. The [new sign tests](M012_EXPEDITIONS.md#visible-signs)
cover all three terrain sets and compare coal and water pixels after drawing
a real settlement. The camera, pause, click ownership, right drag, origin
cancellation, waypoint, short draft, waterway, junction, undo and save/load
regressions remain in the suite. Road path search is unchanged.

## Determinism and compatibility

The installed mouse test in `src/render/interface/context.rs` holds each
press across samples, releases once, and compares each generated order with
an independently specified command. It matched **14 orders through tick
18,078**, including cancellation, replacement, automatic connection,
specialist orders, production, demolition, road removal, storage, reserves
and priority changes. The test compares event results and typed checkpoints,
restores snapshots during activity and ends with identical encoded bytes.
Separate tests cover a stopped paid batch, evacuation with cargo, a long
return, simultaneous field workers, scout sight, old survey migration,
dig and find phases, signs, expiry and failed destinations. The five
playback rates and existing corruption checks pass independently.

The second AKARTE07 continuation supplied an independent comparison
between two real X11 saves. Pause, save at 30,801, resume without further
simulation commands, then pause and save at 32,269. A temporary read-only
driver loaded the installed map, rules and normal stock, resumed the
first snapshot, advanced 1,468 ticks with no commands and compared its
typed checkpoint with a separate restoration of the later slot. They
matched exactly. These slots and the driver are outside the repository.

The M011 release produced fresh MISS200 settlement v1 and Roman I v2
files in isolated state directories. M012 restored ticks 6 and 9 respectively,
wrote a second slot while paused with byte-identical contents in both
cases and continued. An older campaign with an active survey is covered by
a separate migration fixture. It can replan travel and renew sign lifetime.
The pending-road v3 checks remain. [New state requires v4](NATIVE_SAVES.md#player-interaction-extension-v4).

## Release sessions and sound

Tests used X11 in isolated Xvfb displays, private state and configuration
directories, xdotool keyboard and pointer events and SDL dummy output.
The original installation and SoundFont were read in place. The normal
launcher session went from the German desktop into free play and back to
the desktop. The AKARTE07 continuation used the resulting game checkpoint
with the standard `--load` path. No diagnostic road, attack or field
shortcut was used for these sessions.

* **KARTE01.** Tested V through all five levels, window dismissal and
  pause. Saved and reloaded at tick 2,975 at 16×. The woodcutter continued
  harvesting. The road disappeared at tick 3,393 and HQ helpers increased
  from 59 to 60 by 3,422, before the next ordinary helper pulse at 3,599.
  The two flags remained with no road between them.
* **AKARTE07.** Started via Freies Spiel → Szenario → Alte. Four road
  segments and five flags, then a paused load at 1,965 and another
  checkpoint at 5,469. Restoring that same checkpoint with the sprite fix
  showed mineral signs in the west and groundwater in the east.
  Built a coal mine at (6,54) and a guardhouse to the east. Raised
  interior occupation from 10% to 100%. The guardhouse panel showed three
  soldiers. Connected the smelter and iron mine. Saved and reloaded at
  18,138 with three finished buildings. The fourth finished at 18,671.
  In the first continuation the metalworks returned eight tools by
  32,130. Mine food ran out. This run also tested demolition of a
  shipyard placed while identifying the bakery icon.
  In a second continuation from 18,138, stopped the coal mine and used
  the mill (15,51), well (11,54), bakery (14,54), farm (16,48) and
  metalworks (9,51). Building the well split a staffed road. With no
  food left at HQ, the restored supply produced bread and the iron mine
  began delivering ore. At 32,269 all nine workplaces had staff, with
  217 deliveries, five bread produced, four new ore, 19 iron, nine tools
  and no ware past the 2,400-tick threshold. Processing used both starting
  inventory and new supplies. The mill and smelter were waiting for more
  grain and ore respectively. The status shows total output, not the
  provenance of each item.
* **MISS200.** Opened Roman I with the launcher, acknowledged the diary and
  used the newly connected southeast flag. The scout button became available
  after the gate cleared. Saved at 4× and tick 469, then restored that tick.
  The southeastern shore emerged from black before tick 707. Further
  exploration was visible by 1,584 at 16×. The OPL2 mixer remained active.

The KARTE01 session used FluidSynth with the user's external SC-55 bank.
The mixer produced 2,370,048 frames, 4,629 nonzero blocks, 110 effects and
3 suppressions. Four callbacks were late, with a 12,798 µs peak. At
256,000 frames per installed backend test, OPL2, OPL3 and FluidSynth had
nonzero output. The no-music backend returned silence. At the same paused
tick, M012 wrote exactly the same MISS200 snapshot with audio on, volume
zero, `--silent` and an unavailable SDL device. SHA-256 at tick 4 was
`31a083edc80167bdd08a59e7709136f5c3dce0befcd9677ff08998fd82f71245`.
The extended 16× OPL2 run processed 2,971 effects
and suppressed 1,332. Fast-forward can omit cues.
These tests verify output buffers and state independence. They cannot
establish speaker audibility, sound quality or real display latency.

## Headless measurements

All README examples ran successfully, including the nineteen short campaign
starts. Measurements are individual runs on the test host with other checks
active. They describe this build and are unsuitable as acceptance thresholds.

| Workload | Measurements |
|---|---|
| Linked mills, seed 1234, 100,000 ticks | 576 flags, 1,104 staffed roads, 1,213 peak workers, 46 of 100 mills built, 1,160 deliveries, 109 exchanges, 418 flour stored, 204 deliveries in the last 10,000 ticks. Zero wares stalled past 2,400 ticks. |
| Same run | Tick p50/p95/p99 of 0.557/1.838/3.765 ms. Route probes 1.122/5.629/6.814 ms. 61,885 expansions, 13,548 KiB peak RSS. Twenty save checks. Last round trip 385,565 bytes in 17.078 ms. Total 77.06 s including validation. |
| Roman II, 100,000 ticks | 27 ready rival buildings, 50 workers, zero rejected sites, still playing. Tick p50/p95 of 6.246/26.884 µs. |
| Installed AKARTE07 plan, 50,000 ticks | 53 extractions, first tool home at tick 6,284, first meal at 7,629. Tick p50/p95 of 1.727/7.437 µs. |
| Clustered timber cancellation | 15 flags, 22 roads, ten sites, 39 fresh boards stored. Tick p50/p95 of 2.751/6.902 µs. |
| CPU viewport | Stationary desktop median 2.15 ms. Scrolling seven pixels with construction aid median 5.46 ms and p95 16.71 ms. |

The large workload takes time to staff its network. Only four deliveries
were recorded through tick 40,000. It does not show completion of all
construction, large synchronized evacuations or thousands of scouts.

## Integrity and remaining limits

The working-tree inventory covers tracked and new source and documentation,
including the permanent primary and secondary reference policy in AGENTS.md.
No dependency or lockfile change. The distribution flag stays disabled.
The 132-file audit excludes Git internals and Cargo output. It checks paths,
types, UTF-8, symlinks, credential patterns, embedded data, links, exact
file hashes and normalized four-line source excerpts. It compared 321
reconstruction files, 1,635 client files, 190 library files and 364 game
files. The flagged numeric runs are references to external interface
icons and text, plus an existing synthetic control-flow test for XMI.
No game resources, local saves, screenshots, banks or reference sources
were found in the project contents. Pattern checks cannot certify legal
provenance. Public licensing and redistribution still require review.

See [known issues](KNOWN_ISSUES.md) and [D54–D60](DEVIATIONS.md) for
limits on evacuation, fog, combat, the fleet, presentation and diagnosis.
M013 remains unstarted.
