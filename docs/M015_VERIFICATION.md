# M015 · Siege verification, 2026-12-26

M015 on `main` follows M014 `e30a309`. See [how to play](M015_CATAPULTS.md),
[Gold evidence](ARCHAEOLOGY.md#m015--catapults) and
[deliberate differences](DEVIATIONS.md#m015--catapults). The native executable
is `target/release/settlers2-rs`. User acceptance is pending. No AI redesign,
civilian capture or extension profile is part of this change.

## Roman IV save 34

Read-only originals, independent working copies, isolated XDG configuration
and state. SHA-256 checks on original slots 4, 6, 7 and all three metadata
files agreed before and after the runs. Room for new saves was provided in
the private profile. No game files, captures or saves are in the repository.

Slot 7 is v15, tick 112386, frame 8707, payload CRC32 `8c2b15dd`,
`DATA/MAPS/MISS203.WLD`, 128 × 128, *Auf hoher See*. Counts at resume
exclude the headquarters from the building iterator.

| Side | HQ | Buildings | Workers | Physical wares |
|---|---|---:|---:|---:|
| 0 | (17,28) | 108 | 452 | 92 |
| 1 | (97,24) | 30 | 67 | 5 |
| 2 | (97,84) | 34 | 74 | 5 |

The player has eight depots. The completed, staffed catapult at (83,38)
has entrance 237, two construction stones paid, no stored stone and
one inbound. The independent production-use counter already reads 2.
Store 216 at (77,37) has 30 more stones. The player's watchtower at
(79,37) is excluded. The two valid foreign guardhouses at (89,34) and
(90,43) are eight and ten steps away, each with a resident and two
additional privates. (92,31) and (96,38) at distance 13 are outside.

### What happened to the stones

**Receipt worked.** The previous release retired the delivery ID, reduced
inbound and lit a stone in the ordinary stock window. The old military
loop then charged an invisible attempt. It searched for a first opponent
from one settlement, discarded misses and queued only successful
casualties for 16 ticks later. It had no visible flight, complete work
cycle or last-defender demolition. Stone orders also bypassed M014's
continuous production supply, allowing a single incoming stone on a
240-tick poll. A player looking four seconds after receipt could see
an empty store and no evidence that a shot had been attempted.

Both runs resume the same save without player orders except continuing
any diary prompt. Track ware 11159 from store 216. Ticks are after the
simulation update.

| Event | M014 | M015 |
|---|---:|---:|
| Worker 2625 carrying the first stone | 112386 | 112386 |
| Flag 217, slot 0 | 112397 | 112397 |
| Worker 3553 | 112430 | 112430 |
| Flag 238, slot 0 | 112503 | 112503 |
| Worker 3551 on final leg | 112521 | 112523 |
| First stone inside | 112573, 1 stored + 0 inbound | 112577, 1 + 3 |
| First charge, usage 2 → 3 | 112605, 0 + 0 | 112605, 0 + 3 |
| Replacement in transit | 112799, ID 11221 | 112607, ID 11203 |
| Second receipt | 113040 | 112710 |
| Second charge | 113085 | 112749 |
| First casualty | 113101 | 112818 |

M015 reserves 11166 at 112387. IDs 11166, 11167 and 11173 are already
on the network at first receipt. The first shot aims at (89,34), drifts
to (89,33), releases at 112626 and lands at 112674. The second shot
hits (89,34). Reinforcements keep arriving. At 113538 the seventh shot
kills the last soldier at (90,43). Side 1 falls from 1,487 to 1,468
tiles. The center remains under overlapping influence. The post is
absent, its claim removed and a fire occupies the site.

| Same 5,000 ticks through 117386 | M014 | M015 |
|---|---:|---:|
| Delivered | 11 | 31 |
| Committed since resume | 10 | 31 |
| Remaining stock | 1 | 0 |
| Enemy casualties | 6 | 21 |
| Target posts destroyed | 0 | 1 |

The M015 trace checks every tick that the incoming IDs match the inbound
counter, stock plus inbound never exceeds four, retired deliveries equal
charges plus present stock, and production use minus its opening count
equals charges. Peak stock was three and peak inbound four. The run
exhausted the initial shipment plus all 30 available stones. There
were 31 impacts including misses. A twin run compared step outcomes
and checkpoints. The initial 12 restores included loading, launch, flight,
last approach, impact and reload. The first stone remained available for
28 ticks (3.5 seconds at normal speed). No compensating stock was added.

## Impact and population audit

Follow-up on a fresh copy of the same slot 7, from 112386 through
117386. [Gold's landing and audio handlers](ARCHAEOLOGY.md#impact-scenery-and-sound)
and the installed German data are the primary evidence. No suitable
DOS siege save was available for a direct playback comparison.

### Did the last defender escape?

**No. All 21 recorded casualties are permanent military losses.**
The trace takes the pre-impact roster from the twin immediately before
each step. It independently computes which stationed rank should leave,
checks the actual post and the player's personnel overview after impact,
then checks the casualty total. Every tick must balance the opening
population plus soldiers trained since resume against the surviving
population plus these losses. The overview includes depot stocks, HQ
reserves, active workers (including returning and homeless workers),
extra garrison ranks, reinforcements on the road and soldiers on
sorties. No new soldiers were trained during these 5,000 ticks.

| Side 1 personnel | Opening | Lost | Closing |
|---|---:|---:|---:|
| Private | 37 | 20 | 17 |
| Private first class | 17 | 1 | 16 |
| Sergeant | 4 | 0 | 4 |
| Officer | 0 | 0 | 0 |
| General | 3 | 0 | 3 |
| **Total** | **61** | **21** | **40** |

The seventh shot at 113538 caused loss five. Guardhouse (90,43) had
one remaining private first class, side 1 worker **282**. The post
went from one soldier to zero. Side 1 went from 57 to 56 living
soldiers. Its land count went from 1,487 to 1,468. The independent
twin now restores **14 times**, including 113537 and 113538. On every
subsequent tick and restore the worker ID is absent from both active
workers and workplace assignments. The surviving guardhouse keeps
resident **257**. The other 20 losses were additional stationed privates
stored as ranks without individual worker IDs. Their evidence is the
one-for-one decrease in both garrison and whole-player counts. Warehouse
inventory also stores counts by rank.

An additional read-only probe (`evidence/audit.rs` in the private review)
continued the save for 25,000 ticks with 27 restores. It followed worker
282 from the initial assignment through 113537, then checked every
worker and building assignment for the next **23,849 ticks**, through
137386. The ID never returned. HQ and store stocks on both sides of
the fatal impact held 22 privates and zero higher ranks. At 117386 and
137386 they held eight privates and zero higher ranks. The casualty
count stayed at 21, the training count did not increase and all five new
decorations were still present.

Gold removes the weakest rank and decrements the player's figure count
before starting removal. In Rust, `Campaign::casualty` calls `Posts::take`
before `demolish`. A numbered casualty leaves the worker map and loses
the building assignment. If nobody can take over, staffing is cleared.
The stock, civilian and evacuation handlers therefore have no final
resident to recover. The audit required no change to soldier removal,
demolition, diplomacy or ordinary evacuation.

### Controlled population checks

* Two allied guns hit a one-private barracks together. A single gun
  hits a one-general guardhouse. Both cases restore the live flight at
  113 and the fire at 114. They check one death, all five rank counts
  at zero, no recovered worker or coin stock and unchanged alliances
  through 480.
* A full fortress loses nine soldiers, one per impact, in rank order
  0, 0, 1, 1, 2, 2, 3, 4, 4. The test follows the initial private ID and
  the general who takes his place. Only the ninth loss destroys the
  fortress. A further impact adds no death. All six coins are lost.
* A general on a five-step supply road is still in transit at 113.
  When the resident private dies at 114, only the general returns to HQ
  by 440. Dispatching the same relief early gets the general inside
  before impact, so the general takes over and the barracks survives.
  The first review exposed a jump to the doorway when recovery discarded
  the rest of the last step. The [final review](#final-review) covers
  the fix and verifies the general's movement separately from the death.
* The controlled Roman V *Im Ödland* case checks the captured barracks
  resident ID and the whole personnel vector alongside fire, territorial
  recalculation and the loss counter. It uses the installed map with
  arranged entities.

### Where the missed shots landed

The same 31 paid shots produced ten drifts on five distinct nodes.
The original object word was zero on the first landing at each.
The natural stones already present at (89,43) were excluded.

| Node | First landing | Later landings on the same stones |
|---|---:|---|
| (89,33) | 112674 | — |
| (88,33) | 113106 | 116850 |
| (88,34) | 113826 | 116274 |
| (90,34) | 113970 | 114978, 115554, 115842 |
| (88,35) | 114834 | — |

The pre-review native renderer already drew the first stone. A waving
pennant obscures part of it. The follow-up fixes a separate problem.
Native signs have their own index and a later flag, building or planting
could leave a stale scenery copy in another settlement's overlay. Tests
now cover these replacements, sign expiry, protected flags, buildings,
trees, existing decoration, granite, crops, fire and ashes. Road interiors
accept stones before or after road construction. An empty water node
and a node with a subsurface deposit accept them too. After save/load
and 4,096 ticks all four controlled stones remain, with the original
deposit and no new quarried stone or depot inventory.

The installed-data regression checks the 503/603 pair and both placement
flags across the three map sets. A separate raw instruction test walks
all six animations through END and checks an audible builder animation
as a positive control. Silent launch, flight, dust and debris are
intentional. The mailbox and visible fire retain their existing cues.

### Native screenshot review

An external HTML review links the original 854 × 480 PNGs and displays
the same pixels enlarged around each impact. The slot 7 camera is fixed
on (89,33), with palette step 0, whole-tick motion and no open
building window. The Roman V camera is fixed on the HQ. For the
controlled case the ages below start at shot commitment.

| Scene | Before | Impact | Dust gone |
|---|---:|---:|---:|
| First miss, by the pennant | 112673 | 112674 | 112678 |
| Successful hit on the northern guardhouse | 112817 | 112818 | 112822 |
| Second miss, by the roof | 113105 | 113106 | 113110 |
| Repeated miss on existing stones | 114977 | 114978 | 114982 |
| Roman V fatal hit | 68 | 69 | 73 |

All 22 baseline P6 frames agreed byte for byte with the follow-up
renderer on this save. The replay with restores at 112673, 112674,
112678, 113537 and 113538 agreed with all **34** uninterrupted captures
through 117386. Each restore compared full checkpoints. All five
controlled Roman V P6 frames also matched between debug and release. For the first
stone, the installed sprite matched all 60 opaque map pixels at 112720.
In the live scene 56 of those pixels matched, with the foreground pennant
covering the remainder. The regular scene and a fresh redraw of the
restored save agreed, including the dust frames. The native renderer
retains Gold's layer order.

For an independent check, use the private capture driver
`evidence/trace.rs` with `CAP` set to the comma-separated Roman IV ticks
above and `d` pointing to an empty directory. Repeat in another
directory with `RESTORE=1`. Both probes use the same installation and
`S2_SIEGE_SAVE` as the regression suite. The private
`evidence/slot-7-impacts.csv` lists all 31 events and remaining counts
by rank. The debug and release logs agreed on every event. The P6
digests for the first triplet are below.

| Tick | SHA-256 |
|---:|---|
| 112673 | `02855b46576ef36141674bbd055113312d6eeae6a3f79acb4f11ca182f517d72` |
| 112674 | `a9ee6abdeadf5a42ddd299f8d65798cdaa67612bf6097a4b0bad11a991fde856` |
| 112678 | `eac7e47993c321a86c7713da069a5310f03255dea0b2ed701877f95b9e53734d` |

## Graphical checks

* **Native player path.** On an isolated X11 desktop at 854 × 480,
  launch the silent windowed release, choose **Spiel laden** and row 7
  (#34), use **L** to navigate to the eastern frontier, then click
  **Katapult**. The first delivery lights one of four spaces. Close the
  window, follow the animation and the stone across the trees. Pause
  during the second flight at 112794. **Ctrl+S** to empty private row 1
  made #35, v16, CRC32 `23d7ccac`. **Ctrl+O** restored that tick.
  Return to the frontier after the camera resets. The stone is still
  airborne at 112802. After impact, use **V** through 2×, 4×, 8× and
  16×. Private row 2 (#36, 113579, CRC32 `8ffc5594`) has the same
  surviving target, five casualties, one stored stone, three inbound
  and cumulative use nine as the uninterrupted trace.
* **Fixed native frames.** Compare 854 × 480, palette step 0, motion
  fraction 0, camera centered on (83,38), open the window at (427,240).
  For the wide shot close the window and pan (+180,−25) pixels.
  P6 SHA-256 for the old receipt at 112573 is
  `6c495a9a85389adc0588ccaa87e02d5d9a227328ae4cc85dead6977b9e4bb744`.
  The new receipt at 112577 is
  `e1b010473ef83245e3d1138ffc0b0bc4b59728ce8cae23febfe85866398d96a1`.
  The first miss, following direct hit, replenishment and seventh shot
  were captured. Fog obscures the southern post, so its loss was checked
  in simulation and on the additional visible frontier. The private
  review directory includes the independent `siege.rs` capture driver.
  Use it as a scratch Cargo example on each tree with `WINDOW=1` or
  `WIDE=1`, `CAP=112573,112577,112605,112647,112674,112710,113538` and
  `d` pointing to an empty output directory. It only reads the save.
* **Roman V.** The installation test loads *Im Ödland* (MISS204.WLD),
  finds legal plots and supplies a controlled staffed catapult at (79,23)
  and a captured barracks at (80,29). One paid hit kills the last soldier,
  releases the rival claim, restores the tile to player 0 and leaves
  visible fire. Compare the captured frontier at ages 0, 43 and 68 with
  the changed border and flames at 69 and 73. This exercises the actual installed
  map with arranged entities. It is not a playthrough of the chapter.
* **German DOSBox comparison.** DOSBox 0.74-3, German 1.51 on a disposable
  installation with sound disabled. In a separate Roman II save copy,
  a ready workshop (record 6) was changed to type 31 with three stones
  for the window check. Load via F1 and click the building. Three lit
  spaces, one dark space, helper and buttons agree with the native
  three-stone window at 116602. The former native percentage and stop
  switch were absent in Gold. No matched DOS siege sequence, sound,
  trajectory or direct timing comparison was performed.

## Deterministic regressions

* The construction test follows a warehouse porter, two road carriers,
  two staging flags and entry. After one receipt it sees one stored and
  three inbound. Cutting the road, waiting, reconnecting and continuing
  from a save fill the four spaces. Each step reconciles stone and board
  totals. A second run accounts for 12 stones as two builder payments
  and ten independent charges. Additional cases cover direct quarry
  output, construction competition, scheduled sea import, full flags,
  stop, recovery, demolition and restoration.
* Eight distinct wrapped candidates can each be selected. The thirteenth
  ring is excluded. On an 8 × 8 map all 63 other positions occur once.
  A two-owner draw with and without a treaty produces identical targets,
  landings and RNG. Reciprocal allied fire, a treaty established mid-flight,
  another cycle after agreement, misses, withdrawals, simultaneous hits
  and ordinary sortie diplomacy have separate assertions.
* The landing tests cover capture, a second impact after destruction,
  launcher loss, an arriving general, weakest-rank loss, outside fighters,
  a committed fall, a severed civilian road, worker and freight recovery,
  fire, lost stock, overlapping claims and both settlements' accounting.
  The v16 continuation tests compare snapshots around launch, dust,
  impact and reload and reject invalid geometry, time and duplicate
  source positions. A legacy queued hit keeps its deadline without
  another charge.
* The renderer tests check actual installed art, direction, terrain,
  edges, the four stock places and the old stopped-save control.
  All 16 fractional samples of a live airborne frame agree with a fresh
  redraw after restore. The catapult window reference changed from
  `a153d71782035af1` to `6958b6f0f5dd4c57` after removing the gauge
  and running switch. Other window references were retained.

### Roman II conventional combat

The optional v9 save at 53567, CRC32 `89e39c5e`, exposes a real change
in RNG history. The old build passed its former attack schedule. The
first M015 run failed the assertion that the Nubian catapult was already
gone 574 ticks after an immediate one-soldier order. Following the same
orders on both builds showed that the previously passive Nubian launcher
at (41,16) starts with four stones, spends one at +46, gets an inbound
reservation at +48, releases at +67, kills one player soldier at +115
and refills at +369. Its gameplay draws precede the duel.

Check the immediate one-soldier capture at +654, the delayed single
capture with loaded junction at +606 and the six-soldier capture at
+558. The wave still removes the HQ at +883. The second post changes
hands at +1629. These assertions preserve the original orders, loaded
junction, survivor checks and continuation through +3600 for all three
runs. They also check the enemy shot and restore across the new event
boundaries. No diplomatic or conventional duel rule was changed to
force the former timeline.

## Reproduction

Use an external scratch directory and set `S2_DATA` to an installed German
Gold 1.51 root. Set `XDG_CONFIG_HOME` and `XDG_STATE_HOME` to isolated
directories. Copy saves and matching metadata into the scratch profile.
Point `S2_INPUT_SAVE`, `S2_WATER_SAVE` and `S2_SIEGE_SAVE` at independent
copies of slots 4, 6 and 7 respectively. See [optional inputs](../README.md#verify).
The separate expedition, service and maritime runs use
`S2_EXPEDITION_SAVE` and `S2_SERVICE_SAVE` from the [shipping fixtures](M013_SEAFARING_PRESENTATION.md).
Use an existing empty private directory for `S2_SIEGE_FRAMES` if Roman V
frames are wanted. Keep captures out of the source tree.

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --release --locked
cargo test --release --locked -- --include-ignored --nocapture
cargo test --release --locked --lib -- --ignored --test-threads=1 --nocapture \
  siege_volley_cost roman_iv_siege_trace im_oedland
S2_INPUT_TICKS=100000 S2_INPUT_TRACE=1 cargo test --release --locked --lib \
  roman_iv_input_trace -- --ignored --nocapture
cargo test --release --locked --lib roman_iv_waterway_trace -- --ignored --nocapture
cargo test --release --locked --lib -- --ignored --nocapture service_ticks miss203_minimap
S2_MARITIME_SAVE="$S2_SERVICE_SAVE" S2_MARITIME_TICKS=100000 cargo run --release --locked --example maritime
S2_LARGE_SOAK=1 S2_MARITIME_SOAK=1 S2_FREE_TICKS=100000 \
  cargo test --release --locked --lib -- --include-ignored --test-threads=1 --nocapture \
  clustered_cancellation_and_demand congestion_soak repeated_freight_cuts linked_mills \
  sustained_iron_ore_route inland_orders_cross trade::cycles free_settlements_resume_and_develop
for name in baseline routing replay viewport delivery timber economy campaign motion
do
    cargo run --release --locked --example "$name"
done
S2_LARGE_SOAK=1 cargo run --release --locked --example economy
S2_SESSION=2 S2_SESSION_TICKS=100000 cargo run --release --locked --example campaign
S2_TRIALS=3 cargo run --release --locked --example frame_cost
S2_GL_VERIFY=1 S2_PRESENT=gl S2_TIMING=1 LIBGL_ALWAYS_SOFTWARE=true LP_NUM_THREADS=1 \
  cargo test --release --locked --lib gl_pixels -- --ignored --nocapture
cargo build --release --locked
target/release/settlers2-rs --silent --windowed --resolution 854x480
```

For fullscreen measurements use the physical X11 session. Select
`S2_CASES=siege` with save 34. Repeat with the separate sortie fork
for the combat workload. The external `active.rs` driver takes the
unchanged slot 7 and an empty destination path in `S2_COMBAT_CAPTURE`.
It issues one strong soldier against (89,34) at 112387 and snapshots
the first active exchange at 112579. Both series start timing at 112626.
For the pan control, select `campaign-pan`, set `S2_PAN_SAVE` to the
waterway copy and use rates 1 and 16 at 854 × 480.

```sh
for size in 854x480 800x600 1920x1080
do
    S2_BENCH_SIZE="$size" S2_CASES=siege S2_RATES=1,2,4,8,16 \
      S2_PRESENT=gl S2_FRAMES=120 S2_TIMING=1 S2_TRACE_CPU=1 S2_TRACE_FRAMES=1 \
      cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
done
```

## Performance on the physical X270

Debian x86_64, Intel i5-6300U, 16 GB, internal 1920 × 1080 at 60 Hz,
Mesa Intel HD Graphics 520 OpenGL. The compiler was paused for these
measurements. The optimized benchmark binary preceded final test-only
updates to Roman II and the siege regressions. The measured simulation
and renderer were unchanged. The [full run table](M015_FRAME_TIMES.csv)
includes each rate, CPU, RSS, simulation and presentation percentiles,
draw and submission costs, outstanding whole ticks and tick throughput.
Full HD is a benchmark surface. The two lower resolutions use sharp
fullscreen scaling on the same panel, with aspect preservation.

Every cell starts from the same first-release tick for that workload,
455 player workers and rivals with 67 and 74 workers. Each case excludes
12 warmup frames and then samples 120 presentations, including host wait
and polling. The 1% low is the reciprocal of the mean of the slowest
two intervals. Timing percentiles use nearest ranks. Tick counts vary
with actual elapsed time. The table shows **average FPS / 1% low**.

| Scene | Logical resolution | 1× | 2× | 4× | 8× | 16× |
|---|---|---:|---:|---:|---:|---:|
| Siege | 854 × 480 | 58.77 / 28.02 | 59.18 / 33.85 | 58.59 / 26.85 | 56.28 / 16.36 | 58.53 / 25.59 |
| Siege | 800 × 600 | 58.85 / 28.86 | 58.63 / 28.52 | 58.96 / 30.68 | 59.22 / 37.65 | 58.99 / 33.30 |
| Siege | 1920 × 1080 | 57.27 / 21.71 | 58.52 / 29.06 | 59.18 / 34.33 | 57.93 / 26.45 | 58.84 / 35.06 |
| With sortie | 854 × 480 | 59.18 / 38.47 | 58.97 / 25.10 | 59.28 / 29.34 | 58.38 / 27.70 | 59.01 / 32.61 |
| With sortie | 800 × 600 | 59.29 / 43.93 | 58.26 / 26.41 | 59.10 / 39.37 | 58.23 / 29.51 | 58.38 / 32.12 |
| With sortie | 1920 × 1080 | 59.00 / 29.63 | 59.23 / 39.08 | 57.57 / 19.75 | 59.44 / 34.73 | 56.23 / 24.79 |

29 of 30 samples ended debt-free. The full-HD 16× sortie reached four
ticks of debt and ended one behind. A 600-frame repeat at the same
settings advanced 1,310 ticks (127.9/s), 58.58 FPS, 27.51 low, frame
p50/95/99/max 16.795/22.799/30.147/47.332 ms and tick p50/95/99/max
0.493/1.981/8.084/21.128 ms. Its peak was two ticks, closing at zero.
All 11 indebted frames cleared on the following frame.

The 854 × 480 8× siege sample includes a 77.48 ms interval at tick
112638. Wall time included 30.11 ms in simulation and UI and 22.70 ms
in drawing, with only 2.47 and 3.82 ms thread CPU respectively. This
was mid-flight, outside acquisition and impact. The cause of the delay
is unresolved. Short runs do not establish a sustained 60 FPS guarantee.

As a check on M014, pan the same slot 6 copy at 854 × 480 using the
pre-change release test binary (432 library cases) and M015 in sequence.
1× moved from 58.58 / 33.76 to 59.28 / 37.13 and 16× from 55.41 / 24.75
to 58.97 / 29.92. Both finished without debt. These single pairs show
no gross regression. They cannot establish a speedup.

### Isolated simulation

The 5,000-tick slot 7 run times only the primary replay step, excluding
its comparison twin and snapshot work. p50/95/99/max in milliseconds
were 0.228/0.586/3.979/7.023. A 1,500-tick run with the sortie had
719 ticks of active orders and 524 with a live exchange. The latter
measured 0.223/0.545/3.466/4.600 ms.

The headless volley test restores 100 independent copies per row,
excluding copy setup. Each armed case attacks one barracks and verifies
a single casualty and removal. Search includes selection and debit.
The middle column is the median of the per-run mean across the next
68 ticks, including a work pass. The last column includes the border
pass. All times are microseconds for the full group.

| Guns | Search | Per intervening tick | Impact and borders |
|---|---:|---:|---:|
| 1 | 13.422 | 0.022 | 179.555 |
| 4 | 47.228 | 0.037 | 183.791 |
| 9 | 101.229 | 0.062 | 177.085 |
| 9, no candidate | 85.464 | 1.263 | 0.335 |

Loaded idle weapons search again on the intervening work pass. Busy guns
skip that search. These are small, controlled frontiers. Use the slot
traces for economy costs and the frame matrix for rendering.

## Additional continuation and scope

A longer `S2_SIEGE_TICKS=25000` run from save 34 reached tick 137386
with 32 restores. The last impact was at 116994. No shots, charges or
casualties were added after stock was exhausted. A separate release
smoke test loaded 112386, cycled all rates and paused at 112775.
The pre-audit build's SHA-256 was
`e8d7ac60909a5a9b685e9c61562ed0fd6eca7ca6e0fb08e5b305b525357e876f`.

Outstanding fidelity checks include an uninterrupted German DOS firing
sequence, sound comparison, the precise behavior of combat interrupted
by demolition, edge projection and confirmation of animation anchoring
across nations. The DOS check was a window comparison. Native screenshots
and the headless timing tests are independent forms of evidence.

## Initial verification results

Formatting, strict all-target Clippy and the locked release build passed.
Both debug and release reported 375 library, 30 application and one routing
test passing (406 total, 139 ignored). The release installation run with
ignored tests enabled reported 465 library, 51 application, 28 installation
and one routing test passing (545 total, zero failures). This count includes
optional early returns. German assets and the external SoundFont were
available. Tests also ran against independent copies of the v9 defeat,
Roman III occupation and stranded-coin, and early Roman IV seafaring
fixtures. Both stranded coins arrived. The four-harbor run returned
stone by 62738 and delivered ore by 64896.

The expedition and shipping service checks were rerun with matching
copies at 21629 and 36363. The service replay advanced 100,000 ticks
to 136363 with 21 restores and peak manifest two. Historical soldier,
dispatch, idle four-port trade, five-port archipelago and three-route
manual-order snapshots were unavailable for their optional checks.
The siege, slot 4 and slot 6 tests ran with their expected payloads.

| Fixture | Independent result |
|---|---|
| Slot 4, #31, v14, 69972, `ab58276d` | 100,000 ticks and 21 save checks. 28 smelter cycles, 57 iron, 6,850 goods, 9,292 deliveries, 2,403 departures and 38 blocked events. All 27 ore and 29 coal orders reached the plant without cancellation. These totals match M014. |
| Slot 6, #33, v14, 83561, `a9933438` | Nine save checks. The crossing trace counted 28 carried IDs and 22 retired by the end. Both crossings staffed normally. |
| Slot 7, #34, v15, 112386, `8c2b15dd` | 31 charges for 31 receipts and the airborne save, casualty and border results above. |

All 15 extended cases passed, including congestion and carrier recovery,
100,000 ticks of free play, inland and maritime trade, cancellations,
linked mills and repeated freight cuts. The 100-site grid finished every
mill, staffed 1,104 roads, made 1,299 deliveries and ended with no load
stalled for 2,400 ticks. The dynamic case recorded 15 cuts in 44,010
ticks with zero pending and zero stalled at the end. The competing
shipping route carried 9,600 ore, 4,080 coal and 480 boards in 100,000
ticks.

All listed release examples completed. The 100,000-tick economy retained
M014's payload CRC32 `1acdc9b8`, 12 completed buildings, 1,557 receipts,
26 returned tools and no stalled loads at the end. Synthetic movement
kept tick pixels `f440e6dc` across 15 speed and display schedules. The
Roman III occupation replay kept `43b4fabd`. All three frame-cost trials
kept pixels/cues `ff78222b` and save `29de9c02`. Mesa llvmpipe readback
matched CPU scaling at 533 × 333, 971 × 797 and 1920 × 1080.

### Fresh Roman II opening

All 19 campaign starts opened. In the 100,000-tick Roman II session with
seed 1234, the rival completed 27 buildings compared with 28 on M014.
A paired rerun of the campaign example logged each change of planned
and completed sites, catapult stock and inbound, warehouse stone count
and charges. Both finish the scripted launcher at 4077 and receive the
first stone at 4338. The first observed difference is the second
reservation at 4113 on M015. Four are inbound at 4241. The magazine
fills at 5113 compared with 5721 on M014. Neither launcher spends a
stone in this opening. The later barracks locations differ, with 16
completed on M015 and 17 on M014. Other building counts agree. Both
end with 35 HQ stones, zero rejected sites and no unfinished building.
This scenario is sensitive to the freight sequence. The individual
downstream siting decisions were not isolated. AI policy was unchanged.

The file review found only Rust sources, tests, documentation and timing
data. No private captures, fixture data,
third-party code, binaries or installation assets are included.

## Follow-up verification results

The impact follow-up passed `cargo fmt --check`,
`cargo clippy --all-targets --locked -- -D warnings` and
`cargo test --locked` (383 library, 30 application and one routing
test, **414 passed**, 140 ignored). The release run used
`cargo test --release --locked -- --include-ignored --nocapture`
with the installation, SoundFont, independent private copies and an empty
external `S2_SIEGE_FRAMES` directory. **554 passed** across 474 library,
51 application, 28 installation and one routing test. Optional tests
can return early without their own private inputs. The slot 7, installed
animation, graphics and Roman V cases ran with their required data.
The additional controlled cases, all 31 shot records, 14 twin restores,
permanent losses and the 25,000-tick continuation are detailed in
[the audit](#impact-and-population-audit).

The impact follow-up's standalone `cargo build --release --locked`
executable at `target/release/settlers2-rs` had SHA-256
`7ef5815b5944ee96b6758949657a867d45d654916c4e21d17e658fdb41fbdefb`.
On isolated X11 it loaded the copy of slot 7 at 112386, moved to the
guardhouse using **L** and the minimap, stepped through the four faster
rates with **V** and paused at 112881 after the miss and direct hit.
This window check used `--silent --windowed --resolution 854x480`.
The audio finding comes from the original code and installed scripts.
The original nine saves and nine metadata files retained their hashes.
Captures and logs remain outside the repository.

## Final review

* **Reinforcements at the doorway.** The journey tracks an edge by its
  destination and remaining ticks. Losing the post to a stone used to
  create a returning worker at the destination with no movement left.
  The soldier now finishes the same edge. In the allied barracks test,
  tick 114 retains 128 of 256 movement units, decreasing by 16 per tick
  until arrival at 122. The test restores on both sides of the impact
  and follows the surviving general back to HQ. The private stays dead.
  Ordinary demolition and evacuation keep their prior behavior.
* **Road recovery.** An intermediate change extended the doorway fix
  to every road step. On slot 7, two living privates at (96,40) and
  (98,31) changed course eight ticks later. The first different impact
  was at 114402. The altered sequence included a drift onto the flag
  at (89,35) and ended with 22 losses. We discarded that change and
  retained the existing road withdrawal schedule and regression checks.
  A soldier redirected mid-road can still appear to finish that step
  immediately. The exact DOS turnaround remains unverified.
* **Save validation.** A v16 shot could pass the geometry check with
  an unallocated flag ID or a live flag at the wrong node.
  Resume now checks the firing settlement's own flag sequence and live
  positions. A positive control demolishes the launcher and removes its
  flag, then saves and restores. The original stone hits once at age 69
  and the restored checkpoint agrees with uninterrupted play.

The locked debug and release suites each passed 415 tests with 140
ignored. The optimized installation run with ignored tests enabled
passed **555** (475 library, 51 application, 28 installation and one
routing). Optional cases with missing historical inputs can still
return early as described above. All 15 extended stress cases passed,
as did `cargo fmt --check` and strict all-target Clippy.

The 5,000-tick slot 7 debug and release logs agreed on all 31 impacts
with each other and the earlier impact audit. The 14 restores retained
21 permanent losses, a single destroyed post and five debris sites.
Slot 4 again produced 57 iron and 9,292 deliveries in 100,000 ticks,
including all 27 ore and 29 coal orders. Slot 6 again reported nine
checks, 28 carried IDs and 22 retired. The shipping service ran another
100,000 ticks with 21 restores and peak manifest two.

The final `cargo build --release --locked` executable at
`target/release/settlers2-rs` has SHA-256
`ecf61178c482294aa1779ee465b04c9c32e92641fd0b324583a430d8b462e9c8`.
On isolated X11 at 854 × 480 it loaded the copy of slot 7 at 112386,
showed the frontier, cycled through all five rates and paused at 112880
after the first miss and hit. The final uninterrupted and restored runs
matched all 34 Roman IV baseline frames byte for byte. All five Roman V
frames also matched.

The 25,000-tick continuation made 34 restores, including both sides of
the fatal shot. The separate personnel probe with 27 restores again
found worker 282 absent for 23,849 ticks. No additional charges or
deaths occurred. The original nine saves and nine metadata files kept
their SHA-256 digests.

The change set contains 37 Rust files, ten Markdown files and one CSV
of timing measurements. Review included the added source, asset readers,
fixture references, file types and links. Original graphics, executable
data, third-party code, saves and captures remain outside the repository.
