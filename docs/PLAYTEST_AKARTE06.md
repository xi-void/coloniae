# Free Play checks on AKARTE06

## What changed

- **Foresters.** The shared growth query rejected every site touching a
  building. For sites west, northwest and northeast of the forester's
  own hut, the planting query ignores that hut. Selection, arrival and planting
  use the same test. Other buildings still block planting. Flags, roads,
  footprints, fertility, work claims and walking rules still apply. The
  farm and construction queries retain their original clearance rules.
- **Construction gallery.** The activity window used the Roman icon list
  for all nations. It now resolves the human player's nation from the
  same leader record used on the map. If a non-Roman list or picture is
  missing, the button uses a scaled image of the national map building.
  The Academy keeps its shared artwork. Inspecting a captured post still
  uses the original builder's art.
- **Coins.** New human barracks, guardhouses, watchtowers and fortresses
  start with delivery off. Switch it on at the post for local training.
  The Academy still orders coins. Computer players retain their existing
  policy. Already completed posts retain the setting from the save.

## Player checks

The changes apply to campaigns and Free Play. For the Free Play check
we used the German menus, a fresh AKARTE06 settlement and temporary
save slots. We selected Erik with the first wildlife build. The gallery,
coin switch and forester changes are the same in v2.

1. Choose a large site and switch between the small, medium and large
   tabs. Before the fix each tab showed Roman buildings. With the fix
   all three showed Viking buildings.
2. Build a barracks and connect it by road. After completion the stop
   sign appeared on the map and the post showed a crossed coin. We
   enabled delivery, saved at tick 2,345 and disabled delivery. Reloading
   restored the enabled setting.
3. Build and connect a forester with open ground behind the hut. Trees
   grew around it and the grove survived a save and reload at tick 11,961.

We also repeated the three-tab check using the default release with
`VIK_ICON.LST` removed from a disposable copy of the installation.
Each tab showed scaled Viking buildings. The Academy retained its
shared icon on the large tab.

## Regression evidence

The installed gallery test uses KARTE12 with the human in the second
slot. It checks the source of each nation's icons, compares the four
rendered galleries and checks that drawing preserves the replay state.

At tick 14,000 the forester had planted 33 trees, including mature
trees on all three rear nodes. The four human garrison types had coin
delivery off. These five inspection frames changed. Eleven other frames
retained their previous hashes. A control run with the former planting
and coin rules restored all 16 previous hashes.

The Roman I construction replay uses seed 1234. With only the coin
change it reached the gate at the previous tick, 49,513. Rear planting
moved victory to tick 49,493. The [v2 wildlife build](FOREST_WILDLIFE.md)
reached the gate at tick 49,553 with the same commands. The regression
checks the precise victory tick, the final 33 steps after reloading,
gate ownership, diary and chapter unlock in each build.

These are native results. Direct comparisons with DOSBox and a
developed private settlement remain open.

## Reproduction

Run from the repository root with a local German Gold installation.
The [installation checks](TESTING.md#installation-checks) describe the
temporary state directories for the native smoke test.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo clippy --all-targets --locked --features forest-wildlife -- -D warnings
cargo test --locked
cargo test --locked --features forest-wildlife
export S2_DATA="$HOME/Games/siedler2"
cargo test --release --locked --features forest-wildlife --no-fail-fast -- --include-ignored --nocapture
cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture
cargo build --release --locked
./target/release/coloniae --inspect 33 38
```

### 30 December 2026 · M016.8 follow-up

With Rust 1.100.1 on Linux x86_64, formatting and strict Clippy passed.
The installed runs used German Gold and included ignored tests.

| Check | Default | Forest wildlife v2 |
| --- | ---: | ---: |
| Regular tests passed | 570 | 573 |
| Release tests passed with installed data | 781 | 784 |
| 100,000-tick zoom replay CRC32 | `d2421241` | `844abf78` |

Both suites completed with zero failures. The counts include checks
that return early without private saves, a SoundFont or additional
benchmark inputs. The zoom replay compares rendered and headless
continuations within each build. Use the same build to resume a save.

The default release examples `baseline` and `routing` ran headlessly.
The clock completed 1,163,520 ticks with a median of 10.85 ns per step.
The routing grid had 2,304 flags and 4,464 roads. With 256 queries
per mode, walking expanded 68,862 nodes and ware routing expanded
63,372. See the [benchmark commands](TESTING.md#default-checks).

The default executable `target/release/coloniae` reported a large site
at (33, 38) on MISS200. In the 640×480 X11 smoke test, we dismissed the
diary, displayed building sites, paused, saved and reloaded Roman I.
The default release restored tick 47 and the v2 release restored tick
75. Both remained paused and exited with Escape. These ticks reflect
when the operator paused each session. The SHA-256 digests of all 375
installation files were unchanged.

| Release executable | SHA-256 |
| --- | --- |
| Default | `04cebe493fe79bfcf3a146b3e3fbdd16d9cdb579b0a81368aba9aa8bfc043341` |
| Forest wildlife v2 | `9ff8eb8248184301d2cbc3c3b784e00e24c0623de49213ae9622f64095df89ef` |
