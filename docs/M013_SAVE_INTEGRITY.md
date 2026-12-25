# M013 · Save integrity and survival after headquarters loss

25 December 2026 · German Gold V1.51 · Linux x86_64 · M013 remains open.

## The first bad tick

**Reproduced from the supplied save.** The private slot and its sidecar
matched MISS201.WLD, save 17, tick 53,567, v9, 279,370 bytes and payload
CRC32 `89e39c5e`. All game sessions used copies with isolated XDG state
and configuration. Compared both originals with those copies and the
initial SHA-256 digests after testing.

1. Resume Roman II. An immediate save was valid. Simply advancing 3,000
   ticks also worked. For the failing branch schedule one strong soldier
   against the barracks at (39,17) for tick 53,568.
2. At 54,172 the save still restored. A board from the sawmill was on the
   way to the Nubian HQ. It occupied slot zero of the woodcutter entrance
   at (42,18), rival flag 2. Its ware ID was 716.
3. At **54,173** the attacker took the barracks. Territorial loss exposed
   the catapult at (41,16), the woodcutter and the forester. The Nubian
   economy went from 19 buildings to 15. The HQ was still standing.
4. `Logistics::lose_junction` removed the physical queue and accounted
   for the lost lot. Normal pickups update the freight waiting cost.
   Bulk removal skipped that update. The serialized routing state still
   counted one waiting lot each at flags 2 and 11. Only 11 still had one.
5. The snapshot encoded and decoded. It failed during the preflight
   **restore** in `Files::save`. `Campaign::rebind` validates the rival
   economy. `Logistics::validate` compared actual slots with
   `Load::consistent` and returned `invalid routing load`. The UI mapped
   the error to “Ungültiger Spielstand”. This happened before writing
   either the previous-slot backup or the new file.

The fix in `src/logistics/recovery.rs` clears the removed flag's waiting
cost during removal. Other queues, ownership and recovery rules are
unchanged. All saves still have to pass the same validator. This pass
adds no layout, mission exception or repair on read. Existing valid v9
saves resume. The existing v10 extension represents HQ loss and escape.
Saving can occur on either side of the territory update, which is atomic
within one tick.

The old evacuation test destroyed a populated depot without a loaded
outlying flag. Earlier capture checks also missed the short queue lifetime.
Six attackers from the same save reached the site on a different tick
and did not reproduce the original queue mismatch. Varying the start time
also reproduced the defect at other ticks. The corrected run restored
successfully on every tick checked from 54,057 through 54,417.

## Script, dialogue and pending work

The German `DATA/MISSIONS/MIS_0001.RTX` requests Nubian building 31 at
(41,16). `game/missions.cpp:213–221` handles SET_HOUSE by requesting
a building there. The site has a scripted position and may still need
workers and materials. The computer planner did not choose that location.
Exploring the coordinate triggers event 20 and Octavius text 16. Owning
it triggers event 21 and permits building catapults. The gateway at
(48,9) has its own events 30, 99 and 98.

The player save had already acknowledged text 16. Event 21 was pending.
Permission changed on annexation while the last diary text remained 16.
The diary and mission graph have no persistent dependency on a live
launcher. A separate disposable native mission input moved just the
exploration trigger to the starting HQ. Save/restore matched before
the entry, with text 16 open at tick 33 and after acknowledgement at 34.
This was a controlled test of diary persistence. An unmodified earlier
save from the same playthrough was unavailable.

The failing state was the rival freight queue. No evidence implicated
the AI site list, pending defence, projectile, occupation, fire, skeleton
or diary records. An independent Free Play test removes an ordinary
catapult and then its loaded entrance while a real shot is pending.
The detached queue is empty, the loss is recorded once, the in-flight
shot retains its destination and side, and restoration across impact
matches uninterrupted play. The ordinary demolition and forced junction
removal are separate operations in this test.

## Original rules and the HQ entrance

**Reconstructed behavior.** `game/houseaimer.cpp:87–97` transfers an
ordinary garrison but removes an enemy HQ. `trans.cpp:827–836` and
`buildings.cpp:393–605` trace the removal, evacuation, inventory loss and
release of influence. `owner.cpp:829–1015` protects manned posts,
reapplies nearby claims and then examines flags, buildings and roads
on foreign or border land. `trans.cpp:273–322` removes incident links
with the flag. Supply connectivity is absent from the influence test.
A protected ordinary flag can remain with or without a road after its
building vanishes. An unprotected flag loses its links. No separate
global sweep of every flag on a player's defeat was established.

