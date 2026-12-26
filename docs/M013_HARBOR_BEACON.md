# Harbor beacon · intermediate seafaring milestone

26 December 2026 · [Seafaring](M013_SEAFARING.md) · [Earlier DOS run](M013_DOS_SEAFARING.md#shipyard-and-harbor)

## Why the tip was dark

**Verified original behavior.** German Gold draws two independent pictures
on a completed harbor. In `game/mapdraw.cpp`, `DrawMapBuilding` chooses
the builder's nation, then distinguishes the site, construction and ready
states. The ready branch draws the building and open door first. Lines
629–636 place a shared animation at a signed offset in the national
`BLDINFO` record. Lines 731–754 draw the optional national lighthouse
picture at the building origin, followed by any waiting expedition goods
and builder. Neither light requires a ship, a worker, active production
or an expedition.

**Verified file evidence.** The German `S2.EXE` records at `0x1c8718`
are 36 bytes each, with 32 records per nation. Building 23 is the harbor.
Read the enable word and two signed little-endian coordinates at bytes
14–19, following `include/building.hpp:198–215`. The two frame ranges
come from `include/shapes.hpp:41,66–75`. All three installed terrain sets
gave the following results, including the winter national lists.

| Builder | Shared flame from map slots 740–747 | National slots 500, 505, …, 535 |
| --- | --- | --- |
| Roman | Enabled | Eight lit window pictures |
| Viking | Enabled | Empty |
| Japanese | Disabled | Eight lighthouse pictures |
| African | Enabled | Empty |

The Japanese harbor therefore uses its own animation alone. The German
map lists store every shared frame as a type 4 SHADEBOB. They use literal
colors, fills and transparent skips. The declared 320 × 200 drawing area
includes extensive transparency around the hotspot. The visible flame
has 74–104 pixels per frame.

**Native diagnosis.** The previous national lookup selected valid pictures.
It already lit the Roman windows. The map decoder admitted slots 740–747
only for types other than 4, the site reader skipped the animation fields,
and the ready building painter omitted the shared layer entirely. This
explains the missing flame even when the harbor was centered. A separate
edge case affected scrolling. The Roman tip extends up to 141 pixels
above the building node. The previous 128-pixel margin could cull it near
the lower edge on a flat map. The renderer now includes the full reach and
clips the two sprites through the normal blitter.

**Intentional engineering deviation.** Gold uses the low three bits of
building ID plus `animPhase` and advances the latter only when unpaused
(`game/gamefile.cpp:235–248`). Native play retains the existing stable
entrance ID offset and tick phase, shared by both layers. The cycle takes
eight ticks at normal speed. It freezes on repeated frames and resumes
from the saved tick. Gold's low-memory frame reduction is omitted. Absolute
phase agreement across independently built settlements remains unverified.
The change is confined to harbor presentation. Other users of the shared
animation fields, including African mines, are outside this follow-up.

## Comparison

**Observed original behavior.** Two fresh German DOSBox captures of
Roman IV at 640 × 480 showed both the upper flame and the lighted windows
at the home port (8,36). The building projected to (348,240). After
aligning that point with (427,240) in the native 854 × 480 view, RGB
matched at all 103 flame pixels of phase 0, all 92 of phase 5 and all 513
national light pixels in each capture. These comparisons use the opaque
pixels of each layer in row order. The settlements, terrain behind the
sprites and passing ships differ. These were the only two directly matched
DOS phases with an exact RGB check. Other nations and terrain sets were
checked against files.

**Player screenshot, placement only.** The 26 December German DOS
JPEG at 11:34:26 shows a bright flame above the white finial, separate
from the lit windows. In the 1920 × 1080 capture the 640 × 480 game
area begins at x 240 and has scale 2.25. Sample at logical pixel
centers. Matching the stonework and main building first gives a
building origin of (222,320). The native expedition copy at (8,36)
projects to (427,240) in the 854 × 480 framebuffer.

Across ticks 21,629–21,636, compare the union of the eight shared
flame footprints. Test each phase at every integer offset within
four pixels of the registered origin on both axes. Phase 7 at tick
21,635 gave the lowest mean absolute RGB error with **no shift**.
The best error was 24.26 per channel over the union, compared with
33.55 for the next closest placement. In the 12 × 27 tip box all
40 sampled yellow pixels in the JPEG (R > 215, G > 148, B < 100)
were also yellow in the native frame. JPEG compression and different
terrain behind the transparent gaps preclude an exact RGB comparison.

**Native baseline and result.** On `DATA/MAPS/MISS203.WLD`, center
`Camera::at_site` on (8,36) and call `draw_settlement` at 854 × 480 with
palette step zero. Sample eight consecutive ticks, starting at 11,661
on opening or at 38,013 in the four-port continuation. The CRC32 of
row-major RGB in x 431–442, y 99–125 inclusive was `4a3b4662` on all
eight old frames. It now takes eight distinct values, starting at
`dd200014` for these two saves. Two further playtest saves at ticks
21,629 and 36,363 also changed from one tip crop to eight. All 32
ready frames differed only inside that small crop. Eight construction
frames starting at tick 6,746 remained byte-identical. An older temporary preparation
snapshot failed decoding, so the preparation check issues a new expedition
order in memory against the readable four-port continuation.

## Reproduce the tests

```sh
export S2_DATA="$HOME/Games/siedler2"
export S2_TRADE_SAVE="/private/copy/four-ports.s2rs"
cargo test --locked --lib beacon -- --include-ignored --nocapture
```

The [decoder test](../src/assets/shapes.rs) uses a synthetic map list and
runs without external files. The [render tests](../src/render/settlement/beacon_tests.rs)
exercise a harbor built through the ordinary construction commands,
then compare all 96 completed composites with independent archive
decoding. To reproduce the four checksums, start a zeroed 192 × 192
indexed image per frame, draw the closed harbor at (96,150), apply the
two layers using their installed offsets and hotspots, and accumulate
CRC32 per nation in terrain order 0–2 and phase order 0–7. Index zero
remains zero under the shadow. The tests also check the two DOS RGB
samples, stationary construction art and a clipped tip when the base lies
131 pixels below the viewport.

The private test uses the same four-port Roman IV continuation as the
trade UI tests. It checks every visible flame pixel while scrolling,
repeats draws at a fixed tick, orders an expedition, round-trips the
checkpoint during preparation and verifies that demolition leaves the
ordinary large fire without a lighthouse. All three targeted tests passed
with the four-port save. No save, screenshot or original graphic is
required in the checkout.
