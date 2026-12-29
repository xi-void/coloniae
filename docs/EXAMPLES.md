# Playable examples and map inspection

[Build the game](../README.md#build-on-debian-linux) and
[set `S2_DATA`](PLAYER_GUIDE.md#run-with-an-original-installation) first.
Run each command from the repository root. You can also pass `--data DIR`
to any command.

These are standalone practice and diagnostic modes. For a match with
computer opponents, choose [Free Play](PLAYER_GUIDE.md#starting-a-game)
in the main menu. Only the interactive settlements below (`--economy`,
`--play` and `--hq`) and campaigns offer [saving](PLAYER_GUIDE.md#save-and-load).

| To try | Mode | Controls |
| --- | --- | --- |
| [Run a settlement](#play-the-economy-on-akarte07) | `--economy` or `--play` | **P** pauses, **V** changes speed |
| [Produce timber](#build-the-timber-chain) | `--timber` | **Enter** starts, **Space** pauses |
| [Follow one delivery](#follow-a-board-from-the-hq) | `--delivery` | **Enter** starts, **Space** pauses |
| [Test a road](#try-a-road-on-miss200) | `--roads` | **F** sets a flag, **R** starts a road |
| [Inspect a map](#inspect-a-map) | `--viewer` or `--inspect X Y` | Drag the viewer with the left mouse button |
| [Test campaign orders](#campaign-shortcuts) | `--campaign 1` through `--campaign 10` | See the shortcut table below |

In the delivery, road and timber demos, drag with the left mouse button
to move the landscape. The delivery times below give the exact simulation
tick. The window may show a later tick when it refreshes. For normal
play see the [player guide](PLAYER_GUIDE.md#controls).

## Play the economy on AKARTE07

```sh
# Start with a planned network. You can continue playing and change settings.
./target/release/settlers2-rs --economy

# Start with just the HQ and its entrance. Choose the line for your edition.
# German Gold
./target/release/settlers2-rs --play --map DATA/MAPS3/AKARTE07.WLD
# English GOG
./target/release/settlers2-rs --play --map DATA/MAPS3/OMAP07.WLD
```

`--economy` selects AKARTE07 or its English counterpart OMAP07 automatically.
The plan places 12 sites on 13 roads at tick one using ordinary player
commands. It raises the pig farm's grain priority twice, from 30 to 50.
This lets it compete with the mill. A fresh `--play` game uses Gold defaults.
Both starts use normal stock. Construction, staffing and delivery still
take time. Use **V** to cycle speeds. Press **F3** to see **BUILT**, **FOOD**, **MINED**,
**IRON**, **TOOLS** and **STORED** in the window title. STORED counts tools
carried into storage. Click a site to see its [construction order](M012_CONSTRUCTION_WINDOWS.md).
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

For a larger settlement, see [production chains](PLAYER_GUIDE.md#expanding-a-settlement)
and [distribution](PLAYER_GUIDE.md#distribution-and-tools).

## Build the timber chain

```sh
./target/release/settlers2-rs --timber
```

Press **Enter** to start, **Tab** to toggle 16× playback, **Space** to pause
or resume and **Escape** to exit. Leave the two roads intact for the reference
run. The first board made from a newly felled tree reaches HQ at tick 3,513
(about 7 minutes 19 seconds of game time, or 27 seconds at 16×).
Look for **NEW BOARD IN HQ** and **41** boards. HQ starts with 44
and construction uses four. Production
continues while materials are available. Playback speed changes how much host
time is fed to the 8 Hz clock. It never skips work.

To build by hand, start `./target/release/settlers2-rs --hq` on the default
map. Enable diagnostics with **F3**. **Shift+C** places a woodcutter's hut
and **Shift+M** places a sawmill at the
crosshair. Both use a flag one node southeast. A successful placement centers
that flag. From **Home**, tap **R 3 3 F 5 Shift+C**, then **R 1 1 1 F 5 Shift+M**.
These keys lay two land roads and attach the workplaces just northwest of
their endpoints. Manual timing can change the delivery tick. Use the road
controls below to disconnect and restore the chain.

With **F3** on in HQ mode, **Shift+B** requests a board from the HQ at the
crosshair. This requires stock and a connected freight route. **F6** starts
a waterway. See the [mouse controls](PLAYER_GUIDE.md#build-with-the-mouse)
for the equivalent road actions.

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

## Inspect a map

Passing `--map FILE` without another mode opens the terrain viewer.
Paths are absolute or relative to the installation root. Use `--help`
for the complete command summary.

```sh
# Inspect DATA/MAPS/MISS200.WLD in the terrain viewer
./target/release/settlers2-rs --viewer

# Open a winter map. Choose the line for your edition.
# German Gold
./target/release/settlers2-rs --map DATA/MAPS4/KARTE02.WLD
# English GOG
./target/release/settlers2-rs --map DATA/MAPS4/MAP02.WLD

# Inspect the default start without a display
./target/release/settlers2-rs --inspect 33 38
```

`--inspect X Y` wraps signed map coordinates and prints elevation, flags, ground
kinds, stored and computed site values, and all six movement edges. Site capacity
is independent of ownership. A fresh map has no claimed territory.

The viewer follows the wrapped hex grid across map edges. Press **F3**
to see coordinates, the tick count and frame rate. The [original map
survey](M001_VERIFICATION.md) documents the shifted layer in `AKARTE08.WLD`.

Keep the matching `DATA/RESOURCE` and `DATA/IO/IO` IDX/DAT pairs and
`DATA/MBOB/ROM_ICON.LST` for the desktop. All graphical modes read
`DATA/MIS0BOBS.LST` through `DATA/MIS4BOBS.LST` for mission decorations.

## Campaign shortcuts

For ordinary play, use the [campaign controls](PLAYER_GUIDE.md#campaign-play).
The following development shortcuts let you repeat individual orders.
For the function keys, close the diary, resume play and position the mouse
over the target. Ship orders require a Roman mission that permits seafaring.

| Campaign control | Action |
|---|---|
| Enter, Esc, right click or the diary's Continue button | Acknowledge the diary. A separate player pause still requires P. |
| F5 over a connected flag | Request a geologist |
| F7 over a visible hostile post or HQ | Order one eligible soldier to attack |
| Shift+F8 over a completed Roman campaign shipyard | Switch between boats and ships |
| Shift+F9 over a completed harbor | Request a builder, materials and an available ship |
| Shift+F10 over a destination area | Send the first idle expedition toward the closest available compass destination to the selected point |
| Shift+F11 after arrival | Found the port with the ship's builder, four boards and six stones |

[Campaign behavior](M009_CAMPAIGN.md) and [verification](M009_VERIFICATION.md)
cover the missions, events and limitations.
