# M013 · Conquest, combat and physical occupancy

**25 December 2026. M013 remains open.** Use the German 1.51 installation
and an external, read-only copy of Roman II number 12, tick 49,396 for
the private scenarios. No saves, captures, extracted scripts or
upstream sources belong in the repository.

## Defect and ownership transition

The original native conquest changed the territorial source and kept
occupying ranks against a coordinate. It left the workplace and the
entrance in the losing economy. The renderer could draw a surviving
enemy structure on land the winner's site query considered clear. This
explains both the unresponsive building and the build markers reported
on MISS201. Suppressing markers would still allow overlapping orders.

1. Keep the occupied post's influence through the fight. At successful
   entry call `Campaign::transfer_post` in `src/logistics/campaign/army.rs`.
   Use the old settlement's map to withdraw incoming troops, detach
   the workplace, cancel deliveries and remove the junction. Route
   interrupted workers into recovery. Count wares destroyed at the
   removed junction as losses. Preserve stock inside the surviving house.
2. Install a fresh local entrance at the same southeast vertex via
   `Network::captured_entrance` and `attach`. Register the real workplace
   and the occupier's rank in the new economy. Recompute claims and
   remove affected connections on lost or newly contested ground.
   Preserve the builder for national architecture. Use current control
   for flags, settings, statistics and access. A reconnection requires
   the player or planner to build a legal road.
3. `Campaign::sync_occupancy` projects physical obstructions across
   settlements. `Queries::object`, `occupancy`, `site`, entrance checks,
   military spacing, road edits and `Logistics::check_site_rules` share
   those facts. The owner alone can resolve a local entrance ID.
   Rebuild projections on restore. Keep the center unavailable while
   fire or ashes remain. Ordinary demolition clears the capture records.

