# M017.5c.1 · Cozy window icons

28 December 2026 · Native Linux x86-64 · Base `93e37d4`

Choose Cozy explicitly. From Main selection open Game menu, Distribution,
Transport, Tools, General statistics, Merchandise or Military. Click a
depot on the map for its policies. The book cycles pages. The [Gold
handlers](ARCHAEOLOGY.md#m0175c1--window-actions-and-pictures) establish
the actions and control positions. The [visual differences](DEVIATIONS.md#m0175c1--cozy-window-actions)
apply only to Cozy.

## Source and binding

The supplied M017.5c.1 archive has SHA-256
`d4846fc8e1e955f04112921cc47a1c3d57683f6a7e3abb80583b6ceba2d76569`.
The three PNGs in `visuals/cozy/window-icons/` match its `Atlases/`
files byte for byte. The 103 entries in `roles.csv` describe control
bindings. The eight by six layout in `windows.json` supplies 24-pixel
cells at three densities. Cell 31 is the unused alternate victory.
All 47 active indices matched the manifest. Pixel checks at 1×, 2× and
3× found no ink outside the padded control crops.
The preview, loose duplicates and all private captures stay outside
the tree. Provenance remains **Unverified** and publishing stays off.

The optional [profile entry](M017_1_COZY_PROFILE.md) builds on the
window and inventory sets. The release asset inventory lists three
`hud.window-*` sheets in each landscape. A test pack without the entry
still loaded. Replacing its 2× sheet with the 1× file correctly failed
the 384 × 288 size check when the entry was present. A missing inventory
dependency also fails validation. Earlier packs retain the installed
pictures for roles they lack.

## Control audit

[Picture selection](../src/render/interface/paint/icons.rs) follows the
current view, action and data. A button paints its face once. Its
pictures use separate cell crops at final display size. A disabled
action retains its picture key so the same shade covers the face and
queued artwork. The original pressed, hover, selection and help
rectangles stay in place.

Review caught a scaled drawing error. Checking only the top-left
pixel could darken an exposed part of a picture behind a disabled
control, and a second tint replaced the first. The compositor now
clips each effect to the affected pixels in paint order. The
`queued_icons_clip_tints_and_preserve_their_order` test covers both
cases and verifies that the cached picture stays unchanged.

| Window | Picture and state |
| --- | --- |
| Game menu, Quit and documents | The header reuses the [M017.5b](M017_5B_SAKURA_WINDOWS.md) soldier. Keyboard and ReadMe share Gold 61 but have distinct document actions. Load, Save, Confirm, Cancel, left and right volume steps, line and page arrows follow their controls. Quit and the Post save offer reuse Save. The bird reads effects and the horn reads the current track. Each gets one mute overlay when off, independent of volume. |
| General statistics and Merchandise | The eight metrics end in the angel for melee victories. The 14 product choices use stable group keys. Clear uses the M017.5b bin. Swatches, live lines, axes, periods, player identity, portraits and alliances keep their existing paths. |
| Transport | The current order maps each zigzag position to the same group as Merchandise. Groups 3, 11 and 12 use Food, ToolBundle and Arms. The other keys map to log, board, stone, water, beer, coal, ore, gold, iron, coin and boat in group order. First, up, down, last and reset preserve selection rules. |
| Distribution | `PriorityGroup::GOODS` maps to the basket, grain, iron, coal, board and water. Standalone signs adjust a row. The caption starts 14 logical pixels above the bar in Cozy and 10 in Gold. The gauge and its hit region stay fixed. |
| Tools and Military | `Material::TOOLS` selects the twelve [M017.5c](M017_5C_COZY_INVENTORY.md) wares from Tongs through Bow. Recruitment uses Helper and Private. Rank uses distinct shields. Defence, Attack, Interior, Middle and Frontier follow in that order. Each of the 38 buttons combines an 18 × 18 picture with an 11 × 11 sign keyed by step direction. |
| HQ, warehouse and harbor | Export and Stop choose the mode. Apply Page toggles that policy on the current page. The small inventory marks and live totals use M017.5c. HQ reserves disable all three policy actions. Expedition stays conditional and dims during preparation. Rename remains a conditional text action. Info, Ledger, Demolish and M017.5b Go To follow the building menu. |
| Other shared controls | Stock uses Ledger. Watch, other buildings and demolition share matching actions. Attack strength uses the shields. Attack counts and reserve steps use standalone signs. Trade and vessel selectors use the actual stock item, navigation arrows and amount controls. Post and Fleet keep the M017.5b pagers, filters, Go To, bin and anchor even when unavailable. |

## M017.5d.1 · Workshop production

The [production button](M017_5D_1_PRODUCTION.md) shows the current
state even at 0%. Enabled workshops show the steel and brass gears from
window cell 22. Stopped workshops add the red cross from inventory
cell 62 in the upper right. Both layers move together on press.
Clicking toggles production. Gold and packs without the window icons
retain IO 178 for enabled and 179 for stopped.

## M017.5d.2 · Shipyard and coin delivery

The 48 × 32 selector follows the shipyard's current order. A rowboat
uses the Boat ware and a sailing vessel uses the Expedition picture.
Production remains a separate switch. The selector only appears where
the current campaign permits it.

The 32 × 32 military switch displays the Coin ware. A red cross in
the upper right indicates that new deliveries are disabled. The setting
is independent of the coins already stored or in transit.

Both controls use existing artwork. Gold and profiles without window
icons keep IO 200 (ship), IO 201 (boat), full 301 (coins enabled) and
full 300 (coins disabled).

## M017.5e · Reading type

The optional HUD `reading_font` field selects the [reading face](M017_5D_2_E_CONTROLS_AND_TYPE.md).
Cozy uses Nunito Bold for centered control captions, stock totals, workshop
percentages and map labels. The [licence](../visuals/cozy/fonts/OFL-Nunito.txt)
accompanies the font. Eczar remains the window title face.
Older profiles can omit `reading_font` to keep the previous rendering.
A declared font must load.

At 1920 × 1080 with Auto selected and 100% zoom, map names target
17 pixels and status uses 15 pixels. C and S keep separate rows.
The cached glyph image includes the navy outline. Opening a tall window
does not change those sizes. Gold keeps its original glyphs and baselines.

## Remaining installed draws

These are deliberate retentions with the complete Cozy profile. The
[asset inventory](../src/render/coverage.rs) limits installed IO entries
to the controls below. The same number can serve unrelated purposes.
For example road removal still needs 14 after demolition confirmation
moves to the new check mark.

| Painter or window | Remaining installed content and purpose |
| --- | --- |
| Activity, construction and roads | IO 0, 1, 7, 18, 27 and 52 select action tabs. 49–51 and 58 distinguish construction sizes. 52 and 76 place flags or finish roads, 47 and 77 start land and water roads, 2 and 78 order the geologist and scout, 100 removes a flag, 14 removes a road and 92 cancels a draft. These are specific map actions. |
| Display and Watch | 90 observes, 161 toggles house labels and 162 returns home. Watch uses 18, 25 and 91 for zoom, following and window size. No equivalent pictures are supplied for these modes. |
| Map | 67–69 and 90 control ownership, buildings, roads and magnification. The map marker uses shape 23. These preserve layer and location cues. |
| Attack | 7 issues the attack and 186–189 choose count presets. |
| Building statistics, construction, workshops and Post | 170 marks campaign-locked buildings. Building choices and illustrations retain national house art and shadows. Post can also show the actual ship. |
| Fleet | 163–168 set six headings, 169 orders landing and 195 recalls. Ordinary arrows would lose the hex directions. The portrait uses boat art. The closely spaced onboard manifest uses miniature carried wares and national worker figures. Selectable cargo uses inventory cells. |
| Statistics, victory, diary and mission | Player portraits, team colours, alliance markings and identity lookup remain for separate review. Story art includes `cast_01` and `cast_14`. Localized strings still come from the installed text. Document glyphs, fixed-coordinate text, player strips and graph scales retain their existing typography. |

Gold-only branches still draw the installed toolbar, menu art and
launcher controls. The Cozy frame, toolbar, hand and existing special
road and wait pointers are outside this icon pass. Stock wells 2298 and
2299 already take the Cozy path. Installed badges 203 and 204 and the
full soldier 12 are fallback branches for older packs.

## Native comparison

The German installation used `S2.EXE` SHA-256
`9af818e837b1b34db72fe2e055e54f111a5258465d347915835488ad73051392`.
The baseline used the previous renderer and the same capture inputs
before the artwork changes. Roman IV `DATA/MAPS/MISS203.WLD` used an
isolated v15 continuation at tick 112386, payload CRC32 `8c2b15dd`,
camera on HQ, original world zoom and phase zero. The test renders
English and German with automatic UI scaling at 640 × 480 and with
an exact 2× test framebuffer of 1280 × 960.

Each profile produced 35 frames per language and scale. SHA-256 matched
all 140 Gold frames byte for byte. Masking the reviewed window matched
the exterior of all 140 Cozy frames. Only the eight text-only MIDI and
CD captures were unchanged throughout. The Cozy run removed installed
IO controls from the test interface except for the lock and Fleet
commands needed in these views. This catches accidental direct draws.

Across all six Distribution tabs the original Cozy text outline
overwrote the gauge border. Each of the 40 English and German rows
per scale now has three clear pixel rows at 1× and six at 2×. The
gauge interiors matched. The upper stock areas in 40 inventory and
depot frames also matched, including quantities and policy marks.
The 16 General statistics and Merchandise plot areas matched with
their portraits, axes and data. HQ reserve steps deliberately change
from text signs to standalone pictures.

The matrix covers both documents, four effects and music combinations,
Quit, every metric, product selection and clearing, all distribution
groups, the three priority windows, stock, buildings, Fleet, HQ, a
warehouse and Harbor 8,36. Separate input checks move the selected
transport group in all four directions and reset it. They drive every
tool and military row to both limits and compare both button pictures.
A copy of the campaign accepts an expedition, refreshes the window
and checks disabled shading across its entire button interior at both
densities. The existing policy tests cover page selection and pauses.

The release walkthrough used isolated X11, state and save copies with
audio output disabled. At 640 × 480 it loaded Roman IV from the launcher,
opened the seven windows, switched languages and sound settings, opened
both documents, cycled HQ pages and returned through Quit. At 1920 × 1080
it continued the campaign in German, opened Hafen 8,36 from the map,
selected Stop, changed pages and started preparation. The ship button
dimmed. The private comparison sheet includes release crops with the
pointer moved clear of the controls. The frame hashes use the fixed
test captures. Physical display review and direct DOSBox comparison
remain open.

## Repeat the checks

Use the [installation variables](../README.md#verify) and an independent
copy of the Roman IV save in `S2_SIEGE_SAVE`. Omitting the save exercises
a fresh HQ and skips the developed warehouse and harbor. Omit
`S2_UI_FRAMES` to avoid writing private captures.

```sh
export S2_DATA="$HOME/Games/siedler2"
frames=$(mktemp -d)
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
S2_UI_FRAMES="$frames" cargo test --release --locked --lib -- --ignored --nocapture visual_sakura_window_icons visual_sakura_icon_state
cargo test --release --locked -- --include-ignored --nocapture
cargo build --release --locked
./target/release/settlers2-rs --visual-profile cozy --asset-inventory "$frames/cozy.csv"
./target/release/settlers2-rs --visual-profile cozy --windowed --resolution 640x480 --silent
```

Formatting and strict Clippy passed. The final standard suite passed
483 tests with 187 ignored. The standard run used one build job with
test debug symbols and incremental compilation off. Before the clipping
fix the release suite reported 669 passes and zero failures across 579
library, 58 binary and 32 integration tests. All twelve Sakura checks
passed. The window matrix also passed on a fresh HQ without a save.

After the clipping fix, 16 installed checks passed in the test profile,
including all twelve Sakura tests, asset coverage, independent
inspections, storage and statistics. The Merchandise check now verifies
the selection mask after each individual click. The 420 frame CRC32s
from the three capture tests matched the pre-review build across 198
Gold and 222 Cozy frames. These include the bilingual matrix above,
the wider window stack, Post, Trade, vessels and building inventory.

Both installations, a SoundFont and nine isolated save copies were
available. Tests requiring the optional soldier, dispatch, trade,
archipelago or direct service saves returned early. Their specific
continuations remain unverified. SHA-256 verified all 20 original
saves unchanged. The paired visual continuations retained save CRC32s
`65d8f0a4`, `ebfa3606` and `16522e56` for timber, economy and Free Play.

All 17 README example and soak commands passed. The local clock and
replay runs each covered 1,163,520 ticks. Median and p95 times per
step were 9.67 and 13.03 ns for the clock and 844.50 and 1,150.06 ns
for replay. These are observations under concurrent load. At 100,000
ticks linked mills completed 100 sites with 1,211 peak workers, 1,299
deliveries and zero 2,400-tick stalls. The additional maritime example
with `S2_MARITIME_SAVE="$S2_SIEGE_SAVE"` and `S2_MARITIME_TICKS=100000`
reached tick 212386 through 21 restores. That save had no assigned
route legs. The separate cyclic trade checks exercised deliveries.

The rebuilt native release at `target/release/settlers2-rs` has SHA-256
`0600526f8b4e3b1b2c4618afab3bb7168f2bb1026f164e5858865b0295dedd4d`.
The final 1920 × 1080 walkthrough opened the English Game menu above
Harbor 8,36 during expedition preparation, disabled both audio settings
and dismissed the overlapping menu. The ship button remained dim and
unavailable. The release returned to the launcher and exited normally.

## Final review · 28 December 2026

The working tree was clean at published commit `f6f89dc`. Review covered
its 26 paths against `93e37d4`, including tests, reports and the three
PNGs. All three still matched the supplied archive byte for byte.
This follow-up introduces no new art. The provenance restriction stands.

* **Low · redundant work.** A fully covered picture still reached
  `Skin::finish`, which cloned its pixels, cleared them and drew a
  transparent result. An opaque cover now removes that entry from the
  queue. Partial covers and tints retain paint order. The compositor
  regression checks removal after a queued tint and the existing partial
  overlap cases.
* **Low · missing assertions.** The depot walkthrough could stop early
  if a required button disappeared. It now requires Stop and the workers
  page, checks the selected page and requires reserves only at HQ. The
  icon matrix also tests every distribution gauge's top edge after
  compositing scaled captions in both languages.

**Observed native behavior.** With private X11, state and save copies,
the release loaded Roman IV at tick 112386 through the 640 × 480 Cozy
launcher. The walkthrough changed food and tool priorities, switched
distribution tabs, opened Military, selected Stop and cycled HQ pages.
End Game returned to the launcher. At 1920 × 1080 the release opened
Harbor 8,36, selected Stop and the workers page and began an expedition.
After covering the controls with Game menu, switching from English to
German and dismissing the menu, the ship action remained dim. This run
exited normally. Physical display acceptance remains open.

In an isolated pack, omitting `window_icons` kept the older pack usable.
A missing inventory dependency and a 1× file substituted at 2× each
failed with the expected error. The Gold inventory ignored the malformed
optional pack.

The final release inventory reported three window sheets for each of
three landscapes, all marked Unverified. Repeat the frame command
above with `visual_sakura_windows visual_sakura_inventory` appended.
The combined review build matched the `f6f89dc` SHA-256 baseline for
**420 of 420 frames** (198 Gold, 222 Cozy). The two icon checks also
passed without the developed save. All 24 focused visual checks passed.
The 100,000-tick profile comparisons retained the three save CRC32s
reported above.

The display benchmarks ran on isolated 1920 × 1080 Xvfb. Automatic
selection fell back to MIT-SHM because that server lacks DRI3, so the
first GL-only assertion failed. Explicit software OpenGL passed all
readbacks at 533 × 333, 971 × 797 and 1920 × 1080. This leaves hardware
presentation unverified.

```sh
S2_PRESENT=gl LIBGL_ALWAYS_SOFTWARE=true LP_NUM_THREADS=1 S2_GL_VERIFY=1 S2_TIMING=1 \
  cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
```
