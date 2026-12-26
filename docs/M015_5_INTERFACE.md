# M015.5 · Desktop, typography and theme roles

For player instructions see [Display](../README.md#display). For data sources,
fallbacks and translator checks see [Localization](LOCALIZATION.md). The
[verification report](M015_5_VERIFICATION.md) separates DOS observations,
regressions, physical display checks and remaining review.

## Which coordinates to use

1. The host viewport fits the game framebuffer to the monitor. It removes
   letterboxing from input and performs the final physical enlargement once.
2. The camera and object pass use the full game resolution. Terrain, workers,
   buildings, construction markers, the C/S map labels at their original
   object baselines and scrolling distances remain in world pixels.
3. The desktop uses a reference canvas. The launcher retains its 640 × 480
   artwork. During gameplay the host passes the saved size policy to
   [Layout](../src/render/interface/layout.rs). Original size is also the
   low-level default for callers that request a raw Gold desktop.

| Game buffer | Automatic reference | Vertical factor |
|---|---|---:|
| 640 × 480 | 640 × 480 | 1 |
| 854 × 480 | 854 × 480 | 1 |
| 960 × 540 | 853 × 480 | 1.125 |
| 800 × 600 | 640 × 480 | 1.25 |
| 1280 × 720 | 853 × 480 | 1.5 |
| 1024 × 768 | 640 × 480 | 1.6 |
| 1920 × 1080 | 853 × 480 | 2.25 |

Width is the nearest integer to the reference height times the viewport
aspect ratio. At 1080p the horizontal rounding is under half a reference
pixel across the screen. A sharp fullscreen 854 × 480 image on the same
display already gets its 2.25× vertical enlargement from the presenter.

**Automatic** and **100%** use 480 lines. **75%**, **125%** and **150%**
use 640, 384 and 320 lines. **Original size** uses the actual game buffer.
Magnification is a preference. Window heights and widths establish a
minimum canvas, including space for file controls, help, diary and the
full trade editor. A large pane can temporarily lower magnification.
Closing it restores the preference. The stack is repositioned and clamped,
the minimap invalidated and active button capture canceled on resize.
Nearest-neighbor reduction at 75% on VGA necessarily drops some strokes.

### Paint and input

For output coordinate p, source extent S and destination extent D, sample
`floor((2p + 1) S / (2D))`. The table of source rows and columns is built
when size changes. Every adjacent half-open button rectangle, hover, drag,
modal, tooltip and event uses the same sampling rule. Pointer warps use
the reverse mapping to a pixel center. A downsampled axis cannot reach every
source pixel. A click outside the UI goes to camera picking with its original
game pixel. Scrolling and the menu restore position have separate owners.

At unit size the desktop paints directly. Otherwise a reusable indexed layer
and independent coverage bytes preserve every palette entry, including zero.
The compositor groups each source row into 32-pixel blocks. On resize it
finds the output columns sampling each block using the same coordinate
table as the cursor. Transparent blocks are skipped. Opaque blocks require
no per-pixel coverage checks. Mixed blocks and the final short block test
each sampled pixel. The underlying scene stays at full resolution.
The final palette stage and GL and
CPU paths are shared. There is no per-control texture resampling or new
filter. The compositor still repaints live controls each frame. It caches
the layout, mask, lookup tables, decoded art, fonts and encoded catalog.
Dynamic labels and quantities can still require formatting and measurement.

## The stone desktop

The border thickness in Gold is 12 logical pixels. Place the upper figures
at (12,12) and (W−12−w,12), the lower figures at (12,H−12−h) and
(W−12−w,H−12−h). Add the decoded hotspot before blitting. The four Gold
images have zero hotspots and dimensions 48 × 84 above and 96 × 112 below.
Center the 236 × 40 toolbar at the bottom with no extra inset. Preserve
native 640, 800 and 1024 masks at matching reference sizes. Other sizes
retain the first and last 128 pixels of each VGA axis and repeat or trim
only the middle spans. Mask, ornaments, toolbar, windows and pointer share
a palette. The world exclusion uses the functional Gold rectangles, including
the inset ornament areas. Transparent details inside those rectangles remain
non-interactive. See [source evidence](ARCHAEOLOGY.md#m0155--edition-and-desktop-evidence).

## Typography

| Role | Face and treatment |
|---|---|
| Setup headings and large titles | Original 14-pixel face where specified |
| Window titles, controls, body and hover text | Original normal mixed-case face, centered or printed on the Gold baseline |
| Inventory counts and secondary status | Original numeric or compact 9-pixel face when the control specifies it |
| Map captions, chart ticks and compact numerical indicators | Compact face, fixed anchors and original status ramps |

Primary buttons share a face. Measure the actual advances, including high
DOS bytes. Use the allocated column, localize the action concisely and,
in taller controls, break between words near the balanced width. The final
fit can remove at most one pixel per inter-character gap. Pressing a
button changes its bevel and ramp while retaining the Gold text origin.
A single long sibling never triggers the uppercase face. Dynamic names may be shortened with two
dots for display. Stored names retain all bytes. A translation can still be
too long for a fixed rectangle, so review both states and the narrowest
canvas before accepting it. The original bitmap stroke colors and outlines
come from the installation.

## Theme ownership

[Theme](../src/assets/interface/theme.rs) resolves archive names at load
time. The registry checks a future explicit ID, then the local player's
registered nation, then `gold`. The session uses the cast of player zero.
Menus have no local nation. Hover, opponent selection and exploration cannot
affect the selection. IDs are independent of translations and allow arbitrary
nation keys. Today the registry has no national entries and every path uses
Gold. There is no theme option in the menu.

* Ornament roles cover the mask variants, four figures, central panel and
  existing cursor states. A sprite retains its decoded shape, width and
  hotspot. Anchoring uses dimensions while button coordinates remain fixed.
* Panel roles cover title states, borders, background, close and roll controls,
  hover, colors and bevels. Functional icons and game objects keep their
  existing Gold IDs. No unimplemented asset groups are declared.
* Load and validate required Gold resources first. An absent optional mapping
  inherits Gold. Invalid named replacements report the resource and fall
  back per role. A mask needs a positive repeatable interior on both axes.
  Rendering indexes resolved roles directly. No per-nation copies or runtime
  filename lookups are needed.

Language changes rebuild presentation resources and retain open gameplay
state. Scale changes rebuild only layout-dependent resources. The host keeps
these choices out of commands, RNG, campaign progress and saves. Future
registration belongs to the [extension profile](MODDING_ARCHITECTURE.md#interface-themes-in-m0155).
