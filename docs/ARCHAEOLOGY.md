# Gold Edition source archaeology

## Evidence and scope

This is a static investigation of the supplied reconstruction and a read-only inspection of a German installation. Paths with line numbers below are relative to the reference tree. The line numbers refer to the supplied snapshot. No original program, makefile or toolchain was run.

| ID | Evidence | Confidence and limits |
|---|---|---|
| S | Local `settlers2decompiled/sources/` tree, 321 files. SHA-256 of the sorted relative-path checksum manifest is `09e384a823fefb2f0e73e6ce871111b6b769d4cf2b1a9f71b563a56c02e82e13`. | High for what these files express. Recovered names, comments and original machine behavior require independent checks. |
| D | Local German Gold `S2.EXE`, 1,939,570 bytes, SHA-256 `9af818e837b1b34db72fe2e055e54f111a5258465d347915835488ad73051392`. DOS/4GW LE, V1.51 strings and Aug 11 1997 15:21:40. | Strong match to the makefile's default S2 build. No proof of complete binary equivalence. |
| F | 49 installed WLDs, all three terrain sets, MAP lists and two local save slots. | High for observed bytes, limited to this installation. No redistribution of fixtures. |
| I | Interpretation or proposed test | Provisional. No gameplay or timing comparison against a running DOS instance yet. |

To reproduce S from the source root, pipe `find . -type f -print0` into `LC_ALL=C sort -z`, then `xargs -0 sha256sum`, then `sha256sum`. The ID labels below distinguish static findings from measurements and hypotheses.

### Inventory and provenance [S, D]

- `makefile:1–63,282–292,404–426` names German Gold S2, German Mission CD and English 1.51, and two editor variants. Select LANGUAGE 1, RELEASE 3, non-MAPEDITOR for this installation (`include/version.hpp:4–23`). The 1996 title is a historical identifier. This preservation target is the later Gold build.
- The tree is structured, annotated C/C++ and MASM reconstruction. It contains class definitions, reconstructed identifiers, compile rationale, alternate builds and explicit addresses. No specific automated decompiler or original symbol provenance can be established. A line-anchored count of `//` or `;` annotations yields 4,000 distinct S2 FUNCTION addresses, 615 S2 DATA lines and 392 SYMBOL lines across variants. Some markers denote initializers or inlines. Counting markers cannot demonstrate full recovery.
- `game/` has 162 units including support libraries, `include/` 137 headers, `asm/` 13 386 assembly files, `editor/` seven sources and `siedler2/` the launcher C file. In total 166 cpp, four c, 137 hpp, 13 asm and the makefile. A filename scan resolved every quoted local include under include/. Named project object stems have corresponding sources. The external `dllload.obj`, Miles AIL and Watcom runtime libraries are absent. Link options allow undefined symbols. The referenced notes, generators, decomp.toml, comparison tooling and compiler tree are absent from this snapshot. No clean link or exhaustive function coverage claim is possible.
- Treat the reconstructed code as restricted reference material. The [GPLv3 license](../LICENSE) covers the Coloniae II engine. Before public release, review the origin and rights history of the reconstruction, the original game, trademarks, data, third-party libraries and distribution permissions. The project's authors have consulted the reconstruction. Do not claim independent clean-room separation. Keep code, executable data, save files, extracts, screenshots and scripts from the game outside the Rust distribution. Record independent implementation and dependency provenance. No public release authorized here.

## Execution and clocks [S, high]

| Boundary | Source path and dependency |
|---|---|
| DOS launcher | `siedler2/siedler2.c:106,197–218` spawns S2 and optionally the external video player. `editor/editmain.cpp:69` is separate. |
| Game entry | `game/main.cpp:99–230`, S2 0x10074. Command line, language/INI and memory flags, mouse/CD, progress, resolution, desktop resources, texts, sound and music. |
| Session startup | `game/main.cpp:231–309` menu or bypass, optional control load, DISPLAY, GAMECTL, GAMEFILE, desktops, new game time reset, HQ placement (including optional start swaps), campaign commands, home view. `game/gamectl.cpp:203–260,397–449` sets grid and resource managers. `game/gamefile.cpp:101–181,584–589` restores managers or loads terrain and creates TRANS. |
| Host loop | `game/main.cpp:310–350` tracks views, idles desktops, polls dispatcher and sound before timing. A display change reapplies settings without recreating the world. `game/display.cpp:124–136,241–249` separates palette/music updates and desktop idle. |
| Clock source | `game/timer.cpp:8–17,51–62,81–110`, `include/timer.hpp:30–35`. PIT channel 0, rate argument 60, integer divisor 1,193,180 / 60 = 19,886. IRQ 0 increments a 32-bit counter and chains to the BIOS at its own rate. |
| Dispatch | `game/main.cpp:319–340` resets baseline while paused. A zero baseline requests one unit. Otherwise integer floor of elapsed PIT ticks times 8 divided by 60, capped at 8. Zero leaves baseline alone. Nonzero resets to a fresh read, losing the remainder. Speed above 5 forces a batch of one. `game/sysglobals.cpp:57` defaults to 1. `game/desktop.cpp:713–744` exposes speed changes. |
| Simulation | `game/gamefile.cpp:235–249` advances mod-4 and mod-8 phases once per batch by n, then calls TRANS::Tick(n) speed times. `game/trans.cpp:72–76,134–168,1096–1182` starts frame at 1. Each unit increments 32-bit gameTime and 16-bit frame before work, resetting frame at 11,520. First processed frame is 2. `include/player.hpp:142` and `game/trans.cpp:1017–1024,1059–1065` give counter widths and persistence. |

**Nominal time and observed algorithm differ.** `game/controls.cpp:3630` divides by eight for seconds. `game/gamemenu.cpp:1012–1014` uses 7,200 units for 15 minutes. A continuously polled loop first reaches one unit at eight PIT interrupts, approximately 7.5 units per wall second under ideal frequent polling. A gap of 15 interrupts gives two, and 60 or more gives eight. Effective cadence depends on polling. M001 uses 125 ms per logical unit with remainder retention and at most eight units per pump, carrying pending time forward. This is a deterministic host policy. It does not duplicate DOS startup, time loss, fast modes or display-dependent polling. Test those separately against recorded IRQ and input traces before selecting compatibility pacing.

**Scheduler order.** The following offsets refer to the incremented, wrapped frame. Preserve the sequence when jobs coincide, including frame zero. Some periods do not divide 11,520.

| In order within TRANS::Tick | When due | Lines in game/trans.cpp |
|---|---|---|
| Figures, building animation | every unit, odd frame respectively | 1109–1111 |
| Request wares, process orders, harbors | frame mod 240 = 0, mod 16 = 0, mod 100 = 99 | 1112–1117 |
| Buildings, reset store search | mod 48 = 46 (special pass mod 960 = 958), mod 24 = 0 | 1118–1121 |
| Mode goals/HQs or mission events | mod 160 = 159 or mod 20 = 14 | 1122–1134 |
| Productivity, garrisons, dispatch, roads | mod 400 = 399, mod 32 = 28, mod 80 = 77, mod 500 = 499 | 1135–1142 |
| Statistics, recruitment | multiples of 180, 720, 2880, 11520, then mod 240 = 239 | 1143–1165 |
| Growth, shots, tool priorities, region, AI, autosave, repopulation | tool update mod 480 = 473, eligible AI slot = gameTime mod 10, repopulate mod 8 = 1 | 1166–1180 |

### Randomness and replay [S high, I unresolved]

`game/gameglobals.cpp:80` seeds the game generator with **decimal 1234**. The constructor default in `include/random.hpp:6–27` is different. `game/random.cpp:10–59,66–150` splits a 32-bit seed into two 16-bit words, initializes carry to 0xfedc, returns the old high word, and feeds the XOR of both words through a right shift using the previous carry's high bit. The XOR low bit becomes the next high carry bit. An intermediate inserted bit appears to be lost. Range draws use inclusive bounds and modulo. Verify the order of the two calls making Long with a Watcom trace.

The menu allocates its own timer-seeded generator (`game/setupmenu.cpp:1679`). Game draws occur during animal and HQ setup (`game/gamefile.cpp:171–179`, `game/main.cpp:279–289`). Mill and ship drawing also call global Chance for sound (`game/mapdraw.cpp:480–483,688–693,914–919`), as does ambient sound (`game/sfx.cpp:150–175`). Extra redraws could affect later gameplay. No direct RNG state transfer was found in the inspected save paths. Determine whether redraw, sound, startup or load change traces before adding randomness to the renderer or re-seeding on load.

## World, coordinates and terrain [S, F high]

`include/world.hpp:11–27`, `game/world.cpp:80–88,127–157` and `game/maplayer.cpp:72–77,109–121` establish fifteen equally sized planes of bytes, row-major index y × width + x. WORLD publishes pointers to these planes. The assembly accessors in `asm/s2asm_obj04.asm:33–64,289–322` wrap coordinates, use a 16-bit flattened offset and combine low/high bytes. The editor offers 32–256 in increments of 16 (`editor/toolwins.cpp:25–27,737–753`). M001 bounds dimensions to 256 and requires even row count to keep wrap parity. These are reader constraints.

| Plane | Meaning |
|---|---|
| 0 | elevation in low seven bits, blocked bit 7 |
| 1, 2 | lower and right triangles, texture ID in low six bits. Preserve flags including lower harbor and right mountain road. |
| 3 | two bits each for E, SE, SW and node road state |
| 4–5, 6–7 | object and figure (low byte first for each) |
| 8–12 | sites, owner, territory, resources, light |
| 13, 14 | scratch (omitted on disk), continent |

- `include/map.hpp:115–123,229–242,251–293`, `game/cursor.cpp:125–206`: direction order E, SE, SW, W, NW, NE. Odd rows shift right. On an even row NE/SE retain x and NW/SW decrement it. On an odd row NE/SE increment x and NW/SW retain it. Both axes wrap. Use CURSOR::Move as the reference. Neighbour at 342–425 tests the cursor instead of the output arguments at seams. Dist at 233–245 sums wrapped component distances, which can differ from step count.
- `game/gamectl.cpp:208,441–449`, `game/textures.cpp:154–162`, `game/mapview.cpp:262–265,1021–1063`: width 56, half-shift 28, height scale 5, max slope 5, minimum spacing 3. Row pitch is 5 × 5 + 3 = 28. Node pixel x = 56x + 28 + 28(y mod 2), pixel y = 28y − 5h. Normalize to the map's pixel period. `NearestNode` at 964–1014 scans 20 rows by three columns with wrapped squared distance, keeping the first tie.
- `game/mapview.cpp:285–343,405–455,505–629,1492–1514`: lower corners are origin, SE, SW. Right corners are origin, E, SE. Each uses its own texture and three vertex lights. The base polygons expand some edges one pixel. `game/terrain.cpp:210–223,909–977` explains incident textures and light computation. The SW move at 953–955 revisits the center. Verify this quirk before recomputing stored light.

### Containers and observed exceptions

`game/controls.cpp:2636–2652` and `game/gamefile.cpp:69,146–181,281–307,707–724` identify WLD/SWD. `LoadHeader` checks the ten-byte WORLD_V1.0 signature. The game LoadMap consumes it, reads the header and continents, then loads WORLD. NewTrans and map cleanup precede spawning animals. Editor SaveMap has a coordinate transposition comment. No SWD files were present here.

| WLD byte offset | Observed format and reference |
|---|---|
| 10 | MAPHEADER, 82 bytes (`include/cntrl.hpp:16,61–72`). Title occupies 20, little-endian width/height at absolute 30/32, set and player count at 34/35, author 20 bytes, seven u16 X values at 56 then seven Y at 70, faulty flag and seven nations. |
| 92 | 250 continent entries, 9 bytes each (`include/objinfo.hpp:13–27`). Local CONTI files are 2,250 bytes. |
| 2342 | WORLD class 10001, plain RECT made of four i16 values (`include/rect.hpp:9–10`). The first four rectangle bytes double as the format discriminator. |
| 2352 | For each of 14 stored planes, MAPLAYER class 10000, RECT, MEMORY class 1, u32 length, width × height bytes. See `game/world.cpp:190–241,249–278`, `game/maplayer.cpp:193–209`, `game/memory.cpp:195–211`. |
| Following planes | Animal records (kind byte and two u16 coordinates) ending in 0xff. The terrain viewer leaves gameplay initialization for later. |

**Installed measurements.** 48 of 49 maps follow the plain world framing above. The header dimensions disagree with the WORLD in MISS201, 203, 204, 205, 207, 208 and 209. MISS201 reports zero width but has a 64 × 96 world. WORLD::Publish replaces map dimensions, so read the world rectangle and verify every plane against it. In MAPS3/AKARTE08.WLD the expected class at 2342 is zero, 10001 appears at 2344, the first plane is shifted, and the next plane returns to the ordinary boundary. Reject this file with a diagnostic. No evidence yet for how DOS handles it. Never silently insert two elevation bytes.

## Rendering and assets [S, D, F]

- `game/bbfile.cpp:181–211,237–252` opens via intdos with path fallback. `game/classreg.cpp:70–97,115–154` dispatches tagged objects through a class registry, ID u16, zero null. `game/resfile.cpp:14–19,129–179,250–270` pairs IDX and DAT by 16-byte name, file offset and type with transient fields. IO.IDX has 264 entries in 7,396 bytes, consistent with a four-byte count and 28-byte records. The destructor can rewrite the index. Native loaders must stay read-only.
- `game/textures.cpp:369–416`, `include/textures.hpp:6`, `game/display.cpp:596–610`, `game/imagefile.cpp:351–439`: set 0/1/2 selects suffix 5/6/7. Each TEXn.LBM is an IFF PBM with a 256² indexed BODY, 8 bits per pixel and row compression. Control 0–127 copies the following count+1 bytes, 128 skips, 129–255 repeats one byte 257−control times. PALn.BBM supplies a 768-byte CMAP. GOUn.DAT is 65,536 bytes, indexed by shade row and texel. Use explicit big-endian IFF chunk lengths and even padding. DOS writes six-bit color channels (`game/palette.cpp:198–220`).
- `game/groundtab.cpp:9–59,61–68,168–250`, `include/ground.hpp:27–37`, `include/decor.hpp:6–19`, `game/owner.cpp:47–106`. The table layouts below were located by comparing records and address differences against D. They are data in the user's executable. Open it read-only as a byte stream, never execute or link it. File offsets are build-specific. Do not copy the tables into source. Verify size and layout before indexing.

| Data | S2 address | File offset in D | Record layout |
|---|---|---|---|
| Ground | 0x1f9414 | 0x1c9a14 | 23 × 10 bytes, kind, unknown, texture u16, three pairs with edge first |
| Blend | 0x1f94fc | 0x1c9afc | 14 × 3 × 14 bytes, by current kind, set, neighbor kind |
| Texture | 0x1f9748 | 0x1c9d48 | 24 × 29 bytes, twelve 8.8 UV words, flat u16, three minimap bytes |
| Decor | 0x1fbecc | 0x1cc4cc | 55 × 9 bytes, signed file, two u16 shape indices and two short properties |

- `game/mapview.cpp:549–777,785–893,941–956`: flat shade 64, otherwise use layer 12. Adjacent unequal textures blend when the flag is zero. Draw a transparent strip from the neighboring ground's set into a wedge ending at the triangle centroid. Roads follow, with exceptions for some shared edges. `asm/s2asm_obj03.asm:67–77,686–752,847–881` clips, interpolates and scans right to left, then performs texture and shade lookups. Pixel-exact rounding and clipping remain open. `game/display.cpp:68–71,124–136`, `game/palette.cpp:626–694` cycle 240–247 and 248–251 by one after more than eight timer units.
- `game/gamectl.cpp:203–260,482–540`, `game/starray.cpp:269–306`, `include/starray.hpp:10`: full-memory MAP_n_Z.LST, low-memory Y. Array ID 20000, u32 count, u16 presence per slot then a tagged object. Each installed Z file has 3,200 slots and 1,124 nonempty entries including a palette (5), sprites (2), shaded bobs (4) and shadows (7). `game/palette.cpp:345–350` gives a u16 palette length. `game/bob.cpp:196–228,236–260` gives signed hotspot, RECT, tagged MEMORY for nonempty images and u16 row offsets. `asm/s2asm_obj11.asm:1–50` uses count, pixels, gap, terminating 0xff for sprites and omits pixels for shadow masks. Type 4 has its own coding.
- `game/mapview.cpp:1104–1170,1624–1650`, `game/objpics.cpp:21–74,104–135`, `include/shapes.hpp:25–37`: shadow then picture, position minus hotspot. Mature trees cycle through eight poses with per-node phase, using blocks of 15 per species. Other branches include stones, decor, figures, flags and buildings. Normal shadows scale RGB by 192/256 then match palette by squared channel deltas weighted before squaring by 29,65,15 (`game/gamectl.cpp:211–220`, `game/palette.cpp:109–133,229–252,418–426`). Visibility, mission graphics and actual gameplay objects need separate verification.

## Roads, flags, carriers and wares [S high, runtime open]

| Question | Findings and implementation-sensitive dependencies |
|---|---|
| Topology | `include/game.hpp:6–13`, `include/g_flag.hpp:10–23`, `include/g_way.hpp:8–47`, `game/g_way.cpp:104–122`. IDs are 16-bit. No ID is 0xffff, open end 0xfffe. A flag has six neighbor/road pairs and room for eight wares. A segment indexes flags at positions 0 and n+1 and stores n interior x/y points. |
| Construction and splits | `game/trans.cpp:247–265,338–395,414–454,560–564`, `game/g_flag.cpp:445–642`. NewFlag can split a road. Completing a road links both ends and requests help or a boatman. Splitting changes figure assignments, queued goods and orders. `game/maproad.cpp:41–128` writes reverse directions at the adjacent node and updates the right triangle's mountain marker. |
| Search | `game/range.cpp:149–248,271–289`, `include/range.hpp:10–15`. NextFlag searches from destination toward origin, returning its predecessor on reaching the origin. WalkTransNet scans increasing integer distances and slot IDs, then directions 0 through 5. It skips unfinished ends, marks closed nodes and only replaces a strictly more expensive path. Fresh hits are deferred. Record reuse can affect ties. |
| Cost | `game/transport.cpp:22–23,175–220`, `game/g_way.cpp:18–22,205–208`, `game/g_flag.cpp:131–137`, `game/aimer.cpp:495–524`. Base length n+1. Wares use limit 250, allow water and include both loading costs. Road loading uses usage if busy, otherwise 10. Neighbor flag cost is zero for up to four wares, then count minus three. Walking recruits use mode zero. |
| Assignment | `game/orders.cpp:309–328,472–577` → `game/range.cpp:340–389` → `game/buildings.cpp:656–684` → `game/houseaimer.cpp:298–331,411–462` → `game/aimer.cpp:114–160,539–600`. The order selects a store, dispatches a traveler and changes role on arrival at a matching endpoint. |
| Hauling | `game/road_carrier.cpp:109–245,248–411`, `game/transport.cpp:146–220,256–396`. A waiting carrier polls when (ID + gameTime) mod 3 is zero. It handles pickup, traversal, exchange, blocking and delivery along one road. Keep next-hop and final order flags separate. Wares enter at the head. Best preserves the last eligible tie for highest priority. Delivery passes through `game/houseaimer.cpp:158–169,240–258` and `game/buildings.cpp:722–755`. |
| Road life | `game/trans.cpp:875–893,1141–1142`, `game/g_way.cpp:20,90–99,327–337`, `game/road_carrier.cpp:284`. Qualifying uses age a normal road without an outstanding order. Age 100 promotes it and requests a donkey. Positive age decays on road ticks. Routing load is distinct. |

**Open edge cases.** Best filters a reservation before Take checks it (`game/transport.cpp:294–315`). A swap may omit the on-carrier transition (`game/road_carrier.cpp:375–379`). Split allocation failure at `game/g_flag.cpp:509–516` is unchecked. Test outcomes with controlled traces. Do not reproduce unsafe memory access.

## Settlers, buildings and production [S high, exact scripts partial]

1. `game/trans.cpp:702–746` calls site checks (`game/sites.cpp:664–743`) and attaches the southeast flag. `game/buildings.cpp:239–317` occupies HQ immediately. Uneven medium/large sites other than harbors may require leveling. Arrival and leveling lead to StartSite (`game/aimer.cpp:226–242,442–462`). Builder orders request materials (`game/orders.cpp:512–545`).
2. `game/buildings.cpp:2305–2317,1248–1263,1449–1531` starts construction on arrival, consumes materials in cost order and waits on shortages. MakeReady routes to workforce, garrison or inventory. See `include/building.hpp:44–56,88–126,171–188` for packed fields and `game/gametabs.cpp:114,185–225` for costs and types.
3. `game/orders.cpp:603–651` chooses the lowest eligible held-plus-ordered slot, keeping earlier ties. `game/buildings.cpp:1299–1344` packs held and ordered counts in low and high nibbles. `game/orders.cpp:256–328` ages requests and retains up to 20 via minimum replacement. Preserve iteration order.
4. `game/buildings.cpp:792–897,1167–1294` scans ascending IDs, skips unstaffed workplaces, and prioritizes output, existing production, then new work. Generic production checks inputs before consumption. Example from `game/gametabs.cpp:204–206`: sawmill, carpenter, wood to boards, five production steps. Delivery uses a real worker leaving and returning (`game/buildings.cpp:902–924,1020–1075`, `game/houseaimer.cpp:170–176,259–283,438–462`). Verify mode changes and inclusive tool selection at `game/buildings.cpp:841–863`.
5. `include/figure.hpp:10–188`, `game/figures.cpp:101–127,420–505,559–590` pack movement, waiting, owner and role-dependent payload. Used slots run in ascending ID order. Go starts byte progress with negated speed. Step accounts for overshoot, linked occupancy and role-specific blocking. Some checks use gameTime modulo 4 or 7. Slope speed shares a four-phase index. Idle handlers distinguish road, house, map, wandering and carrier roles.
6. Animation can change state. Woodcutters inspect up to five candidates within six rings on their continent and use RNG (`game/buildings.cpp:128–135,1759–1775,2008–2057`). `game/mapaimer.cpp:49–104,427–436,593–677` and `game/houseaimer.cpp:332–360` lead to felling. `game/gamectl.cpp:248–254` loads ROM_ANIM.DAT. `game/anims.cpp:83–87,138–170` interprets steps including FellTree (`game/owner.cpp:154–169`). Completion sends a worker carrying wood back (`game/aimer.cpp:270–306,464–473`, `game/mapaimer.cpp:321–326`). Script opcode timing needs validation. Keep script-driven transitions in simulation even when headless.

## Persistence [S, F high for framing, partial for state]

**Gold desktop, high confidence from source.** In the game branch of
`game/desktop.cpp:633–640,1403–1418`, F1 opens Load and F2 opens Save
when unpaused. Each closes the other before bringing its window forward.
`game/gamemenu.cpp:439–445,977–993` connects the options and directory
selection to those operations. S toggles building status, L the map and
F9 the readme (`desktop.cpp:649–652,694–697,718–721`). These are distinct
from the editor assignments. `game/gamemenu.cpp:862–916,955–1015,1094–1136`
defines ten manual buttons, a load-only autosave row, numbered descriptions
and four tick intervals. `game/trans.cpp:1178` advances the counter during
play. The [Gold dialog trace](GOLD_SAVE_INTERFACE.md) records DOS mouse
tests, pixel comparisons, keyboard extensions and native recovery policy.
See [native v1](NATIVE_SAVES.md) for storage.

- `include/gamemenu.hpp:8–26`, `game/gamemenu.cpp:985–993,1012–1136`. SAVE/DIR.DAT indexes slots 900–910. The directory can be updated before a failed save. `game/gamefile.cpp:369–460,466–561,670–692` writes WORLD, TRANS, CONTI, CNTRL, DESKT, MAILS, COMPY in order with a three-digit suffix and .DAT extension. Map-only uses plain WORLD and CONTI. In-session load begins with TRANS under splitting, then WORLD, CONTI, CNTRL, DESKT, MAILS and COMPY. Startup reads controls early and uses a different order.
- In both supplied WORLD saves class 10001 is followed by signed -1, RECT, then 14 length-prefixed payloads. In `game/world.cpp:190–241` equal length to area means raw. Otherwise the first byte selects an escape, count 4–255 repeats the next byte, smaller counts denote a literal escape (`game/s2_7ef2a.c:30–112`). A read-only count check expanded all compressed payloads to their expected sizes, 64 × 96 and 128 × 128. `game/helpers.cpp:50–51,241–266` calls Expand with two arguments while its C definition takes three and returns void. Calling convention and equal-length compression behavior require a binary trace.
- `include/trans.hpp:8`, `game/trans.cpp:965–1066`. TRANS 11100 carries dimensions, capacities, manager state, players, events, raw shots and seven phase/frame/row counters. The used shot count may be missing. `game/g_flag.cpp:391–440`, `game/g_way.cpp:342–388`, `game/recarray.cpp:237–267` preserve allocation/free state. Avoid reassigning live IDs on load.
- CNTRL is a raw GAMEDATA block (`include/cntrl.hpp:92–135`), 578 bytes in both samples. DESKT is per desktop, MAILS per player and COMPY includes regions and boards (`game/display.cpp:424–452`, `game/mailbox.cpp:125–181`, `game/computer.cpp:119–147`). Field layouts, unknown bytes and slot consistency need further study. M001 does not load or write slots.

## Platform boundary and next evidence

DOS interrupts, DPMI memory, VGA/VESA banking, input drivers and Miles calls cross the platform boundary. See `game/irqhook.cpp`, `game/dosmem.cpp`, `include/dpmi.hpp`, `game/screen.cpp:236–359`, `game/vesa.cpp`, `game/keyboard.cpp`, `game/mouse.cpp`, `asm/s2asm_obj08.asm` and `game/music.cpp:28–70`. AIL_startup and AIL_start_sample are declared extern, with no supplied implementation. Use native presentation and monotonic time. Keep DOS byte widths explicit.

Remaining names such as `game/s2_74350.cpp:16–46` (agent 18), `game/mapview.cpp:19–30,1483` (partial class view and unknown virtual), and `include/gamefile.hpp:19–24` are unresolved. There are 132 FISHY annotations across 49 files. Treat annotations as leads. Compare controlled DOS viewport captures and timing/RNG traces for this exact build when available. M003 now exercises equal-cost routing on native fixtures. Remaining milestone gates are in [MILESTONES.md](MILESTONES.md).

### Follow-up on header interpretation

[libsiedler2 comparison](RTTR_COMPARISON.md) suggests interpreting the 24 bytes before the texture-set field as either a title or a 20-byte title with size hints. Their mismatch does not necessarily mean a damaged map. AKARTE08 is a separate structural anomaly. The upstream repair is documented for testing, with no silent substitution in M001.

## M002 world queries

### Local geometry and occupancy [S high, F checked below]

- `game/terrain.cpp:204–223,268–274` and `game/sites.cpp:59–198` put wedge zero between NE and E. Reading clockwise gives NE.lower, center.right, center.lower, W.right, NW.lower, NW.right. Each index masks to six bits. For a step d, wedges d and (d + 1) modulo six straddle the edge. Either can permit walking or land connectivity. Swimming needs water on both sides. Snow, swamp and lava join land but cannot be walked on. The kind shared by fake water and mountain meadow permits houses without fertility. Texture 17 contributes no positive terrain bits. Texture 19 excludes sites.
- `include/map.hpp:115–116,176–242,251–286`, `game/figures.cpp:141–161` and `game/owner.cpp:574–577,1207–1230` separate the temporary figure block in height bit 7 from slope and from road blocking. Slope takes the greatest absolute difference to a neighbor using the low seven bits. The right face carries mountain-road and border bits. The lower face carries the harbor bit. Owner 7 denotes unclaimed land. High visibility bits do not grant ownership.
- `game/terrain.cpp:1477–1492` and `game/gamefile.cpp:146–181` explain why editor HQ markers share the flag encoding. Gold removes those markers when starting a game. Queries preserve the raw planes and consult separate read-only endpoint facts. `game/trans.cpp:134–168` initializes ownership through `game/owner.cpp:597–610`. All ordinary installed WLDs have unclaimed owner bytes. M002 reads snapshot ownership without simulating a territory claim.
- `game/sites.cpp:202–415,478–490,645–695,739–753` derives site permission from terrain, objects, occupied footprints, roads and neighbors. A tree can be passed but excludes new roads. A road may still permit a flag. Flags cannot be adjacent. A house needs an available southeast entrance or an existing non-landing flag there. Mines require mountain ground and allow an entrance up to three higher. Meadow houses allow one higher with slope at most three. Trees or a height difference above two on the second ring limit houses to small. A second-ring building or a road or flag on W, NW or NE can limit them to medium. The repeated outer height test in the reconstruction gives no separate medium-height threshold. The decoration blocking field is a little-endian word at record offset 5 in the existing nine-byte record (`include/decor.hpp:6–13`). Read it for mission decorations too.
- `game/actwin.cpp:134–137,163–205,221–253` separates potential site size from owner permission. The landing distinction follows AnySwim. Harbor, military and HQ checks involve additional conditions. A general site result alone cannot authorize them.
- `game/sites.cpp:540–584`, `include/g_way.hpp:14`, `include/panel.hpp:61` and `game/roadpanel.cpp:99–134,170–182` govern forward road steps. Water requires a swimmable edge and fewer than four preceding steps. A non-flag target must be owned, road-free and off the border. Normal land steps use walkability at the destination or across the edge, then the site's road bit or a flag. Do not silently add an owner check to a plain land step. The panel separately checks the actual endpoint owner. `game/terrain.cpp:868–902` is a cursor hint that can return an endpoint before inspecting the water edge. `game/cursorpanel.cpp:46–73,83–137` adds separate path search and split behavior. These are distinct from the direct step query. Confirm the panel's player versus mask conventions when live players exist.

