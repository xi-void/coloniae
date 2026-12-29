# Settlers2-RS

A native Rust reimplementation of **The Settlers II Gold Edition** for Linux.

You can build the [GPLv3 engine](LICENSE) and run its default tests without game files.
To play, supply your own [German Gold or English GOG V1.51 installation](#run-with-an-original-installation).

The goal is to preserve the experience of building a settlement, from the shape of the land
to the time a carrier spends walking a road. The engine can change where DOS limits,
timing errors or performance bottlenecks get in the way. We document those decisions in
[Deviations](docs/DEVIATIONS.md).

**[Cozy](docs/M017_1_COZY_PROFILE.md)** is an optional visual style.
Choose **Optionen → Grafikstil** (English **Visual style**) on the Gold menu.
Start the [Cozy launcher](docs/M017_6_COZY_MENU.md) with the first command
below or go straight to Roman I with the second. With no saved language,
Cozy opens in English and Gold follows the installation. Use **Options →
Language** to switch, or **Animated background** to hold the bay still.

```sh
./target/release/settlers2-rs --visual-profile cozy --resolution 1280x720
./target/release/settlers2-rs --visual-profile cozy --campaign 1
```

In the [Cozy browsers](docs/M017_7_COZY_BROWSERS.md), choose a campaign
or type a map name in **Free Play**. Click the preview to enlarge it.
Use **Player Setup → Game rules** for alliances, victory, visibility and
starting order. **Load Game** shows settlement screenshots for new saves.
Existing saves work without a picture.

The [Sakura HUD](docs/M017_5A_SAKURA_HUD.md) frames all three Cozy landscapes.
Use the globe (**L**), ledger (**M**), house (**Space**) and envelope
(**N**) to open the map and main selection, toggle build assistance and
read mail. [Cozy construction](docs/M017_5D_ROADS_AND_HELPERS.md) shows
translucent site helpers. Point at a site to highlight it. Click a flag
and choose a trail or boat to start a route. Chevrons show the height
change and a ring marks an available endpoint. **V** cycles speeds and **P** pauses. The clock shows the rate.
The [Sakura windows](docs/M017_5B_SAKURA_WINDOWS.md) use the existing
controls. Hold the right button on terrain to pan around the flower.
Right-click a window to dismiss it. The ivory hand stays bright while
you press a button in the launcher or in play. The [Cozy stock pictures](docs/M017_5C_COZY_INVENTORY.md)
follow the same order in every depot and the global Stock window.
Look in the upper right of a slot for Stop and the lower right for Export.
The [Cozy window icons](docs/M017_5C_1_WINDOW_ICONS.md) connect the
goods in Merchandise to the current Transport order. In Tools and Military,
the lower-right sign shows which way each button moves the setting.
In a workshop, click the [gears](docs/M017_5D_1_PRODUCTION.md) to stop
or resume production. A red cross in the upper right means production
is stopped. Plain gears mean it is enabled, even at 0% productivity.
In a Roman campaign shipyard, the [boat or sailing ship](docs/M017_5D_2_E_CONTROLS_AND_TYPE.md)
shows the current order. At a military post, a crossed coin means new
deliveries are off. Press **C** for building names and **S** for status.
Cozy uses Nunito Bold for these lines and Eczar for window titles.

Dismiss the opening diary to see the oaks west of the camp and the
wildflowers above it. Look southeast for [Cozy Greenland granite](docs/M017_4B_GRANITE.md).
Both the single and twin peaks give way to low boulders as the stonemason
works. The [small scenery](docs/M017_4B_1_SCENERY.md) includes the
coastal rocks beside the wreck, the pebbles on mountain slopes and
two sizes of animal skeleton. [Cozy Greenland vegetation](docs/M017_4_VEGETATION.md)
uses the pink sakura only for cherry trees. The wind continues during pause.
Pan west for the [Cozy shoreline](docs/M017_3_SHORELINE.md).
The surf keeps moving when you press P to pause. To watch
[Cozy lava](docs/M017_3_LAVA.md), choose **Free Play →
Adventure Land** (karte12) and set **Game rules → Visibility** to **Map revealed**. Pan
northwest from the first start to the basin near (83,66) or the
[downhill currents](docs/M017_3_DOWNHILL.md) near (73,72).
Use Page Up to see the higher-density artwork at 150% and 200%.
The [artist guide](docs/M017_1_COZY_PROFILE.md#authoring-contract)
covers full-color PNGs, alpha, masks and custom resolutions. The launcher
choice lasts until exit. A fresh launch uses `gold`. Both styles use the same
installation and saves. Edit the PNGs in [visuals/cozy](visuals/cozy/profile.toml)
and select Original, then Cozy in the launcher to reload. Use
`--visual-pack DIR` to point Cozy at another copy. This flag alone never
activates a pack.

For [Greenland terrain and developer coverage](docs/M017_2_GREENLAND.md),
add `--asset-coverage` or `--asset-filter terrain`. Shift+F3 toggles
the overlay in play. Shift+F4 advances the category. The [artist
guide](docs/M017_1_COZY_PROFILE.md#coverage-and-inspection) covers
inspection and CSV reports.

**[Camera zoom](docs/M015_6_CAMERA_ZOOM.md)** changes how much of the
settlement you see. Scroll over the landscape to keep a flag or ship under
the pointer. **Page Up** and **Page Down** zoom around the middle of the
screen. **0** returns to 100%. The interface keeps its own size.

**[M015.5](docs/M015_5_INTERFACE.md)** adds English GOG support, corrected
frame ornaments and proportional menus. Choose **Options** on the main menu
or press **F12** in a settlement to change language and interface scale.
See [translation notes](docs/LOCALIZATION.md) and [verification](docs/M015_5_VERIFICATION.md).

**[Catapults](docs/M015_CATAPULTS.md)** operate automatically. Connect a
**Katapult** to the road network for a helper and up to four ammunition
stones. Every occupied foreign military post within twelve hexes can be
chosen, including an ally's. Bombardment leaves treaties intact. The
last defender's death destroys the post and changes territorial influence.

**[Ship construction and seafaring](docs/M013_SEAFARING.md)** are playable
in the Roman campaign. Build a harbor, switch the Werft to ships and
send an expedition from the **Schiffsregister**. Shipping starts
automatically. Click a ship on the water or select **Ladung** in
the register. For a single delivery, choose **Waren verschiffen**,
a loading port, vessel, cargo, destination and unloading policy.
[Manual orders](docs/M013_TRADE_ROUTES.md#one-off-transport)
affect just that ship. To take control on a sea, open **Handelsrouten**
from a ship or the register. Click the harbors in sailing order. Choose a stop,
open **Ladung** and select the receiving harbor and goods. Click **Zur Karte**,
then **Übernehmen** and **Schiff hinzufügen**. The last stop leads back to
the first. See [trade controls and examples](docs/M013_TRADE_ROUTES.md)
for naming, return cargo, full loads and the effect on automatic service.

**[Production supply](docs/M014_CONTINUOUS_SUPPLY.md)** starts automatically.
After unloading, leave the harbor connected by road. A smelter can order
ore from the harbor while coal is on its way from another warehouse.
You can leave **Auslagern** off. Several loads can travel at once.
A one-off voyage supplies only the cargo you unload.

**M013 is in progress.** [The vanilla review](docs/M013_VERIFICATION.md)
covers automatic road upgrades, pack donkeys, animal movement, mill sails,
chimney smoke, campaign resources, reinforcement recovery and ship arrivals.
Keep **Festung** and **Militär** open together to inspect the garrison.
At minimum defensive strength the strongest soldiers leave first. For
an inland fortress, two presses of the fifth minus take the target from
70% to 60% to 50% (six, five, four). Soldiers walk back to a reachable
store. See the [military checks](docs/M013_VERIFICATION.md#military-occupation-and-selection).
Use **M** for [economic reports](#statistics-and-mail), **N** for
[Post](docs/M013_MAIL.md) and **Freies Spiel** for a [custom match against
computer opponents](docs/M013_FREE_PLAY.md). A full campaign playthrough
and several visual comparisons remain open.

**M012 adds [settlement controls, scouts and geologists](docs/M012_PLAYER_INTERACTION.md).**
Click a connected field flag to send specialists. Repeated orders wait
for a busy exit. Ware slots are independent of pedestrian traffic. See the
[warehouse dispatch comparison](docs/M012_DISPATCH_EVIDENCE.md).
Click a workshop to stop
production or a site to cancel construction. **M** opens transport and military
settings. Manage goods, workers and soldier reserves at the HQ. **Export
valuable goods before demolition.** Workers walk back, but stock burns.
See [the verification report](docs/M012_VERIFICATION.md) for what was
exercised in X11, DOSBox and headless scenarios.

**M011 adds [native audio and in-game options](docs/M011_AUDIO.md).**
Press **F12** in a settlement to control music and effects, open the Gold
documents, save, load or end the session. The default FM player uses the
instruments in your installation. OPL3 and FluidSynth are selectable.
See [verification](docs/M011_VERIFICATION.md) for measurements and limits.

**M010 adds the [startup menu](#starting-a-game).** Run the release
without arguments to choose a campaign, start free play, load a native save
or resume the latest game. [Verification](docs/M010_VERIFICATION.md) covers
the menu paths and comparisons with the DOS interface.

**[Gold save and load windows](docs/GOLD_SAVE_INTERFACE.md) now support autosaving at all five playback speeds.**
Resume a settlement at its exact simulation tick, including workers in transit
and unfinished jobs. See [save and load](#save-and-load) for controls and backups.

**[M008 added the remaining 16 building types](docs/M008_VERIFICATION.md).**
A Roman settlement now has 31 construction choices plus the starting HQ.
Grow timber, cut stone, hunt, distribute supplies through several stores and
turn beer and weapons into recruits. Your Gold installation supplies the
artwork, labels, fonts and work animations.

**M009 adds [campaign play](#campaign-play).** The ten Roman missions use
the installed scripts and localized diary. Nine World Campaign maps use the installed
chapter records. Players can survey, contest borders and launch expeditions.
Campaign AI, combat and naval orders are still partial. The direct
`--play` sandbox retains one settlement, open terrain and land-based
harbor trade. Use the main menu to configure opponents.
Use interior occupation to send more soldiers to staffed garrisons. See
[building evidence](docs/M008_BUILDINGS.md) and [known issues](docs/KNOWN_ISSUES.md)
for outstanding limits and the results of the animation corrections.

For graphics, the target is the original German Gold presentation, including its
integer arithmetic and animation timing. For simulation, we preserve gameplay
semantics while improving determinism, reliability and performance.

## What works

- The resizable X11 window supports [seven logical resolutions and fullscreen](#display). The CPU renderer uses `minifb` and `x11rb`.
  It runs on X11 or XWayland without DOSBox or Wine.
- The viewer reads original WLD maps and draws the wrapped hex grid with height,
  textured terrain, shadows, rocks, animated trees, mission scenery and palette cycling.
- The interactive HQ mode adds the original desktop, hand cursors, yellow site
  markers, context buttons, road grades and inventory pages.
- The simulation advances at **8 Hz**. The accumulator retains fractional time and
  overdue ticks. Rendering and animation never draw from the seeded gameplay RNG.
- HQ mode uses the map start, the installed Gold stock records and a local
  territory claim. The entrance, store porter, road carriers and boards use
  original graphics. A flag holds at most eight wares.
- Levelers prepare uneven medium and large sites. Builders use delivered boards and stone.
  Woodcutters fell mature trees and carpenters saw one log into one board.
  Workers and carriers wait when a route, tool, input or free slot is missing.
- The camera crosses map edges. A diagnostic overlay shows FPS, tick count and
  the map node at the center of the window.
- Local queries classify the six incident triangles, slopes, site capacity, flag
  eligibility and forward road steps. They include committed network changes.
- The optional construction mode supports land roads, four-step waterways, undo,
  cancellation, junctions and demolition. Route probes use the recovered Gold
  weights and tie order. Flags use your installation. Cozy replaces the
  road surfaces on Greenland.
- Headless replay fixtures apply commands in tick and sequence order and compare
  outcomes, pending work and the full seeded simulation state.

The [M001 verification report](docs/M001_VERIFICATION.md) covers Debian x86_64 with
Intel HD Graphics 520. The viewer rendered 48 of the 49 maps in the test installation
across all three terrain sets. It rejects the shifted layer in `AKARTE08.WLD` with
a diagnostic. M002 tests competing alignments in memory. Pixel accuracy against
DOS captures remains unverified.

## Build on Debian Linux

Use a current stable Rust toolchain with Cargo. Install the native dependencies
and build from the repository root with the checked-in lockfile.

```sh
sudo apt update
sudo apt install build-essential pkg-config libx11-6 libxcursor1 libsdl2-2.0-0
cargo build --release --locked
```

For optional SoundFont playback install `libfluidsynth3`. Both output and
FluidSynth are loaded dynamically. Development checks can use
`libfluidsynth-dev`, `libsdl2-dev` and `pkg-config --modversion fluidsynth sdl2`.
There is no need to run an external audio player.

The executable is `target/release/settlers2-rs`. Building and running the default
tests require no game files. For the development checks, install rustfmt and
Clippy for your toolchain. With rustup, run `rustup component add rustfmt clippy`.

## Run with an original installation

Supply your own **German Gold Edition V1.51** or **English GOG Gold V1.51**
installation. Either works independently. The loader checks the length,
CRC32 and internal markers of the corresponding `S2.EXE`. It reads
terrain, decoration, starting stock and travel data from that file without executing it. Other builds
need separate verification. Keep the installation outside the repository, with
`S2.EXE`, `DATA/`, `DRIVERS/`, `README.TXT` and `GFX/` together and the original filename case intact.
The engine opens these files read-only. No original files are included here.

```sh
# English GOG, using the installed folder that contains S2.EXE
./target/release/settlers2-rs --data "$HOME/Games/settlers2"

# German Gold
./target/release/settlers2-rs --data "$HOME/Games/siedler2"

# Default search order is S2_DATA, ~/Games/siedler2, then ~/Games/settlers2
./target/release/settlers2-rs

# Inspect DATA/MAPS/MISS200.WLD in the original terrain viewer
./target/release/settlers2-rs --viewer

# Select an installation and a winter map
./target/release/settlers2-rs --data "$HOME/Games/siedler2" --map DATA/MAPS4/KARTE02.WLD

# Inspect the default start without a display
./target/release/settlers2-rs --inspect 33 38
```

`--inspect X Y` wraps signed map coordinates and prints elevation, flags, ground
kinds, stored and computed site values, and all six movement edges. Site capacity
is independent of ownership. A fresh map has no claimed territory.

The engine looks for the installation in this order — `--data DIR`, the `S2_DATA`
environment variable, then `$HOME/Games/siedler2`. A relative `--map` path starts
at the installation root. Absolute paths also work. Use `--help` for a summary.

| Control | Action |
| --- | --- |
| Wheel up / down over terrain | Zoom in / out at the pointer |
| Page Up / Page Down | Zoom in / out at the center. Open documents use these keys for paging. |
| 0 (top row) | Reset the world to 100% |
| Arrow keys | Pan across the landscape. WASD movement is disabled. |
| C / S | Toggle building names / status independently in a running settlement |
| H / B | Go to the HQ / go back to the previous map location |
| L / leftmost panel button | Open or close the Landkarte |
| Left mouse drag | Move the landscape in the viewer, road fixture, delivery and timber demos |
| Home | Return to the first start position, or the map center if unavailable |
| F3 | Toggle the crosshair, FPS, tick count and coordinates |
| Escape | Dismiss a panel or cancel a draft first. From active play, return to the launcher or exit a direct CLI session. |
| Close window | Quit without saving. |

## Landkarte

Press **L** while playing or click the globe at the bottom left of the
panel, including while paused. Click a coast or island to center the view
there. At 100% the four orange arrows follow the camera. Move the pointer
over the chart to see the viewport outline. At other zoom levels the outline
stays visible. It wraps at map edges. Drag the title to move
the window and right-click inside it to close it.

The three red buttons toggle player colors, buildings and roads, in
that order. The magnifier switches between two map sizes. Unexplored
land and sea stay dark with every filter. Follow individual ships in
the **Schiffsregister** under **M**. See the [Roman IV checks](docs/M013_SEAFARING_PRESENTATION.md)
for island navigation and harbor lights.

## Building names and stock management

In a running settlement press **C** for yellow localized building names and
**S** for status. Press either again to hide just that line. Try **C, S,
C, S** in sequence to see names, both, status alone and neither. The
magnifying glass in the action window has a combined **Häusernamen**
button. It hides both lines if either is visible and shows both otherwise.
**Space** toggles the construction aid independently. **P** freezes play
and inhibits the two keyboard toggles. **Ctrl+S** still opens Save.

Look for the order at a construction site, staffing or stopped work,
a percentage at eligible workshops and the soldiers currently inside
military buildings. Operating stores show just their name. Percentages
reflect recent work, so a newly supplied shop can take time to recover.
Red means below 15%, amber 15–49% and green 50% or above.

Open **Hauptquartier**, **Lagerhaus** or a working **Hafen**. The book
changes pages. In the HQ a third page manages reserves. While running,
select **Auslagern** to send stock away or **Einlagerung stoppen** to
refuse new arrivals. Press the item to toggle that policy. Check the
lower export mark and upper refusal mark separately. Both can be active.
Repeat the same press to clear its mark. Each window remembers its own
**Alle selektieren** switch. Successive clicks set then clear the chosen
policy on the current page, even across a mode or page change.

For a training route, leave recruits available near a fortress. Refuse
generals at the HQ and rear stores and mark their free generals for
export. Keep both marks off at the connected front store. Lower the
appropriate occupation row with weak troops preferred, then raise it
again. Watch both stock windows and the garrison as generals travel
and a replacement arrives. Pause blocks fresh policy orders. Turning
export off leaves committed shipments in transit. See the [reproducible
training run](docs/M013_VERIFICATION.md#building-information-and-warehouse-management).

**Exploration and attack.** With **Aufklärung** on, a scout opens the
map permanently. You can still watch activity and click a manned hostile
post or headquarters after the scout leaves. Check the available force in
**Aktionsfenster**, choose a number and rank preference, then click the
crossed swords. Click the same target again to send more soldiers while
the first group marches or fights. Replacements become available when
they reach the post. Range, frontier, garrison strength and routes still apply.
The neighboring lens opens display actions, including **Beobachtungsfenster**.
After capture, click the house for its garrison and connect the new
entrance flag to your own roads for supplies and reinforcements.
See [conquest and combat](docs/M013_CONQUEST.md) for the checks and open questions.

In **Militär**, hover over either end of the last three rows. The open
**Hauptauswahl**, **Gebäude** and **Produktivität** windows show the same
localized description. Occupied posts show the corresponding flag with zero,
one or two bars. The coin stop sign has a separate role. Personnel marked
**Auslagern** now leave individually as the door frees up. See the
[M013 playtest](docs/M013_PLAYTESTING.md) for timings and limitations.

## Language and scale

The first launch follows the selected installation. Use **Options → Language**
or **Optionen → Sprache** to switch live. With both editions side by side
the game also switches original text, help and diaries. For other locations
set `S2_DATA_DE` and `S2_DATA_EN` to the respective roots. With a single
installation, native controls switch and original text stays in the available
language. Save data and map selection stay with the active installation.

**Interface scale** / **Oberflächengröße** cycles through Automatic,
Original size, 75%, 100%, 125% and 150%. Automatic keeps a 480-line interface
at every gameplay resolution. Percentages adjust that scale. Large panels
temporarily reduce magnification to keep all controls reachable. Original size
uses one game pixel per interface pixel. For a wide view with large controls
try `--resolution 1920x1080 --fullscreen` and Automatic.

## Display

Press **Alt+Enter** to switch between a resizable window and borderless
fullscreen. Use the normal desktop controls to maximize. The monitor stays
in its current mode. Game resolution controls how much terrain you see.
Resizing the window scales the entire image, including the hand and menus.

On compatible X11 systems the game sends that finished image to OpenGL
for nearest-neighbor presentation. The game still draws the hand in
software. The optional libraries are `libEGL.so.1` and `libOpenGL.so.0`.
If acceleration is unavailable it scales on the CPU and uses MIT-SHM
or minifb. Set `S2_TIMING=1` to see which path was selected. For comparison
`S2_PRESENT=cpu` skips OpenGL and `S2_PRESENT=gl` also allows a software
GL driver. These process-only diagnostics leave display settings intact.

In fullscreen the game asks OpenGL to synchronize swaps with the display.
The host limits sustained presentation to 60 FPS even when the driver
returns immediately. The simulation keeps its independent 8 Hz clock.
See the [fullscreen measurements](docs/M015_5_FRAME_PACING.md) and the
[management window and worker audit](docs/M015_5_PATHFINDING_AUDIT.md).

```sh
./target/release/settlers2-rs --fullscreen --resolution 854x480 --scaling sharp
./target/release/settlers2-rs --fullscreen --resolution 960x540 --scaling integer
./target/release/settlers2-rs --windowed --resolution 640x480 --play
```

Choose **640x480**, **800x600** or **1024x768** for the classic 4:3 view.
**854x480** keeps the VGA vertical view with 214 more columns.
**960x540** gives exact 2× pixels on a 1920 × 1080 desktop.
**1280x720** and **1920x1080** offer wider views. Title, setup, chapter and
loading artwork retain their original 640 × 480 canvas.

In `~/.config/settlers2-rs/config.toml` (or under `XDG_CONFIG_HOME`),
edit the existing display section. For example, on a 1080p laptop use

```toml
[display]
fullscreen = true
resolution = "854x480"
scaling = "sharp"
camera_zoom = 100  # 25, 50, 75, 100, 150 or 200
ui_scale = "auto"  # also "original", "75%", "100%", "125%", "150%"
language = "en"    # "de" for German, omit to follow the installation
```

**sharp** fits and centers the image using nearest-neighbor sampling.
**integer** uses the largest whole multiplier, falling back to sharp fit
if the window is too small. Both keep the aspect ratio with black margins
as needed. **stretch** explicitly fills the window with possible distortion.
There is no separate aspect switch. The default without settings is
1024 × 768, windowed, sharp. Old numeric modes 0, 1 and 2 still load.
CLI overrides last for the process. Alt+Enter saves the choice unless
started with `--fullscreen` or `--windowed`. Choosing a classic mode in
**Optionen** changes the saved gameplay resolution. See the
[display verification](docs/DISPLAY_VERIFICATION.md) for precise rounding,
input behavior and limits.

## Starting a game

Click the title or press a key. On the main screen, choose one of the
following. **Escape** goes back a page. From the main screen, **Escape**
or **Programm verlassen** exits. Save before leaving a session.

| German control | What to do |
|---|---|
| Römische Kampagne | Choose an unlocked chapter with **Kapitel auswählen**, then **Kapitel spielen**. |
| Welt-Kampagne | Click an available continent, then **Start**. The cross shows the selected region. |
| Freies Spiel | Click the scenario name, choose **Alte**, **Neue** or **Eigene**, select a map and click **Ok**. Cycle the supply level under **Waren im Lager** and click **Spiel starten**. |
| Spiel laden | Click a saved game or select it with the keyboard and press Enter. Right-click the window or press Escape to cancel. |
| Letztes Spiel fortsetzen | Open the newest valid numbered native slot, including autosaves. No automatic save occurs on exit. |
| Optionen | Choose language, interface scale and a saved 4:3 game resolution. The menu stays at 640 × 480. Widescreen is available in the config or on the command line. |

A fresh Roman campaign offers **I · Es geht los** and **II · Erster Kontakt**.
Chapter I is initially selected. To play II, choose **Kapitel auswählen**,
click II and choose **Kapitel spielen**. You can also use **↑** and **↓**
to focus an available entry and **Enter** to confirm. On the chapter list,
**Esc** cancels the choice. Winning II opens III, then each victory
through IX opens the next chapter.

In **Freies Spiel**, enable players with **Im Spiel?**, change **Anführer**
and use **Modus** to select the human seat. Each computer's leader determines
its nation and AI parameters. Choose **Spielziel**, **Aufklärung**,
**Bündnisse**, **Waren im Lager** and **Anfangsposition** before starting.
For a first match on *Der Ring*, leave **Kein Spielziel** while learning
the controls. Three allied computers together can already own three quarters
of the settled land at the first check. See [settings and limits](docs/M013_FREE_PLAY.md).

**Intro** and
**Credits** are disabled. The original viewer remains available through
`--viewer` or `--map FILE` alone. See [the screen guide](docs/M010_STARTUP.md)
for reference details, limits and map validation.

## Options and playback

| Control | Action |
|---|---|
| F12 or M and the bottom button | Open Optionsfenster. The bird controls effects and the music button toggles MIDI. Use the arrows to adjust levels independently. |
| F8 and F9 | Read the installed DOS keyboard guide or README. Scroll with arrows or Page Up and Page Down. |
| F10 and F11 | Open the no-disc CD panel or select one of fourteen MIDI tracks. |
| Shift+F12 | Reload audio preferences from disk during a session. |
| Alt+Q or Spiel beenden | Confirm return to the main menu. Quit the application there. |
| Right-click inside a window or Esc | Dismiss the window. P controls the player pause separately. |

Edit the audio section in `$XDG_CONFIG_HOME/settlers2-rs/config.toml`
(default `~/.config/settlers2-rs/config.toml`). Select `opl2` for the
default Sound Blaster-style playback, `opl3` for stereo FM, `fluidsynth`
for your own external SF2 or `none` for effects only. For example,

```toml
[audio]
midi_backend = "opl3"
music_volume = 85
effects_volume = 65
```

See the [configuration guide](docs/M011_AUDIO.md) for SoundFont setup and
fallbacks. Pass `--silent` to skip device initialization. Play speed and
pause leave musical time unchanged. The installation and external banks
are read-only and remain outside the repository.

## Campaign play

Use either verified installation described above. No mission files, diary
text, sprites or sound samples are included in this repository.

```sh
./target/release/settlers2-rs --campaign 1
./target/release/settlers2-rs --campaign continue
./target/release/settlers2-rs --world-campaign 1
```

A number opens a chapter directly for testing. Roman chapters range from
1 through 10 and World chapters from 1 through 9. `continue` starts the
highest chapter in the recorded progression for that campaign. On a
fresh profile this starts I, even though II is selectable. To resume an
ongoing game use `--load FILE`. Starting a chapter grants no victory.

In chapter 1 the HQ is a tent. Read the diary, press Enter, then build
a woodcutter, quarry and sawmill and connect them by road. As you complete
objectives, more buildings become available. Reach the gate by extending
your borders with staffed military buildings. The gate button ends the
session. Progress lives in the same native state directory as the save
folder, separately for the two campaigns. Existing `roman.progress`
unlocks remain available. The separate `roman.completed` file records
wins from this version onward. Old unlocks alone cannot prove a win.

| Campaign control | Action |
|---|---|
| Enter, Esc, right click or the diary's Continue button | Acknowledge the diary. A separate player pause still requires P. |
| F5 over a connected flag | Request a geologist |
| F7 over a visible hostile post or HQ | Order one eligible soldier to attack |
| Shift+F8 over a completed Roman campaign shipyard | Switch between boats and ships |
| Shift+F9 over a completed harbor | Request a builder, materials and an available ship |
| Shift+F10 over a destination area | Send the first idle expedition toward the closest available compass destination to the selected point |
| Shift+F11 after arrival | Found the port with the ship's builder, four boards and six stones |

The F-key orders are development shortcuts. In ordinary play, use a field
flag, a visible hostile post, the shipyard and harbor, and the ship register
under **M**. See [player controls](docs/M012_PLAYER_INTERACTION.md) for the
available actions and restrictions. Detailed order results appear in developer output. Campaign cues use the native mixer and installed sound archive.
See [evidence and outstanding differences](docs/M009_CAMPAIGN.md) and
[verification](docs/M009_VERIFICATION.md) for what has been tested.

For [Roman campaign shipping](docs/M012_PLAYER_INTERACTION.md#campaign-shipping),
use the boat button in the **Werft**, then the ship in the **Hafengebäude**.
Select a vessel in **Schiffsregister** or click it on the map. After landing,
connect new buildings to the completed harbor. Ships handle ordinary
freight automatically. See [verified scenarios and limits](docs/M013_SEAFARING_VERIFICATION.md).

## Save and load

A successful manual save or autosave clears old save reminders from
**Post** and restarts the interval. Cancelling leaves the reminder in place.

In `--play`, `--hq`, `--economy` or a loaded settlement, **F2** opens
*Spiel speichern?* and **F1** opens Load while running. **Ctrl+S** and
**Ctrl+O** also work while paused. Time keeps passing with a window open
unless you pause with **P**. Let any pending construction input execute
before saving. Viewers and diagnostic demos have no file dialog.

Automatic maritime work uses [v11](docs/NATIVE_SAVES.md#maritime-extension-v11).
Player routes support [v12](docs/NATIVE_SAVES.md#trade-routes-v12) and [v13](docs/NATIVE_SAVES.md#maritime-itineraries-v13).
Manual vessels and queued one-off orders use [v14](docs/NATIVE_SAVES.md#manual-vessels-v14).
Settlement settings, signs and land expeditions use the [v4 save extension](docs/NATIVE_SAVES.md#player-interaction-extension-v4).
Waiting scout and geologist orders use [v5](docs/NATIVE_SAVES.md#pending-specialist-requests-v5).
Traffic or wildlife uses [v6](docs/NATIVE_SAVES.md#traffic-and-wildlife-v6).
Historical productivity samples, a pending page-wide command or cargo
awaiting a destination use [v7](docs/NATIVE_SAVES.md#management-and-productivity-v7).
[Version 8](docs/NATIVE_SAVES.md#statistics-post-and-free-play-v8) adds
the historical charts, Post and configured free games.
[Version 9](docs/NATIVE_SAVES.md#combat-extension-v9) preserves timed
encounters, rival losses and the original architecture of captured posts.
[Version 10](docs/NATIVE_SAVES.md#evacuation-extension-v10) preserves HQ
loss, wandering survivors and fading skeletons. [Version 15](docs/NATIVE_SAVES.md#waterway-service-v15)
preserves boatman assignments and returns. [Version 16](docs/NATIVE_SAVES.md#siege-v16)
preserves active siege cycles. [Version 17](docs/NATIVE_SAVES.md#surveys-v17)
keeps computer surveys and remembered discoveries.
[Version 18](docs/NATIVE_SAVES.md#military-academy-v18) preserves
academy games and computer management orders. This build reads v1–v18. Keep an older backup to play again on an earlier build.

**Clicking and releasing on a row saves or loads immediately.** There is
no second confirmation. Save offers ten manual rows. The number in a
description counts writes across the slots. The title and elapsed hours
and minutes come from the map and game clock. Empty load rows are inactive.
Use **1–9** or **0** for rows 1–10, or **↑/↓** to select a row and
**Enter** to activate it. To close, use *Abbruch!*, right-click inside the
window, the top left button, **Esc** or **Alt+W**.

Under *Automatisches Speichern*, choose **Aus**, **15**, **30**, **60**
or **120** simulated minutes. Selection takes effect immediately, even
if you close with *Abbruch!*. A new game starts with autosave off. Picking
an interval, saving or loading restarts the countdown. Pause stops it.
The eleventh **Load** row opens the most recent `autosave.s2rs`. Turning
autosave off leaves that file intact. Exiting never triggers a save.

The private directory is `$XDG_STATE_HOME/settlers2-rs/saves/` or
`$HOME/.local/state/settlers2-rs/saves/` if the XDG path is unset or
relative. Keep it outside the game installation. The manual files are
`slot-1.s2rs` through `slot-10.s2rs`. When replacing a valid manual save,
the game keeps one recovery copy, for example `slot-1.previous.s2rs`.
Use `--load` to open a recovery copy. Back up the optional `.s2rs.info`
file alongside a save to retain the write number and interval. A lone
`.s2rs` still loads with autosaving off. Use trusted copies with the same
game data and a compatible engine version.

```sh
# Open a backup directly. A relative --load path starts at the working directory.
./target/release/settlers2-rs --load /path/to/backup.s2rs

# Supply an external or moved map if the saved map name cannot be resolved.
./target/release/settlers2-rs --load /path/to/backup.s2rs --map /path/to/map.WLD
```

**F1** or **Ctrl+O** can load another installed map, campaign chapter or
free game in place. The target map and save must pass startup validation.
If loading fails, dismiss the file window to continue the original game.
A successful load replaces the current settlement, so save unsaved progress first.
A rejected load leaves play intact. Check the terminal for details, verify the
installation and try an intact backup. See [native save formats](docs/NATIVE_SAVES.md).
DOS saves use a different format and remain untouched.

### Simulation speed

While running, press **V** once per change to cycle **1× → 2× → 4× → 8× → 16× → 1×**.
The desktop and title show the current rate. **P** pauses and resumes. Menus,
saving and in-game loading keep the selected speed and pause state. A new
process starts at 1×. **Tab** remains a diagnostic toggle between 16× and 1×.
**F6** still starts a waterway.

Every logical tick represents 125 ms. At 16× the target is 128 ticks per real
second. If playback falls behind, the title and terminal report completed ticks
per second and pending ticks. Run with `S2_TIMING=1` for periodic measurements.

## Play the economy on AKARTE07

```sh
# Start with a planned network. You can continue playing and change settings.
./target/release/settlers2-rs --economy

# Start on the same map with just the HQ and its entrance.
./target/release/settlers2-rs --play --map DATA/MAPS3/AKARTE07.WLD
```

The plan places 12 sites on 13 roads at tick one using ordinary player
commands. It raises the pig farm's grain priority twice, from 30 to 50.
This lets it compete with the mill. A fresh `--play` game uses Gold defaults.
Both starts use normal stock. No workers, buildings or products are granted.
Use **V** to cycle speeds. Watch **BUILT**, **FOOD**, **MINED**,
**IRON**, **TOOLS** and **STORED** in the window title. STORED counts tools
carried into storage. Click a site to see its [construction order](docs/M012_CONSTRUCTION_WINDOWS.md).
Watch the site itself for deliveries and progress. When the order closes,
click the completed workplace for staffing, productivity and current inputs. Initial HQ reserves can feed the first batches.

| Supply | What to build |
| --- | --- |
| Bread | Place two farms with free fertile land, a mill, a well over groundwater and a bakery. One flour and one water make one bread. |
| Ham and fish | A pig farm consumes grain and water. The slaughterhouse processes its pork. A fishery needs a reachable shore and fish. |
| Minerals | Build on mine sites near a matching deposit. On the planned map the iron and coal mines are at (8, 56) and (6, 54). Each extraction consumes one fish, bread or ham. Granite gives stone. The mint uses gold and coal. |
| Tools | A smelter consumes iron ore and coal. The metalworks consumes iron and a board. Each batch produces one tool. Replenish timber with a woodcutter and sawmill. |

The plan includes a sawmill using HQ logs. Its coal and iron ore are finite.
The two farms, mill, bakery, well, pig farm and slaughterhouse can continue
after the mines run out. Connect every entrance by land. The plan leaves
additional construction to the player. To check for coal and groundwater
send geologists from connected flags near (6, 55) and (16, 52).
Open a mine and confirm demolition to retire it.

### Expanding a settlement

Use `--play` for a fresh start. Click a yellow site marker, choose a size
and select the building in **Aktionsfenster**. Link the southeast entrance
to the road network. A grey choice can reflect local terrain, a missing
harbor marker or proximity to a military site.

- Place **Förster** near open ground and **Holzfäller** nearby. Leave room
  for saplings to mature. **Steinbruch** needs surface rocks and **Jäger**
  needs game. A mature forest can replenish wildlife.
- **Lagerhaus** accepts local output and can send its own workers and supplies.
  **Hafen** requires a designated harbor site. Click either store and use the book.
- Send grain and water to **Brauerei** for beer or **Eselzucht** for donkeys.
  A staffed land road improves automatically after 100 qualifying uses net
  of decay. The road surface and ordinary flags change first. A reachable
  depot with a free exit and a donkey in stock can then dispatch it to help
  the human carrier. Keep an eye on flag capacity and actual traffic.
  A full flag alone will never trigger an upgrade.
  **Waffenschmiede** uses iron and coal, alternating shields and swords.
  A helper, a beer and both weapons must meet in the same store for recruitment.
  **Münzprägerei** supplies coins for soldiers. **Werft** turns boards into boats.
- Place a barracks or larger garrison beyond the four-ring exclusion zone.
  A soldier must arrive to claim nearby neutral ground. **Aussichtsturm**
  needs a scout. The sandbox already displays the map. **Katapult** can
  stock ammunition and waits while there is no target.

### Military Academy

The **Militärakademie** is an intentional addition to German Gold. All
nations can build it from the large house tab once both the mint and
fortress are permitted. It costs four boards and five stones. Join its
southeast flag to a warehouse by land. Keep coins and soldiers below
general available there. Warehouses still recruit from helpers, beer,
swords and shields. Use **−** and **+** beneath the three rows of
soldiers to adjust the target from zero to twelve. It starts at twelve.
Soldiers on the way count toward that target. The portraits show only
soldiers inside. Lowering the target sends surplus soldiers home. Set it
to zero to release the whole class. The ordinary production switch
pauses training while retaining the class. Each coin promotes at most
one soldier of each rank. Graduates walk back to a warehouse.
An academy neither claims territory nor guards its surroundings.

### Inspect several buildings at once

Click a building and drag its title bar to one side. Open **Hauptauswahl**
with **M** or the second toolbar button. Choose **Militär** and drag it
to the other side. Press **M** to close the selector. The fortress window
continues to show the soldiers actually present as orders take effect.

Click an exposed part of a window to bring it forward. The top-right
button rolls up just that window. Clicking the same building again restores
a rolled-up inspection. Right-click a window to close it or use **Escape**
to dismiss the front window. Saving leaves the desktop in place. Loading
starts with a fresh desktop. See [the M013 checks](docs/M013_VERIFICATION.md#concurrent-windows).

### Statistics and mail

Open **Hauptauswahl** with **M** or the second toolbar button. Each
report opens independently. Drag the title to compare reports side by
side. Right-click a window to close it. **C** and **S** still control
the map overlays.

| Position | Report and controls |
| --- | --- |
| Middle row, first | **Statistik** compares players. Choose one of eight metrics and a time span. |
| Middle row, second | **Warenproduktion** plots production. Toggle any combination of the 14 groups. The bin clears the selection. |
| Middle row, third | **Gebäude** shows finished buildings and construction sites per kind. Hover over the icons for names. |
| Middle row, fourth | **Inventur** shows total goods. Use the book for the personnel page and again to return. |
| Bottom row, first | **Produktivität** compares the current rates of the 20 Gold production categories. |

Graphs cover **15 min, 1 h, 4 h or 16 h** of simulated time, newest on
the right. Sampling continues while all windows are closed. A new game
needs 179 ticks for the first point on the shortest scale. See
[what the charts count](docs/M013_HISTORY.md).

Press **N**, keypad **4** or the fourth toolbar button for **Post**.
Use the five filters and arrows, keypad **−/+** to step, **G** or
**Enter** to visit the event, **B** to return and **Delete** to discard
the selected letter. Find depletion reports in the last filter. A save
reminder offers the original button to open Save. See [Post and event
conditions](docs/M013_MAIL.md).

### Distribution and tools

Press **M** or click the second bottom button. Choose the
top-left **Verteilung** icon or top-right **Werkzeuge** icon. **F4** also
toggles distribution. Click the six category pictures to view food, grain,
iron, coal, boards or water. Use **−** and **+** to adjust one setting by ten
on release. The bars display the values. They do not accept dragging.
The arrows at bottom right restore the current category or all tool weights.
The **i** button opens the installed help. Drag the title to move a window, roll it
up at top right, or close it at top left, with right click or with **Escape**.

Food priorities apply to all three meals. Delivery also depends on local
stock and travel cost. Tool weights are relative. Set them all to zero to
hold production until you enable a tool. The distribution settings include
the new workplaces. Economic reports use the same stack of windows.

Keep the original `DATA/TXT`, `DATA/TXT2` and `DATA/ONLINE` directories
intact, including the `.GER` files for German or `.ENG` files for English.
See [localization](docs/LOCALIZATION.md) for the available bitmap characters
and how to use two installations.

## Build with the mouse

```sh
./target/release/settlers2-rs --play
```

`--hq` opens the same desktop. **Space** or the third bottom button toggles
**Bauhilfe**. The fourth button opens Post. The first button opens the Landkarte.
**V** cycles the [five speeds](#simulation-speed). The clock symbol shows
accelerated playback. **P** pauses or resumes. **F3** toggles the crosshair and diagnostics.

- **Right-click inside a window** to dismiss it. On terrain, hold the right
  button and move the mouse to scroll. The hand stays at the starting point.
  Drag a window by its title. The upper right button folds or restores it.
- Left-click a yellow marker to open **Aktionsfenster**. Its tabs show what
  the terrain permits. Choose a size, then a building. The five-column grid
  follows German Gold order. Grey pictures show unavailable actions. Hover
  over an icon for its localized name. Release on the same icon to confirm.
- On a flag-only site, the hand moves onto **Fahne setzen**. On a building
  site it moves onto the first size tab. Select the flag tab to place a
  flag there. At a valid road tip the hand targets the flag again. Release
  the opening click before clicking the action. Closing restores the pointer.
  If X11 or XWayland restricts motion, target buttons manually. Scrolling
  can be limited to the window when the server refuses capture.
- Click a store or the HQ to inspect stock. The book switches between
  wares and workers, then HQ reserves. Select export or admission stop and
  click a stock cell to change that policy.
  Click a building for the construction order or its workplace panel. **i**
  opens installed help. The arrow goes to the entrance. Help describes the
  full DOS game. The construction order shows the finished design. Watch
  the site on the map for material stacks and construction progress.
  The production switch stops new work. The burning house asks
  for confirmation before cancellation or demolition. The entrance remains.
  A completed building burns and leaves ashes before rebuilding is possible.
  Cancelling unfinished work clears the site immediately. A small stop
  sign identifies paused production or disabled military coin delivery.
- Click a friendly flag, choose **Straße bauen**, then click another
  friendly flag. The shortest legal connection is built in one tick.
  Click free terrain to extend the preview through a waypoint, or click
  a splittable road to finish at a new junction. Gold searches up to
  **19 steps per click**. Use waypoints for a longer detour. A waterway
  allows four steps in total. A failed search leaves the draft intact.
- At a coastal flag, choose the waterway action and connect the other
  shore. An available helper carries one **Boot** from an accessible
  **Hauptquartier**, **Lagerhaus** or **Hafen**. If either is missing,
  the order waits. Set a **Werft** to boats if more are needed.
  Older saves pick up these orders automatically. Once the boatman
  arrives, goods can cross in either direction. Workers still need a
  walking route or separate ship transport. An idle boat waits near
  the middle. An isolated end flag generates no demand by itself.
- **Click the starting flag again to cancel the whole draft**, even before
  the first step. This also works after a waypoint. The flag stays in place.
  See the [German Gold comparison](docs/M009_VERIFICATION.md#starting-flag-cancellation)
  for the two short-draft differences.
- For manual control, click adjacent direction markers. Green, yellow and
  red indicate the grade. A back arrow on any other node undoes one step.
  Click a non-origin tip for the flag or cancel button. Escape with the
  menu closed and X also cancel. While paused, the preview clears immediately
  and the cancellation waits for **P** to resume.
- Select the road-removal page, then click its action. At a removable flag
  use the removal icon in the road actions. The release submits the removal
  directly. Occupied flags, cargo destinations and entrances remain protected.
- With **F3** on, **Shift+B** requests a board from HQ at the crosshair. This requires
  stock and a connected freight route. **F6** is the diagnostic waterway shortcut.

On the default MISS200 view, start at the HQ flag (33, 39). Build two steps
southwest and finish at (32, 41). Place **Holzfäller** one step northwest of
that flag at (32, 40). From (32, 41) build three steps east and finish at
(35, 41). Select **Sägewerk** at (35, 40). Watch the HQ stock change as
the buildings receive supplies and the first cut tree reaches the mill.

Keep the matching `DATA/RESOURCE` and `DATA/IO/IO` IDX/DAT pairs and
`DATA/MBOB/ROM_ICON.LST` for the desktop. All graphical modes read
`DATA/MIS0BOBS.LST` through `DATA/MIS4BOBS.LST` for mission decorations.

## Build the timber chain

```sh
./target/release/settlers2-rs --timber
```

Press **Enter** to start, **Tab** to toggle 16× playback, **Space** to pause
or resume and **Escape** to exit. Leave the two roads intact for the reference
run. The first board made from a newly felled tree reaches HQ at tick 3,360
(seven simulated minutes, about 26 seconds at 16×). Look for **NEW BOARD IN HQ**
and **41** boards. HQ starts with 44 and construction uses four. Production
continues while materials are available. Playback speed changes how much host
time is fed to the 8 Hz clock. It never skips work.

To build by hand, start `./target/release/settlers2-rs --hq` on the default
map. Enable diagnostics with **F3**. **Shift+C** places a woodcutter's hut and **Shift+M** places a sawmill at the
crosshair. Both use a flag one node southeast. A successful placement centers
that flag. From **Home**, tap **R 3 3 F 5 Shift+C**, then **R 1 1 1 F 5 Shift+M**.
These keys lay two land roads and attach the workplaces just northwest of
their endpoints. Manual timing can change the delivery tick. Use the road
controls below to disconnect and restore the chain.

## Follow a board from the HQ

```sh
./target/release/settlers2-rs --delivery
```

Press **Enter** to start. **Space** pauses or resumes. Leave the two
roads intact for the reference run. **Home** centers the entrance flag.
The status line and terminal report stock, working carriers and arrivals.

On MISS200 the HQ starts at (33, 38). Two helpers leave the 52 in stock.
A separate porter takes one of 44 boards through the door. Watch the board
move from the entrance at (33, 39) to (34, 41), then to (35, 43).
At tick 253 (31.625 simulation seconds), look for **1 ARRIVED** and **43 BOARDS**.
The board remains in a real slot on the last flag. This earlier demo deliberately
ends at a flag without a receiving building. Automatic recruitment at tick
238 accounts for the change from 50 to 45 helpers in stock.

For manual construction, run `./target/release/settlers2-rs --hq` and tap
**F3 R 2 2 F R 2 2 F Shift+B** at the entrance. The road controls below also work here.
**Shift+B** with diagnostics enabled requests one board for the selected connected land flag. Manual input
timing changes the arrival tick. Try removing a road at an interior node
during transit. A stranded carrier keeps the board until a legal path is
restored. The HQ gate and flags holding or expecting cargo are protected.

All HQ modes use normal unlimited-game stock on the chosen landscape.
Keep the Roman lists, `DATA/BOBS/JOBS.BOB`, `DATA/BOBS/CARRIER.BOB`,
`DATA/CBOB/ROM_BOBS.LST` and `DATA/ANIMDAT/ROM_ANIM.DAT` in the installation.
Even headless settlement runs use the work scripts. Save from the interactive desktop to keep a settlement.

## Try a road on MISS200

```sh
./target/release/settlers2-rs --roads
```

The original maps start unclaimed. This explicit test mode assigns unclaimed
nodes to Roman player zero in memory. All edits disappear on exit. The ordinary
viewer and `--inspect` keep original ownership. Construction also requires
`DATA/MBOB/ROM_Z.LST` or, for winter, `DATA/MBOB/WROM_Z.LST`.

At the starting crosshair (33, 38), tap **F R 1 1 1 1 F** to build east.
Then **4 4 F** splits the road at (35, 38). Press **Home T 1 1 1 1 T** to
query the whole walk. The title and terminal should show cost 4 with the next
hop at (35, 38). Repeat with G for a ware cost of 24. These are routing weights.
The isolated `--roads` fixture has no settlement.

| Key | Action in `--roads` |
| --- | --- |
| 1 through 6 | Move one node E, SE, SW, W, NW or NE. During construction, extend from the draft tip. |
| F | Place a flag, split an eligible road or finish a draft with a new flag. Leave at least one node between flags. |
| R or F6 | Start a land road or waterway at the selected flag. A waterway requires a swimmable edge. |
| Backspace or reverse direction | Undo the last step. Reaching a friendly flag or a legal junction completes the road automatically. |
| X | Cancel the draft or clear a route selection when idle. |
| Delete | Remove a segment at an interior node or a flag and all its incident roads. |
| T or G | Select a start flag, then press T at the destination for walking or G for wares. Searches stop above cost 250. |

## Verify

See the [Cozy window baseline checks](docs/M017_5E_BASELINES.md),
[building controls and typography checks](docs/M017_5D_2_E_CONTROLS_AND_TYPE.md),
[production control comparisons](docs/M017_5D_1_PRODUCTION.md),
[roads and construction checks](docs/M017_5D_ROADS_AND_HELPERS.md),
[window icon comparisons](docs/M017_5C_1_WINDOW_ICONS.md),
[inventory and cursor checks](docs/M017_5C_COZY_INVENTORY.md),
[Cozy browser checks](docs/M017_7_COZY_BROWSERS.md), [Cozy launcher checks](docs/M017_6_COZY_MENU.md),
[campaign object and wildlife audit](docs/M017_4B_2_CAMPAIGN.md),
[small scenery gallery and catapult replay](docs/M017_4B_1_SCENERY.md),
[granite comparisons and quarry runs](docs/M017_4B_GRANITE.md),
[vegetation review](docs/M017_4_VEGETATION.md), [Greenland checks](docs/M017_2_GREENLAND.md) and
[M017.1 verification](docs/M017_1_VERIFICATION.md) for private
side-by-side captures, paired 100,000-tick continuations, physical
rendering measurements and the [artist workflow](docs/M017_1_COZY_PROFILE.md).
The default renderer requires no visual pack. With the installation set
as below, run the focused profile checks using
`cargo test --release --locked --lib visual_ -- --include-ignored --nocapture`.

For the test-only AI tournament, offline graphical observer, CSV definitions
and checkpoint comparisons, see [M016.1 benchmarks](docs/M016_1_AI_BENCHMARKS.md).
The [investigation](docs/M016_1_AI_COMPARISON.md) links all four audits.
The [campaign CPU barrier checks](docs/CAMPAIGN_BARRIERS.md) compare
Roman X placement and continuation against the pre-correction build.
[M016.2 verification](docs/M016_2_VERIFICATION.md) follows the first
quarry's stone through delivery and compares construction with M016.1.
[M016.3 verification](docs/M016_3_VERIFICATION.md) traces the seven stalled
settlements, compares staffed freight corridors and checks recovery after a cut.

[M016.4 verification](docs/M016_4_VERIFICATION.md) compares matched
shortages, tool and input deliveries, additional factory capacity and
sustained food and board production.
[M016.5 verification](docs/M016_5_VERIFICATION.md) traces geologists,
reported minerals, mine construction, deliveries and replacement after depletion.
[M016.6 verification](docs/M016_6_VERIFICATION.md) compares recruitment,
promotion and defense. Run `python3 tools/ai_military.py DIR` on a complete
new tournament directory for cumulative and interval measurements.

Run the standard checks and the headless clock benchmark from the repository root.

```sh
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo run --release --locked --example baseline
cargo run --release --locked --example routing
```

See [M015.6 verification](docs/M015_6_VERIFICATION.md) for the six camera scales,
pixel controls and physical frame measurements, and [M015.5 verification](docs/M015_5_VERIFICATION.md)
for the bilingual checks.
The historical installation tests expect the German map collection described in the
[M001 report](docs/M001_VERIFICATION.md). These tests and the viewport benchmark
also run without a display. The viewport example includes a fully visible
256 × 256 sheet with the Landkarte closed and open.

```sh
export S2_DATA="$HOME/Games/siedler2"
# Optional, for the FluidSynth regression with your own external bank
export S2_SOUNDFONT="$HOME/.config/dosbox/soundfonts/SC-55.sf2"
# Optional private Roman II tests read isolated copies outside the repository.
# S2_SOLDIER_SAVE uses tick 24570 and S2_DISPATCH_SAVE uses tick 49396.
# S2_DEFEAT_SAVE uses tick 53567, payload CRC32 89e39c5e.
# For Roman III, S2_OCCUPATION_SAVE uses a private copy at tick 8201, CRC32 45e6de2e.
# S2_STRANDED_SAVE optionally points to a private Roman III copy at tick 63124, CRC32 3eec356a.
# S2_SEAFARING_SAVE optionally points to a private Roman IV copy at tick 6733, CRC32 b4776bde.
# Optional S2_TRADE_SAVE takes a developed private four-port Roman IV continuation.
# S2_ARCHIPELAGO_SAVE takes the v12 five-port continuation at tick 316004.
# S2_DIRECT_SAVE takes the private three-service Roman IV v13 copy at tick 316234.
# S2_WATER_SAVE takes an independent Roman IV v14 copy at tick 83561, CRC32 a9933438.
# cargo test --release --locked --lib roman_iv_waterway_trace -- --ignored --nocapture
# S2_INPUT_SAVE takes an isolated Roman IV v14 copy at tick 69972, CRC32 ab58276d.
# S2_INPUT_TICKS=100000 S2_INPUT_TRACE=1 cargo test --release --locked --lib roman_iv_input_trace -- --ignored --nocapture
# S2_SIEGE_SAVE takes an independent Roman IV v15 copy at tick 112386, CRC32 8c2b15dd.
# cargo test --release --locked --lib roman_iv_siege_trace -- --ignored --nocapture
# S2_EXPEDITION_SAVE and S2_SERVICE_SAVE exercise the Roman IV map at ticks 21629 and 36363.
cargo test --release --locked -- --include-ignored --nocapture
S2_MARITIME_SOAK=1 cargo test --release --locked --lib sustained_iron_ore_route -- --nocapture
S2_MARITIME_SOAK=1 cargo test --release --locked --lib inland_orders_cross -- --nocapture
# For a private copy with operating services, set S2_MARITIME_SAVE.
# S2_MARITIME_TICKS=100000 cargo run --release --locked --example maritime
S2_MARITIME_SOAK=1 cargo test --release --locked --lib trade::cycles -- --nocapture
cargo run --release --locked --example replay
cargo run --release --locked --example viewport
cargo run --release --locked --example delivery
cargo run --release --locked --example timber
cargo run --release --locked --example economy
cargo test --release --locked --lib clustered_cancellation_and_demand -- --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib congestion_soak -- --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib repeated_freight_cuts -- --ignored --nocapture
S2_LARGE_SOAK=1 cargo test --release --locked --lib linked_mills -- --ignored --nocapture
cargo run --release --locked --example campaign
S2_FREE_TICKS=100000 cargo test --release --locked --lib free_settlements_resume_and_develop -- --ignored --nocapture
S2_SESSION=2 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign
```

The separate [M013 display benchmark](docs/M013_PERFORMANCE.md) opens a
fullscreen X11 client. Set the installation variables above and use a
1920 × 1080 desktop to reproduce the 854 × 480 sharp comparison. Without
`S2_DISPATCH_SAVE` the combat case is skipped. Omit `S2_CASES` to run
all available cases. The normal installation checks open no window.
For the [M015 siege benchmark](docs/M015_VERIFICATION.md), set
`S2_CASES=siege` and `S2_SIEGE_SAVE` to an independent copy of save 34.
Each rate starts at the same first airborne stone.
For [scrolling and conquest traces](docs/M013_SPIKES.md), select speeds
with `S2_RATES=1,8` and set `S2_TRACE_FRAMES=1` to print per-frame
timings and simulation ticks after each sample. Set `S2_PAN_SAVE` to a
copy of a native campaign save for `campaign-pan` and `minimap-pan`.
Both start at the home headquarters and pan seven pixels per frame.
The second opens the Landkarte before measuring. For the individual
ship, set `S2_PAN_SAVE` and `S2_DOCK_SAVE` to the same copy with an idle
manual ship in port. Use `S2_CASES=campaign-pan,ship-pan,load-pan,course-pan`
to compare [manual freight windows](docs/M014_MANUAL_VERIFICATION.md).
The [first warehouse trace](docs/M014_REPLENISHMENT.md) and
[continuous supply comparison](docs/M014_CONTINUOUS_SUPPLY.md) use the
same Roman IV save. The second report includes the five-speed X11 runs,
per-material reservation times, production and a separate matching profile.

```sh
S2_FRAMES=120 S2_CASES=fresh,medium,pan cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
S2_GL_VERIFY=1 S2_TIMING=1 cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
```

The [M015.6 rendering profile](docs/M015_6_RENDERING_PROFILE.md) covers
all six scales, the two rapid zoom sequences and the 1,049-worker
overview. Run `S2_RENDER_PROFILE=1 cargo test --release --locked --lib
rendering_profile -- --ignored --nocapture` for the fixed-tick breakdown.

The [M013 dispatch report](docs/M013_DISPATCH.md) gives the two opening
command streams, the military tests and the interpretation of their timings.
Run `cargo test --locked --lib continuous_construction -- --nocapture`
to repeat the opening comparison without a local installation.

The [M014 measurements](docs/M014_VERIFICATION.md) include pre-staffed
two-step roads, competing suppliers and sub-tick movement. Set `S2_DATA`
as above. The motion example samples synthetic display schedules and optionally
uses the occupation, expedition and service copies listed above. The
[frame cost comparison](docs/M014_FRAME_COSTS.md) replays the medium
economy with eight display samples per tick. With `S2_DISPATCH_SAVE`
set, the same driver measures the three Roman II captures instead. Only
the last command opens a fullscreen X11 window. Repeat with
`S2_BENCH_SIZE=800x600` and `S2_BENCH_SIZE=1920x1080` for the other
benchmark surfaces. Full HD is a benchmark fixture.

The [M014 pacing investigation](docs/M014_PACING.md) uses
`S2_TRACE_CPU=1` alongside `S2_TRACE_FRAMES=1` for per-stage thread
time and individual simulation ticks. The optional `service_ticks`
check replays 800 ticks headlessly from the Roman IV service copy.
The GL readback test above covers RGB, indexed pixels and palette rotation.

```sh
cargo run --release --locked --example motion
S2_TRIALS=9 cargo run --release --locked --example frame_cost
S2_LARGE_SOAK=1 cargo run --release --locked --example economy
S2_PROFILE=1 cargo test --release --locked --lib scale::movement -- --ignored --nocapture
S2_BENCH_SIZE=854x480 S2_CASES=medium S2_RATES=1,2,4,8,16 S2_FRAMES=120 cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
```

## Roadmap

| Milestone | Scope |
| --- | --- |
| M001 · complete | Native viewer, original terrain data and deterministic clock |
| M002 · complete | Terrain and placement queries across map seams, deterministic replay fixtures |
| M003 · complete | Flags, physical land and water roads, edits and deterministic routing |
| M004 · complete | Roman HQ, helper recruitment, first physical board relay and finite flag queues |
| M005 · complete | Site leveling, construction, woodcutting, milling and delivery of new boards to HQ |
| M006 · complete | Classic mouse construction, HQ inventory, Bauhilfe and mission decorations |
| M007 · complete | Playable economy with distribution priorities, food, mines and tools |
| M008 · complete | Remaining 16 buildings, local depots and single-settlement garrisons |
| [Native saves · complete](docs/GOLD_SAVE_INTERFACE.md) | Ten manual slots, timed autosave, deterministic continuation and five playback speeds |
| [M009 · campaign build](docs/M009_VERIFICATION.md) | Contested territory, garrisons, combat, ships, AI and mission events with fixture-based progression |
| [M009 follow-up · verified](docs/M009_VERIFICATION.md#automatic-road-construction) | Automatic roads, manual directions, waypoints and starting-flag cancellation |
| [M010 · verified](docs/M010_VERIFICATION.md) | German title, main menu, free play, both campaigns, native load and resume, display size and return to menu |
| [M011 · native build](docs/M011_VERIFICATION.md) | Options, German documentation, FM and SoundFont synthesis, native effects and configuration |
| [M012 · native build](docs/M012_VERIFICATION.md) | Player controls, demolition, physical recovery, expeditions and management |
| [Display · verified](docs/DISPLAY_VERIFICATION.md) | Six logical game resolutions, resizable windows and fullscreen with shared pointer mapping |
| [M013 · in progress](docs/M013_VERIFICATION.md) | Automatic road upgrades, donkey service, wildlife, reports, mail and configurable single-player games. Campaign acceptance remains open |
| [Seafaring · in progress](docs/M013_SEAFARING.md) | Physical shipyards, expeditions, automatic freight, [player-defined routes](docs/M013_TRADE_ROUTES.md), [Landkarte and harbor lights](docs/M013_SEAFARING_PRESENTATION.md) |
| [M014](docs/M014_VERIFICATION.md) | Pathfinding, movement, [maritime management and cross-map loading](docs/M014_MARITIME_VERIFICATION.md) |
| [M015](docs/M015_VERIFICATION.md) | Catapults, siege warfare and territorial consequences |
| [M015.5 · interface](docs/M015_5_VERIFICATION.md) | Proportional desktop, Gold theme, German and English |
| [M015.6](docs/M015_6_VERIFICATION.md) | Independent camera zoom and indexed rendering |
| [M016.1 · complete](docs/M016_1_VERIFICATION.md) | AI investigation and baseline |
| [M016.2](docs/M016_2_VERIFICATION.md) | Resource-aware construction and territorial expansion |
| [M016.3](docs/M016_3_VERIFICATION.md) | Road access, repair, flag spacing and parallel freight routes |
| [M016.4](docs/M016_4_VERIFICATION.md) | Production bottlenecks, tool supply and capacity planning |
| [M016.5](docs/M016_5_VERIFICATION.md) | Computer surveys, extraction and replacement mines |
| [M016.6](docs/M016_6_VERIFICATION.md) | Military Academy, recruiting supplies and frontier reinforcement |
| [M017.1](docs/M017_1_VERIFICATION.md) | [Visual profiles](docs/M017_1_VISUAL_ARCHITECTURE.md) and opt-in Cozy artwork |
| [M017.2](docs/M017_2_GREENLAND.md) | Greenland land materials, matched captures and asset inventory |
| [M017.3 · shoreline](docs/M017_3_SHORELINE.md) | Rounded Greenland coasts and ambient surf in Cozy |
| [M017.3 · lava](docs/M017_3_LAVA.md) | Cozy Greenland downhill currents, basalt ledges and [matched rendering times](docs/M017_3_LAVA_PERFORMANCE.md) |
| [M017.4](docs/M017_4_VEGETATION.md) | Cozy Greenland vegetation, harvest stages and coverage |
| [M017.4b–M017.5](docs/MILESTONES.md#visual-overhaul) | Remaining environment, buildings, workers and national interface themes |
| [M017.5a](docs/M017_5A_SAKURA_HUD.md) | Cozy Sakura frame, toolbar, clock and standard pointer |
| [M017.5b](docs/M017_5B_SAKURA_WINDOWS.md) | Cozy in-game windows, Post actions and map scrolling |
| [M017.5c](docs/M017_5C_COZY_INVENTORY.md) | Cozy stock, launcher glove and centered building illustrations |
| [M017.5c.1](docs/M017_5C_1_WINDOW_ICONS.md) | Cozy actions, priority controls and statistical charts |
| [M017.5d.1](docs/M017_5D_1_PRODUCTION.md) | Production gears and stop badge |
| [M017.5d.2 and M017.5e](docs/M017_5D_2_E_CONTROLS_AND_TYPE.md) | Cozy shipyard and coin controls, Nunito Bold labels and quantities |
| [M017.6](docs/M017_6_COZY_MENU.md) | Cozy main menu, scene format, Gold comparison and X270 measurements |
| [M017.7](docs/M017_7_COZY_BROWSERS.md) | Campaigns, Free Play, Player Setup and Load Game |
| [M016.7–M016.9](docs/MILESTONES.md#upcoming-vanilla-work) | Future AI stages. Optional M017 work is paused until further notice. |
| [M018 · proposed](docs/MILESTONES.md#future-extension-work) | Modding infrastructure and profiles |
| [M019 · proposed](docs/MILESTONES.md#future-extension-work) | Economy, gameplay and presentation extensions |
| [M020 · proposed](docs/MILESTONES.md#future-extension-work) | Maps and scenarios |
| [M021 · proposed](docs/MILESTONES.md#future-extension-work) | Optional scripting evaluation |

German Gold remains the default. See the [installation dependency inventory](docs/M017_1_ASSET_INDEPENDENCE.md).

See the [milestone plan](docs/MILESTONES.md), [engine architecture](docs/ARCHITECTURE.md)
and [project conventions](AGENTS.md). Future logistics must preserve travel, capacity
and congestion. We will measure representative economies before optimizing them.

## References and licensing

The [source archaeology report](docs/ARCHAEOLOGY.md) records evidence from the
reconstructed Blue Byte engine and the installed game. The Rust implementation was
written after consulting that material. This project makes no clean-room claim.

[Return to the Roots](https://github.com/Return-To-The-Roots/s25client) and
[libsiedler2](https://github.com/Return-To-The-Roots/libsiedler2) provide independent
engineering references for routing, scheduling, determinism and file formats.
The [comparison](docs/RTTR_COMPARISON.md) records the revisions, license notices
and differences from Gold. Gameplay changes need separate evidence and review.

The Settlers2-RS engine, including the OpenGL presentation crate, is licensed
under the [GNU General Public License, version 3 only](LICENSE)
(`GPL-3.0-only`). Third-party dependencies retain their own licenses.

This repository includes no Blue Byte or RttR source trees. The engine license
does not cover the original game executable, graphics, maps, music or other
game data. These files come from your own installation.

Cargo publishing remains disabled. Before public distribution, review source
provenance, rights in the original material and dependency attribution
requirements.
