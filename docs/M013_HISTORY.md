# M013 economic overviews and history

The simulation owns one history per settlement. A player can open a graph
for the first time hours into a game and inspect the same samples as a
player who left it open. Changing a graph, its time scale or the visible
players never schedules work, advances the clock or consumes randomness.

## Verified original behavior

Paths in this section refer to the reconstructed Blue Byte tree.

| Evidence | Finding |
| --- | --- |
| `game/trans.cpp` 72–77, 162 and 1103–1165, `include/playerst.hpp` | The frame starts at 1, advances before periodic work and wraps at 11,520. Every active player is sampled on the due scales, shortest first. Each holds 40 samples. |
| `game/playerst.cpp` 359–420, `PlayerStats` and `PlayerStatsShift` | Sample zero is the newest. The first scale groups production by carry group and clears the interval. Each coarser scale adds the four latest rows of its predecessor, including the row just written, with a ceiling of 65,535 per group. General values are fresh observations at each boundary. |
| `game/statswin.cpp` 356–389 and 891–923 | The right edge is newest. Goods scale to the enabled series. General statistics compare active players. Productivity has an upper bound of 100. |
| `game/playerst.cpp` 78–177 and 204–279, `game/trans.cpp` 798–817, `game/missions.cpp` 236–254 | Initial stocks count toward holdings. Initial production counters are cleared. Coins increase accumulated gold on acquisition. Spending them does not reduce it. Gold ore is a separate ware. |
| `game/aimer.cpp` 305–421, `game/buildings.cpp` 884–896 | Gathering and indoor production credit output as the goods are produced. Storing or handing off the same ware cannot produce another unit. Donkeys are personnel. |
| `game/buildings.cpp` 283–297, 557–560, 1482–1483 and 2661–2662, `game/statswin.cpp` 523 | The HQ starts as a completed building. Starting a site and finishing it affect separate counters. The overview gives completed buildings first and sites second. Capture transfers a completed building between owners. |
| `game/gametabs.cpp` 101–106 and 129–162, `game/houseaimer.cpp` 153–154 | The producer chart and the underlying productivity update are separate. The graph averages the existing rates once per completed producer **kind** represented, with integer truncation. Multiple mills have one vote together. A site has none. The shipyard is in the chart. The iron smelter and donkey breeder are absent. |

At 8 Hz the four graph spans are 15 minutes, 1 hour, 4 hours and 16 hours.
Their sample periods are 180, 720, 2,880 and 11,520 ticks respectively.
The first boundary is tick 179. Tick 11,519 updates all four. Playback
speed and pauses affect only when a player reaches those ticks.

The installation regression reads the German Gold `S2.EXE` at runtime.
It checks chart membership against the 20 kind IDs at file offset
`0x1cb480` and independently groups physical output using the last byte
of each five-byte entry at `0x1cb4b8`. These checks establish agreement
with the installed data. They cannot establish pixel or timing parity
with a live DOS session.

## Native accounting and persistence

- `src/logistics/history.rs` collects interval output through the production
  paths in `fields.rs`, `forestry.rs` and `industry.rs`. `Replay::step`
  triggers the census on simulation boundaries, even in a headless game.
  At a boundary a single census per player supplies every due scale.
- `Replay::overview` reads stores, active workers, reserves, building
  buffers, pending output, sites, completed buildings, garrisons, travel,
  battle and expedition records. Reserved goods remain in stock until
  dispatch. A temporary warehouse porter creates no extra person. The
  headquarters has its own category. Census work follows the settlement
  records without scanning the terrain grid. Display caches stay outside
  checkpoints.
- The eight comparisons measure territory, finished buildings, personnel,
  goods, strength weighted 1–5 by soldier rank, cumulative coins, average
  productivity and melee victories. Cumulative coins use physical coins
  plus coins consumed and lost. Ownership of a captured post follows its
  occupier. The assets held by an economy follow the native stock records.
- The v8 native save extension writes the history of the local economy
  followed by each opponent in roster order, including unfinished production
  and cumulative victories. Production or a victory can require v8 before
  the first sample. The v7 per-kind productivity snapshot remains separate.
  Validation checks the roster count, the 40-row bound, time available,
  productivity, victory count and coarse sums. Missing points read as zero.
- Older saves have no graph rows or partial intervals. Continue from their
  existing clock and keep any v7 productivity. The first new interval can
  be partial. Past victories cannot be recovered from aggregate casualties.
  No estimates are inserted for unavailable observations.

