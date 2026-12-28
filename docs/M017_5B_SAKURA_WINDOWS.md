# M017.5b · Sakura in-game windows and cursors

Manual review build, 28 December 2026. Start from the repository root
with `./target/release/settlers2-rs --visual-profile cozy`. Leave off
the option for the installed Gold profile. The launcher, HUD frame,
cats, toolbar, clock, terrain and world sprites keep their existing art.

## Window coverage

Both desktop pane types use the same Sakura frame, title strip, close
and fold controls, sliced buttons and active, hover, pressed and disabled
treatments. The UI still picks the original rectangles. Title dragging,
raising, folding, right-click, modal blocking, shortcuts, button capture
and command dispatch remain with the existing handlers. The table is a
paint-path inventory. Only the cases under Verification were individually
exercised for this review.

| Surface | Migrated pages and controls |
| --- | --- |
| Main selection | Ten actions in the original 3/4/3 grid, localized hover hint and wide Game menu button. Menu indices 0 through 10 use the corresponding supplied pictures. |
| Economy and statistics | Distribution tabs, transport order, tools, stock and workers, buildings, productivity, military, general statistics and merchandise. Includes player selectors, chart controls, periods, quantities, sliders and bars. |
| Navigation and messages | Map and minimap switches, Post filters, paging, Mission, message actions and illustrations, mission briefing and diary. |
| Shipping | Fleet register, harbor naming, ship deck, source, selection, loading, discharge, hold, map and routes. Trade overview, stops, cargo, ship assignment, deletion, lists, chart, naming field and caret. |
| Options and help | Language, UI scale, audio, MIDI and CD player, keyboard layout, documents including ReadMe, scrolling, contextual help and End game. |
| Activity windows | Build sizes, placement, roads, flags, waterways, prospecting, display, road draft, HQ and warehouse stock pages, sites, workshops, reserves, garrisons, demolition, attack and watch. |
| Other overlays | Load and save including empty slots and autosave intervals, diary choices, victory, player colors and continuation prompts. |

The 23 settings views and 13 context page families use their existing
geometry. Direct painters also cover the diary, victory, file dialogs
and naming prompts. The renderer reuses the M017.5a blossom and Eczar
font. It decodes the game's own captions and fits titles, Post lines
and the wide button at output resolution. Narrow data fields keep their
bitmap metrics. Sliced shell and button edges use 30 and 35 source pixels
respectively. The paper center behind graphs and ships stays quiet.

The indexed panel snapshot cache is bypassed for these windows.
Filtered sources are keyed by role and size, fitted text by string,
width, size and color, with a 192-entry limit. Language and layout
rebuilds discard these caches. Live charts, inventory, map, messages
and control states repaint. Physical illustrations and lettering respect
higher windows and the diary dimmer. The cursor is last.

## Cursor findings

**Observed native behavior.** Reproduced on the M017.5a baseline
`ae5393b` in Roman IV. With Post open, hovering Go To showed an ivory
hand. Holding it or pressing terrain darkened the glove. Both states
resolved to the same Cozy RGBA source and fingertip. The old painter
generated the held copy with the toolbar's navy press tint
(`0xff081433`, strength 105/255). Alpha was preserved. The image was
already composited after the windows without a palette lookup. The
right-button path picked the installed `handc` even for a dismissal.

