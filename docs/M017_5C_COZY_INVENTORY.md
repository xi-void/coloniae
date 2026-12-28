# M017.5c · Cozy inventory, menu hand and building illustrations

Manual review build, 28 December 2026. Run from the repository root
with `./target/release/settlers2-rs --visual-profile cozy`. The default
profile remains Gold. See the [original handlers](ARCHAEOLOGY.md#m0175c--stock-order-and-building-illustrations)
and [presentation changes](DEVIATIONS.md#m0175c--cozy-stock-and-placement).

## What to check

* Cycle goods and people at HQ, storehouse and harbor. Continue to
  reserves at HQ. Open both global Stock pages. At Harbor 8,36, check
  beer, coins, swords and shields. Stop occupies the upper right of the
  affected well and Export the lower right. Both can appear together.
* The picture follows the material or installed job key used by the
  number, tooltip and order. The shipwright precedes the geologist.
  The donkey precedes the five soldier ranks. The last three people
  remain on the short row. Reserves run junior to senior and stationed
  soldiers run senior to junior. Empty workshop inputs and missing coins
  use a dim copy. The donkey breeder has a separate worker and animal.
* Compare the exhausted mine, Bauernhof and Wachstube. The building
  body determines the center. Empty padding, shadow runs and the
  companion shadow picture contribute no weight. Both pictures move
  together. The painter tries 100%, 75%, 50% and 25% in that order.
  It uses a fixed national picture so world animation cannot shift it.
  Post reserves the actual localized lines, optional name and timestamp.
  Building windows reserve the site label, production bar, staffing,
  materials, coins, ranks and action row as applicable.
* Hold a menu button, visit the browsers and open Game rules. The
  fingertip stays on the target. Move into a viewport bar or switch
  focus to see the system arrow. Return to the game and check the
  existing scroll flower and road hands.

## Art and remaining fallbacks

The supplied `M017.5c-Cozy-Inventory.zip` has SHA-256
`b3b16590e3bfff9591cc8ea02817204d1b8ee694b069ea03f1b64c4bfb211368`.
All three [stock atlases](../visuals/cozy/inventory/) match its PNGs
byte for byte. All 31 Material, 30 Job and two Policy cells were checked
against the supplied JSON. No duplicate sources, preview, ZIP, private
save or screenshot belongs in the pack. Provenance review remains open.

The [optional inventory binding](M017_1_COZY_PROFILE.md#authoring-contract)
requires Sakura windows. Coverage lists the three textures in each of
the three landscape sets. Gold and a copy of the M017.5b profile list
none. The previous pack retains installed inventory pictures and marks.
Two disposable packs failed as expected with a missing or wrong-sized
second atlas. Without HUD art the launcher keeps its system pointer.
The installed loading screen also uses the system pointer in Cozy.

Installed art still supplies the window wells, numerical type, tab and
action pictograms including the policy mode buttons, national buildings
and shadows, world workers and carried loads. The distribution, chart,
trade and ship cargo icons keep their existing sources. Road, pressed
road and wait use the installed hands. The standard and pressed pointer
use the existing ivory glove. Captured scrolling keeps its flower.
No world, simulation, input target, command or save format changed.

## Native comparisons

The baseline was `1d03a90`. The German installation's `S2.EXE` has SHA-256
`9af818e837b1b34db72fe2e055e54f111a5258465d347915835488ad73051392`.
The archive supplied two inventory art previews. For matched play
frames we used a private Roman IV `MISS203.WLD` v15 copy, tick 112386,
payload CRC32 `8c2b15dd`, camera at HQ, phase zero and automatic UI
scale. English used 854 × 480 at 100% camera zoom and German used
1920 × 1080 at 150%. Both use a 480-line interface.

At each size the 18 cases covered seven depot pages, both global pages,
eight ready buildings and the exhausted mine at 49,46. All 36 Gold
frames matched byte for byte. Each of the 36 Cozy comparisons changed
only inside its window. The review sheet pairs five German in-game
crops and an English Campaigns button held at the same pointer position.
Captures stay outside the repository.

| German frame, RGB word CRC32 | Cozy before | Cozy after |
| --- | --- | --- |
| Harbor 8,36 goods | `abd18cce` | `9720b9d8` |
| Harbor 8,36 people | `635f875f` | `812eb53b` |
| Global Stock goods | `91918b0f` | `65b05789` |
| Bauernhof | `5c7babb3` | `cf1c7828` |
| Wachstube | `835832fb` | `d9ab50f0` |
| Exhausted mine | `c5384908` | `651c92a8` |

The same mine letter with an extra caption line moved the picture down
and kept the footer clear in both languages. A second Roman IV copy at
tick 6733 provided a shipyard construction site. Its English and German
Cozy frames had CRC32 `63c99301` and `4ebc5a41`. Depot checks exercise
every cell's order and tooltip key. The geologist test sends both
policies through actual clicks and checks the changed pixels against
their quadrants at 854 × 480 Auto and 75%, and 1920 × 1080 at 125%.
The review renderer checks the replay checkpoint before and after.

The native release ran on an isolated X11 display with private state
and copies of the saves. The software walkthrough covered Campaigns,
Free Play, Player Setup, Game rules, Load Game, HQ pages, the Geologist
tooltip, production controls, Post and return to menu. It also covered
Options, static background, focus loss and return, resizing, letterbox
bars, a change from 854 × 480 to 1920 × 1080 and fullscreen round trip.
With OpenGL on Mesa llvmpipe the walkthrough covered the held glove,
Campaigns, Load Game, the same save, harbor counts and policy changes,
both Stock pages, storehouse, return and quit. Hardware GPU, physical
display review and a new DOSBox comparison remain open.

## Reproduction

Set `S2_SIEGE_SAVE` to an independent copy of the v15 save for the
developed settlement. For the site check run `visual_sakura_inventory`
with the earlier Roman IV copy in its place and a fresh output directory.
The [installation checks](../README.md#verify) describe the optional
save copies, English installation and SoundFont.

```sh
export S2_DATA="$HOME/Games/siedler2"
frames=$(mktemp -d)
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
S2_UI_FRAMES="$frames" cargo test --release --locked --lib visual_sakura_ -- --ignored --nocapture
cargo test --release --locked -- --include-ignored --nocapture
S2_MARITIME_SAVE="$S2_SIEGE_SAVE" S2_MARITIME_TICKS=100000 cargo run --release --locked --example maritime
cargo build --release --locked
./target/release/settlers2-rs --visual-profile cozy --asset-inventory "$frames/cozy.csv"
```

Formatting and strict Clippy passed. The standard suite reported 479
passes and 185 ignored. All ten focused Sakura checks passed. The
release suite reported 664 passes and zero failures across 574 library,
58 binary and 32 integration tests. It used both installations, a
SoundFont and nine private save copies. Optional soldier, dispatch,
trade, archipelago and direct service save cases returned early.
Their specific paths remain unverified. SHA-256 checks confirmed all
20 original save files were unchanged.

All 17 README example and soak commands passed. The clock baseline
measured 10.25 ns per step at the median and 16.09 ns at p95. The
replay example measured 873.69 and 1,370.16 ns over 1,163,520 ticks.
These are local observations under concurrent load. Linked mills at
100,000 ticks built all 100 sites with 1,211 peak workers, 1,299
deliveries and zero 2,400-tick stalls. The paired visual continuations
finished with save CRC32s `65d8f0a4`, `ebfa3606` and `16522e56` for
timber, economy and Free Play. The separate maritime run reached tick
212386 and matched through 21 restores. That copy showed no assigned
route legs. The cyclic trade tests exercised deliveries separately.

The Linux x86-64 release at `target/release/settlers2-rs` has SHA-256
`2b17701a86a30f36c502db5f4c2c637cd19ce4d5057344cd620dd31e36c38bc0`.
