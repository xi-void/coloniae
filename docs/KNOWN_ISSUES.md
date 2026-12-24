# Known issues from native playtesting

All four reports are **open**. The first three were reported during M008.
The steps below are repeatable investigation setups. The original reports
did not include an exact tick, command trace or saved game. A source trace
can establish the expected behavior without reproducing the symptom.

## G01 · Stationary mill sails

**Open · Graphics · Low severity · M008.** The player reported a mill with
no rotating machinery. The report concerns the visible activity of the
grain mill. No loss of flour production was reported.

1. Run `./target/release/settlers2-rs --economy` on AKARTE07. Find the
   **Mühle** at (15, 51), northwest of its flag at (16, 52).
2. Wait for staffing and a grain delivery. Return to 1× speed. Keep the
   camera fixed and observe the sails through an idle period, a producing
   batch and a stop. Record the tick interval and confirm a flour output.
3. Compare the same activity states with German Gold. Distinguish the
   sails from the miller's own animation.

**Expected and evidence.** In the Blue Byte reconstruction,
`game/mapdraw.cpp:684–699` chooses an eight-phase sail overlay during
production, with a building-dependent phase and a reduced sequence in low
memory mode. Idle mills have a fixed overlay. The native workplace pose
in `src/logistics/industry.rs` and its draw in `src/render/settlement.rs`
do not establish that the separate sails advance.

**Native reproduction, still open.** Use the standard AKARTE07 plan,
seed 1234, with no later orders. A private v1 snapshot at tick 7,520
(payload CRC32 `cd21dc93`) resumes before grain consumption at 7,533.
The flour count advances at 7,773 (CRC32 `a1bd8dda`). Every loaded
checkpoint and command outcome through that output matched live play.
Center the camera on (15, 51) with palette step zero. In the native
1024 × 768 settlement render, x=483–557 and y=274–363 inclusive stayed
unchanged through the run. The tower had no moving sail overlay. See
[verification](NATIVE_SAVES_VERIFICATION.md). This is a new reproducible
case, separate from the original player's session.

**Verification pending.** Capture the start, running and stopped phases
against DOS, including the sail and shadow frames, offsets and cadence.
The native building-window checks do not test a rotating mill.

## G02 · Missing production smoke at the bakery and armory

**Open · Graphics · Low severity · M008.** The player observed no smoke at
a working **Bäckerei** (bakery) and **Waffenschmiede** (armory). The
player confirmed the armory identification during acceptance.

1. Start `--economy`. Observe **Bäckerei** at (14, 54) with flour and water.
2. Build and connect a **Waffenschmiede** on a medium site. Supply iron
   and coal. Confirm a worker and active batch at each building under test.
3. Watch at 1× through at least one batch and the following idle interval.
   Record the product, position, tick range and whether the chimney changes.
   Repeat for other Roman producers with smoke enabled in their building data.

**Expected and evidence.** The Roman records in `game/mapdraw.cpp:118–155`
enable smoke for the bakery and armory. At lines 637–646 the renderer
requires the smoke flag, staffing and production. It selects a
building-dependent sequence, phase, shading and offset.

**Verification pending.** For both confirmed buildings, compare the onset,
sequence and stop against matching German DOS production states.
Check the installed sprite references and the native settlement draw path.

## L01 · Worker remains standing after road demolition

**Open · Logistics · Medium severity, provisional · M008.** The player saw
a porter or carrier remain standing after removing a road. Whether the worker
or any ware was permanently stranded with a usable return route is unknown.

1. Launch `--play` on MISS200. At the HQ entrance use **R 2 2 F R 2 2 F B**
   to make two connected segments and request a board at the far flag.
   Record the road endpoints and worker location. Distinguish the HQ door
   porter from the road carrier and a recruit still approaching its job.
2. Remove the second segment once staffed. Try separate runs with an empty
   carrier on a flag, a loaded carrier mid-step and a recruit on its approach.
   Record the removal tick, cargo and remaining path to the home store.
3. Compare a connected return path with an isolated interior tile. Observe
   at least 60 more ticks. Rebuild the same route through the stranded tile
   and check whether the original worker resumes, is reassigned or returns.
   Check the board and worker counts before and after the edit.

**Expected and evidence.** A deleted assignment must be retired. A reachable
worker should be able to return or take a valid assignment, subject to door
and flag capacity. An isolated worker can wait while retaining cargo.
A worker that remains tied to a retired road, or fails to resume with a
usable path and free capacity, needs investigation. The original
`TRANS::RemoveRoad`, `InterruptAt` and `DropRoad` in `game/trans.cpp:414–518`
interrupt affected figures. `game/figures.cpp:85–96` and
`game/chaot.cpp:68–118,200–266` describe the subsequent free-worker state
and store search. Native logistics must preserve identity and goods.

