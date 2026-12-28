# M017.7 · Cozy campaign, map, player and save browsers

28 December 2026 · Native implementation and review on top of `5e26329`.

## Try the screens

```sh
export S2_DATA="$HOME/Games/siedler2"
export S2_DATA_EN="$HOME/Games/settlers2"
cargo build --release --locked
./target/release/settlers2-rs --visual-profile cozy --resolution 1280x720
```

The second installation is optional. It supplies English captions when
available. Cozy uses the [existing language setting](LOCALIZATION.md).
The English and German catalogs include the controls, region names,
short Roman introductions and fallback messages. A map author, original
map title or save name can retain its source language. Starting without
a profile flag still opens Gold.

| Screen | What to try |
| --- | --- |
| Campaigns | Change campaign in the dropdown. Choose a chapter in the list or an unlocked region on the World map. Check marks count wins. A diamond marks the current choice. Use Start Mission to play. |
| Free Play | Type to search, then combine the landscape, exact capacity and dimension filters. Click Map name to reverse the sort. Star a row or the selected map, then use the star beside Search to see favourites. Toggle starting flags or click the large preview to enlarge it. |
| Player Setup | Open a control or faction dropdown. Try closing and reopening a computer, switching the human and changing starting stock. Open Game rules for alliances, victory, visibility and starting order. Back restores the list and keeps a draft for this map. |
| Load Game | Filter by Campaign or Free Play and sort by modification time or name. Select a slot to inspect the settlement. Load Game opens that specific slot. Continue retains the existing newest-compatible-slot check. |

Use the wheel or drag the scrollbar. Up and Down select rows, Home
and End jump, and Page Up and Page Down move through a list. Tab
cycles controls. Arrows navigate choices and Enter accepts one. Enter
in Search finishes typing. With no focused control, Enter opens Player
Setup from the map list or focuses the launch button on the other pages.
A second Enter confirms. A double-click on a map opens setup and a
double-click on a save loads it. Chapter double-click focuses Start.
The map-to-setup button suppresses an immediate second mouse release
at the same location. Escape and right-click dismiss the current popup,
enlargement or rules panel before leaving the page.

## Native presentation

[Browser](../src/render/interface/paint/startup/cozy/browser.rs) keeps
selection, list offsets, filters, drafts, modal state and pointer capture
in the Cozy shell. [Panels](../src/render/interface/paint/startup/cozy/paint/panels.rs)
shares controls, text fitting, framed pictures, scrollbars, focus and
selection across the four pages. Painting registers the visible hit
areas. A centered transform from the 1280 × 720 study accounts for
resolution and interface scale, with a fit limit that keeps Back and
Start on screen. Settings can converge at this limit on short displays.

