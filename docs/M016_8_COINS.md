# M016.8 follow-up · Academy coin allocation

30 December 2026 · Baseline `7057017` · German Gold 1.51

## What happened on Der Ring

**Observed native behavior.** The [wildlife v3 replay](FOREST_WILDLIFE.md#der-ring-and-the-military-academy)
uses normal starting stock and seed 1234. A test pilot operates the
home seat. It issues the same economic orders as a rival. There is no
such pilot for the human player in ordinary play.

The original pilot ordered the Academy at tick 154,360. The mint
finished at 158,445 and the Academy at 160,605. At the 160,760 sample
the first coin had been minted. At 160,840 the planner had reduced
the number of enabled posts from 30 to 21. The first receipt was at
a fortress at 161,701. By 250,000 five fortresses had received four
coins each and a sixth had received three. The Academy had twelve
privates, no inbound coin and no promotion. The old regression and a
separate instrumented run agreed on all 23 receipts.

**Verified native cause.** The [district review](../src/logistics/campaign/computer/production.rs)
left every garrison with at least four places enabled. In practice
this exempted both watchtowers and fortresses. The Academy shares the
fortress base weight. [Direct mint output](../src/logistics/industry.rs)
competes on demand and route cost. A coin can bypass storage entirely.
Warehouse requests use weight and flag order. Neither path guaranteed
an empty class a turn. A later shortage of gold limited total output.
It cannot explain the destinations of the coins that were made.

## Changes and controls

The [new garrison default](PLAYTEST_AKARTE06.md) already applied to
completed human posts. Computer posts and fresh entrances after capture
started enabled. Both paths now register a post with new coin orders
blocked for every owner. Construction inputs remain open. The winner
keeps coins inside a captured post. The Academy remains a separate
workplace. Existing saves retain their switches.

The computer can enable a post when its land district has a free coin
or evidence of mint supply. If a local Academy is running with a positive
target and has trainees or lower ranks available, all four types yield
below the existing threshold of four free coins. The planner uses
the ordinary player switch. A pending warehouse reservation can be
released. A porter who has left keeps the load. Human choices, promotion
timing, six coin slots, enrollment, the four-rank pass and the v18
save format are unchanged.

**Controlled comparison.** In an external test build, changing only
the large-post exemption sent the first coin to its original fortress.
The Academy received its first coin at 164,178 and graduated its first
general at 168,219. Blocking posts from the moment of construction
instead gave the first graduation at 167,643. The implemented policy
waits for an active class. This keeps local training available when a
construction project stalls. Neither experiment changed the wildlife
rules. The [Gold source checks](ARCHAEOLOGY.md#foresters-and-new-garrisons)
and [secondary comparison](RTTR_COMPARISON.md#m0168--production-and-training)
cover the control and the engineering trade-offs. Gold has no Academy.

The [controlled rival test](../src/logistics/campaign/tests/defense.rs)
checks each kind of post with a second coin consumer. It exercises
the completion switch, a surplus, one free coin, direct routing,
warehouse reservations and a paused class. The [conquest controls](../src/logistics/campaign/army.rs)
cover recapture, stored coins, reconnection and explicit opt-in.

## Installed replays

The [normal-stock test](../src/logistics/campaign/evaluation/tournament.rs)
checks the site and full class across native saves and reconciles coin
production, consumption, losses and remaining inventory. Each Academy
pass must follow a receipt at that building. A graduation requires an
officer advancing in the class. A promotion at another post cannot
satisfy this check.

On the default build, seed 1234 reached partial construction at 77,680
in both versions. The first full class with a coin moved from tick
85,920 to 81,680. The first sample with a general returning moved
from 114,000 to 86,640. By 250,000 the revised run had minted 80 coins
and spent 79. The Academy received 77, spent 76 and graduated 73 generals.

On the revised wildlife build the same seed 1234 produced 37 coins
by tick 250,000. The original coin arrived at the same fortress at
161,701. The Academy received and spent 36 coins, making 138 rank
advances and graduating 33 generals. Its first receipt and first
graduation matched the isolated policy experiment. The change in
shipments affects traffic and later production. The extra 14 minted
coins are an outcome of this replay. No production rate changed.
The separate seed 42 control reached its construction, funded class
and returning general checkpoints at 82,160, 88,240 and 89,560.

## Separate tournament comparison

The `solo` tournament uses the same map with the installed leader
settings applied to the pilot. Its economy differs from the ordinary
Free Play replay above. Each row compares the previous and revised
builds at 250,000 ticks. Academy graduates count only passes with an
officer advancing. The last column also counts generals trained at posts.
Training receipts exclude coins still in storage or on the road.

| Build and seed | Academy receipts | All training receipts | Academy graduates | All generals |
|---|---:|---:|---:|---:|
| Default 1234 | 51 → 86 | 109 → 112 | 32 → 42 | 53 → 51 |
| Default 42 | 23 → 42 | 77 → 77 | 20 → 38 | 38 → 49 |
| Default 8675309 | 27 → 54 | 85 → 89 | 17 → 44 | 40 → 55 |
| Wildlife 1234 | 0 → 59 | 56 → 66 | 0 → 56 | 20 → 58 |
| Wildlife 42 | 23 → 24 | 55 → 24 | 17 → 18 | 29 → 18 |
| Wildlife 8675309 | 0 → 67 | 116 → 71 | 0 → 64 | 38 → 64 |

Neither failed wildlife control lacked coins. In the 8675309 game
all 116 receipts came after the first trainee entered. Before the fix,
none of the six tournament starts sent any coin into storage. This
explains why a change to the warehouse queue alone would miss the
problem. The default runs already graduated soldiers, but the first
Academy graduation moved from ticks 139,995–157,979 to 101,211–105,627.

Two starts produced fewer generals overall. On default seed 1234,
the Academy trained ten more generals and posts trained twelve fewer.
On wildlife seed 42 the economy minted 24 coins compared with 57.
Only three of the 24 were minted after tick 125,000. Coal inventory
was zero at both 125,000 and 150,000 while gold inventory rose from
nine to 35. All 24 coins reached the Academy. This comparison does
not isolate the cause of the later coal shortage.

For each revised build a separate process resumed the seed 1234
checkpoint at 125,000. All 26 sampled checksums, 26 military rows,
806 resource rows and 832 building rows matched through 250,000, as did
all events (11,127 default and 9,993 wildlife). The wildlife checkpoint
also repeated byte for byte. Only `paths`, `misses` and `nodes` differed
in the summaries, consistent with the [cold road search cache](M016_3_VERIFICATION.md#deterministic-continuation).
Default recorded two extra failed searches and 131 extra node visits.
Wildlife recorded one extra failed search and seven extra visits.

## Player checks

On the default Linux release, used a private Xvfb display, temporary
XDG directories and the German menus at 640 × 480. Started Free Play on
AKARTE06, built a barracks and connected its flag to HQ. At tick 2,172
the stop sign was visible on the map and **Baracke** showed a crossed
coin. Enabled delivery and saved at 2,456. Disabled delivery and checked
the crossed coin at 2,729. Reloading restored 2,456 and cleared the
sign. Reopening the save in a second session showed the enabled coin.
The separate Roman I smoke test restored tick 80 paused and exited with
Escape. No physical display or new DOSBox comparison was used.

## Verification

* Linux x86_64, Rust 1.100.1. `cargo fmt --check` and
  `cargo clippy --all-targets --locked -- -D warnings` passed. Strict
  Clippy also passed with `--features forest-wildlife`.
  `cargo test --locked` passed 572 tests with 214 ignored.
* `cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture`
  passed 786 tests on the default build (691 library, 58 binary,
  31 installation, five migration and one routing). This run used
  German Gold, a SoundFont and the occupation, expedition, seafaring,
  Guardhouse and production input saves. Some tests return early
  without optional inputs. The private Roman II dispatch save was
  unavailable, so its updated reconnection sequence remains unverified.
  The independent capture, recapture and reconnection tests passed.
* The wildlife check used an isolated copy of the source and an
  optimized `rustc --test` library runner with Cargo release dependencies
  and the feature enabled. The two Der Ring checks and the remaining
  693 library tests passed. An extra tracing test in that copy was
  run separately. Wildlife binary and integration tests were outside
  this run.
* `cargo build --release --locked` produced `target/release/coloniae`
  with SHA-256 `ed5e8062792be68b6f3af8828b03fc13c57a9092225ecfb93035c093ba1e83be`.
  `--inspect 33 38` reported a large site on MISS200. The
  [default release examples](TESTING.md#default-checks) completed
  under concurrent test load. The clock ran 1,163,520 ticks with
  median batch mean 9.84 ns per tick. The routing grid of 2,304 flags
  and 4,464 roads took 68,862 walking expansions and 63,372 ware
  expansions across 256 queries per mode. All 375 installation files
  retained their original SHA-256 digests.

### Separate historical checks

Two [older private comparisons](M016_8_VERIFICATION.md#separate-historical-failures)
failed identically on the original and revised default builds. The
Roman II HQ loss case lacked the catapult at (41, 16) before capture.
The Roman III stranded coins arrived at 63,574 and 65,859 on both
builds, against expected ticks 63,589 and 65,764. The Roman II mouse
follow-up and reload passed on both, with occupation at 54,609.
These checks used `S2_DEFEAT_SAVE` and `S2_STRANDED_SAVE` separately
from the installation suite. Historical expectations remain unchanged.

## Reproduction

Use the [German installation and a fresh output directory](TESTING.md#installation-checks).
Run the following on each revision for the tournament. The regular
stock competition test runs on both configurations in the revised tree.
On `7057017` the competition test only exists in the wildlife build
and checks the original failure.

```bash
export S2_DATA="$HOME/Games/siedler2"
runs=$(mktemp -d)
for build in default forest-wildlife; do
  runner=(cargo test --release --locked --lib)
  if [[ $build == forest-wildlife ]]; then
    runner+=(--features forest-wildlife)
  fi
  "${runner[@]}" academy_on_der_ring -- --ignored --nocapture
  S2_AI_CASES=solo S2_AI_SEEDS=1234,42,8675309 S2_AI_TICKS=250000 \
    S2_AI_CHECKPOINT=125000 S2_AI_DIR="$runs/$build" \
    "${runner[@]}" ai_tournament -- --ignored --nocapture
  S2_AI_CASES=solo S2_AI_SEEDS=1234 S2_AI_TICKS=250000 \
    S2_AI_RESUME="$runs/$build" S2_AI_DIR="$runs/$build-resumed" \
    "${runner[@]}" ai_tournament -- --ignored --nocapture
done
```

In `decisions.csv`, count `coin_received` at each `ready_Academy`
coordinate and `academy_pass` events with the officer bit (8) set.
Compare with `coins_delivered` in `military.csv` and `new_generals`
in `summary.csv` at the final tick.
