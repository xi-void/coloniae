# M013 · National uniforms during engagement

## Diagnosis

**Verified native defect.** Marching, waiting and door crossings draw a
walker. In a duel, the renderer also selected the right fight script
for each soldier. The mistake occurred *inside* the script. Its eight
ready steps refer to walkers. The script painter used the human player's
national art for both soldiers. In the Roman campaign this put a Nubian
in Roman uniform for one second at 1×. The next exchange used direct
pictures and restored the correct appearance. The same issue occurred
when a survivor held the last ready pose during a fall.

The renderer now selects the script and the walker set from the same
fighter's cast. It starts the national lookup from the installed Roman
set, since the current player's set can itself be non-Roman. Color still
comes from the player's color slot. The separate standing frame for
motionless military figures is now 6. Door offsets still follow the
building's builder. No changes were made to movement interpolation,
duel state, the simulation clock, random draws, recruitment, or saves
for this correction.

## Evidence

* **Verified in reconstructed Gold.** `game/army.cpp:433–453,550–699,937–1000`
  distinguishes holding, approach, walking, and the start of the fight.
  `game/mapdraw.cpp:951–960,985–1048,1135–1139` draws a waiting figure
  with national job art and the standing phase. An animated figure is
  handed to the script renderer with its player. Door positioning at
  1078–1102 uses the building's original builder.
* **Verified in reconstructed Gold.** `game/army.cpp:211–292,636–656`
  and `game/gametabs.cpp:628–679` select the ready pose, attacks,
  parries, misses and hit reactions by nation, rank and side. The hit
  offset uses the attacker's rank in the victim's national set.
  `game/anims.cpp:100–168` looks up the scripted walker's own national
  body, width, direction and counter phase. The other instruction form
  draws a direct picture.
* **Verified in installed German Gold.** The 40 fight records in
  `S2.EXE` at file offset `0x1cc290` refer to programs in
  `DATA/ANIMDAT/ROM_ANIM.DAT`. All 40 ready entries use eight figure
  steps, with job 22–26 matching the soldier's rank. The ten ready
  programs are shared across nations. The actual body comes from
  national job records at `0x1cb96c` and `DATA/BOBS/JOBS.BOB`. Attacks
  and reactions use direct pictures from `DATA/CBOB/ROM_BOBS.LST`.
  Gold sometimes reuses a picture across ranks within one nation.
* **Verified exception.** `include/romanim.hpp:10,46` and both installed
  fall programs select a shared twelve-frame skeleton sequence with a
  side-specific position. No nation or rank variant exists in these
  programs. The survivor retains the appropriate national uniform.

## Reproduction

Run these tests with `S2_DATA` set to the external German installation.

```sh
cargo test --locked --lib installed_soldier_uniforms -- --include-ignored
S2_DUEL_FRAMES="$(mktemp -d)"
export S2_DUEL_FRAMES
cargo test --locked --lib army::combat::frames -- --include-ignored
```

The optional empty directory receives two RGB24 streams with 160 × 80
crops and per-tick logs. Omit the variable to run without writing frames.
Keep the directory outside the repository. For example, inspect the
defender with the following command.

```sh
ffplay -f rawvideo -pixel_format rgb24 -video_size 160x80 -framerate 8 \
  "$S2_DUEL_FRAMES/defender.rgb"
```

## Native verification · 2026-12-25

The focused check used a private copy of `2d64563` with the isolated
rendering correction. It required no personal campaign save.
`cargo clippy --tests --lib --locked -- -D warnings` passed on that copy.
The shared workspace's debug library test executable also passed the
two new tests, the installed uniforms test and three existing combat
tests on the same host.

* `installed_soldier_uniforms_cover_all_nations_ranks_and_steps` passed
  all 960 national job, direction and phase combinations.
* `paired_uniforms_match_every_nation_rank_side_and_script_tick` failed
  the original drawing path on the first ready frame, with a Roman rival
  and a Viking human. The corrected path passed 4,000 comparisons.
  The staged matrix covers four national sets, every rank and both roles,
  pairing rank *r* with *4 − r*. Each pairing checks 100 ticks across
  emergence, waiting, entry, return, readiness, both miss variants,
  strike, parry, hit and death. The expected indexed image uses the
  specified owner's body and the installed graphics directly. The
  matrix uses flat ground without a building to isolate the sprite.
* `consecutive_gate_duels_preserve_checkpoints` used the synthetic 64 × 48
  campaign, terrain set 0, seed 1234, two privates and a Nubian rival.
  A Roman attacker met a Nubian HQ defender at (34,15). In the second
  run a Roman interceptor met a Nubian attacker west of (12,15).
  The camera stayed on the respective HQ flag at 854 × 480. Palette
  rotation and military substep were zero. The test advanced one
  125 ms interval at a time and rendered every tick. A second unrendered
  replay matched every checkpoint, including RNG and orders.

The defender and attacker runs yielded 165 and 158 consecutive frames
respectively. Before and after the change the tick, duel and RNG logs
were byte-identical. Pixel comparisons covered all 323 frame pairs.
Individual inspection of the transition frames showed the national
uniform throughout ticks 33–40. Direct attack and reaction frames
starting at 41 matched the baseline. During ticks 137–148 at the gate
and 113–124 in the field the Nubian survivor kept the last ready pose
while the Roman fell. Other differences occurred in the standing phase.

**Limits.** These are 1× logical tick captures from the native renderer.
They do not measure display refresh, explore every opposing rank
combination or constitute a synchronized DOSBox duel. The existing
handling of uneven script lengths and assumptions about Gold's exact
phase boundaries remain open. See [the conquest report](M013_CONQUEST.md).
