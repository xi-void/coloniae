# M012 field expeditions

## In play

Open the action window of an ordinary flag on your land. Connect it by
land roads to an available warehouse. The geologist surveys nearby sites.
The scout looks for unexplored ground and keeps exploring beyond the
road network. A working store's own flag does not offer these buttons.
The flag is the center of the search. There is no separate target picker
or switch between water and minerals.

A stored specialist can leave without another tool. Training at dispatch
uses a helper and one unreserved hammer for a geologist or a helper and
one unreserved bow for a scout. Send consecutive orders from the same
flag while a worker is leaving. The 16-frame order phase rechecks the
source, route and stock. A busy exit defers the request. An ordinary
order with no supplier at that phase lapses. Issue a new order after
reconnecting or replenishing. Pause freezes this process. See the
[dispatch trace](M012_DISPATCH_EVIDENCE.md) and [UI audit](M012_UI_AUDIT.md).

For a reproducible survey on **AKARTE07**, start from the HQ flag at
(13,52). Build west three steps, southwest three steps, and west two
steps, ending each road with a flag. Send a geologist to (6,55) near the
coal. From the HQ flag build east three steps. Send another geologist to
(16,52) for the meadow. The automatic route may take a different alignment
from this manual example. In the first Roman mission, try a connected flag
two steps southeast of the HQ flag to observe a scout.

## Evidence and implementation

The following references are relative to the read-only reconstructed
German Gold source tree. They describe the original behavior. The native
implementation is in `src/logistics/campaign/field.rs` and
`src/logistics/campaign/territory.rs`.

| Evidence | Native behavior and confidence |
|---|---|
| `game/actwin.cpp:383–410,655–656,1105–1116`, `game/sites.cpp:842–854`, `game/gametabs.cpp:312,318` | High. The two flag controls order professions 21 and 27. The helpers use hammers or bows. Old diagnostic survey commands can still target the HQ flag to preserve M009 replays. |
| `game/aimer.cpp:165–202,251–264`, `game/mapaimer.cpp:352–356,376–382,418–426` | High. Travel to the ordered flag, search around it, then return to the flag and seek storage. The geologist makes up to 15 attempts. A candidate occupied on arrival can cost an attempt without producing a sign. Scout targeting continues while there is reachable unknown terrain. |
| `game/buildings.cpp:128–135,1807–1844,2008–2056`, `game/random.cpp:96`, `game/sites.cpp:782–793` | High for the ring search. Start northwest, step in six directions in order, and stay on the original continent. Sample up to 20 candidates within radius 12 for signs, or 3 within radius 15 for scouts. Use one gameplay RNG draw modulo the nonempty list length. A passable road node can accept a sign. Flags, trees and existing signs cannot. |
| `game/mapaimer.cpp:544–559,652–665`, `game/owner.cpp:1307–1332,1373–1462` | High for radius four on a scout's actual off-road steps. The engine remembers explored nodes. There is no remote reveal at dispatch or target selection. Territorial boundaries do not become walls to scouts. |
| `game/aimer.cpp:326–397`, `include/map.hpp:299–327`, `game/owner.cpp:293–303,464–477`, `game/objpics.cpp:77–78,138–139` | High for ordinary deposits. Read the current resource byte after digging. Mountain results distinguish iron, gold, coal and granite. All-meadow or all-desert groundwater yields water. A depleted resource gives an empty sign. Amounts 1–2, 3–4 and 5–7 select three strengths. Water has one picture. Use shape 680 plus three times the kind plus strength, with shadow 699. No extraction occurs. |
| `game/owner.cpp:365–454`, `game/trans.cpp:1109,1166` | High for row cadence. Starting at 12, decrement on each visit of the field growth row and remove on the visit after zero. The first visit is aligned to the row, subsequent visits are 768 simulation ticks apart. Reuse the grain growth scheduler. |
| `include/romanim.hpp:44–45`, `game/figures.cpp:420–449`, `game/mapaimer.cpp:218–222`, `game/anims.cpp:138–167`, `game/sfx.cpp:36,61,87` | High for the installed Roman scripts. Compile dig and find at 3507 and 3617 from the external `DATA/ANIMDAT/ROM_ANIM.DAT`. The two sequences contain 93 and 19 displayed steps. Each advances once per logical tick. The renderer consumes work poses and cues 6, 31 and 57. No art, audio or script data is embedded. |

Every expedition uses the shared worker ID, gate, road movement, inventory
and return logic. Dispatch and interruption are processed in tick order.
A destroyed destination invalidates its assignment even during a dig.
The worker keeps the current step and seeks a reachable accepting depot.
A new flag at the old coordinate cannot claim the earlier assignment.
The site selected for digging is rechecked at arrival and before marking.
Concurrent expeditions reserve different destinations while heading there.

