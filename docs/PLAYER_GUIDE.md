# Coloniae II player guide

Start with the [English](../packaging/QUICKSTART-EN.txt) or
[German](../packaging/SCHNELLSTART-DE.txt) quick start.
The shell examples use the [Linux source build](PLAYTEST_BUILD.md).
In an extracted release, replace `./target/release/coloniae` with
`./coloniae` on Linux or `.\coloniae.exe` in Windows PowerShell. Menu names in German
follow the German Gold installation.

| I want to… | Go to |
| --- | --- |
| Start playing | [Game files](#run-with-an-original-installation) · [Main menu and Free Play](#starting-a-game) · [Computer opponents](#computer-opponents) · [Campaigns](#campaign-play) |
| Look around | [Controls](#controls) · [Speed](#simulation-speed) · [Map](#landkarte) · [Display and zoom](#display) |
| Grow a settlement | [Construction and roads](#build-with-the-mouse) · [Production](#expanding-a-settlement) · [Deliveries](#keeping-workshops-supplied) · [Stock](#building-names-and-stock-management) · [Distribution](#distribution-and-tools) |
| Check progress | [Statistics and mail](#statistics-and-mail) · [Save, load and recover](#save-and-load) |
| Expand beyond the border | [Soldiers and combat](#soldiers-and-combat) · [Military Academy](#military-academy) · [Ships and trade routes](#ships-and-trade-routes) |
| Customize the game | [Language and scale](#language-and-scale) · [Audio](#options-and-playback) · [Cozy](#cozy) |
| Experiment | [Economy sandbox, transport demos and map viewer](EXAMPLES.md) |

## Run with an original installation

On Linux, upgrading an existing installation automatically [imports player data](MIGRATION.md).
Keep the original game folder and any custom pack paths in place.

Supply your own **German Gold Edition V1.51** or **English GOG Gold V1.51**
installation. Either works independently. The loader checks the length,
CRC32 and internal markers of the corresponding `S2.EXE`. It reads
terrain, decoration, starting stock and travel data from that file without executing it. Other builds
need separate verification. Keep the installation outside the repository, with
`S2.EXE`, `DATA/`, `DRIVERS/`, `README.TXT` and `GFX/` together and the original filename case intact.
The engine opens these files read-only. No original files are included here.

```sh
# English GOG, using the installed folder that contains S2.EXE
./target/release/coloniae --data "$HOME/Games/settlers2"

# German Gold
./target/release/coloniae --data "$HOME/Games/siedler2"

# Without --data, the game checks S2_DATA, then the default folders.
./target/release/coloniae
```

On Linux with neither setting, the game looks for `S2.EXE` in `~/Games/siedler2`
and falls back to `~/Games/settlers2`. An explicit `--data` overrides `S2_DATA`.

Windows checks `%LOCALAPPDATA%\coloniae\installation.txt`, the GOG registry
and common Games and GOG directories. If needed, use the folder chooser.
To reset a selection, remove only that text file. `--data` and `S2_DATA`
override discovery for the current launch.

For the rest of this guide, either add `--data DIR` to each command or set
`S2_DATA` once in your shell. For example, for the English installation use

```sh
export S2_DATA="$HOME/Games/settlers2"
```

If the game cannot find the installation, check that the path leads to
the directory containing `S2.EXE`. A path to `DATA/` is one level too deep.
For the map viewer and file checks see [Inspect a map](EXAMPLES.md#inspect-a-map).

## Starting a game

In the Gold launcher, click the title or press a key. **Escape** goes
back a page. From the main screen, **Escape** or **Programm verlassen**
exits. Save before leaving a session. The [Cozy launcher](#cozy)
has its own menus.

| German control | What to do |
|---|---|
| Kampagnen → Römische Kampagne | Choose an unlocked chapter with **Kapitel auswählen**, then **Kapitel spielen**. |
| Kampagnen → Weltkampagne | Click an available continent, then **Start**. The cross shows the selected region. |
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
and use **Modus** to select the one human player. Other active players
are computer opponents. Choose **Spielziel**, **Aufklärung**,
**Bündnisse**, **Waren im Lager** and **Anfangsposition** before starting.
For a first match on *Der Ring*, leave **Kein Spielziel** while learning
the controls. Three allied computers together can already own three quarters
of the settled land at the first check. See [settings and limits](M013_FREE_PLAY.md).

To install a fan map, copy Gold to a separate folder. Put the SWD file
directly in `WORLDS` in that copy, creating the folder if needed.
Start with `--data` pointed at the copy and choose **Freies Spiel → scenario
name → Eigene**. For standalone WLD files the Gold map browser reads
`DATA/MAPS3` and `DATA/MAPS4`. Avoid overwriting any installed file.

**Intro** and **Credits** are disabled. Some maps can appear in the list
but fail to start, including [AKARTE08](KNOWN_ISSUES.md#startup-limitations-observed-during-m010).
For a look around without starting a game, use the [map viewer](EXAMPLES.md#inspect-a-map).

### Computer opponents

The leader you choose sets the computer's nation and starting preferences.
There is no separate difficulty selector. In campaigns, mission rules
also control where rivals can expand and which buildings they can use.

A growing settlement can open more sawmills, send cutters and foresters
to other woods and work several stone deposits. Established opponents
can build fortresses or watchtowers where a larger post opens useful
land. Smaller posts still fit narrow approaches and lean budgets.
While a large post is going up, a computer can leave room for a
civilian project and send a geologist ahead. With enough soldiers it
can also keep more privates in reserve at headquarters.

Computer players look for resources near construction sites, extend their
borders with staffed posts and can repair broken roads or add a second route
to a busy district. They adjust tool production, send geologists to look
for minerals and can open a replacement mine after a deposit runs out.
When weapons are waiting and there is enough food, a mill can pause so
grain reaches a brewery. A computer player can also rest a well-supplied
mine to save food, open additional workshops and give experienced
reinforcements priority at exposed fortresses. When coins are scarce,
computer players can stop deliveries to all four kinds of post to fund
a local Academy. They can reduce the class if funding runs out.
An isolated building may still need a new road or
a replacement if its entrance changes hands.

With exploration enabled, rivals can send a scout from a new frontier
flag. In a campaign they scout when they see your land nearby.
They judge enemy posts by the pennants and buildings they can see.
Several garrisons can contribute to one attack. A post under attack
keeps its soldiers. Computer opponents send only generals on the
offensive. These soldiers must reach a garrison first. Other ranks
can defend, occupy land and train. Without coins or a road to the front
an opponent may expand for a long time without attacking.

Rivals compare the military strength graph, remember failed attacks and
can send one additional group into a promising fight. After a capture
they try to reconnect and staff the new post. Your own rank selection
and follow-up orders still work as before.

In Free Play a rival short of generals can build a **Katapult** to
break through a defended frontier. It needs a road, a helper and stone.
The commander can stop firing to save stone or let an assault reach the
post. A stone already in flight will still land. A rival may avoid your
catapult or try to take the garrison that controls its ground. Even a
visible construction site can change which post it attacks first.
After losing a foothold it can send a larger force or try another
approach. This planning applies only to Free Play. Campaign missions
keep their scripted siege conditions.
See the [current limits](KNOWN_ISSUES.md#m016--computer-economies-and-combat).

## Campaign play

To open a chapter directly from the repository root, use one of these commands.

```sh
./target/release/coloniae --campaign 1
./target/release/coloniae --campaign continue
./target/release/coloniae --world-campaign 1
```

Numbered starts let you try any Roman chapter (1–10) or World map (1–9),
including ones you haven't unlocked in the menu. `continue` starts the
highest chapter in that campaign's recorded progression. On a fresh
profile this starts I, even though Roman II is selectable. To resume
an existing settlement, [load a save](#save-and-load).

In chapter 1 the HQ is a tent. Read the diary, press Enter, then build
a woodcutter’s hut, quarry and sawmill and connect them by road. As you complete
objectives, more buildings become available. Reach the gate by extending
your borders with staffed military buildings. The gate button ends the
session. Each campaign records unlocks and victories separately in the
[state directory](#files-and-recovery). Starting a chapter grants no victory.

Roman missions have scripted objectives. In the World Campaign, destroy
the opposing headquarters and protect your own. Losing yours ends the game.
In Free Play, isolated garrisons can keep their territory after HQ loss.
Domination requires eliminating the opposing sides' remaining completed
buildings. See [victory conditions](M013_SAVE_INTEGRITY.md#territorial-survival-and-objectives).
All 19 scenarios can start, but complete playthroughs of both campaigns
remain [unverified](MILESTONES.md#current-limits).

### Native campaigns

Install [Die Schuhe or another native book](NATIVE_CAMPAIGNS.md) in the
Coloniae user data directory. Open **Kampagnen** or **Campaigns** from
the main menu. After Roman and World, each installed campaign appears
once. Choose **Die Rüstung des Tyrannus** → **I - Die Schuhe** to start
the first mission. All ten titles fit on one screen. Chapters II–X
are reserved for future releases. A victory opens the next implemented
chapter and keeps earlier victories playable. Use the wheel or Page Up
and Page Down for longer lists. The arrows skip locked missions. **Zurück** or Escape returns
to the campaign list, then to the main menu.

The diary can span several pages. Use Enter or **Fortfahren** to advance.
The post office shows the objective and any receipts. F2 and F1 use the
same slots as other games. Keep the matching manifest and map for
each save. Each book tracks completed chapters separately.

### Legacy fan campaigns

If a fan campaign replaces Roman chapters, install it in a separate copy
of Gold. Point `--data` at that copy and choose the matching chapter.
For example, chapter IV (`--campaign 4`) uses `DATA/MAPS/MISS203.WLD`,
`DATA/MISSIONS/MIS_0003.RTX` and the diary `DATA/TXT/MISS_004.GER`
(`.ENG` for English GOG). Keep the original file names and case.

The [native RTX reader](M009_CAMPAIGN.md#scenario-inputs-and-progress)
supports events such as revealing a location, discovering a mineral and
unlocking buildings. Compatibility depends on the commands, map number
and diary entries used. The loader rejects unknown commands. It only
looks in the ten Roman chapter slots.

## Controls

These controls apply in a running settlement. The [standalone demos](EXAMPLES.md)
have their own controls.

| Control | Action |
| --- | --- |
| Wheel up / down over terrain | Zoom in / out at the pointer |
| Page Up / Page Down | Zoom in / out at the center. Open documents use these keys for paging. |
| 0 (top row) | Reset the world to 100% |
| Arrow keys | Pan across the landscape. WASD movement is disabled. |
| C / S | Toggle building names / status independently in a running settlement |
| H / B | Go to the HQ / go back to the previous map location |
| L / leftmost panel button | Open or close the Landkarte |
| Right drag on terrain | Pan the map |
| Right-click inside a window | Close the window |
| Space | Show or hide building sites |
| P / V | Pause or resume / change speed |
| M / N | Open the main selection / read mail |
| Ctrl+S / Ctrl+O | Save / load, including during pause |
| F12 | Open in-game options |
| Home | Return to the starting view |
| F3 | Toggle the crosshair, FPS, tick count and coordinates |
| Escape | Dismiss a panel or cancel a draft first. From active play, return to the launcher or exit a direct CLI session. |
| Close window | Quit without saving. |

### Simulation speed

While running, press **V** once per change to cycle **1× → 2× → 4× → 8× → 16× → 1×**.
The desktop and title show the current rate. **P** pauses and resumes. Menus,
saving and in-game loading keep the selected speed and pause state. A new
process starts at 1×. **Tab** remains a diagnostic toggle between 16× and 1×.
If the game falls behind at high speed, try a lower speed or a smaller
[game resolution](#display).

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
the **Schiffsregister** under **M**. See the [Roman IV checks](M013_SEAFARING_PRESENTATION.md)
for island navigation and harbor lights.

## Save and load

In campaigns, Free Play and sandbox settlements, **F2** opens
*Spiel speichern?* and **F1** opens Load while running. **Ctrl+S** and
**Ctrl+O** also work while paused. Time keeps passing with a window open
unless you pause with **P**. Let any pending construction input execute
before saving. Viewers and diagnostic demos have no file dialog.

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

Each save clears old reminders from **Post**. Cancelling leaves the reminder in place.

### Files and recovery

This build reads native saves from **v1 through v22**. Games with
[computer surveys](NATIVE_SAVES.md#surveys-v17) can use v17.
[Academies and computer management orders](NATIVE_SAVES.md#military-academy-v18)
can require v18. An [alarm or returning defender](NATIVE_SAVES.md#field-defense-v19)
can require v19. Ending a [campaign protection](NATIVE_SAVES.md#campaign-diplomacy-v20)
by sending soldiers requires v20. Games with [computer attack history](NATIVE_SAVES.md#offensive-history-v21)
require v21. External TOML missions require [v22](NATIVE_SAVES.md#native-campaigns-v22) and the original book and maps. Keep a backup before upgrading. Older builds
cannot open newer formats, and computer players can make different
decisions after an upgrade.

On Windows saves live under `%LOCALAPPDATA%\coloniae\state\saves`.
The configuration file is `%LOCALAPPDATA%\coloniae\config.toml`.
On Linux the save directory is `$XDG_STATE_HOME/coloniae/saves/` or
`$HOME/.local/state/coloniae/saves/` if the XDG path is unset or
relative. Keep it outside the game installation. The manual files are
`slot-1.s2rs` through `slot-10.s2rs`. When replacing a valid manual save,
the game keeps one recovery copy, for example `slot-1.previous.s2rs`.
Use `--load` to open a recovery copy. Back up the optional `.s2rs.info`
and `.s2rs.preview` files alongside a save to retain the write number,
interval and preview. A lone `.s2rs` still loads with autosaving off. Use
trusted copies with the same game data and a compatible engine version.

```sh
# Open a backup directly. A relative --load path starts at the working directory.
./target/release/coloniae --load /path/to/backup.s2rs

# Supply an external or moved map if the saved map name cannot be resolved.
./target/release/coloniae --load /path/to/backup.s2rs --map /path/to/map.WLD
```

**F1** or **Ctrl+O** can load another installed map, campaign chapter or
free game in place. The target map and save must pass startup validation.
If loading fails, dismiss the file window to continue the original game.
Loading replaces the current settlement. Save your progress first.
A rejected load leaves play intact. Check the terminal for details, verify the
installation and try an intact backup. See [native save formats](NATIVE_SAVES.md).
DOS saves use a different format and remain untouched.

## Build with the mouse

In a campaign or Free Play, connect each building's southeast flag to the road
network. To practice on open ground with just the HQ, start the sandbox.

```sh
./target/release/coloniae --play
```

`--hq` opens the same desktop. Both start a single Roman settlement with
the whole map visible, without mission events or rivals. Use **Freies Spiel**
in the main menu to set up opponents.

**Space** or the third bottom button toggles
**Bauhilfe**. The fourth button opens Post. The first button opens the Landkarte.
**V** cycles the [five speeds](#simulation-speed). The clock symbol shows
accelerated playback. **P** pauses or resumes. **F3** toggles the crosshair and diagnostics.

- **Right-click inside a window** to dismiss it. On terrain, hold the right
  button and move the mouse to scroll. The hand stays at the starting point.
  Drag a window by its title. The upper right button folds or restores it.
- Left-click a yellow marker to open **Aktionsfenster**. Its tabs show what
  the terrain permits. Choose a size, then a building. Thumbnails use your
  nation's architecture, with a shared design for the Academy. The five-column grid
  includes the [Military Academy](#military-academy) on the large-building
  tab. Grey pictures show unavailable actions. Hover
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
  See the [German Gold comparison](M009_VERIFICATION.md#starting-flag-cancellation)
  for the two short-draft differences.
- For manual control, click adjacent direction markers. Green, yellow and
  red indicate the grade. A back arrow on any other node undoes one step.
  Click a non-origin tip for the flag or cancel button. Escape with the
  menu closed and X also cancel. While paused, the preview clears immediately
  and the cancellation waits for **P** to resume.
- Select the road-removal page, then click its action. At a removable flag
  use the removal icon in the road actions. The release submits the removal
  directly. Occupied flags, cargo destinations and entrances remain protected.

**Export valuable goods before demolition.** Workers walk back, but stock burns.

### First timber route

On the default MISS200 view, start at the HQ flag (33, 39). Build two steps
southwest and finish at (32, 41). Place **Holzfäller** one step northwest of
that flag at (32, 40). From (32, 41) build three steps east and finish at
(35, 41). Select **Sägewerk** at (35, 40). Watch the HQ stock change as
the buildings receive supplies and the first cut tree reaches the mill.

For a repeatable demonstration, [run the timber chain](EXAMPLES.md#build-the-timber-chain).

## Expanding a settlement

Click a yellow site marker, choose a size
and select the building in **Aktionsfenster**. Link the southeast entrance
to the road network. A grey choice can reflect local terrain, a missing
harbor marker or proximity to a military site.

- Place **Förster** near open ground and **Holzfäller** nearby. The forester
  can plant on clear, fertile ground immediately west, northwest and
  northeast of the hut. Leave room for saplings to mature.
  **Steinbruch** needs surface rocks and **Jäger**
  needs game. A mature forest can replenish wildlife.
- **Lagerhaus** accepts local output and can send its own workers and supplies.
  **Hafen** requires a designated harbor site. Click either store and use the book.
- Send grain and water to **Brauerei** for beer or **Eselzucht** for donkeys.
  A staffed land road improves automatically after 100 qualifying uses net
  of decay. The road surface and ordinary flags change first. A reachable
  depot with a free exit and a donkey in stock can then dispatch it to help
  the human carrier. Keep an eye on flag capacity and actual traffic.
  A full flag alone will never trigger an upgrade.
- **Waffenschmiede** uses iron and coal, alternating shields and swords.
  **Münzprägerei** supplies coins for soldiers. **Werft** turns boards
  into boats for waterways and can build [ships](#ships-and-trade-routes)
  in the Roman campaign.
- Place a barracks or larger garrison beyond the four-ring exclusion zone.
  A soldier must arrive to claim nearby neutral ground. **Aussichtsturm**
  needs a scout. The sandbox already displays the map. **Katapult** can
  stock ammunition and waits while there is no target.

Boards and stone can reach a connected site while it waits for a builder.
On uneven ground the leveler finishes first. Workshops can receive
supplies while the specialist is traveling. Goods can also wait inside
an unstaffed building. Demolition destroys the stock already inside.

Click an ordinary flag connected by land to a store. Choose **Gelehrten
rufen** for a geologist or **Erkunder aussenden** for a scout. These orders
are absent from a working store's own flag. A geologist leaves temporary
signs. Place mines over matching deposits and keep food coming. See
[specialist orders](M012_PLAYER_INTERACTION.md#sending-specialists).

### Keeping workshops supplied

Workshops [request supplies continuously](M014_CONTINUOUS_SUPPLY.md).
A smelter can order ore from a harbor while coal is on its way from
another store. Several loads can travel at once. Leave **Auslagern**
off for normal deliveries. A mine accepts fish, bread or ham in any
combination, with room for two meals in total.

If work stops, check the [worker, tools and inputs](M008_BUILDINGS.md)
at the building, then follow the road back to the supplier. Each store
has its own stock and exit. Each flag holds eight wares. A busy exit,
full flag or missing carrier can delay a delivery even when the inventory
shows plenty of goods. Changing [distribution](#distribution-and-tools)
affects which orders get supplied. Goods still have to travel.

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

### Inspect several buildings at once

Click a building and drag its title bar to one side. Open **Hauptauswahl**
with **M** or the second toolbar button. Choose **Militär** and drag it
to the other side. Press **M** to close the selector. The fortress window
continues to show the soldiers actually present as orders take effect.

Click an exposed part of a window to bring it forward. The top-right
button rolls up just that window. Clicking the same building again restores
a rolled-up inspection. Right-click a window to close it or use **Escape**
to dismiss the front window. Saving leaves the desktop in place. Loading
starts with a fresh desktop. See [the M013 checks](M013_VERIFICATION.md#concurrent-windows).

## Statistics and mail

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
[what the charts count](M013_HISTORY.md).

Press **N**, keypad **4** or the fourth toolbar button for **Post**.
Use the five filters and arrows, keypad **−/+** to step, **G** or
**Enter** to visit the event, **B** to return and **Delete** to discard
the selected letter. Find depletion reports in the last filter. A save
reminder offers the original button to open Save. See [Post and event
conditions](M013_MAIL.md).

## Distribution and tools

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
hold production until you enable a tool.

## Soldiers and combat

### Recruitment and garrisons

Bring a helper, beer, a sword and a shield together in the **same**
HQ, storehouse or harbor. Check the recruitment setting under **M →
Militär** and the reserves on the third HQ page if soldiers seem scarce.
Connect a barracks, guardhouse, watchtower or fortress by land. The
first soldier to arrive claims territory. Newly built and captured posts
start with coin deliveries off, leaving coins available for the
[Military Academy](#military-academy). A captured post keeps any coins
already inside and can spend them on training. To order more, open
the post and click the crossed coin. Each post remembers its own
setting across saves.

Keep **Festung** and **Militär** open together to inspect the garrison.
At minimum defensive strength the strongest soldiers leave first. For
an inland fortress, two presses of the fifth minus take the target from
70% to 60% to 50% (six, five, four). Soldiers walk back to a reachable
store. See the [military checks](M013_VERIFICATION.md#military-occupation-and-selection).

Hover over the last three rows of **Militär** to identify the occupation
settings. The flag with zero, one or two bars shows which row applies
to a post. The stop sign above a post means coin deliveries are off.
Soldiers marked **Auslagern** leave their store one at a time as the
exit clears.

For a training route, leave recruits available near a fortress. Refuse
generals at the HQ and rear stores and mark their free generals for
export. Keep both marks off at the connected front store. Lower the
appropriate occupation row with weak troops preferred, then raise it
again. Watch both stock windows and the garrison as generals travel
and a replacement arrives. Pause blocks fresh policy orders. Turning
export off leaves committed shipments in transit. See the [reproducible
training run](M013_VERIFICATION.md#building-information-and-warehouse-management).

### Military Academy

The **Military Academy** (**Militärakademie**) is an addition to the
normal game for human and computer players of every nation. All four
nations currently share the Roman artwork. Once the mission permits
both a mint and a fortress, select the Academy on the large-building
tab. It costs **four boards and five stones**. You can build it near a
post. It neither claims land nor defends it.

Connect the southeast flag to a warehouse by land. The Academy takes
soldiers below general from storage. Warehouses still do the recruiting.
The six coin slots include deliveries on the way. Only coins already
inside light up in the window and can pay for training. Soldiers can
enroll before the first coin arrives. Training follows the garrison
schedule. Each coin advances **one soldier per eligible rank**, up to
four different soldiers by one rank each. A class of privates alone
gets one promotion for its first coin.
New generals walk back to a warehouse.

Use **−** and **+** below the portraits to set the class size from
**0 to 12**. The default is 12. Soldiers on the way count toward the
target, while the portraits show only those inside. Lowering the target
sends surplus soldiers home. Set it to zero to release everyone. To
keep the class together, use the production switch to pause enrollment
and training. A red cross appears beside the entrance.
[Coins already on the road](KNOWN_ISSUES.md#m016--computer-economies-and-combat)
can still arrive.

### Field defense

The third row of **Militär** controls how often a soldier goes out to
meet an attacker. At minimum a post can still respond on a rare zero
roll. At maximum an eligible post always tries. A building under attack
can receive help from posts up to eleven steps away. Each sending post keeps
at least one soldier inside. HQ reserves stay home. A survivor walks
back to the sending post if it still belongs to the same player.

The second row chooses stronger or weaker defenders. Soldiers still
defend the door at every setting. Computer players follow the same rules.

### Attacks and capture

1. With **Aufklärung** on, send a scout to reveal enemy territory.
   Explored land stays visible. Click an occupied enemy post or HQ.
2. In **Aktionsfenster**, choose a number and rank preference, then click
   the crossed swords. The available force depends on range, routes,
   frontier position, military settings and soldiers present. Each
   attacking post keeps a defender.
3. Click the same target again to [send more soldiers](M013_FOLLOW_UP_ATTACKS.md)
   during the march or battle. Replacements count once they reach their
   post. Only the human player can add troops to an ongoing attack.
4. After [capturing a post](M013_CONQUEST.md), click it to inspect the
   garrison. Connect its new flag to your roads for supplies and
   reinforcements. A defeated HQ burns instead of changing hands.

In Free Play with teams by nation, a successful order to attack an ally
breaks your alliance. Computers never leave their teams or order soldiers
to attack allies.

In the Roman campaign, a rival can promise to leave you alone even
when you are free to attack it. **Sending soldiers ends that protection**
as soon as they leave. The rival's direct allies can also turn on you.
For example, attacking either rival in Roman IV frees both to retaliate.
They remain allied with each other. Opening the attack window or having
an order refused changes nothing.

**[Catapults](M015_CATAPULTS.md) can hit allies.** Connect a **Katapult**
to the road network for a helper and up to four ammunition stones.
It automatically targets occupied foreign military posts within twelve
hexes, including allied posts. Headquarters are exempt. Killing the
last defender destroys the post and can shift the border. Bombardment
leaves alliances intact.

## Ships and trade routes

[Seagoing ships and expeditions](M013_SEAFARING.md) are available in
the Roman campaign where the mission permits them. In Free Play, the
World Campaign and the sandbox, shipyards build boats for short waterways.

1. In Roman IV, claim the southwest coast. Choose **Hafengebäude** on
   the marked site before placing a flag there. Connect the harbor by road.
2. In a **Werft** near a suitable shore, click the boat to switch to
   ships. A ship needs thirteen boards.
3. Click the ship button in the completed harbor to prepare an expedition.
   You need a builder, four boards, six stones and a ship. Open
   **M → Schiffsregister**, select the vessel and choose a compass
   direction. At landfall, click the anchor to found a new harbor.
4. Once the new harbor is complete, connect its workplaces by road.
   Available ships transport workers and goods automatically. Leave
   the harbor open to incoming stock. See [campaign shipping](M012_PLAYER_INTERACTION.md#campaign-shipping).

**One delivery.** Click a ship or select **Ladung** in the register.
Choose **Waren verschiffen**, a loading port, vessel, cargo, destination
and unloading policy. [Manual orders](M013_TRADE_ROUTES.md#one-off-transport)
affect just that ship. Use **Schiff freigeben** when it is empty and
stationary to make it available for automatic service again.

**Recurring routes.** Open **Handelsrouten** on a ship or in the register.
Click harbors in sailing order. At each stop use **Ladung** to select a
receiving harbor and goods. Click **Zur Karte**, then **Übernehmen** and
**Schiff hinzufügen**. The last stop leads back to the first.

**The first committed route takes over freight on that sea**, even if
paused or unstaffed. Existing loads finish. Plan return cargo and service
to your other islands, or delete the last route on that sea to restore
automatic shipping. [Player-defined routes](M013_TRADE_ROUTES.md) are
an addition to Gold.

## Display

Press **Alt+Enter** to switch between a resizable window and borderless
fullscreen. Use the normal desktop controls to maximize. The monitor stays
in its current mode. Game resolution controls how much terrain you see.
Resizing the window scales the entire image, including the hand and menus.

**[Camera zoom](M015_6_CAMERA_ZOOM.md)** changes how much of the
settlement you see. Scroll over the landscape to keep a flag or ship under
the pointer. **Page Up** and **Page Down** zoom around the middle of the
screen. **0** returns to 100%. The interface keeps its own size.

```sh
./target/release/coloniae --fullscreen --resolution 854x480 --scaling sharp
./target/release/coloniae --fullscreen --resolution 960x540 --scaling integer
./target/release/coloniae --windowed --resolution 640x480 --play
```

Choose **640x480**, **800x600** or **1024x768** for the classic 4:3 view.
**854x480** keeps the VGA vertical view with 214 more columns.
**960x540** gives exact 2× pixels on a 1920 × 1080 desktop.
**1280x720** and **1920x1080** offer wider views. Title, setup, chapter and
loading artwork retain their original 640 × 480 canvas.

In `~/.config/coloniae/config.toml` (or under `XDG_CONFIG_HOME`),
edit the existing display section. For example, on a 1080p laptop use

```toml
[display]
fullscreen = true
resolution = "854x480"
scaling = "sharp"
camera_zoom = 100  # 25, 50, 75, 100, 150 or 200
ui_scale = "auto"  # also "original", "75%", "100%", "125%", "150%"
language = "en"    # "de" for German. Omit for the style's default language.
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
[display verification](DISPLAY_VERIFICATION.md) for precise rounding,
input behavior and limits.

Linux uses OpenGL where available and can run without acceleration. Windows uses CPU presentation.
See [display benchmarks](TESTING.md#display-benchmarks) for diagnostics.

## Language and scale

Gold initially follows the selected installation. Use **Options → Language**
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

Keep the original `DATA/TXT`, `DATA/TXT2` and `DATA/ONLINE` directories
intact, including the `.GER` files for German or `.ENG` files for English.
See [localization](LOCALIZATION.md) for the available bitmap characters
and how to use two installations.

## Options and playback

| Control | Action |
|---|---|
| F12 or M and the bottom button | Open Optionsfenster. The bird controls effects and the music button toggles MIDI. Use the arrows to adjust levels independently. |
| F8 and F9 | Read the installed DOS keyboard guide or README. Scroll with arrows or Page Up and Page Down. |
| F10 and F11 | Open the no-disc CD panel or select one of fourteen MIDI tracks. |
| Shift+F12 | Reload audio preferences from disk during a session. |
| Alt+Q or Spiel beenden | Confirm return to the main menu. Quit the application there. |
| Right-click inside a window or Esc | Dismiss the window. P controls the player pause separately. |

The Windows package includes SDL2. Optional FluidSynth on Windows needs an external `libfluidsynth-3.dll` with its dependencies beside the executable and a configured SoundFont. This combination needs testing. For optional SoundFont playback on Debian, install `libfluidsynth3`.
The default FM player uses the instruments from your installation.

Edit the audio section in `%LOCALAPPDATA%\coloniae\config.toml` on Windows
or `$XDG_CONFIG_HOME/coloniae/config.toml` on Linux
(default `~/.config/coloniae/config.toml`). Select `opl2` for the
default Sound Blaster-style playback, `opl3` for stereo FM, `fluidsynth`
for your own external SF2 or `none` for effects only. For example,

```toml
[audio]
midi_backend = "opl3"
music_volume = 85
effects_volume = 65
```

See the [configuration guide](M011_AUDIO.md) for SoundFont setup and
fallbacks. Pass `--silent` to skip device initialization. Play speed and
pause leave musical time unchanged. The installation and external banks
are read-only and remain outside the repository.

## Cozy

**[Cozy](M017_1_COZY_PROFILE.md)** requires an external pack, omitted from
the playtest archives pending review. Place its `profile.toml` and assets in
`visuals/cozy/` beside the executable or supply `--visual-pack DIR`.
Choose **Optionen → Grafikstil** (English **Visual style**) on the Gold menu.
It replaces the launcher, many interface elements and parts of the
landscape. Other graphics still come from your installation. You can play
with the current pack while [further artwork is paused](MILESTONES.md#visual-overhaul).

Start the [Cozy launcher](M017_6_COZY_MENU.md) with the first command
below or go straight to Roman I with the second. With no saved language,
Cozy opens in English and Gold follows the installation. Use **Options →
Language** to switch, or **Animated background** to hold the bay still.
On the main page, **Escape** opens a quit confirmation with Cancel selected.

```sh
./target/release/coloniae --visual-profile cozy --resolution 1280x720
./target/release/coloniae --visual-profile cozy --campaign 1
```

In the [Cozy browsers](M017_7_COZY_BROWSERS.md), choose a campaign
or type a map name in **Free Play**. Click the preview to enlarge it.
Use **Player Setup → Game rules** for alliances, victory, visibility and
starting order. **Load Game** shows settlement screenshots for new saves.
Existing saves work without a picture.

### Controls and icons

The [Sakura HUD](M017_5A_SAKURA_HUD.md) frames all three Cozy landscapes.
Use the globe (**L**), ledger (**M**), house (**Space**) and envelope
(**N**) to open the map and main selection, toggle build assistance and
read mail. [Cozy construction](M017_5D_ROADS_AND_HELPERS.md) shows
translucent site helpers. Point at a site to highlight it. Click a flag
and choose a trail or boat to start a route. Chevrons show the height
change and a ring marks an available endpoint. **V** cycles speeds and **P** pauses. The clock shows the rate.
The [Sakura windows](M017_5B_SAKURA_WINDOWS.md) use the existing
controls. Hold the right button on terrain to pan around the flower.
Right-click a window to dismiss it. The ivory hand stays bright while
you press a button in the launcher or in play. The [Cozy stock pictures](M017_5C_COZY_INVENTORY.md)
follow the same order in every depot and the global Stock window.
Look in the upper right of a slot for Stop and the lower right for Export.
The [Cozy window icons](M017_5C_1_WINDOW_ICONS.md) connect the
goods in Merchandise to the current Transport order. In Tools and Military,
the lower-right sign shows which way each button moves the setting.
In a workshop, click the [gears](M017_5D_1_PRODUCTION.md) to stop
or resume production. A red cross in the upper right means production
is stopped. Plain gears mean it is enabled, even at 0% productivity.
In a Roman campaign shipyard, the [boat or sailing ship](M017_5D_2_E_CONTROLS_AND_TYPE.md)
shows the current order. At a military post, a crossed coin means new
deliveries are off. Press **C** for building names and **S** for status.
Cozy uses Nunito Bold for these lines and Eczar for window titles.

### Exploring the artwork

Start Roman I using the campaign command at the start of this section.

Dismiss the opening diary to see the oaks west of the camp and the
wildflowers above it. Look southeast for [Cozy Greenland granite](M017_4B_GRANITE.md).
Both the single and twin peaks give way to low boulders as the stonemason
works. The [small scenery](M017_4B_1_SCENERY.md) includes the
coastal rocks beside the wreck, the pebbles on mountain slopes and
two sizes of animal skeleton. [Cozy Greenland vegetation](M017_4_VEGETATION.md)
uses the pink sakura only for cherry trees. The wind continues during pause.
Pan west for the [Cozy shoreline](M017_3_SHORELINE.md).
The surf keeps moving when you press P to pause. To watch
[Cozy lava](M017_3_LAVA.md), choose **Free Play →
Adventure Land** (`KARTE12.WLD` or `MAP12.WLD`) and set **Game rules → Visibility** to **Map revealed**. Pan
northwest from the first start to the basin near (83,66) or the
[downhill currents](M017_3_DOWNHILL.md) near (73,72).
Use Page Up to see the higher-density artwork at 150% and 200%.

Both styles use the same installation and saves. The launcher remembers
your choice until exit. A fresh launch uses Gold unless you pass
`--visual-profile cozy`. See [custom visual packs](TESTING.md#visual-packs)
to edit or inspect the artwork.
