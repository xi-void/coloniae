# Roman IV road construction after felling

30 December 2026 · MISS203.WLD · *Auf hoher See*

## Reproduction

The private v18 save has tick 309066 and payload CRC32 `474a3f8b`.
The original and the input to all tests matched byte for byte. Its
SHA-256 was `0645e8cb9b5f13a22a1beac6bb2903ed7b9552b14976517fdd7c5f36be6e28a0`.
The two guardhouses at (97,78) and (101,77) have entrance flags
**(97,79)** and **(102,78)**. The first blocked step was east to
**(98,79)**. The entire intervening patch showed the same mismatch.

| Row | x = 98 | x = 99 | x = 100 | Heights from west to east |
|---|---|---|---|---|
| 78 | `c473` | `c434` | `c477` | 5, 3, 3 |
| 79 | `c476` | `c430` | `c470` | 5, 5, 3 |

These are hexadecimal **original map** objects. The save records an
explicit zero for each in player 2's settlement. Player 0 and player 1
have no local edit there. Each node has six meadow triangles and belongs
to player 0, with no border, flag, road or reserved footprint.

The same check over x = 95–103 and y = 76–82 found ten more open nodes
blocked by stale trees outside the corridor. These were (96,78),
(95,79), (95,80), (96,80), (99,80), (100,80), (101,80), (96,81),
(100,81) and (96,82). At (99,81) the home player also recorded a
clearance, so that node already worked. The opposite error occurs at
(97,80), where the imported map is empty and player 2 has a live tree,
`c4b2`. The old road preview offered the southwest step onto this tree.

## Native trace at the saved tick

1. Manual preview and the backward search in
   [construction_path](../src/roads/construction.rs) both use
   [Network::forward_step](../src/roads/mod.rs). The east exit is unused.
   The next node is outside the draft and has no crossing or junction.
   The first failure is `Error::Blocked`.
2. [Queries::road_step](../src/world/query.rs) accepts the walking
   terrain. Its land check requires clear occupancy for this non-flag
   destination. `occupancy` delegates to `obstacles`. The old
   `Queries::object` fell back to the original tree after checking
   foreign buildings and local edits. The tree class `0xc400` yields
   `PassOnly`. The viewport independently found the rival's zero, so
   it drew grass. Every approach to each of the six nodes failed.
3. `marked` is false independently. The stored site byte `0x68` has the
   `0x80` reservation bit clear, and neither footprint set contains the
   nodes. The destroyed headquarters at (97,84) has three imported marks
   at (96,84), (96,83) and (97,83). `former_hq` already excludes these
   marks. The open gate at (97,68), object `c817`, still blocks placement.
   The reeds at (101,78), `c80e`, permit a road. The campaign barriers
   apply to computer military siting.

## Gold comparison