Exploration and current observers are separate. Permanent exploration
continues to drive terrain and mission triggers. Live observation disks
include friendly posts, occupied lookouts, scouts and ships. Overlapping
disks are counted, so one scout leaving does not erase another observer's
view. Changed disks update the live index. The index is derived again on
load. In a standalone settlement the pre-existing open map remains open.
Scouts still record physical exploration separately from their destination.

### Compatibility

The [v5 extension](NATIVE_SAVES.md#pending-specialist-requests-v5) adds
waiting orders. The v4 record stores active assignments, script positions, remaining
steps and sign records. On restoration, each ID must correspond to one
expedition worker, the flag and profession must agree, and coordinates,
step adjacency, counters and sign bounds are checked. The M009 campaign
party and simple sign fields are retained for reading older saves only.
Migration keeps actual position, profession, flag and completed attempts.
Legacy signs had no size or expiry. They resume at minimum size with a fresh
lifetime. Old wait counters and return paths are replanned. Migration never
withdraws a second worker. Old runs with active expeditions therefore need
not match the historical simulation tick for tick.

## Intentional differences and remaining questions

* The old native implementation selected the nearest candidate, allowed
  overlapping targets, left signs indefinitely and used an independent
  16-tick walker. The current implementation uses candidate sampling and
  normal slope-dependent worker travel. Native dispatch separates player input,
  stock selection and departure. Exact Gold priority aging, competing
  requests, path cost ties and harbor forwarding remain unverified.
* The bounded native field search filters inaccessible candidates and
  reserves active targets before the random choice. Its 48-step limit
  accommodates detours between opposite sides of the search disk. Exact
  Gold detours, waits on blocked cells, simultaneous choices and fallback
  when the entire candidate batch is unreachable remain unverified.
* Gold's stale target during a dig is described in `game/trans.cpp:319–323`.
  Keeping the actor and abandoning the invalid job is deliberate. Signs
  remain nonblocking overlays and are cleared if the site becomes occupied.
  Contradictory resource and terrain combinations show an empty sign instead
  of treating raw ore bits as a valid picture index.
* Gold stores partial triangle sight. Native exploration uses nodes and
  the existing partial-face approximation. Restricting live enemy detail
  to current observers is a native safeguard. Ship live sight uses three
  nodes even where the existing landing reveal remembers six. Exact fog
  boundaries, national animations, cue timing at higher playback rates
  and matched off-road DOS movement remain unverified. Campaign
  discovery flags and nearby duplicate suppression do not constitute a
  complete geological mailbox.
* The [pinned RttR revision](RTTR_COMPARISON.md#scope-and-provenance)
  is secondary evidence. Its `nofScout_Free.cpp:37–46,85–162` uses a
  randomized walking budget and a radius-16 search. Its
  `nofGeologist.cpp:201–217,300–333` uses reservations and a different
  variable-radius candidate set. The native code uses the Gold radii
  and limits. Neither RttR source nor the durable-sign extension is included.

## Reproduction

Run `cargo test --locked --lib logistics::campaign::field::tests` for the
synthetic cases. With `S2_DATA` pointing to the German installation, run
`cargo test --locked --lib logistics::campaign:: -- --include-ignored`
for both synthetic and installed checks. These are native tests against
the installed inputs. They do not execute DOS code.

The focused M012 run passed all 19 campaign tests, including eight new
synthetic expedition tests and two installed field tests. The AKARTE07
scenario verified coal and water signs, untouched resource bytes and all
three script cues. The Roman chapter I scout reached its requested flag
before expanding exploration. The first save after new sight and its
restored continuation matched exactly. The original MISS200 geology
regression now includes the dig animation and checks 15 signs and four
geologists back in storage after 5,000 continuation ticks. A separate
busy-road fixture checks failed attempts when a carrier occupies the site.

### Visible signs

The installed MAP_0, MAP_1 and MAP_2 Z lists encode the 10 × 15
foregrounds as type 4 player-colored sprites. The twelve mineral sizes
start at 680. Groundwater uses 692 and the empty sign 695. The shadow at
699 uses type 7. A first X11 check revealed that the loader skipped these
type 4 records and drew only the shadows. The loader now passes just these
additional map records through the existing color decoder. The installation
tests check all three sets, then compare the occupied pixels of a real
coal and water sign against the loaded graphics on AKARTE07. This is a
native asset and composition check. A matched DOS sign crop is still open.