**Intentional engineering deviation.** Only a captured map gesture
selects the flower in the new pack. The original source evidence and
native differences are in [Archaeology](ARCHAEOLOGY.md#m0175b--in-game-windows-and-captured-gestures).

| Runtime role | Cozy artwork and placement |
| --- | --- |
| Pointer, Pressed | One filtered M017.5a ivory hand, identical opacity, size, color and fingertip. The held control takes the amber inset. |
| Scroll | Supplied 255 × 248 four-way flower, about 30 × 29 logical pixels. Source center near (127, 123) projects to the captured physical anchor. |
| Road, RoadPressed | Installed `handk` and `handl` with offsets (−10, −7) and (−10, −6). |
| Wait | Installed `handw` centered at (−16, −16), with priority over the other roles. |

Right-click dismissal acquires no map gesture. Normal release restores
the pointer at the fixed anchor. Losing focus abandons the Cozy capture,
clears queued motion and pressed state and avoids a warp into an inactive
window. The existing relative motion and camera speed are unchanged.

Go To and Delete share a 24 × 24 face, bevel, padding, hover edge and
one-pixel press inset. The existing handlers still choose Go To, Save
or an empty slot immediately left of Delete. The Save variant retains
its disk. The lookout tower belongs only to lookout mail and the sealed
dispatch to a save reminder. The four-way flower is exclusive to panning.

## Pack and remaining Gold artwork

The 27 PNGs under `visuals/cozy/windows/` match the individual source
files byte for byte. The supplied archive has SHA-256
`b70f21b9495765214f5c594c09529edb270f63bea31a2ebc684c69b476404bee`.
No concept sheet, HTML sample, captured data or label image is part
of the pack. The optional `windows` directory in `[hud]` uses the
exact dimensions in `src/assets/visual/hud.rs`. Omitting the directory
setting keeps the previous window and scroll artwork. A declared set
must be complete. Its provenance remains unverified. Publishing stays off.
The release inventory accepted the M017.5a pack with its original
`handc`. Two disposable copies with the new setting failed as expected
when `scroll.png` was missing or had the bin's dimensions.

* Installed content still supplies dense bitmap type and numerals,
  info, save, settings, tab and action pictograms without new art,
  wares, tools, professions, soldiers, flags and order marks.
* Portraits and cast, building and site previews, ships and other
  message illustrations retain their installed sources. Player colors,
  chart data, minimap, route views and letter contents remain live.
* The three installed cursor roles above, map markers, existing world
  fallbacks and nation-specific variants remain outside this art set.
  Gold retains its complete original theme and all six cursor roles.

## Verification

The native controls used German Gold (`S2.EXE` SHA-256
`9af818e837b1b34db72fe2e055e54f111a5258465d347915835488ad73051392`).
The visual comparison used a private copy of Roman IV `MISS203.WLD`,
v15 tick 112386, payload CRC32 `8c2b15dd`, camera at HQ, phase zero.
Auto UI used a 480-line reference at both resolutions. The controls
were captured with the software cursor on both versions. All 22
matched Gold RGB frames compared byte for byte equal. These are native
regressions. No new DOSBox comparison was made.

| Main selection and Post, RGB word CRC32 | Gold both | Cozy before | Cozy after |
| --- | --- | --- | --- |
| 854 × 480, English, 100% camera zoom | `2b505657` | `687c8d53` | `29a9449d` |
| 1920 × 1080, German, 150% camera zoom | `47dd8032` | `3f1026c1` | `ef9b1a63` |

Both Cozy idle frames were byte-identical to M017.5a. In the paired
Main selection and Post captures, all 293,132 pixels outside the two
windows matched at 854 × 480. All 1,482,415 outside pixels matched at
1920 × 1080, including the frame, speed plaque and toolbar.

For the same captures set `S2_SIEGE_SAVE` to an independent copy of
that save. Without it the test uses an installed Roman IV map with a
test mailbox. Keep the output directory private and outside the tree.

```sh
export S2_DATA="$HOME/Games/siedler2"
frames=$(mktemp -d)
S2_UI_FRAMES="$frames" cargo test --release --locked --lib visual_sakura_ -- --ignored --nocapture
```

The cursor test checks all six roles, including a real road draft and
wait overlay, compares hand pixels before background composition and
checks the stationary blossom across motion and cancellation. The
window test drives Go To, checks that a (+9, −5) drag pans by (+27, −15),
exercises a folded panel, HQ, file overlay, 125% stacked windows and
a language switch, changes volume and restores identical pixels. Replay
checkpoints stay equal. The inventory commands in the [profile guide](M017_1_COZY_PROFILE.md)
identified 27 new entries per landscape and the three retained hands.
Both the private save and the standalone mailbox case passed.

The initial release walkthrough used X11 on a private Xvfb display with
isolated configuration and save directories, muted audio and no writes
to the installed editions. At 854 × 480, the English session exercised
Post hover, hold, release, terrain press, right dismissal and focus loss.
The pointer returned to (600, 199) after a drag to (620, 224). The
default Gold control used the installed hand and window. At 1920 × 1080,
the German launcher opened Roman I, the diary and Main selection.
Dragging and folding the title, F1 loading Roman IV, waiting, Go To,
Delete (six to five letters), F2 saving to a new slot and F1 reloading
at tick 112793 preserved the five letters. The zoomed drag restored
(1300, 671). At 75% UI scale and 854 × 480 the native asset report
recorded the supplied Go To, bin and scroll images and the original
Cozy hand. Main selection stacked over Post and the hover hint changed
with the target. All 20 original native save checksums remained unchanged.
Physical-display review, including 75% type and long custom names,
remains open.

### Code review and regressions

* **Map drag.** The flower used the captured screen coordinate, but
  release converted it through the coarser UI grid. At 1920 × 1080 and
  125% UI, the first build restored (913, 391) to (912, 392) and
  (1344, 648) to (1345, 648). A captured Sakura pan now retains its
  screen coordinate for the single release warp. Gold and window
  dismissal keep their existing logical targets.
* **Watch.** Roman V reproduced an out-of-bounds read when the Watch
  inset copied a color layer that the indexed terrain never allocated.
  The inset clears the shell and copies the optional layer only when
  both surfaces have it. The regression draws a live Watch view and
  checks the indexed map remains visible.
* **Selection.** Selected faces used to infer hover from the rectangle
  alone. They now follow the controlling pane's hover state. The file
  dialog regression keeps the hand over the selected autosave interval
  while keyboard focus moves to a slot and checks the edge color.

Of 66 paired Roman IV captures before and after the review fixes, 64
were identical. In the two remaining frames, release and the following
context view at 1920 × 1080, the only changes were inside a 65 × 71
rectangle containing the restored hand. All 22 Gold frames matched.

On the rebuilt release, both X11 drags at 125% returned to their
exact starting points, (913, 391) and (1344, 648). Post showed Go To
and Delete in adjacent matching frames. At 854 × 480 in Roman V, the
terrain menu opened the Observation window. Its indexed terrain stayed
visible after zooming and enlarging the view. Right-click dismissed it.

### Build and regression results

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --release --locked -- --include-ignored --nocapture
cargo build --release --locked
```

Formatting and lint passed. The standard suite reported 479 passes
and 182 ignored. The release harness with installed data reported
661 passes and zero failures (571 library, 58 binary, 31 installation
and one other integration test). This includes all seven Sakura tests.
The run used the German and English installations, an external SoundFont
and nine private save copies. Cases requiring the optional soldier,
dispatch, trade, archipelago or direct-service fixtures returned early.
Those paths remain unverified.

The reviewed x86-64 Linux release at `target/release/settlers2-rs`
has SHA-256
`f590b14bbec3e84686ca0798f444145b5aad9ffb90de7854a4b49d6a7f23a914`.

The [installation examples and stress runs](../README.md#verify) covered
baseline, routing, replay, viewport, delivery, timber, economy, campaign,
maritime supply, clustered cancellation, congestion, freight cuts and
linked mills. Roman II and the separate Free Play continuation both
completed 100,000 ticks. With seed 1234 the linked mills built
100 sites with 1,211 peak workers, 1,299 deliveries and zero 2,400-tick
stalls. The three paired Gold and Cozy runs produced final save CRC32s
of `65d8f0a4` (timber), `ebfa3606` (economy) and `16522e56` (Free Play)
at tick 100,000. With the siege copy as `S2_MARITIME_SAVE`, the maritime
example reached tick 212386 with 21 restores and no divergence.
This copy showed no assigned route legs. The separate cyclic trade
test exercised cargo delivery. No performance target is inferred.
