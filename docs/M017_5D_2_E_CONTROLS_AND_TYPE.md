# M017.5d.2 and M017.5e · Cozy building controls and type

28 December 2026 · Native Linux x86-64 · [M017.5d.1 baseline](M017_5D_1_PRODUCTION.md)

At a completed Roman campaign shipyard, click the boat or ship to change
the order. The gears beside it stop or resume production. At a military
post, click the coin to change delivery. A cross means new deliveries
are off. A coin can still be present. Neither stock nor a workshop's
percentage selects its switch picture.

On the map, press **C** for building names and **S** for status.
Each key toggles its own row. The [Gold handlers](ARCHAEOLOGY.md#m0175d2-and-m0175e--building-controls-and-type)
supply the interaction and precedence rules. The same owner and
exploration checks run before either profile draws a label.

## Source and bindings

The supplied `Cozy-Controls-Type.zip` had SHA-256
`9fcf80b4b6c979d04a89c13a1287a7a8a2db8716b5b9b5b62631e607271ac2b1`.
The tree already contained the production gears. The changes use
`Controls-after-production.patch` followed by `Cozy-type.patch`.
The following roles follow the archive's asset inventory. Cells are
zero-based. No new pictograms were created.

| Role | Cozy source | Installed fallback |
| --- | --- | --- |
| `shipyard.boat` | Inventory 30, Boat | IO 201 |
| `shipyard.ship` | Window 15, Expedition | IO 200 |
| `military.coins.enabled` | Inventory 15, Coin | Full IO 301 |
| `military.coins.disabled` | Coin with Stop | Full IO 300 |
| `workshop.enabled` | Window 22, Productivity | IO 178 |
| `workshop.stopped` | Gears with Stop | IO 179 |
| `badge.stop` | Inventory 62, upper right | Part of the installed picture |
| `hud.text` | Existing Eczar display face | Installed heading glyphs |
| `hud.reading` | Nunito Bold 700 | Previous caption and label paths |

[Window and stock atlases](M017_5C_1_WINDOW_ICONS.md) retain their
Unverified provenance. The pack's HUD provenance field remains unchanged.
The [font](../visuals/cozy/fonts/nunito-bold.ttf) matches the archive
byte for byte. The [licence](../visuals/cozy/fonts/OFL-Nunito.txt)
omits one trailing space. Copyright 2014 The Nunito Project Authors,
SIL Open Font License 1.1. Font SHA-256
`ad443e47990c5fc4b263693b3018b7807868263b8c42ccb1115e030158931960`.

The [profile contract](M017_1_COZY_PROFILE.md#authoring-contract)
keeps the reading face independent of the window icon set. A declared
face must load. Without it, existing packs keep their prior typography.
Without window icons, installed control pictures remain available.
Without the window skin, both captions and map labels use installed
glyphs. A declared reading face still undergoes validation but does
not count toward active font coverage in that configuration.

Both profiles still require the [installed adapter](M017_1_ASSET_INDEPENDENCE.md).
IO and RESOURCE load at startup. Names and status still use localized
game strings. Explicit CANVAS positions, fixed cells, team swatches,
graph scales and documents keep the existing metrics. The launcher
and decorative titles keep their current faces. No standalone mode,
rules, save format, AI or distribution changes are included.

## Layout

[Reading text](../src/render/interface/paint/skin/reading.rs) uses
physical pixels and the existing desktop sampling grid. A label fits
inside its control before it enters the window's drawing queue. The
stock count is centered below its item. A later window can cover the
text along with the control. The map uses a dark outline and the
existing 12-pixel inset. Map names and status stay on separate lines
when either line is hidden or a tall inspection changes the desktop.

At 1920 × 1080 Auto and 100% camera zoom, the name targets 17 px
and the status 15 px. The name size follows the requested UI scale
within 12–24 px. The status is two pixels smaller. To separate adjacent
names, long strings fit within two projected tile widths less eight
pixels for outlines and spacing. At distant zoom the available width
has a 56 px floor and the nominal size steps down to 12 px. Very dense
groups can still overlap at 25% camera zoom. Both rows stay available.

An unstaffed or stopped workshop uses red. Productivity below 15% uses
red, 15–49% amber and 50% or above green. Construction and garrison
status use gold.

## Repeat the checks

Set the [installation variables](../README.md#verify) and use a private
copy of Roman IV in `S2_SIEGE_SAVE` (tick 112386, payload CRC32
`8c2b15dd`). The [control](../src/render/interface/acceptance/visual/production.rs)
and [type](../src/render/interface/acceptance/visual/reading.rs) tests
return early without it. Use a fresh private directory under the system
temporary directory or omit `S2_UI_FRAMES` for hashes only.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
frames=$(mktemp -d)
S2_UI_FRAMES="$frames" cargo test --release --locked --lib -- --ignored --nocapture --test-threads=1 visual_sakura_production visual_sakura_reading visual_sakura_windows visual_sakura_inventory visual_sakura_window_icons
cargo test --release --locked --lib -- --include-ignored --nocapture --test-threads=2
cargo test --locked --test installation -- --ignored --test-threads=2 gold_dos_window_crops_match_native_rgb gold_save_and_load_frames_match_german_dos_at_native_pixel_scale gold_options_audio_panels_documents_and_host_events gold_distribution_tabs_buttons_and_non_interactive_bars all_game_desktops_keep_ui_controls_centered_and_accessible live_frames_match_fresh_worlds_and_sample_the_hand_without_moving_the_selection
cargo build --release --locked
app=target/release/settlers2-rs
"$app" --asset-inventory "$frames/gold.csv"
"$app" --visual-profile cozy --asset-inventory "$frames/cozy.csv"
"$app" --visual-profile cozy --windowed --resolution 854x480 --silent
"$app" --visual-profile cozy --windowed --resolution 1920x1080 --silent
```

The map matrix centers on the headquarters at (17, 28) in
`DATA/MAPS/MISS203.WLD`, seed 1234, palette step zero. It covers both
languages at 854 × 480 and 1920 × 1080 with Auto, Original, 75%, 100%,
125% and 150% UI. Each case cycles through neither row, names only,
both and status only. It also opens overlapping windows, compares
the live and fresh frames and checks restoration after dismissal.
Auto adds a 25% camera overview, pan and full wrap. The building
matrix uses 640 × 480, 1280 × 960 and 1920 × 1440 at 100% camera zoom.

## Verification of the initial release

Formatting and strict Clippy passed. The portable suite passed 495 tests
with 192 ignored. The optimized library test executable passed all 597
tests with `--include-ignored`. Six additional installation tests passed
using the debug integration test executable. The test counts overlap.
The installed runs used the Cargo-built harnesses directly with the
filters above. The five optional soldier, dispatch, trade, archipelago
and direct-service saves were unavailable. Those fixture checks return
early. No further examples or extended soaks were run for this update.

Against the M017.5d.1 build, all 362 matched Gold frames were identical
byte for byte. Of 386 matched Cozy frames, 310 changed and 76 stayed
identical. All 360 live map checks agreed with the expected change scope,
including unchanged Cozy maps with both rows off. The comparison uses
native frames. No new DOS captures were taken for these two milestones.

At 1×, 2× and 3× the coin states differed only within the Stop badge's
alpha mask at rest, on hover and on press. Changing the ship order
left the adjacent production button identical. The installed tests
covered all four garrison types, committed coins, shore failure,
noncampaign visibility and save restoration of the two settings.

The Gold and incomplete pack asset inventories matched M017.5d.1
byte for byte. In world set 0 the complete Cozy inventory now reports
197 icon entries and 344 font entries. All three world sets exclude the
six replaced icon keys. A pack without `reading_font` still loaded.
The loader rejected missing, parent-relative and malformed font inputs.

The Linux release opened an isolated copy through **Fortsetzen** at
854 × 480 on Xvfb with CPU presentation. With C and S active, changing
from boat to ship left the yard stopped. Resuming at 0% kept the ship.
The guardhouse retained its coin when delivery was switched on and off.
The session switched from German to English and back and cycled through
all six scales with Options over the guardhouse. It returned to the
launcher and exited successfully. All 20 source save hashes matched.

`cargo build --release --locked` produced `target/release/settlers2-rs`
with SHA-256 `923c2ad80fb01bb3defcd219638328f53c57a421a78eeda820bd1a2f9520bdca`.
The private review gallery holds 50 matched before/after pairs and nine
control-state comparisons outside the repository. The user confirmed
that the release worked in manual testing. The existing atlas
provenance review remains open.

## Review before commit

The inventory listed `hud.reading` on a HUD with a reading font but
no window skin. That configuration uses the installed bitmap glyphs.
The inventory now omits this inactive entry in all three landscapes.
The partial pack produced the same CSV with and without the font
declaration. The Gold and complete Cozy inventories each matched the
manually checked build byte for byte.

The shipyard test now applies the return order after reloading and
checks the selector and production setting in both directions. The
map test switches language and scale with both overlays still enabled
at a fixed tick. It compares each live frame to a fresh redraw.

```sh
cargo test --locked --lib -- --ignored --test-threads=2 visual_sakura_partial_hud visual_sakura_reading visual_sakura_production visual_coverage_filters_are_reversible all_new_buildings_use_gold_icons_real_construction_and_live_windows
```

The rebuilt Linux executable passed the 854 × 480 Roman IV walkthrough
with C and S, shipyard orders, production, coin delivery and a live
German–English–German language switch. The source save was unchanged.
Release SHA-256
`7a6ac392b4e367bbdaf2e9b11b18f494d82f32cefd9f4c31339e79a2140c8a16`.

Formatting and strict Clippy passed again. The portable suite passed
495 tests with 193 ignored. All five focused library tests passed when
enabled, including the new partial HUD check. The six desktop checks
and three `visual_` installation checks passed. Frame CRC32s matched the decoded
RGB data in all 32 map and 24 building-control images shared with the
private review gallery.
