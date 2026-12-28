# M017.5d.1 · Cozy production controls

28 December 2026 · Native Linux x86-64 · Base `950d295`

Click a completed workshop, mine, farm, iron smelter or shipyard.
Plain steel and brass gears mean production is enabled. A red cross
in the upper right means production is stopped. Click the button to
change that state. A workshop can be enabled at 0% or have a nonzero
percentage after a stop.

## Binding and scope

The [Gold handlers](ARCHAEOLOGY.md#m0175d1--production-switch) and
the German DOSBox check establish the current-state convention. The
[shared button](../src/render/interface/context.rs) keeps its 32 × 32
hit area, tip 545 and captured release. The [Cozy painter](../src/render/interface/paint/icons.rs)
uses window cell 22 in both states. The [inventory painter](../src/render/interface/paint/skin.rs)
places the 12 × 12 Stop badge from cell 62 in the upper right. Both
layers move down one logical pixel on press. The badge is a picture
only. Production dispatches `Manage::Production` for the same flag.

The forester shares the switch. Lookouts and running catapults have
none. The [legacy catapult](M015_CATAPULTS.md) resume action disappears
after use. Shipyard mode (IO 200/201), military coin delivery (300/301)
and warehouse policies follow their own input and paint paths.

Gold remains the default. Packs omitting `window_icons` retain the
installed IO 178/179 pictures. The [pack contract](M017_1_COZY_PROFILE.md#authoring-contract)
still requires inventory and all three densities for declared window
icons. No artwork was added or changed. The existing sheets remain
**Unverified**. No gameplay, save, AI or timing changes are included.

## Reproduce the comparison

Use the [installation variables](../README.md#verify) and an isolated
copy of Roman IV in `S2_SIEGE_SAVE` (v15, tick 112386, payload CRC32
`8c2b15dd`). The [capture test](../src/render/interface/acceptance/visual/production.rs)
returns early without that copy. Set `S2_UI_FRAMES` to a new private
temporary directory or omit it to log checksums only.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
frames=$(mktemp -d)
S2_UI_FRAMES="$frames" cargo test --release --locked --lib visual_sakura_production -- --ignored --nocapture
cargo test --release --locked --lib visual_coverage_filters -- --ignored --nocapture
cargo test --release --locked -- --include-ignored --nocapture --test-threads=2
cargo build --release --locked
app=target/release/settlers2-rs
"$app" --asset-inventory "$frames/gold.csv"
"$app" --visual-profile cozy --asset-inventory "$frames/cozy.csv"
"$app" --visual-profile cozy --windowed --resolution 640x480 --silent
```

The test opens the first matching building on a fresh continuation
of `DATA/MAPS/MISS203.WLD` for each case. The camera centers on
that building at 100%, with palette step zero, German labels and
automatic UI scale. Exact frame sizes are 640 × 480, 1280 × 960 and
1920 × 1440. The latter two are test dimensions. Each switch is
pressed and released through the interface and refreshed after a tick.
The legacy stop is set up by command because a running catapult has
no stop button. The shipyard test also operates the adjacent selector.

## Matched frames

The baseline used the same capture routine with the previous renderer
and its IO keys. The new test removes the installed 178 and 179 pictures
when the pack supplies window icons. Each scale has 28 views per profile.
They cover sawmill, iron mine, farm, iron smelter, shipyard, forester
and metalworks in both states, a running and a stopped catapult, a
warehouse and a guardhouse. The sawmill, shipyard and legacy resume
control also have hover and held views.

All 84 native Gold frames matched byte for byte. Of the 84 Cozy pairs,
75 changed only within the switch. The nine running catapult, warehouse
and guardhouse pairs were identical. The enabled iron mine showed 0%
and the stopped smelter showed 95%. The gauge stayed independent.

For each scale, the button check compared the visible gears with cell
22 and the stopped overlay with cell 62, excluding pixels under the
hand. The badge starts at logical (16, 4) within the button. The gear
and badge move down 1, 2 and 3 screen pixels respectively at 1×, 2× and
3×. For each matching enabled and stopped pair, every difference inside
the button fell on a nontransparent badge pixel.

All 168 release captures matched the development captures byte for
byte. The private gallery contains the 84 Cozy pairs as lossless PNGs
at the original resolutions. Their decoded RGB values matched the
captures.

| Sawmill frame CRC32 | Gold before and after | Cozy before | Cozy after |
| --- | --- | --- | --- |
| 1× enabled | `276d4d4f` | `427dcf80` | `820f14c5` |
| 1× stopped | `28c0655c` | `5641b6f7` | `8f37f84a` |
| 2× enabled | `017421d5` | `0ba38d78` | `746bc4c5` |
| 2× stopped | `ffd6aa32` | `93767323` | `0fe6c897` |
| 3× enabled | `8b3d1f4b` | `cfdea47a` | `57b2462e` |
| 3× stopped | `8070641e` | `4d6d7f91` | `29b48f23` |

## Artwork coverage

The asset inventory dropped only IO 178 and 179 from the installed
icons needed by the complete Cozy pack, from 203 to 201 per landscape.
IO 200/201 and full sprites 300/301 remain. Gold (211) and a private
copy of Cozy with just the `window_icons` line removed (303) produced
byte-identical CSVs compared with their respective baselines. All 84
Cozy frame CRC32s for that older pack configuration also matched.

To check fallback, use an external directory with that copy as
`visuals/cozy` and the existing `locales` directory. Run the compiled
library test executable from there with
`--ignored --nocapture visual_sakura_production`. For the inventory,
pass the same pack directory to `--visual-pack` alongside
`--visual-profile cozy`.

## Regression checks

Formatting and strict all-target Clippy passed. The standard test run
passed 493 checks with 191 ignored. Incremental compilation and debug
information for development and test builds were off to save disk space.
The three paired 100,000-tick runs retained the [M017.5d](M017_5D_ROADS_AND_HELPERS.md#results)
save CRC32s `65d8f0a4`, `ebfa3606` and `16522e56`.

The installed release suite reported 684 passes (594 library, 58
binary and 32 integration). The optional soldier, dispatch, trade,
archipelago and direct service saves were unavailable. Their gated
checks returned early. The production test ran with the siege save.
SHA-256 confirmed all twenty original saves were unchanged.

All 17 [example and soak checks](../README.md#verify) passed using
the compiled release examples and library test executable. The linked
mills run at seed 1234 completed 100 sites in 100,000 ticks with 1,299
deliveries and no jobs stalled for 2,400 ticks at the end. The Roman I
replay ran 3,490,560 commands in 1,163,520 ticks. Its median batch mean
was 1.62 µs per step on the local X270 during compilation. This sample
does not establish a performance target.

## Native walkthrough

The Linux release ran on an isolated Xvfb screen with CPU presentation,
German text and a copy of the Roman IV slot. From the launcher,
Fortsetzen opened the settlement. At the sawmill, dragging off the
pressed button cancelled the action. Clicking stopped and resumed
production with the gauge at 89%. At the shipyard, changing boat to
ship left production stopped. Resuming kept the ship selection.
The guardhouse coin control and the harbor's Stop policy for logs
each toggled and returned to their original state. The game returned
to the launcher and exited normally.

The release test build also passed the launcher, sawmill stop and
resume, and exit sequence. Its three asset inventories matched the
standalone release. The final M017.5d.1 `cargo build --release --locked`
reproduced the initial standalone executable at `target/release/settlers2-rs`
with SHA-256 `653cf29788758099e6f39156ed83a028d7de25943788daf98d034f4eb7863d38`.

The comparison files and saves remain outside the repository. Physical
display review and artwork licensing remain open. The DOSBox check
establishes how German Gold shows state at 0%. The pixel comparisons
above cover native rendering.
