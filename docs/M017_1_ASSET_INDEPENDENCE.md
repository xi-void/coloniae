# M017.1 · What still requires an installation

**Cozy still requires a verified German Gold or English GOG 1.51
installation.** The active independent inputs are a manifest, twenty full-color
terrain images (one temporary), [51 RGBA vegetation sheets](M017_4_VEGETATION.md),
[two granite strips](M017_4B_GRANITE.md) and
[eleven small scenery strips](M017_4B_1_SCENERY.md).
The [Sakura HUD](M017_5A_SAKURA_HUD.md) adds thirteen user-supplied PNGs
and uses the pack's Eczar font. Its full-color frame, standard hand, clock
and toolbar are shared across landscapes. The installed interface adapter
still loads, including RESOURCE and IO. Wait, road and scroll hands, map
feedback, window frames, bitmap type, dialogs and minimap art still come
from the installation. The original three
prototype PNGs remain available for schema 1 packs. All source masters,
installed comparisons, recordings and private saves stay outside the
repository. The runtime has no connection to an image generator. Both profiles construct the full installed adapter first.
Even a hypothetical pack with every current role filled would still
need that adapter. The engine can build and run synthetic tests without
commercial data.

The [building controls and reading face](M017_5D_2_E_CONTROLS_AND_TYPE.md)
reuse existing Cozy pictograms and add a licensed font. Complete packs
draw shipyard mode, production and coin delivery without installed
button pictures. The adapter still loads IO and RESOURCE. Building names,
status messages, document text, artwork for individual buildings and
the fixed-cell bitmap fonts still need the installation. These milestones
leave the startup requirement and publishing settings in place.

The four Greenland meadows come from [independent Rust brush
work](../examples/greenland/meadows.rs). The supplied botanical close-up
guided petal shapes, leaf sizes, color pairings and negative space. No
pixels, coordinates or palette data were sampled from that image or from
an installed texture. The 0x0F PNG contains the transparent flowers and
contact shadows. The manifest supplies their sage underlay separately.
Neither layer provides objects, site rules or a distribution map.

## Coverage reports

The M017.4b.2 release exported 77,451 Gold resources and 77,436 Cozy
resources, plus 75 summaries each. Each profile lists 365 animal slots
per landscape. All 50 bear slots resolve to installed resources in
every case. Gold exposes 38 mission slots per set, including HQ and masks.
Cozy exposes 34 in Greenland and 38 in the other sets. The four-slot
difference is the two Greenland dead trees and their masks.

[Campaign inventory](M017_4B_2_CAMPAIGN.md) adds a private, per-frame
cross-reference to the two renderer reports. The Greenland pack covers
30 of 33 shared C8 identities. Both gateway states and the snowman use
Gold. The 18 visible mission pictures (including the HQ) and all nine
animal records still use installed art in their active landscapes.
The Greenland `dead_tree` and `twisted_tree` bindings are available in
the catalogue. Their only installed Greenland placements are on
AKARTE04 with no selected list. The corresponding Wasteland pictures
still use Gold. No new pack keys were assigned.
The unused MIS4 picture and four MIS5 entries have no shipped placement.
Keep the separate editor catalogue out of runtime coverage totals.

The [Greenland mapping](M017_2_GREENLAND.md) accounts for 23 selectors.
Nineteen have independent land art, one has provisional art and three
use the [procedural coast](M017_3_SHORELINE.md) in the supplied pack.
The water filter reports the three raw faces and `greenland.shore`
under `profile.toml [coast]`. Waves, wash, foam and glints are generated
from those colors. There are no frame files to count. The installed
page, masks and palette remain in the adapter for fallback. The four volcanic
roles retain their PNGs and name the additional `profile.toml [lava]`
source when the [molten effect](M017_3_LAVA.md) is active. The flow
uses no extra image files. Cherry has 16 mature, three growing and
eight falling cells. Oak has two rows for all three states. These
numbers do not estimate project completion.

