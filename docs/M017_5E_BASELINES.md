# M017.5e · Cozy window baselines

## What moved

**Observed native behavior.** On `2317971`, the English flag menu at
1920 × 1080 Auto lifted “Pull down flag” and “Call in geologist” three
pixels above “Build road” and “Send out scout”. The 32-pixel strip
centered each bitmap's visible bounds. A tail below the baseline moved
the entire line up. An accent could move it down.

**Intentional engineering deviation.** The supplied
`Cozy-Activity-Baseline.patch` used a capital to anchor the Activity
caption. The adapted [renderer](../src/render/interface/paint/skin.rs)
shares that calculation across both Cozy window fonts. It measures the
capital before width fitting and reserves space for the lower of the
capital and lowercase tails. This matters for “Quarry” in a short strip.
Only ink that would cross an edge can move the baseline. The existing
height retry handles oversized Nunito text. Eczar keeps its original
size even if an unusually tall line exceeds the available space.

## Audit

| Surface | Result |
| --- | --- |
| Activity, Main selection, Tools, Stock, Buildings, Productivity and depot inspections | All use the shared tip painter. The two English reference captions keep their original pixels. |
| Distribution of goods, Options, audio, charts, building controls, ships and trade, file and confirmation dialogs | Centered Nunito labels and buttons shared the same ink-dependent centering. The distribution labels now use the space above each bar so that tails clear its border. |
| Window headings, the wide Game menu button and Post | Eczar used the same tight bitmap centering. The title text area now ends one logical pixel above its rule. The rule, controls and hit areas stay in place. |
| Launcher and browsers | Already used capital metrics. No change. |
| Fixed cells, explicit bitmap positions, documents, stock counts, percentage gauges, HUD speed and map labels | Retain their separate placement. No change to Gold or input handling. |

This table covers paint paths. The frame checks sample representative
windows. They do not exercise every possible campaign state or custom name.

## Reproduce

Use the [installation settings](../README.md#verify) with both German
and English resources. The [raster tests](../src/render/interface/paint/skin/baseline.rs)
compare complete glyph images, including horizontal positions. The
installed test covers 26 action and tab captions plus 31 building names
in each language. It checks both possible strip heights at fractional
scales, across all six UI settings at 854 × 480 and 1920 × 1080.

```sh
cargo test --locked --lib skin::baseline -- --include-ignored
cargo test --release --locked --lib visual_sakura_ -- --ignored --test-threads=2
```

For manual review, load an isolated copy of the Roman IV siege save
(`MISS203.WLD`, tick 112386, payload CRC32 `8c2b15dd`). Pause and click
the flag at (18, 27). Move across both tabs and the four lower buttons.
Open Main selection with **M** and compare the tips for Stock, Buildings
and Distribution of goods. Switch language and scale with **F12**.
The private native comparison uses this flag as the camera center,
100% camera zoom, seed 1234 and palette step zero. No new DOS captures
were taken.

## Verification

**Manual verification passed on 2026-12-29.** The user confirmed the
window text alignment in the Cozy Linux release running fullscreen at
1920 × 1080 on the physical display.

The comparison against `2317971` paired 376 native frames per profile.
All Gold window crops matched byte for byte and all Gold full-frame
CRC32 values matched. Gold and Cozy asset inventories were identical
to their respective originals. The simulation checkpoint was unchanged
after drawing.

The 144 Cozy Activity frames cover six hover positions per language,
resolution and scale. The button areas matched exactly. All 24 English
road and scout strips matched byte for byte. At 1080p Auto, the English
flag removal, geologist and display captions moved down three pixels.
The private gallery contains 288 matched Cozy pairs, including the other
windows. Its PNGs match the native RGB crops.

The Linux release ran under Xvfb with MIT-SHM at 854 × 480. From
Continue, the session paused at tick 112413, hovered the English flag
actions, switched to German and checked Main selection at 75% and the
flag at 125%. It returned to the launcher and exited normally. All 20
source save hashes matched.

`cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
and `cargo test --locked` passed (496 tests, 194 ignored). The bilingual
baseline test and six focused installation checks also passed. The latter
cover Gold window crops, save and load frames, options, distribution,
desktop geometry and live drawing.

The release suites passed 600 library, 58 binary, 31 installation and
one routing test. These totals overlap the portable checks. The release
runs used both installed editions and isolated copies of nine saves.
The [Roman IV checksums](M017_4B_2_CAMPAIGN.md)
identify the expedition and service copies. The optional soldier,
dispatch, trade, archipelago and direct-service checks return early
without their private saves. Extended soaks were outside this check.

```sh
cargo test --release --locked --lib -- --include-ignored --test-threads=2
cargo test --release --locked --bins --test installation --test routing -- --include-ignored --test-threads=2
for example in baseline routing replay viewport delivery timber economy campaign
do
    cargo run --release --locked --example "$example"
done
```

All eight examples completed. The economy checkpoint at 50,000 ticks
had payload CRC32 `7afe4169`. The stationary desktop in the viewport
example measured 1.49 ms median and 2.18 ms at the 95th percentile
of CPU time per frame on this shared host.

`cargo build --release --locked` produced `target/release/settlers2-rs`
with SHA-256 `ced6e61358df4e72b0687805ebdcc17f405c24d29d6f3079d8047d4b83653583`.
