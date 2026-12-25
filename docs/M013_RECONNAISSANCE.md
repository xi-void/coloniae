# M013 · Garrison strength, evacuation and skeletons

25 December 2026. This follow-up covers the map presentation, storage
destruction and casualty lifecycle. The wider M013 campaign review remains
open. See [source evidence](ARCHAEOLOGY.md#m013--pennants-evacuation-and-bones),
[architecture](ARCHITECTURE.md#m013--visible-strength-and-the-last-depot)
and [deliberate differences](DEVIATIONS.md#m013--pennants-and-storage-loss).

## Reading a post

Count soldiers **inside** a finished post. A post under construction or
with no stationed soldier flies no garrison pennants. Each number in a
row corresponds to the next occupation, starting at zero.

| German building | Occupation | Pennants |
|---|---|---|
| Baracke | 0–2 | 0, 1, 2 |
| Wachstube | 0–3 | 0, 1, 2, 3 |
| Wachturm | 0–6 | 0, 1, 2, 3, 4, 4, 4 |
| Festung | 0–9 | 0, 1, 2, 3, 4, 4, 4, 4, 4, 4 |
| Hauptquartier | Every stock and reserve level | 4 on the ordinary staffed HQ |
| Mission tent | Special mission graphic | No added stack |

The old single flag concealed changes in occupation. Read the resident
and arrived roster, excluding an outside gate defender. No pending order,
approaching soldier or desired slider level fills a slot. The original
builder determines the mast location. The current owner supplies its
colour. The separate frontier flag, coin refusal sign, entrance flag and
selection graphic keep their own rules. No rank or numerical strength is
displayed on the map.

### Direct comparison

* The German DOS images supplied for 10:08:43 through 10:09:06 show a
  Roman fortress filling from one through four to nine. The older native
  image with nine swords and one pennant is the reported discrepancy.
* In DOSBox 0.74-3, 50,000 cycles, a private copy of *Der Fladen*
  supplied a 640×480 withdrawal sequence. Count swords on the open
  Festung panel. In native Roman II, fill the fortress at (25,79) and
  reduce the interior occupation one step at a time. Sample eight
  consecutive animation phases per count using the Gold palette for
  the DOS scene. These are two different maps with matched building
  type, architecture, colour, occupation, palette and logical size.
* Register the blue part of the stack to the mast, at (180,357) in DOS
  and (343,164) in the native diagnostic view. In a 15×20 region starting
  two pixels left and three above, compare the complete set of relative
  pixel positions and RGB triples where red is below 10 and blue exceeds
  150. Search only the eight phases at the independently counted
  occupation. **194 of 197** samples match a single phase, covering
  **all 72** count/phase pairs. Three samples at five, three and one
  resident match consecutive phases above and below DOS row 360
  (0→1, 7→0 and 4→5 respectively). This is consistent with a torn
  capture. It does not establish synchronized clocks, identical
  backgrounds or pixel equivalence for other nations.
* The private comparison gallery includes one pair per count, the phase
  results and native examples of nine and two enemy residents. Keep
  captures outside the source tree. No Gold image is a compiled fixture.

### Native checks

* `garrison_stacks_use_national_anchors_owner_shades_and_staggered_frames`
  reads offsets independently from the installation and compares indexed
  output for every occupation, all four nations, seven owner colours and
  eight phases. The existing frontier and coin checks remain separate.
* `explored_enemy_pennants_show_depletion_without_exposing_rank` and
  `enemy_fortress_counts_only_soldiers_left_inside_after_a_sortie` compare
  nine privates and nine generals, ally and opponent, the coin switch,
  unexplored and previously revealed cells, and a seven-soldier sortie.
  Four pennants become two. Rendering leaves the checkpoint unchanged.
  The occupation, defender, promotion and three-side recapture tests
  exercise the same resident accounting.
* In the private Roman II regression at tick 24,570, each of two
  fortresses had three residents and six incoming soldiers. Each reached
  four on the next step and nine by +161. Saves at offsets 0, 1, 7, 9,
  16, 17, 161, 256 and 700 matched the pre-pass bytes. This specific
  reinforcement run does not exercise new displacement or death.
* Fullscreen X11 under Xvfb at 1920×1080 with sharp scaling used the
  release executable, silent audio, private state and temporary saves.
  Pause, pan east from the HQ to (25,79) and inspect the same occupied
  fortress in 640×480 and 854×480. Both use the same logical mast.

## Storage loss

Conquest formerly retired the side while retaining its root inventory.
A defeated side could disappear before any figure escaped. The native
HQ now loses stock and influence, burns and leaves ashes, with the
existing building footprint rules through clearance. Its exit flag is
a separate object. A surviving friendly depot keeps the settlement
eligible to receive workers. An outside lot remains in the world.
The native ledger debits stored units once, including any units still
reserved in that inventory.

### Observed in DOSBox

Load *Der Fladen* (entry 8 in the local copy). Build and staff a
Lagerhaus southwest of the HQ on the existing road. Allow personnel to
accumulate. Inspect both pages, select the burning house and confirm
the check mark. The ware page showed three grain and one stone. The
personnel page showed 12 helpers and two builders. A group emerged at
the fire, spread out and walked away with the entrance flag still
standing. This confirms the visible escape sequence at a warehouse.
It does not track every figure back to a depot or prove stock accounting.
Only disposable saves and an isolated installation copy were used.

### Native, reproducible without private saves

Run from the project root.

```sh
cargo test --release --locked --lib evacuation_tests -- --nocapture
cargo test --locked --lib falls_share
cargo test --locked --lib buildings::recovery
```

* `residents_walk_from_each_storage_kind_to_another_store_with_their_jobs`
  destroys an HQ with a surviving warehouse and separately destroys a
  warehouse or harbor with a surviving HQ. Verify 19 boards lost and
  no immediate transfer. Check the center, actual return walks, a baker,
  builder, helper and all five soldier ranks including held reserves.
  The completed harbor uses a prepared inland footprint to isolate the
  inventory branch. Seafaring and coastal founding have separate tests.
* `a_stranded_returnee_can_die_and_a_reopened_depot_can_rescue_another`
  verifies denied admission, timeout and successful later admission.
  `the_shelter_search_is_shared_across_players_and_saved_between_turns`
  exercises simultaneous demand and restoration of the search gate.
  Existing recovery regressions cover stock export, unassigned lots,
  restored movement, removed roads and an outside porter.
* `defeated_hq_evacuates_into_a_live_world_and_restores_mid_flight`
  sends an attack from a prepared fortress against the only enemy HQ.
  Verify the loss of 37 logs and the emergence of 240 helpers and
  16 bakers with no alternative store. Check ignition, scatter, deaths,
  absence of bones on the gate, cleared footprint and no surviving
  workers after 2,450 further steps. Compare a resumed branch every
  100 ticks, including fresh saves at +20 and +1,000. The final save
  includes aged remains. The test samples a peak of 211 distinct
  occupied bone tiles. That value is neither a death count nor a limit.
* `falls_share_the_terrain_object_slot_and_never_replace_a_flag`
  completes three fall sequences on a gate and two adjacent nodes.
  No premature bones, no replacement of the gate or a building, no
  refresh on a second death. Check replacement on visit eight and
  disappearance on visit sixteen. A road test verifies construction
  across bones, death on an existing road and replacement by a flag
  without stale decay deleting the flag. The installation test checks
  both real images and the missing shadow masks on all terrain sets.

## Interactive native checks

In an isolated Roman II checkpoint, place a final attacker at the gate
of the enemy HQ at (44,11), set free and reserved defense to zero, and
prepare 240 helpers, 16 bakers and 37 boards in the HQ. The separate
automated ledger test uses logs. Reveal the area for the
camera. This is a staged final assault on an established economy.
There were 51 other actors outside. Load, pause, pan southeast across
the map seam, resume, acknowledge the diary and observe the attack.
At +20 the HQ was removed and the opponent had 307 workers. A separate
checkpoint run verified restoration at offsets 0, 20, 60, 430, 900 and
1,850. At 1× watch the fire and scatter, then use V through 16× to
observe deaths and aging. Territorial losses also ignite other buildings.
The remaining outside workforce is distinct from the 256 stored people.

For the entrance check, stage three lethal exchanges at the same Roman
fortress. Let each 12-tick native fall finish. The two field positions
(26,81) and (25,81) received bones. The entrance at (26,80) remained a
flag. Reload the third fall in fullscreen, pause and pan east, then resume.
Other sprites can obscure a bone, so the state assertions are decisive.
These fixtures exercise combat resolution, not the AI's choice to attack.

## Release measurements

On the ThinkPad X270 (i5-6300U), run
`cargo test --release --locked --lib defeated_hq_evacuates -- --nocapture`.
Measure the first replay's step only, including the approach, destruction
and 2,450 subsequent ticks. Exclude checkpoint comparisons, save encoding
and the second simulation. These timings describe one synthetic scenario.

| 2,723 ticks | Median | p95 | Maximum | Slowest tick |
|---|---:|---:|---:|---:|
| Test alone | 3,471 ns | 112,309 ns | 15,588,695 ns | 274 |
| During the final full suite | 4,998 ns | 115,895 ns | 30,553,015 ns | 274 |

Both runs peaked at 211 sampled tiles with remains. The first movement
after the evacuation caused a spike. The isolated maximum exceeded the
7.8125 ms per tick available at 16×. In the separate fullscreen run,
one three-second sample averaged 120.97 of the requested 128 ticks/s
with 25 ticks of debt. The next averaged 136.24 and cleared that debt.
The last six samples averaged between 127.90 and 128.13 ticks/s with
zero debt and 18–31 frames/s. Compilation was active during this run.
This is evidence of recovery under load, not a sustained speed guarantee.

## Comparison limits

Direct DOS evacuation was observed at a Lagerhaus. HQ and harbor loss,
a mass homeless death sequence, individual casualty phases, a same-row
death during growth and repeated capture while fleeing still need matched
DOS runs. The native 12-tick fall is inherited from the combat work.
A simulation test cannot establish its precise DOS frame alignment.
Harbor expedition goods or builders specially set aside in Gold are
distinct from ordinary inventory. The current vessel model cancels
loading at a lost harbor and uses its existing voyage rules. The
planner still requires its original HQ for new expansion. Remaining
differences are recorded in [DEVIATIONS.md](DEVIATIONS.md#m013--pennants-and-storage-loss).
