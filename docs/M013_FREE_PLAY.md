# M013 · Freies Spiel

## Starting a game

Open **Freies Spiel** from the main menu. **Szenario** opens the map picker. Choosing a map initializes its roster. On *Der Ring* there are four starting places. A check in **Im Spiel?** enables a row, **Anführer** cycles through unused leaders and **Modus** assigns the human to one of the first two active slots. **Spiel starten** requires one active human. The other active players are computer opponents.

| Setting | Choices | Effect |
| --- | --- | --- |
| Spielziel | Kein Spielziel · Besitz 3/4 des Landes · Alleinherrschaft | Play without a score threshold, win three quarters of claimed land or eliminate opposition. |
| Aufklärung | An · Aus | Explore the world or see the whole map from the start. |
| Bündnisse | Jeder gegen Jeden · Mensch gegen Comp. · Volk gegen Volk | No allies, computers together or teams by nation. |
| Waren im Lager | Wenig · Normal · Sehr viel | Every headquarters receives the selected installed starting inventory. |
| Anfangsposition | Nach Reihenfolge · Zufällig | Assign valid starts in file order or shuffle before assignment. |

For a quick comparison, click each of the five rules once, starting with the default *Der Ring*. This selects the land goal, full visibility, computer alliance, high stock and a shuffled start. The three other headquarters are visible. Three allied opponents can already meet the land threshold at the first check. Choose **Spiel fortfahren** to continue or **Kein Spielziel** for a longer observation. Use the same game save to compare later runs at the same tick. Choosing a fresh random game supplies a new seed.

## Evidence and implementation

**Verified original behavior** in the reconstructed German Gold game sources and the supplied German V1.51 installation

- `game/gamefile.cpp` header loading and `game/setupmenu.cpp` player controls, `MapLoaded`, `NextCast`, `HasHuman` and `SetPlayers` establish the row count, unique leaders and human-first ordering. The setup page uses 30-pixel row spacing, 20-pixel color swatches, alternating portrait offsets and text and icons from the installed archives. The first active human moves to color zero. Inactive rows leave color gaps.
- `game/settings.cpp`, `include/player.hpp`, `game/aiparams.cpp` and `game/request_master.cpp` associate leaders with nations and computer parameters. The installed executable provides twelve cast records at file offset `0x1c81e0` and four AI profiles at `0x1ce274`. No separate difficulty selector was found on this screen. The native loader decodes the relevant goods, tools, military and attack parameters at runtime. The portraits and national buildings come from the user's installation.
- `game/main.cpp` collects valid start coordinates and performs 100 pairs of random swaps when requested. The first active player takes the first resulting start. `src/assets/free.rs` validates the map header and roster, resolves the cast and constructs an unscripted session. A start can remain in the same position after a shuffle.
- `game/owner.cpp` in `Spread` protects marked ground and lets stronger influence take a weaker cell. *Tor an Tor* has overlapping initial outer influence rings. The older isolated-HQ check rejected the third start. Free play now allows this overlap while retaining protected building footprints and the shared territory pass.
- `game/settings.cpp` team setup and `Unally`, `game/actwin.cpp` attack eligibility and `game/garrison.cpp` attack orders distinguish human attacks from computer targeting. A valid human attack on a teammate breaks the human player's links with that team. Computer players avoid allied targets. Nearby foreign military buildings still affect occupation threat, including those of allies.
- `game/trans.cpp` selects boards by player every ten ticks. `game/blackboard.cpp` also tests the low three time bits for master work. Together those tests schedule each master every 40 ticks at its original color offset. `game/attack_master.cpp` and `game/mapquery.cpp` provide attack and HQ intervals, strength estimates, target values, chance ranges and selection rules. The free-game scheduler uses this cadence and sends soldiers through the existing military system.
- `game/playerst.cpp` checks teams against all claimed land or opposing building totals. `game/trans.cpp` checks goals when the frame remainder modulo 160 is 159. `game/missionwin.cpp` defines the 240 × 240 end panel with winning portraits and a choice to continue or end. The recorded result never unlocks a chapter or starts a diary.

**Observed original behavior.** Three German DOSBox captures at 640 × 480 were compared with native X11 output for *Der Ring*. The player area (rows 0–218) and controls (318–434) matched pixel for pixel in the default configuration, after cycling all five rules and after further changes to leaders, stock, goal and teams. Regression checks use RGB checksums. The moving pointer and DOS memory estimate are outside these regions. No images or original game data are bundled.

**Intentional engineering deviations.** A new random game receives one host-provided seed at selection. A separate instance of the deterministic generator performs the swaps. Saves retain the seed and options. Loading validates the installed header, cast and profile data against the session fingerprint and rebinds fixed rival military settings. Actual winner and alliance changes survive restoration separately from the initial request. Existing single-settlement saves retain their original scope. The native single-player build omits DOS memory accounting and the second physical mouse player.

**Unresolved uncertainty.** The shared campaign engine models elimination through HQ defeat. Gold checks remaining buildings, so losing a headquarters with outlying buildings can produce different results. A player eliminated in the native engine can no longer order the economy. Target scanning uses deterministic native map order. The existing economic planner, dynamic AI moods, settlement recovery, tactical interception and maritime expansion do not yet have end-to-end equivalence with every Gold master agent. Equivalent opening inventories and working independent economies do not imply identical long-run AI decisions. Exact end-panel visual alignment and continued play after elimination still need direct DOS comparisons.

## Secondary engineering comparison

Widelands revision `c5ceba048802cea09929a668f1750eca3ea051f9` uses subscriptions for territory and building changes in `src/ai/defaultai.cc` and chooses due tasks by game time in `DefaultAI::think`. This can avoid repeatedly discovering unchanged state, with a trade-off in backlog management and the need to preserve pending work and ordering across saves. Settlers2-RS retains deterministic color phases and independent planner records. Any future queue should be profiled under synchronized growth and simultaneous building losses and compared at equal ticks. Widelands is GPL-2.0-or-later per the source header. No code, art or balancing parameters were imported.

## Verification

With `S2_DATA` pointing to the local German installation, run `cargo test --locked --lib free_ -- --include-ignored --nocapture`. The tests cover mouse controls, roster gaps, invalid settings, original map limits, low and high stocks, shuffled starts, victory and defeat, diplomacy and restored continuation. In the seeded high-stock *Der Ring* regression each of the three computers had nine buildings including construction sites after 5,000 ticks. Their active worker counts were 19, 18 and 19. The saved state and a further 512 ticks matched the uninterrupted run. Set `S2_FREE_TICKS` to extend this scenario.

The focused run passed all ten matching tests. All 29 supported scenarios in MAPS3 and MAPS4 started with every configured HQ and ran for eight ticks. The remaining file, *Das Dreieck* (`AKARTE08.WLD`), retains the [existing terrain loader restriction](ARCHAEOLOGY.md). Choosing it cannot start a session until the shifted data is resolved.
