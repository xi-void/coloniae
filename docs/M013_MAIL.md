# M013 • Post and settlement notices

## Player access

Use **N**, keypad **4** or the fourth toolbar button to open **Post**. The number counts all retained letters. The envelope changes when a letter arrives while the window is closed or rolled up. Opening Post clears the alert and selects the newest letter. The five buttons select **Alle Briefe**, **Militärische Briefe**, **Briefe der Gelehrten**, **Wirtschaft** and **Divers**. The campaign notebook recalls the current objective when available.

The four arrows move to first, previous, next and last. Keypad **−** and **+** step through the active list. The arrow to the point, **G** and **Enter** jump to the recorded place. **B** returns to the previous view. Letters without a location have no jump button. The wastebasket or **Delete** removes the selected letter and selects the last remaining letter in the filter. Right-click dismisses only this window. These controls share the existing desktop, stacking, help, title drag and roll-up behavior.

## Verified original behavior

All Blue Byte references below are relative to the reconstructed `sources/` tree. Event names identify the relevant call sites. The German installation supplies the text, bitmaps, palette, font and sound data at runtime.

- `game/mailbox.cpp` lines 33–87, 125–181 and 193–310 define the topic and sound mapping, human recipients, persistence, duplicate attack check and eviction of the oldest of 20 letters. All topics refer to the same chronological history. Ordinary exhaustion belongs to miscellaneous. The economic category is for the emergency program.
- `game/desktop.cpp` lines 349, 600, 665, 934, 1037–1055, 1079 and 1634 define the toolbar button, shortcuts, unread icon, count, sound, opening and unfolding. `include/sound.hpp` assigns 60 for occupation and capture, 64 for other audible letters. Building permissions arrive silently. The desktop consumes the most recent pending cue.
- `game/postwin.cpp` lines 69–117, 129–216, 236–421 and 462–644 define the 252 × 284 frame, filters, navigation, deletion, location jump, 230 × 162 scroll, building and ship pictures, time and counter. `game/controls.cpp` implements CANVAS::Center, Write and Lines. Letter time is elapsed simulation ticks divided by eight. `game/missionwin.cpp` and DESKTOP::ToggleMission distinguish a non-pausing reminder from the campaign diary.
- `DATA/IO/IO.IDX` and its data archive supply the scroll, buttons, full military icon and objective portrait. `DATA/TXT/ONGAME.GER` entries 450–495 and `NAMES.GER` supply labels and substitutions. The two effects come from `DATA/SOUNDDAT/SOUND.LST`.

| Event | Producer in German Gold | Native event boundary |
|---|---|---|
| Save reminders | `game/desktop.cpp` 39–40 and 1029–1035, `game/gamefile.cpp` 379–381, `game/postwin.cpp` 194, 361–367 and 490–494 | Once each at 14,400 and 28,800 unsaved ticks. The letter offers the save dialog via io156. |
| No more stone or fish | `game/buildings.cpp` 1872, 1977 | Existing terminal search failure in `logistics/fields.rs`, before marking the building exhausted |
| Coal, iron, gold or granite exhausted, dry well | `game/buildings.cpp` 2180, 2227 | Failed extraction after worker and input checks in `logistics/industry.rs` |
| Resource found | `game/aimer.cpp` 366–387 | A positive survey in `logistics/campaign/field.rs` with no sign of that kind in rings 1–4, including across map seams |
| Store ready, military post or lookout occupied | `game/buildings.cpp` 1528 and `game/houseaimer.cpp` 130, 149 | Store opening or worker arrival in `logistics/stores.rs` and `forestry.rs` |
| New building permission | `game/events.cpp` 304–307 | Campaign event activation in `logistics/campaign/mod.rs` |
| Attacked, hit, lost, captured, lost land | `game/army.cpp` 989, `shots.cpp` 71, `buildings.cpp` 2639, 2818, 2865 and `owner.cpp` 688 | Defender engagement, artillery impact, conquest and territory recalculation in `logistics/campaign/{army,territory}.rs` |
| No shipbuilding space, vessel ready, expedition ready or landed | `game/buildings.cpp` 2261, `aimer.cpp` 439, `ships.cpp` 589, 680 | Shipyard shore selection, launch, completed loading and arrival in `logistics/campaign/ships.rs` |

No sender was found for a woodcutter without nearby trees or a scout revealing ordinary terrain. A scout staffing a lookout is a distinct event. Temporary inactivity, missing tools, workers or food, full flags, failed paths and occupied targets do not by themselves imply depletion. Existing permanent exhaustion suppresses repeat letters even after deletion. A new building can exhaust separately. A geologist can report again once nearby matching signs expire. Attack suppression lasts while an attack letter for that place remains in the queue. No generic timeout is applied.

