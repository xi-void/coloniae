# M017.4b · Cozy Greenland surface granite

27 December 2026 · [Roadmap](MILESTONES.md#visual-overhaul) ·
[Artist guide](M017_1_COZY_PROFILE.md) · [Gold evidence](ARCHAEOLOGY.md#m0174b--surface-granite)

Choose **Optionen → Grafikstil → Cozy**, return to the menu, start
**Römische Kampagne** and dismiss the diary. Look southeast of the
tent. At 100% the outcrops flank the palms. Zoom in twice with
**Page Up** to inspect the moss and the individual stones.

## Family and depletion

The German installation resolves these object words in MAP_0_Z.LST.
Each row of a Cozy strip is one arrangement. From the leftmost to
rightmost cell the remaining amount increases from one to six.

| Object | Gold pictures | Gold shadows | Cozy role | At six |
|---|---|---|---|---|
| CC01–06 | 516–521 | 616–621 | `greenland.granite.single` | One peak |
| CD01–06 | 522–527 | 622–627 | `greenland.granite.spire` | Twin peaks |

**Verified original behavior.** The installed low formations at
amounts one to five rule out assigning all the low rocks to one
family and all the peaks to the other. The existing schema-1
`granite.spire` role keeps its CD binding. Only six is peaked in
each family. Clearing one unit removes the summit or summits.
The original object word then counts down to one and clears to
zero. Decorative stone, catapult rubble and underground deposits
use different paths.

**Intentional presentation difference.** At the canonical map node,
the existing presentation hash selects one of four rows. Family
chooses the strip. Amount only indexes the column. All six columns
use the same 96 × 80 logical canvas and hotspot (42,67). Each
successive layer sits behind the previous one. Removing it exposes
terrain without recentering any survivor. The color of a partially
covered edge can vary with its backdrop. During play no shadow
projection, random draw, save field or simulation event is needed
for the artwork.

## Artwork and reproduction

The two [external PNGs](../visuals/cozy/granite) contain adaptations
of the supplied **02** and **03** sheets, at the user's request.
**01** set the direction and **04** guided scale and placement.
The separate generated studies were excluded. The independent
designation describes the pack's source relative to Gold. No German
artwork was sampled. Keep the original ZIP, installed pictures and
review captures private. Publication and license review remain open.

| Supplied source | SHA-256 |
|---|---|
| 02-Granite-Variants.png | `6ddef228b07b14869a19d6da4e7166e8875f6173467f80f385e1cb81837592c9` |
| 03-Granite-Remaining-1-to-6.png | `19420d9bfb3ed24d52b9babf869ec4c128bade0eae3a163316664feaf68ad66b` |

The [offline packer](../examples/granite_art.rs) samples the transparent
stages on 03 and separates individual formations on 02 from their
opaque meadow. Small regions around ledges protect the moss. The
placement list includes the source region, offset, baseline and size
for every layer. Each cell has its own translucent violet shadow
projected from the lower edge of each occupied column. All 48 cells
have transparent borders. The sprites keep their sparse ground
details on sand too. There is no terrain replacement inside a sprite.

To rebuild from the two exact masters, run from the project root.

```sh
out=$(mktemp -d "$HOME/Pictures/granite-XXXXXXXX")
unzip "$HOME/Pictures/M017.4b-Cozy-Greenland-Granite.zip" '02-*.png' '03-*.png' -d "$out/source"
cargo run --release --locked --example granite_art -- "$out/source" "$out/rebuilt"
for sheet in "$out"/rebuilt/*.png
do
    cmp "$sheet" "visuals/cozy/granite/${sheet##*/}" || exit 1
done
```

The two 1152 × 640 strips add 1,474,560 decoded pixels and 2,995,200
cached sprite samples across six zoom levels. This brings the pack to
15,772,840 source pixels and 16,540,056 sprite samples. Both limits
remain 16,777,216. The manifest occupies 12,509 of the allowed
16,384 bytes. Future Wasteland and Winterland artwork will need its
own measured allocation plan. Each biome already resolves only its
own roles. The shipped pack declares neither additional set.

## Private comparisons

The [capture example](../examples/granite.rs) draws 854 × 480 frames
at the original and double camera scales. Roman I uses MISS200 at
(36,42) with normal stock, seed 1234, the diary continued, tick 30,
palette step zero and ambient time zero. Adventure Island uses
DATA/MAPS4/KARTE12.WLD with the world fully visible, phase and palette
zero. The meadow at (20,10) and the dense stand at (100,10) are
unmodified placements. The island contains 728 surface deposits.
The additional 100% meadow places the six amounts of each family
on different nodes to check silhouettes against the installed set.

Before changing presentation, capture the same scenes with the
example against the previous engine and pack at
`1e88c7df590bb03715c471eafce0148e932af6da`. Retain the old pack
separately. Set `S2_PACK` only for the run that selects that copy.
The ordinary launcher uses the current pack.

```sh
export S2_DATA="$HOME/Games/siedler2"
cargo build --release --locked --example granite --example visual_matrix
capture=target/release/examples/granite
"$capture" gold "$out/gold"
"$capture" cozy "$out/cozy"
target/release/examples/visual_matrix "$out/matrix"
cargo build --release
for profile in gold cozy
do
    target/release/settlers2-rs --visual-profile "$profile" --asset-inventory "$out/$profile.csv"
done
```

**Native coverage.** Nine overlapping camera views at 25% on KARTE12
encountered 48/48 independent bindings, 24 per family. Each includes
a matching shadow and has no installed dependency. The Gold control
encountered all 12 pictures and 12 shadows. The installation test
omits CC and requests installed CD shadows, exposing exactly 12 CC
bindings and six CD shadows alongside 24 CD cells. The artwork test
checks every amount, variant, zoom and hotspot and distinguishes the
48 projected masks. A separate raw pixel check found increasing
solid area in all eight rows. The comparison gallery uses a zero-based
variant index in the CSV and one-based row numbers on the sheet.

## Quarry recordings and saves

Use Bash with FFmpeg and libx264. The raw RGB stream is 24 fps.
The replay keeps every tick within 25 ticks of a cut and takes every
sixth tick on the longer trips. The short synchronized comparison
cuts out most travel. The individual recordings continue through
warehouse delivery.

```sh
set -eo pipefail
for id in cc cd
do
    "$capture" cozy "$id" 2>"$out/$id.log" |
        ffmpeg -loglevel error -nostdin -f rawvideo -pixel_format rgb24 \
        -video_size 854x480 -framerate 24 -i - -c:v libx264 -preset veryfast \
        -crf 13 -threads 2 -pix_fmt yuv420p -movflags +faststart -an "$out/$id.mp4"
    "$capture" gold "$id" >/dev/null 2>"$out/$id-gold.log"
    cmp "$out/$id.log" "$out/$id-gold.log"
done
```

Each case starts a flat 32 × 32 meadow with one full deposit at
(21,14), a headquarters at (16,16), normal German starting stock
and seed 1234. Road and founding orders build the quarry. The
simulation dispatches the stonemason and produces the cargo. A
headless run locates the actual cut ticks before recording. The
test never removes a stone itself.

| Event | Tick | Remaining |
|---|---:|---:|
| First cut | 1349 | 5 |
| Second cut | 2069 | 4 |
| Third cut and save/load | 2789 | 3 |
| Fourth cut | 3509 | 2 |
| Fifth cut | 4229 | 1 |
| Final cut | 4949 | 0 |
| Sixth stone stored | 5120 | 0 |

The native save at three remaining re-encoded byte for byte and
the restored frame matched a fresh renderer. Every subsequent
command outcome and checkpoint matched through delivery. The
undrawn control, recorded replay and restored run ended with
identical encoded bytes for each family. CRC32 values below cover
the entire encoded save. Both final 192 × 160 footprint comparisons
against an empty meadow matched, including the shadow region.

| Family | Midpoint | After delivery |
|---|---|---|
| CC | `b623832f` | `c2802bf8` |
| CD | `db8d5bc7` | `2073a0fb` |

The replays cover a single worker, one selected row per family and a
flat test site. The native map views exercise other rows and overlaps.
They cannot establish every slope or occlusion. DOSBox evidence covers
the editor only.

## Release verification

The Linux release built with `cargo build --release`. SHA-256 for
`target/release/settlers2-rs` was
`4a9fdbf3cfeb343f185c84c606c81588ac864b6a23e3438058c92ed8dd2da94d`.
Repacking the two supplied sheets with the release example reproduced
both external PNG files byte for byte.

| File | SHA-256 |
|---|---|
| single.png | `f1e766559e95f66a5389585bca77690768e9bd8f94234e155cb7ce350a33aa1e` |
| spire.png | `f329ccda6f2ae4b6cfb276d33516db2afa61e95bd605d73e819289af00b552ca` |

### Native client

* Ran `target/release/settlers2-rs --data "$S2_DATA" --windowed --resolution 640x480 --silent`
  with a private home and Xvfb display. The menu started in Original.
  Selected Cozy in Optionen, played the first Roman chapter, continued
  the diary and paused at tick 33. At the starting view, **Shift+F3**
  and **Shift+F4** through Granite showed eight independent bindings
  and zero Gold, temporary or missing. Hover identified
  `granite.single.v1.f5` and `granite.spire.v3.f5`. Turned coverage
  off, zoomed to 200%, panned southeast and reset with **0**.
* Used **Ctrl+S** and clicked the first empty slot. The save reported
  payload CRC32 `bec7d6eb`. Two new sessions with `--load` resumed it
  at tick 33 on MISS200. The default profile showed installed Gold
  stones and continued to tick 42. The explicit `--visual-profile cozy`
  session showed the same Cozy arrangements and continued to tick 44.
  Both exited normally and the saved file's SHA-256 stayed unchanged.
* The release Gold inventory was byte-identical to the baseline.
  Removing just texture set zero's Granite group from the two Cozy
  inventories left identical rows. Sets one and two each retained
  12 Gold pictures and 12 Gold shadows. All seven targeted Gold
  frames and the coverage report matched their controls byte for byte.
  The six Cozy scene comparisons changed the following pixel counts
  out of 409,920 per frame. Counts include shadows.

| Map view | 100% | 200% |
|---|---:|---:|
| Roman I | 18,025 | 70,165 |
| Adventure Island meadow | 25,513 | 98,776 |
| Adventure Island dense stand | 68,411 | 219,827 |

### Automated checks

* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `cargo test --locked` passed. The default suite ran 429 library,
  34 client and one routing test.
* Set `S2_DATA` to the German installation and `S2_SOUNDFONT` to
  the external SC-55 bank. The [installation run](../README.md#verify)
  with `cargo test --release --locked -- --include-ignored --nocapture`
  passed 545 library tests, 55 client tests, 30 installation tests and
  one routing test. The FluidSynth control ran. Conditional probes that
  need private historical saves, other source masters or a physical
  display can return early. Those cases and physical fullscreen timings
  remain unverified here.
* The existing paired 100,000-tick test compared commands, object
  words, simulation state, production, decisions and saves. It
  exchanged saves at tick 50,000. The final save CRC32s matched across
  profiles on all three maps, `65d8f0a4` on MISS200, `ebfa3606` on
  AKARTE07 and `16522e56` on KARTE01. The first is a controlled
  settlement on the campaign map, distinct from the launcher test.
* The 472-frame release matrix matched all 118 baseline Gold images.
  Each of the three Cozy passes changed the same 31 camera views.
  The other 87 views per pass matched exactly. The release recordings
  had 897 frames per family. Their tick, cut, save and delivery logs
  matched the corresponding Gold logs byte for byte.
* Ran the eight release examples in the verification guide, `baseline`,
  `routing`, `replay`, `viewport`, `delivery`, `timber`, `economy` and
  `campaign`. All passed. The economy checkpoint at 10,000 remained
  `e4140427`. The three extended maritime cases, clustered demand
  and congestion checks passed as well.
* With `S2_LARGE_SOAK=1`, repeated freight cuts and linked mills
  passed. The mill run reached 100,000 ticks with 100 buildings,
  1,104 staffed roads, 1,299 deliveries and no 2,400-tick stalls.
  The free settlement continuation reached 100,000 ticks. Roman II
  session 2 reached the same tick without a rejected command.
* Repeated the focused visual checks with
  `cargo test --release --locked --lib visual_ -- --include-ignored --nocapture`.
  All 11 passed. A final `cargo build --release` restored the ordinary
  client after the test builds. Its SHA-256 matched the launcher run.