**Partially verified, still open.** In `src/logistics/tests.rs`,
`removed_mid_carry_waits_on_exact_tile_and_reconnects_without_cloning`
checks isolated waiting with cargo and recovery on rebuilding.
`cancelled_recruit_walks_home_on_the_remaining_approach` checks a recruit.
Both pass. Neither identifies the worker in the reported game. Compare
`src/logistics/mod.rs` road retirement with the displaced and returning
branches of `src/logistics/travel.rs`. Capture worker ID, duty, home gate,
road ID, cargo ID, motion, wait reason and the route result where available.

## W01 · Animals spawn but stay in place

**Open · Wildlife · Reported after M009.** The player sees animals appear
on the map, but they remain where they spawned. In German Gold, animals
walk around between spawns.

The [M008 wildlife notes](M008_BUILDINGS.md#open-limits) document this
limitation. Native `src/logistics/fields.rs` handles repopulation. Gold
also updates individual animals in `FIGURES::RunAnimal`
(`game/animals.cpp:121`).

**Verification pending.** At 1× with the game running, follow one animal
from its spawn point. Record its species, position and tick range. Compare
its movement with German Gold, distinguishing travel between map nodes
from animation in place or another animal spawning nearby.

## Collecting a reproducible report

- Record the build revision, map or scenario, seed if known, tick before the
  event, tick of failure and exact inputs. **F3** displays the tick and map
  coordinates. Record playback speed and pause state.
- Describe the expected and observed behavior separately. Note whether it
  repeats after the same commands and what restores progress. Include relevant
  terminal output, object IDs, counts and any available state checksums.
- Press **P** just before the failure. Use **Ctrl+S** and an unused slot.
  Copy the resulting [native save](../README.md#save-and-load) outside the
  save directory. Record its format version, the terminal's saved tick and
  payload CRC32, and a whole-file checksum from `sha256sum`. The CRC includes
  the map identifier and scenario. Use matching inputs when comparing.
- Resume the original session. Record each command and the first divergent
  tick. Then use **Ctrl+O** on the same map or `--load FILE` from startup.
  Repeat with the same commands at the same ticks. For exact comparisons,
  schedule the inputs in a replay test and compare each step's outcomes
  and typed checkpoints. The host does not record an input movie.
- Keep saves, private logs, captures and proprietary-derived fixtures outside
  the repository. Share a synthetic regression case when practical. Review
  redistribution before including any derived fixture.

## Resolved in M010

A new native profile previously disabled Roman II. [Verification](M010_ROMAN_VERIFICATION.md)
now covers both opening choices, the full ten-row DOS image, keyboard
selection, legacy unlocks and save restoration.

## Startup limitations observed during M010

These are separate from the four playtest reports above.

- **AKARTE08** appears under **Freies Spiel → Szenario → Alte** because
  its display header is readable. Its shifted map layers still fail
  validation on start. Choose another scenario. The menu remains usable.
  Preserve the [alignment evidence](M002_VERIFICATION.md) before changing
  the loader.
- The [M010 screen guide](M010_STARTUP.md) lists disabled player setup,
  Intro and Credits, smaller game windows that scale the existing scene,
  incomplete DOS comparisons and the limits of older campaign profiles.
  The four original playtest issues remain open.

## M011 · Audio and in-game options

- The Gold bank is read directly. Voice selection, loudness, bend range,
  pan thresholds and percussion have not been matched to the DOS driver
  register by register. The SC-55-style SoundFont is an approximation.
  Subjective listening and extended comfort assessment remain open.
- No disc transport or emulation of a CD drive. F10 displays the verified
  no-disc state. Tracks 7 and 14 use whole-sequence repetition. Their DOS
  boundaries have no direct capture yet. See [sequencer limits](M011_AUDIO.md).
- Visible work sounds are sampled from presentation poses. Very fast play
  can omit short poses. Battle effects follow exchanges and casualties.
  Individual DOS comparisons for work, combat and ambient events remain open.
- Loading a large external bank through Shift+F12 can pause host input
  while the bank is prepared. Broken devices retry. Hardware hot-unplug,
  long continuous listening and speaker latency need separate checks.
- The options panel and document text use installed Gold art. The key guide
  still describes DOS. Page wrapping past the verified initial pages,
  held-button repeat behavior, overlapping windows and pressed-state pixel
  parity need further DOS comparisons. The diagnostic overlay retains its
  separate bitmap glyphs. See [verification](M011_VERIFICATION.md).
