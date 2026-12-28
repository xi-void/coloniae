# Campaign CPU barriers

28 December 2026 · German Gold · Native baseline `f6f89dc`

The script controls where the computer may found a garrison. It leaves
the choice among legal projects to the native AI. This correction
implements the [permanent scenario rule](ARCHITECTURE.md#campaign-rules-and-computer-strategy)
without starting M016.2. The [M016.1 audit](M016_1_CURRENT_AI_AUDIT.md)
describes the earlier planner.

## What the script controls

The [source and executable investigation](ARCHAEOLOGY.md#campaign-cpu-barriers--28-december-2026)
confirms [Merri's description of Gold distance](https://v5.settlers2.net/reference/concepts/distance/).
Gold tests a circle in raw map coordinates. Each row has unit weight,
even on a staggered row. Neither axis uses a shortcut across the map.
The edge is open. The [RttR check](RTTR_COMPARISON.md#campaign-cpu-barriers)
uses inclusive wrapped hex rings during site scoring.

| Question | Earlier Rust | Corrected Rust |
| --- | --- | --- |
| Active records | Every declaration, radius narrowed to a byte | First ten nonzero records in Gold script order, 16-bit radius |
| Site test | Wrapped hex distance ≤ radius | Canonical building node, direct squared distance < squared radius |
| Subjects | All projects in the construction planner | Computer barracks, guardhouses, watchtowers and fortresses |
| Enforcement | One search loop | Shared site checks on search, road preflight and final placement |

The [RTX reader](../src/assets/mission.rs) interprets the shipped
declarations. Active counts from Roman I through X are 0, 0, 2, 4, 0,
10, 5, 4, 2 and 2. Roman VI's eleventh declaration would cover 428
additional nodes. DOS saved only ten. The legacy slot count belongs
to this adapter alone. Native scenarios use a shared slice.

The simulation subtracts in signed 64-bit integers before squaring.
This avoids overflow over the supported argument range. For nonnegative
distance and integer radius, truncating the root then testing strictly
below the radius is equivalent to the squared test. No floating point,
map scan, RNG draw, timing change or new save field is needed.

Each rival receives the same immutable restrictions after its authored
starting orders. Overlap means a single matching circle is sufficient.
The [site validator](../src/logistics/industry.rs) checks the building
before changing the flag, roads or stock. Save restore binds the records
from the verified scenario. Existing sites stay in place. Subsequent
choices may change. These barriers never constrain the human player.
Ordinary Free Play supplies none. General hex distance, route scoring, combat,
ownership, capture, alliances and mission events are unchanged.

## Roman X · Das letzte Tor

The installed `DATA/MISSIONS/MIS_0009.RTX` (SHA-256
`56b900f913f8ac235362ff64f94f5dd2e5b7784d4574e80a605ac455c886bbb8`)
sets the directed alliances 2→1, 1→2 and 1→0 separately from the two
radius-ten barriers at lines 7–11. The fortress at the southern center
is one of three authored orders at lines 106–108. It remains in place.
The loaded `DATA/MAPS/MISS209.WLD` (SHA-256
`4a6a0c3fed16ce36999804b1df57c5f672f2b051e6cfafb938d9ddcae628a213`)
has 128 × 128 nodes.

The [installed test](../src/logistics/campaign/tests/barriers.rs)
enumerates the complete map for each zone. Their footprints are disjoint.
Released means the old test alone refused a garrison. Newly barred means
only the corrected test refuses it.

| Zone and center | Old | Corrected | In both | Released | Newly barred | Changed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Northern mountain pass (39, 29) | 331 | 305 | 295 | 36 | 10 | 46 |
| Southern valley (57, 73) | 331 | 305 | 295 | 36 | 10 | 46 |
| Total | 662 | 610 | 590 | 72 | 20 | **92** |

Separately, all 662 former exclusions cease to apply to non-garrison
projects. Other construction rules still apply. The following counts
intersect the changed military nodes with terrain before settlement.
The WLD site codes 2–4 and the native small-or-larger query agree.
Large plots are a subset.

| Zone | Small or larger released | Small or larger newly barred | Large released | Large newly barred |
| --- | ---: | ---: | ---: | ---: |
| North | 19 | 4 | 12 | 3 |
| South | 21 | 5 | 21 | 2 |
| Total | 40 | 9 | 33 | 5 |

That gives 31 more potential military plots across the map. At startup,
the nine rings around player 1's HQ yield 49 → 56 legal guardhouse
candidates (eight released, one newly barred). Player 2 keeps 29.
This comparison includes ownership, occupancy, flag, spacing and terrain
checks before road trials. A legal plot does not guarantee construction
or a gain in territory.

## Observed native expansion

The test tournament used the installed scripts, passive Roman home,
seed 1234, the same planner and 100,000 ticks on each build. Counts
are completed military buildings and owned nodes. A single run measures
the effect of these particular choices. It cannot predict difficulty.

| Roman X | Posts at 25k | Land at 25k | Posts at 100k | Land at 100k |
| --- | ---: | ---: | ---: | ---: |
| Player 1, earlier | 12 | 1,375 | 45 | 3,466 |
| Player 1, corrected | 14 | 1,512 | 33 | 3,049 |
| Player 2, earlier | 12 | 1,175 | 32 | 1,989 |
| Player 2, corrected | 14 | 1,304 | 32 | 1,980 |

First expansion stayed at ticks 5,287 and 5,573. The first different
order was player 1's sawmill at tick 5,281, moving from (56, 62) to
(58, 65). Ten civilian orders now fell inside the southern circle.
At tick 18,721 a guardhouse went on its exact eastern boundary (67, 73).
None of the 65 new military orders entered either circle. Neither run
placed a guardhouse on a changed northern node. The extra opportunities
in the pass are measurable even though this run did not use them.

**Observed supply limitation.** The quarry moved from (49, 67) to
(55, 67). Applying the existing same-continent, eight-ring
[quarry search](../src/logistics/fields.rs) to the installed object
planes gives nine outcrops with 37 stone at the former site. The nearest
outcrop to the new site is ten steps away. Player 1 produced 37 stone
before the change and zero afterwards. By tick 50,000 the new run had
used all 120 starting stone and had three uncovered stone requirements.
It stayed at 33 posts. The current planner scores distance without
testing quarry yields. Keep that planning limitation for the scheduled
AI work. No resource compensation, scripted delay or site exception
was introduced.

Roman VI provides a direct counterexample to the old geometry. Player 2
ordered a guardhouse at (112, 96) on tick 33,362 and player 1 at
(148, 64) on tick 67,201, both inside active Gold circles. All 85 new
military orders on the corrected build were legal. Eight civilian orders
fell inside active circles. The Free Play duel retained all 221 decision
rows and the same summary, building and resource data across builds.

## Reproduce the checks

The original planner failed two new behavioral tests. In a uniform
scenario, the military site query returned a building and flag pair
inside a barrier, and a planner with only a sawmill available placed
nothing. Both now pass. The six focused checks also cover script width
and vacancy, overlap, both parities, strict edges, seams and corners,
wrapped coordinate aliases, ordinary hex distance, the flag distinction,
human placement, scripted starts and the installed map counts above.

Use the [installation variables](../README.md#verify) and a private
temporary directory. Run the straight case on the baseline and again on
the corrected build in separate directories. The two remaining cases
test the corrected build across a save and a separate process.

```sh
export S2_DATA="$HOME/Games/siedler2"
cargo test --locked --lib computer_barriers -- --include-ignored --nocapture
S2_SESSION=10 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign

runs=$(mktemp -d)
export S2_AI_CASES=roman10,roman6,duel S2_AI_SEEDS=1234
export S2_AI_TICKS=100000 S2_AI_INTERVAL=25000
run_tournament() {
    cargo test --release --locked --lib ai_tournament -- --ignored --nocapture
}
S2_AI_DIR="$runs/straight" run_tournament
S2_AI_DIR="$runs/split" S2_AI_CHECKPOINT=25000 run_tournament
S2_AI_DIR="$runs/resume" S2_AI_RESUME="$runs/split" run_tournament
for f in summary decisions resources buildings; do
    cmp "$runs/straight/$f.csv" "$runs/split/$f.csv"
    awk -F, -v f="$f" 'NR==1 || $3>25000 || ($3==25000 && f!="decisions")' \
        "$runs/straight/$f.csv" | cmp - "$runs/resume/$f.csv"
done
```

For each computer's `found_*` entries in `decisions.csv`, test the logged
building column and row against each active record. Count only new
garrison orders for the military restriction. Completing or reconnecting
a preplaced fortress does not count as a new site.
The [benchmark definitions](M016_1_AI_BENCHMARKS.md) describe the
observation fields and the timing exclusions.

## Verification results

The uninterrupted and checkpointed reports matched byte for byte for
all four CSVs. The separate-process restore matched the corresponding
suffix including the checkpoint census. The tournament checksum covers
the native save and the test pilot. Timing data is excluded.

| Case at tick 100,000 | Baseline CRC32 | Corrected CRC32 |
| --- | --- | --- |
| Roman X | `1fb5d124` | `38095912` |
| Roman VI | `46308943` | `b79745a1` |
| Free Play duel | `769da1b5` | `769da1b5` |

All 19 campaign starts accepted their scripted sites. The installed
continuation test restored at tick 481 and matched each return value
through tick 540, full checkpoints and encoded save bytes for all 19.
The [native release](M017_5C_1_WINDOW_ICONS.md#final-review--28-december-2026)
also opened Roman X in German Gold on isolated X11 at 640 × 480 with
audio disabled. After the diary, F2 and F1 saved and reloaded tick 81.
A second run loaded a tick-179 save from the previous release and
advanced to tick 220. The test copies were private. A complete Roman X
playthrough and direct observation of individual DOS placement decisions
remain open.

### Combined review build

On Linux x86-64, `cargo fmt --check`,
`cargo clippy --all-targets --locked -- -D warnings`,
`cargo test --locked`, `cargo build --release` and `git diff --check`
passed. Two build jobs were used with incremental compilation and test
debug symbols disabled. The standard harness reported 488 passes and
188 ignored. With the [README installation](../README.md#verify),
`cargo test --release --locked -- --include-ignored --nocapture`
reported 586 library, 58 binary and 32 integration passes, zero failures.
Both languages, the SoundFont and nine isolated save fixtures were
available. Optional checks for the soldier, dispatch, trade, archipelago
and direct-service saves returned early. Their continuations remain open.
SHA-256 checks verified all 20 original saves unchanged.

The 24 README example, soak and display commands passed with the
[explicit software GL setting](M017_5C_1_WINDOW_ICONS.md#final-review--28-december-2026)
for pixel readback. The renderer profile, continuous construction,
waterway, siege and 100,000-tick input traces also passed.

| Workload | Local observation |
| --- | --- |
| Clock and replay, repeated separately | 1,163,520 ticks each. Median / p95 batch means were 9.67 / 12.24 ns per clock step and 942.26 / 1,391.04 ns per replay step. |
| Roman X campaign example | 100,000 ticks in 3.09 s, median 15.0 µs and p95 70.8 µs per tick, zero rejected starting orders. |
| Linked mills | 100,000 ticks, 100 completed sites, 1,211 peak workers, 1,299 deliveries, zero 2,400-tick stalls. |
| Maritime with `S2_MARITIME_SAVE="$S2_SERVICE_SAVE"` and `S2_MARITIME_TICKS=100000` | Tick 36,363 to 136,363, 21 restores and two observed legs, one loaded. |

These are local measurements, with some workloads running concurrently.
The final `target/release/settlers2-rs` SHA-256 was
`383477bfd2591fdf98a57b248793fd0d4f3cb8f5af5893dca7b37cddebda3ce0`.
The post-build Roman X smoke test advanced at 1× and exited normally.
