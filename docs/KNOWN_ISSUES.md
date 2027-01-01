# Known issues from native playtesting

## Public Playtest 1

See the [player list](../packaging/KNOWN-ISSUES.txt). A Linux player once
saw the loading picture persist after launching a map in a 1920 × 1080
window until switching fullscreen. Collect the edition, map, GPU, desktop,
S2_PRESENT backend, timing and whether Alt+Enter reveals a running game.
On 1 January 2027 the packaged build cleared the loading image on Xvfb
and on headless Weston with XWayland, using both CPU and OpenGL paths.
Keep this report open until the triggering conditions are understood.
Windows CPU presentation still needs native 10/11 acceptance, especially
focus, monitor scaling and sound. [Verification plan](PLAYTEST_BUILD.md).

[M013 verification](M013_VERIFICATION.md) covers the native changes for G01,
G02, W01 and L01. Matched DOS comparisons remain open. Those four original
reports lacked an exact tick, command trace or saved game. The newer
[fortress report](#l03-fortress-occupation) has a private save.

## M020.1 · External campaigns

The [v1 format](NATIVE_CAMPAIGNS.md) supports classic exploration,
fixed alliances and individual sight. Keep the complete book and map
that produced a save. Even a text edit changes the fingerprint.
Keep mission titles unnumbered. The launcher adds Roman numerals and
fits unusually wide text into the original chapter buttons. Tyrannus II–X
are placeholders. The first map and events are the playable release.
Progress persists across book revisions, while running saves require the
original files.
Validation checks placements and references. Authors still need to play
through their objectives. The [Die Schuhe checks](M020_1_VERIFICATION.md)
exercise story and victory conditions separately from a natural conquest
of all five opponents. Full seafaring and conquest acceptance remains open.

## Upgrading to Coloniae II

When both directories already contain a slot, the [import](MIGRATION.md)
keeps the Coloniae II file. Open the other copy directly with `--load`
if needed. Links and special files stay in the old tree. Pass the real
path to `--visual-pack` for a pack reached through a link.

## M017.5a–e · Sakura review

Artwork provenance review for the [Sakura HUD](M017_5A_SAKURA_HUD.md),
[windows](M017_5B_SAKURA_WINDOWS.md), [stock atlases](M017_5C_COZY_INVENTORY.md),
[window icons](M017_5C_1_WINDOW_ICONS.md) and [construction sheets](M017_5D_ROADS_AND_HELPERS.md)
remains open. Check small lettering at 75%, long custom names, cursor
transitions, road junctions and helper contrast on a physical display.
Winterland and Wasteland still use installed road surfaces. The harbor
control cell is reserved. The real harbor choice uses national building
art. Review disabled and selected controls at fractional interface scales.
Check the [production cross](M017_5D_1_PRODUCTION.md) on a physical
display at small interface sizes. The gears and badge reuse the existing
window and inventory sheets under the same provenance review.
Review the [shipyard selector, coin badge and reading face](M017_5D_2_E_CONTROLS_AND_TYPE.md)
on a physical display. Very close building centers at low camera zoom
can crowd both map rows. Nunito has its own OFL notice. The existing
atlas review remains open.

The [Cozy window baseline correction](M017_5E_BASELINES.md) resolved
the Activity hover shift and passed manual review at 1920 × 1080.

Several content icons, portraits, bitmap fonts and object
previews still require the installed edition. National variations are
outside this pass.

The launcher passed focus and viewport checks on a private X11 display.
Physical desktop and hardware GPU review remain open. The native Gold donkey
breeder still shows the generic output picture. Cozy uses the donkey
shown by the reconstructed handler.

## M017.7 · Cozy browser review

Check VGA text, long names and nearby flags when reviewing additional
art for [the new screens](M017_7_COZY_BROWSERS.md). A valid header or
terrain picture cannot guarantee HQ placement. With the default roster
the community samples Trio.swd and TueranTuer.SWD failed the existing
HQ check. The shifted AKARTE08 layout remains unsupported. Old slots
may lack a screenshot. In-game file dialogs keep their original slot layouts.

## M017.6 · Cozy launcher review

The [bay](M017_6_COZY_MENU.md) is a layered illustration. Four-to-three
desktops keep the mill and lose part of the open water. Review lattice
shimmer at VGA, relief around moving branches and mooring lines, and
the reconstructed sky and dome. M017.7 supersedes the embedded setup
pickers. Choosing a language reloads those resources and may briefly
stall presentation. With a missing or
invalid menu pack the installed launcher remains available. The X270
averaged 56.3 FPS at 720p and 51.3 FPS at Full HD in the first hardware
measurements. Sustained 60 FPS remains open. Profile and language
changes can be slow when the desktop is busy.

## M017.1 · Opt-in visuals and Gold texture alignment

[Cozy](M017_1_COZY_PROFILE.md) covers [Greenland land](M017_2_GREENLAND.md),
[Greenland vegetation](M017_4_VEGETATION.md),
[Greenland surface granite](M017_4B_GRANITE.md) and
[small scenery](M017_4B_1_SCENERY.md). The unnamed 0x11
is provisional. The coverage ledger
counts decoded play bindings and excludes launcher-only screens. The minimap,
Wasteland and Winterland granite, units and parts of the interface still
use installed art. Dense deposits may repeat a variant. The four rows per family
are fixed by node, including on bare ground where a few flowers can
remain at a rock’s foot. Mixed edges without a replacement can show their original strip shape.

Adjacent coastal rocks can repeat the same silhouette. The smallest
decorations lose fine details at overview scales. Wasteland and
Winterland retain their installed scenery. The Wasteland mission ribs,
skull heap, combat remains and animal carcasses remain separate.

The editor labels both palms “Palme”. Their numeric order is verified.
Feather and fan forms are Cozy art choices. Adjacent trees can repeat
a silhouette, especially in densely planted stands. Pineapple has
standing pictures only. Neither an isolated growth demonstration
nor a full sprite inventory establishes that a forester can plant a palm.

[Lava currents](M017_3_DOWNHILL.md) follow local slopes. Highlights
can dissipate where currents meet, and a nearly edge-on slope can
show little motion. Flat pools retain changing heat. The three rare
volcanic variants have synthetic checks only. The installed Greenland maps use
0x10 exclusively for lava. Small vents can be mostly crust.
The [optimized slope](M017_3_LAVA_PERFORMANCE.md) still has a visible
first-draw cost. Cold draws include terrain preparation and building
the shared heat table.

[Cozy surf](M017_3_SHORELINE.md) moves across the fixed gameplay edge.
A border post can stand in the swash. The build cursor, fishing, water
routes and port sites still use the map. A harbour approach, a junction
or a very small feature can retain sharper turns. A change to a coastal
height or visibility can require rebuilding the distance field and
repainting a view.

Terrain variation repeats, especially over large open fields at low
zoom. Individual blooms can be clipped at a map author's patch edge.
Two mature crown variants are supplied. Profile choice is session-only.
A missing declared image rejects the pack. An executable
moved away from its project layout needs an explicit pack directory.

[Physical measurements](M017_1_VERIFICATION.md#meadow-performance-on-the-physical-x270)
track wide-zoom and first-view costs on the X270. Full-color composition
adds memory and bandwidth. The two revised Full HD 100% pan samples
returned 27.8 and 30.4 FPS. The 854 × 480 sample returned 59.4.
The [Greenland comparison](M017_2_GREENLAND.md#physical-x270-results)
shows longer first zoom changes on uncached full-color terrain. The
first Full HD change took about 264 ms in both revised runs. Cached
changes averaged 22 ms in the repeat. Budget for roughly 41 MiB more
resident memory with the expanded pack.
A magnified logical desktop cannot add detail
beyond its selected camera resolution.

[Lossless comparisons](ARCHAEOLOGY.md#m0171--color-and-placement-at-the-roman-camp)
suggest a residual one-pixel horizontal disagreement on two Gold grass
patches relative to aligned scenery. A camera-wide shift would move the
tent and rock off their better alignment. Isolate DOS scan conversion
before changing sampling. The measured display brightness difference
does not establish an error in native palette conversion.

## M016 · Computer economies and combat

See [computer opponents](PLAYER_GUIDE.md#computer-opponents) for the
current behavior. The [M016.1 baseline](M016_1_AI_BENCHMARKS.md) and
subsequent comparisons below describe specific builds. The M016.6
economy can produce recruiting supplies, train soldiers and reinforce
posts. [M016.8a](M016_8A_VERIFICATION.md) replaces the earlier attack
planner. [M016.8b](M016_8B_VERIFICATION.md) adds computer follow-ups
through the [existing dispatch path](M013_FOLLOW_UP_ATTACKS.md).

[M016.7](M016_7_VERIFICATION.md) estimates new territory inside one
observed district. Unseen land, changes in foreign influence and competing
orders can change the eventual gain. A paid site can tie up materials
while a builder is unavailable. Food, mining, recruitment and road
capacity can still limit growth.

In [stage C](M016_7_VERIFICATION.md#limits-and-follow-up) on Roman IV
seed 1234 the first rival lost road access to three
buildings, including an unfinished Fortress. A checkpoint search
found no legal direct repair from the home network. The rival kept
producing, but its territory stopped growing. On the duel map with
the same seed, repeated failed fishing walks dominated terrain search.
See the [checkpoint and search evidence](M016_7_VERIFICATION.md#limits-and-follow-up).

The [M016.7 follow-up](M016_7_RECOVERY.md) recorded an isolated coal
site and a separate shortage of beer in Roman IV. With [M016.8
military supply](M016_8_VERIFICATION.md) both rivals resume recruitment
on seed 1234. Neither has a disconnected site at 300k. The first
rival still exhausts its mines. Seven coal inside the mint and armory
cannot supply the smelter. The second rival had 116 soldiers
in storage and less territory than before. Both rivals protect the passive
human and each other. Offensive performance cannot be inferred from that
surplus. See the [Roman IV comparison](M016_8A_VERIFICATION.md#roman-iv-seed-1234).

The opening attack estimates resistance from at most four pennants.
Large forces can surprise it. It samples nearby assets, cannot forecast
the exact post-capture boundary and can miss a longer approach. A scout
can encounter an impassable coast and return empty-handed. A failed
mission does not schedule another trip. A new frontier can prompt one.
Only trained generals can take part in new computer offensives. This
can delay combat indefinitely if a settlement cannot obtain gold or
connect trained soldiers to the front. That also applies to a hostile
campaign actor with insufficient generals. The [Vier Inseln investigation](M016_8B_VERIFICATION.md)
separates this from diplomatic inactivity. A promising fight can still
end before support arrives. A repair can fail or arrive too late, and a
post can fall again while the new garrison is marching. In the
[final extended matches](M016_8B_REVIEW.md#final-measurements)
19 of 191 retained posts lacked a walking link to a depot. Repairs
were faster but later conquests left more isolated buildings overall.
Long quiet endings persisted on both gold-poor maps. Mean attack CPU
fell, but one late Der Ring review took 129 ms on the X270.

[Free Play siege planning](M016_8C_VERIFICATION.md#results-at-300k)
gives settlements without generals a way to destroy posts. It can
also prevent occupation. In eight extended games bombardment erased
51 conquests, all at the hands of the previous owner. The AI prefers
safer targets when it sees a gun but cannot anticipate later construction.
Total deaths rose and fewer captured posts survived. A retreat can expose a newly
paid site before it fires. The planner can stop an obsolete weapon
but does not dismantle it. Two surviving positions can preclude a
third on a different frontier. A new or unseen ally can still come
under automatic fire. This never ends a treaty. Long quiet endings
and occasional slow planning passes remain possible.

[Counter-siege planning](M016_8D_VERIFICATION.md) estimates which
garrison controls a gun. Other claims, blocked terrain and unseen
posts can invalidate that estimate. Even a successful capture cannot
recall a stone, and a replacement gun can cover the same ground.
Reconnecting the gate can still leave too little time for a soldier
to arrive. Concentrating more generals can open a second front or
increase losses. Destroying a headquarters can strand a settlement
for tens of thousands of ticks without formally defeating it.
In the [reviewed extensions](M016_8D_VERIFICATION.md#results-at-300k),
116 conquests stayed connected but 15 did not. Duel 1234 retained
eight with only one link. The extra early road search has no measured
success outside the existing periodic review. The higher minimum after
two costly routs still allowed repeated losses on Der Ring. The
[short comparison](M016_8D_VERIFICATION.md#results-at-100k) also
lost three openings and six holds overall.

A detached producer can remain in place with paid materials while a
replacement is considered. A friendly entrance can still have no legal
road. The number of open cuts fell across the 48 games, but successful
reconnections took longer on average. A staffed mine can be isolated,
hungry or temporarily stopped. Check receipts alongside counts. The
short-run board, stone and active mine totals and land gained per
stationed soldier fell slightly. The one defeated seat changed games.
New recruits and a separate HQ reserve cannot ensure survival.

Six [private replay comparisons](M016_8_VERIFICATION.md#separate-historical-failures)
also failed on [M016.7](M016_7_RECOVERY.md#separate-historical-failures)
and the [pre-expansion control](M016_7_VERIFICATION.md#historical-private-continuations).
Their historical timings and state checks remain open.

The [barrier correction](CAMPAIGN_BARRIERS.md) supersedes the M016.1
audit's description of an inclusive hex filter on every project. Saved
sites remain in place. Subsequent choices can diverge from old runs.
Direct DOS observation of individual site rejections and a full Roman X
playthrough remain open.

The [Roman X comparison](CAMPAIGN_BARRIERS.md#observed-native-expansion)
exposed a legal quarry with no stone in range. [M016.2](M016_2_VERIFICATION.md)
checks a reachable outcrop and verifies new stone receipts. Existing saves
keep previously ordered sites, including unproductive quarries.

The controller can skip a blocked project and revisit a district later.
It can also look near the supplying depot for workshops. Newly observed ground, a walk
outside the sample or congestion can change eventual productivity. Water
at the coast gives no evidence of fish stock.

The [mandatory grid](M016_3_GRID.md) can strand an off-grid scripted
or captured building, including a post on a rival HQ's different grid.
An apparently open pass may have no complete pair of legal steps.
A mineral sign does not guarantee a compatible mine entrance in range.
A farm needs eight legal perimeter links, which rules out some large
plots. Previously built roads retain their exact routes on load.
These restrictions apply only to new computer orders.

[M016.3](M016_3_VERIFICATION.md) can repair a severed group with internal
roads. Its local search can miss a long detour, a new junction
on the interior of a road or a path requiring demolition. A trapped store
or loss of every dispatch point can still end a settlement's growth.
In the [M016.3 comparison](M016_3_VERIFICATION.md#matched-tournament),
three stalls remained, all following loss of the only HQ. Starting the
new controller from the six older 50k saves still left seven stalls.
The seven-player stress match moved fewer goods by 100k. A cold search
memo can change the observer's path work counts after load, even with
identical state hashes, events and economics.

[M016.6](M016_6_VERIFICATION.md) adds the [Military Academy](PLAYER_GUIDE.md#military-academy)
to normal play for every nation. All share the Roman gateway and
its wooden construction frame.
Other national illustrations, a separate
productivity chart entry and comparison on a physical display remain
open. Pre-v18 binaries cannot read the [Academy wrapper](NATIVE_SAVES.md#military-academy-v18).
Keep a backup before resuming on the six-coin build if you plan to
return to a two-coin build.
Old saves retain the existing world and orders. Subsequent computer
decisions can produce different histories.

An occupied class can still wait for a coin or spend one with fewer
than four ranks present. A reserve, a full door, a long walk or a
competing garrison can delay rotation. Enrollment continues without
coins. Stopping work holds the class. Set the target to zero to send
trainees home. A delivery already on the road can still arrive.
If the departure flag is full, a coin carried back into storage is
available again when the class is paused or its target is zero.
The computer favors training while the treasury is low and assigns
generals to vacancies. It does not recall a full garrison merely to
rotate its occupants. Recruitment after a death and a replacement
reaching an exposed post are different events. A first promotion or
even growing recruitment totals alone cannot establish late output.
Finite mines, food, missing personnel, isolated depots and loss of the
last headquarters can each end the chain. In the twelve-place
comparison, 44,001 occupied class reviews had no coin. Only one of
six installed economies promoted a general in both final 25k windows
through 250k. A second school was demonstrated in a supplied district,
but no matched seat finished with two. The larger classes improved
graduate counts while spending more coins per graduate. Gold garrison
occupation and promotion rules remain unchanged.

In the original [v3 Der Ring replay](FOREST_WILDLIFE.md#der-ring-and-the-military-academy)
with seed 1234, six fortresses took all 23 coins by tick 250,000.
The [coin allocation follow-up](M016_8_COINS.md) lets every type of
computer post yield to a local class. This can delay promotions at the
front. A coin already sent to a post stays on its route. A staffed
mine can still lack meals, and two Academies can compete for the same
output. Human players control each post independently.

A reinforcement can remain at a post whose territorial origin has
lapsed. Its physical roster is counted while it waits for a resident.
The seven-player run stayed within a tick, but attack assessment still
produced long outliers in tournament games.

[M016.5 surveys](M016_5_VERIFICATION.md) sample a district. They can
miss an isolated deposit. A report can outlive a sign and become stale.
A visit suppresses another trip to the same patch. A new claim outside
the patch can reopen exploration. Spent mines normally remain on the
map. The [replacement crew check](M016_4_IRON.md#what-the-stress-tests-exposed)
can release a miner from one at the cost of its remaining food.
A staffed, unexhausted mine can still have no food. In the 48 games,
18 automated seats had
fewer than six meals at 100k and three had none. More goods arrived but
mean delivery time and failed supply attempts increased. No new iron
bars were produced in those matches. All four [endpoint stalls](M016_5_VERIFICATION.md#stalls-and-losses)
followed loss of the only HQ. Earlier executables cannot load the
[conditional survey extension](NATIVE_SAVES.md#surveys-v17).

[M016.4](M016_4_VERIFICATION.md) can order another quarry near observed
stone, or try a different well or fishing ground after exhaustion.
A blind replacement can fail.
It cannot escape a tool shortage with no metal, crew or means of making
the missing tool. Production history groups foods together. Local
staffing, buffers, blockers and activity qualify that signal. A busy
workshop can still be limited by a shared route or warehouse gate.
The [tool supply tests](M016_4_TOOLS.md) include an opening with ore
and coal but no iron, founder or crucible. A metalworker cannot start
that chain. Stopping a shop also leaves stock and departed cargo in
place. Interrupted deliveries can delay the next request.
The [one-axe rerun](M016_4_IRON.md#matched-results) recovered most
of the initial regression on seed 1234. At 300k it still had nine
fewer weapons and 136 less land than the original. The one-crucible
opening on that seed had three sites waiting for freight. A pin for
a bakery founded at 140,680 was still waiting at 300k and was equipped
by 355k. Three open sites can delay a replacement mine for a long time
even with plenty of materials. On the [150k checkpoint](M016_3_GRID.md#the-delayed-bakery)
the grid controller still had all three sites waiting at 525k. It could
not reroute the old backlog under the new constraints. Supply and
military outcomes vary by map.

In Roman III seed 42 P1's farm had no field and its fishery ran dry.
Stored meals lasted, but no new meals were made in the last 25k.
Five [M016.4 settlements stalled](M016_4_VERIFICATION.md#stalls-and-territorial-losses)
after losing their only HQ, up from three in M016.3. The two additional
losses were Der Ring free-for-all P3 on seeds 1234 and 42.
In the separate [seven-player run](M016_4_VERIFICATION.md#sequential-x270-controls)
P3 lost a woodcutter and the surviving cutter's flag held the same eight
stranded logs from the 50k sample through 100k. The sawmill stopped
while meal production continued. Stored boards masked the loss.

In the [M016.2 comparison](M016_2_VERIFICATION.md#failures-at-100k),
seven seats stalled. Six of those had lost every depot. Player 1 in
Roman X reached 61 posts but gained only 68 cells over the preceding
build, while mean delivery time more than doubled. On some maps a post
can claim little usable land relative to its supply and staffing costs.
The controller still lacks new warehouse and maritime planning. Recruitment from initial
stock and high building counts can mask the absence of sustainable
industry. The M016.2 attack planner could read hidden positions and reserves.
[Field defense](FIELD_DEFENSE.md) now applies to all sides. Its fixed
meeting point and one active pair per target still limit pursuit.
See the [baseline](M016_1_AI_BENCHMARKS.md)
for stalled runs and expensive searches. These remain open for the
[planned stages](MILESTONES.md#m016--ai-development-economic-planning-and-expansion).

## M015.6 · Camera review

The [initial X270 results](M015_6_VERIFICATION.md) and
[paired follow-up](M015_6_RENDERING_PROFILE.md) separate stationary views,
scrolling and scale changes. First visits and returns to a different
position can still require a full terrain redraw. At 25% the busiest
views can fall below 60 FPS. Thin features retain coverage at the cost
of some extra thickness. Small neighboring objects and overlapping name
labels can be hard to distinguish. Zoom in to inspect an individual
worker. The desktop and its font size stay fixed.

During the [final review](M015_6_VERIFICATION.md#full-hd-review-runs),
both optimized builds averaged about 35 FPS in the 1,049-worker
Full HD 25% view under higher CPU pressure. Both kept up with 8×
simulation. The earlier 57.39 FPS average depends on the test conditions.

The [warm zoom comparison](M015_6_RENDERING_PROFILE.md#rapid-changes)
shows better response on repeated visits. Cold 200% transitions still
took up to 75 ms. The Full HD 50% scrolling p99 increased even though
mean draw CPU fell. Three short 16× conditions ended with one tick due.
[Long repeats](M015_6_RENDERING_PROFILE.md#debt-interruptions-and-the-earlier-stall)
ended clear. The earlier multi-second submission stall did not recur.

The footprint uses the selected center node and the extent of the full
logical view. Small movements inside that node can leave the outline
unchanged. Terrain relief and windows obscure parts of this rectangle.
At 100% the idle chart retains the original arrows. The footprint
appears when the pointer enters the chart.

## M015.5 · Interface review

See [verification](M015_5_VERIFICATION.md). With one edition installed,
selecting the other language mixes translated engine controls with the
available Gold text. Unsupported glyphs cannot be authored in Gold names.
Free-play saves retain their original file paths and map checks. Renamed
regional maps are not interchangeable by filename alone. A full matched
DOS gameplay comparison and exhaustive manual review of all translated
dialogs remain open. No alternate national theme ships.

On the X270, the [paired HQ test](M015_5_VERIFICATION.md#drawing-cost-after-review)
measured 0.374 ms of extra drawing CPU time per frame for Full HD Automatic
after review, down from 1.755 ms. In the [fullscreen follow-up](M015_5_FRAME_PACING.md)
the optimized compositor was present in both builds. With synchronized
swaps and faster rejection of unreachable jobs, the Full HD p95 fell
from 24.57 to 23.20 ms. Frame times still vary under desktop load,
especially at 854 × 480. The measurements cover client swaps. Physical
scanout and input latency remain unmeasured.

The [worker and display audit](M015_5_PATHFINDING_AUDIT.md) moves the
fullscreen pacing wait to GL submission and reuses opaque controls on
four management panels. In the 854 × 480 alternating comparison, frames
over 25 ms fell from 34 to 16 per 2,400. Occasional hitches remain.
Total client CPU varies by run.

The terrain index only proves exclusions. A temporary wall of occupied
sites can still force a complete bounded walk search. Recovery may
legitimately explore an entire connected region. A new search can be
necessary even when its origin is unchanged.

### Intermittent fullscreen OpenGL stalls

**Deferred pending reproduction.** On the X270 with Intel HD 520 and X11,
one [1920 × 1080 run](M015_5_PATHFINDING_AUDIT.md#full-hd-interruption)
at 16× with the Main and Goods windows open spent 49.897 seconds in
submission over 50 frames. The simulation caught up. The full repeat
and alternating window runs did not reproduce the second-long waits.
The cause remains unknown.

**M015.6 follow-up.** Long waits also occurred once with the early
Roman I view at 800 × 600, 25% zoom and 8× speed. A 2,604 ms frame
included 2,598 ms in submission. The simulation cleared its backlog.
The [three repeats](M015_6_VERIFICATION.md#presentation-stall) returned
to roughly 60 FPS. The original stall lacks a synchronized focus trace.
There is insufficient evidence to tie it to a particular zoom or scene.

Reopen if the long waits recur under repeatable conditions. Use the
[fullscreen procedure](M015_5_PATHFINDING_AUDIT.md#x270-fullscreen-results)
and record focus, visibility, power and display changes alongside the
frame and tick traces. Compare with `after_initial`, case `windows`,
rate 16, frames 165–214 in the [original trace](M015_5_AUDIT_FRAMES.csv).

## M015 · Apparently disappearing stones

**Corrected on Roman IV save 34.** The first stone reached the four-place
inventory. The old combat stub spent it four seconds later with no visible
launch or miss. Ready catapults were also excluded from continuous stone
supply. See the [before and after trace](M015_VERIFICATION.md) and
[mechanics](M015_CATAPULTS.md). A loaded stone can still be spent on the
next work pass. The animation and projectile now show why. Fog can conceal
a target and its destruction.

**Impact review.** On slot 7 the first missed stone lies just above
the guardhouse pennant. Its animation partly covers the small sprite.
Other misses can land on existing stones. The native game now protects
active survey signs and clears obsolete copies of debris when another
object replaces them. Gold has no dedicated projectile sound in the
inspected paths. See the [loss and scenery audit](M015_VERIFICATION.md#impact-and-population-audit).
A matching DOS siege recording, timing and interrupted combat comparison
remain open.

**Reinforcement movement.** A soldier entering a post destroyed by a
stone now finishes the doorway step before returning. Farther away, the
ordinary road recovery path can finish a partial step immediately. See
the [slot 7 comparison](M015_VERIFICATION.md#final-review) for the effect
of changing that schedule.

## M014 · Waterways without carriers

**Corrected on Roman IV save 33.** Both constructed crossings lacked a
staffing order despite free helpers and boats. Older saves now acquire
the missing requests on resume. See the [tick trace](M014_VERIFICATION.md#waterway-regression).
A landing with no customer may remain quiet after staffing. A store on
the far shore needs local staff or a separate means of bringing workers.
If neither shore offers a physical way home after demolition, an equipped
worker can still wait for access. The exact DOS recovery and doorway
poses remain open.

## M014 · Movement and returning loads

**Corrected in native tests.** A returning worker carrying a ware could
wait at a permanently full home flag after a reachable alternative opened.
The [new regression](M014_VERIFICATION.md) preserves all eight original
slots, saves and reloads at reconnection and follows the ninth load to its
physical destination. With all eligible flags full, the worker still waits.
A newly freed remote slot can take until the next recovery pass to notice.

**Open.** At the start of a step the first speed debit is already visible.
Very fast playback skips some tick poses, and the final rounded pixels can
repeat on successive displays. The [frame cost follow-up](M014_FRAME_COSTS.md) found that
conquest accounted for all four slowest frames in each original 16×
combat sample. In the [next X270 comparison](M014_PACING.md),
indexed presentation lowered Full HD 16× p99 from 31.90 to 27.53 ms.
Two of 1,440 Roman IV pan displays still owed a tick, down from 15.
Both recovered on the following display. Short-run tails vary. The
854×480 combat 16× low went from 27.1 to 25.9 FPS across six repeats
despite lower drawing and submission CPU. Captures can miss a refresh.
Matched DOS frames and continuous
human pacing review remain open. M013 acceptance remains independent.

## M013 · Bottom toolbar

**Corrected.** The four toolbar icons had raised edges that obscured
the green background and lower stone lip. The [comparison](M013_VERIFICATION.md#bottom-toolbar)
covers hover, press, release and the unchanged Festung controls.
[Bauhilfe click timing](DEVIATIONS.md#bottom-toolbar-input-timing) is unchanged.

## M013 · Stranded freight

**Corrected in native play.** A disconnected recipient could keep an
inbound reservation after its cargo lost its next road. In the private
Roman III save, both [coin 3605 and coin 3470](M013_FREIGHT.md) now
reach the fortress at (23,104) after ordinary loading. Leave the existing
roads and switches alone to repeat the check. A ware can still wait
when no customer or store qualifies, a flag is full, or a worker has
no path back. The exact DOS choices among multiple military recipients
and timing of the original cuts remain unverified.

## M013 · Cargo, territory and cursor timing

* **Corrected.** Loaded donkeys showed the large flag sprite. The
  [cargo comparison](M013_DONKEYS.md) covers all poses in the installed
  files. Loaded southeast traffic, several empty directions and some
  shadow pixels still need matching DOS observations.
* **Corrected.** Rival borders used the home national list and shade.
  World maps also omitted their leader IDs. [Stone comparisons](M013_BORDERS.md)
  cover all four nations. Partly obscured bases and triangle visibility
  at fog boundaries remain open.
* **Measured.** The previous X11 path sampled the hand before sleeping.
  In M013, OpenGL and MIT-SHM sampled after waiting. In M015.5,
  synchronized fullscreen OpenGL [waits at submission](M015_5_PATHFINDING_AUDIT.md#rendering-and-presentation).
  A slow step, synchronous save, expensive frame or X server stall can
  delay the next sample. The
  minifb fallback retains the old polling order. See [frame and input results](M013_PERFORMANCE.md)
  for the limits of the desktop and virtual measurements. Intel GL
  reduced submission time but a scrolling frame still reached 84.46 ms.
  [Barracks transfers](M013_PERFORMANCE.md#slow-combat-ticks) repeatedly
  took 11.7–12.8 ms of CPU time per capture tick in the three-duel case.
  The [follow-up](M013_SPIKES.md) reduced occupation and terrain costs.
  A capture can still exceed one refresh period. Host scheduling, X11
  polling and presentation stalls also affect scrolling on the X270.

## M013 · Busy headquarters during expansion

* **Reproduced and corrected.** In Roman III, leave the connected inland
  fortress at (23,104) alone with the first slider at maximum. From the
  tick 8,201 save, 20 consecutive reinforcement checks hit a busy exit.
  The flag and slider agreed. Six soldiers now leave and reach the post
  while freight continues. The earlier L03 report concerns a separate case.
* **Reproduced and corrected.** Connect a hut and a sloping mill site.
  Add roads faster than the HQ can supply carriers. The previous order
  pass spent all 41 departures through tick 1,300 on the roads. The hut
  now finishes before the stream of commands ends. New segments still
  wait for real helpers. A full outbound flag, unreachable store or
  exhausted stock can still hold up a delivery.
* **Comparison open.** See the [measurements](M013_DISPATCH.md) for
  limits of the video and DOS comparison. Exact Gold order timing and
  launch order across several busy stores remain unverified.

## M013 · Captured posts and the computer player

* **Corrected.** On Roman IV, the first east step from (97,79) was
  unavailable on clear meadow and a click on (102,78) took nine steps.
  Rival woodcutting and planting now reach the same object query used
  for road construction and drawing. Reload the existing save and build
  a new road. Previously committed detours remain in place. See the
  [two guardhouses](M013_ROAD_OCCUPANCY.md).
* **Confirmed native defect, corrected in current tests.** In Roman II,
  attack the yellow barracks at (36,31) from an established frontier.
  After occupation, press Space, click the house and its southeast flag,
  then save and reload. The former claim-only transfer let the winner
  found a new building over a surviving post. The winner should see a
  barracks with its own gate. Every side must reject construction at the
  house, gate and reserved footprint. See [capture tests](M013_CONQUEST.md).
  Previously overlapping saves require separate recovery. Keep the original.
* **Free Play defects corrected in regression tests.** On Der Ring, opposing
  columns could block each other and a later dispatch could reach a gate
  ahead of the only soldier allowed to fight. Save and restore also lost
  computer demolition losses. See [the four-player reproduction](M013_CONQUEST.md#additional-free-play-checks)
  for the two movement cases and the checkpoint comparison.
* **Combat comparisons still open.** Verify paired timing, defender choice
  during concurrent promotion, crossing traffic and door transitions in
  matched DOS fights across the four nations.
* **Garrison visibility corrected.** Previously a fortress with nine
  residents appeared to have one. Compare a revealed enemy fortress
  before and after sending seven soldiers. The stack should fall from
  four pennants to two. Repeat with coins disabled and with different ranks.
* **Storage destruction and skeletons corrected in native tests.** The
  HQ used to disappear from view while its inventory survived. Destroy
  the final store, watch for physical escape and wait for deaths. Check
  that bones age, clear and never displace a flag. With another admitting
  depot, follow the return walk. See [field checks](M013_RECONNAISSANCE.md).
  The planner can now start from a surviving store. Matched DOS harbor
  losses, reserved expedition cargo, individual escape paths and sustained
  recovery from dispersed stores still need comparison.
* **MISS201 save rejection corrected.** From a private copy at tick 53567,
  send one strong soldier on the next tick to (39,17). A queued board at
  the exposed woodcutter entrance previously left a stale routing count
  at 54173. Save before and after the annexation, then load and continue.
  The original refusal cue remains available on genuine errors.
* **Defender uniforms corrected.** Verify the first step out of a Nubian
  barracks through the entire gate exchange. Ordinary walking previously
  selected the Roman body for every nation. See the [reproduction and
  evidence](M013_SAVE_INTEGRITY.md).
* **Computer construction.** The short opening plan and the limit of
  three unfinished projects remain. The [M016.2 results](M016_2_VERIFICATION.md)
  supersede the earlier single-project selection and guardhouse fallback.
  Continue checking disrupted supply, worker availability and long games.

## M013 · Dispatch and military interaction

See the [reproduction steps and measurements](M013_PLAYTESTING.md).
These are native results. Full DOS comparisons remain open.

* **Personnel dispatch, intentional change.** On Roman II tick 49,396,
  two generals at (17,47) left 20 ticks apart for (16,57), previously
  96. Check acceptance, route, stock and the occupied entrance before
  diagnosing a wait. The reported slot 5 number 8, tick 40,222,
  CRC32 `030b8fa6`, was no longer present. Number 12 is a different
  reproduction. Keep any archive and all test snapshots private.
* **Follow-up attacks, corrected.** An active battle used to hide
  eligible troops. [Roman II mouse runs](M013_FOLLOW_UP_ATTACKS.md)
  cover three orders at (36,31), return of the excess soldier and
  restoration during a duel at (39,17). Compare concurrent arrivals
  and defender rank changes with DOS. Older saves can have a promoted
  or reassigned gate defender whose original rank is no longer present.
* **Exploration and attack, corrected in native play.** At (36,31) the
  old current-observer requirement hid an explored garrison and prevented
  a sortie. A mouse attack now leads to combat there. Unexplored land and
  unmanned sites remain ineligible. Compare partial triangle edges, exact
  source ordering and distant approaches with DOS. The
  [Landkarte](M013_SEAFARING_PRESENTATION.md) shares persistent node
  discovery. Partial triangles can differ from Gold at the frontier.
  New discoveries appear as the four-row refresh reaches them.
* **Military graphics and hover, corrected in native play.** Check zero,
  one and two bars independently of coins. Hover on rows five to seven
  with Hauptauswahl, Gebäude and Produktivität open. The Hauptauswahl
  strip matches German DOS. Other receivers, national flag phase against
  a synchronized DOS session and long text clipping need further comparison.
* **Reminder lifetime, corrected in native play.** Save from Post,
  cancel once, save successfully, then load. Only the obsolete reminders
  go away. Successful autosaves do the same. Gold's delivered-letter
  deletion rule remains uncertain.

## M013 · Economic reports, mail and Free Play

- **Premature elimination corrected.** Destroy the HQ in [Freies Spiel](M013_FREE_PLAY.md)
  with occupied outposts and no other depot. Check their flags, claims and
  protected civilian sites after reloading. The removed HQ gate disappears
  even under overlapping claims by request. The precise DOS outcome for
  that overlap, planner recovery, tactical responses and maritime expansion
  remain open. See [survival tests](M013_SAVE_INTEGRITY.md).
- **Observed, consistent with Gold's formula.** Start *Der Ring*, select
  **Mensch gegen Comp.** and **Besitz 3/4 des Landes**. A computer team
  holding three quarters of settled land can win at the first check.
  This can look like an immediate defeat. Continue with **Spiel fortfahren**
  or choose a different objective when testing independent economies.
- **Missing dependency.** The economy filter has no emergency-program
  notices until the Gold board and stone reservation mechanism is present.
  Do not substitute generic low-stock messages. Compare actual border
  changes, multiple losses in one tick and shipyard rejection timing.
  The empty Post window has a DOS pixel comparison. Populated letters
  and reminder layout still need matched original frames.
- **History and presentation.** Old saves have no graph samples or mail.
  New samples begin at the next boundary. Blank early intervals are
  expected. Exact Gold sampling order within a tick, long-run holdings,
  sprite palette phases and all multi-player line overlaps need matched
  playthroughs. See [the comparison](M013_VERIFICATION.md#statistics-post-and-free-play).

## Display and construction windows

[Display verification](DISPLAY_VERIFICATION.md) covers six game resolutions.
At fractional scales, neighboring columns can have different physical widths.
An undersized window cannot show every source pixel. Select integer scaling
and a large enough window for uniform pixels. A 640 × 360 mode would clip
the 440-pixel diary and several Gold windows, so it remains unavailable.

The [construction order correction](M012_CONSTRUCTION_WINDOWS.md) removes
the hover overlay. Exact pile occlusion during on-map work remains open.

## Post-display playtesting

[M013 verification](M013_VERIFICATION.md#post-display-corrections) records
the [Gold evidence](ARCHAEOLOGY.md#fortress-occupation-destruction-and-stop-indicators),
paired native runs and remaining limits.

### L03 Fortress occupation

**Corrected and replayed · Presentation.** Reinforcements were drawn at
the destination for a whole edge even when a step was in progress.
A second soldier could also replace the first entry at a shared node.
The renderer now retains each figure and uses the remaining step, grade
and doorway offsets for its body and shadow. The save reproduces the
first defect. A separate shared-node fixture covers the second.

**Private regression reference.** Keep
`$HOME/.local/state/settlers2-rs/saves/slot-4.s2rs` untouched and outside
Git. The original L03 snapshot is 202,839 bytes with SHA-256
`da18705d161419251fde03e6f572c5e2a284f75baa4e223e791a6e81445f2ac9`.
Use a verified temporary copy and a fresh `XDG_STATE_HOME`. Slot numbers
can be reused. The later L04 check found tick 25,429 there. Use the
archived tick 24,570 copy for `S2_SOLDIER_SAVE` and leave the live slot alone.

1. Load the copy at tick 24,570. Follow the road east of the HQ to
   (25,79) or the northern road to (18,57). Repeat from the same
   checkpoint at 1×, 2× and 4×. Compare the 854 × 480 view at physical
   1×, 2× and fractional fullscreen.
2. Check the westbound step into (19,58) on ticks 24,571–24,586.
   The 56 logical pixels now span 16 positions. Compare a lone soldier
   with the same trip in a group and reload during the step.
3. At 24,731 both posts have eight reserve soldiers each. Compare
   checkpoints, RNG and orders. Rendering cadence and variable physical
   column widths can still affect perceived smoothness.
   [M014](MILESTONES.md#m014--pathfinding-movement-and-logistics-optimization)
   retains broader navigation and between-tick interpolation work.

### B01 Building destruction lifecycle

**Corrected in native tests · Simulation, graphics and sound.**
Completed buildings used to release the center tile on demolition.
They now burn, leave ashes and release the site after the ninth row
visit. Cancelled construction remains immediately clear. Capturing a
garrison keeps the post. Exposed workplaces lost with its territory
can burn. In the [DOS comparison](M013_VERIFICATION.md#b01--destruction)
the Fischerhütte's construction marker returned when the ashes cleared.
D55 and D66 in [deviations](DEVIATIONS.md) describe scope.

1. In a separate run of the private copy, demolish the completed
   Wachstube at (20,77) using its burning-house control. Keep the
   entrance. Observe flames, dark smoke, evacuation, then static ashes.
2. Check the building helper and try to found a new site in each phase.
   Save and reload during the fire and ashes. The site must stay
   unavailable until clearance. Check ownership, flag, road, reservations,
   stock losses and worker recovery independently.
3. Contrast a partly built site, a storehouse and a fortress. Check
   first-row alignment, fog and visibility. Compare effect playback
   against a muted run. Exact DOS behavior on unrelated site refreshes
   during ashes and complete wartime road cleanup remain open.

### G03 Coin delivery stop sign

Newly completed human garrisons now begin with a stop sign. Enable
delivery first when testing the on-to-off transition. The
[AKARTE06 check](PLAYTEST_AKARTE06.md) confirmed the sign, the switch
and its saved state on a new Viking barracks.

**Corrected and compared · Presentation.** Disabling coins already
stopped new orders. The map omitted the stopped-building sprite.
The same omission affected ordinary stopped production.

1. Toggle coin delivery off at a visible Kaserne, Wachstube, Wachturm
   or Festung. Close the window and inspect the sign on the building.
   Re-enable coins and check it disappears. Repeat across save/load.
2. Compare the first frame after each command, one post at a time,
   with its policy and new requests. A previously sourced delivery
   can still arrive. Test stopped production separately.
3. The Roman fortress sign has a direct DOS pixel comparison. The other
   types have installed-art checks. Full overlap and fog comparisons
   for every nation and type remain open.

### U01 Concurrent building inspections and settings

**Corrected and replayed · Host interface.** A second building replaced
the first inspection. Opening or using settings could also clear it. A
special case for help windows could put an entire group in front of an
unrelated building. The [shared desktop](ARCHITECTURE.md#concurrent-windows)
now uses one order for paint and input.

1. In a separate copy of the L03 settlement, move the Festung panel left.
   Open Militär from Hauptauswahl and move it right. Close Hauptauswahl.
   Reduce inland occupation while playing. Wait for actual departures.
2. Drag the fortress over Militär. Alternate clicks on exposed titles,
   fold one, right-click the other and restore the folded panel. Repeat
   in reverse order with a store or construction site and Verteilung.
3. Demolish a different building with the HQ visible. A confirmation
   must shield the desktop. Saving preserves unrelated panels. Loading
   discards all local references. Check the [verification record](M013_VERIFICATION.md#concurrent-windows)
   for the scope of the X11 and DOS comparisons.

### L04 Military withdrawal and response latency

**M013 · Resolved for the reported occupation changes.** The previous
scheduler waited for a four-second review, then stopped at the first
success per player. It could also leave the highest rank behind because
the first occupant was stored separately. In the two-fortress replay
the inspected post took 63 ticks to release a soldier. It now makes
that decision on the next logical tick. Travel still takes time.

1. Inspect a connected inland Festung with two generals and four
   lower ranks, coins stopped, second Militär setting at minimum and
   fifth at 70%. Leave the window open. Press the fifth minus once.
2. Verify five remain and a general walks to the store. A second press
   sends the other general and leaves four. Increase occupation and
   wait for arrivals. Repeat from six with maximum defensive strength.
   The lowest rank should leave first. Check single-occupant and
   disconnected posts separately. The last soldier must stay.
3. Repeat with a save made as a soldier crosses the exit. Check rank
   totals including both journeys and store stock. The [timing and replay
   checks](M013_VERIFICATION.md#military-occupation-and-selection) include
   the resident, two consecutive presses and a shared HQ. Contested
   orders and post-capture economic transfer still need campaign checks.

### U02 Stationed ranks and the yellow entrance mark

**M013 · Resolved for live inspections.** The old window painted
the workplace occupant first and then reinforcements in storage order.
The map associated the last inspected building with an action marker.
Check the combined row with generals on the left, both windows open
and the pointer over Militär. Inspect another building and raise each
panel in turn. Neither entrance should retain the yellow arrows. Keep
the red coin stop sign visible. Open a terrain action and a road draft
separately to check their indicators. The grouping direction is deliberate
([D69](DEVIATIONS.md)). The window never sorts the saved troops.

### U03 Building information and warehouse controls

**Corrected in M013 for the tested cases.** In a running settlement
press C, S, C and S. Check names, both lines, status only and neither.
The keys previously conflicted with building placement and camera movement.
Check construction aid separately and verify that a store has no percentage.
Open two stores, change mode in one, then press and drag across cells.
Only the pressed item changes. Combining refusal and export should show
both marks. On the running desktop the page-wide button sets the active
policy, then clears it on the next press. Paused attempts have no effect.

The DOS comparison caught a selected mode drawn as permanently depressed.
The corrected button backgrounds and log marks now have installed pixel
tests. Exact percentages during ship construction, after extended output
blocking and immediately after importing an older save can differ. The
first point of divergence in a matched long production run is unknown.
S provides status on the map. M now opens the [economic reports](M013_HISTORY.md).

### L05 Blocked first choice and refused output

**Reproduced and corrected in M013.** Stock a connected rear depot with
privates and generals, set both to export and refuse just privates at the
only receiver. The previous native preflight tried the same blocked rank
each turn. A high-priority refused ware could likewise prevent other goods
from leaving. Expect the eligible general or the highest-priority eligible
ware to depart physically. A disconnected warehouse or a store refusing
everything remains a valid reason to wait.

Interrupt a shipment with demolition while every remaining warehouse
refuses it. Check custody at the next flag, then reopen an eligible
receiver. The previous fallback could force the HQ to accept the load.
Newly produced goods now occupy real flag space when refused. After
eight such products the next delivery has to wait for capacity.
See [training, persistence and recovery tests](M013_VERIFICATION.md#building-information-and-warehouse-management).
Exact DOS competition, shipment timing and overseas redistribution have
no matched interactive trace yet.

## G01 · Stationary mill sails

**Implemented, DOS comparison pending · Graphics · M008.** The player reported a mill with
no rotating machinery. The report concerns the visible activity of the
grain mill. No loss of flour production was reported.

1. Run `./target/release/coloniae --economy` on AKARTE07. Find the
   **Mühle** at (15, 51), northwest of its flag at (16, 52).
2. Wait for staffing and a grain delivery. Return to 1× speed. Keep the
   camera fixed and observe the sails through an idle period, a producing
   batch and a stop. Record the tick interval and confirm a flour output.
3. Compare the same activity states with German Gold. Distinguish the
   sails from the miller's own animation.

**Expected and evidence.** In the Blue Byte reconstruction,
`game/mapdraw.cpp:684–699` chooses an eight-phase sail overlay during
production, with a building-dependent phase and a reduced sequence in low
memory mode. Idle mills have a fixed overlay. The native workplace pose
in `src/logistics/industry.rs` and its draw in `src/render/settlement.rs`
do not establish that the separate sails advance.

**Pre-fix native reproduction.** Use the standard AKARTE07 plan,
seed 1234, with no later orders. A private v1 snapshot at tick 7,520
(payload CRC32 `cd21dc93`) resumes before grain consumption at 7,533.
The flour count advances at 7,773 (CRC32 `a1bd8dda`). Every loaded
checkpoint and command outcome through that output matched live play.
Center the camera on (15, 51) with palette step zero. In the native
1024 × 768 settlement render, x=483–557 and y=274–363 inclusive stayed
unchanged through the run. The tower had no moving sail overlay. See
[verification](NATIVE_SAVES_VERIFICATION.md). This is a new reproducible
case, separate from the original player's session.

**M013.** The native overlay now draws a fixed idle pair and eight working
sail and shadow pairs. The installed test exercises each phase across the
three terrain sets. Compare onset, stop and phase alignment with a DOS batch.

## G02 · Missing production smoke at the bakery and armory

**Implemented, DOS comparison pending · Graphics · M008.** The player observed no smoke at
a working **Bäckerei** (bakery) and **Waffenschmiede** (armory). The
player confirmed the armory identification during acceptance.

1. Start `--economy`. Observe **Bäckerei** at (14, 54) with flour and water.
2. Build and connect a **Waffenschmiede** on a medium site. Supply iron
   and coal. Confirm a worker and active batch at each building under test.
3. Watch at 1× through at least one batch and the following idle interval.
   Record the product, position, tick range and whether the chimney changes.
   Repeat for other Roman producers with smoke enabled in their building data.

**Expected and evidence.** The Roman records in `game/mapdraw.cpp:118–155`
enable smoke for the bakery and armory. At lines 637–646 the renderer
requires the smoke flag, staffing and production. It selects a
building-dependent sequence, phase, shading and offset.

**Verification pending.** For both confirmed buildings, compare the onset,
sequence and stop against matching German DOS production states.
M013 checks active and idle shading through the native overlay using installed
sprites and anchors. The Roman metalworks has no smoke flag.

## L01 · Worker remains standing after road demolition

**Recovery fixed for the reproduced case · Logistics · M008.** The player saw
a porter or carrier remain standing after removing a road. Whether the worker
or any ware was permanently stranded with a usable return route is unknown.

1. Launch `--play` on MISS200. At the HQ entrance use **R 2 2 F R 2 2 F B**
   to make two connected segments and request a board at the far flag.
   Record the road endpoints and worker location. Distinguish the HQ door
   porter from the road carrier and a recruit still approaching its job.
2. Remove the second segment once staffed. Try separate runs with an empty
   carrier on a flag, a loaded carrier mid-step and a recruit on its approach.
   Record the removal tick, cargo and remaining path to the home store.
3. Compare a connected return path with an isolated interior tile. Observe
   at least 60 more ticks. Rebuild the same route through the stranded tile
   and check whether the original worker resumes, is reassigned or returns.
   Check the board and worker counts before and after the edit.

**Expected and evidence.** A deleted assignment must be retired. A reachable
worker should be able to return or take a valid assignment, subject to route and
admission. Ware slots restrict deposits. An isolated worker can wait while retaining cargo.
A worker that remains tied to a retired road, or fails to resume with a
usable path and free capacity, needs investigation. The original
`TRANS::RemoveRoad`, `InterruptAt` and `DropRoad` in `game/trans.cpp:414–518`
interrupt affected figures. `game/figures.cpp:85–96` and
`game/chaot.cpp:68–118,200–266` describe the subsequent free-worker state
and store search. Native logistics must preserve identity and goods.

**M012 investigation.** A displaced carrier on a former interior tile could
wait forever for a road through that exact tile. [Recovery](M012_RECOVERY.md)
now preserves the step, worker and any load. A carried load can wait until
the next 240-tick boundary for a replacement road before walking back. A
store must be reachable and accepting. The rapid-rebuild and cancelled
recruit regressions still pass. New tests cover return without rebuilding,
blocked admission, saved movement, disconnection, evacuation and an 84-step
return. The [X11 run](M012_VERIFICATION.md) removed a staffed segment and
observed the helper count increase after removal. The original report
provided no save, so the exact actor in that session remains unknown.
For another occurrence record worker ID, duty, position, flag, load, door
and admission state, then allow at least 240 ticks plus travel time.

## W01 · Animals spawn but stay in place

**Implemented, DOS comparison pending · Wildlife · Reported after M009.** The player sees animals appear
on the map, but they remain where they spawned. In German Gold, animals
walk around between spawns.

The [M008 wildlife notes](M008_BUILDINGS.md#open-limits) document this
limitation. Native `src/logistics/fields.rs` handles repopulation. Gold
also updates individual animals in `FIGURES::RunAnimal`
(`game/animals.cpp:121`).

**M013.** The test tracks actor 0 for 1,100 ticks across multiple nodes,
rest and repeated restores. A hunter claims one animal and leaves the duck
on a water edge. The exact DOS claim timing and rival hunters remain open.

**[Forest playtest v3](FOREST_WILDLIFE.md#food-comparison).** Block
boundaries strongly affect planting from scratch. Splitting 95 trees
across four blocks delayed the first ham by about 15,400 ticks compared
with keeping them together. Local birth limits still allow roaming
animals to accumulate elsewhere. In [longer runs](FOREST_WILDLIFE.md#population-through-500000-ticks)
unhunted populations kept growing through tick 500,000. Check several
groves and competing hunters on installed maps. The experiment remains opt-in.

**M017.4b.2.** [Roman IV polar bears](M017_4B_2_CAMPAIGN.md) were
lost before actor creation. Fresh starts now place all six. Older native
Roman IV saves with the omitted-species fingerprint recover them once
at the scripted starts. The audit covers travel, rest, shadows, repeated
loads and a qualitative DOSBox sighting. The identity of the unused
MIS4 pile and the damaged German AKARTE08 header remain open. The
figure-layer wrap restores the 72 off-sheet starts on fresh World V
and VIII maps. MIS5 has no installed campaign binding.

**Movement observed.** The 1× Roman IV recording follows bear 17 from
(43,13) through (43,14) and (43,15) toward (44,15) over ticks 0–143.
It rests at the first destination from tick 25 until tick 54.
The [motion trace](M017_4B_2_CAMPAIGN.md) tracks stable IDs through
tick 2048. German DOSBox also showed travel over snow. A simultaneous
frame and tick comparison with DOS remains open.

## Roman HQ placement

**Corrected for new campaigns in M013.** Roman I previously placed the
HQ on the Gold entrance node. [Map-first startup](ARCHAEOLOGY.md#roman-campaign-starts)
now places the tent at (33,38) and its flag at (33,39). IV, VI and IX
also have conflicting map and script records. Compare those chapters
against DOS in play. VII retains a script-only start. Old campaigns
keep the HQs they started with. Use **Ctrl+O** to open an older layout
in play, including from a different landscape.

## Collecting a reproducible report

- Record the build revision, map or scenario, seed if known, tick before the
  event, tick of failure and exact inputs. **F3** displays the tick and map
  coordinates. Record playback speed and pause state.
- Describe the expected and observed behavior separately. Note whether it
  repeats after the same commands and what restores progress. Include relevant
  terminal output, object IDs, counts and any available state checksums.
- Press **P** just before the failure. Use **Ctrl+S** and an unused slot.
  Copy the resulting [native save](../README.md#save-and-load) outside the
  save directory. Record its format version, the terminal's saved tick and
  payload CRC32, and a whole-file checksum from `sha256sum`. The CRC includes
  the map identifier and scenario. Use matching inputs when comparing.
- Resume the original session. Record each command and the first divergent
  tick. Then use **Ctrl+O** in play or `--load FILE` from startup.
  Repeat with the same commands at the same ticks. For exact comparisons,
  schedule the inputs in a replay test and compare each step's outcomes
  and typed checkpoints. The host does not record an input movie.
- Keep saves, private logs, captures and proprietary-derived fixtures outside
  the repository. Share a synthetic regression case when practical. Review
  redistribution before including any derived fixture.

## Resolved in M010

A new native profile previously disabled Roman II. [Verification](M010_ROMAN_VERIFICATION.md)
now covers both opening choices, the full ten-row DOS image, keyboard
selection, legacy unlocks and save restoration.

## Startup limitations observed during M010

These are separate from the playtest reports above.

- **AKARTE08** appears under **Freies Spiel → Szenario → Alte** because
  its display header is readable. Its shifted map layers still fail
  validation on start. Choose another scenario. The menu remains usable.
  Preserve the [alignment evidence](M002_VERIFICATION.md) before changing
  the loader.
- The [M010 screen guide](M010_STARTUP.md) records the earlier player setup restrictions,
  Intro and Credits, smaller game windows that scale the existing scene,
  incomplete DOS comparisons and the limits of older campaign profiles.
  See L01 above for the M012 recovery checks.

## M011 · Audio and in-game options

- The Gold bank is read directly. Voice selection, loudness, bend range,
  pan thresholds and percussion have not been matched to the DOS driver
  register by register. The SC-55-style SoundFont is an approximation.
  Subjective listening and extended comfort assessment remain open.
- No disc transport or emulation of a CD drive. F10 displays the verified
  no-disc state. Tracks 7 and 14 use whole-sequence repetition. Their DOS
  boundaries have no direct capture yet. See [sequencer limits](M011_AUDIO.md).
- Visible work sounds are sampled from presentation poses. Very fast play
  can omit short poses. Battle effects follow exchanges and casualties.
  Individual DOS comparisons for work, combat and ambient events remain open.
- Loading a large external bank through Shift+F12 can pause host input
  while the bank is prepared. Broken devices retry. Hardware hot-unplug,
  long continuous listening and speaker latency need separate checks.
- The options panel and document text use installed Gold art. The key guide
  still describes DOS. Page wrapping past the verified initial pages,
  held-button repeat behavior, overlapping windows and pressed-state pixel
  parity need further DOS comparisons. The diagnostic overlay retains its
  separate bitmap glyphs. See [verification](M011_VERIFICATION.md).

## L02 · Specialist actions blocked by a warehouse departure

**Corrected in M012.** The action window used the result of immediate
hiring as its availability check. A worker leaving HQ could disable both
actions and replace their labels with “Lagerausgang besetzt” in the small
numeric font. Requests at eligible flags now wait through a busy exit.
A full flag still blocks freight deposits. An ordinary request lapses
when no equipped source is reachable at resolution. Reissue it after
reconnecting or restocking. See the [UI audit](M012_UI_AUDIT.md),
[dispatch comparison](M012_DISPATCH_EVIDENCE.md) and
[verification](M012_VERIFICATION.md).

## M012 · Outstanding player interaction questions

- **Dispatch.** Gold order priorities, harbor forwarding, combat obstructions
  and overlapping door animations have partial coverage. Reinforcements still
  use a separate march to a military post. M013 implements the [donkey request](M012_ROAD_USAGE.md).
  Exact competition between equal-priority orders and split staffing still
  needs a timed DOS comparison. Never assign
  a second human to work one land segment.

- **Recruitment.** Complete unreserved kits at one store recruited at 100%
  on the 240-frame pulse. The reported failure was not reproduced in the
  linked armory and brewery test. Check the percentage, held soldiers,
  helpers and reservations before reporting a missing recruit.
- **Returning workers.** Admission stop, an undeliverable load or a disconnected
  island can still force a wait. Stocks burn on demolition. Warehouses can
  evacuate many people at once. DOS fire and evacuation timing are open.
- **Scouting and surveying.** Exact Gold triangle sight, target selection
  in congested areas and sign lifetimes on migrated saves are approximate.
  Freies Spiel now obeys Aufklärung. See [Post](M013_MAIL.md) for survey and lookout letters.
- **Combat.** Interception uses a stationary meeting point. Exact pursuit
  and post-capture administration remain open. The [ready frame correction](M013_COMBAT_FRAMES.md)
  covers the brief change of uniform and the surviving soldier's stance.
- **[Seafaring](M013_SEAFARING_VERIFICATION.md).** Mixed coast entrances now
  accept a normal building flag. Manually placing a landing flag still
  blocks the house. The compass excludes off-map copies. Dock positions,
  candidate ordering, idle fleet placement, abandoned hulls and individual
  animation phases need further DOS comparison. Freight plans one sea
  crossing and can wait indefinitely without a friendly, admitting port.
  Computer players lack a naval development plan. Full campaign progression,
  sustained conquest and all storage-policy combinations remain unverified.
- **[Harbor light](M013_HARBOR_BEACON.md).** All four national composites
  were checked against installed graphics. Two Roman phases have exact
  DOS color checks and a third has a placement check. The absolute
  animation phase of separately founded ports remains unverified.
- **[Continuous production supply](M014_CONTINUOUS_SUPPLY.md).** Faster
  reservations reduce the first ore gap on Roman IV. They cannot recover
  travel time or guarantee a higher iron yield. The equal-rank rotation
  uses the dispatch count, so it offers no maximum wait under sustained
  priority imbalance. A reserved input
  can still be several road segments away. A full source flag, a busy
  gate or an interrupted road can delay refills. A one-off shipment
  feeds both connected smelters until its stock runs out. Continuing
  supply then needs a new shipment or an operating route.
- **[Individual ships](M013_TRADE_ROUTES.md#one-off-transport).** A manual
  ship stays dedicated even after an empty arrival. Release it explicitly
  to restore automatic availability. A refused discharge needs another
  order. At the stock counter limit, space for staged exports stays
  reserved until pickup or cancellation. A scheduled ship can wait here
  until another consumer or transfer frees space.
  Inventory in an open dialog can change as the economy runs.
  A stale request can fail at the command tick. The chart previews a
  course from the selected position and drops the preview when the ship
  moves on. The authoritative course starts at confirmation.
- **[Player routes](M013_TRADE_ROUTES.md).** Each site occurs once per cycle.
  The chart shows explored segments of navigable connections. Actual
  berths can differ. The fitted view may clip a detour. **Ganze Karte**
  restores the complete sheet. Markers in dense groups can overlap.
  The assignment list remains available for individually selecting ships.
  The first route replaces automatic freight on its sea, even if paused.
  Other islands there need their own service. Unrestricted full loads
  can wait indefinitely with insufficient supply. Partial service can
  favor high-priority goods on congested roads. Aggregate import history
  prevents immediate sea cycles but ends when stock leaves the harbor
  economy. Route editing and priorities cannot create supplies or repair
  missing road connectivity.
- **Presentation.** Some developer diagnostics remain English. Complete DOS
  comparisons for shared information fields remain open.
  New panels and field actions
  have partial DOS comparisons. See [the acceptance matrix](M012_VERIFICATION.md).
