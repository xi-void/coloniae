# Settlers2-RS

A native Rust reimplementation of **The Settlers II Gold Edition** for Linux.
The goal is to preserve the experience of building a settlement, from the shape of the land
to the time a carrier spends walking a road. The engine can change where DOS limits,
timing errors or performance bottlenecks get in the way. We document those decisions in
[Deviations](docs/DEVIATIONS.md).

**[M006 is complete](docs/M006_VERIFICATION.md).** Use the classic mouse interface
and Bauhilfe to build a woodcutter's hut and a sawmill on MISS200. Follow a tree from the forest through the mill to a
new board in headquarters. The demo uses one Roman settlement, limited stock
and real road transport. Other production chains, missions and saves remain
future work.

For graphics, the target is the original German Gold presentation, including its
integer arithmetic and animation timing. For simulation, we preserve gameplay
semantics while improving determinism, reliability and performance.

## What works

- The native 1024 × 768 window uses a CPU renderer and the X11 backend of `minifb`.
  It runs on X11 or XWayland without DOSBox or Wine.
- The viewer reads original WLD maps and draws the wrapped hex grid with height,
  textured terrain, shadows, rocks, animated trees, mission scenery and palette cycling.
- The interactive HQ mode adds the original desktop, hand cursors, yellow site
  markers, context buttons, road grades and inventory pages.
- The simulation advances at **8 Hz**. The accumulator retains fractional time and
  overdue ticks. Rendering and animation never draw from the seeded gameplay RNG.
- HQ mode uses the map start, the German Gold stock records and a local
  territory claim. The entrance, store porter, road carriers and boards use
  original graphics. A flag holds at most eight wares.
- Levelers prepare uneven mill sites. Builders use delivered boards and stone.
  Woodcutters fell mature trees and carpenters saw one log into one board.
  Workers and carriers wait when a route, tool, input or free slot is missing.
- The camera crosses map edges. A diagnostic overlay shows FPS, tick count and
  the map node at the center of the window.
- Local queries classify the six incident triangles, slopes, site capacity, flag
  eligibility and forward road steps. They include committed network changes.
- The optional construction mode supports land roads, four-step waterways, undo,
  cancellation, junctions and demolition. Route probes use the recovered Gold
  weights and tie order. The flag pictures and road textures come from your installation.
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
sudo apt install build-essential pkg-config libx11-6 libxcursor1
cargo build --release --locked
```

The executable is `target/release/settlers2-rs`. Building and running the default
tests require no game files. For the development checks, install rustfmt and
Clippy for your toolchain. With rustup, run `rustup component add rustfmt clippy`.

## Run with an original installation

Supply your own **German Gold Edition V1.51** installation. The loader checks the size
and build markers of the verified `S2.EXE` dated `Aug 11 1997 15:21:40`. It reads
terrain, decoration, starting stock and travel data from that file without executing it. Other builds
need separate verification. Keep the installation outside the repository, with
`S2.EXE`, `DATA/` and `GFX/` together and the original filename case intact.
The viewer opens these files read-only. No original files are included here.

```sh
# Open DATA/MAPS/MISS200.WLD from the default installation
./target/release/settlers2-rs

# Select an installation and a winter map
./target/release/settlers2-rs --data "$HOME/Games/siedler2" --map DATA/MAPS4/KARTE02.WLD