### Independent map checks [F high for these files, DOS execution open]

The test-only lighting calculation combines the six signed slopes of `game/terrain.cpp:909–977`. After the first three moves, moving SW from NE revisits the center. For masked elevations, let W and WW be one and two steps west, WSW be the southwest neighbor of W, and C the center. The resulting signed sum is `2*W + WW + 3*(WSW - NE - C)`. Clamp `64 - 3*sum` to 0 through 128. This predicts **921,600 of 921,600** stored light bytes across 48 plain WLDs. It supports the recovered cursor sequence. It does not establish DOS scan conversion or final colors.

Site calculations match **921,591 of 921,600** stored bytes. Only `MAPS3/AKARTE02.WLD` has bit 7 set on right triangles, at ten nodes. Nine nodes store 0x09 where the game calculation yields 0x68. At (85, 13), for example, the stored byte allows a flag. The game calculation permits passage only. The center border branch in `game/sites.cpp:282–291` is excluded from editor builds. Clearing only those ten high bits in a temporary buffer resolves every difference. The original origin of these marks and the time of any in-game refresh remain unknown. Preserve the layer unchanged and expose both values.

**Shifted map experiment.** In `MAPS3/AKARTE08.WLD`, removing the extra zero word before WORLD leaves 18,430 elevation bytes before the next tagged plane for 128 × 144 nodes. The installation test tries two hypotheses in memory, then sends each through the strict decoder and recomputes both dependent layers.

| Hypothesis | Stored lighting matches | Stored site matches |
| --- | ---: | ---: |
| Repeat the last available height twice at the end, following the libsiedler2 policy | 11,376 / 18,432 | 17,513 / 18,432 |
| Restore the two zero bytes at the start of the height plane | 18,432 / 18,432 | 18,432 / 18,432 |

The independent checks strongly favor front alignment on this file. They cannot establish missing high occupancy bits, the editor's failure mode or how the original game loads it. M002 provides a regression experiment only. Normal loading stays strict. See [verification](M002_VERIFICATION.md) and the [secondary comparison](RTTR_COMPARISON.md).

## M003 flag and road network

These findings describe the supplied Blue Byte reconstruction. The [native checks](M003_VERIFICATION.md) exercise the interpretation on synthetic graphs and original map data. Neither the tests nor the RttR implementation establish the result of a DOS play session.

### Flag and road edits [S high]

| Evidence | Observed behavior and Rust boundary |
| --- | --- |
| `game/owner.cpp:574–590`, `include/map.hpp:210–211`, `game/actwin.cpp:134–137,221–291,325–350,1045–1056`, `game/g_flag.cpp:50–67` | Owner uses the low three bits, with seven unclaimed. The action menu requires owned land and local flag permission. Explicit placement selects a landing where any edge permits swimming. A waterway can start at an owned flag there. The HQ removal exception requires buildings outside M003. |
| `game/sites.cpp:540–584`, `game/roadpanel.cpp:43–65,78–139,144–211`, `include/panel.hpp:8,61` | The panel supports a temporary open road, one-step backtracking, stopping and finishing at a friendly flag. Walking requires suitable terrain and a free site or flag. The land predicate has no independent interior owner check. Water requires two wet incident triangles at each step and at most four steps. Ordinary water destinations require owned, non-border space without roads. The flag exception still goes through the panel's owner check. |
| `game/cursorpanel.cpp:83–179`, `game/trans.cpp:242–330,338–395,414–454,569–590`, `game/g_flag.cpp:445–516` | A new flag can split an existing road. The cursor's automatic branch join requests type 1, even where an explicit placement offers a landing. A new endpoint on a draft uses the join path to avoid splitting its own preview. The two split roads inherit the old travel kind. A road has two distinct flags, a free direction at each end and one more step than interior points. Removing a flag cancels a draft from it and removes its roads. No automatic splice. |
| `game/trans.cpp:386–395`, `game/owner.cpp:129–136`, `include/decor.hpp:6–13` | On a completed path, removable decoration disappears at interior points. The German executable stores this word at offset 7 of each nine-byte record beginning at 0x1cc4cc. All 55 words passed the boolean check. Flags replace the map object at their location. Carrier recruitment, road age and existing loads are outside this milestone. |
| `game/maproad.cpp:41–144`, `include/g_way.hpp:9–14` | Two-bit fields store E, SE, SW edges and the node surface in ascending bit order. Reverse travel writes the opposite edge at the other node. Normal and water surfaces use 1 and 3. Mountain appearance depends on a separate right-triangle bit set from any mountain at the node. |

### Automatic construction on terrain [S high, DOS spot checks]

* `game/gamewin.cpp:210–244` sends both press and double-click through
  `NearestNode` and `CURSORPANEL::SetCursor`. In `game/cursorpanel.cpp:46–137`
  a neighbor uses a direct step. A distant click invokes `FindPath` with
  20 levels and the continent shortcut off. This works for waypoints too.
  `game/roadpanel.cpp:99–139` distinguishes reversing the last step, extending
  an open preview and finishing at a friendly flag. `game/ctrlpanel.cpp:28–55`
  sets the panel's player index separately from the visibility mask.
