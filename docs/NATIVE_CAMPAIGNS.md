# M020.1 · Native TOML campaigns

## Play Die Schuhe

Open **Kampagnen** (English **Campaigns**) → **Die Rüstung des Tyrannus**
→ **I - Die Schuhe**. Select **Fortfahren** or press Enter to turn a page.
Open the post office to review the current objective and delivery
receipts. F2 saves the game. F1 and the existing load and resume
controls reopen it.

Build a sawmill, expand from the bay and explore the islands. To win,
remove every enemy HQ, storehouse and harbor. A surviving fort alone
does not block victory. Reaching a location ahead of the story still
counts. Short side stories can appear while a numbered entry waits.

### Install a book

On Windows put books under `%LOCALAPPDATA%\coloniae\campaigns\`.
Windows stores completion and unlock records separately under
`%LOCALAPPDATA%\coloniae\state\campaigns\`. On Linux each immediate subdirectory of
`${XDG_DATA_HOME:-$HOME/.local/share}/coloniae/campaigns/` is a separate
campaign. Use the exact campaign ID for its name. Place **one** manifest
named `campaign.toml` or `<id>.toml` beside its maps. For example, with
a separately obtained TOML and a local checkout of
[xi-void/rttr-tyrannus at 3488bde](https://github.com/xi-void/rttr-tyrannus/tree/3488bde5412c3760be784db661ba869b3ba0e2ab)
in the parent of this repository, run the following from the project root.

```sh
book="${XDG_DATA_HOME:-$HOME/.local/share}/coloniae/campaigns/tyrannus"
mkdir -p "$book"
cp -n "$HOME/Desktop/tyrannus.toml" "$book/"
cp -n "../rttr-tyrannus/tyrann01-5 - Schuhe.SWD" "$book/"
export S2_DATA="$HOME/Games/siedler2"
cargo run -q --locked --example validate_campaign -- "$book"
./target/release/coloniae
```

The example keeps existing files. Check the two paths before copying.
Peter Wiem's map and German narrative stay external. No Lua, bitmap or
mod loader is needed. Leave the installed Gold directory unchanged.

The launcher scans on startup and on return from a game. Roman and World
always come first. Each discovered book contributes one button showing
its full `title`, sorted by campaign ID. Opening that button shows only
the book’s missions. Leave numbers out of mission titles. For example,
the first two `[[missions]]` titles `"Die Westbucht"` and `"Die Rückkehr"`
appear as **I - Die Westbucht** and **II - Die Rückkehr**. Numbering
follows declaration order across pages. The first mission is always
playable when implemented. A win unlocks the next implemented mission.
Completed missions remain replayable. Tyrannus currently displays ten
chapters. Only **I - Die Schuhe** has a map and events. Chapters II–X
remain dimmed, including after a win, until playable content arrives.

Use the mouse wheel, page buttons or Page Up and Page Down to scroll.
The arrow keys skip locked missions. Enter confirms the focused row.
Back or Escape returns to the campaign list at its previous position.

## Write a campaign

This complete single-mission book uses a two-player map called
`isles.WLD`. Choose a plain WORLD_V1.0 file with valid starts in slots
0 and 1 and name the folder `isles`. Adapt the tile and narrative to
your own map. The side event can grant boards before the sawmill is
complete.

```toml
format_version = 1
id = "isles"
title = "Inselbrücken"
author = "Ada"
language = "de"

[[missions]]
id = "west"
title = "Die Westbucht"
map = "isles.WLD"
exploration = "classic"
locked_teams = true
shared_vision = false
goal = "Zerstöre das gegnerische Hauptquartier."
victory_message = "Die Bucht ist frei."

[[missions.players]]
slot = 0
name = "Claudia"
nation = "romans"
controller = "human"
team = 0
stock = "normal"

[[missions.players]]
slot = 1
nation = "vikings"
controller = "ai"
team = 1
stock = "normal"

[[missions.events]]
id = "landing"
lane = "diary"
when = { kind = "mission_started" }
title = "Ankunft"
body = "Wir brauchen ein Sägewerk für die Werft."

[[missions.events]]
id = "timber"
lane = "diary"
when = { kind = "building_completed", building = "sawmill", count = 1 }
title = "Erste Bretter"
body = "Die Säge läuft. Jetzt können wir die Bucht erkunden."

[[missions.events]]
id = "debris"
lane = "side"
when = { kind = "tile_occupied", x = 20, y = 16 }
title = "Strandgut"
body = "Zwischen den Felsen lag ein altes Ruderboot."
reward = { board = 4 }
receipt = "Im Lager eingetroffen\n4 Bretter"

