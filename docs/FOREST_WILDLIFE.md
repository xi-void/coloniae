# Forest wildlife playtest

The `forest-wildlife` Cargo feature lets a planted grove supply a hunter
as it matures. Try it in a separate save slot. Place a hunter near a
forest edge, connect the road and let a forester fill nearby clearings.
Press **V** to speed up play. Watch for returning hunters, new animals
and food reaching the HQ. Then cut back the grove and see how it recovers.

Run from the checkout with your installation path.

```sh
cargo run --release --locked --features forest-wildlife -- --data "$HOME/Games/siedler2"
```

Return to the normal rules with `cargo run --release --locked -- --data "$HOME/Games/siedler2"`.
Both commands build the same executable path. The feature is a build choice
and is absent from native saves. Use the same choice to resume a test or
replay it. Extra animals change subsequent gameplay RNG draws.

Version 2 prints `coloniae: forest-wildlife v2 enabled` on stderr at
startup, including with `--version`. You can resume an existing game.
To reproduce an earlier run exactly, keep its executable and rules.

## Birth schedule

The feature starts births at 32 mature trees in a 16×16 block.
A block with 65 or more trees and fewer than two prey gets twice as
many chances as in v1. Once a pair is present the v1 schedule resumes.
The engine counts local prey at each visit, so migration can change
the rate without any hunter nearby. No visit adds more than one animal.

| Mature trees | With 0–1 prey | With 2–3 prey | Local birth limit |
| --- | ---: | ---: | ---: |
| 0–31 | — | — | 0 |
| 32–64 | 256 s | — | 2 |
| 65–127 | 64 s | 128 s | 4 |
| 128–256 | 32 s | 64 s | 4 |

Intervals use game time. At 16× the two shorter refill intervals are
four and two real seconds. The cursor determines when the first check
falls. A change in cover or prey count leaves the cursor in place.
The default build still checks blocks with at least 65 mature trees
once per 256 seconds and stops at four prey.

Trees count at their current growth stage, regardless of who planted
them. A grove on a boundary contributes to each block separately. The
playtest places the animal at the first mature tree free of animals and
local work claims. Ducks and polar bears do not count as prey. No hunter
is needed for births. Cutting wood never removes existing animals.
Roaming can bring animals in or let new ones appear after others leave.

The [original population thresholds](M008_BUILDINGS.md) and
[later scheduling evidence](ARCHAEOLOGY.md#production-and-wildlife)
inform the default. The lower threshold and extra visits are experimental.
The existing 8-bit cursor advances once each second. Eight offsets
spaced 32 positions apart allow one, two, four or eight visits per
256-second sweep. This costs at most eight block checks each second.
The save layout is unchanged. Only an admitted birth draws a species.

## Reproducible comparison

Run both commands from a patched checkout.

```sh
cargo test --release --locked --lib forest_yield -- --ignored --nocapture
cargo test --release --locked --lib --features forest-wildlife forest_yield -- --ignored --nocapture
```

### Version 2 on M016.8

The 100,000-tick comparison uses seed 1234 on a 64×64 meadow with
one prey species. The eight-column grove starts ten steps east of a
connected hunter. Deliveries count ham at the HQ. The last three columns
count animals across the whole map in separate runs without a hunter.

| Mature trees | Default ham | v1 ham | v2 ham | Default animals without hunting | v1 animals without hunting | v2 animals without hunting |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| 48 | 0 | 49 | 49 | 0 | 32 | 32 |
| 80 | 49 | 97 | 137 | 42 | 66 | 68 |
| 100 | 49 | 97 | 137 | 42 | 66 | 68 |
| 128 | 49 | 137 | 137 | 42 | 80 | 86 |

At 80 trees the v2 hunter delivered 40 more ham than in v1. At 128
trees the hunter delivered the same amount in both versions. The v1
figures at 100 trees come from the original playtest report. The local
v1 run covered the other four densities. In v2, 11 animals remained
with a hunter at 100 trees and 31 at 128 trees.

The fixture uses synthetic terrain and one prey species. Travel time
and transport can affect deliveries. Long games on installed maps and
the effect of adding a second hunter remain open.

## Regression checks

The regular tests exercise sustained deliveries, density thresholds,
occupied trees, live tree changes and RNG draws when two blocks refill
in the same second. A 12,000-tick continuation compares uninterrupted
play with repeated native save reloads across the frame wrap.
Use `cargo test --locked --lib buildings::forest::` and
`cargo test --locked --lib --features forest-wildlife buildings::forest::`.

The installed AKARTE07 replays use seed 1234. Roaming advances the same
slope speed cycle as workers. The economy replay has two animals at the
first mill delivery in v2 and none at that point by default. In the
50,000-tick economy replay both builds extracted 53 units and produced
26 tools. The default run recorded 905 deliveries and v2 recorded 902.
In the separate export replay, both builds check cargo, motion and
pixels at six points from stone pickup through the donkey's return
from the store.

| Event | Default tick | v2 tick |
| --- | ---: | ---: |
| First mill delivery | 196 | 198 |
| First fresh mail | 17,373 | 17,277 |
| Road upgrade | 20,683 | 20,694 |
| Donkey departs with stone | 20,742 | 20,725 |
| Donkey inside store | 20,796 | 20,783 |
