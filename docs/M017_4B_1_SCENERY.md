# M017.4b.1 · Cozy Greenland small scenery

27 December 2026 · [Roadmap](MILESTONES.md#visual-overhaul) ·
[Artist guide](M017_1_COZY_PROFILE.md) ·
[Source audit](ARCHAEOLOGY.md#m0174b1--kiesel-steine-and-gerippe)

Choose **Optionen → Grafikstil → Cozy**. In the first Roman chapter,
the large rocks by the shipwreck use the coastal picture. A stonemason
still needs a [quarryable deposit](M017_4B_GRANITE.md). The smaller
stones scattered through the grass have no remaining amount. **0**
returns to 100% and **Page Up** twice takes the view to 200%.

## Identity audit

**Verified original behavior and installed data.** The table combines
the German editor tools, the executable's DECOR lookup, the installed
MAP_0_Z pictures and the native `Graphics::decoration` and `scenery`
paths. Dimensions and hotspots describe the original picture in
logical pixels. The two counts cover the 35 readable German Greenland
WLDs and the Roman IV subset. The role and atlas keys describe the
Cozy binding. Neither an atlas preview width nor a suggested ID sets
the runtime geometry.

| Word | Role | Atlas rows | Picture / shadow | Size | Hotspot | Greenland | IV |
|---|---|---|---|---|---|---:|---:|
| C825 | `pebbles.large` | K1, K4 | 553 / 653 | 30 × 14 | 14, 8 | 2,076 | 20 |
| C826 | `pebbles.medium` | K2, K5 | 554 / 654 | 20 × 11 | 9, 5 | 1,918 | 30 |
| C827 | `pebbles.small` | K3, K6 | 555 / 655 | 16 × 8 | 8, 4 | 1,804 | 16 |
| C802 | `stone.small` | S1 | 502 / 602 | 8 × 4 | 3, 1 | 4,640 | 159 |
| C803 | `stone.chips` | S2 | 503 / 603 | 13 × 7 | 4, 4 | 3,389 | 120 |
| C804 | `stone.pair` | S3 | 504 / 604 | 18 × 10 | 7, 7 | 2,674 | 87 |
| C823 | `stone.moss` | S4 | 551 / 651 empty | 14 × 6 | 6, 4 | 7 | 0 |
| C824 | `stone.flowers` | S5 | 552 / 652 | 19 × 13 | 9, 7 | 14 | 2 |
| C80B | `stone.coastal` | S6 | 511 / 611 | 67 × 34 | 31, 21 | 579 | 36 |
| C807 | `skeleton.large` | G1, G2 | 507 / 607 | 73 × 21 | 51, 18 | 882 | 42 |
| C808 | `skeleton.small` | G3, G4 | 508 / 608 | 30 × 15 | 7, 12 | 1,034 | 36 |

**Observed original behavior.** Painting Steine, Kiesel and Gerippe in
Landschaft on a disposable German DOSBox map confirmed the three groups
and the two skeleton sizes. C80B occurs in desert scatter and by the
Roman I wreck. C823 and C824 occur outside the named brushes. The moss
and flower names describe the supplied artwork. The original filenames
and tool labels do not establish those details.

**Scope.** The [catalogue](../src/world/scenery.rs) identifies only
these eleven decorations. Mission ribs, the skull heap, fading soldier
bones, hunted animals and CC/CD granite keep separate paths. No change
to object placement, the construction tests, collision, ammunition,
damage, dust, gameplay RNG or save format. A pack may bind the same
roles under other explicit biome prefixes. The supplied declarations
all start with `greenland.`.

## Artwork and reproduction

**Intentional presentation difference.** The [offline packer](../examples/scenery_art.rs)
reads exclusive rectangles from the supplied `atlas.json`. It discards
alpha values through 16 to remove faint fringe pixels, trims the clear
margin and fits each cut proportionally inside its original envelope.
Pebble groups are centered. Solid stones and skeletons sit at the
bottom of the envelope. Two logical pixels of left and top padding
are also added to the anchor. Aspect ratios and asymmetric offsets
survive even when a variant fills only part of its envelope.

Area filtering weights the original colors by alpha. Each vertical
run casts its own violet shadow at four samples per logical axis.
Rocks receive a quarter-pixel feather. Skeletons use a close shadow
without that spread so the terrain can show between ribs. The
[eleven RGBA strips](../visuals/cozy/scenery) include the shadow under
each picture. The private gallery also shows each mask alone.
`embedded_shadow` suppresses the installed pass, even for the tiny
one-pixel 602 mask. No installed colors or masks enter a Cozy PNG.

| Supplied source | SHA-256 |
|---|---|
| atlas.json | `e8a56b6bcca2e317b0fc9697e65a9d91518f6f7a9ea23c9f59364053b5aa3480` |
| 01-Kiesel.png | `20f40587d94824f5cee792ac06ed6e235e9742bec9028e0b8704f09d2e302f8e` |
| 02-Steine.png | `8211d05368d67563189385681ca384cc1efdd892328162ff445181601ac42bc4` |
| 03-Gerippe.png | `d1015d1a8adb93ea15babad17d349198656112bd2153414ed17a380d6ef02098` |

The external pack gains 209,632 decoded pixels and 107,083 cached
samples across six zoom levels. Totals are 15,982,472 and 16,647,139
respectively. Both budgets stay at 16,777,216. The manifest uses
14,427 of 16,384 bytes. Additional sets still need a capacity review.
The atlas reader uses a development dependency already present in the
lockfile. The client reads the ordinary schema-1 PNGs and TOML.

## Repeat the private comparisons

Keep the original ZIP, working copies, saved games, installed imagery
and all review output outside the checkout. The baseline was captured
on main at `fd2d567a6c07ca019de5588624a086445135b54c` before changing
the adapter or pack. For a repeat comparison use a separate copy of
that pack with `S2_PACK` on the before run only. The gallery also
works without the previous pack or the private siege save.

```sh
export S2_DATA="$HOME/Games/siedler2"
out=$(mktemp -d "$HOME/Pictures/scenery-XXXXXXXX")
unzip "$HOME/Pictures/M017.4b.1-Cozy-Greenland-Scenery.zip" 'Art/*' atlas.json -d "$out/source"
cargo build --release --locked --example scenery_art --example scenery --example visual_matrix
target/release/examples/scenery_art "$out/source" "$out/art" >"$out/art.toml"
diff -qr visuals/cozy/scenery "$out/art/scenery"
# Optional, with the original pack at $oldpack
# S2_PACK="$oldpack" target/release/examples/scenery "$out/before"
# Optional, with a private copy of Roman IV save 34
# export S2_SIEGE_SAVE="$private/slot-7.s2rs"
target/release/examples/scenery "$out/after"
cp tools/scenery_gallery.html "$out/index.html"
target/release/examples/visual_matrix "$out/matrix"
cargo build --release
for profile in gold cozy
do
    target/release/settlers2-rs --visual-profile "$profile" --asset-inventory "$out/$profile.csv"
done
```

Open `index.html` locally. **Sprites** shows the two camera scales
without browser enlargement. **Roman IV** compares the same view with
Gold or the previous Cozy pack. Drag the divider or use Home and End.
**Catapult miss** follows the replay when the save is available.
The [capture example](../examples/scenery.rs) uses 854 × 480, fixed
phase, palette step and ambient time zero on fully revealed MISS203.
The close-ups are 240 × 112 crops of actual draws at (15,16) and
(16,16) on a controlled meadow. The wrapped node chooses the row,
independently of zoom, time or save history.

| View | Camera | Changed pixels at 100% | At 200% |
|---|---|---:|---:|
| Coast | 78, 106 | 10,744 | 26,090 |
| Mountain | 30, 13 | 1,944 | 4,563 |
| Skeletons | 36, 48 | 7,751 | 22,202 |
| Dense stones | 112, 100 | 9,729 | 10,766 |
| Forest margin | 97, 68 | 1,528 | 4,606 |
| Coastal rocks | 71, 99 | 11,337 | 22,813 |
| Synthetic full meadow | 16, 16 | 91,855 | 97,729 |

Counts compare previous and current Cozy, including shadows. The
stress scene places an object at every node of a 32 × 32 meadow.

## Verification

**Native rendering.** All 58 matched Gold PNGs and the stress coverage
CSV were byte-identical to the baseline. This includes the 44 individual
crops, the twelve Roman IV views and the two meadow views. All 118
Gold frames in the wider `visual_matrix` comparison also matched. In
each Cozy pass 56 of 118 frames changed. These passes include objects
even when terrain diagnostics are enabled. The direct DOS comparison
covered the editor brushes. The paired game captures use the native
renderer.

At 25% the meadow exposed eleven Gold pictures and ten installed
shadows. Cozy encountered all sixteen independent cells with no Gold
dependencies. The probes check the six zoom levels, two phases, clear
pixels between ribs and sixteen distinct shadow masks. A partial test
pack that supplies only the C803 picture keeps Gold shadow 603 active.

**Catapult and saves.** The [Roman IV fixture](M015_VERIFICATION.md)
starts at tick 112386, v15, payload CRC32 `8c2b15dd`. The test loaded
a private copy with SHA-256
`5c3ac8eef7cba631b5c41ef5789dc71474f6c6b334de20f62d65908c82b1e5d0`.
The first miss at (89,33) left C803 at tick 112674. Dust cleared at
112678. Each restore matched an uninterrupted, undrawn control, both
profiles wrote identical bytes and each profile rendered identical
frames before and after the restore at both zooms.

| Tick | Landing | CRC32 of complete encoded save |
|---:|---|---|
| 112673 | empty | `77963692` |
| 112674 | C803 | `933e7051` |
| 112675 | C803 | `22b8a75a` |
| 112676 | C803 | `5568e6d1` |
| 112677 | C803 | `b24520d4` |
| 112678 | C803 | `7c64ee3f` |
| 112720 | C803 | `740ccf20` |

The synthetic siege regression runs without a private save. It checks
one stone spent, no casualty, the existing effect lifetime and the
landing decoration through another 512 ticks after the impact restore.

**Player workflow.** On isolated X11 with private host settings and
save slots, the release test build ran with
`target/release/settlers2-rs --data "$S2_DATA" --windowed --resolution 640x480 --silent`.
The client opened in Original. I selected Cozy through Optionen and
inspected Roman I at 100% and 200%. On the beach the Scenery filter
reported four independent entries, zero Gold, temporary or missing.
The rock probe identified `stone.coastal.v0.f0`.

From Spiel laden I opened the Roman IV copy, used Landkarte to reach
the guardhouse and advanced through the miss at 8×. I saved into an
empty slot at 112696 (payload CRC32 `bfec2e93`) and reloaded through
the file dialog. After returning to the site at 112729, the diagnostic
probe on the stone beside the pennant identified the independent
`stone.chips.v0.f0`. Exit through Programm verlassen returned zero.

The standalone `cargo build --release` executable at
`target/release/settlers2-rs` had SHA-256
`1949d612b7a99ea9c61220ed7915c28d712369e841d5c76e3a29541bb4f6b0c4`.
Two fresh sessions opened that post-impact slot with `--load`, first
with the default profile and then with `--visual-profile cozy`.
Both reached tick 112713, displayed the stone at 200% near (89,35)
and exited normally. The file hash remained unchanged.

**Release inventory.** The Gold CSV matched the baseline byte for byte
(SHA-256 `c2e021e18146493a1a895ad5f983b29786fa43a3fa17606e68c3beb3e5b7f6a1`).
Only the Scenery section of set zero changed in Cozy. Its count fell
from 61 to 56 as 21 installed records gave way to 16 independent
cells. The other 77,495 rows matched, including both other biomes,
granite and vegetation. Repeating the capture example reproduced all
144 PNGs and both coverage files byte for byte.

### Automated checks

* On Linux x86_64 with Rust 1.100.1, `cargo fmt --check` and
  `cargo clippy --all-targets --locked -- -D warnings` passed. After
  an interrupted test build, `cargo test --locked` passed with one
  build job and test debug information disabled. It ran 431 library,
  34 client and one routing test.
* With German Gold, the external SC-55 bank and the Roman IV siege
  copy, `cargo test --release --locked -- --include-ignored --nocapture`
  passed 548 library, 55 client, 31 installation and one routing test.
  The FluidSynth control ran. Conditional tests for other private
  saves, unrelated source masters and physical display timings can
  return early. Those branches remain unverified in this run.
* The paired 100,000-tick simulation exchanged saves at tick 50,000.
  Gold and Cozy matched on MISS200 (`65d8f0a4`), AKARTE07
  (`ebfa3606`) and KARTE01 (`16522e56`). The siege visual test also
  matched through tick 112755 after launch at 112626.
* Repacking the supplied rectangles with the release example reproduced
  all eleven PNGs byte for byte. The external source sheets, comparison
  frames, editor captures and native save files remain private.
* The eight [release examples](../README.md#verify) passed, including
  the economy checkpoints at 10,000 (`e4140427`) and 50,000
  (`7afe4169`). The extended maritime cases, clustered demand,
  congestion and repeated freight cuts passed. The last exercise
  finished at 44,010 ticks with 15 cuts and no outstanding stalls.
* With `S2_LARGE_SOAK=1`, the linked mills reached 100,000 ticks,
  100 completed sites, 1,104 staffed roads and 1,299 deliveries with
  no 2,400-tick stalls. The free settlement continuation reached
  100,000 ticks. Roman II session 2 also reached that tick with
  zero rejected commands.
* Repeating `cargo test --release --locked --lib visual_ -- --include-ignored --nocapture`
  passed all 12 focused checks. A final `cargo build --release`
  reproduced the standalone executable hash above. The working tree
  passed `git diff --check`.