**Verified in the reconstruction.** Gold recomputes sites from one live
map object when a tree falls. Both road input paths use that site. See
the [handler and mission references](ARCHAEOLOGY.md#road-construction-after-felling).

**Observed in German Gold.** The DOS executable cannot read a native
`.s2rs` checkpoint. Two controlled runs used the original executable
under DOSBox Staging 0.83.0 and disposable copies of the installation.
Both used the Roman IV terrain in the first campaign slot, moved the
starting headquarters to (97,78), prepared its footprint and started
road construction at its flag (97,79). Only the six tree objects in
the table differed between the runs. The site bytes on the six nodes
were identical. With trees present there was no east indicator and the
click offered `Wegbau abbrechen`. With those objects cleared, the east
indicator appeared and the click extended the preview to (98,79).
A further click at (100,79) extended it across (99,79). This comparison
tests the placement rule. It does not replay the native campaign history.

## Scope and compatibility

The bug affects settlements sharing a map, including a synthetic
three-player world. It requires no particular chapter, building or
gateway. [Campaign occupancy](../src/logistics/campaign/territory.rs)
projects the sparse object edits, including zero and cleared positions,
into each settlement on restore and infrastructure changes. Normal
growth, felling and harvesting update only changed nodes between
settlements. A change of writer retires the previous resource. A
mirrored siege stone remains one physical obstacle in all views.

**Engineering choice for older saves.** The edits carry no timestamps.
An active building has priority, followed by other live objects, fading
objects and clearances. Equal priorities use the last settlement in
stable player order. An obsolete stump timer retires its own hidden
record without removing a live replacement. The six reported nodes
have no conflicting edits.
The viewport, minimap and gameplay now consult the same object query.
The projected view is derived and omitted from saves. Road search, RNG
tie breaking, site restrictions and existing road geometry are unchanged.
Previously built detours stay in place. New routes may consume different
numbers of draws when their length changes.

## In-game verification

Use temporary XDG state, settings and data directories. Copy the
unchanged input into slot 1 in the temporary state directory and use
separate slots for all outputs. The captures used Xvfb, the German
data files, English interface preference and 200% zoom.

1. Launch `./target/release/coloniae --play --windowed --resolution 1280x720 --silent`.
   Pause with **P** before **Ctrl+O**, **1**, **Enter**. Check tick
   309066 while paused. Use **V** four times to select 16× from 1×.
   The speed can be set before loading.
2. From the home entrance (17,29), zoom out four notches at the
   viewport center, right-drag by (−420,+235) pixels and zoom in four
   notches at the center. Check camera (100,79). Resume for clicks,
   then pause for captures.
3. Click the western flag at (305,339) in window pixels and choose
   the road action at (414,390). Click (416,340) for the first step.
   Continue at (528,340), (640,360), (752,360) and (806,300).
4. Reload the original paused input. Repeat the flag and road action.
   Click (806,300) directly to request an automatic connection.

| Action | Before, `c59f7e9` | Corrected release |
|---|---|---|
| Click east | No east grade, draft stayed at zero | One step to (98,79) |
| Manual connection | Blocked at the first step | E, E, E, E, NE |
| Distant flag | SE, SE, E, SE, E, NE, NE, NE, NW | NE, E, E, E, E |

These paths were read back from the in-game saves. The manual capture
at tick 309496 crossed all three nodes on row 79. The automatic capture
at tick 309253 crossed all three on row 78. A separate automatic run at
a different command tick chose E, E, E, NE, E, also five steps. Every
connection changed the count from 270 to 271 with 245 flags. Both
corrected routes reloaded paused. A fresh draft stayed at zero steps
when clicking the tree at (97,80). Captures and save files remain
outside the repository.

## Repeatable checks

Use the [installation variables](TESTING.md#optional-audio-and-save-fixtures)
with `S2_GUARDHOUSE_SAVE` set to the private input copy. The focused run
exercises both construction commands, a three-settlement world, regrowth,
an obsolete decay deadline, siege stones and checkpoint restoration. The
private regression checks the payload identity and compares continuation
for 128 ticks after automatic construction.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --locked --lib -- road_occupancy debris --include-ignored --nocapture
cargo build --release --locked
./target/release/coloniae --inspect 33 38
cargo test --release --locked -- --include-ignored --nocapture
cargo run --release --locked --example baseline
cargo run --release --locked --example routing
```

For longer replay comparisons set `S2_MARITIME_SAVE` to each of the
two completed road saves in turn. The existing campaign runner compares
continuous and restored simulations, including their road networks.

```sh
S2_MARITIME_TICKS=20000 cargo run --release --locked --example maritime
```

### Results

Formatting and strict Clippy passed. The default suite passed 538 tests
and skipped 208. The focused run passed all nine checks with the private
save present. The German installation suite reported 746 passes and
zero failures. This included the guardhouse test. No other private save
variables were supplied, so checks that return early without them remain
unverified.

The two 20,000-tick comparisons matched after five restores each. The
samples below include concurrent verification work on the same host
and serve only as run records.

| Saved connection | Starting tick | Ending tick | Median tick | 95th percentile |
|---|---:|---:|---:|---:|
| Manual | 309496 | 329496 | 272 µs | 994 µs |
| Automatic | 309253 | 329253 | 266 µs | 815 µs |

The clock baseline completed 1,163,520 ticks with a median batch mean of
10.03 ns per tick. The routing example exercised 2,304 flags and 4,464
roads with 256 queries per mode. Walk and ware searches expanded 68,862
and 63,372 nodes respectively. These benchmarks measure the simulation
clock and existing road graph separately from construction.

The native baseline was the Coloniae release at `c59f7e9` (SHA-256
`e001ad81c6d05e3d12550492c7adc90c79c4af927abe8a84b33ab7ea56134478`).
The corrected captures used the optimized executable built by the
installation suite (SHA-256
`d2fd9d8c6d13a67ae5cafde7f399f31c6dac972d7dc0fa1741eaa147f9686a21`).

The standalone release build passed (SHA-256
`43c46b84524c51e5d3f0d1d1a3024894245a93d2c832b26dc5a0b652c1d1a9ee`).
Inspection returned MISS200.WLD at (33,38). The German 640 × 480
[release smoke test](TESTING.md#native-smoke-test) dismissed the diary,
showed construction sites, paused and reloaded tick 25 with CRC32
`0f052d53` in isolated storage. Repeating the Roman IV mouse checks
with this build also refused the standing tree and produced two
five-step connections. Both were saved and reloaded successfully.