**Direct DOSBox comparison.** Ran the installed German executable in an
isolated copy. To make an encounter practical, moved the Roman start to
(38,21), substituted 20 generals for the starting privates, left the
Nubian side one private and enabled the fortress for setup. Kept the
Nubian HQ, catapult and original event coordinates. Saw the contact and
catapult diary entries. Built and linked a Roman barracks, waited for
two soldiers, maximized the sortie setting and sent one attacker.
The entrance went white on entry. The HQ burned, its entrance flag and
roads disappeared, and numerous inhabitants emerged and dispersed.
The Roman mission remained active through deaths, bones and the ash
stage. This side had no observed surviving military cover at the gate.
A separate DOS comparison of voluntary Lagerhaus demolition in
`M013_RECONNAISSANCE.md` retained its flag.

**Requested exception.** Native hostile HQ destruction always removes
the HQ gate and incident links, even under overlapping friendly influence.
The source land test would appear to allow an interior gate to survive.
The overlap case has no direct DOS confirmation. Ordinary store and
workplace demolition retain their separate flag rules. The native
influence algorithm also uses strength and incumbency where Gold
orders overlapping sources by occupation. A closely contested border
can differ.

## Territorial survival and objectives

The old native check marked a side defeated as soon as its last store
disappeared. The claim builder skipped defeated sides, suppressing the
very garrisons that should have retained the land. The revised check
recognizes completed buildings. The HQ stops projecting immediately.
Occupied barracks, guardhouses, watchtowers and fortresses continue to
project independently. Existing harbor influence is retained. The claim
pass determines newly exposed objects before the final survival check.
No road or store is required to maintain a stationed garrison.

Stored wares are charged once. Live reservations are cancelled or
reassigned, and loads outside the HQ retain their own physical lifecycle.
The lost entrance is a separate destruction location for goods waiting
there. Workers keep their jobs and ranks, seek surviving stores and can
wander and die without one. A remaining warehouse or harbor can become
the planner's supply base. This does not redesign its construction list.

**Game modes.** `game/trans.cpp:1121–1133` and
`game/playerst.cpp:299–310,425–510` separate three checks.

* Roman chapters evaluate scripted objectives every 20 ticks. The loss of
  the enemy HQ alone does not unlock the Roman II gateway.
* World maps check opposing HQ counts every 160 ticks. The native player
  loses on human HQ loss. The original source also calls MissionDone
  when a computer wins. Native defeat deliberately avoids that unlock.
* Free Play checks the selected goal every 160 ticks. Domination counts
  remaining non-allied completed buildings, separately from construction
  sites. The land goal uses territorial shares. No-goal play has no
  score threshold.

The native inactive-side bit after losing all completed buildings is an
interpretation of those totals. Exact DOS elimination notification timing
and all multiplayer edge cases remain open. No retroactive restoration
of buildings already lost in old sessions is attempted.

## Reproductions and results

**Second branch of the private save.** Send six strong attackers at
53,568. The first annexation occurs at 54,141. Order one soldier against
the now-visible HQ (44,11) at 54,290. It falls at **54,450**. The fire
occupies the footprint and there is no gate or incident road. Over 200
people are at the HQ location. The side has no store. Seven occupied
barracks and seven other buildings retain their claims and entrances.
They include a sawmill, woodcutter, quarry, farm, well, mill and fishery.
Attack (47,18) at 54,511 and observe that separate capture at 55,244.
Roman II stays in play.

Set `S2_DATA` to the installation and `S2_DEFEAT_SAVE` to an isolated
copy of exactly the stated fixture before running the first command.
No private input is bundled.

```sh
cargo test --release --locked --lib miss201_capture -- --ignored --nocapture
cargo test --locked --lib free_play_ -- --nocapture
cargo test --locked --lib defeated_hq_evacuates -- --nocapture
```

* Both private branches compare repeated restoration from a fresh mission
  base with uninterrupted runs through 3,600 ticks. Checkpoints include
  combat, the last tick before capture, the first tick after, evacuation,
  fire and clearance. A separate longer campaign probe exercised further
  attacks and checkpoint restoration over 15,500 ticks.
* Three-player Free Play covers two disconnected military positions,
  a protected sawmill, a farm site, a retained secondary road and a
  woodcutter exclusively on former HQ land. Only the exposed woodcutter
  burns with the HQ. Repeat with no store, a warehouse or a harbor.
  After 600 ticks the two posts remain targetable and all three displaced
  bakers have reached the surviving store when present. Its starting
  nine boards survive while the twelve HQ boards are lost. Another
  opponent retains its HQ. The harbor uses a prepared inland footprint
  to test storage independently of coast placement and shipping.
* The isolated 256-resident case covers fire, wandering, deaths, skeletal
  remains and clearance. A former entrance can receive bones once its
  flag is actually gone. A live flag still excludes bones.

## Fullscreen, sound and uniforms