## Native implementation and intentional deviations

`src/logistics/mail.rs` stores small value records with monotonic IDs, original tick, kind, place, building type and builder. A single queue suffices for all filters. No sender runs a per-tick world scan for mail. Records survive demolition and moving vessels. A jump targets the historical location. Selection is by ID so eviction never leaves a dangling reference. A held press cannot delete a replacement letter.

The visible alert is a persisted acknowledgement boundary. Ordered read and delete commands target stable IDs. An acknowledgement cannot consume an intervening arrival. Native v8 saves retain the queue, serial, acknowledgement and pending commands. Older formats start with empty mail. Resume validates chronology, serials, resource and building codes, bounds and coordinates. UI filters, cursor position, window state and the audio playback cursor stay local. The host synchronizes playback on load to avoid sounding old mail. New cues coalesce per logical step, which can differ from DOS idle polling at high speed. The native keyboard and mouse defer modifications while paused.

**Secondary engineering reference.** Widelands `c5ceba048802cea09929a668f1750eca3ea051f9`, GPL-2.0-or-later headers, `src/logic/message_queue.h` and `src/logic/player.cc` lines 466–537 separate the player's queue from local playback. Stable IDs and command-based deletion work well for deterministic saves. Its type, subtype, time and distance suppression handles repetitive events but would suppress distinct Gold notices. Removal callbacks bound the lifetime of object-specific notices but would lose Gold's historical locations. The Rust implementation uses Gold's own suppression rules and copied scalar state. No external implementation code was reused.

RttR `s25client` at `ae98f3f488e688a8d0826e9306087fd374a3c23e` uses a bounded array and observer callbacks in `libs/s25main/postSystem/PostBox.{h,cpp}` (GPL-2.0-or-later). This decouples notification consumers, but indices change after deletion. Native commands use persistent IDs so a delayed click can never target another letter. See the [comparison and provenance notes](RTTR_COMPARISON.md).

## Evidence and remaining limits

- **Observed.** At 640 × 480, the empty campaign Post in DOSBox and a native capture agreed at every one of the 71,568 RGB pixels in the rectangle starting at (194, 98). A fingerprint of the empty scroll is asserted in the installed interface test. Captures and the local interactive save remain outside the repository.
- **Automated verification.** The focused tests cover all four mine types, fishery, quarry, well, missing food or workers, nearby geological finds, scout silence, lookout, all four military posts, capture and ship events. They exercise retention, invalid records, suppression, acknowledgement, pending deletion, restoration after demolition, pointer and keyboard commands, stale presses and camera jumps. An installed effects test mixes cues 60 and 64 into nonzero PCM. That test makes no claim about physical speaker output.
- **Inferred or unresolved.** Native territory recalculation batches changes. It attributes a net human loss to new opposing influence that actually claimed previous human cells. Simultaneous gains, multiple claimants and contested borders may differ from Gold's per-building accounting. Shore rejection occurs at the native ship order rather than the later DOS production attempt. Multiple permission bits in one event follow the native bit order. Populated letters and their timestamps, portrait and objective text have no matching pixel comparison yet.
- **Deferred senders.** `game/orders.cpp` 356 and 398 post emergency-program transitions. The native economy lacks the corresponding board and stone reservation program. The economic filter remains available without fabricated warnings. Gold's unused message kinds 2, 3 and 6 have no verified sender.

**Host save reminders.** For a running interactive game the host counts completed
simulation ticks since start, load or a successful manual or automatic write.
It checks after the autosave attempt. Changing a preference or failing to write
cannot postpone a reminder. At each threshold the host stamps a separate mail
command for the following logical step. A recording must include this command
like a read or delete. A headless replay never polls a directory or infers whether
a disk write succeeded. At a successful manual or automatic slot boundary
remove only save reminders and their pending commands, including from the
snapshot. Keep other mail, read progress and serials. To reproduce a host
session with saves, apply the same successful boundaries. Plain replay
captures keep all mail. The host starts a fresh interval on load. The button opens Save and writes
nothing until the player chooses a slot. Gold clears its timer before the
actual file write. The native reset happens only on successful replacement.

**Observed on native X11.** AKARTE07 produced iron and coal depletion letters
at ticks 10,605 and 33,069. Both survived a restart after 50,000 ticks.
The location arrow followed each original mine even when changing
selection. In a separate accelerated session without a prior save the
30-minute notice displayed 0:30:00. Its button opened Save and choosing
a row wrote a temporary checkpoint. The one-hour threshold is covered by
a clock test. This does not establish a DOS pixel match for populated letters.
