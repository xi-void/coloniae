# M017.5a · Cozy Sakura in play

Select Cozy and start a settlement, or load a native save. The same
Sakura desktop surrounds Greenland, Wasteland and Winterland. Gold
remains the default. The HUD passed visual review. Artwork provenance
review remains open.

| Control | Shortcut | Feedback |
| --- | --- | --- |
| Globe | L | Map open |
| Ledger | M | Main selection open |
| House and hammer | Space | Build assistance on |
| Sealed envelope | N | Mail open, star for fresh mail and count for all stored letters |
| Clock | V, P | 1×, 2×, 4×, 8× and 16×, double chevron for acceleration, two bars for pause |

The clock, cats and flowers are decorative. The controls retain the
four adjacent 37 × 34 logical targets and existing press capture. Hover
lightens the illustration, pressing lowers and darkens it, and gold
marks an open panel or enabled assistance. Folding a panel clears its
highlight. Disabled controls are muted blue. The mail star follows
freshness while Post is hidden. Opening Post uses the existing read
command. Drawing a frame cannot mark a letter read.

## Pack contract

The optional group in [profile.toml](../visuals/cozy/profile.toml)
selects one shared desktop. Omit the group for the original Gold HUD.
An incomplete group fails at load. All paths use the bounded pack reader.

```toml
[hud]
directory = "hud"
font = "menu/eczar.ttf"
```

Replace the following PNGs in that directory at the listed canvas
sizes. Retain the transparent padding, silhouette orientation and
interior alignment. The [painter](../src/render/interface/sakura.rs)
contains the source rectangles. The font has a 512 KiB limit and
needs the digits, ×, » and vertical bar.

| PNG stem | Pixels | Use |
| --- | ---: | --- |
| corner-top-left | 332 × 273 | Branch and bell with tassel, mirrored on the right |
| corner-bottom-left | 250 × 204 | Lower bouquet, mirrored on the right |
| rail | 395 × 61 | Periodic lacquer and gold interval, plain edging under joins |
| blossom | 136 × 128 | Rail accents |
| crest | 402 × 78 | Top centre |
| toolbar | 1355 × 217 | Paired cats and bevel, shortened in the blank centre |
| map, main-selection, build-assistance, mail | 230 × 220 each | Four control faces |
| unread | 195 × 160 | Starred seal above the message count |
| clock | 307 × 147 | Plaque to the left of the right bell |
| pointer | 180 × 193 | Standard and pressed glove, pointing up and left |

All thirteen files match the supplied `Sprites/` entries byte for byte.
The upper branch already carries its own bell. The separate bell, mockup,
map image, source sheet and extraction metadata are outside the runtime.
The input archive `M017.5a-Cozy-Sakura-HUD.zip` has SHA-256
`5cc099c3e175b41b92ab24fd20a5cf18b7b54d5251b964e694437d0f38623750`.
The fixed canvases allow 821,999 additional decoded pixels in total.
The existing landscape limit is unchanged.

## Rendering and input

The theme shares decoded sources across sets. It filters premultiplied
art directly to the physical framebuffer on layout changes, independently
of camera zoom. The rail is 11 logical pixels thick. The artwork is
above map markers and below windows. Only the standard glove draws
after the window layer. Its hotspot follows the first solid pixel along
the pointing diagonal after filtering, including at 75%.

The original target rectangles still consume input. Elsewhere the
filtered frame determines map selection, placement feedback, wheel
zoom and right-drag capture. Alpha below 24/255 is discarded from both
paint and picking to remove faint extraction noise. A clear gap under
a branch exposes the map. A bell or cat blocks it. A drag already in
progress keeps its original anchor. No HUD selection, speed glyph,
camera setting or asset enters the gameplay RNG, command stream or save.

## Coverage and remaining Gold dependencies

