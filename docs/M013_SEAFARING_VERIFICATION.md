# Verifying the intermediate shipping milestone

26 December 2026 · [Implementation](M013_SEAFARING.md) ·
[Original comparison](M013_DOS_SEAFARING.md) ·
[Combat presentation correction](M013_COMBAT_FRAMES.md)

## Fixtures and controls

The starting point is a **private copy** of Roman IV, Auf hoher See,
save #27. The sidecar has sequence 27. The v8 native body selects
`DATA/MAPS/MISS203.WLD`, Chapter IV, tick 6,733 and payload CRC32
`b4776bde`. The CRC excludes the 18-byte header. The file is 173,343 bytes.
The save does not encode the host camera. Start at the HQ at (17,28)
and pan toward the reported (10,34). Do not use the installation or
personal state directory as a write target. The tests take an external
copy through an environment variable and never read a numbered slot by
default. Keep saves, installed graphics and capture material outside Git.

```sh
export S2_DATA="$HOME/Games/siedler2"
export S2_SEAFARING_SAVE="/private/copy/slot-10.s2rs"
export S2_STRANDED_SAVE="/private/copy/slot-7.s2rs"
cargo test --release --locked --lib miss203 -- --ignored --nocapture
cargo test --release --locked --lib shipyard -- --include-ignored --nocapture
S2_MARITIME_SOAK=1 cargo test --release --locked --lib ships::freight -- --include-ignored --nocapture
```

