# M013 · Follow-up attacks

Native Linux verification on 29 December 2026 against `cb06c1e` with
the follow-up patch and review fixes. See the [German Gold handlers](ARCHAEOLOGY.md#follow-up-orders-and-the-soldiers-at-the-door),
[conquest checks](M013_CONQUEST.md) and [deliberate differences](DEVIATIONS.md#m013--conquest-and-engagement-timing).
M013 remains open for the outstanding DOS comparisons.

## Player workflow

1. Click an explored, occupied enemy barracks. In **Aktionsfenster**
   select the quantity and rank preference, then click the crossed swords.
2. While the soldiers march or fight, click the same barracks again.
   The available count uses the current roster of each eligible post.
   Each order leaves a defender on duty. If the count reaches zero,
   check again after replacements arrive.
3. After capture, click the barracks to inspect its garrison. Connect
   its new flag to your own roads for supplies.

Only the human player may add to an existing attack by the same side
against the same defender. A computer order, including one issued for
slot zero, still rejects a target under attack. Unrelated targets retain
their order. The existing native distance, per-source rounding, percentage,
route and rank rules apply on every dispatch.

The quota already sets aside one soldier per post. During a counterattack
the gate fighter fills that place. For example, with five soldiers on
the roster, a short route and a 50% setting, two may leave even when
one of the five is fighting at the gate. The fighter keeps their rank
through training and changes to the defense preference.

## Reproduce the checks

Run from the repository root with the [installation variables](../README.md#verify).
The first command needs no game data. Set `S2_DEFEAT_SAVE` to a private
copy of Roman II at tick 53,567, payload CRC32 `89e39c5e`. For the last
two checks use `S2_DISPATCH_SAVE` at tick 49,396, payload CRC32 `d87cf08a`.

```sh
cargo test --locked --lib follow_up
cargo test --release --locked --lib mouse_follow_up -- --ignored --nocapture
cargo test --release --locked --lib explored_barracks_mouse_sortie -- --ignored --nocapture
cargo test --release --locked --test installation simultaneous_frontier_attacks -- --ignored --nocapture
```

The [portable tests](../src/logistics/campaign/army/combat/follow_up.rs)
account for each home rank across dispatch, the warehouse debit, travel,
a second order, save and restore, and capture. The first replacement
leaves before any casualty. The tests also alternate targets, defend the
source while sending another soldier, change rank preference during a
duel, and race a warehouse dispatch against the final place at a
reconnected barracks. An excess marcher returns at the gate. The
[order tests](../src/logistics/campaign/army.rs) cover over-quota
rejection, computer orders and the separate HQ destruction path.

The [installed pointer test](../src/render/interface/concurrency.rs)
issues two one-soldier orders at (39,17). The second is saved pending
during the gate duel, then applied at tick 54,017. The original and
restored runs agree through occupation by both soldiers at tick 54,609.

## Computer counterattacks

Run `cargo test --release --locked --lib free_occupation_keeps -- --ignored --nocapture`
with German Gold. Use the existing Der Ring setup with four active
seats, human first, high stock, fixed starts, open map and seed 1234.
An intermediate change deducted the gate fighter twice when calculating
the quota. It suppressed a two-soldier counterattack at tick 18,521
from (65,98) and (69,91) to (54,109). The latter source was defending
its gate. Keeping the original quota and reserving the rank at selection
restored this order without changing the planner or the test deadline.

For an independent comparison, record the ordered list of attackers,
defenders, origins, targets, ranks and exchange states after each tick
where that list changes. All 1,949 changes matched unpatched `cb06c1e`
through the first rival demolition loss at tick 28,326. The existing
test also checks a save on the loss and 4,000 ticks of continuation.

## Native release and continuation

The native release ran with the German Gold profile under Xvfb at
854 × 480 with MIT-SHM and sound disabled. For each Roman II copy
use a separate state directory, choose **Letztes Spiel fortsetzen**
and open **Landkarte**.

**Orders during the march.** From tick 49,396, center on (36,31).
The first attack window showed 1/10. After sending one general it
showed 1/9. Send one more strong soldier and one weak soldier in
separate orders. The save at tick 49,473 held two generals and one
private in the column. The post changed hands at 49,889. By tick
50,313, two generals occupied the barracks, the private was returning
at (21,40) and the attacker had no losses. A separate 840-tick replay
from the marching save matched the final save byte for byte, payload
CRC32 `885535a4`.

**Order during combat.** From tick 53,567, center on (39,17).
The attack window showed 1/6 on the first opening and 1/5 on
reopening during the march. Use **V** to cycle through 16×, return to
1× during the gate fight and order one more strong soldier. Use **P**,
**Ctrl+S** and **Ctrl+O** to save and reload during the fight.

| Tick | Observation |
| --- | --- |
| 54,122 | Saved and reloaded with two generals. One fought at (40,18) and the other marched from (19,47). Payload CRC32 `2c0f2a2d`. |
| 54,153 | The headless continuation recorded transfer of the barracks. |
| 54,790 | The **Baracke** window showed both soldiers. One general was the resident and the other was the additional rank. No active marches remained. |

Advancing the mid-fight save 668 ticks with no commands and encoding again
matched the final graphical save byte for byte, payload CRC32 `ae8970ba`.
The session returned to the launcher and exited normally. Both the
source copies and generated saves stayed outside the repository.

**Final release repeat.** The same mouse workflow saved and reloaded
at 54,115 (payload CRC32 `e0058f7e`). The first general fought at (40,18)
while the second marched at (20,48). The barracks changed hands at
54,175 and showed both generals at 54,791. The 676-tick continuation
matched the graphical save byte for byte (payload CRC32 `ccb5afef`).
The game exited with status zero. The final build also reproduced the
two earlier native continuations above.

## Interleaved order stress check

A separate local replay started at tick 53,567 with seed 1234 and ran
2,400 ticks per preference. Let A, B and C be (39,17), (31,18) and
(40,23). At relative ticks 1, 80, 270, 410, 510, 640 and 750, schedule
one-soldier sorties in sequence A B A C B A C B C A. Save and resume
the comparison run before step 1 and every 37 steps thereafter, after
scheduling any orders for that step. Compare both checkpoints at
each resume and at the end. Check each post's capacity every tick.

Both preferences accepted 25 of 70 orders, peaked at 17 active soldiers
and cleared all marches after step 1,230. The 65 restores per preference
matched uninterrupted play. Final payload CRC32 values were `80dfef91`
for strong and `240cceee` for weak. These are fixture observations.

## Verification commands

Use the [README check list](../README.md#verify) for the environment,
examples, extended freight tests, rendering checks and 100,000-tick
Free Play and Roman II runs. The standard checks for this change are

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --release --locked -- --include-ignored --nocapture
cargo build --release --locked
./target/release/settlers2-rs --resolution 854x480 --fullscreen --silent
```

Formatting, strict Clippy and the release build passed. The executable
SHA-256 was `da3ef9a87e1809cdafc6fae01d6bddb52e24cfb1b8210fa76353662e2500d276`.
The portable suite passed 500 tests with 195 opt-in checks ignored.
The installed release suite reported 605 library, 58 binary, 31
installation and one routing test passed. The runs used German and
English data, the optional sound bank and private copies of the
campaign saves. The optional Roman IV trade, archipelago and
direct-service copies were unavailable. Four tests returned early
without those three fixtures.

The README examples and extended maritime, congestion and freight checks
passed. At 100,000 ticks Der Ring had 58, 55 and 61 buildings across
the three computer settlements. Roman II had 27 ready rival buildings,
50 rival workers and zero rejected commands. The linked-mill run
completed all 100 sites with 1,104 staffed roads and no stalls of
2,400 ticks. OpenGL readback passed under Xvfb with llvmpipe. The
frame matrix, five-speed run, movement and rendering profiles and
frame-cost examples also completed successfully.

## Limits

No new direct DOS comparison was made. Exact arrival order and timing
and simultaneous entry during reconnection remain comparison points.
If an older save lacks the gate fighter's rank, the simulation falls
back to the current defense preference. Individual identities across
equal-rank substitutions remain outside the native rank model.