# Inspect the default start without a display
./target/release/settlers2-rs --inspect 33 38
```

`--inspect X Y` wraps signed map coordinates and prints elevation, flags, ground
kinds, stored and computed site values, and all six movement edges. Site capacity
is independent of ownership. A fresh map has no claimed territory.

The viewer looks for the installation in this order — `--data DIR`, the `S2_DATA`
environment variable, then `$HOME/Games/siedler2`. A relative `--map` path starts
at the installation root. Absolute paths also work. Use `--help` for a summary.

| Control | Action |
| --- | --- |
| Arrow keys or WASD | Pan across the landscape |
| Left mouse drag | Move the landscape in the viewer, road fixture and scripted demos |
| Home | Return to the first start position, or the map center if unavailable |
| F3 | Toggle the crosshair, FPS, tick count and coordinates |
| Escape or window close | Exit. In interactive HQ mode Escape first closes a menu or cancels an active draft. |

## Build with the mouse

```sh
./target/release/settlers2-rs --play
```

`--hq` opens the same desktop. **Space** or the third bottom button toggles
**Bauhilfe**. The map, main menu and post icons are decoration for now.
**Right drag** scrolls the map. **P** pauses or resumes and **Tab** toggles 16×.
Build while running. **F3** turns on the keyboard crosshair and diagnostics.

- Left-click the base of a yellow marker to see the available actions.
  The marker indicates the maximum site category. Only the two implemented
  industries appear. Hover over a button for its German label. Click the
  building icon to place it or close the window at top left to leave it unbuilt.
- When **Fahne setzen** (Build Flag) is available, the hand moves once to
  the center of that button. Release the opening click, then click again to
  place the flag. This also works at a valid road tip. Escape closes the menu
  without building. If X11 or XWayland restricts pointer motion, move the
  hand onto the button yourself.
- Click the HQ for wares. The book button switches between wares and workers.
  Click a workplace for progress and local stock.
- Click a flag, select the road or waterway icon and follow the adjacent
  direction markers. Click back to undo one step. Click the current tip for
  the flag or cancel button. A legal junction finishes automatically.
  While paused, Escape with the menu closed, X or the cancel button queues
  one cancellation. The draft stays frozen until you press **P** to resume.
- Click inside a road or on a removable flag, choose the red removal action,
  then confirm. Closing the confirmation leaves the network intact. Entrances,
  cargo destinations and occupied flags are protected. Buildings cannot be demolished yet.
- The board icon at a remote flag requests one board from HQ, as in the
  existing delivery fixture. It needs stock and a connected land route.

On the default MISS200 view, start at the HQ flag (33, 39). Build two steps
southwest and finish at (32, 41). Place **Holzfäller** one step northwest of
that flag at (32, 40). From (32, 41) build three steps east and finish at
(35, 41). Select **Sägewerk** at (35, 40). Watch the HQ stock change as
the buildings receive supplies and the first cut tree reaches the mill.

Keep the German `DATA/RESOURCE` and `DATA/IO/IO` IDX/DAT pairs and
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
map. **C** places a woodcutter's hut and **M** places a sawmill at the
crosshair. Both use a flag one node southeast. A successful placement centers
that flag. From **Home**, tap **R 3 3 F 5 C**, then **R 1 1 1 F 5 M**.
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
**R 2 2 F R 2 2 F B** at the entrance. The road controls below also work here.
**B** requests one board for the selected connected land flag. Manual input
timing changes the arrival tick. Try removing a road at an interior node
during transit. A stranded carrier keeps the board until a legal path is
restored. The HQ gate and flags holding or expecting cargo are protected.

All HQ modes use normal unlimited-game stock on the chosen landscape.
Keep the Roman lists, `DATA/BOBS/JOBS.BOB`, `DATA/BOBS/CARRIER.BOB`,
`DATA/CBOB/ROM_BOBS.LST` and `DATA/ANIMDAT/ROM_ANIM.DAT` in the installation.
Even headless settlement runs use the work scripts. Changes last only for this run.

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
| R or V | Start a land road or waterway at the selected flag. A waterway requires a swimmable edge. |
| Backspace or reverse direction | Undo the last step. Reaching a friendly flag or a legal junction completes the road automatically. |
| X | Cancel the draft or clear a route selection when idle. |
| Delete | Remove a segment at an interior node or a flag and all its incident roads. |
| T or G | Select a start flag, then press T at the destination for walking or G for wares. Searches stop above cost 250. |

## Verify

Run the standard checks and the headless clock benchmark from the repository root.

```sh
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo run --release --locked --example baseline
cargo run --release --locked --example routing
```

The optional installation tests expect the German map collection described in the
[M001 report](docs/M001_VERIFICATION.md). These tests and the viewport benchmark
also run without a display.

```sh
export S2_DATA="$HOME/Games/siedler2"
cargo test --release --locked -- --include-ignored --nocapture
cargo run --release --locked --example replay
cargo run --release --locked --example viewport
cargo run --release --locked --example delivery
cargo run --release --locked --example timber
cargo test --release --locked --lib clustered_cancellation_and_demand -- --nocapture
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
| M007 | Playable economy with distribution priorities, food, mines and tools |
| M008 | Versioned native saves, replay and deterministic resume |
| M009 | Territory, military, ships, AI and campaign progression |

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

This private repository contains no Blue Byte or RttR source trees, game assets
or executables. No project license has been selected. Cargo publishing is disabled.
Before public distribution, review provenance, rights in the original material,
and dependency licenses and attribution requirements. No GPL grant for the
proprietary material is assumed.