X11 automation used a private 1920 × 1080 virtual display, fullscreen
854 × 480 with sharp scaling, the release binary, normal save/load
controls and private slots. The earlier binary rejected tick 54,188.
The corrected release saved and reloaded the following states.

| Tick | Check |
|---|---|
| 53,573 | First manual save and reload after opening the supplied save |
| 54,188 | Same post-annexation tick as the UI failure |
| 61,388 | 15-minute autosave after 7,200 logical ticks, loaded from its own row |
| 54,463 | HQ fire and evacuation, paused, normal speed |
| 55,457 | Later evacuation branch at 16×, reloaded and resumed |

Compared the actual two pairs of slot files by replaying from the earlier
one through the later save tick with the normal saved-mailbox transition.
Both matched and remained identical another 512 ticks, to 61,900 and
55,969. The UI was exercised under Xvfb. During concurrent compilation
one 16× sample ran at 67 ticks/s with debt retained. This is a functional
test, with no inference about sustained physical-display performance.

**Warning.** The native file error issues cue 59 once. German
`include/sound.hpp`, `game/gamefile.cpp:376`, `game/gamemenu.cpp:980` and
`game/sfx.cpp:18,112–123` confirm SND_REFUSED and SOUND.LST entry 109.
The installed sample is 1,127 bytes at nominal 8 kHz, level 100,
variation 5. Repeated the same paused UI operation on both releases
at tick 54,190 with effects at 127, music off and the SDL disk driver.
The failed run played nine effects in total and the corrected one eight.
Only the failure had a final isolated burst matching all 6,762 stereo
frame positions of the nominal refusal waveform on the inspected channel.
Peak magnitude was 25,398. Neither capture hit a signed 16-bit limit on
that channel or reported late callbacks. The mixer test rejects an
immediate duplicate start. No evidence of doubled playback or clipping
in this case. No volume change was made. Physical speaker behavior was
not measured.

**Defenders.** The old walker lookup always read the first nation's
JOBINFO. It now selects the figure owner's national body, independently
of who built the doorway. The separate combat sequence already used
the participant's nation. The private test observed Nubian cast 9,
nation 3 for all 16 exit phases and 216 defender combat frames across
the two branches. The installed-asset test checks all four nations,
five ranks, six directions and eight phases, 960 walking poses.
These are data and dispatch checks. Exact visual alignment of every
nation's duel against matching DOS frames remains unverified.

## Verification and release

The native executable is `target/release/settlers2-rs`, 5,655,040 bytes.
Its SHA-256 is `9b057dfd6da46e7c29d151110ab2cf6f17ff58cb34bec4d46d7e3c23853847d1`.
It reads the player's own installation. The installation tests use external
`S2_DATA`, `S2_SOUNDFONT`, `S2_SOLDIER_SAVE`, `S2_DISPATCH_SAVE` and
`S2_DEFEAT_SAVE` inputs. Use isolated XDG configuration and state directories.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked --no-fail-fast
cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture
cargo build --release --locked
S2_LARGE_SOAK=1 cargo test --release --locked --lib -- congestion_soak linked_mills --include-ignored --nocapture
S2_SESSION=2 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign
S2_FREE_TICKS=100000 cargo test --release --locked --lib free_settlements_resume_and_develop -- --ignored --nocapture
target/release/examples/campaign
```

All three long runs completed 100,000 ticks each. Times are local
measurements and can vary with host load.

* The linked mill test ran 576 flags and 1,104 roads with 1,212 peak
  workers, 46 of 100 sites completed, 1,170 deliveries and 424 flour in
  storage. Twenty snapshots were checked. At the end no shipment had
  stalled for 2,400 ticks. Median, p95 and p99 tick times were 0.595,
  2.201 and 4.080 ms. The congestion recovery test also passed.
* Roman II remained in play with 28 of 28 AI buildings complete, 51
  workers and zero rejected commands. Median and p95 tick times were
  14 and 93 microseconds. The shorter campaign audit restored snapshots
  on all ten Roman chapters and nine World maps at 160 ticks with no
  rejected commands.
* Der Ring restored and continued with three computer opponents. They
  had 36, 55 and 60 buildings and 73, 116 and 125 workers respectively.

Formatting, strict Clippy and the locked release build passed. The
default run passed 260 tests with 97 opt-in cases. The final release run
passed **357 tests with none ignored** (281 library, 48 desktop, 27
installation and one routing). With 256 evacuees over 2,723 ticks, the
median tick took 5.77 microseconds, p95 370 microseconds and the slowest
35.10 ms. Peak sampled skeleton occupancy was 212 tiles.

The working tree audit found no player saves, proprietary assets or
matching reference source files or four-line source excerpts. Two UI
resource ID lists and a synthetic parser input were reviewed manually.
The player's original slot and its metadata still matched the initial
digests and the untouched copies. M013 remains open.