The [Roman IV tests](../src/logistics/campaign/tests/seafaring.rs)
check the campaign, map, tick and CRC, retain the loaded mission and
run ordinary stamped commands. Without the private input the two save
cases report the missing variable and return. The fresh chapter test
still exercises the initial script lock. For Roman III, the private #24
copy has tick 63,124 and CRC32 `3eec356a`. Both previously reported
coins reach stock through the existing road recovery. See [the trace](M013_MARITIME_LOGISTICS.md#previously-stranded-coin).

## Native mouse acceptance

An isolated X11 window ran the release executable at 854 × 480 with
private configuration and state directories. The desktop input driver
used normal button presses, drag scrolling, construction aids, pause,
speed and the main menu. Developer F-key orders were not used.

1. On the earlier executable, opening (8,36) and selecting the large
   tab showed five grey options. On the corrected client, hovering the
   fourth picture said **Hafengebäude**. Select it, start a land road
   at (8,37) and join the existing flag at (13,36). Inspect the site and
   watch the builder and materials arrive.
2. Open the completed Werft at (10,27), switch the **bottom** boat
   button to ships and request the expedition at the port. The button
   disables while the order is pending. The worker constructs a hull
   on shore and a ship arrives. Click Neptun. The register shows four
   boards, six stones and a builder.
3. Select the lower-right compass arrow, use the location button, read
   the whale graveyard entry and click **Fortfahren**. At the coast
   use the anchor. Watch the builder construct (40,46). Place a
   **Holzfäller** at (41,48), connect its flag to (40,47) and inspect
   the staffed workplace. The panel reached 16% productivity. No
   shipping order was given for this workplace.
4. In a separate continuation from the prepared voyage, open the register
   via **Hauptauswahl**, sail, then cancel while moving. On return the
   hold cleared. Check both stock pages for four boards, six stones and
   exactly one builder. This caught a drawing guard which hid two working
   controls during travel. The rebuilt release displayed the cancel
   button and the harbor locator.
5. In **Freies Spiel**, start **Der Ring** with the normal supply,
   build and connect a Werft next to HQ and inspect it after completion.
   It reached 100% productivity. The Roman campaign recipe switch was
   absent. No installed Free Play map in the scan had a harbor marker.

The private comparison gallery includes stills from the actual window
and the [DOSBox run](M013_DOS_SEAFARING.md). The silent 960 × 540 films
use the native renderer with a scripted camera on ordinary campaign
continuations. They are separate from the window acceptance. The initial
yard and landing films use the earlier integration build. The cargo,
military, stone, mint, coin and brewery films use the rebuilt release library.
The 1× combat captures use synthetic duels and installed national artwork.

## Extended Chapter IV replay

The following timings are from external command drivers. They use actual
site, road, recipe, production, warehouse, military and expedition orders.
They never assign stock, workers, claims, exploration or events directly.
The checked-in four-harbor regression uses the same opening, waits for
specific game conditions and also tests continuation. Timing can vary
with the command schedule.

| Tick | Observation |
|---|---|
| 6,734–6,746 | Place and connect the harbor, a second yard at (9,26), a quarry at (23,23) and a forester at (16,34). The attempt at (27,26) correctly failed ownership. |
| 8,254 and 10,702 | Switch both yards to ships as they complete. The first yard was already under construction in the starting save. |
| 11,662–18,523 | Order the expedition before launch. The first ship appears at 17,458. Sail at 17,819, continue the exploration diary at 18,414 and found the island harbor at 18,523. |
| 22,845–24,190 | Connect the new woodcutter. Mars loads a board at 23,486 and unloads at (39,44) at 24,190. Its continuation matches saved states at pickup and tick 25,000. |
| 27,002–38,637 | Prepare from both ports, pause both yards after four launches, send two loaded expeditions at 33,639 and 33,640, settle at (39,35) and (33,67). Four completed ports and four ships are now available. |
| 38,638–45,862 | Connect quarries at (35,67) and (39,32) and barracks at (37,33). Remove the mainland harbor road at 39,801, rebuild at 41,101–41,102. A stonemason and sergeant shared a ship from 45,110 to 45,862. The other quarry also received a stonemason. |
| 62,001–70,000 | Enable stone export on both producing islands. Five stones on one ship leave at 62,662 and unload at 63,414. Clear export at 67,501–67,502. A returning builder leaves at 69,738. Home stock shows 48 imported stones by 70,000. |
| 70,000–100,000 | Continue without new orders alongside a restored twin. Checkpoints matched every 5,000 ticks and at the end. Total observed freight from the four-port building orders through this interval was 59 items and passengers. One quarry eventually exhausted its stone and the first woodcutter ran out of trees. |

**Mint continuation.** From the same tick 70,000, order a mint at
(38,28), link its gate to (39,33), and raise the three occupation sliders
to maximum. A private followed the leveler by sea. At 76,370 one ship
took a minter, coal and two gold. At 81,138 the first returning coin
sailed, reaching home at 81,890. The additional overseas garrison rank
advanced from 0 to 4. The mint eventually processed all 24 initial gold
into 24 coins. Nineteen coin passages were observed. The final shortage
was gold. The home port and mint port each held a coin. No gold mine or
free replacement supply was introduced. A twin restored with a coin
aboard matched at five-thousand-tick boundaries and tick 120,000.

**Brewery continuation.** From the mint at tick 120,000 order a well
at (14,34) and a brewery at (36,30). The first road to (15,33) failed.
Cancel the draft and connect the brewery to (38,34). At tick 130,002
complete the road from (14,35) to (16,35). Give no more orders through
tick 188,000. Two ships continued to alternate loads of grain and
water. The last observed load left at 187,770. The following counts are
from production statistics and the island port at (39,35). The manifest
counts start when the road opens, including the cargo already aboard.

| Tick | Water made | Grain made | Beer made | Beer in port | Grain observed aboard | Water observed aboard |
|---:|---:|---:|---:|---:|---:|---:|
| 130,000 | 0 | 206 | 5 | 4 | — | — |
| 135,000 | 10 | 215 | 14 | 13 | 10 | 12 |
| 165,000 | 99 | 264 | 70 | 69 | 64 | 67 |
| 185,000 | 159 | 296 | 108 | 107 | 104 | 105 |

This extended production well beyond the starting water supply. A
second simulation restored at tick 175,000 matched at 180,000, 185,000
and 188,000. The separate private brewery checkpoint at 165,000 precedes
a two-grain, one-water shipment by 30 ticks.

**Loss continuation.** Resume from the builder crossing. At 39,230
demolish the destination (39,35) with the ship at (13,46). Its builder
remained aboard and reached (7,38) at 39,434. The island lost the claim
required for ordinary placement. Order another expedition at 46,502,
choose the recovered coast at 49,579 and land at 50,331. The replacement
harbor became operational at 54,669. Separate checkpoints at destruction,
diversion, founding and completion passed immediate restoration.

**Other destruction controls.** Three independent branches used the
same home port. Demolition at 14,163 canceled the pending expedition.
The loss counters increased by four boards and five stones. At 17,910,
destroying the only harbor during an expedition and recalling on the
next tick left all ten goods and the builder on the ship for 2,000 ticks.
With two expeditions already out at 33,731, destroying the home harbor
and recalling the first ship on the next tick instead resulted in an
empty hold at the surviving port's approach (39,44) by 34,438.
Restores immediately after both recalls matched the respective endpoints.

**Policy control.** In an earlier trial setting both remote ports to
export stone before any stock arrived filled their production flags.
Export also blocks new admission. Clearing it allowed the queues to drain
and re-enabling it on real stock returned 46 stones. The later 48-stone
run used a different order schedule. These results are separate trials.
In the checked-in `miss203_four_harbors` regression, the first stone
returned by tick 62,738 with four ships and four harbors.

## What required staged fixtures

[Shipyard tests](M013_SHIPYARD.md) exercise the exact 26-board debit for
two ships, simultaneous shore work, all work poses and partial stages,
unavailable coast, suspension, demolition and legacy work. A generated
coast checks refusals and recall in mid-edge and after landfall.
[Freight tests](M013_MARITIME_LOGISTICS.md) check separate seas, a
55-place queue with a full 40-place load, competing preparations,
exact receipt IDs, cancellation before departure, lost road claims,
stranded cargo with no admitting harbor, interruption of a preparation,
evacuation, military promotion and long-run personnel and material
conservation. The two-mill synthetic soak has a 300-log finite input,
two active ships, three reachable ports and a fourth isolated port.

These scenarios establish specific transitions. The campaign run measured
physical movements and stock outcomes. It did not independently reconcile
every birth, promotion, casualty and ware across all rival economies.
The records do not establish an entire interactive campaign playthrough,
a conquered overseas harbor or an indefinitely
renewable mining chain. Gateway completion remains covered by the separate
mission graph fixtures. Direct DOS fleet scheduling, all idle positions,
audio-device playback and frame-perfect side-by-side matching remain open.

## Stress and performance

The repeatable release tests use the same environment as above.
The frame benchmark needs its own X11 display. Supply a private
four-port continuation for the advanced scene. The starting save
also works but begins before the first launch.

```sh
S2_LARGE_SOAK=1 S2_FREE_TICKS=100000 S2_MARITIME_SOAK=1 \
  cargo test --release --locked --lib -- --include-ignored --nocapture \
  --test-threads=1 congestion_soak repeated_freight_cuts linked_mills \
  clustered_cancellation_and_demand free_settlements_resume_and_develop inland_orders_cross
cargo test --release --locked --lib four_port_freight_profile -- --ignored --nocapture
S2_TIMING=1 S2_PAN_SAVE=/private/copy/coin.s2rs S2_CASES=campaign-pan \
  S2_RATES=1,2,4,8 S2_FRAMES=240 \
  cargo test --release --locked --lib frame_matrix -- --ignored --nocapture
```

All six stress cases passed. At 100,000 ticks Der Ring had 41, 55
and 61 buildings across its three players. The 100-site mill test
reported 1,459 deliveries, 1,104 staffed roads, 1,209 peak workers
and no 2,400-tick stalls at the end. Fifteen freight cuts left zero
pending or stalled loads by tick 44,010. The maritime conservation
soak produced 300 boards, staged 122 for return, built 113 rowboats
and reported 1,153 road deliveries in 1.90 seconds including its twin.

**Isolated freight measurements.** The synthetic four-port replay ran
100,000 steps in 0.723 seconds inside `Replay::step`. Two ships loaded
and discharged 434 distinct units, or 125.0 per game hour, with none
aboard at the end. This is a finite production chain with an isolated
fourth port. The benchmark separately probes a warm route and balances
a cloned live economy just before each scheduling opportunity.

| Sample | Count | Mean | Median | 95th percentile | Maximum |
|---|---:|---:|---:|---:|---:|
| Balance, µs | 998 | 95.65 | 38.38 | 165.82 | 17,526.63 |
| Water route, µs | 998 | 214.09 | 105.72 | 330.87 | 19,111.93 |
| Waiting at quay, ticks | 434 | 625.92 | 507 | 1,600 | 2,264 |
| Reservation to loading, ticks | 434 | 1,198.39 | 1,232 | 2,016 | 2,536 |

**Campaign simulation.** From tick 38,637 to 100,000 of the extended
replay, 61,347 timed calls to `Replay::step` averaged 1.448 ms. The
median, 95th, 99th and maximum were 0.229, 3.094, 27.599 and 290.859 ms.
This excluded steps in the command helper, the twin and save encoding.
Peak process RSS was 14,904 KiB including those activities. The release
compiler and DOSBox were active during this run. The maximum exceeded
a 125 ms step budget. These wall times do not isolate the cause.

**Frame pacing.** On the X270, the benchmark restored the coin voyage
at 81,138 before each rate, with 63 player workers and 65 and 75 rival
workers. The camera started at headquarters and moved seven pixels
per frame. The logical image was 854 × 480 with sharp scaling to
1920 × 1080. Each sample excluded 12 warmup frames and measured 240
frames. The low is the reciprocal of the mean of the three slowest
frames. Debt counts outstanding whole simulation ticks.

| Output | Speed | FPS | 1% low | Median ms | p95 ms | p99 ms | Worst ms | Tick p95 ms | Peak debt | RSS KiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Xvfb MIT-SHM | 1× | 44.46 | 17.35 | 21.112 | 37.005 | 50.921 | 69.146 | 0.791 | 0 | 116,668 |
| Xvfb MIT-SHM | 2× | 43.39 | 13.45 | 20.947 | 43.619 | 65.533 | 86.361 | 3.197 | 0 | 118,712 |
| Xvfb MIT-SHM | 4× | 49.14 | 17.01 | 19.649 | 31.988 | 45.737 | 79.365 | 1.203 | 0 | 118,716 |
| Xvfb MIT-SHM | 8× | 46.59 | 16.57 | 20.536 | 35.102 | 50.945 | 78.417 | 1.542 | 1 | 118,716 |
| Intel OpenGL | 1× | 59.36 | 34.50 | 16.758 | 21.347 | 27.107 | 31.128 | 2.557 | 0 | 185,272 |
| Intel OpenGL | 2× | 59.02 | 24.40 | 16.715 | 20.493 | 28.593 | 61.207 | 1.219 | 0 | 185,904 |
| Intel OpenGL | 4× | 58.50 | 22.00 | 16.641 | 22.542 | 42.205 | 51.007 | 1.373 | 0 | 185,904 |
| Intel OpenGL | 8× | 58.89 | 24.32 | 16.669 | 24.086 | 34.054 | 46.893 | 0.998 | 1 | 185,908 |

The hardware trial used Mesa on the X270 Intel HD 520 render device
through isolated headless Sway and Xwayland. The 1920 × 1080 client
reported OpenGL. Neither this run nor the Xvfb comparison measures
latency through a physical XFCE desktop. Both measurements precede
the trade editor.

## Further automatic service and recovery

A branch at tick 165,000 refused grain and water at all four harbors
from 165,121. The ship retained two grain and one water. Opening
(40,46) from 168,001 allowed discharge at 168,190. With all four
admitting again, a load left that harbor for the brewery at 170,078.
The mainland road was cut at 179,001 and restored at 183,002. A ship
departed at 184,350. Demolishing (8,36) at 190,001 left a cargo
of one grain and three water at sea. It arrived at 190,122.
The player could place the replacement on the same road at 192,301.
It had reopened by 198,000 and service resumed at 198,302. Production
went from 102 beers by 196,000 to 134 by 218,000. The warehouse
contained 133. The driver checked inputs and beer against production,
consumption and destruction every 100 ticks. Restored twins agreed over
166,000–168,000, 188,000–189,000 and 204,000–215,000.

A separate native mouse run from the demolition checkpoint built the
replacement, followed the fleet and inspected the island brewery at
74% productivity. F2 saved a private slot with three grain and one water
on Mars at 212,088, CRC32 `f5e790aa`. F1 restored that tick. The register
subsequently showed the empty hold at the receiving port.

## Player-defined trade

[Player guide](M013_TRADE_ROUTES.md) · [Gold and synthetic evidence](M013_TRADE_EVIDENCE.md).
The following are distinct continuations of the private Chapter IV fixture.
All building, road, trade and expedition orders in these campaign runs
use the player command path. The external replay drivers inspect stock
and map data to select sites and check accounting. They do not inject
stock, territory, actors or script changes.

### Window and input coverage

* An 854 × 480 X11 mouse session from four completed ports selected
  **Schiffsregister**, **Handelsrouten**, (8,36) and (40,46), clicked
  **Eisenerz**, selected five and full loading and assigned Neptun.
  The register showed the five ore underway. This was the development
  executable. On the release build an isolated 1920 × 1080 fullscreen
  X11 client with 854 × 480 logical pixels used the fifth harbor instead.
  Select (14,101), click unrestricted ore under **Rückreise**, then set
  fish to three, ham to one and bread to one under **Hinreise**. Assign
  Neptun. The underway hold was retained. The comparisons include
  these actual fullscreen captures.
* The [native mouse test](../src/render/interface/trade/tests.rs) renders
  installed art at 854 × 480, 800 × 600 and 1920 × 1080. The last size
  is a renderer surface. It drives press and release, hover, cancellation,
  disabled states, page changes, two assignments, policy changes, editing
  both ports, pause, release, reassignment, deletion, register navigation,
  window movement, folding, edge clamping and right-click dismissal.
  These tests use interface input events and individual game steps.
* Separate native input runs from tick 38,637 showed Neptun waiting
  with 12/40 at 41,815 and leaving with 40/40 at 48,619. The cargo
  was one sword, six beers, fifteen iron bars and eighteen gold.
  On a different branch Apollo left with forty helpers. The loaded
  register shows sixteen, sixteen and eight icons on three rows.
  These image checks use the campaign continuation, without seeding
  cargo. The full mixed 20/15/5 shipment is a synthetic test.

### Orders, accounting and recovery

| Continuation | Result |
|---|---|
| Before demand | Start at 22,845 with the new harbor and no workplace. Helpers and the first board were on board at 23,555. Full loading completed at 25,227 with two helpers, five boards and four stones. The ship discharged at (40,46) at 25,931 and returned empty. |
| Two ships per route | At 165,001 create a service from (8,36) to (40,46) and order five ore with full loading. Assign ships 0 and 1. Supply (39,35) with up to three grain and three water, returning unrestricted beer, with ships 2 and 3. |
| In-flight edit | Neptun loaded from 165,888 and sailed at 166,938. Changing the limit to three at 166,939 left all five aboard. Later departures used three. Switching the policy to take available cargo after 12,500 ticks cleared the remainder. By 179,000 all 33 original ore had reached the island. |
| Interruption | Pause and resume the brewery route at 181,001 and 183,001. Cut the road at 192,001, reconnect at 196,002 and destroy (8,36) at 202,001. The loaded ship reached the brewery at 202,774. The routes retained their assignments. Order a replacement at 204,101. A ship left the brewery with thirteen beer at 209,009 and arrived at 209,761. |
| Congestion | At 215,000 no grain remained at the brewery. Goods IDs 4174, 4176, 4180 and 4181 were physically on flag 25 with ages over 10,000 ticks by 220,000. Water kept taking the road. With partial loads, cumulative beer went from 111 to 125 by 255,001 and 138 by 265,000. An independent branch changed just the outbound policy to full at 215,001. In 40,000 ticks production reached 164. The maximum age of goods destined for the dock went from 5,440 ticks to 126. |

Round trips through the native writer and reader matched at the first
partial load, departure, delivery, return shipment, edited destination
quantity, pause, road cut, port loss and replacement. The first four
also compared 250 further steps. Cargo unloading is an atomic dock
event. The physical items can be saved on either side. The campaign
driver matched ongoing twins over 185,000–190,000 and 215,000–225,000.
The final segment resumed at 245,000 following a host process
interruption. The five-port run below completed without that interruption.

### Developing an iron supply

Start again from the working brewery at 165,000. Request a further
expedition at the mainland harbor, take the southern course at 167,579
and land at 168,635. The fifth port (14,101) opened at 172,989. Build
a barracks at (16,102) connected to (15,102). Occupation extended the
territory by 179,000. Build an iron mine at (21,100) and join its gate
to (16,103). The normal automatic shipment included a miner and food.
The mine was staffed at 187,000. At 196,003 fourteen iron ore were in
the island store. The mainland HQ still had its original 33.

From 196,004, use the food and ore configuration above. Assign ship 0.
Use ships 2 and 3 on the brewery service. The first eighteen ore left
at 198,938. At 199,994 Neptun discharged them and took fish south.
No maritime orders were issued for the first 35,000 ticks after setup.
At 231,003 the mainland harbor held 50 ore. Then add ship 1 to the
mining service. This branch ran to 296,003, more than three simulated
hours. The fleet made 30 loaded ore crossings with 80 units in total.
All four ships were observed loaded concurrently. Production reached
264 beer. At the end the mine reported no food. The ships waited for
useful cargo. Actual finite stocks determine how long the mine works.

The release driver took 94.30 seconds including restoration, logging
and two 10,000-tick continuation comparisons, with peak RSS of 15,788
KiB. Checks every 100 ticks accounted for grain, fish, ham, bread,
water, beer and ore with production, use and demolition losses. Restores
matched over 206,003–216,003 and 243,003–253,003.

**Developing the mainland during service.** Resume the mining branch at
216,003. Place a mill at (21,28), linked to (19,29), then a bakery at
(23,29), linked to (21,29). Both were staffed at 221,003. The only
orders on this branch were those two sites and their roads. Neptun
kept its original two-way service alone for 100,000 ticks. Bread joined
the southbound provisions at 223,226. Two ore were aboard on the way
back at 224,282. The last ore left at 264,410. By 266,003 all 96 units
of ore were at (8,36) and the mine reported exhausted. Food continued
to travel south under the explicit order. The player can suspend that
leg or develop another mine. At 316,003 production totals were 219 flour,
226 bread and 292 beer. The initial flour supply contributed to the
bread count. Checks included flour and the other seven goods above.
A restored twin matched over 256,003–266,003. The route continued for
over 48,000 ticks from the last mainland construction order to the last
loaded return, more than an hour of play at 1×.

### Repeating the route checks

The private inputs are optional. The first is a copy of the supplied
save, the second is a four-harbor continuation with free ships. The
window test can write private frames to an optional empty directory
specified by `S2_ROUTE_FRAMES`. Do not point it at the checkout.

```sh
export S2_DATA="$HOME/Games/siedler2"
export S2_SEAFARING_SAVE="/private/copy/slot-10.s2rs"
export S2_TRADE_SAVE="/private/copy/four-ports.s2rs"
cargo test --release --locked --lib miss203 -- --ignored --nocapture
cargo test --release --locked --lib render::interface::trade::tests -- --include-ignored --nocapture
cargo test --locked --lib ships::freight::trade::supply
S2_MARITIME_SOAK=1 cargo test --release --locked --lib sustained_iron_ore_route -- --nocapture
```

### Release smoke test with the live editor

The rebuilt release at 854 × 480 fullscreen on an isolated 1920 × 1080
X11 display loaded the external checkpoint at 165,888. Open the register
through the main selection and watch the one ore become two. Save and
load through F2 and F1. In **Handelsrouten**, choose **Hinreise** and
**Verfügbare Waren laden**. The partly loaded ship leaves immediately.
Save and load again, click the locator and open the route editor. Select
the field under the ore picture and press minus four times. **Hinreise
bis 1** and **Ladung 2/40** remain visible together until discharge.
Run to the coast and pause after arrival. Save and reload, click the
destination button, dismiss the windows with right-click and open the
harbor. Its inventory contained both ore. Its **Handelsrouten** button
led back to the two services.

| Private round trip | Tick | Payload CRC32 |
|---|---:|---|
| Loading | 166,185 | `42dda891` |
| Underway | 166,394 | `b5172a00` |
| Empty after arrival, paused | 167,091 | `3f3034e0` |

The rebuilt library also restored 78 private checkpoint inputs, including
60 v12 inputs. Each was saved, decoded, advanced alongside the first
restoration for another 127 steps and compared by simulation checkpoint.
This count includes repeated checkpoints under different file names.

## Verification of the combined release

The following ran in the shared checkout after both route amendments.
The game and benchmark used isolated user state, configuration and
a disposable display. The installation tests used German Gold,
the external soundfont and private copies for S2_SEAFARING_SAVE,
S2_STRANDED_SAVE and S2_TRADE_SAVE. Some earlier compilations were
interrupted by the host. The counts below are from completed runs.

| Command or suite | Result |
|---|---|
| `cargo fmt --check` | Passed |
| `cargo clippy --all-targets --locked -- -D warnings` | Passed |
| `cargo test --locked` | 327 passed, 116 ignored |
| `cargo build --release --locked` | Passed, native X11 smoke above |
| `cargo test --release --locked -- --include-ignored --nocapture` | 365 library, 49 application, 28 installation and one routing case passed. No failures. |
| Release examples | campaign, delivery, economy, replay, routing, timber, viewport and baseline passed. The 100,000-tick chapter II example also passed. |
| Roman IV regression | From tick 6,733, the four-port test received stone by 62,738 and ore by 64,875. |
| Synthetic dedicated freight | 100,000 ticks with three simultaneously loaded ships. The stores received 9,600 ore, 4,080 coal and 480 boards. Restored continuation and conservation passed in 0.309 seconds. |

Tests gated on separate personal saves for soldier occupation, dispatch,
defeat and the Roman III occupation case returned early. Their input
branches are outside these results. The actual slot 7 and slot 10 files
and their metadata matched the private baseline copies byte-for-byte.
The private gallery has 36 comparison pairs, 36 mouse views, 16 trade
editor views across three sizes, 20 silent films and 19 checkpoints.
The display links, save CRCs and H.264 stream metadata were checked.
The footage with scripted camera movement uses the native renderer.
The deployment target remains the local release executable.

The combined release reran all seven extended stress cases successfully
in 138.12 seconds, including the dedicated route. The same mill fixture
again ended with 1,459 deliveries and zero 2,400-tick stalls.

**Final hardware trial.** Repeat the earlier Intel OpenGL frame command
with the private bread-and-ore continuation at 223,226. It has five
harbors, four ships, two player routes and 84 human and 67 and 74 rival
workers. This uses the isolated Xwayland display and the same 240-frame
pan for each rate. Individual slow frames remained visible at 4× and 8×.

| Speed | FPS | 1% low | Median ms | p95 ms | p99 ms | Worst ms | Tick p95 ms | Peak debt | RSS KiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1× | 59.13 | 30.12 | 16.786 | 21.855 | 28.280 | 37.745 | 0.495 | 0 | 185,932 |
| 2× | 59.22 | 30.21 | 16.560 | 20.846 | 25.713 | 47.850 | 0.785 | 0 | 188,116 |
| 4× | 58.83 | 22.75 | 16.726 | 21.197 | 42.766 | 45.530 | 0.858 | 0 | 188,116 |
| 8× | 56.54 | 18.72 | 16.906 | 25.050 | 41.609 | 60.329 | 2.268 | 1 | 188,120 |

The [26 December presentation follow-up](M013_SEAFARING_PRESENTATION.md)
repeats this route workload with the Landkarte closed and open and
checks the national harbor animations.
