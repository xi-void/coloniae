# Field defense for all players · 30 December 2026

The player-zero checks prevented computer armies from answering, keeping
or loading an alarm. Active interceptors also counted toward the home
player, and surviving defenders always went into home recovery. This
M016.6 correction changes combat after an attack is ordered. It leaves
AI construction, target scoring and attack selection alone.

## Evidence and scope

**Verified original behavior.** The [German Gold handlers](ARCHAEOLOGY.md#m0166-field-defense--30-december-2026)
use the defending owner's settings. When the attacker is fewer than
ten steps from the flag, the attacked building gets the first chance,
then eligible supporters on the owner's land in rings 2–11. The
minimum setting still accepts a zero on the inclusive 0–100 draw.
The door fight bypasses this draw. Dispatch leaves a soldier inside a
military post and cannot spend held HQ reserves.

**Native implementation.** Read the actual settings and roster on the
defending player's map. Exclude the gate fighter and soldiers in
transit. A field defender leaves the post immediately and holds one
place there until death, detachment or re-entry. Keep its rank and owner
through the duel. A capture or demolition breaks the link even if the
former owner recaptures the site. Survivors walk back or recover from
their physical position on their own map. See [save compatibility](NATIVE_SAVES.md#field-defense-v19).

**Intentional engineering deviation.** [D59](DEVIATIONS.md) retains one
lead attacker per target and a fixed meeting point. Different targets
can have simultaneous duels. The existing land search allows 42 steps
between a source flag and the encounter. Movement uses 16 simulation
ticks per step at 8 Hz. Neither rendering nor the host clock chooses
who fights. Changes to alarm rolls can change subsequent RNG outcomes
compared with earlier builds.

**Unresolved uncertainty.** The installed German 1.51 defaults and
reconstructed handlers establish the setting range and dispatch rules.
The precise timing of moving pursuits and later AI changes to those
settings remain open. No direct DOSBox combat comparison was made.

## Reproducible checks

Run the [ordinary and installed checks](TESTING.md#installation-checks).
For the focused cases use a fresh private directory and the original
German installation.

```sh
export S2_DATA="$HOME/Games/siedler2"
scratch=$(mktemp -d)
export XDG_STATE_HOME="$scratch/state" XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data"
S2_DEFENSE_DIR="$scratch" cargo test --locked --lib 'defense_tests::' -- --include-ignored
S2_DUEL_FRAMES="$scratch" cargo test --locked --lib consecutive_gate_duels_preserve_checkpoints -- --ignored
./target/release/coloniae --windowed --resolution 1024x768 --silent --load "$scratch/interception.s2rs"
```

The installed three-player case writes a new file only when the output
directory is requested. It captures two computer attacks already in
progress on **Tor an Tor**. Look for the two different uniforms moving
from the guardhouses west and northeast of the central HQ. Press **V**
twice to advance at 4×. Keep all snapshots and frame crops private.

| Automated case | Check |
|---|---|
| Human → computer, computer → human, computer → computer | Each direction crosses guardhouse, watchtower and fortress with minimum and maximum defense. Opposing settings make a wrong owner visible. Check rank, troop totals plus losses, door fights and cleanup. |
| Minimum and maximum | The minimum accepts residues of zero only. A decline persists through the approach. At maximum an eligible post always tries. |
| Concurrent attacks | A watchtower already defending its door can help another post once. The gate fighter and final resident stay unavailable. A siege hit during the return recovers the survivor on the correct map. |
| Arrival order | A faster soldier reaching the gate gets a separate alarm. Save and reload during that interception, then check the original soldier reaches the door without a second roll. |
| Returning soldiers | Reject an approach through a side wall or an overbooked post. A returning general can take the vacant duty slot after the last resident falls. |
| Capture and recapture | Losing the source severs the old commitment. A replacement owner cannot collect the soldier. |
| Saves | Compare ordered steps and checkpoints on approach, ready, fall and the return walk. Check a legacy alarm without a source and reject a wrong owner or rendezvous. |
| Rendered combat | Exercise both sides in field and doorway fights with installed graphics. Compare checkpoints every tick against an unrendered replay. |

## Native observations

The window checks used the Linux release executable under Xvfb with
isolated settings and saves. Controlled starts on **Tor an Tor**
(`DATA/MAPS4/KARTE10.WLD`, seed 65536, exploration off) put guardhouses
at (20, 25) and (28, 19), each with three privates. The second post had
changed hands. Attacks were issued in the setup to isolate dispatch.

| Attacker and setting on the defending side | Window observation and corresponding replay |
|---|---|
| Human attacking a computer at maximum | A rival soldier came out. The pair fought at (23, 26). After the interceptor fell, another defender emerged at (29, 20). |
| Computer attacking a human at maximum | The home soldier came out to (28, 22). The attacker then met the door fighter at (21, 26). |
| Computer attacking a human at minimum | The attacker reached (21, 26) without a field duel. The gate defender emerged and returned inside. |
| Two computers attacking one another at maximum | The v19 game opened at tick 49. Both captured posts sent defenders. Yellow and red soldiers fought in two places at once, on opposite sides of the blue HQ. A subsequent duel took place at the northeast gate. |

In the two maximum runs the corresponding replay samples showed a
field parry at tick 217, a fall at 337 and a gate emergence at 505.
The minimum run showed gate emergence at tick 193 and return at 313.
These are native samples from the controlled scenarios.

The four installed frame sequences compared 600 rendered ticks with
unrendered checkpoints. Each pair spent eight ticks ready and twelve
falling. All 158 crops of the existing home interception matched the
pre-change baseline byte for byte. The rival doorway control used a
held HQ soldier to force a gate fight. Its first 41 crops matched the
old gate sequence. The rival now takes an alarm draw, so the first
attack animation differed at tick 42. The evidence is from the native
renderer at a fixed camera and palette phase.

## Verification

The Linux release executable had SHA-256
`ab4b8a991d1d1788eded2fc92b99db1914106185f3188771f6036d43d5c53200`.
The original installation stayed read-only. The captures and generated
scenarios stayed in temporary storage outside the checkout.

* `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings`
  passed. `cargo test --locked` passed 547 tests and ignored 209.
* Both focused commands above passed, covering ten defense tests and
  the four sequences in the frame test. The additional arrival-order
  fix left the three-player snapshot and all four frame streams
  byte-identical.
* `cargo test --release --locked -- --include-ignored --nocapture`
  passed 756 tests with the installed German data. This includes 661
  library tests, 58 executable tests and 37 integration tests. Optional
  checks that return early without private saves remain unverified.
* `cargo build --release --locked` passed. The executable's
  `--inspect 33 38` reported `MISS200.WLD` and a large site at (33, 38).
* The [640 × 480 campaign smoke test](TESTING.md#native-smoke-test)
  saved and reloaded paused at tick 20. In the 1024 × 768 three-player
  session, the normal slot controls saved both ongoing field duels at
  tick 233. Slot 1 was v19. Loading returned to the same paused tick
  and both fights continued after unpausing.

### Der Ring

Run `cargo test --release --locked --lib free_occupation_keeps -- --ignored --nocapture`
with `S2_DATA` set. This uses the ordinary computer planners with four
active seats, high stock, fixed starts, open map and seed 1234.
The first rival demolition loss occurred at tick 44,688 after the
arrival-order correction. The peak was nine attacking soldiers up to
that point and twelve over the full run. An independent headless run found
eight fading remains, which require the v10 evacuation record. The
old test looked for v9 directly inside v17. The save contained v19,
v18, v17, v10 and the v9 combat ledger in that order. The test now
checks the remains and the nested ledger. The original 100,000-tick
deadline, concurrency requirement and 4,000-tick continuation remain
in place. Ordered steps and full checkpoints agreed through tick 48,688.