* When the cursor stays put, `game/gamewin.cpp:229–238` and
  `game/desktop.cpp:1214–1222` toggle the action window. The road controls
  are in `game/actwin.cpp:1050–1082`. A reverse step pops one edge and
  keeps construction active. Reaching a friendly flag by another edge
  calls `PANELBASE::Finish`, which stops the cursor and removes the preview
  before requesting a connection (`game/roadpanel.cpp:77–134,191–212`).
  `TRANS::BuildRoad` rejects identical endpoint IDs with `ROADERR_SAMEFLAG`
  before inserting the segment (`game/trans.cpp:338–355,402–409`).
  This explains the [observed exit after longer drafts](M009_VERIFICATION.md#starting-flag-cancellation).
  The separate `PANELBASE::Cancel(flag)` call at `game/trans.cpp:287`
  handles flag removal. It is unsafe to infer a demolition request from a click.
* `game/mouse.cpp:18,220,412–441` uses a double-click threshold of 20
  nominal 60 Hz timer interrupts. Motion beyond two pixels on either axis
  resets the DOS candidate. Both press types enter the same game window handler.
* `game/flood.cpp:26–149,164–167` seeds the destination at level 20 and
  searches levels 19 through 1. Each edge costs one. The start and target
  bypass the interior predicate. Land interiors require passage, an unblocked
  site and no road. Non-flag water interiors require all-water terrain and
  no road. `MakeRoute` follows increasing levels from the cursor. Moving NW
  then E starts the candidate ring at NE. Clockwise order continues E, SE,
  SW, W, NW. `game/random.cpp:33–79` draws once per selected edge, including
  unique choices, and reduces modulo the number of eligible neighbors.
  This selection rule differs from freight routing below.
* `game/sites.cpp:540–607` and `game/terrain.cpp:868–902` distinguish legal
  forward moves from displayed hints. Only the unused donkey construction
  mode imposes a one-level slope limit. Ordinary slopes affect the hint
  and later travel, with no extra search weight. Water has four total steps.
  `game/mapview.cpp:106–109,1697–1752` uses the masked destination height
  minus the tip height. Level ground selects slot 60. Positive grades
  select 61–63, negative grades 64–66, saturating at magnitude three.
  A flag gets the grade halfway along the edge and marker 20 on its node.
  Slots 67 and 21 mark reversal and the tip. `game/desk.cpp:464–482,570–620`
  switches between the original road hands. Installed map lists confirm
  green or green/yellow at magnitude 0–1, amber/yellow at 2 and red at 3+.
* The [DOS and native comparison](M009_VERIFICATION.md#automatic-road-construction)
  confirms a remote flag connection and a free waypoint. Exact RNG phase,
  failure popups, complex splits and waterway traces remain open. See D45.

### Backward search and ties [S high, I for equivalence]

- `game/range.cpp:149–288`, `include/range.hpp:10–15`, `game/aimer.cpp:505` and `game/transport.cpp:22,207` determine the next flag from a search **starting at the destination**. The requested origin's predecessor is the next hop. The inclusive find bound is 250. Open ends, completed visits and the immediate predecessor are skipped. The walking call excludes water and uses step count. The ware call enables water and both loading terms.
- `game/g_way.cpp:20–23,51–63,205–208` and `game/g_flag.cpp:131–137` add busy road usage, or 10 for an idle road, plus zero through four waiting wares and count minus three thereafter. This charges the newly reached flag in the backward search, including the sender and excluding the final destination. The eight-place limit is in `include/g_flag.hpp:10–23` and `game/transport.cpp:21`. Loads in the current tests are external samples.
- The scan advances by integer cost and ascending temporary hit slot. Neighbours are visited E, SE, SW, W, NW, NE. A strictly lower candidate changes the predecessor and cost in place. `game/recarray.cpp:123–175` allocates the lowest free slot. Only after expansion is that slot free. All implemented weights are positive, so a newly discovered flag cannot be due at the current cost. This supports an ordered frontier without the original distance-by-distance scan.
- Example from `src/roads/tests.rs` — the goal discovers a four-step neighbour in slot 1 and a two-step neighbour in slot 2. After freeing slot 0, the latter discovers another flag at cost four in slot 0. That flag wins the next tie. Walking takes the three-segment path at cost six. With idle ware costs, the two-segment alternative wins at 26. The separate forward relaxation oracle in `tests/routing.rs` verifies minimum **cost and reachability** independently of slot order.

### Road and flag presentation [S and F high for inputs, DOS output open]

`game/mapview.cpp:780–895` defines three textured road quads and a node cap, with transparent index zero. The edge strip spans u=192…239, with v starting at `16 × (texture − 1)`. Caps span u=240…254. The fixed-point offset is 127 in 8.8 coordinates. The mountain override uses texture 11. Water uses flat shade 64. Other surfaces interpolate endpoint lighting. Preserve unwrapped projected neighbours for seamless height and clipping.

`game/settings.cpp:37–38`, `game/gamectl.cpp:482–523`, `game/flagpics.cpp:16–66`, `game/mapdraw.cpp:787–807` and `include/player.hpp:212` select nation, season, phase and player color. The installed Roman lists have 550 and 600 slots for standard and winter respectively. Type 4 images start at slots 100 and 140, with type 7 shadows ten slots later. The shadow is drawn first. The low three bits of flag ID plus animation phase select a frame modulo eight. `asm/s2asm_obj11.asm:7–15,279–326` describes transparent, literal, player-shade and solid runs. Width terminates a shaded row. Only shade runs receive the player base, 128 for the fixture. The installed lists validated for all three terrain sets.

### Questions still open

- Compare controlled DOS traces for simultaneous edits, returning to a preview, coastal split behavior and ownership across real border changes. No territory propagation, click-to-path construction, donkey upgrades or building attachments are modeled.
- `game/trans.cpp:599–610` resolves a neighbour back to the first matching direction. When two flags have parallel roads, that lookup may disagree with the cheaper segment used by the search. Rust retains the chosen physical path. Verify actual actor behavior before relying on segment identity for dispatch.
- Compare original output at sloped junctions, mixed land and water caps after demolition, road and terrain blend overlaps, flag clipping and phase after ID reuse. The native tests fix regressions relative to native frames only.

## M004 headquarters and first delivery

### Start and inventory [S/D high, I for single-player limits]

- `game/main.cpp:280–304` supplies player starts. `game/sites.cpp:664–671,761–775` checks for room for at least a small house, excluding a mine, and ten unowned nodes. `game/trans.cpp:95–101,685–746` claims the union of the HQ, southeast entrance and their immediate neighbors. The HQ uses an ordinary entrance flag. `include/map.hpp:244–249` and `game/maproad.cpp:149–154` identify the SE stub. M004 uses a fresh WLD start and requires a usable entrance. Reuse of a preexisting live flag is outside this setup.
- `game/buildings.cpp:239–286,2425–2442`, `include/building.hpp:171–187` and `game/gametabs.cpp:262–264` place the HQ in the store group with an inventory, ready and manned, picture 0, influence 10 and sight 12. The footprint marks west, northwest and northeast. `game/owner.cpp:634–824,1075–1175` and `game/cursor.cpp:431` describe spread down to strength 1 and border edges with a differently owned third vertex. In the unopposed interior this gives 271 nodes including the center. The Rust spread stops at sheet edges while the initial claim wraps. Contested influence, visibility, campaign starts and close placements at the seam need separate tests.
- `game/trans.cpp:66–70,747–819`, `include/game.hpp:25–89` and `include/cntrl.hpp:45–49` define 39 startup records, including a zero-count tool. Resolving names to numeric IDs and matching the little-endian triples against the installed executable gave one match at file offset `0x1caf6a`, terminated by `0xffff`. The loader reads that data from the external file. Unlimited stock scales by 1, 2 or 4. World mode uses 2. This table does not establish the inventory of a scripted campaign mission.
- At normal stock, 23 nonempty ware types total 270 units, including 24 logs, 44 boards and 68 stones. The 168 figure entries comprise 52 helpers, 46 privates, eight donkeys and 62 specialists across woodcutting, forestry, carpentry, stonecutting, hunting, mining, metalworking, armoring, building, leveling, geology and scouting. The independent source calculation folds all 31 ware and 30 figure counts in numeric ID order, including zeros. The test fingerprints are `f1d8e1d66ee2702d` and `e9f84ecd0f303ed5` respectively. The installed bytes and source agree. No reference arrays are shipped.
- `game/trans.cpp:1164–1166,1190–1251` and `game/playerst.cpp:30–42` explain the later change in helper supply. Every 240 frames with offset one, each participating store receives a share of land divided by 200 and store count, minimum one, limited by the stock cap of 100. Compute room before converting helpers to privates. At the default 100% setting, each conversion consumes a sword, a shield and a beer. In the demo the first pass trains six and admits one new helper. This is separate from staffing roads. No soldier deployment is simulated.

### Staffing and motion [S high, D for speed inputs]

`TRANS::BuildRoad` in `game/trans.cpp:338–395` creates a helper order against the **from** flag of a finished land segment. Water requires a boatman. `game/orders.cpp:112–140,256–330,407–457,472–546`, `game/range.cpp:325–387`, `game/inventory.cpp:330–374` and `game/buildings.cpp:656–714` connect requests to reachable stores, availability and the shared home gate. A road being built does not itself put a worker on the road.

`game/houseaimer.cpp:299–328,411–434` and `game/aimer.cpp:129–157,495–524,529–620` distinguish leaving the store, enlisting for a route and taking the job. At the southeast gate, compare the actual order destination. If different, enlist for the first road. At a completed approach, either endpoint of the road whose order matches can settle the worker. Settlement marks it busy. Building a road toward the HQ exercises this distinction.

`game/figures.cpp:59–63,101–125,420–450,483–524,559–590` and `include/figure.hpp:25–26` describe the directional move, default speed 14 and remaining byte initialized to 256 minus speed. Reaching zero ends motion and idle work follows on another pass. A signed rise above 1 or below −1 selects an uphill or downhill row. The shared four-phase index advances before reading. All twelve table bytes matched the installation at `0x1cb288`. `game/trans.cpp:161,1095–1118` advances the phase before figures, then processes orders every 16 frames. The native run starts at frame 1. Its departure and arrival ticks are reproducible fixture results. Direct DOS timing comparisons remain open.

### Inventory to slot [S high for handoffs, I for demonstration endpoint]

`game/buildings.cpp:690–769`, `game/road_carrier.cpp:74–102` and `game/houseaimer.cpp:177–185,284–299` show a separate stock porter carrying a ware to the entrance. The porter attempts a deposit, then returns northwest with any load it could not deposit. This actor does not consume another road helper. `game/transport.cpp:175–250,277–354` provides eight physical places, routing, priority and pickup claims. For a single priority, older entries win. A reused slot need not be the oldest.

`game/road_carrier.cpp:109–173,246–411` checks for work when figure ID plus game time is divisible by three. Prefer the start below 30 percent of segment length and the far end otherwise. With no task, tend toward the midpoint. Road usage increases on work and decreases on failed polls. M004 reserves, approaches, picks up, carries and deposits at a real flag. Gold normally delivers into a building northwest of its flag. The user request in this experiment stops at the last flag. The board remains there and consumes capacity.

`game/trans.cpp:414–454`, `game/g_flag.cpp:445–516` and `game/figures.cpp:168–200` expose removal, split and interrupted-load handling. The drop path can destroy a ware. Rust keeps ownership and the actual tile through interruption. Details of relinking, passing, full-flag exchange and alternate return paths remain unresolved. See [D15–D19](DEVIATIONS.md).

### Presentation [S/F for art selection, I for composite output]

`game/settings.cpp:37–38`, `game/gamectl.cpp:256–257,482–523`, `game/mapdraw.cpp:84–85,174,462–477,622–674,804–811,985–1050,1052–1112,1171–1176` and `include/shapes.hpp` identify the Roman lists, building origin, door, pennants, flag slots, shadows and movement offsets. The HQ uses Roman list shadow 251, building 250 and door 254, pennants starting at 3162 with anchor (−18, −114), and door offset (+3, +5). `game/mapview.cpp:898–930` guides border placement. Roman marker selection at slot zero remains an interpretation.

`game/gametabs.cpp:132`, `game/walker.cpp:45–99`, `include/walker.hpp:10–15,37–50`, `game/abob.cpp:111–118,397–423,473–481` and `asm/s2asm_obj02.asm:22–76` connect board carry picture 23, flag sprite 2223 and the WALKER, dictionary and ABOB records (502, 501, 500). The bounded reader selects just the two needed poses from JOBS.BOB and CARRIER.BOB, including body variants, six directions and eight frames. Native fixtures cover camera cache reuse, movement and handoffs. Original DOS comparisons for overlap order, gesture selection, door phases and border pixels remain open.

## M005 construction and timber

### Sites and work crews [S high for rules, I for scheduling conflicts]

- `game/trans.cpp:702–747,819–824`, `game/buildings.cpp:239–318` and `game/owner.cpp:1182–1200` link a building to its southeast entrance, select the site phase and distinguish ground needing preparation. On land the woodcutter uses a small site. The mill requires medium capacity and preparation on uneven ground.
- `BUILDINGS::MeasureSite` in `game/buildings.cpp:1536–1578`, `game/aimer.cpp:226–242,442–472` and `game/maproad.cpp:184–203` give the seven masked heights and integer division by seven. The leveler approaches the gate, goes west and works at five outer nodes, then grades the center and entrance. The next assignment is a builder. Movement conflicts between simultaneous surveys remain unverified.
- `game/gametabs.cpp:114,189–206,292–312` identifies building costs, size, occupation and tools. A hut requires two boards. A mill requires two boards and two stones. The builder, leveler, woodcutter and carpenter require a hammer, shovel, axe and saw respectively when trained from helpers. See `game/inventory.cpp:330–395`, `game/orders.cpp:338–396,407–457,472–546` and `game/buildings.cpp:656–782` for staff, stock and order handling.
- `BUILDINGS::BuilderArrive`, `Build`, `MakeReady` and `Tick` in `game/buildings.cpp:2305–2320,1449–1535,1252–1297` and `include/building.hpp:55–56` distinguish waiting from work. Try on arrival. Take one unit in building-material order, beginning at step one. A pulse at steps one through eight increments the counter. Only the next pulse can use another unit or finish. The builder goes home and the finished workshop requests its own worker.

### Transport, recipients and production [S high for local rules, I for arbitration]

`TRANS::Tick` in `game/trans.cpp:1095–1119,1164–1169` advances the frame first. Figures precede the 240-frame goods request, 16-frame order and offset 48-frame building checks. `ORDERS::RequestWares` in `game/orders.cpp:603–651` considers existing stock and pending requests. `game/road_carrier.cpp:346–369`, `game/houseaimer.cpp:145–182,240–284` and `game/transport.cpp:175–215` distinguish an intermediate flag deposit from walking into the destination building. A final flag arrival alone cannot credit stock.

`BUILDINGS::PutAtFlag`, `GiveToSite` and `BUILDING::Prio` in `game/buildings.cpp:1027–1083,1116–1153,1370–1422`, `game/priority.cpp:49–56,110–118`, `game/range.cpp:25,394–474` and `include/range.hpp:15–16` give two distinct searches. Find a recipient within weighted cost 245, then route actual freight. The default score is 5 for ordinary storage and 100 for a staffed site still needing the material. A mill below capacity uses the integer average of one part missing percentage and three parts setting 70. Compute filled percentage from stock **plus inbound** before subtraction. Subtract integer distance divided by ten from a positive score, floor at one, retain the first equal result and stop after ten positive hits. The initial native search excluded water. [M014](#m014--boatmen-on-short-waterways) admits staffed crossings.

`game/gametabs.cpp:189–206` and `game/buildings.cpp:792–844,884–933,1167–1297,2388–2424` separate work, output and animation. A sawmill accepts six logs. Start with one log, advance five production pulses, produce one board, then send it out on the next opportunity. The saw sprite does not trigger output. For the woodcutter, the 14-pulse work period waits for the worker to return. The log comes from field work. Finishing the building timer creates no second log.

### Tree search and scripts [S/F high for sequence, I for path choice]

`game/buildings.cpp:125–136,1584–1594,1759–1777,2008–2060`, `game/owner.cpp:154–188,365–406` and `game/random.cpp` give the six-ring same-continent search. Move northwest at each ring, visit the six directions in order and select among the first five eligible mature trees by a gameplay draw modulo the candidate count. Exclude falling trees and kind five. `game/mapaimer.cpp:49–103,218–224,320–332,427–438`, `game/flood.cpp:164` and `include/figure.hpp` inform the bounded walk. `game/aimer.cpp:303–306` links the field job to the return cargo. The precise flood tie order, competing targets and transient obstruction rules remain open.

`game/figures.cpp:424–448,654–726`, `game/counters.cpp:94–105`, `game/anims.cpp:67–86,103–171`, `include/anims.hpp:10–22` and `include/romanim.hpp` explain the work counters. The installed `DATA/ANIMDAT/ROM_ANIM.DAT` has tag 21111 and 6,400 six-byte instructions in 38,404 bytes. The counter advances before its first fetch. Calls jump to the specified target. Returns, calls, sound commands, tree changes and termination consume no pose. Termination can occur inside a call. The bounded reader validates the subset used here.

An independent walk of the installed records gave 95 poses for chopping, 65 for leveling and 136 for the mill. The four intermediate tree changes follow poses 80 through 83, then the final operation replaces the tree with a fading stump after pose 95. The three builder programs yielded 28, 35 and 28 poses. The native test checks the four falling stages, the single log and the same result with zero redraws. Direct comparison with the DOS clock is still open.

### Roman presentation [S/D/F for inputs, I for animation and overlap]

`game/gamectl.cpp:244–257`, `game/mapdraw.cpp:122–137,454–477,518–636`, `game/gametabs.cpp:26–32,130–133,292–312,329–330,598–622`, `include/shapes.hpp:65–72` and `game/objpics.cpp:75–76,136–137` guide site layers, cropping, work pictures and item graphics. The Roman list uses pairs starting at 450 for preparation and 455 for foundation, and groups starting at 335 and 415 for the completed buildings, shadows, frames and doors. `JOBS.BOB` supplies professional walkers and return loads. `CARRIER.BOB` supplies road loads. Work poses come from `DATA/CBOB/ROM_BOBS.LST`.

The six signed horizontal builder offsets identify the installed executable location at file offset `0x1c872e`. The corresponding Roman building records start at `0x1c8718`, stride 36, with the mill five records later. Decode the door, starting point and six offset pairs from the verified executable at runtime. The native renderer reveals the frame and completed building from below. It reapplies the M002 height and light arithmetic from `game/terrain.cpp:909–977` at affected vertices after grading. The 13 new frame hashes in `tests/installation.rs` check native stability. Builder motion, door timing, ordering and exact crop rows still require matched DOS frames. See [D20–D24](DEVIATIONS.md).

## M006 desktop and mission scenery

### The two beach shapes

**High confidence, installation and reconstructed code.** The 24 December 2026
German DOS capture at 01:38:40 matches the coast of `DATA/MAPS/MISS200.WLD`
(64 × 64, chapter I). The wooden ship is the static wreck. At zero-based (32, 51),
row-major index 3296, the low object byte is 21 and the high byte is 200.
The resulting ID is `0xc815`, elevation 0. Rocks at (31, 50) and (33, 52)
both have ID `0xc80b`. The grey shape farther right is the pointing glove.
The closest beach node to the estimated pointer position is (34, 49), height 2,
object `0x0000`. The glove has no world ID. The player independently confirmed
the cursor identification.

| Trace | Evidence |
|---|---|
| `asm/s2asm_obj04.asm:33–64,289–322` | `GetMapHeight` and `GetMapObj` wrap each coordinate and use row-major addressing. The latter combines high and low planes. |
| `include/map.hpp:286`, `include/decor.hpp:6–13`, `game/owner.cpp:51–104` | The low byte selects a DECOR record. In the verified executable there are nine bytes per entry starting at file offset `0x1cc4cc`. File, picture and shadow precede two independent gameplay fields. Only 51 of 55 records are initialized. Ignore unused graphic records. |
| `game/missions.cpp:565–573`, `game/gamectl.cpp:627–641` | The chapter file `DATA/MISSIONS/MIS_0000.RTX` names map 200 and graphics list 0. `LoadMisBobs` opens one list selected by mission control. The map number alone does not establish which list to open. |
| `game/objpics.cpp:63–71,124–131` | `ObjPic` and `ObjShadow` add the terrain decoration base 500 only for file byte 255. Otherwise they use the active mission list with direct indices. Wreck kind 21 selects `DATA/MIS0BOBS.LST`, picture 0 (75 × 51, hotspot 46,49), shadow 1 (69 × 7, hotspot 41,5). |
| `game/mapview.cpp:1104–1171` | Skip unseen nodes. The static branch draws a normal shade-table shadow first and the picture second at the projected vertex. The old Rust parser discarded non-255 records before either operation. The missing ship was a lookup omission independent of clipping and sort order. |
| `game/bob.cpp:236–269`, `asm/s2asm_obj11.asm:1–55,685–716,726–853` | `BOB::DrawPart` subtracts signed hotspots, clips against the destination, selects the first visible row and dispatches the horizontal variant. The sprite blitters copy literal runs. The shadow blitters instead translate existing pixels and advance over transparent gaps. |
| `game/desk.cpp:464–482,537–620` | `POINTER::Create` loads `handa` from the desktop archive, a 32 × 32 sprite at DAT offset 576757 with hotspot 0,0. It switches among pressed, scroll and road variants. Scroll and road hands receive centered hotspots. |

**Cross-check.** Across 48 readable WLDs the old filter skipped 2,087 placements
on 12 maps. The five lists selected by initialized decoration records account
for 22 wrecks, 2,059 cave or related objects, five camp or ruin objects, one
Viking scene and zero skull piles respectively. The affected campaign maps
are MISS200, 201, 203, 204, 206, 207 and 208. Their mission scripts select the
same lists as the decoration entries. Other affected files are JAPAN,
AKARTE04, AKARTE09, AKARTE12 and KARTE08. The shifted AKARTE08 remains excluded.
The field-based choice on standalone maps is an inference. The DOS gameplay
branch actually consults the active list. No initialized entry requires list 5.
Scripted HQ overlays and mission events are distinct from these static objects.

### Site marks, input and desktop

| Confidence and source | Interpretation |
|---|---|
| High · `game/sites.cpp:478–490`, `game/mapview.cpp:1175–1198`, `include/shapes.hpp:6–24` | After the local object, a visible owned node gets an aid sprite only when the build-aid flag is set. Use the site size bits. Slots 50 through 55 represent flag, small, medium, large, mine, harbor. The lower triangle's harbor bit overrides only a large site. The visual category and permission to found a particular building are separate. |
| High · `game/mapview.cpp:107–110,964–1000,1693–1787` | Use a wrapped, height-adjusted nearest node. Stationary hover uses 22 or 40–45. While laying, mark legal steps by signed neighbor height difference. Level is 60, uphill 61–63, downhill 64–66, back 67. Endpoints also get a midpoint grade and node mark 20. The draft tip is 21. |
| High · `game/gamewin.cpp:211–267,388–392`, `game/desktop.cpp:317–354,641–655,924–950,1295–1355,2125–2128` | Left-down sets the cursor and opens, changes or closes the activity window. Right motion scrolls. Space and the third lower button toggle aid. The original spot lookup also tests neighboring large buildings. |
| High · `game/cursorpanel.cpp:77–156`, `game/actwin.cpp:211–350,441–479,617–657,1050–1085` | Owned sites offer contextual actions. The original can search toward a distant click. Adjacent steps, reversing, planting the endpoint, stopping, road removal and flag actions cover the current construction model. The two Roman pictures in `DATA/MBOB/ROM_ICON.LST` are 17 and 33. |
| High for resources, partial for layout · `game/deskdata.cpp:21–47`, `game/deskres.cpp:37–81`, `game/desk.cpp:209–222`, `game/controls.cpp:577–614,1445–1459,2357–2430`, `game/frame.cpp:49–91,179–211`, `game/font.cpp:286–294` | The unsplit desktop uses `msk10_1`, four corner ornaments and the 236 × 40 button surround. Named resources use a count and 28-byte index records. Validate the absolute offset and type against the paired DAT file. Decode type 2 RLE sprites, type 14 tiles and type 3 fonts with 224 optional shade glyphs starting at character 32. The 37 × 34 bottom buttons center icons 32, 174, 65 and 44. |
| High for inventory addressing · `game/bldwin.cpp:348–389,919–955`, `game/statswin.cpp:122–138`, `game/gametabs.cpp:117–162,291–320` | Alternate groups of four and five cells on a 28 × 40 pitch. Use frames 2298 and 2299 and the executable's ware icon word at `0x1cb4ba + 5i`, job order at `0x1cb498` and Roman job icon byte at `0x1cb971 + 8j`. Bases are 2200 and 2300. Inventory counts come from the live store. |

The native menu geometry and text are a subset. See [D25 and D26](DEVIATIONS.md)
for differences and [the verification report](M006_VERIFICATION.md) for the
photographic comparison and remaining uncertainty.

### Flag button positioning

**High confidence from the reconstructed controls.** In
`game/gamewin.cpp:211–247` a left press or double-click selects the nearest
node and opens, updates or toggles an activity window. While laying a road,
the current tip can open that window. See `game/desktop.cpp:1227–1254` and
`game/actwin.cpp:662–687,785–788`. Gold starts with a 202 × 78 rectangle.
`DESKTOP::PlaceAtMouse` places it 40 pixels to the right if possible,
otherwise 40 pixels to the left, and fits the result to the desktop and
screen (`game/desktop.cpp:1510–1528`).

- `MayFlag` requires own land and a valid site. `AnySwim` selects plain
  `io052` or landing `io076` among actions 10 and 11. Road construction
  starts at 19 and offers the valid flag before stop (`io092`). See
  `game/actwin.cpp:221–261,617–647,829–950`. With nested pages,
  `FillPages` and `FillSubs` select the first eligible button. A building
  page can precede the flag page. The trace does not establish a universal
  flag preference on mixed sites.
- `ACTIVITYWIN::Setup` and `Update` save the pointer, rebuild, and use the
  window origin plus the selected button origin plus integer half its width
  and height. `Poll` does no positioning. `Release` restores the saved
  coordinates (`game/actwin.cpp:675–699,712–748`). `DESKTOP::SetMousePos`
  applies the local horizontal offset and selects the mouse port.
  `MOUSE::MoveTo` fits the requested position to the bounds and signals
  motion alone (`game/desktop.cpp:1500–1508`, `game/mouse.cpp:641–648`).
- `CONTROL::Event` tracks the originating press. Releasing the opening
  click over the new button cannot activate it. A fresh press may leave
  and re-enter before release. Only an armed release inside delivers
  `ACTBTN::Click` and ultimately the flag action to the cursor panel
  (`game/controls.cpp:196–262`, `game/actwin.cpp:1044–1049,1245–1248`).
  The installed normal and pressed gloves are `handa` and `handb`
  (`game/desk.cpp:464–482`). The road gloves apply outside the menu.

**M006 validation.** X11 tests originally covered the compact flag buttons.
The [M007 desktop review](#m007-gold-desktop-review) supersedes that layout
and verifies the entrance flag against a direct DOS capture.

## M007 food, mines, tools and distribution

Evidence below comes from the user's reconstruction and the separate German
Gold V1.51 installation. Offsets are file offsets in that installation's
`S2.EXE`. They are not portable addresses. The executable is read as data.
The traces establish program logic and data layout. They do not establish an
exact DOS tick trace or an exact match to the DOS framebuffer.

### Simulation evidence

| Confidence and reference | Finding |
| --- | --- |
| High · `include/game.hpp:25–58`, `include/building.hpp:171–196`, `game/gametabs.cpp:185–362` | Ware and job numbers address different inventories. The 27-byte building records start at `0x1cb60c`. Read picture at +1, job and output at +3/+4, steps at +7, four input and capacity entries at +8/+12, boards and stone at +16/+17 and size at +22. The Roman job records at `0x1cb96c` use eight bytes each. Check the tool at +3. The installed-data loader validates costs, sizes, jobs, tools, inputs, capacities, steps and fixed products for all 15 supported workplaces. Metalworks output is selected at completion. |
| High · `game/sites.cpp:51–57,377–409`, `game/buildings.cpp:2425–2443` | The large site footprint walks west, northeast and east successively, reaching the west, northwest and northeast neighbours. Construction size codes differ from the site layer. A mine uses a mine site and four boards. A large farm uses three boards and three stone. |
| High · `game/trans.cpp:1096–1166`, `game/buildings.cpp:792–890,907–1022,1167–1240` | Workers move first. Stock requests run every 240 frames and dispatch every 16. Work runs on the 48-frame phase offset by two. Start requires the entire recipe. Finish creates output, then the worker carries it outside. A finished item and an item delivered to the depot are separate facts. |
| High · `game/buildings.cpp:130–145,1881–1933,1960–1981,2008–2057`, `game/random.cpp:76–100` | Search rings begin by moving northwest, then visit the six directions starting east. A center hit does not skip the ring search. Spot selection uses one inclusive range draw for a nonempty result. A farmer looks for ripe grain first, then fertile land on the same continent, within radius two. Fishing searches out to radius eight for all-water nodes with kind zero and a positive amount. |
| High · `game/trans.cpp:164–167`, `game/owner.cpp:240–254,363–454`, `include/map.hpp:291–293`, `game/mapaimer.cpp:470–484`, `game/aimer.cpp:399–426` | The earlier tree guard in `Grow` returns on odd ticks **before** the field counter. Field rows 0, 1, 2 advance on ticks 2, 6, 8. The counter spans 256 rows even on short maps, giving a 768-tick cycle. Harvest stage three gives one grain. Sowing selects one of two appearances. Stubble counts down on the separate 256-tick decay schedule. |
| High · `game/buildings.cpp:2062–2242`, `include/map.hpp:317–328`, `game/owner.cpp:484` | Mines need a meal before searching the center and radius two. Coal, ore, gold and granite have masked tags 0x40, 0x48, 0x50 and 0x58. Low three bits count units. Charge one mineral and the first stocked meal in fish, bread, ham order. Each meal type holds two. An unsuccessful search causes exhaustion without spending the meal. A well checks positive groundwater (0x20) without withdrawing any. |
| High for requirements · `game/gametabs.cpp:185–283`, `game/inventory.cpp:330–395`, `game/buildings.cpp:847–865,947–986` | Mill turns one grain into flour. Bread needs flour and water. Pork needs grain and water, then the slaughterhouse makes ham. Smelting uses ore and coal. A tool needs one iron and one board. Training a specialist uses a helper and the profession's tool when required. Gold's inclusive lottery and last tool carrier case admit unintended results. See D29. |
| High for scores, partial for cross-consumer ordering · `game/orders.cpp:601–650`, `game/buildings.cpp:1386–1417`, `game/priority.cpp:40–92,99–145,337–360` | Compare stock plus inbound, breaking ties in input order. For fresh output the recipient score combines one part missing percentage with three parts player preference, integer division by four. Three foods share one setting per mine. Grain and water at the same workplace have distinct settings. The single-depot admission policy is a native subset. |
| High · `game/transport.cpp:277–355`, `game/road_carrier.cpp:109–387`, `game/priority.cpp:148–156,286–312`, `include/warecarry.hpp:8–14` | Select unclaimed loads for the segment by transport rank, oldest equal rank first. A full nonfinal flag is passable when an eligible outgoing load can be picked up for that segment. Check one step out and again at arrival. A carrier can take the return ware and put down the incoming one without ever needing a ninth slot. D31 accounts for the original missing custody update. |
| Partial · `game/mapaimer.cpp:447–468,665–669`, `game/anims.cpp:101–168`, `include/romanim.hpp`, `game/mapdraw.cpp:531,744,809,985–1015`, `game/objpics.cpp:73–78,134–137` | Fishers face their target from shore. The reconstruction has two decrement paths. Verify live depletion in DOS. Roman work programs have a single overwritten return register. The script table starts at `0x1cb380`. Building anchors use `0x1c8718`, and held sprites use `0x1cb4b8`. Work, field variants, carried products and layering need matched DOS captures. |

### German priority windows

- **Navigation, high confidence.** `game/desktop.cpp:346,605–607,930–931,1828–1885`
  and `game/gamemenu.cpp:137–161,192–229` connect M or the second panel
  icon to the centered 190 × 238 main selector. The top-left action opens
  distribution. The top-right action opens tools. The book in HQ is unrelated.
- **Window definitions, high confidence.** `game/priowin.cpp:227–275,447–489,534–641,650–775`
  defines the 226 × 256 distribution frame. Six 34 × 34 buttons start at
  (11, 21). The headline is at y=53. Each row moves down 34 pixels.
  Both 26 × 26 buttons straddle a 120 × 16 bar, with a small label just above.
  The separate 166 × 432 tool window uses twelve pairs of tool-specific
  buttons on a 28-pixel pitch and 80 × 16 bars. Both have German information
  and defaults buttons. The title and help references are in
  `include/gametext.hpp`, `include/helpdef.hpp` and `game/helpdefs.cpp:28–29`.
- **Installed resource cross-check.** At load time read tool preferences
  (`0x1cb30f`), transport order (`0x1cb31b`), building preferences
  (`0x1cb329`), six 36-byte page descriptions (`0x1cd98b`) and twelve
  16-byte tool button pairs (`0x1cdae1`). Validate page IDs and row counts.
  `game/textarray.cpp` describes type 64999, a count and a nested memory
  object with relative offsets. Use the original DOS bytes from `DATA/TXT/ONGAME.GER`
  and `NAMES.GER` for direct glyph lookup. The two help files come from
  `DATA/ONLINE`. `DATA/RESOURCE` supplies font11, font09, title states,
  borders and close/roll controls. `DATA/IO/IO` supplies the category and tool
  icons, grey bevels, stone fill and back_05 ground.
- **Controls, high confidence.** `game/controls.cpp:157–171,203–265,577–614,912–941,985–1010,1445–1459,2294–2430`
  uses a passive, hovered or pressed button with capture. Release inside
  commits once. Leaving and returning while held restores the pressed state.
  Sliders here only draw. Their inset is three pixels on all sides and
  filled width truncates after multiplication by the percentage. Color indices
  are 137 below 15, 5 below 50 and 45 otherwise. No numeric percentage is
  printed on a plain bar. The unused `Store` helper does not establish a
  draggable control. Do not retain a latched selection highlight on category
  buttons. The headline identifies the active page.
- **Frame and text.** `game/frame.cpp:42–86,119–136,179–212,311–365`,
  `game/picbutton.cpp:83–157`, `game/desktop.cpp:1096,1139,1374–1395,1681–1720`,
  `game/textwin.cpp:383–426,445–487,562–590,630–644` and
  `game/gamectl.cpp:209–217` support frame movement, roll-up to 32 pixels,
  tip remapping, text fitting and help. The tests compare fixed native frames
  and fresh redraws. Exact clipping, pointer capture outside the native window,
  help wrapping and palette transitions still need comparison to DOS.
- **Disputed mapping.** The displayed third water recipient is the pig farm.
  The application table in `game/priority.cpp:92` instead points to the donkey
  breeder. Keep label and effect together. See [D32](DEVIATIONS.md).

## M007 Gold desktop review

References below refer to the reconstructed German Gold tree. Direct comparisons
used a private copy of the user's German 1.51 installation. See the
[measurement protocol](M007_VERIFICATION.md#direct-dos-comparisons) and
[limits D33 and D34](DEVIATIONS.md). No RttR graphic or font was substituted.

### Input and host pacing

- **High confidence, keyboard.** In `game/sysglobals.cpp:57` speed starts at
  one. `game/desktop.cpp:710–717` handles V while unpaused, doubling normal
  speed or returning to normal. Alternate number-key speeds are cheat controls.
  `GAMEFILE::Tick` in `game/gamefile.cpp:234–249` repeats the transport step
  while advancing a separate visual phase once. `game/gamewin.cpp:174–190`
  places IO picture 146 at view width minus 44, y=20. The 12-pixel inset
  matters. Native V scales accrued time before the 8 Hz pump. It preserves
  outstanding ticks and fractions. Matching every accelerated animation
  phase is unverified.
- **High confidence, right button.** `WINMGR::Mouse` in
  `game/winbase.cpp:1075–1133` routes press to the front window under the
  pointer and release to the focused receiver. `game/controls.cpp:196–262,755–780`
  lets a child handle the event first. The ordinary button does not take
  right-down, so the containing window can dismiss. Native input cancels
  any armed command and consumes the remainder of that gesture. A press on
  terrain owns the drag even if the pointer would subsequently cross a panel.
- **Confirmed direction and measured gain at normal zoom.**
  `game/mouse.cpp:274–283,409–433,492–524,935` keeps motion deltas separate
  from the locked location. Movement over two pixels disqualifies a click.
  `game/desk.cpp:464–482,539–620` freezes the scroll hand.
  `game/gamewin.cpp:206–268,388–391` enters and leaves drag mode and adds
  positive deltas to the camera. On DOS a move of (+35,+14) displaced land
  (−105,−42), then (+10,+5) added (−30,−15). Repeated event routing could
  explain this factor. See `DESKTOP::Mouse` in `game/desktop.cpp:903–910`
  and `game/winbase.cpp:543–561,1083–1086,1160` for direct, focused and
  hover paths. The cause and generality across drivers remain uncertain.
  Rust applies the measured factor to all accumulated displacement once
  the two-pixel tolerance is crossed. Original sub-threshold scrolling may differ.

- **Verified original behavior, cursor.** `game/mouse.cpp:641–648,655–676,746–774`
  fits the requested position to the bounds, takes the hotspot from
  the picture, saves the underlying rectangle and paints the hand.
  The interrupt and mouse callbacks at lines 825, 932–937 and 994–1013
  allow motion independently of transport work. This gives no measured
  DOS latency. The [native timing study](M013_PERFORMANCE.md) distinguishes
  pointer sampling, X11 reads and display scanout.

### Scrolling and conquest costs

* **Verified original behavior.** `game/mapview.cpp:285–350,405–565`
  traverses staggered rows, resolves map addresses across the seam and
  uses neighboring vertices for the two faces. `game/owner.cpp:634–824,1075–1175`
  covers strength decay, protected ground and the third vertex of a
  border triangle.
* **Intentional engineering deviation.** The [native timing follow-up](M013_SPIKES.md)
  keeps the existing native spread, equal-strength precedence and seam
  behavior. It changes scratch storage, shares projected corners and
  restricts reveal redraws. The frame and checkpoint comparisons measure
  continuity with M013. Exact DOS conquest timing remains unverified.

### Pack animals and territorial stones

* **Verified original behavior.** `game/mapdraw.cpp:1135–1169` uses the
  same walking body with and without a load. An occupied trip adds
  `2350 + carryPic` at a signed direction and phase anchor. The flag uses
  the separate bank at 2200. [Cargo evidence](M013_DONKEYS.md) covers
  the shadow, hotspots, building entry and the six-direction file checks.
* **Verified original behavior.** `game/mapview.cpp:505–565,898–930`
  chooses the edge owner's national list, slot zero. Leader identity
  comes from mission commands, the World header or Free Play settings.
  Color uses the original player slot. [Stone evidence](M013_BORDERS.md)
  traces the roster, edge bits, projected midpoints and shade runs.
* **Observed original behavior.** German Gold showed 56 matching loads
  on Der Fladen and 49 complete shared stone masks on Tor an Tor. The
  individual reports distinguish these sightings from the native tests
  and describe unmatched shadows, absent poses and partly obscured bases.

### Activity window

- **High confidence, placement and controls.**
  `game/desktop.cpp:1227–1304,1423,1510–1528` chooses an existing building
  or a terrain action and positions the window 40 pixels to the right of
  the pointer when it fits, otherwise to the left. Center vertically ten
  pixels above the pointer and constrain the frame to the screen.
  `game/actwin.cpp:441–480,614–687,750–787,829–958,1044–1152,1180–1286`
  sets up the 202-pixel-wide frame. Fitted heights are 98 for a road draft
  and 138 plus the optional gallery for actions. The page and size rows
  begin at (11,21) and (11,65). Each tab takes 36 × 44 pixels. Ordinary
  action buttons divide 180 pixels between them. The gallery starts at
  (11,109) with five columns on a 36-pixel pitch and eight pixels of extra
  height. The first eligible subtarget gets initial focus except on the
  dig page. Changing tabs does not request another pointer move. A mixed
  site can open construction before the flag action. A flag-only site
  targets Build Flag. Opening alone never submits the focused command.
- **High confidence, catalogue lookup.** `include/building.hpp:171–196`
  describes the packed 27-byte building record in German S2.EXE at
  `0x1cb60c`. Read group at +0, picture word at +1, output at +4, inputs
  from +8, size at +22 and lock word at +23. Traverse types in order.
  `ROM_ICON.LST` uses the picture index, which can differ from type ID.
  HQ type 24 has no catalogue choice. Harbor sites and military proximity
  require separate checks. See `game/sites.cpp:704–732` for the four-ring
  restriction. M008 checks HQ and existing garrison sites, including unfinished ones.
  Campaign unlock state is absent. Site size gates tabs, then a separate
  build check gates each command. Disabled choices use the installed artwork.
  See `game/controls.cpp:157–170,577–631,2357–2430` and
  `game/gamectl.cpp:209–217` for shading and press states.
- **Verified original behavior.** `game/gamectl.cpp:488–518` loads
  building icons for human nations and assigns each player's list by
  nation. `game/controls.cpp:82–84` selects that list by player.
  The German installation has separate ROM, VIK, JAP and AFR lists.
  [Native gallery checks](PLAYTEST_AKARTE06.md) exercise all four
  with the human in the second starting position.

### Foresters and new garrisons

**Verified original behavior.** In `game/sites.cpp:291–334,615–636`,
an adjacent building prevents tree and field growth. The forester uses
this site test in `game/buildings.cpp:1782` and `game/mapaimer.cpp:438`.
New buildings start with clear flags and military completion creates
the garrison without setting the stop flag in
`game/buildings.cpp:262–309,1491–1516`. The building window toggles
that flag in `game/bldwin.cpp:597–604`. It gates orders in
`game/orders.cpp:629`.

**Intentional gameplay deviations.** The [playtest rules](PLAYTEST_AKARTE06.md)
allow three planting positions beside the worker's own hut and start
new human posts with coin delivery disabled.

**Verified original behavior.** In `game/buildings.cpp:2596–2675`,
capture replaces the entrance, transfers existing stock and clears
orders for the old owner. The delivery switch excludes a stopped
post from both `BUILDING::Prio` (1386–1421) and the request pass in
`game/orders.cpp:603–651`. The cancellation at
`game/buildings.cpp:3030–3050` is limited to pending coin requests.
Delivery at 715–761 accepts an arriving load.

**Intentional gameplay deviation.** The [coin allocation follow-up](M016_8_COINS.md)
starts each new owner's post with the switch off. The computer uses the
same switch to fund its training classes. Gold has no Academy. No DOS
comparison can establish a priority between those two consumers.

### Stock, sites, production and text

- **High confidence, layout.** `BLDWIN::Setup` and drawing in
  `game/bldwin.cpp:309–452,623–644,663–694,808–972` give inventory a
  167 × 416 frame and site or production a 226 × 194 frame. The canvas
  starts at (11,22). `game/statswin.cpp:122–137` staggers four cells
  and five by 14 pixels with a 28-pixel pitch and a 40-pixel row step.
  Occupation order and ware carry pictures are distinct. Pictures 2298
  and 2299 supply the cell and count strip. Numbers end at x+13, with
  colour ramp 1 for stock and 136 for zero.
- **High confidence, typography and backdrop.** `FONT::Load/Width/Put`
  in `game/font.cpp` and `game/textout.cpp:38–58,68–100,160–194` work
  on Gold bytes. Preserve the German character mapping, subtract 32 for
  glyph lookup and sum the original advances, including spaces, over the
  printable range through 0xbf. Glyph raster data carries the shadow.
  Inventory uses font 11. The earlier prototype used 09 for counts.
  `game/frame.cpp:42–86,179–212`, `BACKDROP::Draw` in `game/picture.cpp`
  and `CLIP::Tile` in `game/clip.cpp` locate the background relative to
  the parent. Sample at (11,21) before the bottom corner patches. A
  one-pixel origin change affects the entire tiled field.
- **Confirmed for construction orders.** See the [German DOS comparisons](M012_CONSTRUCTION_WINDOWS.md) for the hunter, sawmill, woodcutter and watchtower. The site caption reads “Auftrag der
  Baustelle” above the commissioned building. No numerical construction
  percentage appears in this view. `game/mapdraw.cpp:462–475` uses five
  images per picture beginning at 250, with shadow one index later.
  The completed window reflects staffing, input stock, product and work
  rate. See `SLIDER::Draw` in `game/controls.cpp:2326` for vertical
  centering and `game/desktop.cpp:1681–1720` for help lookup.
- **Source-confirmed display calculation, partial visual coverage.**
  `game/trans.cpp:1119` and `game/buildings.cpp:792–811,1242–1281`
  accumulate two units for starting or continuing work and one for
  dispatch. Every 960 frames before the next 48-frame work pass, truncate
  (3 × work + 2 × previous) / 3 and display 100 from 97 upward.
  The counters do not choose tasks, consume stock or advance an RNG.
  Unobserved production states, clipping and multi-window overlap still
  need direct comparison.

## M008 remaining buildings

See the [building-by-building evidence and limits](M008_BUILDINGS.md) and
[verification](M008_VERIFICATION.md). The German V1.51 installation supplies
the descriptions, pictures and work sequences. Keep them outside the project.

- **High confidence.** The 32 building IDs include a separately founded HQ at
  24. The 31 remaining entries have checked costs, classes, input limits, jobs
  and sizes. The packed output ID alone is insufficient. In
  `game/buildings.cpp:792–901,1449–1532` the armory alternates its output,
  a donkey is a figure and a completed store takes its builder.
- **High confidence.** `game/sites.cpp:704–753` checks four military
  exclusion rings and the lower triangle harbor mark. `game/houseaimer.cpp:124–154`
  places occupation at soldier entry. `game/garrison.cpp:331–359,379–438,498–526`
  separates desired occupancy, training and promotion from construction.
- **High confidence in file data and thresholds.** `game/gamefile.cpp:151–182`
  reads editor animal records after the planes. `game/animals.cpp:310–384`
  counts only huntable animals. The local 48 plain WLD maps have 2,158
  editor records, including 72 outside their physical rectangles. No safe
  recovery of those coordinates was established. See D36.
- **Medium confidence in native equivalence.** Compare untimed screenshots
  separately from live input and economic traces. Native tests exercise the
  full menu-to-work path. Multi-store dispatch order, hunting, animation phase
  and uncontested borders still need matched DOS observations.

## M009 campaign evidence

See [campaign source map and uncertainties](M009_CAMPAIGN.md) for the German
RTX command graph, HQ grants, territorial influence, military, vessels,
computer scheduling, mission diary, audio and progression. It includes a
cross-check of the out-of-range placement in Roman IX against all ten WLD
object layers. The [verification record](M009_VERIFICATION.md) separates
script fixtures, synthetic tests and native runs.

## M010 startup and menus

The [startup source map](M010_STARTUP.md) follows the first launch,
menu command and key handlers, indexed artwork, World selection,
free-game header and list, save order, loading banner and mission-end
paths. The [verification report](M010_VERIFICATION.md) separates private
DOS capture comparisons from native interaction tests and source evidence.

The [Roman availability trace](M010_STARTUP.md#roman-chapter-availability)
connects the installed `SAVE/MISSION.DAT` to `MENU::Open`, the ten
text buttons, `StartCampaign` and the victory event targets. I and II
are selectable before a win. Only II's victory opens III in these data.

### Game resolution and decorative frame

* **Verified original behavior.** `game/deskdata.cpp:20–36` names
  resolution-specific masks separately from corner figures and the
  button strip. `game/deskres.cpp:49–80,168–193` chooses by width
  and positions the ornaments. `game/desk.cpp:209–214,263–275`
  loads the appropriate mask and centers the buttons by subtracting
  their width before integer division. `DESKTOP::PlaceAtMouse` in
  `game/desktop.cpp` uses desktop bounds when placing contextual windows.
* **Verified installation data.** The German `DATA/RESOURCE.IDX`
  contains `msk_6_1`, `msk_8_1` and `msk10_1` for the three
  classic single-player sizes. The statues use `dskbobol`, `dskbobor`,
  `dskbobul` and `dskbobur`. The middle strip uses `dskbobic`.
* **Intentional extension.** Gold's separate 1280-wide mask halves
  do not establish a 1280 × 720 mode. The [display host](DISPLAY_VERIFICATION.md)
  supports three wider views and repeats the interior of the VGA frame.
  The original 4:3 modes retain their individual masks.

### Bottom toolbar

**Verified original behavior.** `game/desktop.cpp:343–350` creates four
`LOOK_BACKONLY` controls at half the width minus 74 and height minus 36.
Each occupies 37 × 34 pixels. `game/controls.cpp:157–171,577–633,1450,2486–2504`
tiles the whole cell with `back_05` or the hovered `back_04`, then draws
the icon at (18, 17) within it. A press applies shade 2 twice to the
normal tile and icon together. `game/postwin.cpp:628–634` adds the count
afterward. `game/desk.cpp:268–275,322–352,447–457` draws the stone strip
over the controls. Its lower edge covers two rows of the hitboxes.

**Observed original behavior.** In German Gold 1.51, dragging off a held
button leaves its background highlighted. Returning restores the bright
press. Releasing clears the highlight until the next entry, as in
`game/controls.cpp:203–262`. Bauhilfe leaves markers on the map with
the button at rest (`game/desktop.cpp:2125–2131`). See the
[DOSBox and native comparisons](M013_VERIFICATION.md#bottom-toolbar).

## M011 · Options, sequencing and sound

See [audio evidence](M011_AUDIO.md) and [verification](M011_VERIFICATION.md).
References below are relative to the read-only reconstructed tree.

| Confidence | Evidence | Finding and native owner |
|---|---|---|
| High, code and German captures | `game/gamemenu.cpp:149,215,247–549`, MENUWIN and OPTWIN | Bottom button 19 opens the centered 244 × 434 window. Use the August 1997 branch, 36 × 40 toggles, two 128 × 20 player buttons. Values clamp to 0–127 in steps of eight. Display percent uses integer division before bar fill. See `render/interface/options.rs`. |
| High, code and file evidence | `game/frame.cpp:108`, `controls.cpp:985,1120,1448–1456,2350–2477` | FRAME uses the desktop pattern. Clip ICON to its rectangle. Use the gray text ramp for the language line, dark green for Stop and solid palette indices 232, 228 and 230 for plain raised edges, normal and hovered interiors. |
| High, code and German captures | `game/gamemenu.cpp:1149,1252–1272`, `desktop.cpp:575–577,633,690–708,1874–1911` | CD without media is 222 × 62. MIDI is 222 × 152 with five columns of track buttons. F8–F12 open keys, README, CD, MIDI and options. Alt+Q brings the end-game prompt forward. `gamemenu.cpp:773–850` has confirm, cancel and save-first controls. |
| High for first pages | `game/textwin.cpp:383,445,584,615–735`, `textout.cpp:68,166` | 440 × 400 document frame. Center each glyph on an 8-pixel pitch with 11-pixel lines. Clip to the text list. German byte 225 needs its own advance. Keyboard scrolls 1 or 10 lines, buttons 2 or 12. See `assets/interface.rs` and `render/interface/paint/settings.rs`. |
| High for the selected install | `game/music.cpp:445`, `DRIVERS/MDI.INI`, `SETT_SND.AD` and `.OPL` | AIL selects the installed global timbre library. The local driver is Sound Blaster. Decode the two-operator instruments at runtime. Exact Miles voice and gain choices remain unresolved. |
| High for loop 1, partial for other tracks | `game/main.cpp:220–258,351`, `game/music.cpp:315,546–579,1017–1055`, `game/gamefile.cpp:458` | Start before the menu. Restart on load. The driver receives sequence zero and indefinite repeats. A German DOS recording distinguishes track 1's embedded loop from a full restart. See `audio/xmi.rs` and `audio/clock.rs`. |
| High for effects data, partial for dispatch | `game/sfx.cpp:18–123`, `music.cpp:619–705`, `anims.cpp:136–168`, `mailbox.cpp` | Installed IDs 3, 4/5 and 22 correspond to axe, saw and building work. 53–55 cover fighting. Click 61 and notification 64 use different rates. OP_SOUND does not occupy a pose tick. Exact combat dispatch and other ambient sounds need further evidence. |

## M012 player interaction

Read the following paths relative to the reconstructed German Gold root.
The [control guide](M012_PLAYER_INTERACTION.md) maps them to normal play.
References are evidence for behavior. No code, executable records, artwork
or personal test captures are distributed.

| Investigation | Primary evidence and finding | Confidence and follow-up |
|---|---|---|
| Context and cursor | `game/actwin.cpp` around 383–410, 529–607, 655–656 and `ACTIVITYWIN::Command` at 1005. The flag page has two specialist orders. The attack page requests a quantity and rank preference. The existing road handler still owns the draft. | High for actions. DOSBox Roman I offered road construction at the HQ gate and both specialist buttons at a connected field flag. The existing [road comparison](M009_VERIFICATION.md#starting-flag-cancellation) records the intentionally different origin click. |
| Buildings | `game/bldwin.cpp` around 365–370, `BLDWIN::Command` at 537 and `DESTROYWIN::Command` at 1107. A separate confirmation distinguishes a building from its flag. A stock cell edits goods or jobs. HQ reserves have a separate page. | High for commands and stock page order. DOSBox showed 1/1 for the first rank and 0/1 on higher rows. Native construction details are exposed on hover to retain the observed resting layout. |
| Evacuation | `game/buildings.cpp` 332–610 and 2322–2385, `game/trans.cpp` 414–518, `game/figures.cpp` 85–96 and `game/chaot.cpp` 68–122, 154–266. Stored stock, outstanding requests, moving loads and occupants have different lifetimes. | High for release and the possibility of loss. [Interruption evidence](M012_RECOVERY.md) distinguishes our preservation policy and unresolved evacuation timing. |
| Survey and exploration | `game/aimer.cpp` 165–202, 326–397, `game/mapaimer.cpp` 376–426, 544–559 and 652–665, `game/owner.cpp` 365–454 and 1307–1462. Search near the requested flag. Sample real deposits and reveal from physical movement. | High for professions, tools, radii, sign classes and installed Roman scripts. DOSBox showed both workers leaving. Target ties, fog edges and exact timing remain open. See [field trace](M012_EXPEDITIONS.md). |
| Recruitment and stores | `game/trans.cpp` · `Tick` and `Recruit`, `game/inventory.cpp` · `SendOut`, `game/range.cpp` · `FoundWareDest`, `game/priowin.cpp` 399, 578, 726 and 843. Apply a percentage to the smallest local kit count. Transport has fourteen ordered groups. | High. The [management report](M012_MANAGEMENT.md) gives the installed executable offsets and the one-kit reproduction. DOSBox showed the transport and seven military rows. |
| Occupation and attacks | `game/garrison.cpp` · `Occupation` at 408, `AvailableAttackers` at 441 and `Attack` at 551. Leave a resident, reduce available forces with distance and permit rank choice. `game/army.cpp` · `Send` at 830 and `Attack` at 937 distinguish a field response from combat at the door. | High for the distinction. Medium for correspondence to native threat and distance. Native selection revalidates the target, uses stable source ordering and waits at one interception point. The Gold target recheck defect described near `actwin.cpp:1026` is excluded. |
| Sea orders | `game/bldwin.cpp` · `BLDWIN::Command` and `HARBORWIN::Command`, `game/shipwin.cpp` 157–163, 197–251. The selected ship has directional steering and a separate founding order. Gold also offers cancellation. | High for control identity. Low for native route parity. The M009 fleet uses a directional port search and has no recall control. |

The sign branch of `game/objpics.cpp` 77–78 and 138–139 uses separate
foreground and shadow slots from `include/shapes.hpp` 38–39. All three
installed MAP lists store the foreground as type 4. Handling only ordinary
type 2 images leaves survey shadows on the ground. See the [installation
and pixel check](M012_EXPEDITIONS.md#visible-signs).

The direct observations used German Gold V1.51 in DOSBox on a private
copy. They establish the inspected choices and layouts. They do not prove
that a particular native route, battle or tick count matches a DOS run.

### M012 warehouse orders, traffic and interface

- **Verified original behavior.** `game/actwin.cpp` 383–410 and
  1105–1116, `game/orders.cpp` 112–140, 256–328 and 472–582 and
  `game/range.cpp` 340–387 separate flag eligibility, creating a
  request and selecting a supplier. The installed German binary confirms
  the distinct checks in `BUILDINGS::SendFigure`, `SendWare` and
  `INVENTORIES::SendOut`. The latter applies a shared slot check to
  voluntary exports. See the [function and offset map](M012_DISPATCH_EVIDENCE.md).
- **Observed original behavior.** In Roman I at 640 × 480, building a
  two-step east road from the HQ and reopening the new flag after repeated
  specialist clicks showed the normal German tips. Workers walked and the
  water discovery diary appeared. This session did not establish the
  scheduler's exact frame, selection among equal suppliers or behavior
  with every slot occupied.
- **Verified original behavior.** Gold uses a decaying use count and
  requests a donkey on promotion. See [events and binary checks](M012_ROAD_USAGE.md).
  The [interface audit](M012_UI_AUDIT.md) separates asset glyph evidence
  from live DOS observations and captured native output.
- **Inferred behavior and unresolved uncertainty.** The reconstruction and
  observations support treating a delayed departure as pending work.
  Exact contention among equally ranked requests, transient door poses,
  forwarding through ports and collision waits still need paired traces.
  `game/desktop.cpp` 532–536, 2157–2172 and 2368–2406 establish pause
  handling and guarded shortcuts. Mouse suppression in every paused
  window has not been independently established. Native pause retains
  stamped orders and suppresses new specialist commands.
- **Secondary-reference behavior and intentional engineering deviation.**
  [Compare the schedulers](RTTR_COMPARISON.md#m012-warehouse-dispatch)
  and see D56, D57 and D61 in [deviations](DEVIATIONS.md).

## M013 · Road use, living scenery and campaigns

The following locations use the S and D sources identified above.
[Verification](M013_VERIFICATION.md) keeps measurements on the Rust
implementation separate from observations of German Gold.

### Traffic and carrier service

**Verified original behavior.** Rechecked the [road use trace](M012_ROAD_USAGE.md).
`game/aimer.cpp:495–524` calls `UseRoad` on successful enlistment.
`game/road_carrier.cpp:269–288,303–380` counts the ordinary pickup.
Direct exchanges skip this call. `game/trans.cpp:875–893,1096–1142`
and `game/g_way.cpp:90–99,327–337` establish the outstanding-order
guard, threshold 100, immediate land upgrade, first-end order and the
post-figure decay at frames 499, 999 and so on through 11,499. Frame
wrap at 11,520 matters. Full flags and search load are independent.
`game/g_flag.cpp:445–622` propagates grade and age at a split.

`game/orders.cpp:256–328,472–562`, `game/range.cpp:340–388`,
`game/inventory.cpp:351–360` and `game/buildings.cpp:656–685` connect
the dispatch to a real store. `game/aimer.cpp:114–158` handles arrival.
`game/chaot.cpp:68–120` distinguishes a road donkey during disruption.
`game/flagpics.cpp:18–19,40–65` distinguishes improved flags from
ordinary and water flags. Compared the installed pack offsets at
`0x1c8658` and `0x1c86b8` with `game/mapdraw.cpp:94–115,1141–1169`.
Subtract the nominal figure origin (140, 80) after reading the two
signed arrays by direction and walking frame.

**Observed original behavior.** A disposable copy of the German installation
running under DOSBox showed pack animals with visible freight on busy
roads in *Der Fladen*. The capture cannot establish the triggering use
or order latency. The RttR productivity criterion described in the
M012 comparison is secondary-reference behavior only.

### Production and wildlife

**Verified original behavior.** `include/shapes.hpp:40–41,73–74`
and `game/mapdraw.cpp:118–155,637–646,684–699` distinguish the
national sail pair from the miller. Idle mills show the first pair.
Producing mills add the building phase to the eight-phase clock.
Staffed producers with the smoke bit use their chimney offset and one
of four banks of eight masks. The Roman records enable the bakery and
armory, with the metalworks bit clear. See `game/gamefile.cpp:239–248`
for advancing animation and `game/gamectl.cpp:215,590` and
`game/palette.cpp:109–125,418–430` for the bright grey remap.
National anchors start at D file offset `0x1c8718` with 32 records
of 36 bytes per nation. `game/missions.cpp:562`, `game/settings.cpp:34–66`
and `include/cntrl.hpp:8–14` link scripted cast numbers to these national
lists. The 12 installed cast records start at `0x1c81e0`.

`game/animals.cpp:79–104,121–258,280–383` distinguishes spawning,
walking, rest, hunting and loss of all legal exits. Starting northeast,
weight adjacent turns sevenfold and add the species bias at a mature
tree. Disfavored legal ground is a second choice. A duck needs a swimming
edge. D stores bias and slowdown at offsets 6 and 7 of the 56-byte
records beginning at `0x1cc6fc`. For the installed supported species the
standing base and stride equal the walking base and stride. Use the
first directional frame at rest. See `game/figures.cpp:483–503,583`
and `game/mapdraw.cpp:845–910` for movement, signed projection,
directional animation, carcasses and shadows. `game/trans.cpp:1179`
schedules population work independently of hunter availability.

**Verified original behavior.** `game/animals.cpp:20–23,310–385`
scans one 16×16 block per visit on a grid at least 256 nodes wide and
high. More than 64 mature trees and fewer than four huntable animals
allow one birth at the first mature tree. Only that birth draws a
species. The [optional forest experiment](FOREST_WILDLIFE.md) changes
the thresholds, visit frequency and choice of tree.

**Verified original behavior.** In `game/buildings.cpp:128–139,1938–1955,
1987–2057`, the hunter searches the same continent up to 21 rings away.
The one-hit limit applies after testing for a huntable animal without
a hunter. `game/animals.cpp:280–304` also checks the individual animal
when assigning it. The native claim covers a node, including any other
animals there. Only the optional v3 build continues the search past
such a claim. This is still an approximation of individual pursuit.

**Verified original behavior.** `game/gametabs.cpp:185–225,280–282`
assigns a helper to the well. Its water and the mill's flour feed the
bakery. A hunter has 14 work steps, a farm has three and the mill,
well and bakery each have five. The installed benchmark checks these
steps, jobs, costs and input slots through `GoldStart::load`.

**Inferred behavior.** The flag ID supplies a stable native building
phase. Initial animal order, timing of hunter attachment and concurrent
movement can differ from DOS. See D62 and D63.

### Shared world and campaign presentation

* **Verified original behavior.** `game/owner.cpp:484–487` subtracts
  from the map coordinate. `game/buildings.cpp:2148–2186` and
  `game/mapaimer.cpp:456–469` use this operation for ore and fish. No
  player index participates in the resource lookup.
* **Verified original behavior.** `game/ships.cpp:33,630–706` uses speed
  16. `game/mapdraw.cpp:910–944` draws a ship's shadow, hull, cargo
  with a manifest and a pennant using time plus figure ID modulo six.
  An expedition has a second pennant two phases later. Native vessel
  order substitutes for figure ID and an equipped expedition supplies
  the known manifest.
* **Verified original behavior and direct observation.** The normal
  diary in `game/missionwin.cpp:38–91,116–124` adds story, a separate
  string containing two CRLF pairs, then the objective. Recursive
  `TEXTLIST::Add` in `game/textwin.cpp:383–435` appends the empty
  remainder too. This yields three blank rows. See lines 445–489 and
  562–594 for the 8 by 14 cell layout. `game/textout.cpp:166–194`
  centers each byte with the actual glyph width. Its proportional string
  width excludes codes above 191. Using that width in fixed cells
  displaced the German sharp S (225). Roman I confirmed both corrections.
* **Unresolved uncertainty.** `game/army.cpp:211–309` has an opening
  round and nation-specific hit, miss and parry animations. The native
  rank rolls alone cannot establish encounter timing. Compare
  `game/attack_master.cpp:71–182`, `game/military_master.cpp:69–84`
  and `game/garrison.cpp:167,350` before changing priorities or retreats.
  `game/houseaimer.cpp:74–101` and `game/buildings.cpp:2596–2671` show
  that taking a post also replaces its flag, cleans orders and accounts
  for stock under the new owner. Native territorial capture omits parts
  of that transfer. Preserving cargo and local IDs across two independent
  topologies requires further verification.

### Roman campaign starts

**Verified original behavior.** `MENU::StartCampaign` in
`game/setupmenu.cpp:715–734` reads the map header before global
settings. `GAMEFILE::LoadHeader` in `game/gamefile.cpp:707–735` loads
the X and Y arrays at WLD file offsets 56 and 70. In
`game/main.cpp:299–306` the non-free-play branch places each start
whose X is not 65535 before executing MAPCOMMANDS. The later
`CMD_SET_HOUSE` in `game/missions.cpp:213–221` attempts another placement.
`TRANS::Claim` and `NewBuilding` in `game/trans.cpp:687–749` require
an available location and place the flag southeast of the building.

**Installation evidence.** The installed Roman maps and their scripts
disagree on five HQs. Chapter I player 0, IV player 0, VI player 1
and IX players 0 and 1 already have header starts within the same
opening claim as the later scripted positions. In VII player 2 has
no map start and needs the script. Use the existing mission roster,
stock, alliances and events. This selection is specific to these files,
not a general interpreter for arbitrary new mission commands.

**Observed original behavior.** In Roman I the WLD starts the human at
(33,38). The RTX attempts (33,39). A read-only comparison of the
installed first-chapter saved world against MISS200 matched all 4,096
heights (low seven bits), both ground IDs (low six bits) and lighting.
The adjacent object layers give the HQ at (33,38) and flag at (33,39).
This corrects the earlier interpretation of Roman I in the M009 notes.
Fresh German DOS footage also puts the tent one step northwest of
the former native placement. The other four differences have source
and installation evidence only. See [save compatibility](NATIVE_SAVES.md).

### Fortress occupation, destruction and stop indicators

The evidence below comes from the supplied reconstruction and the German
1.51 installation. [M013 verification](M013_VERIFICATION.md#post-display-corrections)
separates native observations from those sources.

**Observed original behavior · German DOS.** Loaded the installed Roman
II save in DOSBox from an isolated copy. Disabling deliveries at the
Festung added a red and white sign on the right tower. Re-enabling removed
it. Demolishing the Fischerhütte through its confirmation window left the
flag and the road in place. The evacuated site showed animated fire
under a dark moving plume. With construction help enabled, the ashes
had no marker. The yellow hut reappeared at the same node as soon as
the ashes cleared in the sampled frames. The DOS run included a speed
change and provides no independent tick count.
The fortress march in the native save lacks
a matching DOS save. The observed DOS actions establish presentation,
while the countdown below comes from the original logic.

**Verified original behavior · Movement.** In `game/figures.cpp:483–515`
(`FIGURES::Step`) the destination alone does not describe the figure's
visible location. The remaining distance and the entrance matter.
`game/mapdraw.cpp:961–986,1050–1134` uses the destination, previous
direction, door offsets and signed fixed-point displacement. Grade is
shifted separately from vertical displacement. Walking uses the animation
phase and the resting pose is distinct. The native reinforcement journey
already spends 16 ticks on an edge. That constant describes the saved
Rust journey. Exact Gold slope and gate speeds for this type of dispatch
remain unverified. Alarm and combat waits are separate from walking.

**Verified original behavior · Removal.** See `game/buildings.cpp:393–610`
(`Evacuate`, `Clean`, `Remove`). Worker recovery, stock accounting, land
release and removal of the entrance stub precede the remains. An unfinished
site has no fire size. Small buildings and mines use small fire, medium
and large buildings use large fire. The completed-building rule also
covers garrisons and stores. Capture retains the conquered post and
replaces its flag. Unprotected nearby buildings left on foreign land or
the border go through removal (`BUILDINGS::Capture` at 2596–2846 and
`game/owner.cpp:983–1004`). These are distinct operations.

**Verified original behavior · Lifetime.** `game/owner.cpp:331–406`
(`SetFire`, `SetAshes`, `Grow`) and `include/map.hpp` define the static
object classes, size bit and countdown. `game/trans.cpp:163,1019,1061,1166`
initializes, persists and advances the row. The clock visits one row per
logical tick and wraps after row 255 even on shorter maps.

| Object | Initial visits left | At a visit when already zero |
| --- | ---: | --- |
| Fire | 5 | Replace with ashes of the same size |
| Ashes | 2 | Clear object and update neighboring sites twice |

Zero is visible. With the ignition command on tick T and first visit
on F, ashes begin on F + 1,280 and clear on F + 2,048. F is the first
tick at or after T whose preceding tick modulo 256 equals the row.
This means 160 to 191.875 seconds of burning and 96 seconds of ashes at
8 Hz. `game/sites.cpp:252–310` blocks fire and nearby building sites.
A fresh site calculation ignores ashes. The normal growth path refreshes
sites upon clearance. The effect of an unrelated forced refresh during
ashes is unresolved. See D55 in [deviations](DEVIATIONS.md).

**Verified original behavior · Art and sound.** `game/objpics.cpp:21,79–91,140–146`,
`game/mapview.cpp:1138–1148`, `game/gamectl.cpp:211–221` and
`include/shapes.hpp` pair eight fire frames with eight smoke masks per
size. The frame includes animation phase, the low three object bits and
three times column plus twice row, modulo eight. The mask uses grey
remap 5 at three-quarter intensity before the image. Phase zero requests
`SND_FIRE` (46). All three installed `DATA/MAP_*_Z.LST` sets contain
images 2500–2515, masks 2530–2545 and ash images 2524–2525. The native
loader reads the installed samples and palette. No extra smoke emitter
or ignition sound was inferred.

**Verified original behavior · Stop indicator.** `game/bldwin.cpp:597–610`,
`game/orders.cpp:629` and `BUILDING::CancelCoins` in
`game/buildings.cpp:3030` connect the garrison switch to stopped orders.
The cancellation scan targets unsourced coin requests. It does not erase
goods already moving. `game/mapdraw.cpp:769–778` draws `SHP_STOPPED`
after ready-building details and before the worker script. National
`BLDINFO` stores signed sign offsets at bytes 34 and 35
(`include/building.hpp:198–214`). Map image 46 is an 8 × 9 bitmap with
hotspot (0,3) on all three sets. Ordinary stopped production shares it.
The image and the fire sound independently occupy slot 46 in different
archives. Neither number is a generic status code.

### Desktop and window management

**Verified original behavior.** The reconstructed game distinguishes
the temporary *Aktionsfenster* from a list of independent inspections.

| Original reference | Finding |
|---|---|
| `game/desktop.cpp:1214–1285`, `ToggleActivityWin`, `OpenActivityWin` | Selecting a building opens its inspection and immediately clears the activity selection. Ordinary terrain uses one activity window. |
| `game/desktop.cpp:1424–1479`, `OpenBld`, `CloseBld`, `RemoveBldWin` | One inspection per building ID. Reopening restores a folded window. A visible duplicate creates nothing. Closing targets the matching ID. |
| `include/desktop.hpp:460`, `include/winbase.hpp:335` | Separate building and focus lists. No fixed count of concurrent building inspections found in these paths. |
| `game/desktop.cpp:1938–1950,2040–2120`, `OpenWin`, `WinClosed`, `Toggle` | Registered settings have per-kind counts. A toggle restores a hidden window or closes a visible one. Selected kinds retain position. |
| `game/winbase.cpp:837–873,1056–1130`, `WINMGR::OpenWindow`, `Front`, `Mouse` | First overlapping focus entry receives the press and moves to the front. Release goes to the focused recipient. Only an unclaimed press reaches the desktop. |
| `game/controls.cpp:196–255,755–779`, `CONTROL::Event`, `WINDOW::Event` | Press ownership, Escape, Alt+W and dismissal on a right press unclaimed by a child. |
| `game/frame.cpp:118–141,343–369`, `FRAME::Command`, `LABEL::Event` | Fold to 32 pixels, retain the previous height and request the roll sound. Subtract the original grip offset while moving a title. |
| `game/bldwin.cpp:640–643,1112–1135` | The demolition question supersedes the initiating building panel. Confirmation removes the building or entrance. |

**Observed original behavior.** In an isolated German 1.51 DOSBox run
on the installed chapter II settlement, dragged Festung left, opened
Hauptauswahl with M and selected Militär. All three remained. Dragging
Militär right and closing Hauptauswahl left both other windows. Folding
Festung left its title at the same position. Clicking the fortress
restored it. A repeat selection produced no second panel. An activity
window could then coexist with both.

**Unresolved.** These observations establish coexistence and the tested
controls. They do not establish an absolute DOS allocation ceiling,
every special child control's right-click behavior or exact focus colors
for every background state. See D68 in [deviations](DEVIATIONS.md).

### Garrison management and map selection

**Verified in the reconstruction.** File offsets below are line numbers
in the supplied German Gold reference tree. The conclusions about rank
selection come from the game code independently of the order of icons.

* In `game/priowin.cpp:188–198`, row two adjusts defensive strength in
  25-point steps. Rows five through seven change the interior, intermediate and
  immediate-threat percentages in ten-point steps. The circled minus uses
  control 12465 with icon `io111`. `game/garrison.cpp:223–292` checks opposing garrisons and
  headquarters on the same continent. Distances below 18 select immediate
  threat, 18 through 23 select the middle band, and 24 or more select interior.
* `game/gametabs.cpp:265–276` and `GARRISONS::Adjust` in
  `game/garrison.cpp:331–374` give capacities 2, 3, 6 and 9. Multiply by
  the selected percentage, divide by 100 with integer truncation, then
  keep at least one. At 70%, 60% and 50% a fortress wants 6, 5 and 4.
  A watchtower wants 4, 3 and 3. At 20% and below a fortress still
  keeps its last soldier.
* Gold accounts for each rank together (`game/garrison.cpp:167–188`).
  Arrival reduces the outstanding count. If the present count exceeds
  the target, withdraw the excess of present plus incoming over target,
  capped at present minus one. Otherwise, request only a shortfall after
  counting incoming. An incoming soldier alone cannot trigger a withdrawal
  when the present count already equals the target. For every release,
  strength below 50 selects the strongest and 50 or above the weakest.
  A destination for that rank must be found before sending the soldier
  out of the building and removing them from the post.
* `game/garrison.cpp:424–435,498–600` and `game/army.cpp:790–827`
  distinguish preferred requests and defenders from the opposite choice
  for withdrawal. A promotion pass spends a coin and promotes one from
  each eligible occupied rank, highest first. HQ defense tries available
  soldiers first. Door defense can fall back to the weakest held reserve.
  No rule reserves a particular founding soldier for a staffed garrison.
* `game/trans.cpp:1137–1138` schedules a review every 32 frames at
  phase 28. `game/garrison.cpp:26,379–403` walks up to 40 consecutive
  records, skipping unused and unfinished posts and checking training
  before adjustment. A successful adjustment does not end the pass.
  Store search, the separate order cycle and exit occupancy are relevant
  to delivery (`game/houseaimer.cpp:438–462`, `game/range.cpp:495`,
  `game/orders.cpp:309–328`, `game/buildings.cpp:656–682`).
* `game/bldwin.cpp:977–1021` and `include/game.hpp:82–86,137–138`
  group stationed ranks with a 22-pixel stride. The reconstructed loop
  visits job IDs 22 through 26, private first. See D69 for the requested
  direction in the native window. `game/mapview.cpp:1697–1730,1760–1782`
  and `include/shapes.hpp:6` associate shape 20 with an activity window,
  a road endpoint or a cheat path. Inspection alone does not qualify.
  Mouse hover and the building's coin stop sign have separate causes.

**Observed in DOSBox.** In German Gold 1.51, Roman II, both Festung
and Militär stayed open. A single inland minus changed six stationed
privates to five. Terrain actions marked the selected node. Ordinary
fortress inspection with the pointer away left the entrance clear.

**Unresolved.** That DOS run had only privates. It cannot establish
mixed-rank presentation, ties between soldiers of equal rank or exact
dispatch latency. See the [native comparison](M013_VERIFICATION.md#military-occupation-and-selection)
and [D69–D70](DEVIATIONS.md) for what the release actually does.

### Building names, status and depot policies

**Verified original behavior · German Gold 1.51.** In `game/desktop.cpp:532–652`
the focused control gets first refusal. The installed `DATA/TXT2/KEYS.GER` lists C for house names and S for house status. In play C toggles house names
(0x0400) and S toggles house status (0x0800). H finds the player's HQ
and B returns to a saved center node. See `desktop.cpp:2138–2151,2179–2206`,
`playerst.cpp:331`, `gamewin.cpp:351–362` and `mapview.cpp:1884`.
Goto uses the unshifted grid x coordinate. The drawing pass adds 28 pixels
on even rows and 56 on odd rows. The display page's io161 control
(`actwin.cpp:636–644,1089–1101,1150`) clears both flags if either is set,
otherwise sets both. It closes the action window.

**Observed in DOSBox.** C → S → C → S visits names, both, status and
neither on the same German map. S alone leaves the status line where it
was. Pause suppressed the key changes. The stock window could stay open
over the labels. Two left pans, H and B showed the HQ and previous area
in turn. On this odd row H put the HQ at x=376 in a 640-pixel window.

**Verified drawing order.** `game/mapview.cpp:73–77,1069–1116,1174–1241`
requires explored terrain and the local owner outside cheats. Draw after
Bauhilfe and before figures. Center each line independently on the projected
node, including terrain elevation. `game/mapdraw.cpp:1203–1210`,
`fontset.cpp:14` and `textout.cpp:68,166,181` select the small bitmap
font and subtract half the integer width. Use the installed font09
glyphs and DOS bytes. Uppercase appearance, umlauts and black edges come
from the artwork. Use `NAMES.GER` entry 50 plus the building kind for
the name at y−24, color 132. Status uses y−16 even without names.

| Condition in precedence order | Second line from ONGAME.GER or generated value | Palette base |
| --- | --- | --- |
| Site or construction | 549, im Bau | 132 |
| Completed HQ, store or harbor | None | — |
| Unstaffed work or military building | 544, Haus nicht besetzt | 137 |
| Staffed garrison | 550 for one, 551 formatted with the present count otherwise | 132 |
| Stopped workplace | 546, gestoppt | 137 |
| Active workplace with a first product | Integer percentage in parentheses | 137 below 15, 5 through 49, 45 from 50 |
| Other operating workplaces | None | — |

**Verified productivity.** The installed executable's 27-byte building
rows at file offset 0x1cb60c distinguish the first product (offset 4)
from statistics participation (offset 25). The former allows percentages
at 22 kinds, including farms, quarries, mines, donkey breeders and
shipyards. The forester, lookout and catapult have no operating percentage.
A first staffing can inherit a rate from the player's last per-kind
sample (`game/houseaimer.cpp:153–154`). Compare the statistics list at
0x1cb480 with `buildings.cpp:2481–2517` and `trans.cpp:1135–1136`. On
(frame + 1) divisible by 400, fold ready buildings in order. Take the
first value, then halve each subsequent sum with integer truncation.
This gives later entries greater weight. Only 19 kinds contribute. Smelter
and donkey breeder read zero because they lack a statistics row. The
shipyard does not request the inherited value.

`BUILDINGS::Work`, `SendOutput` and `Tick` in
`game/buildings.cpp:791–811,902–923,1264–1280` give two points to
starting or continuing work and one to handling output. Missing inputs
earn nothing. A stop prevents a new start. Paid work and deliveries can
finish. Before work on each twentieth 48-frame pass, the staffed shop
takes the integer part of (3 × points + 2 × previous percentage) / 3,
rounds results of 97 or more to 100 and clears the points. Idle samples
decay. Exhaustion paths at lines 1873, 1979, 2181 and 2228 explicitly
clear both counters. Lack of a worker takes visual priority over a
retained value. No label read triggers a sample.

**Verified warehouse interaction.** `game/bldwin.cpp:330–345,372–401,
475–522,549–579,668–699,715–746,912–956` and `statswin.cpp:122`
use one per-window mode and a single all-on bit initialized false.
The book changes the active page. Reserve disables all three policy
buttons. A cell acts on left press at (11,22) plus the staggered icon
position, width 28, height 40. Its tip starts at (15,21) plus that
position. The profession page maps display order to actual jobs.
Draw io204 at (+8,−7) and io203 at (+8,+7) relative to each item center,
then its count. The two marks coexist.
`game/controls.cpp:157–169,331–336,577–596,2357–2477` separates
persistent state from hover and press. Apply shade 2 four times to
the selected button interior, then paint the icon. Only a physical
press reverses the bevel. In DOSBox the log showed both
marks and the personnel page showed the export mark on the general.
The terms for io193, io194 and io205 are entries 547, 548 and 553.

**Verified routing rules.** See `game/inventory.cpp:488–536`,
`range.cpp:394–501`, `buildings.cpp:489–519,722–767,1048–1080,2322–2381`,
`transport.cpp:175–215,362–396` and `trans.cpp:1135–1140`. The alternating
warehouse turn selects before final destination discovery. Stop and Out
both exclude a store as a new ware destination. Returning figures check
Stop. A committed ware is credited on delivery without reconsidering the
bits. A new product without a customer may occupy a real flag slot.
Cancelled requests release demand. A physical load can await a new
destination. Transport dispatch follows garrisons when (frame + 3) is
divisible by 80. For the military case also see `trans.cpp:1190–1250`,
`gametabs.cpp:235–237`, `garrison.cpp:348–373,424–435,498–520` and
`buildings.cpp:2967–2983`. Releasing a promoted soldier and exporting
one already in stock follow different paths.

**Limit of evidence.** The screen captures establish appearance and
controls. The numerical clocks, masks and selection order come from
source and executable data. Exact workplace histories, rival dispatch
order, the blocked-first sequence and the training route have no matched
DOS event trace. See [D54, D56, D61 and D71–73](DEVIATIONS.md).

## M013 · Statistics, Post and single-player setup

The installed edition is German Gold 1.51. Later DOSBox comparisons here
supplement the initial static survey. Paths below refer to the reconstructed
Blue Byte tree. Captures used an isolated installation copy at 640 × 480.

### Economic windows

**Verified original behavior.** `game/desktop.cpp` 349–361 and 542–665
initialize the graph choices and dispatch M and N. C and S are map
overlays. No additional direct report keys were established.
`game/gamemenu.cpp` 142–146 and 188–235 open five windows. The book in
the stock window switches between goods and personnel. This accounts
for the sixth report page. The player strip compares the participating
players together. There is no separate per-player line toggle in these
handlers.

| Handler in `game/statswin.cpp` | Logical pixels | Confirmed controls |
| --- | --- | --- |
| 151–258, 325–392 | 252 × 310 | Production by carry group. Multiple selections, clear, four time spans. |
| 402–531 | 187 × 370 | 31 building icons, descriptions and completed/site pairs. The icon and tooltip regions have no handler to visit a building. |
| 546–659 | 246 × 376 | 20 producer rows with existing productivity percentages. |
| 672–932 | 252 × 336 | Participant portraits and colors, eight comparisons, four spans. |
| 942–1136 | 167 × 370 | 31 stock categories and 30 personnel entries across two pages. |

`game/rect.cpp` 122–126 halves the viewport and window separately. At VGA
width, stock starts at x=237 and buildings at x=227. Subtracting first
moves both one pixel left. `CANVAS::Center` and the call on line 891 of
`statswin.cpp` place the metric name 20 pixels below the canvas top.
The chart uses the installed scroll, palette color 26 for axes, integer
horizontal steps and two-pixel curves. `InterfaceArt` checks the German
executable before reading category definitions at file offsets 0x1ce094,
0x1cb480 and 0x1cb554. The production counters and display groups have
separate sources. See [sampling and counting](M013_HISTORY.md).

**Observed in DOSBox.** The five entries open from the selector. The book
changes pages, the selector stays behind and right-click reveals it. Direct
comparisons confirmed the selector, the empty Post window, the player
strip and several controls. Counts and line histories vary between these
two saved games. The [verification record](M013_VERIFICATION.md#statistics-post-and-free-play)
separates exact regions from unmatched content.

### Post

**Verified original behavior.** `game/mailbox.cpp`, `game/postwin.cpp`
and `game/desktop.cpp` identify the queue, topic buttons, single pending
sound, window and elapsed time. The caller determines when an exhausted
site sends a letter. An idle producer alone is insufficient. Attacks
have a separate repeated-location check. The save reminder clock uses
game ticks, including during acceleration. See the [sender map](M013_MAIL.md)
for evidence by event, repeat rules and the open emergency-program dependency.

### Freies Spiel

**Verified original behavior.** `game/setupmenu.cpp` validates the human
seat and cycles unclaimed leaders. `game/settings.cpp` and the applicable
cast and AI records supply nation, computer parameters and alliances.
`game/main.cpp` permutes the actual starting positions. In
`game/playerst.cpp` 453–507 the land objective divides team holdings by
all claimed land, while domination checks surviving opponents' buildings.
Thus three allied players with similar starting territories can reach 75%
against one opponent without expanding. The native HQ-loss limitation is
recorded in [Free Play](M013_FREE_PLAY.md).

**Observed in DOSBox.** On Der Ring the stock selector advanced from
Normal to Sehr viel to Wenig. The other four selectors and leader changes
also altered the setup screen. The GUI has no separate difficulty slider.
The panel's memory estimate is DOS-specific. Long-term economic decisions
and the exact timing of contested victory are still open comparisons.

## M013 · Dispatch, sight, attacks and information fields

Paths below are relative to the reconstructed German game. The
[playtest report](M013_PLAYTESTING.md) separates original observations,
native regression results and departures from Gold.

### Personnel leaving storage

**Verified in source, high confidence.** The building phase in
`game/trans.cpp:1118–1119` reaches the store group in
`game/buildings.cpp:1287–1291`. HQ reserve handling and explicit export
have separate purposes. `game/inventory.cpp:488–536`,
`INVENTORIES::SendOut`, checks home availability and the entrance flag,
changes category even on a miss, then looks for a marked ware by priority
or a stocked profession in job order. An empty category can cost an
entire 48-frame pass. Two passes are 12 seconds at 8 Hz. Ordinary
recruitment, warehouse export and garrison replacement have distinct
entry points. See the [door audit](M012_DISPATCH_EVIDENCE.md) and D77.

### Garrison marks and attack availability

**Verified in source and installed graphics.** `game/garrison.cpp:223–290`
ranks the nearest other player's garrison or HQ on the same continent.
`game/mapdraw.cpp:430,675–680` uses that rank, signed national offsets and
the low two game-time bits. `include/shapes.hpp` defines the base at 3150.
The installed offset block begins at file offset `0x1c9998`. Runtime reads
these values from the installation. The coin stop sign is independent.

| Occupation row, in Gold order | Distance | Crossbars | Four-frame range |
| --- | --- | --- | --- |
| Landesinnere | 24 or more, or none | 0 | 3150–3153 |
| Landesmitte | 18–23 | 1 | 3154–3157 |
| Grenzgebiete | 0–17 | 2 | 3158–3161 |

**Observed in DOSBox.** Under German Gold 1.51, hovering rows five
through seven presented the three names above in Hauptauswahl. The
supplied reference image shows the middle row. Grenzgebiete belongs
to the last row. These observations verify the text. The flag mapping
comes from the drawing code and installed art.

**Verified in source.** `game/actwin.cpp:355–375,529` checks ownership,
manning and `IsOccupied` (`game/buildings.cpp:2910`) and fills the attack
page. `game/garrison.cpp:201,441,551` separates frontier range, available
attackers and actual dispatch. A frontier point must be within the target
type's radius. Sources need matching continent, distance at most 42 and
at least two soldiers. Retain one defender. For distance d, multiply the
remaining count by sortie percent and min(42, 55 − d), then divide by
4200, dropping the fraction per source. Counting alone does not establish
a traversable route. Native checks use full distances and an actual path.
DOS ring ordering and interception remain open comparisons.

### Follow-up orders and the soldiers at the door

**Verified original behavior in source.** The player path through
`game/actwin.cpp:355–375,529,1025` and `game/garrison.cpp:441,551`
has no exclusion for an existing attack. Each order draws from the
current rank counts. The availability calculation includes distance.
The dispatch loop applies the sortie percentage to each source as it
visits it in ring order. Gold removes a dispatched soldier and increments
the number expected back. `GARRISONS::Adjust` (331–377) includes that
number in the occupation total. The native [warehouse response](DEVIATIONS.md#m013--conquest-and-engagement-timing)
deliberately leaves the sortie vacancy open for a replacement.

**Verified original behavior in source.** `game/army.cpp:790–843,937–998`
selects a defender, removes the rank from the post and records the
expected return. `game/houseaimer.cpp:70–111` handles admission, capture
and a surviving defender's return. This makes the rank outside unavailable
for simultaneous dispatch or training. The native roster retains the
gate fighter for accounting and excludes that rank from work inside.

**Unresolved uncertainty.** The [native Roman II run](M013_FOLLOW_UP_ATTACKS.md)
exercises a second order during a duel. The precise DOS arrival order and
the handling of a warehouse delivery competing with a late attacker for
the last place have no matched observation.

### Exploration, shared text and saves

* **Verified in source.** `game/owner.cpp:1254` accumulates per-player
  triangle sight. `SetOwner` at line 588 also recognizes campaign contact
  on land already marked SEEN. Compare `game/display.cpp:344`,
  `game/gamewin.cpp:242`, `game/mapview.cpp:542,1111–1115` and
  `game/minimap.cpp:119`. Aufklärung off selects MAPF_ALLSEEN. No
  additional expiry check for formerly observed enemies was established.
  Native node coverage remains an approximation of partial triangles.
* **Verified in source and observed in DOSBox.** In
  `game/desktop.cpp:1107–1166`, SetTip broadcasts a text ID and records
  the owner. EndTip clears only the current owner's text. ShowTipText
  visits the primary line and all registered lines. See control handling
  in `game/controls.cpp:256,288,2551` and registrations in
  `gamemenu.cpp:161`, `statswin.cpp:442,591,964`, `priowin.cpp:686`,
  `actwin.cpp:767` and `bldwin.cpp:403,1200`. The latter also describes
  a separate Gold help window. Its complete contents remain unverified.
* **Verified timing, unresolved letter deletion.** `game/desktop.cpp:1029`
  checks elapsed game time and the two warning flags. Both manual
  (`game/gamemenu.cpp:993`) and automatic saves (1135) call
  `game/gamefile.cpp:369` before the write result is known. Resetting
  warning state does not establish removal of old letters. Native
  cleanup on successful replacement is an explicit choice (D75, D78).

## M013 · Physical conquest, combat scripts and observation

**Verified in the reconstruction.** In `game/houseaimer.cpp` around
78–105, entering a defeated military post leads to Capture, Arrive and
adjustment. The HQ takes a separate removal path. In
`game/buildings.cpp` around 2596, Capture clears old orders, changes
administration and replaces the entrance flag on the same vertex. The
building survives with its stock. Re-evaluate influence and the flags
and routes on lost ground. The drawing path in `game/mapdraw.cpp`
around 513 distinguishes the builder's architectural set from current
control. A change to a land claim alone cannot represent this operation.

**Verified in the reconstruction and local data.** `game/army.cpp`
(FightRound and Roll around 211 and 295, fall and continuation paths
around 636 and 780) separates ready, alternating blows, parries, misses,
hit reactions and a fall. The two sides use distinct sequences. A hit
uses the victim's nation, rank and side to find the reaction, then the
striker's rank on the opposite side in that same national set to find
the additive offset. The miss variant has a random choice. Resolve that
choice once in the simulation. See `game/gametabs.cpp` around 628 and
`include/romanim.hpp`. The installed German 1.51 S2.EXE at file offset
`0x1cc290` holds 40 records of seven little-endian words, ordered by four
nations, five ranks and two sides. The installed ROM_ANIM.DAT programs
address ROM_BOBS.LST frames. The loader compiles reachable programs
including both fall entries at runtime. A data probe found eight-step
ready and attack sequences, a seven-step reaction, longer hit variants
and twelve-step falls. The exact DOS transition frame for unequal
program lengths remains uncertain.

**Doors.** In `buildings.cpp` around 1490, MakeReady distinguishes
workplaces awaiting occupation from depots and buildings without a
regular worker. Production also changes some doors (around 1220).
See `houseaimer.cpp`, `mapaimer.cpp` around 90 and `mapdraw.cpp` around
624 and 1079 for crossings, the open overlay at base + 4 and offsets.
A completed military house waiting for its first soldier can show an
open door. The whole building class cannot be inferred from vacancy
alone. Native crossing durations remain an approximation.

**Attack window.** `game/actwin.cpp` around 529, 626, 637 and 1083
places the conditional swords page before the always-present lens
page. It uses the full strong/weak artwork (12 and 13). The lens
opens display actions, including observation (90), the combined
house-label option (161) and return home (162). See `desktop.cpp`
around 1575 and 1824, `gamewin.cpp` around 719–833, `mapview.cpp`
around 1829 and `clip.cpp` around 501. The supplied DOS attack capture
confirms the adjacent lens, complete strong figure and light selection.
Direct DOSBox inspection confirmed the observation pane and its controls.
See [comparison limits and native evidence](M013_CONQUEST.md).

**Blocked military approaches.** In `game/mapaimer.cpp` around 544–659,
FIGURES::IsBlocked and RunMapAimer distinguish a waiting step from a
failed route. A still-blocked movement retries the path at check 20.
`game/army.cpp` around 550 and 611 also searches for adjacent enemies
in SOLDIER::Wait and Meet. The native retry reuses terrain traversal
for military approaches only. The original sweep and encounter behavior
on two crossing routes is not fully reproduced. See
[the Free Play reproducer](M013_CONQUEST.md#additional-free-play-checks).

### Road construction after felling

**Verified original behavior in the reconstruction.**
`game/world.cpp:138–155` publishes one object layer. The renderer
(`game/mapview.cpp:1112–1155`) and `SetSite` (`game/sites.cpp:232–331`)
read the current object. Trees allow walking but block roads. The
final felling stage substitutes a fading object and updates sites
(`game/owner.cpp:154–169`). The fading picture later disappears
(`378–387`). Tree growth updates each node once per row visit
(`407–424`). Both an adjacent panel move (`game/roadpanel.cpp:99–134`)
and a route to a distant click (`game/cursorpanel.cpp:49–57,90–127`)
consult `CanRoadStep` (`game/sites.cpp:544–583`). There is no permanent
road prohibition for the tree's former position.

**Installed file evidence.** Roman IV's `MIS_0003.RTX:7–10,146,232–236`
sets computer barriers, a headquarters at (97,84) and the objective
at (97,68). The barriers concern computer military siting
(`game/houseground.cpp:58–69`). Neither the barriers nor the objective
reserve a road corridor. See the [native trace and DOS controls](M013_ROAD_OCCUPANCY.md).

## M013 · Pennants, evacuation and bones

### Verified in the reconstruction

* In `game/mapdraw.cpp`, `DrawMapBuilding` (480–519, 609–622,
  647–681) reaches the garrison shapes on a ready, manned military
  building or HQ. A military post uses its current garrison count,
  capped at four. A standard HQ uses four regardless of reserves or
  stored ranks. The special mission HQ draws its own art and returns
  early. See the building kinds in `game/buildings.cpp` (239–277).
* The shape range starts at 3162. `game/flagpics.cpp`,
  `game/gamefile.cpp` (235–248) and `include/shapes.hpp` distinguish it
  from the three four-frame frontier classifications beginning at 3150.
  Read the signed 16-bit flag coordinates at +10 and +12 in the
  36-byte national building record in the local German executable
  (`0x1c8718`, nation-major, 32 kinds per nation). At the building
  anchor plus that offset, subtract two pixels from y. Add three pixels
  and three phase units per successive pennant, top to bottom. Sample
  the low three bits of building ID plus animation phase plus that
  increment. Apply the current owner's four shades starting at palette
  index 128 plus four times the colour slot (`include/player.hpp`).
  Territory uses separate coordinates and the low two game-time bits.
* `game/garrison.cpp` (167–188, 348–374, 586–611),
  `game/houseaimer.cpp` (69–152), `game/army.cpp` (790–812, 953–995)
  and `game/buildings.cpp` (2596–2644) distinguish orders, walking,
  arrival, departure for combat and first occupation. Rank determines
  neither stack height nor art. In particular a defender outside the
  gate no longer contributes to the occupants inside.
* `BUILDINGS::Evacuate`, `Clean` and `Remove` in
  `game/buildings.cpp` (393–605) enumerate the stored figures by job
  at the building position for a ready, manned store. The ordinary
  departure queue does not serialize this escape. Inventory destruction
  charges all stored wares, invalidates orders and removes the store.
  Expelled garrison ranks and a builder inside a site have separate
  branches. The HQ releases land. A harbor also forgets vessels, waits
  and separately earmarked expedition supplies. `game/playerst.cpp`
  (223) counts all three storage kinds.
* `game/chaot.cpp` (100–275), `game/random.cpp` (76),
  `include/figure.hpp` (79) and `game/trans.cpp` (1103–1121)
  distinguish a new evacuee from conversion of a stranded figure.
  Soldiers receive 254 decisions. Civilians receive 30 plus an inclusive
  draw from 0 to 100. The figure decrements the counter before an idle
  decision. At zero it leaves bones and dies. A completely trapped
  figure with no passable neighbor instead dies directly. One shared
  store search becomes available after every 24th figure pass. Gold
  checks owner and job admission, selects by flat distance, then tries
  a free path of at most 60 steps. A nearer island can mask a reachable
  alternative. Otherwise, scan from northeast clockwise, weighting the
  two directions adjacent to the current heading seven times each and
  each other legal direction once. A step uses the height difference.
* The two `LeaveBones` call sites are `game/army.cpp` (649–661,
  after the fall animation) and `game/chaot.cpp` (220, timeout).
  `game/owner.cpp` (41–45, 363–386, 1668–1672) uses the **static
  fading map object** class only in an empty object slot. Flags occupy
  that slot. Roads alone do not. Another death cannot refresh existing
  remains. A flag or building replaces them. Road creation calls
  `ClearDecor` in `game/trans.cpp` (393), which only removes eligible
  decorations. No blocking or resource effect is added.
* `include/map.hpp` (295–297) and `Grow` distinguish the low seven
  picture bits from three age bits. Seven row visits decrement the age.
  The eighth replaces picture 47 with 48 and resets its age. The next
  eighth visit clears the object. `Grow` visits one of 256 rows per
  game step, including rows beyond short maps. The first wait depends
  on the row. `game/objpics.cpp` (75, 136) and `include/shapes.hpp`
  select images 547/548 and possible shadows 647/648. All three installed
  terrain lists supply both images and leave both shadow slots empty.

### Observed in German Gold

The supplied Roman fortress series shows 1, 2, 3, 4 and 9 swords in
the inspection window. The corresponding stacks grow to four and stay
there. Independent DOSBox captures also cover the intervening counts.
A completed Lagerhaus in a disposable copy of *Der Fladen* showed
12 helpers and two builders. Demolition produced flames and a group of
figures leaving the building, with the road flag still standing.
These observations do not establish the RNG stream, an individual
survival guarantee or casualty timing. See [measurements and remaining
questions](M013_RECONNAISSANCE.md).

## M013 · HQ loss and the Roman II catapult

* **Verified in the installed German data and reconstructed code.**
  `DATA/MISSIONS/MIS_0001.RTX` requests Nubian HQ 24 at (44,11)
  and catapult 31 at (41,16). `game/missions.cpp:213–221` dispatches
  SET_HOUSE to NewBuilding. The script fixes a location. Subsequent
  construction still uses the settlement. Events 20 and 21 inspect
  exploration and ownership at (41,16). They show text 16 and enable
  the catapult respectively. Occupation at (48,9) leads to the gateway
  event chain 30, 99, 98. None requires a live launcher ID.
* **Verified source behavior.** `game/houseaimer.cpp:87–97` distinguishes
  capture of a garrison from removal of the enemy HQ.
  `game/trans.cpp:827–836` and `game/buildings.cpp:393–605` lead to
  evacuation, inventory loss and release of the HQ claim.
  `game/owner.cpp:829–1015` collects exposed objects, preserves occupied
  posts, spreads surviving influence in occupation order and prunes
  flags, buildings and roads on foreign land or the frontier.
  `game/trans.cpp:273–322` removes a flag's links. The land pass has
  no test for road access to a store. A protected flag can outlive
  its building, even without links. See the [HQ exception](DEVIATIONS.md#hq-entrances-and-objectives).
* **Verified mode checks.** `game/trans.cpp:1121–1133` schedules Roman
  events every 20 ticks and World or Free Play checks every 160.
  `game/playerst.cpp:299–310,425–510` separates sites from completed
  buildings. Domination sums non-allied opponents' building totals.
  World checks opposing HQ counts. Neither test orders mass demolition.
* **Verified presentation evidence.** `game/mapdraw.cpp:985–1048` indexes
  job art by the figure owner's nation. Compare `game/gametabs.cpp`
  and the installed JOBINFO records at file offset 0x1cb96c. Each
  nation has 72 eight-byte records. The walking body and width come
  from bytes one and two. The prior walking lookup always used the
  first nation. The duel uses its own national fight sequence.
* **Verified sound mapping.** `include/sound.hpp`, `game/gamefile.cpp:376`,
  `game/gamemenu.cpp:980` and `game/sfx.cpp:18,112–123` associate
  refusal 59 with original file-operation errors and map it to
  SOUND.LST entry 109. The native preflight error is specific to this
  engine. See [measurements and direct observations](M013_SAVE_INTEGRITY.md).

## M013 · The warehouse exit and the Roman III fortress

**Verified original behavior in the recovered source.** Follow the
[flag categories](#garrison-marks-and-attack-availability) through
`include/player.hpp:22–27`, `game/priowin.cpp:188–198` and
`game/garrison.cpp:223–291,331–402,424–436`. The classifier writes the
band into the garrison. The adjustment reads setting 4 plus that band.
The minimum is one after integer truncation. Compare occupants plus
incoming against the target. An order for each missing soldier increments
incoming and enters the common figure queue. Withdraw only present soldiers,
preserving one, with rank choice opposite the desired strength. The
resident markers at `game/mapdraw.cpp:664–681` saturate at four. The
territorial flag uses the band and animation phase separately.

* `game/trans.cpp:388,892,1103–1142` and `game/buildings.cpp:287–316,1517`
  distinguish staffing a road, adding a donkey, starting an uneven
  medium or large non-harbor site with a planer, requesting a builder
  and filling a workplace. Figures move before the 16-frame order pass.
  Periodic ware demand uses 240 frames. Building work uses 48. Review
  up to 40 garrison records on frame 28 modulo 32. The 80-frame transport
  dispatch is a different operation.
* `game/orders.cpp:112–185,256–328,407–457,472–582` gives helpers and
  donkeys initial priority 70, other figures 50 and goods a priority
  based on their request. Age pending entries, select up to 20 and visit
  active slots. This allows figure and ware requests in the same pass.
  A figure attempt resets priority to 40 and a busy source can add five.
  Unavailable ordinary scout and geologist orders can lapse. With a
  builder source found and fewer than two requests counted at the site,
  the order handler can request the individual building materials even
  if the builder has to wait for the door.
* See `game/buildings.cpp:656–717`, `game/houseaimer.cpp:298–331,411–433`,
  `game/figures.cpp:506–522` and `game/inventory.cpp:330–393,488–536`.
  Source selection precedes the home test. A store can provide the
  professional or equip a local helper where allowed. A pedestrian
  departure uses the doorway. A ware also needs flag space. A free
  entrance for returning personnel and a free outgoing worker are
  distinct. Explicit exports follow the separate building handler.

**Observed original behavior.** In a disposable German Gold 1.51 Roman I
opening under DOSBox, workers appeared during expansion and boards left
while the roads were in use. The [timed observations](M013_DISPATCH.md)
give the setup and limits. Exact internal order IDs and contention times
remain unresolved. The native rotation and extra retry are intentional
engineering deviations.

## M013 · Freight recall and redistribution

25 December 2026 · [Roman III native evidence](M013_FREIGHT.md)

**Verified original behavior in the reconstructed source.** Line numbers
refer to `game/` unless indicated otherwise.

| Handler | Consequence |
|---|---|
| `trans.cpp:414–454,522–547`, `transport.cpp:453–481,522–540` | Unlink recalls wares on either endpoint whose next flag used that link. Cancellation reduces ordered input, reopens construction demand or deletes the ordinary order. Expedition transport has a separate reopening path. |
| `g_flag.cpp:445–516,544–580,627–642` | Splitting relinks through the new flag, clears affected pickups and redistributes carrier duties. The final order survives. |
| `road_carrier.cpp:265–285,303–380`, `transport.cpp:175–220` | An intermediate flag can block or exchange a load. Successful placement without a next flag cancels the order. A carried cancellation becomes unassigned at deposit. A final building delivery is distinct from an intermediate slot. |
| `buildings.cpp:2322–2383`, `figures.cpp:168–191` | Demolition retires pending requests and separates interrupted flag and carried orders. Interruption on the actual deleted road can destroy the carried unit in Gold. Native recovery deliberately conserves it. |
| `bldwin.cpp:596–610`, `buildings.cpp:690–778,792–811,1386–1421,3030–3050`, `orders.cpp:193–229,407–444,603–651` | Military stop cancels pending coin requests. The completed dispatch has a different order state. Stopped consumers drop out of new requests and scoring. Paid work can finish. Delivery does not recheck the switch. |
| `inventory.cpp:174–190,248–264`, `range.cpp:394–474` | Stop and export exclude new storage destinations. The default score is five, with separate recruitment-kit and expedition adjustments. |
| `trans.cpp:1137–1140`, `transport.cpp:361–396`, `range.cpp:24–25,149–223,271–289,394–474`, `include/range.hpp:15–16` | Dispatch visits unassigned deposits every 80 frames at residue 77. Search from the actual flag including itself, within loaded cost 245. The first ten positive hits compete. Subtract integer cost divided by ten, floor at one, keep the first equal score. Allocate the new order, deliver locally or search back from the target with bound 250. |

**Observed original behavior.** With the German 1.51 installation copied
to a temporary drive under DOSBox 0.74-3, 50,000 cycles, load Roman II.
Removing the road immediately west of the HQ entrance left both flags.
Traffic continued on the other roads. The fortress coin switch added and
removed the stop sign. These observations establish the visible controls
and topology only. The DOS save has no matching Roman III order trace.

**Inferred behavior and uncertainty.** Native stock still reserved inside
the depot corresponds to a pending coin request. Porter departure marks
the boundary for committed delivery. The exact DOS carrier order, branch
timing and choice between competing military sites in this private native
game cannot be observed. Gold's `BUILDING::Prio` also applies a threat
bonus to military demand. The existing native customer score lacks this
bonus. Only one reachable military candidate qualified here.

## M013 · Engagement uniforms and intermediate seafaring

**Verified original behavior.** Soldier ready scripts can reference a
national walker inside a duel. The rank, cast and color slot of each
participant remain independent. [Frame evidence](M013_COMBAT_FRAMES.md)
traces the script, standing poses and shared death artwork.

**Observed original behavior.** [The private German DOS run](M013_DOS_SEAFARING.md)
confirmed a large marked site at (8,36), the occupation diary, both
ordinary and harbor building choices and the distinction between manual
and automatic flags at (8,37). The marker survived unchanged from the
installed MISS203 map. [Seafaring](M013_SEAFARING.md) follows the site,
warehouse, expedition and ship window handlers. The [yard audit](M013_SHIPYARD.md)
covers the thirteen deliveries, hull pictures and sound cues.

**Secondary engineering evidence.** The [freight investigation](M013_MARITIME_LOGISTICS.md)
pins the three comparison trees, licenses and decisions. Gold handlers
establish the shared 40-place limit and warehouse demand. Native route
selection and recovery have deliberate differences. See the [limits
of the comparison](M013_SEAFARING_VERIFICATION.md).

### Ordinary freight and the trade editor

**Verified original behavior.** The forty places in
`game/harbors.cpp:554–600` use one running count for goods and jobs.
The layout in `game/shipwin.cpp:396–432` continues the icon index across
them. Arrival handles discharge, provisioning and onward assignment
in `game/ships.cpp:545–613`. The [evidence table](M013_TRADE_EVIDENCE.md)
separates this from the observed DOS expedition and the 16-tick step.

**Authorized addition.** The [player route editor](M013_TRADE_ROUTES.md)
uses the harbor and register entry points, warehouse icon and profession
ordering, Gold bitmap forms and the existing pressed, disabled and
confirmation behavior. Gold uses its own automatic destination scorer.
The new controls, directional limits and hold totals have no DOS
counterpart.

### Roman IV navigation and the harbor light

**Verified original behavior.** [Landkarte](M013_GOLD_MINIMAP.md) traces
`game/desktop.cpp`, `game/minimap.cpp` and the German key list. L and
the globe open the same window. Sampling and left-down use the same
integer division on each axis. The local discovery mask precedes all
three filters. The current view uses the clipped center arrows in
shape 23. `game/mapdraw.cpp:629–636,731–754` draws a shared beacon
and a separate national light on completed harbors. The
[national records](M013_HARBOR_BEACON.md) determine which layers exist.

**Observed original behavior.** In German 1.51 on Auf hoher See, the
independently predicted explored colors matched seven DOSBox pictures
across control changes, both map sizes and window restoration. Two Roman
harbor views matched both light layers at the corresponding phases.
The other nations have file evidence. See [native acceptance](M013_SEAFARING_PRESENTATION.md)
and [D82](DEVIATIONS.md#d82--landkarte-and-harbor-lights).

## M014 · Routing and motion

26 December 2026. Source locations below refer to the reconstructed
German Gold tree. [M003](#m003-flag-and-road-network), [M012 recovery](M012_RECOVERY.md)
and [M013 freight](M013_FREIGHT.md) supply earlier evidence.

**Verified original behavior.** In `range.cpp` 149–254, 283–392 and
394–495 follow the range initialization, cheapest temporary entry,
successive exits, distance and load terms, predecessor update and path
readout. Find works back from the requested end. The side of a flag at
which the penalty is taken matters. The first equal predecessor survives.
For the native ordered supplier comparison retain the existing secondary
flag ID rule. A closest store and a free departure slot answer separate
questions. See `transport.cpp` around 175, 277, 361 and 453 for placement,
recipient choice, dispatch and cancellation.

**Verified original behavior.** Follow `road_carrier.cpp` from RunCarrier
around 109 through the phased examination near 158 and the loaded end
checks around 265. An empty road turn depends on figure ID and game
time modulo three. Pickup and loaded work have their own branches.
Check a return load at the full end before treating congestion as a
dead end. See `trans.cpp` 414–522 and `chaot.cpp` 153–266 for interruption
and wandering. These paths do not establish the native rescue guarantees.

**Verified original behavior.** In `figures.cpp` 101–127 and 420–505
follow the logical destination, direction, speed selection and remaining
step. The drawing path through `mapview.cpp` around 1253 and
`mapdraw.cpp` DrawMapFigure from 819 offsets the destination by the
remaining step. Preserve arithmetic right shifts on negative products,
separate height and planar terms, entrance shifts, facing and sprite
phase. An adjacent offset remains local when map coordinates wrap.
The installed art supplies the relative load and shadow placement.

**Verified original behavior.** The occupation code in `game/owner.cpp`
634–824 and 1075–1175 distinguishes the protected post and entrance,
strength falling with distance and the border formed by neighboring
triangles. Preserve the incumbent on an equal claim. In `mapview.cpp`
285–350, 405–565 and 1069–1253, later rows can draw across earlier
figures. A moving worker cannot simply be placed on top of a finished
map. The [native follow-up](M014_FRAME_COSTS.md) checks those constraints
with conquest saves and full redraws. The same file at 780–895
supplies road texture and shading inputs. The cache and incremental
barycentric evaluation are native engineering choices. The direct pixel
oracle checks native arithmetic, leaving DOS scan conversion open.

**Verified original behavior.** `game/trans.cpp:1096–1120` advances
figures before building work, scheduled when the frame plus two is
divisible by 48. In `game/mapaimer.cpp:75–85,116–128` a map walk has a
bound and can fail. The fisher uses a distinct destination argument.
The [Roman IV investigation](M014_PACING.md) checks an equivalent early
failure in the native walk. Equivalence to every DOS search tie remains
unresolved. `game/display.cpp:68–71,124–136` and
`game/palette.cpp:626–694` establish the two independent palette ranges
and timer gate. The host can look up the final color after selecting a
logical pixel because it samples a single index.

**Inferred behavior and unresolved uncertainty.** Equal outcomes in
the native route oracle and installation runs establish regression
coverage. They cannot establish original DOS pacing on a particular
machine or match every pickup, doorway and recovery pose. No new matched
DOS observation was made. [Native deviations](DEVIATIONS.md#m014--display-sampling-and-recovery)
cover sampling and recovery. The [Widelands comparison](M014_WIDELANDS_COMPARISON.md)
records secondary engineering evidence separately.

## M014 · Maritime management and loading

**Verified original behavior, reconstructed source.** The transfer budget
is shared by goods and jobs in `game/harbors.cpp:554–600`. The arrival
handler in `game/ships.cpp:578–610` unloads before asking the harbor for
another transfer. The register entry in `game/gamemenu.cpp:977` and
the [Gold map trace](M013_GOLD_MINIMAP.md) anchor the entry and map.
See [freight evidence](M013_MARITIME_LOGISTICS.md) and the
[save interface](GOLD_SAVE_INTERFACE.md) for the original handlers.

**Intentional engineering deviation.** Names, an integrated route chart,
drafts, dedicated ships, player-directed calls, through cargo and per-call
rules extend automatic service. The supplied comparison image informed
the placement of chart and lists. No interface data came from it.
The new controls have no DOS counterpart. Their checks are native.
**Unresolved uncertainty.** Original simultaneous berth tie ordering
and exact DOS behavior under failed loads remain outside this comparison.

## M014 · Warehouse pull and harbor controls

**Verified original behavior, reconstructed German sources.** In
`game/trans.cpp:1110–1122` the order scan runs every 240 frames and
dispatch every 16. Production has a separate 48-frame phase. In
`game/orders.cpp:603–651` the ready, enabled workplace selects one
least-filled input below its limit, using stored plus ordered. An
uncovered empty input can initiate an order even when another request is
open. For other refills the building-wide request count must be zero.
`game/buildings.cpp:1299–1320` updates ordered quantities by slot and
the aggregate count together. Fresh output can independently fill these
slots. Its score at `buildings.cpp:1386–1417` gives the distribution
setting three times the influence of the missing percentage.

`game/orders.cpp:309–329,407–457` separates ranking and store search
from the actual transfer. `game/buildings.cpp:690–716` checks flag space,
stock and the entrance before withdrawing inventory for a porter. This
distinction matters on long roads. An empty buffer, an acknowledged order,
a departing porter and a delivery are four different observations.

**Verified original geometry.** `game/bldwin.cpp:332–401,663ff` gives
the 416-high store its own stock hover line at y=305, height 24, and a
fourth storage control for an expedition at a harbor. Neither the manual
shipping controls nor harbor naming comes from this handler. The updated
native harbor reserves this line exclusively for item and control names.
See the [Roman IV measurements](M014_REPLENISHMENT.md). No new DOS timing
or framebuffer comparison was performed.

### M014 follow-up on independent gates

**Verified original behavior in the reconstructed sources.** In
`game/trans.cpp:1104–1123`, request creation precedes dispatch on a
shared boundary. Figures move first. In `game/orders.cpp:603–651`,
eligibility includes ready buildings before a worker arrives. The
scan excludes stores, stopped work, exhausted mines and fully promoted
occupied posts. A strict comparison retains the first equal minimum.
Supply lookup follows creation, so a missing material may win even if
only a different material is available. The exceptional uncovered
first unit and the aggregate request test apply to warehouse pull.
They do not impose a one-ware physical transport limit.

`ORDERS::Tick` (309–329) visits multiple ranked orders, calling
`DoWare` (407ff) for each applicable entry. `BUILDINGS::SendWare`
(`game/buildings.cpp:690–716`) tests stock, flag room and that store's
porter availability. A successful launch clears readiness there.
**Inferred behavior.** Independent eligible depots can launch on the
same pass. No single economy-wide freight token is evident here.
The native single successful FIFO removal was a Rust restriction.
These are source findings. The private Roman IV replay measures the
native simulation, with no new DOS runtime comparison.

## M014 · Boatmen on short waterways

**Verified original behavior in the reconstructed sources.** A completed
water road issues a normal road order for job 70 at the origin
(`game/trans.cpp:338–395`). The four-step limit is in
`include/g_way.hpp:14` and `game/sites.cpp:540–584`. An unfinished draft
has no such order. `game/orders.cpp:472–580` calls the figure search and
can switch a failed boatman request to the other end of that same road.
`game/range.cpp:340–388` tests ready stores, including harbors.
`game/inventory.cpp:330–413`, `include/game.hpp:130–132` and
`game/gametabs.cpp:361,437,512,587` identify a helper and one boat.
This is a temporary equipped role outside the thirty inventory jobs.
The inventory return mapping separates the base worker and carried good.
Job 68 is the shipwright's output pose. The two roles are distinct.

The exit and walk pass through `game/buildings.cpp:656–714`,
`game/houseaimer.cpp:298–330,414–441` and `game/aimer.cpp:114–159,495–524`.
The figure settles at an incident flag, clears the order and becomes the
water carrier there. `game/road_carrier.cpp:109–426` uses the ordinary
two-ended pick, approach, carry, full-flag probe, exchange and final door
delivery. Empty carriers examine work every third phase and return to
half the step count, rounded down. The extra helper idle gestures do
not apply to boats. The movement rate still comes from slope speed.

**Verified file and source evidence.** `game/gamectl.cpp:258` and
`game/mapdraw.cpp:92–93,998–1042,1114–1134` distinguish carrying the boat
on foot from rowing it. The installed German executable maps the
walking load to carrier body 15. Read the six signed horizontal and
vertical cargo anchors at file offset `0x1c8634`. `DATA/BOBS/BOAT.LST`
has 50 slots. The first 48 address direction times eight plus animation
phase, with frame zero at rest. Draw the carrier picture's small cargo
sprite at the anchor, raised one pixel on frames 1–3. Frame 1 cues rowing
(sound 34). There is no separate pedestrian shadow in this branch.

**Unresolved uncertainty.** `game/trans.cpp:414–454` interrupts a removed
road and cancels its request. `game/chaot.cpp:69–124` can reduce an
interrupted carrier to a helper or lose the equipped ware. This does
not establish reliable recovery of a boat and its freight. No matched
DOS runtime trace establishes the precise failure timing, source ties
or doorway overlap. See [the deliberate recovery rules](DEVIATIONS.md#m014--waterway-service).

## M015 · Catapults

Reconstructed German Gold handlers below are relative to the local
`sources/game` tree unless indicated. See the [native rules](M015_CATAPULTS.md)
and [verification record](M015_VERIFICATION.md). File positions refer to
the inspected edition. No executable data is included.

### Verified original behavior

* `gametabs.cpp:262–285`, `priority.cpp:81` and the installed German
  building and weight records (file offsets `0x1cb60c + 27 × 31` and
  `0x1cb329 + 31`) identify type 31, medium plot, work group, helper,
  no tool, four boards, two construction stones, four stone input
  spaces, two work steps and input weight 80. `buildings.cpp:720–778,
  1385–1405, 1491–1520` separates receipt, ordered quantities and
  staffing. See also `orders.cpp:603–651`.
* `buildings.cpp:122–148, 1621–1727, 2008–2053` traces military search,
  selection and start. Search up to radius 12 without the center or a
  same-land restriction. Visit successive hex rings from their northwest
  corner, clockwise starting east. The original collects up to five
  ready, manned military buildings and randomly indexes that list.
  A selected own building can veto the start. There is no threat score,
  player ranking, visibility test or alliance check. Catapult work bypasses
  the diplomatic path of a conventional attack. M015 deliberately changes
  the candidate set as documented in [deviations](DEVIATIONS.md#m015--catapults).
* `random.cpp:76–100` and `StartCatapult` establish a draw even for one
  candidate, nominal 70% with an inclusive 0–100 comparison, and on
  failure a random adjacent hex. Commit a stone only after a start is
  possible. `helpers.cpp:91–115` selects direction using doubled odd-row
  coordinates with horizontal ties.
* `buildings.cpp:790–811, 1240–1280` and `trans.cpp:1100–1167`
  distinguish the building work pulse from the shot update. Stop gates
  new work. Two work pulses finish the cycle and the following pulse
  can start the next. `shots.cpp:49–84` counts 22 aiming updates including
  the start tick, 48 flight samples and four dust poses. Check the
  actual landing tile once when flight ends and report a building hit
  to its owner. Empty ground can receive
  decoration. Misses remain physical shots.
* `HitBuilding` (0x2eeb4, `buildings.cpp:1733–1754`) checks the current
  building and handles ready, manned military posts.
  `GARRISON::Weakest` (0x399c9) and `Leave` (0x391ad) remove one
  lowest present rank. In `garrison.cpp:181–187,538–550`, the rank
  bucket and total both fall. `playerst.cpp:125–141` then subtracts one
  job and one figure from the player before the empty check removes the
  building. `buildings.cpp:393–439,488–520` evacuates only the remaining
  rank buckets. All are zero for the last defender. Incoming soldiers
  have a separate count in `include/garrison.hpp`.
  `ARMY::TakeSoldier` (0x3b0f3) has already taken
  a gate defender outside. No field victory or treaty change follows
  from the stone. No soldiers inside leads to `TRANS::RemoveAt`
  (0x266ba), `BUILDINGS::Remove` (0x2cce7), `DetachSoldiers` (0x302de)
  and `OWNER::ReleaseLand` (0x3eb28). This is a loss of influence.
  No civilian conquest or inventory award is involved.
* `buildings.cpp:101–111, 1710–1720`, `mapdraw.cpp:698–705, 769–781`
  and `mapview.cpp:1652–1686` separate building poses and the final
  projectile overlay. The installed signed launch offsets begin at
  `0x1cb180`, with a further six-pixel vertical adjustment. Directional
  building animation replaces the idle pose 1776. The installed
  `ROM_ANIM.DAT` has 28 poses per direction starting at 3206 with
  stride 30. The map set supplies 3100 (stone), 3101 (shadow) and
  3102–3105 (dust). Integer projection uses a 50-pixel parabola and
  dust retains the last flight position. `bldwin.cpp:418–433, 842–911`
  distinguishes input slots from production controls and yield.
  `mailbox.cpp:60` covers the hit notice.

### Impact scenery and sound

**Verified original behavior.** `SHOTS::Update` (`shots.cpp:65–78`)
uses the live building first, then the empty map-object word. The latter
branch writes `OBJ_DECOR | 3` directly. It does not roll another random
number or test road, terrain, visibility or why the stone landed there.
`owner.cpp:51–56` and the installed German executable's nine-byte record
at `0x1cc4cc + 9 × 3` identify nonblocking small stones with the road
removal flag clear. `objpics.cpp:63–70,124–131` resolves the picture
and shadow against the map list at base 500. The installation tests
resolve 503 and 603 for all three terrain sets. The quarryable class in
`owner.cpp:188–232` is separate.

`Grow` (`owner.cpp:363–452`) has no decoration countdown. Road creation
calls `ClearDecor` (`trans.cpp:393`, `owner.cpp:130–136`). The flag
and building writers replace the object outright (`trans.cpp:262,313,622`).
Tree, field and sign writers do the same (`owner.cpp:116–118,242,293–301`).
The eligibility checks in `sites.cpp:251–332,615–627,782–793` allow
nonblocking decorations. `gamefile.cpp:389–392,427–428` and
`world.cpp:145–149,190–242,249–280` retain the object planes in the
saved world. This supports ordinary persistence until replacement.

**Verified silence on the inspected paths.** `gamectl.cpp:244–254`
binds the shared building animations. `anims.cpp:138–169` advances the
counter before reading an instruction and handles sound opcode 4.
Each of the six installed `ROM_ANIM.DAT` catapult counters contains
28 literal pictures followed by END. None calls a subroutine or emits
a sound. The start, shot update, hit, overlay and decoration handlers
also have no direct firing or impact cue. This includes the transition
from flight to dust. The affected player's `MSG_HIT` uses the ordinary
message sound 64 (`mailbox.cpp:60,202–242`, `desktop.cpp:1037–1053`).
Visible fire has its own phase-zero sound 46 (`objpics.cpp:79–91`,
`mapview.cpp:1111–1145`). Neither is a projectile sound.

### Observed original behavior

In German Gold 1.51 under DOSBox, a controlled Roman II save on a
disposable copy with three stones showed three lit spaces and a fourth
dark one. The helper, information, demolition and jump buttons were
present. There was no percentage or production toggle. This isolated
window check does not establish combat timing or an audible launch.

### Inference and remaining uncertainty

Start-to-start timing of 144 native ticks and impact age 69 follow
from the work and shot call order. The terrain cases above follow
from the object-slot check. Timing, audible playback, seam trajectories,
clipping, collateral drift and
an interrupted duel still lack matched DOS frame or audio traces.

## M015.5 · Edition and desktop evidence

### Verified original behavior

* `game/layout.cpp:40–48,100–128` sets and exposes the 12-pixel desktop
  margins. `game/deskdata.cpp:20–36` names the masks and BOB roles.
  `game/deskres.cpp:68–79` subtracts the appropriate right or bottom
  margin **and** the loaded BOB dimensions. `game/desk.cpp:263–275`
  places the center panel separately. Both DATA/RESOURCE archives report
  zero hotspots for the four figures and center panel. The paired headers
  give 48 × 84, 96 × 112 and 236 × 40. The old native zero origin omitted
  the margins. See [positioning](M015_5_INTERFACE.md#the-stone-desktop).
* `game/setupmenu.cpp:866–898,1294` distinguishes release and language
  branches. The English setup uses picture 998 and the large GUI title in
  ONGAME 340. The German one uses 997, its menu logo in picture 010 and
  the formatted build date. The English version string at index 3 belongs
  to the version display. It does not go in the lower-right date field.
* `game/font.cpp:286–296` loads 224 possible positions after the baseline
  metadata. In the two installations the used faces have 115 populated
  slots each. `game/textout.cpp:166–194` distinguishes actual cell advance
  from the historical proportional cutoff at BF. The German statistics
  caption retains its measured Gold origin. New controls measure the complete
  glyph run. See the [mapping](LOCALIZATION.md#fonts-and-registration).
* `game/palette.cpp:198–220` sends six significant bits to the DAC.
  `game/gamectl.cpp:151–220` builds lookup tables on palette colors.
  The original RGB entries, palette index, shadow remap and final physical
  color transform are distinct. See [the controlled test](M015_5_VERIFICATION.md#palette-and-brightness).
* `game/desktop.cpp:1730,2157–2161,2368` connects the diary and pause
  handling to `PANEL_DARK`. In `game/controls.cpp:924–937` it applies
  shade zero twice. The first shade targets three quarters of each
  component before palette matching (`game/gamectl.cpp:211`). Native
  `dim_behind_diary` now applies the indexed table twice behind the
  diary, including the exposed desktop and world on scaled displays.
  The ordinary unpaused desktop retains its original palette.

### Verified installed files

The primary data profiles below are for the specific local binaries. The
CRC is an identity check for supported builds. Each profile also checks
length and internal markers before any record access.

| Edition | S2.EXE bytes | CRC32 | Internal evidence |
|---|---:|---|---|
| German Gold | 1,939,570 | 286fa457 | Gold V1.51 at 140c17, 15:21:40 and Aug 11 1997 at 141645 |
| English GOG | 1,934,962 | 98c4e727 | Mission CD V1.51 marker at 13fa17, English text and setup resources, no German August build stamp |

Offsets here are hexadecimal and end addresses are exclusive. Comparing
known record runs for ground, travel, occupations, stock, effects, cast,
buildings, workers and world missions revealed **two** displacements.
German 1c81e0..1cdba1 begins at English 1c6f18 (−12c8).
German 1ce094..1ce80c begins at English 1ccdbc (−12d8).
The file length delta is 1200. Applying that delta to records fails.
The adapter normalizes just these ranges in private scratch memory, later
range first because they overlap their destinations. The executable on
disk is never changed. Address fields differ. The readers consume validated
data fields only and never follow relocated executable pointers. The
installation tests and continuation checks cover the used metadata. We
make no equivalence claim for the complete executables.

The DATA and GFX trees held 294 German and 291 English files. There are
80 pairs of locale-suffixed files. The following names are relative to DATA.

| Files in each language | Format and use |
|---|---|
| TXT/ONGAME, TXT/NAMES | 600 and 300 indexed DOS strings |
| TXT/MISS_000 through MISS_010 | 120 records in 000–002, 50 in 003–010, including empty entries |
| ONLINE/HELP0000 through HELP0031 and HELP1000 through HELP1010 | 43 DOS text topics |
| TXT2/KEYS and CREDIT00 through CREDIT21 | Keyboard guide and 22 credit files |
| TXT3/ONGAME | Separate editor text, outside the game UI |

German uses GER, English uses ENG. TXT arrays have a little-endian 64999
tag, 16-bit count and a type-1 memory block with 32-bit length. Its 32-bit
offsets are relative to the block. Zero denotes an absent entry. A nonzero
offset must follow the table and lead to a bounded NUL-terminated string.
All thirteen paired TXT arrays agreed on counts and occupied indices.
The game reuses the established record roles. No translated sentence is
used for dispatch. Plain documents are bounded separately.

Of common paths with different bytes, 18 are campaign map headers with
localized titles, three are IDX files (RESOURCE, IO/IO and IO/EDITIO with
matching DAT contents) and one is SETUP010.LBM. The palettes and terrain
art compared equal. The regional free maps pair MAPS3/AKARTE00–17 with
OMAP00–17 and MAPS4/KARTE01–12 with MAP01–12. Differences in pairs 08
and 15 of MAPS3 extend beyond their titles. A localized title is no proof
that two files can host the same save.

### Observed original behavior and uncertainty

On disposable copies in DOSBox Staging, the German menu showed the embedded
logo and build date. The English GOG menu displayed its large English title,
the English V1.51 copyright line and no German date. The supplied gameplay
capture independently suggests a 27-pixel inset after pillarboxing and
2.25× presentation. In raw German and English DOSBox captures at 640 × 480
the opaque pixels of all four figures matched this placement within one
RGB level. The two supplied gameplay images show different scenes.
No synchronized DOS/native campaign
replay or full DOS dialog corpus is claimed. See [verification](M015_5_VERIFICATION.md).

### M015.5 fullscreen timing and failed walks

**Verified original behavior.** The host loop in `game/main.cpp:310–340`
polls the desktop, input and sound before dispatching simulation work.
`game/gamefile.cpp:235–249` separates phase updates from repeated transport
steps. These handlers provide no specification for X11 swap timing.

`game/buildings.cpp:1960–1981` selects fish before asking for a worker.
Finding no fish and failing to start a walk have distinct consequences.
`game/mapaimer.cpp:50–86` starts the search at the building flag, passes
the selected target to the free-path search, uses a specific endpoint
option for fishers and releases temporary records on failure.
`include/figure.hpp:79` gives the 60-step bound.

**Native engineering choice.** Rejecting an impossible last approach
preserves the selected resource and the failed attempt. No additional
random choice, exhaustion message or delay follows from that check.
[The comparison](M015_5_FRAME_PACING.md) tests equivalence with the native
FIFO traversal. Exact DOS tie-breaking remains a separate question.

### M015.5 worker and management window audit

**Verified original behavior.** The occupation handlers in
`game/buildings.cpp:1759–2006` distinguish resource choice from starting
the actual job. `Find` at 2008–2056 walks rings, filters candidates and
uses a random choice after gathering matches. The mine entry at 2117
uses deposits. `game/mapaimer.cpp:438,478` checks growth at work time.
`game/range.cpp:149–253,316–366,466–495` distinguishes the road search
from the customer, worker and store callbacks. `game/figures.cpp:483`
advances figures separately. The terrain and object passes in
`game/mapview.cpp:285,350,1069,1266` precede the overlay pass at 1519.

**Intentional engineering deviation.** The host can reuse opaque indexed
controls while painting the live values and hand. A sparse wildlife probe
can prove failure without visiting the whole ring. A backward road search
can return the selected road without materializing unused successors.
The [audit](M015_5_PATHFINDING_AUDIT.md) compares these choices with native
paths, saves and pixel output. Exact DOS frame cadence and input-to-photon
latency remain unresolved.

## M015.6 · World view and input

**Verified original behavior.** The reconstruction's `game/mapview.cpp:964–1063`
normalizes the staggered grid and searches three columns across twenty
rows by wrapped squared distance, including the masked height. The first
tie wins. `game/desktop.cpp:622–631,866–875` routes arrow scrolling.
`game/minimap.cpp:381–429` places the view sprite by center node and
refreshes four rows per step. See [Landkarte](M013_GOLD_MINIMAP.md) for
independent per-axis projection and the window's own size control. The
installed German `DATA/TXT2/KEYS.GER` reserves Z for a window and plus/minus
for Post. The native document viewer consumes page keys first.

**Intentional engineering deviation.** [Camera zoom](M015_6_CAMERA_ZOOM.md)
is a host feature. No DOS claim is made for cursor anchoring, the six
magnifications or the variable outline. The 100% pixel control is the
M015.5 native client. No new DOS captures were needed for this comparison.

**Verified original behavior.** The drawing stages relevant to the
[profile](M015_6_RENDERING_PROFILE.md) are `game/mapview.cpp` at
`DrawTile` (350), `DrawObjects` (1266) and `DrawOverlay` (1624–1652).
The native filter preserves the projected traversal and overlay order.
The terrain history and sparse candidate checks are independent engineering
choices. [Widelands](M015_6_WIDELANDS_COMPARISON.md) supplies secondary
evidence for the cost of field traversal and resource reuse only.

**Verified original behavior.** `game/mapdraw.cpp:560–596` computes the
height of the visible part separately for a building and its shadow.
Zero rows draw nothing. The hull in `game/mapview.cpp:1146–1152` also
grows from the bottom. Both pass a source row range to `DrawPart`
(`game/bob.cpp:236`). The native reduction therefore excludes hidden
rows before choosing a palette index at the construction boundary.

## M016.1 · Computer players and treaty boundaries

**Verified original behavior.** The [Gold audit](M016_1_GOLD_AI.md)
follows scheduled master work from the blackboard through plans, site
and network searches, garrison orders and consequences. The installed
profiles and mission rows are separate file evidence. In particular
`game/setupmenu.cpp` allies active World computers. Roman commands in
`game/missions.cpp` set individual directed cells. Reflecting a single
command would change protection in the early campaign.

**Verified original behavior.** `attack_master.cpp:125,201` filters
conventional candidates. The shared dispatch path at
`garrison.cpp:567` can still call `Unally` in `settings.cpp:166–174`.
Automatic artillery has a different target rule. No diplomacy write
was found in impact or land recalculation. The [native policy](DEVIATIONS.md#m0161--permanent-computer-alliances)
preserves friendly fire but excludes autonomous secession. No new DOS
runtime comparison underwrites these static findings.

## M017.1 · Color and placement at the Roman camp

**Verified original behavior (static evidence).** See the texture, DAC,
shape and shadow records above. `game/groundtab.cpp:36–50`,
`game/mapview.cpp:549–777` and `asm/s2asm_obj03.asm:686–752,847–881`
distinguish material lookup, edge stamping and fixed-point interpolation.
The two WLD faces use six-bit ground IDs. Their material records give
different ordered 8.8 coordinates. Flat samples select light 64.
Otherwise the texture byte is looked up first and the interpolated light
selects a row of GOU. The scanline code orders sides, steps signed
values and walks toward the left. An edge wedge can replace a sample
only where the adjacent texture strip is opaque. `game/objpics.cpp:21–74,104–135`
and `game/mapview.cpp:1104–1170` select the standing, growing or falling
picture independently from its shadow. The shadow maps the destination
through a nearest-palette table made from scaled original CMAP values.
Applying a display gamma before that search would change the index.

**Native implementation.** `assets/graphics.rs` checks the material,
edge, palette and shade records. It computes the shadow map before DAC
expansion. For display each channel retains its upper six bits and
replicates their top two bits into the bottom two. The two water ranges
rotate in a frame copy. The CPU resolves indices to RGB and OpenGL
fetches the same bytes from an unfiltered R8 texture with byte-aligned
rows and integer pixel centers. Neither path applies DOSBox display
adjustments. `render/raster.rs` uses integer barycentric weights and
normalizes at the sampled native position. DOS scanline endpoint and
increment rounding are still separate questions.

**Observed original behavior.** Revisited the private lossless raw and
rendered pair 0004 from the M015.5 disposable German DOSBox Staging
session, 640 × 480. The recorded configuration used sharp, aspect auto,
image adjustments on, brightness 45, contrast 65, gamma 0, digital
contrast 0, saturation 0 and automatic black level. This is a comparison
of existing frames, not a new synchronized DOS replay. SHA-256 values
identify the inputs without distributing them.

| Frame | SHA-256 |
| --- | --- |
| DOS raw | `d47c6830b5aa6490aee8f50f2c0b7b8d1e1dda3a002ede01db1d5d38b64cf0e1` |
| DOS rendered | `40670406b6ce1f1f02a7af933894e0d359396ea59e722b670e6cdefc9e92b889` |
| Native pre-change P6, VGA Roman gallery | `2ae547951ebfd8a28c08df76c7c17a94f2f7a8e2d0e557cf11ccb8b72d7004b4` |

For each half-open rectangle in DOS coordinates use native x − 28 and
the same y. This aligns the camp and deposit with the HQ-centered test
camera. Average 0.2126 R + 0.7152 G + 0.0722 B directly on encoded bytes
as a brightness statistic. These small regions include background.
The last two columns count samples within one code value of raw DOS
in **every** channel at the indicated horizontal offsets.

| Region (x0,y0)–(x1,y1) | Raw | Rendered | Native | 28 px | 27 px |
| --- | ---: | ---: | ---: | ---: | ---: |
| Meadow (341,43)–(469,92) | 99.5 | 86.2 | 99.1 | 48.29% | 79.89% |
| Meadow (399,258)–(507,311) | 114.8 | 101.4 | 114.7 | 42.91% | 77.90% |
| Tent (306,213)–(343,234) | 165.4 | 155.0 | 165.4 | 96.27% | 37.07% |
| Rock (535,245)–(565,282) | 114.2 | 101.1 | 114.0 | 87.66% | 40.63% |
| Shadow (552,285)–(581,294) | 101.5 | 88.2 | 101.2 | 90.42% | 42.53% |

**Inferred behavior.** Raw, rendered and native mean RGB in the tent
region are (159.2,167.6,162.3), (143.7,157.0,168.7) and
(159.4,167.5,162.4). The rendered image is darker and bluer there.
Rock red likewise goes from 112.8 raw to 97.1 rendered, against 112.7
native. The first meadow green is 116.7 raw, 102.6 rendered and 116.3
native. The observed display path explains much of the apparent shift
in these areas. No evidence here warrants a global brightness, tint,
shadow or DAC change.

**Unresolved uncertainty.** Across integer offsets 26 through 30 the two
meadow patches prefer 27 while static sprites prefer 28. This is evidence
of local horizontal sampling disagreement at native scale. It does not
identify a unique arithmetic defect. The original tick, subphase and exact
camera origin are unknown. Isolate both face orientations on flat and
sloping ground with a controlled camera, compare first and last covered
pixels and signed UV increments, then retest blends before changing Gold.
No reference digest was regenerated.

**Verified original behavior for replacement roles.** The editor path
in `game/terrain.cpp:1372–1373` creates two granite families with sizes
one through six. The picture and shadow selectors in
`game/objpics.cpp:71–72,132–133` use the same size within each family.
The installed Roman I start contains both families and includes full
deposits. Native quarry work in `logistics/fields.rs` removes the object
when its last unit leaves. A six-cell independent strip therefore maps
remaining amounts 1…6 to cells 0…5. Empty and invalid amounts have no
override. This interpretation touches neither the installed lookup nor
the stone yield.

### M017.1b · State selection versus artwork density

**Verified original behavior.** Rechecked `game/objpics.cpp:21,46–59`
and `game/mapview.cpp:1104–1170` alongside the original shadow
selection. The falling bit takes precedence over standing animation.
A standing mature tree uses the object phase plus animation phase modulo
eight. An optional low-memory shortcut pairs adjacent standing poses.
Younger stages select three different growth records. Ground records
0, 4, 7, 8–10, 14 and 15 in `game/groundtab.cpp:36–51` identify the
visual bindings in the Greenland study. The apparent similarity of the
two dry textures does not make their terrain rules interchangeable.

**Verified native behavior.** The object adapter uses the same stage
bits. The existing chop program validator expects four falling events.
`logistics/forestry.rs` applies them before replacing a tree by the
stump and producing cargo. Neither PNG dimensions nor pose count is an
input to that sequence. The native animation sample is the low three
bits of the current simulation tick.

**Intentional engineering deviation.** The optional adapter adds a
wrapped-node variant and phase offset for independent foliage. It uses
different palettes, opacity, projected sampling and material weights.
The [image study](M017_1_VERIFICATION.md#m0171b--full-color-follow-up)
isolates losses in the prototype and the subsequent renderer changes.
There is no new matched DOS raster claim or change to Gold mechanics.

### M017.1b · Greenland material identity

**Verified original behavior.** The three sets in
`game/groundtab.cpp:35–60` expose separate records for the four meadow
surfaces. In all three, 0x08, 0x09, 0x0A and 0x0F have meadow semantics
and select texture records 6, 7, 8 and 15 respectively. The two dry
surfaces, 0x04 and 0x07, share record 14 but have distinct categories.
The source describes 0x07 as unnamed. “Sand” and the German meadow
names in the artist guide are descriptive pack names. Neither the edge
category nor the installed texture record uniquely identifies a surface.

**Observed installed data.** The German Roman I map has 83 flower
triangles across both planes. At (30,37) the lower face has raw ID 15
and the right face 9. At (32,36) the opposite arrangement occurs. At
(32,35) both faces are flowers. These patches coincide with the flowers
in the fixed native Gold view. No new DOS capture is claimed for this
check. See the [map census](M017_1_VERIFICATION.md#greenland-material-audit).

**Intentional engineering deviation.** Use separate Greenland resource
keys for those faces, with full-color art over an optional grass base.
Keep the installed lookup of each plane on the other two sets. The
flowers are terrain detail, independent of plantable trees, decoration
words and resource deposits.

## M017.2 · Greenland face identity and installed pictures

**Verified original behavior.** The material and edge tables in
`game/groundtab.cpp`, the face selectors in `include/map.hpp` and the
terrain queries in `game/sites.cpp` distinguish 23 raw IDs after
masking the high bits. A walkable mountain meadow shares a gameplay
class with a walkable water surface. Their pictures differ. Conversely,
desert and unnamed 07 share one UV record. A replacement must key on
the actual face before either lookup loses information.

**Observed installed data.** The [two-plane census and texture
audit](M017_2_GREENLAND.md#terrain-audit) found 19 IDs in 35 German
Greenland maps with ordinary headers. Native fields for the four absent
IDs, 11 and 14–16 hex, sample pink in the installed Greenland page.
The three latter entries have a lava classification.

**Verified original behavior.** The `CMD_GLOBAL_SET_HQ_BOBS` handler
in `game/missions.cpp` sets the headquarters picture, shadow and door.
The installed `MIS_0000.RTX` selects mission sheet 0 and slots 6 and
7 for the Roman I tent and shadow, with no door. The coverage catalog
therefore groups these two pictures with Buildings while retaining
their mission source and slot identities.

**Unresolved uncertainty.** The grouping of 11 with hostile terrain in
`game/terrain.cpp` does not identify a surface. Its provisional artwork
is marked in both diagnostics. We have no direct DOS observation of
those fields. Neither the new images nor any visual classification
feeds the six-face terrain queries.

## M017.3 · Where a shore is drawn

**Verified original behavior.** In the German reconstruction,
`game/mapview.cpp` uses `MAPPOS::DrawTile` to project staggered
vertices with their height, expand the two faces for coverage and
apply the sight-dependent light. `BlendTexture` selects a neighbouring
material or suppresses its wedge according to ground kinds and set.
`NearestNode` operates on the projected grid. The harbour test in
`game/sites.cpp` reads the lower-plane marker defined in
`include/map.hpp`. These paths provide no continuous beach contour.

**Observed installed data.** The German MISS200 and MISS203 maps use
the same Greenland adapter. An incident-face census at the lower
and right selectors found 17 Roman IV nodes with four wet/dry
crossings. Roman I had only two-way turns on the coast. See the
[material audit](M017_2_GREENLAND.md) for the different movement
semantics of 05, 06 and 13 hex.

**Intentional presentation difference.** The [Cozy curve](M017_3_SHORELINE.md)
uses those three selectors as a water appearance mask. Distance from
the curve is an artistic depth cue. It has no interpretation as a
sailing, fishing or walking classification.

## M017.3 · Greenland lava

**Verified original behavior.** The reconstruction distinguishes
four texture selectors of kind 11 in `game/groundtab.cpp`. In
`game/mapview.cpp`, `MAPPOS::DrawTile` masks the two terrain planes
and projects the heights and sight fringe. `BlendTexture` tests the
two kinds and texture set. `game/display.cpp` constructs a cycle for
indices 248–251. `DISPLAY::Cycle` steps both that range and 240–247
when the elapsed timer count exceeds eight. `game/sites.cpp` tests
the lava bit independently of display. The Rust palette retains its
two rotations. No timing change was made to the Gold path.

**Installed file evidence.** The [Greenland inventory](M017_2_GREENLAND.md)
and a second count of the low six bits on both planes locate the 158
lava faces on four maps. None uses the extra three volcanic selectors.
The [new review](M017_3_LAVA.md) distinguishes those artist choices
from the installed texture and its color cycle. No DOS comparison of
the new motion is claimed.

**Verified original geometry.** `game/mapview.cpp:505–562` in
`MAPPOS::DrawTile` masks the four heights and offsets the two lower
corners by row parity. Each unit of elevation raises the projected
vertex. The Rust renderer samples A, SE, SW on the lower face and A,
E, SE on the right face. Its native steps are 56 across, 28 per row
and five up per height unit.

**Installed file evidence.** Around (73,72) on Abenteuerland
(`MAPS4/KARTE12.WLD`), the masked height at (72,72) is 9. The
neighbouring heights at (72,71), (73,72) and (72,73) are 10, 13
and 12. These give opposing slopes within a single visible pool.
The [Cozy current](M017_3_DOWNHILL.md) is an intentional rendering
deviation. The verified Gold palette cycle supplies no flow vectors.

## M017.4 · Greenland vegetation

**Verified original behavior.** The installed German S2EDIT.EXE tree tool
records begin at file offset 0xe35a4. Compare the nine-byte entries with
`game/terrain.cpp` toolTrees and the placement handler around 1355–1359.
The fourth and fifth entries bind io308 to kind 3 and io302 to kind 4.
**Observed original behavior.** On a disposable German copy in DOSBox
Staging 0.83.0 the fourth icon in the top row and the first in the second
row both selected “Palme”. EDITIO and MAP_0_Z have corresponding distinct
profiles. Neither label establishes a botanical species.

**Verified original behavior.** `game/owner.cpp` SetTree, FellTree, SetField
and Harvest, `game/objpics.cpp` ObjPic and ObjShadow and the two
`game/mapview.cpp` DrawObjects paths distinguish static decoration,
standing phase, stage, fall bit and fading picture. Compare S2.EXE
0x1cc26c and 0x1cc4cc with `game/gametabs.cpp` treeKinds and
`game/owner.cpp` decors. Cross-check `game/aimer.cpp` around 315–324 and
425 against `assets/scripts.rs`, `logistics/fields.rs` and
`logistics/forestry.rs`. The [inventory](M017_4_VEGETATION.md) separates
file evidence and presentation choices. Placement, permitted work,
random draws and native save words remain untouched.

## M017.4b · Surface granite

**Verified original behavior.** In the German reconstruction,
`include/map.hpp` defines the stone class, two kind bits and three
amount bits. The editor in `game/terrain.cpp` around 1372 calls
SetStone with kind 0 or 1 and amount 1–6. See `game/owner.cpp`
SetStone, StoneAt and TakeStone (S2 0x3dc68, 0x3dc84 and 0x3dcb0).
A non-final cut preserves the kind. The final cut writes zero.
`game/buildings.cpp` SeekStone and the quarry dispatch lead to
`game/aimer.cpp` FIGURES::FinishWork, where a stonemason removes
one unit, becomes a stone carrier and accounts for one stone.
SeekGranite is a separate underground resource path.

**Verified file evidence.** ObjPic and ObjShadow in `game/objpics.cpp`
(S2 0x94cc4 and 0x9507c) and `include/shapes.hpp` address the
picture at 515 plus six times the kind plus the remaining amount,
and the shadow 100 slots later. Isolating CC01–06 and CD01–06
in the native renderer with German MAP_0_Z.LST shows one high
peak at slot 521, twin peaks at 527 and lower formations at all
ten preceding amounts. The labels describe these silhouettes.
The former schema-1 name `granite.spire` selected CD only.

**Observed original behavior.** A disposable German S2EDIT session
under DOSBox Staging 0.83.0 offered “Granit” in “Landschaft”.
Painting it produced mixed low formations and peaked outcrops.
This checks placement and appearance. The [recorded extraction
sequences](M017_4B_GRANITE.md) use the Rust replay and renderer.

## M017.4b.1 · Kiesel, Steine and Gerippe

**Verified original behavior.** The German labels in
`DATA/TXT3/ONGAME.GER` match the object picker in
`editor/toolwins.cpp`. Compare `game/terrain.cpp:127–184,1071–1105,1368–1376`
with S2EDIT.EXE file offsets 0xe36d0 (object brushes) and 0xe37c0
(scatter sets). Brush 0 places granite. The next eight brushes use
one of nine eligible low bytes. In Greenland, Steine picks 2–4,
Kiesel 37–39 and Gerippe 7–8. Desert scatter additionally includes
11. Neither 35 nor 36 is a named brush choice. Both occur in installed
Greenland maps, including MISS202. The [identity audit](M017_4B_1_SCENERY.md)
uses descriptive names for those two pictures.

**Verified file evidence.** The class mask and low byte in
`include/map.hpp:260–286`, the decoration records in
`game/owner.cpp:47–104` and German S2.EXE at file offset 0x1cc4cc
agree with the native `Graphics::decoration` adapter. For these eleven
words, `game/objpics.cpp:63–71,124–131` selects map slots relative to
500. Picture 507 measures 73 × 21, picture 508 measures 30 × 15.
Record 35 names shadow 651 but MAP_0_Z.LST leaves that slot empty.
The static draw path projects the vertex and uses separate hotspots for
shadow and image. Only kind 11 blocks among these eleven. Kinds 4, 7,
8 and 11 are removable. See `game/sites.cpp:259` and
`game/owner.cpp:130–136`. The presentation catalogue owns neither flag.

**Observed original behavior.** On a disposable German installation,
DOSBox Staging 0.83.0 showed separate Steine, Kiesel and Gerippe
brushes in Landschaft. Painting each on a new Greenland map gave
distinct stone and pebble clusters and both sizes of skeleton.
The brush labels alone cannot distinguish the individual numeric IDs.

**Verified original behavior.** `game/shots.cpp:49–90` resolves a
building first, otherwise placing decoration 3 at an empty landing.
The impact state is separate. Compare `Campaign::siege_impact` and
`world::SMALL_STONES`. Soldier bones in `game/army.cpp:659` and
`game/owner.cpp:380–381,1668–1671` use fading pictures 47 and 48.
Hunted animals carry a figure flag in `game/animals.cpp:113–115` and
`game/mapdraw.cpp:884`. Neither case selects static kind 7 or 8.
Mission ribs (C821) and the skull heap (C832) have their own lists.

## M017.4b.2 · Animal namespaces and mission art

**Verified original behavior.** The one-based WLD trailer in
`game/gamefile.cpp:147–181` and direct figure numbers in
`game/missions.cpp:272–282` take different paths. Zero in an RTX order
creates a polar bear. In `asm/s2asm_obj04.asm:369–442` both GetFigure
and PutFigure wrap signed x and y before indexing the figure layers.
This resolves the off-map animal question in GREEN and SASIA.
`game/animals.cpp:121–258` checks for any snow at
the destination before ordinary step, road and occupancy decisions.
`game/mapdraw.cpp:841–910` projects the signed elevation change and
uses the current facing for both sprite and shadow.

**Verified original behavior.** The decoration table distinguishes the
shared sheet from mission art. Actual mission drawing uses one loaded
list. See `game/objpics.cpp:63–71,124–131`, `game/gamectl.cpp:627–641`
and `game/setupmenu.cpp:652,693–700`. Therefore the earlier nominal
archive counts overstate visible placements in World and free play.
The [campaign audit](M017_4B_2_CAMPAIGN.md) distinguishes bindings,
script changes, observed DOS presentation and unassigned pictures.

## M017.6 · Launcher boundary

**Verified original behavior.** In the reconstructed tree,
`game/runmenu.cpp:37–78` selects the title, mission end or main page
on a 640 × 480 menu display. `game/setupmenu.cpp:750–815` handles
dialog precedence and Escape. `MENU::Build` at lines 832–900 puts
the two campaigns and resume directly on the nine-entry main page.
The German installation contains the separate SETUP997, 010, 013,
015 and 990 pictures under `GFX/PICS`. The native fixed-coordinate
launcher and DOS region checks remain the Gold reference.

**Intentional engineering deviation.** The opt-in [Cozy shell](M017_6_COZY_MENU.md)
uses the supplied prototype's navigation, language default and illustrated
bay. The retained setup pages use their existing native controls. Cozy's
wind, shadow projection and reconstructed scenery are art decisions.
No DOS behavior is inferred from them. The verification compares a
native baseline and existing reference regions, with no new DOS capture.

## M017.7 · Campaigns, map selection and save loading

**Verified original behavior.** Reviewed the reconstructed German
`game/setupmenu.cpp` command dispatch (400–577), StartWorld,
StartUnlimited and StartCampaign (644–749), human promotion and roster
order (1375–1421), DrawWorld and MaskAt (1815–1845), and
`game/gamefile.cpp` LoadHeader (707 onward). The World picker maps
pixels to mission numbers. A change of region does not start play.
Free Play accepts a map header and resolves the human before launch.
The twelve leaders determine nation and computer parameters. See
[the roster and alliance audit](M013_FREE_PLAY.md) and
[the save UI trace](GOLD_SAVE_INTERFACE.md).

**Observed file evidence.** The installed German directories contain
ten Roman maps, nine World maps and thirty Free Play WLDs. The shifted
AKARTE08 still fails the plain WORLD reader. The English installation
has separate chapter and map captions. This review used the existing
source reconstruction and retail files read-only. No new DOS capture
or second-engine behavior is claimed.

**Intentional engineering deviation.** [M017.7](M017_7_COZY_BROWSERS.md)
only changes the opt-in launch flow and optional host presentation
metadata. The prototype's sample nations, team numbers, map positions,
campaign history and settlements supply no gameplay evidence.

## M017.5a · In-game panel and pointer

**Verified original behavior.** In the reconstruction, game/desktop.cpp
337–354 insets GAMEWIN by 12 and lays out four 37 × 34 controls from
(center − 74, height − 36). Lines 916–938 dispatch Map, Menu, Build Aid
and Post. Lines 1037–1055 select the fresh icon when Post is hidden
and send the total message count to the button. In game/postwin.cpp
628–644 the count is drawn only when positive. In game/desk.cpp
322–352 the mask, windows and separate ornaments have ordered passes.
Lines 464–489 and 585–620 keep distinct hands for pressed, wait, road
and scroll input. The installed German RESOURCE and IO archives supply
the native Gold bindings. These are source and file checks. No new
DOSBox observation is claimed.

**Intentional engineering deviation.** The opt-in [Sakura HUD](M017_5A_SAKURA_HUD.md)
retains the Rust desktop's four targets, press/release rules, road
markers and post acknowledgement. The old statue exclusion rectangles
do not describe the new silhouettes. Cozy uses the filtered frame for
terrain hits and displays the native host's pacing factor and pause.

## M017.5b · In-game windows and captured gestures

**Verified original behavior.** Paths below refer to the reconstructed
German game. The installed `DATA/RESOURCE.IDX` lists all six hands and
the three title states. `DATA/IO/IO.IDX` lists the button textures,
frames and separate icons 088, 089 and 156.

* `game/desk.cpp:464–489,537–620` loads separate normal and pressed
  hands and centers the scroll, road, pressed road and wait images.
  Wait takes precedence. With the pointer locked, right motion leaves
  its position fixed in `game/mouse.cpp:492–539`. The game view takes
  the motion deltas until release in `game/gamewin.cpp:246–267,388–392`.
  `MOUSECUR::Paint` in `game/mouse.cpp:750–755` draws the hand separately.
* `game/winbase.cpp:1056–1129` raises the hit window and routes input
  to the focus owner and pointer. In `game/controls.cpp` (157–188,
  203–262, 577–634, 755–780) a button clips and centers its icon, tracks a held
  press across exit and re-entry and activates on release inside when
  enabled. Right-down closes an ordinary window unless a child handles it.
  `game/frame.cpp:42–87,118–135,179–212,311–364` separates the backdrop,
  upper-left close and upper-right fold controls from the draggable
  title. Folding saves the height and reduces it to 32 pixels.
* `game/gamemenu.cpp:131–162,177–180,195–234` confirms the three,
  four and three icon rows, live tip and 166 × 32 options control.
  `game/actwin.cpp:662–740,752–768,995–999` uses the ordinary frame
  with a different backdrop, rebuilding the available pages, body
  and tip at the selected location.
* `game/postwin.cpp:69–116,164–203,340–397` keeps Mission conditional
  on campaign mode. Delete at (213, 240) and Go To at (189, 240) use
  the same 24 × 24 button style. Save reminders have no coordinates
  and offer Save in the latter slot (`game/mailbox.cpp:214–251`).
  Other unlocated letters leave it empty. `MSGPANEL::Draw` at
  `game/postwin.cpp:450–593` draws the message, illustration, queue
  position and time from the current letter.

**Native finding and intentional engineering deviation.** At `ae5393b`,
`src/render/interface/sakura.rs` generated a second glove by applying the
toolbar's navy press tint (105/255) to the filtered ivory image. Both
states used the same fingertip and premultiplied composition after the
window layer. Only the pressed copy darkened. `draw_ui` sent right-down
to the installed `handc` even outside map capture. Cozy now shares one
glove, puts left-press feedback on controls and reserves the flower for
captured map scrolling. These are native presentation choices. The
source and file checks above establish no new DOSBox observation.

**Verified original behavior.** The Watch window uses a game view
for its backdrop (`game/gamewin.cpp:710–755`). Its terrain comes from
the current landscape. The native renderer can display that view
using only palette indices, even when the frame uses RGBA artwork.

**Observed native behavior.** In review, the Roman V Watch window
attempted to copy a missing RGBA layer from its indexed view. The
destination already clears the shell behind the map. Only copy a
second layer when the view supplies one. At 1920 × 1080 with a 125%
UI, rounding a captured (913, 391) through the logical window grid
also returned (912, 392). The Sakura drag now retains its exact output
coordinate for release. Ordinary window targets still follow the grid.

## M017.5c · Stock order and building illustrations

**Verified original behavior.** In the German reconstruction,
`game/bldwin.cpp:499–522,663–691,808–975` ties the hovered cell, policy
and picture to the installed job order. Stop uses picture 204 above
the center and Export uses 203 below. Both can apply. The reserve list
and stationed soldiers have separate rank orders. The breeder uses the
donkey picture directly at lines 895–905. The generic output field
alone would select water in the installed German data.
`game/statswin.cpp:1011–1136` shows totals in the shared stock grid.

**Verified file evidence.** Reading the German executable's order at
file offset `0x1cb498` puts the breeder at zero-based position 11,
shipwright at 21, geologist at 22 and donkey at 24. Ranks occupy 25–29.
The last row contains only the three senior ranks. The renderer uses
the existing loader for this mapping.

**Verified original behavior.** `game/postwin.cpp:450–546` combines
the national picture and its adjacent shadow at a common anchor
35 pixels above the bottom. Text starts at 25 and the optional
building name at 45. The building window also uses fixed anchors.
`game/mouse.cpp:651–835` handles pointer drawing and restoration.

**Intentional engineering deviation.** [Cozy](M017_5C_COZY_INVENTORY.md)
measures the visible building within the free area, confines policy
marks to their cell and shares the HUD pointer with the launcher.
The comparisons are native. No new DOSBox observation is claimed.

## M017.5c.1 · Window actions and pictures

**Verified original behavior.** The reconstructed German Gold handlers
below separate the pictures from commands. The native interface reads
the installed page and tool definitions from `S2.EXE` at file offsets
`0x1cd98b` and `0x1cdae1`. The [window checks](M017_5C_1_WINDOW_ICONS.md)
use the same installation as M017.5c.

| Source in `game/` | Evidence used for presentation |
| --- | --- |
| `gamemenu.cpp` · `OPTWIN::Open`, `Update`, `Command` and `QUITWIN::Open` | Keys and ReadMe share a picture but issue distinct commands. Effects and music update independently. Quit has its own save action. |
| `textwin.cpp` · `TEXTWIN::Setup`, `Command` | Each arrow pair shares a direction. The outer buttons scroll twelve lines, the inner buttons two. |
| `priowin.cpp` · `DISTRIBWIN::Fill`, `TOOLWIN::Open`, `MILITARYWIN::Open` and their command handlers | The distribution caption starts ten pixels above its gauge in a 16-pixel field. Step direction belongs to the button. Tools follow the ware sequence and the last three garrison rows run from interior to frontier. |
| `priowin.cpp` · `TRANSPORTWIN::Open`, `Select`, `Update` and `statswin.cpp` · `WAREGRAPHWIN`, `PLAYERGRAPHWIN`, `STOCKWIN` | Transport reads the group at each rank after changes. Merchandise uses the fixed group key. Metric, series, period and inventory page selections are separate. |
| `bldwin.cpp` · `BLDWIN::Setup`, `Command`, `Page` | Store policy mode, the page-wide switch and individual stock marks are distinct. Reserve pages disable policy buttons. Preparing an expedition disables its action. |

**Observed native behavior.** The M017.5c distribution caption met
the gauge border. The same small face lifted four logical pixels clears
it in both languages. This is a Cozy adjustment. No new DOSBox comparison
was made for the artwork.

## Campaign CPU barriers · 28 December 2026

**Verified original behavior.** Paths below refer to the reconstructed
German sources. The installed German Gold executable has SHA-256
`9af818e837b1b34db72fe2e055e54f111a5258465d347915835488ad73051392`.
Executable locations here are file offsets.

* `game/setupmenu.cpp:668,697,726–733` clears the records on a new start.
  Campaign settings load before the map commands in
  `game/main.cpp:300–306`. `game/missions.cpp:166–200,591–606`,
  `game/script.cpp:354–378` and `include/cntrl.hpp:19,86–90,121`
  establish the order, width and vacancy test. Each declaration writes
  unsigned 16-bit radius, column and row into the first of ten slots
  with radius zero. A zero leaves that slot reusable. Excess commands
  have no effect. Compare `S2.EXE` at `0xa8706–0xa873c`.
  The records are global. They have no owner, alliance mask, event
  switch or expiry. `game/gamefile.cpp:670–686` saves and loads them as
  part of the control block.
* `game/mapquery.cpp:292–304` tests the union of active records.
  `game/cursor.cpp:68–85,473–489` normalizes the candidate once.
  `CURSOR::Distance` at lines 263–274 subtracts the stored coordinates
  directly, squares the absolute integer deltas and returns the square
  root as an unsigned short. Rows and columns have equal weight.
  Stagger, height, projection and shorter paths across either seam
  play no part. The executable squares 32-bit deltas at `0xa6070`,
  takes the square root at `0x118a03` and truncates toward zero
  (rounding control at `0x118a0c`, rounding at `0x118a1d`).
  `InBarrier` at `0xed31c` skips inactive records and continues on
  unsigned greater **or equal** at `0xed368`. For valid map inputs this
  gives exactly `dx² + dy² < radius²`. A point at (6,8) relative to a
  radius-ten center is permitted. A point at (7,7) is inside.
* The sole call found is `HOUSE_GROUND_REQUEST_NOTE::CanBuild` in
  `game/houseground.cpp:52–70,233–255`. It checks an AI building node
  after ownership and military proximity, before testing the southeast
  flag. Group 3 gates the call at `0xeece9` and `0xeed11`.
  `game/gametabs.cpp:265–276` and the installed building records
  at `0x1cb60c` identify types 25–28, Barracks, Guardhouse, Watchtower
  and Fortress. There is no corresponding veto for civilian sites,
  lookouts, catapults, human orders, roads, movement, supply or combat.
  Scripted houses go directly through `game/missions.cpp:213–220`.
  See also the ordinary construction path at `game/trans.cpp:702–746`.

**Observed original behavior.** DOSBox Staging 0.83.0 ran a disposable
German installation. New Roman X and VI starts and a fresh-process
reload and resave of X produced 578-byte control files. Reading ten
little-endian triples at byte `0xad` matched both X declarations before
and after reload and exactly the first ten of eleven in VI.

**Unresolved uncertainty.** The DOS saves verify activation and lifetime.
Individual AI rejections at boundary nodes were established from source
and executable inspection. No live DOS trace of those decisions or
claim about overflow in malformed third-party scripts is intended.
See the [native comparison](CAMPAIGN_BARRIERS.md) and
[RttR differences](RTTR_COMPARISON.md#campaign-cpu-barriers).

## M017.5d · Construction and roads

**Verified original behavior.** The reconstructed German Gold
`game/mapview.cpp` uses four packed road fields in the tile pass
(lines 780–900). Forward E, SE and SW edges use the endpoint positions.
The node has a separate patch. Surface 3 is flat lit and the mountain
override selects 11. `MAPPOS::DrawObjects` at 1358–1386 selects sites
by owner, build size and harbor status before labels and figures.
`MAPVIEW::DrawOverlay` at 1690–1795 uses the signed difference of
masked heights, an undo marker and the midpoint plus endpoint mark
for a terminating step. The hover family places Mine before Small.

**Verified original behavior.** `game/actwin.cpp` at 610–660, 842–925
and 1045–1082 distinguishes action pages, flag kinds, road orders and
cancellation. `game/cursorpanel.cpp` at 77–166 resolves steps, distant
targets and flag placement. `POINTER::Create` and `POINTER::Event` in
`game/desk.cpp` at 464–479 and 537–620 distinguish wait, normal,
pressed, road and captured scrolling states. The [Cozy review](M017_5D_ROADS_AND_HELPERS.md)
records the separate supplied anchors and RGBA presentation.
These are source findings. No new DOS pixel comparison was made.

## M017.5d.1 · Production switch

**Verified original behavior.** In `game/bldwin.cpp:357–446`, the workshop
branch places a 32 × 32 control at (90, 147) or (144, 147) after the
campaign shipyard selector. It checks readiness and the first product
slot, with a forester exception. The stopped flag selects IO 179 when
set and IO 178 when clear. The gauge reads productivity separately.
`include/gametext.hpp:253` assigns tip 545. The command handler at
`game/bldwin.cpp:596–621` flips the flag and updates the picture.
The shipyard mode has its own command and IO 200/201. Military buildings
use IO 300/301 for coins. Store actions are separate controls.

`game/controls.cpp:203–303,566–615` covers hover, capture, release,
tip clearing and the centered icon draw. The one-pixel press translation
of [Cozy pictures](M017_5D_1_PRODUCTION.md) belongs to the native skin.

**Observed original behavior.** German Gold 1.51 under DOSBox Staging
0.83.0, using a disposable Roman II copy, showed gears in the Schmiede
at 0%. Clicking the control replaced them with a large red cross. A
second click restored the gears. The gauge stayed at 0% throughout.
This observation covers the state convention. The pixel comparisons
use the native Gold renderer before and after the change.

## M017.5d.2 and M017.5e · Building controls and type

**Verified original behavior.** The ready-building branch in
`game/bldwin.cpp:408–450` places the 48 × 32 campaign shipyard selector
before the production button. IO 200 represents ships and 201 boats.
A military post uses a single 32 × 32 switch. Its enabled and disabled
pictures are full IO 301 and 300 respectively. The handler at
`game/bldwin.cpp:596–621` changes the order independently and switches
military delivery without consulting the visible coin count. The native
[shipyard implementation](M013_SHIPYARD.md) and existing ware handling
remain authoritative for the result of those commands.

The [label audit](#building-names-status-and-depot-policies) traces
`game/desktop.cpp:646–652`, `game/mapview.cpp:1203–1239` and
`game/mapdraw.cpp:1203–1210`. A status row keeps its position when
names are off. Unstaffed and stopped workshops precede the percentage.
The three productivity bands begin at 0, 15 and 50 percent. The
[Nunito sizes and colours](M017_5D_2_E_CONTROLS_AND_TYPE.md) belong
to Cozy. This pass compares native Gold with the preceding native build.

**Verified original behavior.** `game/actwin.cpp:751–767` allocates a
14-pixel tip line 31 pixels above the bottom of the Activity window.
`game/desktop.cpp:1139–1146` broadcasts the hovered text to registered
lines. `game/controls.cpp:985–1011` selects the font and positions the
line using its height. `game/font.cpp:115–149` draws each glyph at the
supplied origin. The letters in a caption do not set its vertical origin.
The [Cozy comparison](M017_5E_BASELINES.md) uses native frames.

## M016.2 · Construction and surface stone · 29 December 2026

**Verified original behavior.** Building on the [M016.1 Gold trace](M016_1_GOLD_AI.md),
`game/plan_master.cpp:163–193` uses regional stone and checks nearby
quarries. `game/houseground.cpp:52–116,145–153` distinguishes military
restrictions from ordinary ground suitability and rechecks the order.
`game/buildings.cpp:137,1849–1876,2008–2054` ties the quarry to a
same-continent search out to ring eight with at most two matches.
An unsuccessful search can exhaust the building. Ground suitability
alone says nothing about actual output.

**Installed file evidence.** The German Roman X script and map match
the [barrier investigation](CAMPAIGN_BARRIERS.md#roman-x--das-letzte-tor).
The three directed alliance commands and two military exclusions remain
separate. The authored fortress at the southern center predates AI work.

**Intentional engineering deviation.** The [native study](M016_2_VERIFICATION.md)
tests visible yield and walks before placing the building. It uses no
underground lookup or foreign HQ objective. Its scores are independent
engineering choices. The [secondary comparisons](M016_1_AI_COMPARISON.md)
remain architectural context. No new DOS runtime observation or
claim of matching historical placement decisions is made.

## M016.3 · Land transport · 29 December 2026

**Verified original behavior.** The [Gold investigation](M016_1_GOLD_AI.md)
and [handler recheck](M016_3_VERIFICATION.md#reference-checks) distinguish
store access in `transnet.cpp`, detour proposals in `trans_net_master.cpp`
and intermediate flag attempts in `flagconnect.cpp`. Building a road
and promoting it by use remain transport mechanics. **Observed native
behavior.** Six stalled M016.2 economies had lost all dispatch points.
A seventh retained inventory but had a cut network. The new planner
compares viable connections and actual queues within those mechanics.

### M016.3 follow-up · Settlement grid · 31 December 2026

**Verified original behavior.** In the reconstructed German game,
`sites.cpp:317–412` checks flag separation, a southeast entrance,
mountain ground and the west, northwest and northeast footprint for a
large house. `trans.cpp:702–737` steps southeast from the foundation.
`trans.cpp:338–409,875–893` orders a helper for a land link and treats
donkey promotion separately. The spacing check in `flagconnect.cpp:57–123`
depends on permission to put down a flag. The store-distance evaluation
in `transnet.cpp:168–261` and detours in `trans_net_master.cpp:94–229`
do not establish a fixed settlement lattice.

**Intentional engineering deviation.** The [mandatory rhombus layout](M016_3_GRID.md)
comes from the player's supplied layout. No claim of a corresponding
German AI policy or DOS observation. The reference image supplies no
art, resource information or map coordinates to the engine.

## M016.4 · Production and capacity · 29 December 2026

**Verified original behavior.** Rechecked the [Gold audit](M016_1_GOLD_AI.md).
The tool and food branches in `game/buildplan.cpp:221–310` post requests
for dependent trades. `game/priority.cpp:367–409` compares the need for
tools with existing workers and stock. `game/trans.cpp:1168–1172` calls
the adjustment periodically for computer players. A posted request or
count of buildings does not establish delivered production.

**Observed native behavior.** In the [matched fixtures](M016_4_VERIFICATION.md#matched-shortages)
a functioning well kept the M016.3 delivery count positive even while
the bakery had no baker and the iron mine had no meal. The repeated test
follows the tool into employment and bread into actual mine consumption.
The decision to scale a busy supplier is an engineering choice.

**Tool supply follow-up, 31 December 2026.** The zero-deficit return in
`game/priority.cpp:400–409` leaves the previous selection in place.
The [native controls](M016_4_TOOLS.md) distinguish selection from
input orders. On the baseline a stopped selection consumed no iron
but an open shop still took six bars out of circulation. A shipment
from the metalworker to a depot retains the building-delivery bit.
The previous AI missed it while checking for outstanding tools.

**Verified original behavior.** The iron group in
`game/priority.cpp:86–93,338–360` addresses the armory first and the
metalworks second. Applying it sets two independent preferences.
The installed V1.51 Free Play computer profiles start at 100 and 100,
while the ordinary campaign defaults are 80 and 40. An empty recipient
still has a missing-input score at zero preference. See the
[distribution evidence](#m007-food-mines-tools-and-distribution).
The [timing of the native AI's changes](M016_4_IRON.md) is a planner
decision. There is no claim of a matched DOS strategy.
Rechecked `game/trans_net_master.cpp:146–190` against the
[network review](M016_1_GOLD_AI.md). The original can remove a
staffed exhausted mine and its flag and request another mine. Native
demolition destroys the remaining building stock and releases the
worker for ordinary return travel. The new rescue leaves roads and
the entrance flag in place.

## M016.5 · Survey and extraction · 29 December 2026

**Verified original behavior.** Rechecked the [field work evidence](M012_EXPEDITIONS.md).
In the reconstructed German sources, `game/mapaimer.cpp:352–356,376–382,418–426`
links the flag and the survey area. `game/aimer.cpp:326–397` evaluates
the chosen spot and encodes a sign. `game/owner.cpp:293–303,365–454`
ages signs. `game/buildings.cpp:2117–2242` checks food and searches
the mine's center and two rings for the matching material. A productive
batch withdraws one unit. `game/buildplan.cpp:178–261` relates different
mines to other trades.

**Intentional engineering deviation.** Gold's strategic
[map query](M016_1_GOLD_AI.md) can sum unreported deposits. The native
[computer survey](M016_5_VERIFICATION.md) uses the player's physical
geologist and remembers the sign class and date. The choice of search
area, ranking and memory duration is independent strategy. No new DOSBox
timing comparison was made.

## M016.6 · Recruitment, promotion and defense · 29 December 2026

**Verified original behavior.** Rechecked the reconstructed German handlers
against the existing [management trace](M012_MANAGEMENT.md). In
`game/trans.cpp:1190–1251` each store recruits from its own helpers,
beer and paired swords and shields. Apply the recruitment percentage to
the smallest usable count before helper growth. The native warehouse
also excludes reserved goods. The installed German 1.51 computer rows at
`0x1ce274 + 358 × profile + 188` request 100 percent recruitment and
50 percent strength preference on each of the four profiles.

`game/buildings.cpp:1283–1285` advances training by size. At a garrison
review `game/garrison.cpp:379–403,498–521` checks for more than 20,
resets the counter and, with a coin available, advances one soldier
from each occupied rank below general, highest first. A successful pass
spends exactly one coin. `game/bldwin.cpp:977–1021,1121` shows rank icons
and the southeast direction. The native posts retain the gate fighter
exception, occupied positions and original withdrawal behavior.

**Secondary-reference behavior.** RttR `ae98f3f48`, GPL-2.0-or-later,
`libs/s25main/ai/aijh/AIPlayerJH.cpp:1397–1401` uses coin switches.
Its `BuildingPlanner.cpp:329` considers competing demands for coal.
Widelands `c5ceba0488`, GPL-2.0-or-later,
`src/ai/defaultai.cc:121–131` receives training notifications.
`src/logic/map_objects/tribes/trainingsite.cc:225–252,316` separates
the requested roster from the site maximum, includes soldiers in transit
and initializes the target to the maximum. That distinction inspired
the adjustable 0–12 roster. Our four-rank promotion pass remains separate
from the number of people the building can hold. These are
engineering comparisons only. No upstream implementation, staffing model
or resource ratio was imported.

**Intentional gameplay extension.** Gold has no Academy. Its cost, class
size, automation, permission mapping and temporary national art are native
choices or supplied design requirements. The prototype's roster scheduling
provides a reference for ideal supply. All journeys, gate delays, loads
and training intervals come from the live game. No DOSBox comparison can
establish an original Academy appearance or behavior.

### Academy coin stock and stop sign

**Verified original behavior.** `game/orders.cpp:601–650` and
`game/buildings.cpp:1386–1409` count stock and orders against the same
limit. The workshop in `game/bldwin.cpp:842–887` shades the input row
and redraws delivered stock at full brightness. `DrawMapBuilding` in
`game/mapdraw.cpp:769–772` places shape 46 using the building's signed
`signX` and `signY` offsets. The German executable stores them at bytes
34–35 of each national building record. The construction branch in
`game/mapdraw.cpp:541–591` reveals the timber frame from the bottom
up to halfway, then draws the finished house over the full frame,
again from the bottom.

**Intentional engineering deviation.** The shared Academy previously
inherited four different fortress anchors. The Roman offset (+20, −39)
put the sign above the roof edge. The first gateway used (+12, −20).
On the supplied 120 × 100 map sprite, (+19, −26) relative to the
southeast threshold places the cross on the stone wall beyond the
last arch. Only the Academy raises the right half of the eight-pixel
sign by one row. The placement and six coin slots are native choices.

## M016.6 field defense · 30 December 2026

**Verified original behavior.** In the reconstructed German game,
`game/mapaimer.cpp:600–635` runs `SOLDIER::Meet` while walking.
`game/army.cpp:611–630,849–894` raises the attacker's alarm below ten
steps from the target flag. The target gets first refusal. The scan
starts northwest of the **building** and walks rings 2 through 11 in
direction order, testing the target owner's land. The attacker's
alarm stays set even when no post responds. Each soldier has its own
alarm, including a later attacker who arrives at the flag first.
The same handlers apply to every player.

`game/buildings.cpp:2902–2923` and `game/army.cpp:790–844` restrict
sources to the HQ and occupied military posts. A post needs at least
two present soldiers. The owner's second military row chooses the
strongest rank from 50 upward, otherwise the weakest. Each eligible
source tests the third row separately. `game/priowin.cpp:192–193,389–427`
allows zero in steps of 25. `game/random.cpp:76–79` includes both
endpoints, and `TakeSoldier` rejects a draw strictly above the setting.
At minimum, only a residue of zero modulo 101 succeeds. At maximum all
draws succeed. The four installed German 1.51 profiles at
`0x1ce274 + 358 × profile + 188` start with the third row at 100.
These are initial parameters. This check does not establish later
dynamic AI settings.

`game/army.cpp:937–998` bypasses the percentage at the door. Only
this defense can use the weakest held HQ reserve after free stock runs
out. `game/chaot.cpp:38–66` binds the defender to the sending player,
house and attacker. Leaving a post increases its incoming count, which
`game/garrison.cpp:342–371` includes when adjusting occupation.
`game/army.cpp:704–748,915–932,1024–1067` credits the victor, releases a
dead soldier's commitment and routes a survivor toward the home flag.
`game/mapaimer.cpp:300–322` and `game/houseaimer.cpp:71–121` handle
re-entry. See [native limits and checks](FIELD_DEFENSE.md).

## M016.7 · Eligibility and labor · 30 December 2026

**Verified original behavior.** The reconstructed German Gold handlers
distinguish a surveyed site, finding a builder, his arrival, and a
finished building.

* In `game/buildings.cpp:284–316`, uneven medium and large foundations
  except harbors start as `BLD_SITE` with a leveler request. The last
  survey in `game/aimer.cpp:442–452` calls `StartSite`. Flat foundations
  take that path immediately. Only then is `BLD_BUILDING` set.
* In `game/orders.cpp:512–545` a successful figure search can issue
  the construction bill before the builder arrives. A failed search
  does not take this path. Direct output takes a different path.
  `game/buildings.cpp:1056–1064,1375–1400` requires `BLD_HOME` at a site.
  `BuilderArrive` sets that bit and tries to build at lines 2305–2317.
* `MakeReady` at lines 1491–1531 requests the workplace figure separately.
  The workshop branch of `Prio` and `game/orders.cpp:603–651` check
  readiness, stop orders and capacity independently of worker arrival.
  Work itself checks presence (`game/buildings.cpp:803–809,1255–1263`).
  `game/trans.cpp:1104–1123` separates the 240-frame demand scan,
  16-frame order cycle and 48-frame work cycle.

**Intentional engineering deviation.** [M016.7](M016_7_VERIFICATION.md)
opens both site supply paths after leveling even if no builder is available.
The workshop rule already held in the native M014 allocator. No new DOS
runtime timing comparison was made.

**Verified original behavior.** In the same tree,
`game/buildplan.cpp:141–185` requests a mill, two cutters and a
forester if none is nearby. Surface stone and granite mining have
different plans. Some other chains can request a guardhouse or a
watchtower (`game/buildplan.cpp:211–259`). The regional military
review in `game/military_master.cpp:104–177` scores nearby completed
industry and stores, then can request a watchtower or fortress.
The choice includes chance and local plan checks.

**Observed native behavior.** At `705eb5f`, the project list never
offered either larger post. The existing site and occupation code
already supported both. A board surplus usually prevented the extra
mill and cutter proposals. The forester and quarry opening had no
corresponding expansion policy. The [new planner](M016_7_VERIFICATION.md)
makes a deterministic comparison of reachable investments. Its
thresholds and rankings are intentional engineering choices.

### M016.7 follow-up on surveying and reserves

**Verified original behavior.** In the German reconstruction,
`game/mapaimer.cpp:352–356` and `game/aimer.cpp:326–397` distinguish
the geologist's flag assignment and his search from a builder's site
work. The warehouse order path at `game/orders.cpp:512–545` does
not make the geologist a builder. `game/buildings.cpp:2926–3022`
separates wanted and held soldiers and draws the latter from inventory.
The HQ can use its reserve when attacked
(`game/army.cpp:790–844,937–998`).

**Observed native behavior.** Stage C rejected prospecting as soon
as it counted three unfinished buildings anywhere. Its nine-ring scan
also missed part of a large post's interior. The private reserve target
stopped at one regardless of the scale of occupation. The
[matched replays](M016_7_RECOVERY.md) distinguish losing an HQ from
losing the final completed building. The native attack scheduler and
the late outcomes of individual fights are separate from Gold evidence.

**Intentional engineering deviation.** Scheduling a survey during a
full construction queue, reserving room for civilian work and linking
the home reserve to an affordable post size are native planning choices.
No new DOS observation establishes these thresholds or rankings.

## M016.8 · Military supply and territorial cuts

**Verified original behavior in the reconstruction.** Rechecked
`game/owner.cpp:877–1021`. Border updates test flags, buildings and
the points along roads for foreign ownership or a boundary. The tests
are spatially distinct. A friendly building tile alone does not establish
access through its southeast flag. The precise fate in DOS of a surviving
site with a lost flag and freight in flight remains **unresolved**.

The search table in `game/buildings.cpp:144`, `SeekCoal`,
`Find` at 2008–2042 and `StartMine` at 2117–2186 use the center
and two rings. The coal test checks deposit class, kind and amount.
There is no second ownership test on the resource node. Native
`fields::extract` already has that reach. A reported seam beyond
a new boundary can inform a legal mine placement without a new
underground query.

`game/trans.cpp:1190–1251` recruits at each store before replenishing
helpers. The percentage truncates after taking the local minimum.
`game/buildings.cpp:864–871` alternates the armory outputs.
`game/garrison.cpp:346–404,498–521` accounts for reinforcements, applies
the occupation and strength preferences and charges a coin for a
successful promotion pass. The four installed German profiles are
described in the M016.6 investigation above. No new DOS run was made.

**Inferred planning behavior.** The brewery and armory requests in
`game/buildplan.cpp:178–261,320–328` and regional checks in
`game/request_master.cpp:122–136,182–186` support considering competing
industries and available stores together. They do not establish an
optimal stock target or a rule for a Military Academy. The [native
policy and matched measurements](M016_8_VERIFICATION.md) describe
intentional engineering decisions.

## M016.8a · Attack orders and directed promises

**Verified original behavior.** The reconstruction's
`game/setupmenu.cpp` (644–680, 715–740) calls `SetCasts` for World and
Roman starts. The Roman settings pass starts with empty relations.
`game/missions.cpp` (591–606) installs barriers separately from each
directed alliance. `game/settings.cpp` (136–143) resolves the cast
to its nation and AI parameters. `game/blackboard.cpp` (586–591)
binds those parameters to the board. `game/attack_master.cpp` (71–217)
checks the attacker's outgoing row for both garrisons and headquarters.
The two counters have distinct periods. HQ consideration advances one
color per period. The planner uses actual resistance and unfiltered
surroundings. See the [prior investigation](M016_1_GOLD_AI.md#territory-intelligence-and-warfare)
for the distinction between decision and execution.

`game/actwin.cpp` (1024–1029) hands a human order to the same
`game/garrison.cpp` dispatch (551–616). At line 567 it calls
`Unally` before the first soldier leaves, independently of prior
friendship. `game/settings.cpp` (166–174) clears both directions
of the pair and both links between the attacker and each remaining
outgoing ally of the victim. It does not recurse. A third party's
incoming promise to the victim alone does not qualify. There is no
such call in catapult fire or impact. A stale selection in the
original could even affect diplomacy without dispatching a soldier.
The native engine validates the entire human order first.

**Installed file evidence.** Checked the German RTX alliance and
cast directives for all ten Roman chapters, plus the leader records
in S2.EXE. II protects the home player in one direction. III–V and
VII protect home from both rivals and link those rivals reciprocally.
VI has no such links. VIII and X link both rivals but only 2 and
1 respectively protect home. IX links the rivals alone. Thus a human
attack on the already hostile rival in VIII or X can release the
other rival. No global hostility flag is involved. CPU placement
barriers remain separate.

**Verified original behavior.** `game/garrison.cpp` (441–493) applies
the same-continent, distance, resident and percentage limits.
`game/gametabs.cpp` assigns a bow to both scout and hunter and a
scout to the lookout. `game/orders.cpp` (548–554) handles specialist
requests. `game/mapaimer.cpp` (376–382) sends the scout to another
unseen spot or home. `game/buildings.cpp` (1832–1843) searches
through the owning player's view. The [four-pennant limit](M013_RECONNAISSANCE.md)
is observable. Using that limit to estimate opposition, choosing
a frontier survey and valuing exposed roads are native policy choices.
No direct DOS observation of the diplomacy transition was made.

## M016.8b · Comparison statistics and support

**Verified original behavior.** In the Gold source tree,
`game/playerst.cpp` lines 359–419 compute the comparison values,
including one through five points per soldier according to rank.
`game/trans.cpp` lines 1147–1162 advance the series. See
`game/statswin.cpp` for the player graph. The attack master in
`game/attack_master.cpp` lines 80–176 selects a variable force and
a rank preference. The [garrison investigation](M013_FOLLOW_UP_ATTACKS.md)
documents repeated orders against a live target.

**Intentional engineering deviation.** The computer now requires
generals for offensive duty. The public strength comparison and a short
record of battles guide commitment and recovery. No corresponding
generals-only rule or sampled trend test was found in that Gold decision.
The [native investigation](M016_8B_VERIFICATION.md) distinguishes the
historical comparison values from the new choices made with them.

## M016.8c · Planning a catapult

**Verified original behavior.** The reconstructed Gold
`game/military_master.cpp:69–178` requests a new emplacement on the
basis of nearby *own* investment. Mints, stores, harbors, watchtowers
and fortresses contribute. The master uses a profile chance, checks
existing and planned weapons in two different neighborhoods, and vetoes
the request in Roman II. This last check does not remove a scripted
foundation. The installed Roman II control still finishes one at (41,16).

I checked `game/buildings.cpp:1621–1727,1733–1754` and
`game/shots.cpp:49–84` again against the [M015 findings](#m015--catapults).
A start needs ammunition and a military target. The physical impact
uses the current occupant of the landing tile. There is no call to
conventional treaty dissolution. The original acquisition list can
fill with friendly posts. The previously documented M015 correction
remains in force.

**Intentional engineering deviation.** A new [Free Play planner](M016_8C_VERIFICATION.md)
estimates whether spending stone can overcome a visible military obstacle.
It changes investment, production orders and the ranking of legal sorties.
It has no input to the automatic weapon's random draw. No new DOSBox
observation or matching claim for Gold's investment choices was made.

## M016.8d · Capturing the land beneath a catapult

**Verified original behavior.** In the reconstructed German Gold
`game/attack_master.cpp:80–176`, an attack is directed at a garrison.
The master compares nearby investment and the original builder after
checking threat, alliance, chance and strength. `game/garrison.cpp:425–438`
requests physical replacements. Lines 551–616 send soldiers from posts.
`game/buildings.cpp:2524–2574` handles nearby attackers and limited room
when the target changes hands. In `game/owner.cpp:634–747` occupation
spreads diminishing strength, protecting marked ground and leaving
equal opposing strength in place. `ClearSpot` (1047–1067) can remove
a building or break a road. The shot update in `game/shots.cpp:49–84`
still resolves against the landing tile. `game/buildings.cpp:1733–1754`
removes the weakest present soldier and checks for an empty garrison.

**Native evidence.** The [territory pass](../src/logistics/campaign/territory.rs)
also protects gates, checks the old border and processes exposed buildings
of a side that lost an origin. An emplacement may burn when the new
border reaches it. The spread stops at the map edge, unlike the wrapped
[M015 firing disk](M015_CATAPULTS.md). A stronger nearby origin, protected
ground or a blocked spread can leave the weapon intact. Losing a supply
road alone does not remove a gun or recall an airborne stone.

**Inference and deliberate difference.** Using visible territorial
support to plan a sequence of sorties is native strategy. I found no
equivalent prediction in the Gold garrison selection above. The
[matched observations](M016_8D_VERIFICATION.md) use the installed German
maps in the native engine. No new DOSBox observation is claimed.

## M020.1 · Native campaigns and Gold boundaries

**Verified original behavior.** Rechecked German Gold
`game/setupmenu.cpp:715–742` for header-first campaign startup,
`game/missions.cpp` for the two RTX sections, `game/events.cpp:222–325`
for distinct ownership, sight, building and contact tests, dialog
exclusion and chapter unlocks, and `game/missionwin.cpp:40–165`
for the diary, objective, Continue and gate actions. The installed
`DATA/MISSIONS/MIS_0000.RTX` uses global settings followed by map
commands and explicit grants. The installed German `cast_01` bitmap
measures 106 × 194. See [M009](M009_CAMPAIGN.md) and
[M010](M010_STARTUP.md) for the original paths.

**Secondary-reference behavior.** The supplied v1 TOML and
[Die Schuhe 1.1](RTTR_COMPARISON.md#m0201--die-schuhe) describe a
different campaign with latched events, ordered text, independent supply
and a warehouse victory condition. These define only the external book.

**Verified original behavior.** `game/setupmenu.cpp:867–900,1170–1209`
constructs separate main entries and ten 300 × 20 Roman chapter buttons
at (170,125) with 25 pixels between row origins. The German ONGAME
strings 400–409 already include the Roman numeral, spaces and hyphen.
The World screen uses its own picture and region mask. See the
[M010 source map](M010_STARTUP.md).

**Intentional engineering deviation.** The unified campaign browser,
generated chapter prefixes for external books, paged narrative, campaign
post and tick scheduler are documented in
[the campaign format](NATIVE_CAMPAIGNS.md). The native X11 check used
a disposable state directory. No new DOS comparison or general artwork
change is claimed.