The inventory contains 77,451 Gold resources and 77,430 Cozy resources
across the three sets. Each Cozy set lists thirteen sprite roles and
one font binding under `hud.`. These replace the three desktop masks,
four ornaments, toolbar, two standard hands and six panel or speed
icons in the catalogue. Runtime coverage attributes mirrored pieces,
button variants and re-scaled levels to their source role. A binding
appears as encountered only when drawn. The group has no independent
origin declaration, so the [authoring rules](M017_1_COZY_PROFILE.md#authoring-contract)
class it as unverified. It reuses the existing Cozy Eczar font.

The installed adapter still loads RESOURCE and IO, including the Gold
fallback. Window frames, tiles, dialogs, construction menus, minimap
contents, bitmap lettering, selection and eligibility markers, road
feedback, road hands, scrolling and wait hands still use Gold assets.
National variations and these remaining interface components are
outside M017.5a. See the [original handlers](ARCHAEOLOGY.md#m0175a--in-game-panel-and-pointer).

## Review and reproduction

The private gallery is in `~/Downloads/M017.5a-Sakura-Review/index.html`.
Select a size and drag the comparison handle, or open either native PNG.
The two baselines were captured at `1679807` with Cozy selected before
the HUD change. The map is the installed `DATA/MAPS3/AKARTE07.WLD`,
normal stock, seed 1234, economy schedule, tick 30,000, HQ camera,
phase zero, pointer at 57% across and 68% down, speed 1×. CRC32 values
cover the native little-endian 32-bit display buffer before PNG encoding.

| Output | Interface | Camera | Before | Sakura |
| --- | --- | --- | --- | --- |
| 854 × 480 | Auto | 100% | `3e5408fa` | `64d377cb` |
| 1920 × 1080 | 125% | 150% | `abf937c3` | `86eaad70` |

All four PNGs decode to their original framebuffer RGB bytes. In the
854 × 480 map interior (x 111–743, y 56–416) the only differences lie in
the pointer area (x 485–517, y 325–357). The same holds at 1920 × 1080
(interior x 321–1599, y 161–893, pointer x 1092–1182, y 732–823).

`states.png` pairs six native toolbar crops with the corresponding
clock crops from the first Roman map at 1920 × 1080, Auto interface.
The test posts twelve reminders, reads them through Post and checks
the command and resulting freshness. The input test pairs all six
interface settings with the six zoom levels at each resolution.
A separate placement and road test varies zoom through an active draft.
The gallery checks the replay checkpoint around drawing.

```sh
export S2_DATA="$HOME/Games/siedler2"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
frames=$(mktemp -d)
S2_UI_FRAMES="$frames" cargo test --locked --lib visual_sakura -- --ignored --nocapture
cargo test --release --locked -- --include-ignored --nocapture
cargo build --release --locked
for profile in gold cozy
do
  target/release/settlers2-rs --data "$S2_DATA" --visual-profile "$profile" \
    --asset-inventory "$frames/$profile.csv"
done
target/release/settlers2-rs --data "$S2_DATA" --visual-profile cozy --windowed --resolution 854x480
```

## Verification · 2026-12-28

Formatting, strict all-target Clippy and the locked debug suite passed
(479 passed, 179 ignored). All four additional `visual_sakura` checks
passed against the German installation. The installed S2.EXE SHA-256
was `9af818e837b1b34db72fe2e055e54f111a5258465d347915835488ad73051392`.
The native x86-64 Linux release executable is
`target/release/settlers2-rs`, SHA-256
`11e843a7381aff751e3611b469af2ed2e3469ffd4c2d40d5ca7d7b692e5e071c`.

At 854 × 480 and 1920 × 1080, the windowed silent release ran on an
isolated Xvfb display with disposable host settings. Enter Roman I
through the launcher and dismiss the diary. Cycle V through all five
rates, wrap to 1×, pause, try V and resume. Click each control and
use its shortcut to toggle it back. The four control crops changed on
click and recovered their starting checksums on the shortcut at both
sizes. Right-drag returned to the capture point. The walkthrough also
exercised the wheel, Page Up and 0. The final session logs reached
ticks 287 and 295 respectively. The inventory was checked with the
release executable. All twenty original save file hashes were unchanged.

At 854 × 480, F2, 1, Enter saved Roman I at tick 38 in an isolated
directory. F1, 1, Enter restored it. F1, 2, Enter then switched to a
private copy of Roman IV at tick 112,386. The globe crop matched across
both transfers. The bilingual zoom, reversible coverage and gallery
regressions also passed. The latter compared the Wasteland settlement
without its HUD, then with both profiles, and matched two Roman IV
continuations through tick 112,755 after a siege launch at tick 112,626.

The [installation checks](../README.md#verify) used the German and
English roots, an external SoundFont and nine isolated save copies.
The release harness reported 658 passed and zero failed (568 library,
58 executable, 31 installation and one additional integration test).
The optional soldier, dispatch, trade, archipelago and direct-service
save variables were unavailable. Tests that return early for those
fixtures cannot verify those paths.

The three paired Gold and Cozy replays matched gameplay state, AI
events and serialized saves at the 5,000-tick checkpoints. Each pair
exchanged saves at tick 50,000. The final save CRC32 at tick 100,000
was `65d8f0a4` for timber, `ebfa3606` for the economy and `16522e56`
for four-player Free Play. The optimized HUD captures matched the
two buffer checksums in the review table.

The release examples for baseline, routing, replay, viewport, delivery,
timber, economy and campaign completed. Roman II and Free Play ran
100,000 ticks each. The extended maritime, congestion, freight cut and
mill checks passed. For example, `S2_LARGE_SOAK=1` with `linked_mills`
at seed 1234 built 100 sites, peaked at 1,211 workers and recorded
1,299 deliveries and zero 2,400-tick stalls over 100,000 ticks. These
checks ran alongside other tests. No frame-time target is inferred.

These are native rendering and input checks. There was no new physical
display or DOSBox comparison. Private screenshots and save copies are
excluded from the repository.