See [source evidence](ARCHAEOLOGY.md#m013--physical-conquest-combat-scripts-and-observation),
[architecture](ARCHITECTURE.md#m013--one-physical-map-across-settlements)
and [v9 saves](NATIVE_SAVES.md#combat-extension-v9).

## Interactive checks

**Direct DOS comparison.** On an isolated copy of German Gold in DOSBox,
open the lens in Aktionsfenster and choose the observation action.
The 262 × 192 Beobachtungsfenster opens in the upper left with zoom,
follow, center and resize controls. The supplied 640 × 480 DOS attack
image shows the lens immediately beside the swords and the full strong
soldier. The local DOS saves did not provide a synchronized version of
the private native battle. Treat the combat sequence as source and
native evidence only.

**Native release.** Use `--silent --resolution 854x480 --fullscreen
--scaling sharp --load "$S2_DISPATCH_SAVE"` on the release executable.
Tested under isolated X11 (Xvfb 1920 × 1080), with disposable state
and config directories. Keep the private input untouched.

* Pan to (36,31). Check the lens beside the swords, open observation
  and close it with the right button. Reopen attack, switch weak and
  strong, select two troops and click the red swords. Check that the
  full soldier in control 12 fits. The separate options crop is unchanged.
* Follow the marching column and watch the defender leave. In one
  25-frame capture, samples 8, 11, 14–20, 21 and 23 respectively show
  approach, emergence, exchanges, the fall and blue possession. These
  are sequential X11 samples, not fixed simulation frame numbers.
* Turn on helpers with Space. The conquered house lacks a build mark.
  Clicking opens **Baracke** with two soldiers. Its gate is blue and the
  old connections are gone. Neighboring lost workplaces burn.
* In a separate mouse run, start a land road from the new gate to a
  reachable blue flag. A blocked attempt left the network unchanged.
  The successful road took the count from 116 to 117. A carrier walked
  on it. Reopen the post, switch coin delivery off and on, save with F2
  and reload with F1. The disposable save at tick 58,093 had one link,
  two generals and coin delivery enabled. A private headless continuation
  with the earlier development build checked 50 round trips at
  2,000-tick intervals through tick 158,093.
  It retained that link and both generals.
* Repeat the single-target capture on the release build. F2 and F1
  recorded and restored tick 51,174. Then start a new session from the
  frontier. Send one strong soldier apiece to (28,22), (33,27) and
  (36,31) with the mouse. All three changed hands. Connect the last
  entrance to (26,40). With **Militär** and **Baracke** side by side,
  lower the last occupation slider one step. The second soldier leaves.
  Raise it and observe the second position fill again. Switch coins
  off and back on. Save and reload at tick 57,270, pan back to the
  frontier and inspect the same house. A further 100,000 headless ticks
  with 50 full checkpoint comparisons retained its road, two generals
  and enabled coin setting.
* Both generals were at maximum rank. For a promotion check, start again
  from the same Roman II frontier. Choose the weaker soldier button and
  two attackers at (36,31). This run left a general and a private in
  the conquered post. Disable coins and join (26,40) to its entrance
  (37,32). Re-enable coins with the barracks open. The live window
  showed the coin fill, disappear and the weaker sword change.
  Reload the second snapshot with F1 during transport. Pan back and
  reopen the occupied post. The link, incoming delivery and two ranks
  were preserved.

| Tick | Evidence from the mouse session |
|---|---|
| 51,003 | One connection, coins disabled, none stored or incoming |
| 51,728 | Coins enabled. Worker 638 carried ware 2116, a coin addressed to the captured gate |
| 53,726 | First promotion complete. Worker 642 carried the next coin |
| 57,101 | Second soldier at rank 3 |
| 58,803 | One coin in stock, second soldier at rank 3 |
| 59,946 | After reloading the in-transit save, both soldiers at rank 4, no coin left |
| 61,954 | After lowering and raising frontier occupation, a private filled the second place. The same gate has one link and accepts coins |

Continuing the 51,728 snapshot headlessly gave equal full checkpoints
at the next four saves, including 59,946 after the desktop reload. The
four promotions occurred at 52,955, 54,971, 56,987 and 59,003. These are
measurements from this settlement. At that point the military settings
change introduced new commands. The open barracks showed the departing
general and the replacement private. Loading the 61,954 save via F1 and
clicking the same post again showed the general and private, the blue
entrance and its road. This run began with an established frontier.
A fresh game from the first HQ remains a separate check.

## Automated checks

| Scenario | Evidence |
|---|---|
| `three_sides_share_a_single_footprint_across_recapture_and_fire` | Synthetic fortress, sides 0 → 1 → 0 → 2 → 0. Check each local topology, old flag invalidation, gate ownership, center and three footprint vertices, military proximity, rejected construction and flag and road edits, two stored coins, unrelated road survival, demolition losses and clearance over 2,400 ticks. This directly exercises ownership transitions independently of winning a duel. |
| `reconnected_post_buys_coins_and_reinforces_from_the_new_owner` | Recapture, construct six legal road steps to HQ, leave coins disabled until tick 500, then enable. Over 6,500 ticks observe a carried coin, a promotion and reinforcements. Reconcile all four coins. |
| `explored_barracks_mouse_sortie_and_general_transfers_across_speeds` | At 1×, 2× and 4× compare equal checkpoints through 1,200 ticks. Resume on the march, during a fight and after conquest. Reopen the workshop, reject an overlapping fortress through a scheduled command. The first run yielded 51 distinct gate crops with ready, strike, hit, parry, miss and fall poses. Collected cue IDs 51, 53, 54 and 55. Rendering left checkpoints unchanged. |
| `simultaneous_frontier_attacks_restore_and_account_for_both_sides` | Order one soldier each against (28,22), (33,27) and (36,31) in the same tick. Restore every 11 ticks during the fighting. Weak preference lost one attacker and took two posts. Strong preference took all three. Check the home troop total, losses on both sides, building statistics, gates and exclusive registration. Then join the captured gate (37,32) to (26,40) on the strong branch. Resume while a coin is physically carried to the post. Follow the reinforcement through ranks 0–4 by tick +15,000. These are fixture outcomes, not balance rules. |
| Existing military suite | Includes intercepted marches, interrupted rival reinforcements, occupation priority, promotion, HQ defense, casualties, inactive sides and territorial changes. |

### Additional Free Play checks

On Der Ring, use four active seats, the first four leaders in order,
human seat one, high stock, fixed starts, no alliances, open map and
seed 1234. In a separate release probe the first three orders appeared
at tick 15,803. At 16,543 the restored opponent had lost its two-stone
demolition ledger. The old payload encoded identical bytes for both
states. Compare the full typed checkpoint as well as future orders.
`free_occupation_keeps_rival_losses_in_the_first_frontier_battle`
repeats that restore and compares continuation through 20,000.

A longer probe revealed two further causes of idle columns. Soldiers
at (65,105) and (66,105) each needed the other's occupied node. A later
dispatch also reached (70,92) before its queue leader, preventing that
leader from ever reaching the gate. The regression
`first_gate_arrival_and_crossing_columns_do_not_lock_each_other_out`
checks alternate routing, no movement during retries, immediate gate
priority and preservation of an interceptor's target.

The original native run still had 63 orders at tick 40,000. With
the corrections the peak was ten concurrent orders and none remained
at that checkpoint. The session was still playing at tick 110,000.
Count each transition from no active orders to one or more as a new
episode. Six occurred. At every 10,000 ticks, every multiple of 491
with active orders and the end of each episode, encode, decode,
restore, compare full checkpoints and continue from the restored state.
All 62 comparisons passed. Changes to movement also changed casualty
counts, so use the same build when comparing replays.

### Rendering baselines

The old timber and food-economy frame checks failed after adding the
door overlay. A disposable build reverting just that overlay reproduced
all 19 prior checks. Changed timber ticks were 1,149 (unstaffed
woodcutter), 2,637 (unstaffed sawmill) and 3,213 (sawmill crossing).
Changed economy ticks were 6,500, 15,000 and 50,000, including the late
mail variants. Only those native hashes changed. The independent economy, command,
redraw and replay assertions remain in place.

## Outstanding comparisons

* Match identical DOS ranks, approach directions, frame timing, script
  tails, national colors, shadows, overlapping soldiers and entry
  thresholds. The X11 run was silent. Cues were checked in rendering,
  without a matched audible DOS fight. A skipped presentation frame
  at high speed can miss a cue.
* Check changes to the chosen defender during a duel, opposing columns
  meeting on a narrow approach, and unusual worker or cargo reservations
  on contested gates. Ordinary soldiers in marching orders use rank
  records. Following an individual across all identity changes is open.
* See [HQ destruction and evacuation](M013_RECONNAISSANCE.md) for the
  follow-up native and DOS checks. Check old claim-only saves
  with conflicting construction and multi-party recaptures in live play.
  The multi-side ownership test deliberately isolates transfer from AI.
  Free Play startup, autonomous combat, development, goals and restoration
  were exercised. A matched player-controlled, multi-civilization Free
  Play conquest is still outstanding.
* Review [the autonomous planner](KNOWN_ISSUES.md#m013--captured-posts-and-the-computer-player)
  separately. Broader navigation and movement remain deferred to M014.