Use the [artist commands](M017_1_COZY_PROFILE.md#coverage-and-inspection)
to regenerate the two CSV views. Both use a stable traversal of resolved
bindings. Each `summary` row gives `known` and `seen` within one texture
set and category. A `resource` row gives the logical ID, source, status,
remaining Gold dependency and a Boolean encounter flag. Set 0 is
Greenland, 1 Wasteland and 2 Winterland. National IDs carry the nation
prefix. Installed sequences generally use their physical slot. Greenland
vegetation uses its role and frame, adding `.shadow` for a shadow.
JOBS and CARRIER include the body or material index, pose and
layer. External strips include variant and frame, both zero-based.
No filenames from the host, image data or executable records are exported.

* **Known** covers nonempty decoded play bindings in that adapter,
  including fallback pictures still available behind overrides. The
  vegetation, granite and small scenery overrides count only active
  bindings. In the supplied Greenland pack, 16 independent scenery
  cells replace 11 pictures and 10 nonempty shadow records. An
  omitted strip exposes the original frames. An embedded shadow
  suppresses the installed shadow. The Vegetation summary includes
  its family totals, with one detail row per binding under its family.
  The inventory includes national lists, combat and work pictures, poses, map
  and mission objects, road surfaces, ground, edge masks, interface,
  icons and fonts. A shape shared among many objects is counted by
  binding. The same source can occur in multiple sets. Skip empty or
  unsupported archive records. The headless inventory loads all three
  sets with the default play interface. Its encounter flags are false.
* **Encountered** means the renderer submitted at least one covered
  sample after clipping while tracking was enabled. Occlusion by a
  later draw does not erase history. The HUD instead counts surviving
  IDs. Ground IDs denote the authored face. Tinting follows actual
  contributions, including an underlay, partially transparent terrain
  and narrow installed strips. The inspector does not list every
  blended neighbor, and the ledger does not count a neighbor solely
  because it affected a corner weight.
* **Limits.** This is a play renderer inventory. Launcher-only screens,
  raw archive holes, nonvisual dependencies and individual procedural
  drawing operations are outside the counts. Categories describe the
  source role. The Roman I tent and its shadow appear under Buildings
  because the mission explicitly assigns them to the headquarters.
  Their source is still MIS0BOBS. A shared worker shadow can appear
  beneath a soldier. A script-driven construction reveal reuses its picture
  slot across percentages. Inspect the active scene to find the frame
  and masks that actually draw. Diagnose an unbound runtime picture
  as missing before treating it as a new independent asset.

To add a replacement, register its logical role in the bounded loader,
retain the file origin, enumerate every frame in the coverage catalog
and tag the actual draw at the clipping boundary. Register masks,
external underlays and still-installed components separately. Test a
partial override and a Gold-only scene. A recolor, cache hit or resized
copy keeps its source. Preserve existing fail-closed file checks.

## Read-only inputs and replacement work

Paths are relative to the selected installation. Braces describe families,
not an instruction to copy their contents. An optional capability may
need data that a silent or headless session never reads.

| Domain | Input and consumer today | Independent successor needed |
| --- | --- | --- |
| Terrain artwork | `GFX/TEXTURES/TEX{5,6,7}.LBM`, `GFX/PALETTE/PAL{5,6,7}.BBM`, `DATA/TEXTURES/GOU{5,6,7}.DAT` plus material, blend and overview records in `assets/graphics.rs`. Mixed edges consult original masks. Transparent regions expose original indices. | Author every biome, transition mask, road, water animation, light and fog ramp, shadow treatment, minimap swatch and fallback. Test every wrapped edge and scale. |
| Environment | `DATA/MAP_{0,1,2}_Z.LST`, `DATA/MIS{0…4}BOBS.LST`, `DATA/BOOT_Z.LST` and decoration records. Map and mission lists use different slot spaces. | Families with growth, fall, depletion, crop, animal, ruin, fire, shadow, effect, boat and mission variants. Retain separate progression and blocking data. |
| Buildings | `DATA/MBOB/{ROM,VIK,JAP,AFR}_Z.LST` and W-prefixed winter variants, map list effects and executable picture bindings. | Semantic sites, foundation and reveal stages, flags, border markers, occupied, idle and active art, doors, smoke, pennants, destruction and military overlays per nation. |
| Workers | `DATA/BOBS/JOBS.BOB`, `CARRIER.BOB`, `BOAT.LST`, `DATA/CBOB/ROM_BOBS.LST`, map list figures, job and carried-item lookup. | All directions, ranks, cargo, profession overlays, mounts, rowers, work, combat, shadows and player shade masks. Check foot position and handoffs. |
| Animation definitions | `DATA/ANIMDAT/ROM_ANIM.DAT`, executable program entry points, `assets/scripts.rs` and `walkers.rs`. Some lengths and opcodes affect the world. | Independently specified authoritative timelines with validated event positions, plus independent visual tracks and sound cues. Validate saved in-progress tasks before migration. |
| Interface | `DATA/IO/IO.{IDX,DAT}`, `DATA/RESOURCE.{IDX,DAT}`, `DATA/MBOB/ROM_ICON.LST`, `GFX/PICS/SETUP*.LBM`, `GFX/PICS/MISSION/`, `WORLD.LBM`, `WORLDMSK.LBM`, panel and icon records. | All startup and campaign screens, cursors, controls, icons, panels, charts, medals, frame and hit-mask assets. Extend `interface/theme.rs` and validate geometry at every reference size. |
| Fonts | Bitmap fonts and glyph metrics decoded from the installed UI archives. | Independent sizes, colors, glyph coverage, advances, clipping, accents and layout tests for each supported language. |
| Sound effects | `DATA/SOUNDDAT/SOUND.LST`, effect metadata in the executable, script cues and mixer routing. | Original effects and semantic cue definitions, separate from gameplay RNG. Preserve muted and unavailable-device behavior. |
| Music | Installed sequence files in `DATA/SOUNDDAT/SNG/`, timbre data in `DRIVERS/SETT_SND.AD` or `SETT_SND.OPL`, optional user-supplied bank and host preferences. | Independently cleared recordings or compositions and timbres with loop, volume and transition policy, or silence. No sequences or instrument data in a visual pack. |
| Gameplay definitions | `assets/rules.rs`, `stock.rs`, `scripts.rs`, `free.rs`, `mission.rs` and native logistics. Installed terrain categories, blocking, start quantities, priorities, travel rates, occupations, species and computer settings. | A separately versioned rules source with stable semantic IDs and independent provenance. Exercise paths, resource balance, reservations, RNG and replay before accepting compatibility. |
| Maps | WLDs in `DATA/MAPS/`, `MAPS3/`, `MAPS4/` and user-selected maps, read by `terrain.rs` and the free-game browser. | Original authored worlds with validated topology, elevations, both faces, objects, deposits, animals, starting positions, ownership, road and harbor flags. Include a redistributable test world. |
| Campaign scripts | `DATA/MISSIONS/MIS_*.RTX`, mission and cast records, maps, chapter texts and the native mission interpreter. | Independent scenario definitions, rosters, goals, events and campaign progression. Keep installed saves bound to the corresponding scenario and world. |
| Localization | `DATA/TXT/ONGAME.*`, `NAMES.*`, `MISS_*.{GER,ENG}`, `DATA/ONLINE/HELP*.*`, `DATA/TXT2/KEYS.*`, `README.TXT`, and the project's small supplementary TOML catalogs. Language may use a second installation. | Independent complete strings, names, diary, help and documents, encoding and font tests. An option label translated in TOML does not replace the game text. |
| Executable-derived metadata | `assets/edition.rs` verifies size, CRC and markers and maps the two supported layouts. Other adapters read data such as UVs, DECOR, jobs, carry poses, building artwork, icon and chart order, world and leader records, sound, stock and AI policy. No program code is run. | Separate presentation catalogs from a validated rules and scenario provider. Give each a synthetic fixture. Remove the edition gate only for a complete independent provider. Never redistribute a normalized executable block. |

## Where pictures and mechanics meet

These are **verified native dependencies**. The [source investigation](ARCHAEOLOGY.md)
records the original evidence. The following boundary is enforced by
the limited set of fields the visual loader is allowed to supply.

* **Ground and occupancy.** The map and `WorldRules` determine terrain
  class, height, road legality, building sites, removable objects,
  harbors, passability and extraction. Grading changes the height used for
  both projection and travel. A PNG cannot supply a category, set a flag,
  create a deposit or move a node. A wide crown does not reserve land.
* **Trees and foresters.** `logistics/fields.rs` schedules tree row y first
  at 2(y+1) and on a 512-tick cycle. Field growth has a separate schedule.
  The forester uses actual target eligibility, the installed plantable
  list, the work duration and seeded gameplay choices. Mature visual
  sampling uses the existing node phase. It never schedules growth.
  `forestry.rs` checks the tree, reserves work and advances the chop
  program. Its four fall events update the object. Completion produces
  the stump and log, releases the claim and assigns a physical haul.
  All eight timber species have independent growth and fall cells.
  The stump has independent art. The forester still uses installed poses.
  Alpha, masks, sheet density, cropped levels, node variation and petals
  are display resources. None enters native fingerprints, saves or replays.
* **Tasks, production and building.** In `assets/scripts.rs`, call,
  return, sound and tree instructions are distinct from timed display
  steps. Script lengths, fall positions and some picture associations
  already participate in rules or save validation. `industry.rs`,
  `fields.rs` and `forestry.rs` use worker, input, task and terrain
  state for consumption, resource decrement, readiness and output.
  Builder and leveler progress, delivered materials and building stage
  drive reveal. A door's drawn offset and the flag used for arrival are
  different data. Changing the hotspot must never shorten a walk.
* **Combat and decisions.** Soldier state, reserves, occupation,
  territory, alliances, target selection, launch, impact and casualty
  resolution live in the campaign and army code. The renderer samples
  trajectories, ranks and poses. It cannot change a target or draw a
  gameplay random number. M016.1 planning and its documented limitations
  remain unchanged.

**Migration hazard.** `PoseStep` includes display identifiers, offsets,
phase and optional felling events. Many of these fields are serialized
into the installed rules identity. Sound is skipped and some later tracks
have separate fixed-length checks. Replacing the decoded program or
recalculating its length from the replacement strip would risk timing
and save compatibility. Schema 1 cannot do either. In M017.4c expose a
read-only task, normalized event position, direction and load to the
art adapter. Resample only the cosmetic pose between authoritative
events. Preserve the existing installation fingerprint for existing
saves. If the underlying rules provider changes, version and migrate it
explicitly.

## Practical exit tests for independence

1. Inventory required roles by biome and nation. Make missing coverage
   visible in development reports. Retain explicit Gold fallback until
   an independent profile declares complete coverage.
2. Run a synthetic map, full worker cycle, industrial district and
   combat without installed artwork, including startup, text and audio.
   Compare tick-stamped commands, worker routes, RNG and serialized
   results against the same rules using a second art provider.
3. Replace the rules, map and mission providers independently, with
   explicit save identities and provenance review. Exercise a clean
   host with no installation or supplemental language directory.
   Fail on any attempted installed-file read. Test the original adapters
   separately with private fixtures. Distribution continues to require
   a license review for every included asset.