The [M017.6 scene](M017_6_COZY_MENU.md) continues on its host clock
behind a dimmed, cached foreground. The same Eczar and Lora fonts,
flower and branch ornaments are used throughout. No prototype script,
sample map, settlement painting or example progression runs in the game.
See the [source review](ARCHAEOLOGY.md#m0177--campaigns-map-selection-and-save-loading)
and [design decisions](DEVIATIONS.md#m0177--cozy-setup-screens-and-slot-thumbnails).

## Campaigns and artwork

[Campaign discovery](../src/render/interface/paint/startup/cozy/campaigns.rs)
identifies each story by a stable art ID, catalog key, host mode, chapter
count and installed availability mask. The two built-in providers check
the ten Roman mission scripts, diaries and map starts and the nine
World definitions. The host intersects availability with existing
unlock bits and reads completion separately. A missing win record
cannot turn an unlock into a victory.
Launch still resolves the real map, mission and starting state through
the original host path. New community campaigns need a host provider,
launch action and progress identity before they can run. Art alone
cannot register scripts, unlock missions or change save identity.

The selected external pack can supply the following files under `menu/`.

| File | Contract |
| --- | --- |
| `chapters.png` | Supplied `Art/Chapter-Illustrations.png`, unchanged. The 1672 × 941 sheet has two rows of two tiles, each 836 × 470. The extra bottom scanline is unused. |
| `roman-01.png` … `roman-10.png` | Optional individual replacements, one-based and zero-padded. Compose for the 472 × 264 frame. Without one, I and VII use the camp, IV and VIII the vessel, IX the snow scene and the rest the ruins. |
| `world-01.png` … `world-09.png` | Optional full atlas views. Align the whole image with the installed 512 × 340 region mask. The default renders the mask itself with a highlighted selection, unlocked regions and completion markers. Picking uses the installed mask in both cases. |

Use regular lowercase pack paths and 8-bit RGB or RGBA PNGs. The
bounded pack reader applies a two-million-pixel budget separately to
the sheet and current override. The current override takes priority.
Reopen the launcher to pick up changed artwork. Additional original
chapter-specific illustrations and a painted, mask-registered World
atlas remain desirable. The supplied sheet has SHA-256
`8e9a04f2b55cc0879bb4b5862cca2de7728788f995725758198085c43dd59eb0`.
Publishing remains disabled pending rights review.

## Map library and supported setup

[Library](../src/render/interface/paint/startup/cozy/library.rs) reuses the
installed Free Play catalogues and walks `WORLDS/` recursively for regular
`.SWD` and `.WLD` files, case-insensitively. It skips symlinked directories.
The index reads a 2352-byte header, including the layer dimensions at
offset 2348. Search covers localized and original names, author and
relative path. Ties sort by path. Optional sibling `.txt` files can
provide short UTF-8 descriptions up to 4096 bytes. Space in the panel
limits how much text is shown.

The selected item and five visible rows request terrain through
`Map::load`. A 16-entry recency cache also remembers failed previews
until eviction or re-entry. A stylized raster samples both terrain
planes, shaded relief, coasts and forest nodes. Flags project the
header starts into the same frame. The enlarged view uses that raster.
No preview constructs or advances a settlement. Invalid headers are
skipped. A failed terrain decode disables setup. Starting still checks
headquarters sites, which can fail even on a readable map.

Favourites live in `$XDG_STATE_HOME/settlers2-rs/cozy-favourites.txt`
or below `~/.local/state` by default. This is a bounded 1 MiB UTF-8 list
of installation-relative paths, one per line. A private temporary file
and rename commit the selection outside the installation. Filters and
per-map setup drafts last for the launcher session.

The [existing FreeConfig](../src/logistics/campaign/free.rs) determines
the valid controls. One human can occupy the first or second row.
The human takes the first player colour on launch. Remaining active
colours retain slot identity and occupied starts follow roster order.
The preview shows the resolved flags, or question marks when launch
will shuffle starts. Clicking a flag cannot choose an arbitrary HQ.
The twelve unique leaders determine nation and computer parameters.
There is no independent difficulty or colour picker. Each Team menu
changes the same global rule as Game rules. Players can choose no
teams, allied computers or teams by nation. Existing human authority
over breaking alliances is unchanged, including for a computer in slot
zero. See [M013](M013_FREE_PLAY.md).

## Save pictures

An interactive save or autosave in either profile can write a private
picture after the snapshot and its metadata succeed. The host passes
the committing tick, camera and environment phase to a separate world
renderer. It has no desktop, pointer, debug display or asset coverage
state. The renderer center-crops the camera to 16:9 and samples a
640 × 360 image. This adds a render and local write at save time.

[The picture reader](../src/files/preview.rs) accepts only a regular
`slot-N.s2rs.preview` file of 691,212 bytes beside the save. It contains
the four bytes `S2T1`, a little-endian snapshot CRC32 matching the
validated `.info`, 691,200 row-major RGB8 bytes and a little-endian CRC32
over all preceding picture bytes. Writes use a mode 0600 temporary file
and rename. Missing, stale, malformed or unreadable pictures use the
localized empty frame. No historical file needs conversion. Browsing
pictures requires no replay step. Pictures can be removed independently.
See [native saves](NATIVE_SAVES.md) for snapshot and recovery semantics.

Load Game uses the slot title and save number, UTC file modification
time, chapter or map, leader-derived faction where recoverable, and
elapsed time from the 8 Hz tick count. Changing the sort order or filter
keeps the selected slot visible if it still matches. The browser remembers
the CRC32 of the selected snapshot, including saves without a picture
or metadata. Before launching, the host checks the decoded snapshot it
will actually resume. If a slot changed or disappeared, it refreshes the
list and asks for a fresh selection. The in-game file window keeps its
existing save, overwrite, load and recovery behavior.

## Verification

The initial gallery build of `target/release/settlers2-rs` had SHA-256
`192500491bd3fd076c96d7b7a4750e65ede9195472e58df647c64ddc6ac15f58`.
All interactive runs used private X11 displays, disposable XDG paths
and isolated save copies. The original installations remained read-only.
The pre-change Cozy launcher and chapter picker were captured on
`5e26329`. The default Gold main menu at 640 × 480 after Enter, with
fresh XDG state and the same pointer position, had zero changed pixels
between the old and new native releases. No new DOSBox comparison was
made. These checks cover native behavior and installed file evidence.

* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `cargo build --release --locked` passed. `cargo test --locked`
  passed 478 tests with 174 ignored. With the installation set,
  `cargo test --locked --lib cozy -- --include-ignored --nocapture`
  passed all five selected tests. The binary tests cover missing,
  mismatched, corrupt and short pictures and snapshot preservation.
* A separate release harness rendered all four pages at a fixed
  five-second scene phase across seven resolutions, six interface
  scales and two languages. All 84 combinations produced the expected
  framebuffer dimensions and reached the map launch action. This checks
  layout execution, with visual comparison at three sizes below.
* With all progress bits enabled in memory for testing, the harness
  selected each of the ten Roman and nine World missions through the
  Cozy controls. All 19 produced the expected launch action and passed
  the same eight-tick snapshot and eight-tick continuation check as
  the community run. No unlock was written to a profile.
* The German installation yielded 29 plain Free Play maps. The shifted
  AKARTE08 layout remains unsupported. In a disposable installation,
  28 existing local community files from the installed RttR
  `RTTR/MAPS/NEW/` folder were selected by filename through the Cozy
  library. These were local file-format fixtures only. The collection
  includes a GPLv3 license file. The SHA-256 of the concatenated raw
  per-file SHA-256 digests in filename order is
  `77b48e58c0897fb36138c9ad27861c8b5a23017b0c9d825980bd7d57a0f7895e`.
  For 26, the harness started the default roster, stepped eight ticks,
  encoded, decoded and resumed, then compared eight more steps and
  a checkpoint.
  Trio.swd failed HQ 0 at (46, 94) and TueranTuer.SWD failed HQ 1 at
  (8, 24) with InvalidSite. The existing placement check was retained.
* All ten current and ten previous local save copies reconstructed
  their map and mission base and resumed at the recorded tick.
  A manual load of Roman IV at tick 117754 followed by a save with
  diagnostics and coverage active produced a clean picture at 117842.
  The same pass exercised Adventure Land and World I. The release
  walkthrough loaded the pictured Roman IV slot at tick 117770. A
  separate launch started the chapter in German. After correcting
  Home, End and Tab behavior, the rebuilt executable recovered from
  a rejected Trio start and ran TAL018.SWD. It loaded a pictureless
  Roman III save at 72356, saved with coverage and diagnostics enabled
  and reloaded the new slot at 72529. The saved picture contained
  neither overlay. All 20 original snapshots still matched the
  pre-test copies byte for byte.

For a larger directory check, the same disposable installation gained
1024 additional paths to its copy of Bagel5.SWD. Use 32 subdirectories
under `WORLDS/stress`, with 32 files each and unique filenames
`bench0000.swd` through `bench1023.swd`. This stresses duplicate display
names and index size. The files shared an inode on a memory filesystem.
At 854 × 480 with the scene sampled at five seconds, entering Free Play
took 16.9 ms to index and 131.6 ms including the first draw. Fifty
wheel steps down and fifty back with one draw per step took 2.07 s.
Typing `bench1023.swd` with a draw after each character took 233 ms
and Player Setup returned the exact nested path. These are single-run
wall times with concurrent compilation, unsuitable for cold disk or
desktop performance targets.

### Installation and regression checks

The [README verification commands](../README.md#verify) used the
German installation, optional English root, local SoundFont, temporary
XDG directories and nine isolated checkpoints for defeat, occupation,
stranded soldiers, seafaring, inputs, waterways, siege, expedition and
service. The optional soldier, dispatch, four-port trade, archipelago
and direct-route fixtures were absent. Tests that return early without
those inputs provide no evidence for the missing cases.

* `cargo test --release --locked -- --include-ignored --nocapture`
  passed 652 tests across the four non-empty groups (562, 58, 31 and 1).
* The baseline, routing, replay, viewport, delivery, timber, economy
  and campaign examples passed. The 1,163,520-tick baseline and replay
  measured median batch means of 9.34 and 621.05 ns per step respectively.
  The three extended maritime checks, clustered cancellation and demand,
  large congestion, repeated freight cuts and linked mills passed.
  The 100,000-tick Free Play test and Roman II run completed.
* On private 1920 × 1080 X11 displays the 120-frame fresh, medium
  and pan matrix passed. Xvfb lacks DRI3, so automatic selection used
  MIT-SHM and the optional GPU assertion failed before comparing pixels.
  The explicit OpenGL rerun below passed at 533 × 333, 971 × 797 and
  1920 × 1080 with Mesa llvmpipe. This checks software OpenGL. Hardware
  performance and physical-display pixel comparisons remain unverified.

```sh
S2_PRESENT=gl S2_GL_VERIFY=1 S2_TIMING=1 cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
```

### Private visual review

The private review folder is
`~/.local/share/settlers2-rs/review/M017.7-20261228/`. Open `index.html`
for native, side-by-side and draggable comparisons at 854 × 480,
1280 × 720 and 1920 × 1080. The supplied 1280 × 720 references are
scaled to the comparison frame. The gallery links to the original
native PNGs, six extra states and a silent 57.2-second 1280 × 720
walkthrough. The video and two supplemental captures precede the
keyboard focus corrections. The twelve matched captures use the
initial gallery build after those corrections. A Firefox check selected
all 36 combinations of screen, resolution and comparison mode and
exercised the divider.
Screenshots, recordings, installations, private fixtures and the
prototype stay outside version control.

## Review and fixes

28 December 2026 · The review repeated the following cases with a
disposable installation and copies of the ten current slots.

* With Roman IV selected, replacing the slot with a Roman I save and
  restoring its modification time let the launcher start Roman I at
  tick 792. Load Game now compares the displayed snapshot with the
  decoded candidate before resuming. Replacement and removal refresh
  the list and require another confirmation.
* Changing from newest to oldest while viewing save #29 selected #25.
  Sorting and filtering now track the slot and scroll it into view
  when it still matches.
* Starting Trio at 1280 × 720 reached the existing HQ rejection and
  left the launcher at 640 × 480. The loading picture now has its own
  VGA source rectangle within the Cozy window. Gold retains its VGA
  launcher.
* A Roman script could enable its chapter even with an incomplete
  installation. Discovery now checks the script, diary and map starts
  together before making a chapter selectable.

The same formatting and strict Clippy checks passed. The default debug
suite passed 479 tests with 175 ignored. All seven Cozy checks passed
with ignored tests enabled. The installed release suite reported 654
passes (564, 58, 31 and 1), including the cross-profile 100,000-tick
comparison. The five optional private checkpoints listed above were
still unavailable.

The reviewed `cargo build --release --locked` executable has SHA-256
`1df7c179259ff9fee6861ab61ca489c2589ee6e564fac160e2a12e097fde7d13`.
The 19 mission checks, 28 community map results, 20 save continuations
and 84 layout combinations matched the gallery build. The larger
collection again returned the exact nested path. Indexing and the
first draw took 144.8 ms together, 100 scrolls took 2.25 s and search
took 276 ms with other checks running.

In the release window, the rejected start retained 1280 × 720, save #29
stayed selected and neither changed slot launched. At 854 × 480 with
the Roman IV map removed, Start Mission was disabled and Up selected
Roman III. Loading Roman III at tick 72356, enabling diagnostics and
coverage, then saving to slot 8 produced a clean preview with matching
checksums and mode 0600. The browser reloaded it at tick 72417, exactly
the save tick. The default Gold menu again matched the native baseline
pixel for pixel. Hashes of all 950 files in the original installation,
English installation, configuration and player state matched before
and after these smoke tests.

All 19 additional README checks passed, including the 120-frame matrix
and the explicit llvmpipe pixel comparison. The baseline and replay
runs measured median batch means of 10.59 and 1311.72 ns per step
respectively. The replay overlapped the native window tests.