## Inference, deviations and unresolved details

- **Inferred behavior.** The reconstructed call to `PlayerKill` in
  `game/army.cpp` 703–716 occurs on a soldier's victory. The native counter
  credits the winning side in close combat. A catapult casualty alone
  awards no melee victory. Further direct DOS comparisons are needed for
  exceptional deaths.
- **Intentional engineering deviation.** Native intervals use 32-bit
  counters and bounded deques. The coarser production ceiling follows
  Gold. At capacity there are 160 rows of 22 four-byte values per
  settlement, or 14,080 bytes of sample values regardless of game duration.
  No duration-dependent replay log or per-render history rebuild is needed.
- **Unresolved timing.** Gold samples after several periodic updates and
  before recruitment, growth, projectiles and AI. Native sampling uses the
  end of the completed settlement tick. A change exactly on that boundary
  may therefore appear one sample earlier or later. No gameplay work was
  reordered for a chart.
- **Unresolved ownership.** Gold's transfer path in `game/buildings.cpp`
  2663–2668 debits and credits stock. A native captured post can still
  belong structurally to its former economy. No synthetic stock or
  production events are created to simulate a missing transfer. Comparisons
  around capture, final defeat and stocks at abandoned posts need direct
  verification.

## Widelands engineering comparison

**Secondary-reference behavior.** Reviewed the local Widelands checkout
at `c5ceba048802cea09929a668f1750eca3ea051f9`. Root `COPYING` contains
GPLv2 and the reviewed source headers specify GPLv2 or later. This review
uses no external implementation, assets or tables. Widelands supplies no
Gold rules, time periods, presentation choices or balance values.

| Widelands sources under `src/` | Technique, trade-off and applicability |
| --- | --- |
| `commands/cmd_calculate_statistics.cc` 28–31, `logic/game.h` 43, `logic/game.cc` 1770–1935 | A simulation command reschedules a sample every 30 game seconds. A shared census can distribute observations to many players in one pass, but visits map fields regardless of occupation. Settlers2-RS uses Gold frame boundaries and the existing per-economy collections. |
| `logic/player.cc` 1722–1777 and 2213–2426 | Event counters separate production from warehouse stock. The save includes unfinished counters and historical series identified by content names. That supports variable rosters. Appending every sample grows storage with session length. Gold's four bounded windows retain predictable storage and allow exact mid-interval resume. |
| `logic/map_objects/tribes/productionsite.cc` 1194–1226, `logic/player.cc` 512–545 | Production-site notifications can inform the owner and AI separately. Type, subtype, time and distance checks suppress near-duplicates by examining queued messages. Search cost can grow with the queue and a broad radius can merge independent shortages. Gold's own event conditions and repeat rules govern the native mailbox. |
| `economy/economy.cc` 444–452, 723–730, 894–984 and 1370–1389 | Requests schedule an economy balance. A generation check discards stale work and pairing rechecks availability. This reduces repeated expensive decisions under bursts but obsolete queued calls still cost time. Measure wake counts, backlog and assignment order before changing dispatch. |
| `ai/defaultai.cc` 232–383 and 7654–7685 | Game-time gates, due times, priorities and bounded batches distribute AI work. Rotating checks limit spikes but deferred decisions and changed ordering can affect outcomes. Gold staggers computer boards by player every ten ticks in `game/trans.cpp` 1171–1179. Gold also gates master work on the low bits of the clock. The free-game planner uses a 40-tick stagger for this intersection. Full master behavior remains approximate. Training-time automatic speed control has no role in native replay. |

For large single-player sessions, separate the cost of the 180-tick
census from AI turns, ordinary economy work and UI refreshes. Compare
peak ticks at a four-scale boundary with ordinary ticks and check each
player's results after a restore. No Widelands performance measurements
or equivalence claims are implied.

## Focused regression

Run `cargo test --locked --lib history::tests` for synthetic cases.
With the installation root in `S2_DATA`, run
`cargo test --locked --lib history::tests -- --ignored --nocapture`.
The installed AKARTE07 economy advanced 23,039 ticks, crossing 128, 32,
8 and 2 sample boundaries. At every boundary the grouped production
matched the independent differences of lifetime output. The test checks
live holdings and sites, restores after a nonempty partial interval,
compares subsequent samples and ends with identical full checkpoints.