[[missions.events]]
id = "clear"
lane = "diary"
when = { kind = "enemies_without", buildings = ["headquarters"] }
victory = true
title = "Freie Fahrt"
body = "Die Fischer sind in die Westbucht zurückgekehrt."
```

Append another `[[missions]]` block with its own players and events for
the next chapter. Give each mission a unique ID and keep it stable.
Mission and campaign IDs and per-mission event IDs use 1–64 ASCII
letters, digits, hyphens or underscores. IDs are case sensitive. Version 1
allows 1–255 entries and 1–256 events per playable mission. Unknown
fields are errors. `author`, `language` and player names are optional metadata.
Narrative stays in the author's language when the player switches UI language.

The manifest and maps must be regular files, each at most 4 MiB. Map
names are single filenames with a WLD or SWD extension. Avoid colons,
which the cross-platform reader rejects. Use exact
capitalization. Paths, symlinked books, linked manifests and linked maps
are rejected. The Gold reader checks the actual world dimensions.
The validator lists placeholders and tries the real HQ placements of
all implemented chapters without writing progress. It catches malformed input, missing maps, unsupported
features, invalid inventory names, duplicate IDs and invalid locations.
It cannot prove that the terrain or economy makes an objective reachable.

### Reserve chapters for later

To show a locked second chapter before its map and events are ready,
append this block to the example above.

```toml
[[missions]]
id = "return"
title = "Die Rückkehr"
placeholder = true
```

A placeholder has exactly these three fields. Its row counts toward
numbering and accepts no clicks or keyboard selection. The loader also
rejects direct starts. Omit the placeholder flag on a playable mission
and provide its full map, settings, players and events. Missing fields or
a missing map on a playable entry are authoring errors.

To publish the chapter, keep `id = "return"`, remove `placeholder = true`
and add the playable fields. A prior win in **I - Die Westbucht** then
opens **II - Die Rückkehr** without another playthrough. If chapter III
was already playable when II was a placeholder, the player keeps III too.
Keep the first chapter playable so new profiles can enter the campaign.

### Players and starting stock

Use consecutive slots from zero, at most seven. Slot 0 is human and
the others are AI. A player uses the corresponding map start unless
`position = [x, y]` overrides it. All coordinates are zero-based and
must be on the physical sheet. The normal HQ footprint and terrain
rules apply. Valid nations are `romans`, `vikings`, `japanese` and
`nubians`. Zero means no team. Equal positive team numbers create
mutual alliances. Version 1 uses classic exploration, fixed teams and
individual sight. Set the three switches as shown above.

Use `low`, `normal` or `high` for Gold inventory presets. With `explicit`,
unlisted items start at zero. Counts are integers from 0 to 65535.
For example, replace the human player block above with this one on a
map with a suitable HQ site at (14,14).

```toml
[[missions.players]]
slot = 0
controller = "human"
nation = "japanese"
team = 0
position = [14, 14]
stock = "explicit"
wares = { log = 12, board = 22, stone = 34, hammer = 8, saw = 1 }
people = { helper = 26, builder = 5, leveler = 3, woodcutter = 4, carpenter = 2, private = 12 }
```

The named tables `[missions.players.wares]` and
`[missions.players.people]` work as well. Place them immediately after
the corresponding player's ordinary fields. Use lower snake case for
[Material, Job and BuildingKind](../src/logistics/economy.rs) names.
Examples include `rolling_pin`, `private_first_class`, `iron_mine`,
`storehouse` and `harbor`. `pork` is raw meat and `ham` is food.
`headquarters` is a separate objective target.

### Trigger reference

Each event requires an ID, lane, condition, title and body. Exactly
one event declares `victory = true`. It must be the final **diary**
event. Side events can appear anywhere. Any supported condition can win.

| `when.kind` | Other fields | What qualifies |
|---|---|---|
| `mission_started` | none | The new session at tick zero |
| `elapsed_ticks` | `ticks = 480` | At least one minute at 8 Hz in this example |
| `tile_occupied` | `x = 57, y = 57` | The human owns the tile |
| `tile_seen` | `x = 57, y = 57` | The human has explored the tile |
| `building_completed` | `building = "harbor", count = 3` | Cumulative completed construction, including replacements after demolition |
| `enemy_territory_seen` | none | Human exploration meets enemy land or an enemy takes a previously seen tile |
| `first_enemy_hq_lost` | none | At least one enemy has lost its HQ |
| `enemies_without` | `buildings = ["headquarters", "storehouse", "harbor"]` | No enemy has any listed finished building |

Allies never count as enemies. Enemy triggers require an opponent.
Ownership and exploration are distinct. Each trigger latches once, even
if the player later loses the tile or building. Defeat takes precedence
over a simultaneous win.

Side entries use the next available dialog in arrival order. Within
one tick, file order breaks ties. Diary entries wait for all earlier
diary entries. New dialogs are separated by at least 15 simulation ticks.
On victory the goal changes, the post office receives a notice and the
remaining earned entries drain before the ending. Unvisited events
are skipped. The player can continue or leave after the final page.

A `reward` is a nonempty table of positive ware counts. It becomes due on
the trigger tick even if its diary entry is waiting. The entire grant goes
to the first accepting depot with room, HQ first and then flag ID. The
ordinary stop and export settings apply. A failed grant remains due.
The optional `receipt` goes to the post office only after delivery.
No goods are created for missed events.

Write UTF-8 text using characters available in the Gold bitmap font.
Use actual line breaks or TOML newline escapes. The internal `@@` break
marker is reserved. Book, chapter and player names fit 40 characters.
Event titles fit 64. Bodies up to 16,384 UTF-8 bytes wrap at 48 cells
and turn after 25 lines. Goals fit 16 lines of 53 cells. Receipts and
victory messages fit nine lines of 26 cells. Keep titles on one line.

## Save compatibility

[Version 22](NATIVE_SAVES.md#native-campaigns-v22) binds the entire
manifest and the selected map. Keep both files unchanged when resuming.
Even editing comments or adding a chapter changes the book fingerprint.
Start a new game after editing, or keep the matching copy for older saves.
A missing or incompatible book never substitutes a Roman mission.

## Progress between releases

The launcher keeps progress under
`${XDG_STATE_HOME:-$HOME/.local/state}/coloniae/campaigns/<campaign-id>/`.
A victory writes `<mission-id>.completed`. The next playable chapter gets
a separate `<mission-id>.unlocked` marker. On discovery the launcher also
checks earlier victories against the current order, so newly implemented
successors become available. An unlock alone cannot advance the story.

Renaming a title or changing the order keeps earned access for the same
IDs. Removing a chapter or marking it as a placeholder makes it unavailable
without erasing the record. Use a new campaign ID for independent progress.
Roman and World keep their own profiles.
