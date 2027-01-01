# Native settlement saves and playback

See the [controls and recovery guide](../README.md#save-and-load) and
the [Gold interface report](GOLD_SAVE_INTERFACE.md). The [initial
report](NATIVE_SAVES_VERIFICATION.md) covers the original codec and
playback measurements. This is an unnumbered milestone after M008.
[The Gold persistence trace](ARCHAEOLOGY.md#persistence-s-f-high-for-framing-partial-for-state)
describes the separate DOS files. No native operation imports, exports
or updates a DOS game.

The [Coloniae II migration](MIGRATION.md) copies existing saves, backups
and sidecars byte for byte. The host directory name is independent of
the version, map fingerprint, replay state and checksum.

## M014 production demand

[Continuous supply](M014_CONTINUOUS_SUPPLY.md) uses the existing native
layouts through v14. Keep physical inputs, land inbound counts, consumer
sets, queued ware IDs and sources, worker and slot custody, ship bookings,
priorities, phase and dispatch count. Each can change the next decision.
A historical mine may have more than two meals across its separate food
slots. Existing deliveries remain valid and new demand saturates at zero
until the total falls below two.

The changed-material mask, pending cost retries and projection of automatic
workplace imports are derived. On restore, start with all materials eligible
for inspection and project shipments before the next land step. Never add
the projection to persisted inbound counts. A freshly decoded settlement
and an uninterrupted one must make the same grants. Later gameplay and
checksums can differ from an older executable.

## Snapshot boundary

Save only between completed logical ticks, including before the first
tick. `Replay::step` advances the clock and the wrapping phase, executes
the next tick's commands by sequence, then updates the settlement. A save
at N contains the result of N and the commands strictly after N. The next
call after loading performs N+1. Never rerun initialization orders or infer
current jobs from building totals.

| Data | Authority on resume |
| --- | --- |
| Starting world | Load the relative WLD or plain SWD from the installation or an explicit map override. Apply the normal start and HQ placement. Check the prepared world's dimensions, stored planes and ordered animal records by CRC32. |
| Immutable rules | Recompute a separate CRC32 over ground and decoration rules, travel speeds, work scripts, distribution defaults and ranks. Reattach skipped tables from the local installation. |
| Clock and orders | Restore total tick, wrapped phase, both RNG words and feedback, future commands and their tick/sequence keys. The seed alone would lose the draw position. |
| Terrain and roads | Preserve changed objects, footprints, clearings, grades, resources, claims, borders, road edges, flags, exits, segments, interiors, protected entrances, draft, revision and allocators. |
| Actors and freight | Restore movement phase, homes, door occupancy, workers, positions, paths, duties, claims, carried IDs, slots, queue order, route load, reservations, wait reasons, priorities and next IDs. |
| Workplaces | [M016.7](M016_7_VERIFICATION.md) restores missing board and stone demand for unassigned, post-leveling construction sites on rebind. The wire layout is unchanged. Preserve stock, construction, staffing, demand, input commitments, lots, production and animation steps with gameplay consequences, timers, scheduled growth, hunting, sight, promotion and counters. Unchanged animal groups come from the map. A changed group replaces the original and an empty group records removal. |
| Host | Keep presentation, camera, selected windows, pressed keys, elapsed time, speed, pause, measurements and past command history outside the snapshot. Pending stamped orders are distinct from raw clicks. |

`src/sim/replay/save.rs` owns the codec. `Save::capture` requires a
settlement. It clones detached state and computes the animal delta.
`Save::resume` borrows the prepared map and rules of a compatible replay,
rebinds constants and constructs a separate candidate. No live state is
modified by a failed validation. Loading in a running session prepares
the target map and assets independently, even across campaigns. The
registered scenario selects settlement or economy presentation. It never
schedules a second copy of the economic plan.

## File format v1

All offsets are bytes. Header integers are unsigned little-endian.

| Offset | Width | Meaning |
| --- | --- | --- |
| 0 | 8 | ASCII `S2RSAVE` followed by a zero byte |
| 8 | 2 | Version 1 |
| 10 | 4 | Payload byte count, at most 64 MiB |
| 14 | 4 | CRC32 of the payload |
| 18 | declared length | Exactly one payload. No trailing bytes. |

The payload uses Serde with bincode 1.3.3, little-endian fixed integer
encoding, 64-bit collection lengths and 32-bit enum indices. Top-level
order is map name, scenario, landscape fingerprint, installation fingerprint,
simulation, pending commands, topology and logistics. Ordered maps and sets
give stable iteration. Native memory addresses, Rust struct padding and
installation paths have no role. Only a relative map identifier is stored.
The slot file needs no separate directory index.

**Schema changes require review.** Serialized field order, enum order and
the meaning of each value are part of v1, including nested engine types.
Bump the version before changing this contract. For a supported migration,
keep the old reader separate, translate explicitly and test exact continuation.
Otherwise reject the older version. The reader accepts v1 through [v22](#native-campaigns-v22).
Identical checksums do not prove compatibility across changed engine logic.
Record the build and compare typed checkpoints and ordered outcomes in tests.

## Campaign extension v2

A basic campaign slot has version 2 in the same envelope. Its payload is the
original settlement record followed by campaign state. The original command
tags keep their indices. Settlement writes continue to use v1 unless
a pending road command or player interaction requires a newer extension. The campaign record includes the mode, chapter,
source fingerprint, rivals and their economies, active events, counts,
permissions, sight, contacts, casualties, journeys, ships, result and unlocks.
The script and diary are rebound from the local installation. No reference
text, art, executable tables or sound samples belong in the slot.

Startup selects the corresponding chapter before restoring, including
`--load`. Inside a game, use a matching chapter and map. Loading the same
map in sandbox mode cannot supply campaign inputs. Validate side counts,
depot identity, graph indexes, common ownership, actor routes and the
mission fingerprint before replacing the current replay. Host unlock files
are independent of replay. A victory adds the current and successor bits.
See [M009](M009_CAMPAIGN.md) for validation limits and unresolved behavior.

## Pending road command extension v3

Absent v4 state, a future stamped `Command::RoadTo` selects version 3.
The command tag follows the campaign order and stores the player and
destination. The settlement record is followed by an optional campaign
record, with the bincode option tag. Re-encoding rejects a mismatched
envelope. A normal open draft, completed road and the updated gameplay
generator fit the original fields. Once those pending commands have run,
settlements without newer state again write v1 and campaigns v2. Earlier builds cannot resume
a v3 snapshot. The host click queue remains outside every snapshot.

## Player interaction extension v4

The header, checksum, length limit, slot metadata and atomic replacement
are unchanged. Version 4 stores the v3 settlement and optional campaign
pair followed by one interaction record. Use it for nondefault settings,
field activity or signs, demolition losses by material, standalone troop
journeys and ranks, campaign field-defense alarms, new pending order tags
or the new transfer, evacuating porter and expedition duties. Commands
and duties append tags. The two campaign reinforcement fields keep their
original binary order. Reject a duplicate standalone roster in a campaign
or an alarm in a single settlement. Validate policy bounds and references,
worker and expedition associations, routes, ranks and campaign context
before switching the live game.

New host sessions initialize one requested HQ soldier per rank. Old
snapshots keep their counts and zero reserve targets. Old campaigns with
geologists migrate the active party into the common worker system on
rebind. Preserve position and completed attempts without recruiting twice.
Legacy signs start with minimum size and a fresh lifetime. Routes and waits
can change on migration. M013 reads permanent exploration directly. The
removed observer cache was never serialized. See [field migration](M012_EXPEDITIONS.md#compatibility).

Only write v4 when required. An older executable cannot read v4. Keep an
older slot or backup for rollback. Reading v1–v3 does not guarantee that
future ticks follow the old engine's results after a behavior correction.
Within this version the replay, shadow continuation and snapshot tests
check the same inputs at the same tick.

## Pending specialist requests v5

The M012 dispatch correction writes version 5 only while a flag order
awaits resolution. It appends the ordered sequence of flag IDs and jobs
to the v4 payload. Repeated entries are legal. Each represents one
accepted request with no worker or tool charged yet. Validate the job
and owned flag ID before resume. Restore source selection on the usual
16-frame phase from the saved topology, stock, reservations and outgoing
worker. Never reconstruct an order from a window or a mouse event.
The checksum, size bounds, canonical re-encoding and atomic writes apply
unchanged. Once the queue drains, choose the earliest applicable v1–v4
layout again. Old binaries cannot read v5. Keep backups for rollback.

The [dispatch regressions](M012_VERIFICATION.md) resume while an entrance
is occupied and between specialist launches. They reject invalid jobs and
orphaned flag IDs, compare canonical bytes and continue the same inputs.

## Destruction and occupation in M013

The existing object overlay stores fire or ashes, size and visits left.
The sparse decay queue previously used for stumps also stores the next
row visit. Its wire position and type are unchanged. Loading validates the
object bits, countdown and a single matching future deadline, and rejects
conflicting flags and roads. Old snapshots with an already cleared site
stay clear. Use this build or later to continue a burning site. Earlier
readers lack the transition logic even if they accept the envelope.
Soldier offsets and stopped signs are derived from saved journeys and
management settings. No images, effect playback or camera state are saved.

## Traffic and wildlife v6

When any settlement has traffic history, improved flags or roads, a pack
assignment or wildlife state, write the v5 fields followed by one activity
record per settlement. Start with the human, then append rivals in scenario
order, including defeated sides. Each record contains sparse road ages,
upgraded segment and flag IDs, a segment-to-donkey index, animal IDs and
the next allocator, movement, rest and hunter bindings. The worker and
ware records remain authoritative for physical custody. The new rules
fingerprint covers the installed animal gait values. No sprite data is
serialized. Empty activity may still use the earliest applicable format.

Reject missing or extra player records, invalid land grades, dangling
assignments, a helper in a donkey slot, inconsistent animal positions or
populations and invalid motion or hunt targets. The original size limit,
checksum, canonical encoding, atomic replacement and rollback rules apply.

For v1–v5 the historical fingerprint remains valid. Start unrecorded road
ages at zero and assign stable IDs in node and group order to legacy
animals. Recover pending hunts from existing outdoor work. In a campaign,
merge earlier independent resource withdrawals against the original amount,
stopping at zero if the old sides jointly overdrew the deposit. Never take
back already delivered wares. New play stores the single resource delta in
the home topology. See [D64](DEVIATIONS.md). Older binaries cannot read
v6. Preserve backups. Roaming and the new traffic rules can change later
outcomes relative to replaying the same orders in M012.

**M017.4b.2 compatibility.** The [Roman IV wildlife repair](M017_4B_2_CAMPAIGN.md)
needs no format change. Only Roman IV can accept the previous landscape
fingerprint computed with every kind-zero order omitted. The remaining
map, campaign, installation, population, claim and motion checks still
apply. Rebind the historical delta first, then append the installed bear
orders at their original coordinates, with fresh IDs and no RNG draws.
Existing actors retain their identities. There is no history of where
the missing bears would have walked. New snapshots use the complete
fingerprint, so the repair cannot repeat or revive an actor lost in play.
WLD rabbit coats are saved as ordinary species changes. Restoring a save
retains its coats and gameplay generator state.

The same legacy fingerprint check reproduces the former in-bounds-only
WLD filter. It covers the 42 wrapped starts on GREEN and 30 on SASIA.
Rebind home and rival deltas against that same historical base. Preserve
the saved huntable population without adding prey or replaying old draws.
Subsequent snapshots express that population relative to the complete
wrapped base. Fresh starts include all of the wrapped records.

When opening a campaign via the launcher or `--load`, reconstruct its
base using the [Gold start order](ARCHAEOLOGY.md#roman-campaign-starts).
If **every** HQ in the snapshot matches the scripted roster, retain that
roster for compatibility with the earlier native placement. Locations are
always derived from the installation. Apply the same landscape, mission,
player, flag and depot checks in either case. An in-game load between
different starting landscapes still requires reopening via `--load`.

## Management and productivity v7

Write v7 if any settlement has nonzero sampled productivity history,
if a stamped `Manage::SetStoragePage` command is pending, or if physical
freight is awaiting a recipient. Otherwise retain the earliest applicable
format. These last two cases also need v7 because earlier readers do not
understand the new command or destination value. The new command is
appended to the enum. Existing command numbers and policy bits are stable.

Append a vector of 32 one-byte percentages per settlement to the v6
payload, in the same human and rival order as activity. Reject missing
or extra records, rates above 100 and nonzero rates in unsampled rows,
including the HQ. For v1–6 preserve each workplace's counters and start
the unavailable history at zero until the next sample. No simulation
step runs during import. Screen toggles and window switches stay local.

An unaddressed physical ware uses the unallocatable flag ID `u64::MAX`.
It must have physical custody at a real flag or with an eligible carrier,
no completed delivery, no next road and no pickup claim. A reservation
cannot use this marker. Reconstruct the retry index on resume. Retain
the existing checksum, canonical encoding, input limits and atomic write
path. Keep a backup for older builds. Policy and recovery changes can
alter later decisions even when the initial snapshot is identical.

**M013 recovery, all supported versions.** After validating the original
slots, pickups and inbound counts, resume checks each economy against
its own network. An incomplete building shipment waiting at a nonlocal
flag without a next road gets a route check. If that fails, release the
old intake claim and queue the existing ID. Preserve valid hops and
same-gate returns. Also release disconnected undeparted requests and
interrupt disconnected outbound porters. No changes to the envelope,
on-disk slot, CRC rules, clock or RNG are required. The first subsequent
save reflects the [recovered economy](M013_FREIGHT.md).

## Statistics, Post and free play v8

The writer retains the v7 body including every settlement's productivity
rates, then adds a history vector in the same human-first order, the
human mailbox and an optional free-game configuration. The history includes
unrolled production and melee wins. Mail retains event time, serial, location
and picture identity, even after the subject is gone. It stores a read
watermark. Pending read, delete or reminder commands require v8 even with
empty graphs. Filter selection, clock since the last host save, mixer state,
open windows and caches are transient.

Slot writes use `Replay::save_slot`. Prepare a snapshot without obsolete
30- and 60-minute notices or queued reminders. Apply that mailbox and
pending queue to the running replay only after successful replacement.
Never renumber letters or consume unrelated orders. Plain captures and
backups preserve their original contents. Exploration alone does not require a change to v8.
The legacy vessel reveal bit keeps its position in the record.

Decode checks roster lengths, dates, scale bounds and productivity. Resume
also checks the letter order, coordinates and message form. Free sessions
require a valid chapter-zero roster, installation fingerprint, cast, options,
winner mask and alliance state. Recreate starts with the recorded shuffle
seed. Rebind the military setting of each computer from its verified profile
before checking continuation. No campaign profile is read or advanced for a
free-game result.

Keep the earliest sufficient envelope for a session without these records.
Load v1–v7 without rewriting a slot. Preserve v7 rates, start with an empty
mailbox and allow historical plots to fill from the existing clock. Earlier
production, letters and victories cannot be recovered. An older free sandbox
retains its lone settlement. New records migrate the next explicit save to
v8. Older executables cannot read this version.

## Combat extension v9

An active duel, blocked approach, retained original builder or nonzero
opponent loss ledger selects v9. The extension adds the campaign's
builder, duel and blocked approach maps and one loss ledger per opponent
in settlement order. Validate the ledger count against the session.
The human ledger remains in its existing interaction record. Earlier
writers omitted computer losses, which cannot be inferred from remaining
stock. A duel stores
the defender rank, phase (including miss variant), elapsed ticks and field
interception flag. The existing battle, journey, alarm and RNG fields still
carry the participants, route, health, initiative and random stream.
An ordinary march alone needs no additional record. Older readers cannot
open v9. A save without extension state still uses the lowest applicable
format. The renderer's fractional step and observation windows are ephemeral.

[Follow-up orders](M013_FOLLOW_UP_ATTACKS.md) use the existing pending
commands and ordered battle records. Preserve each target's contiguous
column and its first fighter across restore. The gate defender and
inbound warehouse commitments are derived from the duel and journeys.
No new field or format version is required.

On restore, check participants, durations, field trips, blocked checks and
builder ownership. A queued retry keeps its target, current vertex and
number of consecutive blocked checks.
An old claim-only capture needs an actual garrison building and an occupying
rank. Move the post into the correct settlement before play. Reject missing
or conflicting records instead of granting free troops. This migration
does not reconstruct an already overwritten building or promise identical
future results for a battle begun under the old exchange timing.
Rebuild foreign occupancy from the restored topologies and economies.
No per-view cache is serialized. Preserve private backups of earlier saves.

## Validation and file replacement

1. Limit reads to a regular file and at most one byte past the maximum.
   Validate magic, version, declared length and checksum before decoding.
   Restrict the map hint to a relative WLD or SWD path. Automatic discovery checks
   the canonical target against the installation. Re-encode to reject
   duplicate or out-of-order map entries normalized during decoding.
2. Check both fingerprints, tick and phase agreement and pending order times.
   `src/roads/validate.rs` checks positions, adjacency, endpoints, segments,
   interior references and the draft. `src/logistics/validate.rs` checks
   stores and gates, IDs, staff, motions, workplace tasks, inventories,
   demand, scheduled world changes, freight ownership, physical slots,
   claims and incoming amounts. An interrupted walk can still reference an
   allocated, retired road until the worker makes its next movement decision.
3. `src/files.rs` checks a full encode, decode and resume before replacing
   a slot. The writer refuses installation directories, ambiguous parent
   traversal and non-`.s2rs` names. Create a unique sibling with exclusive
   creation and mode 0600. Write and sync the file, rename in the same
   directory, then sync the directory. Before rename, an error leaves the
   old file in place. A directory sync error after rename means durability
   is uncertain. A process killed before rename may leave an ignored temp file.
4. On load success, discard old host input, elapsed debt and render caches.
   The current pause and speed selections remain local. On rejection keep
   the active session and show an error. Releasing a dialog button cannot
   place an object on the map beneath it.

Use trusted local files. CRC32 detects accidental damage. It provides no
authentication. The fingerprints cover replay inputs. They exclude
unrelated artwork and offer no protection against deliberately forged files. Structural
checks do not prove that every possible state is reachable. The limit applies
to encoded bytes. Cloning and decoding take additional memory. Slots are
synchronous and assume one writer. Migration covers the documented
formats. There is no network storage, cloud sync or hostile-file sandbox.

## Slot identity and autosaving

The ten manual paths and one automatic path each contain a self-contained
native file. `src/files.rs` validates an existing manual slot with the native reader
and writes a `.previous.s2rs` recovery copy through the atomic writer before
replacing it. Move an unreadable or damaged file aside explicitly. Automatic
replacement requires a readable save and its matching companion record.
Only the dedicated automatic path can be replaced by the timer.

`src/files/metadata.rs` stores a 21-byte `.s2rs.info` sibling. The fields
are ASCII `S2I1`, a positive 64-bit write number, a byte for the selected
minutes, CRC32 of the entire encoded save and CRC32 of the preceding 17
record bytes. All multibyte values use little-endian order. These are
independent atomic writes. An interruption between writes can lose the
presentation settings. A missing, invalid or mismatched record leaves
the game loadable with autosave off. Old files get display numbers in
modification-time order, breaking ties by slot and skipping numbers in
use. The next write uses the highest observed number plus one. Deleting
the highest numbered file may allow reuse after restart.

Start a game with autosaving off. Reset the counter when the interval is
selected, after saving and on successful load. Restore the interval from
the loaded file's companion. The host checks for expiry once per completed
8 Hz tick, including each step of an accelerated batch. Capture between
ticks. Failure reports the error and retries at the next interval. No
turn, inventory item or random draw is spent on saving.

## Host and replay

The desktop consumes F1 and F2 during running play, and Ctrl+O and Ctrl+S
even during pause. Activate a row on release over the same button. The
window captures input until closed and leaves the clock running unless
paused. A manual save waits for the player to submit any unprocessed
construction input by resuming first. Autosaves include already stamped
orders and exclude raw input still in the host queue.
If a restored order owns the next sequence-zero slot,
the local action waits in the host queue. The simulation treats the stored
order exactly as in uninterrupted play. See [the report procedure](KNOWN_ISSUES.md#collecting-a-reproducible-report).

The host credits elapsed time at the previous speed before handling input.
V cycles through 1×, 2×, 4×, 8× and 16× only while running. The installed
clock and a multiplier label show acceleration. Paused time earns no steps. The accumulator retains the remainder and any due steps. Drain
batches of at most eight until caught up or a batch crosses the 6 ms host
budget. The budget limits when control returns to the UI. Each step always
runs all due work. Rendering can run at a lower rate than the simulation.

Every three seconds of stable running time, measure completed steps and
outstanding whole steps. A debt or a measured rate below 98% of the requested
rate triggers a title and terminal warning. `S2_TIMING=1` also prints ordinary
samples and recent FPS. The alert threshold suppresses short sampling jitter.
It never changes the playback rate or simulation. See [D38–D40](DEVIATIONS.md)
for departures from Gold.

## Evacuation extension v10

A destroyed headquarters, a consumed shelter-search opportunity,
a wandering figure or fading bones selects v10. The normal header,
payload limit, CRC, canonical re-encoding and atomic replacement remain.
The payload prefixes the appropriate v1–v9 body with three bytes in order.

| Byte | Meaning |
|---|---|
| 0 | Inner layout number from 1 through 9 |
| 1 | Bit per destroyed HQ in settlement order, human first |
| 2 | Shared search used this interval, zero or one |

The appended worker duty carries the remaining decision count. Zero
means newly displaced, before the first decision. Job, identity, node,
movement, orders, stock and RNG use the existing records. Static object
words and row deadlines preserve fresh and aged bones. Reject stock or
held soldiers in a destroyed HQ, impossible wandering timers, wandering
with freight, a skeleton on a flag or an orphaned casualty deadline.
Noncanonical flag bits fail the round trip. An older reader cannot open
v10. With no extension state the writer still chooses the earlier layout.
Legacy defeat records without a destruction event do not provide evidence
of who was evacuated. Loading them does not synthesize a retrospective
evacuation. See [verification](M013_RECONNAISSANCE.md).

### M013 · Removed junctions and settlement survival

Removing a flag must retire its routing queue count together with its
physical lots. A mismatch fails preflight restoration before any slot
replacement. The correction changes neither the format nor the validator.
HQ absence does not imply defeat. A surviving disconnected post still
projects territory, and a surviving store can accept evacuees. Earlier
saves cannot recover structures already destroyed by the old elimination
rule. See the [MISS201 regression and restoration checks](M013_SAVE_INTEGRITY.md).

## Maritime extension v11

The writer selects v11 for a recorded yard, a vessel, a harbor preparation
or freight state. The outer length and CRC cover the entire payload.
The first byte selects the inner campaign layout (2 through 10). Four
little-endian bytes give the length of the maritime records. Exactly that
many bytes encode preparations, recalls, inland claims, waiting items,
waiting ages and vessel assignments. The remaining bytes contain the
complete inner body, including its evacuation prefix when applicable.

Yard and vessel records preserve the prior field order. The topology
stores the partial hull. The worker's appended outdoor task holds the
shore and work pose, with movement, cargo and identity in the ordinary
worker records. The appended recall order preserves existing order tags.
Reattach the installed pose script and rebuild the water chart on demand.
Camera, presentation phase, window state and chart cache do not enter
the snapshot.

Validate lengths and canonical form before migration. Old assigned
loading vessels recover a preparation. Legacy paid yard work and builder
journeys finish through their compatibility paths. New builders travel
as employees. Check personnel, board ownership, pose range, water paths,
docks, capacity and unique cargo IDs on resume. A surviving cargo ship
can legitimately have no destination. Refuse an orphaned pickup or
a second owner of the same item. A v11 save requires an updated reader.
See [shipyard migration](M013_SHIPYARD.md) and [continuation checks](M013_SEAFARING_VERIFICATION.md).

## Trade routes v12

The v11 envelope retains its inner version byte, bounded extension
length, inner campaign, total length and CRC. Version 12 encodes a pair
in the extension, the v11 records and the authoritative trade state.
A queued trade order also selects v12, even before a first launch.
The command variant is appended. Without trade state or pending trade
orders the prior writer selection is unchanged. The last route number
survives deletion to prevent stale IDs from selecting a new route.

The extension records both sites, directional item ceilings and wait
bits, pause and interruption, assigned vessel indices and next sides,
empty pickups, held loads, inland bookings and import histories. Item
selection is optional. Zero means selected without a cap. The existing
vessel journey and freight manifest contain actual positions, people
and goods once. Resume validates vessel positions and journeys before
using those coordinates to index the sea chart. It then checks port
reachability and route assignments. Manifest limits, booking identities
and ownership are also checked. A missing port can
legitimately interrupt a saved assignment. An old load can still be
sailing after the player changes or deletes a route. Restore the editor
from live orders on reopening. Its page, hover and camera are host state.
See [trade checks](M013_TRADE_EVIDENCE.md#repeating-the-synthetic-checks).

## Maritime itineraries v13

The outer tag is 13 for a route command, names or a plan that
cannot round-trip exactly through v12. The bounded extension contains
the v11 records and the new trade state. The inner payload, length checks,
installation validation, checksum and canonical re-encoding still apply.
Older readers cannot load v13. Keep the original slots when testing.

The adapter expands each v12 pair in place into stops 1 and 2, revision
1. Each selected item becomes a transfer to the opposite stop. The old
next-side index still points into this order. A legacy pair can still
write v12 if the stop IDs, order, revision, names, item ordering and
pending commands permit exact conversion. This preserves existing slot
metadata. A name alone can require v13.

A plan records its last issued stop ID, revision, pause bit and ordered
stops. Each stop owns its site, departure policy and transfers keyed by
receiver ID and ware or profession. Zero is unrestricted. Unloading is
the inverse view. Each shipment keeps its original source, final flag,
identity and history. The delivery voyage names its next physical call
separately. The extension also retains waiting holds, empty calls,
assignments, interrupted routes, inland bookings, visited-port counts and
bitmap names by harbor site, stable vessel index or route ID. Host draft,
text cursor, chart caches and selection disappear on load.

The in-game loader resolves the target against the installation using
startup rules. An explicitly supplied external map can be reused for
its matching identity. The candidate runs the ordinary map, mission,
asset and save checks before replacing any active state. A bad CRC,
incompatible world or unavailable asset leaves the old game playable.
The slot interval comes from the target metadata. Session replacement
keeps host speed, pause, sound settings and logical resolution.
See [verification](M014_MARITIME_VERIFICATION.md).

## Manual vessels v14

A dedicated vessel or a queued `MaritimeOrder::Transport` requires
the v14 envelope. The extra block contains the existing freight records,
the v13 trade state and an ordered table keyed by vessel index. Keeping
that table outside the v13 layout allows unmodified v13 payloads to
round-trip. An empty hold under player control still requires v14.
Releasing or assigning the last manual ship permits an earlier version
when the remaining records and commands fit. Preserve older slots if
returning to an older executable.

Each row contains real cargo identities and types, log origins, the
destination flag, berth, departure flag when known, interruption bit
and automatic unloading choice. Movement progress stays in the vessel's
existing journey. Import histories use the same receipt table as service
freight. A diversion retains the departure while that harbor survives.
Losing the source at sea clears that reference. Losing the destination
ends the order and retains the load. A site name survives reconstruction
independently of these flag identities. Empty rename input in a reset
command removes the custom label.

Queued transfers record exact item counts and the source or receiving
dock for validation at execution. Loading and discharge each complete
within one simulation step. There is no intermediate inventory claim.
Unconfirmed desktop quantities and course previews have no save record.

The reader checks the outer length and checksum, inner version, map,
installation, water path and arrival berth. A manual hold must fit the
shared capacity, have unique unused identities with matching history and
be disjoint from service, expedition and ordinary freight custody.
See [continuation tests](M014_MANUAL_VERIFICATION.md).

## Waterway service v15

When an economy tracks water staff or an equipped helper returning after
removal, a v15 envelope prefixes the existing payload with one byte for
its inner version (1–14). The outer length and CRC cover both. Land-only
sessions retain their prior codec. Two enum cases are appended for a
recovering boatman and an equipment shortage. Existing worker fields
carry the recruitment endpoint, motion, return directions and cargo ID.
The regular order queue owns reserved boat wares. The equipped inventory
counter must equal the number of equipped workers, including returns.

For an older file first check its original canonical bytes. Then add one
empty staff slot and pending order per water segment in each economy.
No stock changes during migration. Reject inconsistent new records,
including active load entries without a serving worker, invalid recruitment
ends, excessive water lengths and unmatched equipment. Operational routing
labels are derived again. Keep live pickup claims and next hops across
restore. An old binary cannot continue v15. Retain the original save
when testing a newer writer.

## Siege v16

While a shot is loading, in flight, producing dust or reloading, wrap the
ordinary campaign payload in v16. The outer payload starts with one byte
for the inner version (2–15) and a little-endian u32 byte count for the
ordered siege records. Those bytes precede the unchanged inner payload,
including an optional v15 waterway envelope. The normal size limit, CRC
and canonical encoding checks cover the whole payload. Idle weapons
need no wrapper.

The key is firing player and local entrance ID. Records carry start tick,
source, intended target, actual landing and direction. The authoritative
tick recovers the phase, including whether impact has already happened.
No second queue or random draw is needed. The ordinary snapshot retains
the RNG, worker, stock, committed consumption and outstanding cargo.
Rebinding checks player and source uniqueness, age, canonical coordinates,
range, drift and direction. The firing player's local flag counter must
cover the entrance ID. If the flag still exists it must be southeast of
the recorded launcher. Removed flags leave no position record. A destroyed
launcher, a removed entrance or a changed landing occupant is legal.

Decoration 3 persists in the usual topology object overlays, even when
the last cycle has finished and the v16 wrapper is absent. A replacement
updates those overlays within the simulation tick. The impact phase
already contains the changed garrison, worker assignments, military
losses and landing object. Restoring it cannot kill the resident again,
recreate a demolished post or place a second decoration.

Older saves start without new cycles. Honor a legacy pending hit on its
old due tick if the saved target owner still holds the tile. The stone
has already been spent. Never infer additional ammunition, targets or
previous misses from usage counters. Earlier binaries cannot read v16.
Keep an older backup for those builds.

## Surveys v17

The [survey controller](M016_5_VERIFICATION.md) can have a flag order
waiting for dispatch, a worker in the field, temporary signs and private
knowledge of previously visited terrain. The old interaction and dispatch
records cover only the home settlement. An expedition worker in a rival's
ordinary roster needs its matching assignment on load.

Use v17 only when a campaign has survey memory or rival field work,
including pending orders. Inside the normal length and CRC envelope,
store the inner campaign version byte (2–16), the little-endian u32
extension length, the extension and the entire inner payload. A siege
in progress can therefore have outer version 17 and inner version 16.

The bounded codec stores home controller memory (for the tournament
pilot), then a vector in rival order including defeated settlements.
Each entry contains the existing field assignment and sign data, the
pending flag and job queue, and that owner's survey memory. Memory
contains an optional order position, a set of visited mountain cells
and a map from reported position to mine kind, strength and report tick.
No resource plane is stored here. Home orders and live home field work
continue to use the existing records.

Territorial loss removes queued orders immediately. If it happens after
the field pass, an active specialist can still reference a removed flag
until the next pass. Accept a previously allocated ID for that worker.
The simulation never reuses IDs and checks the flag before acting.
Reject unallocated IDs and flags held by another owner. Preserve the
original recall tick, worker ID, equipment, position and motion.

Reject an invalid inner version, truncated extension, absent campaign
or inconsistent roster count. Restore before ordinary validation, which
checks coordinates, sign lifetime, worker and flag references, assignment
state, report kind, strength and time. Versions 1–16 start without
computer survey history. No map query reconstructs past discoveries.
Older executables cannot open v17. Keep a pre-survey backup for them.

## M017.7 · Optional settlement pictures

A successful interactive slot save can add a sibling `.s2rs.preview`
outside the installation. It contains only the camera view of the world.
The [Cozy browser](M017_7_COZY_BROWSERS.md#save-pictures) checks its
length, version and fingerprints. The snapshot and `.info` transaction
is independent. Pictures are optional, local and safe to omit when
copying or recovering a slot. Previous-slot backups retain their
existing snapshot and metadata arrangement. The Cozy load browser uses
the snapshot fingerprint even when a picture is absent. If the file
changes under an open preview, select again from the refreshed list.

## Military Academy v18

A v18 wrapper has one inner version byte (1 through 17), a little-endian
u32 record length, serialized opponent management records in roster order
and the complete inner payload. The ordinary length, checksum, codec
limit and canonical re-encoding checks include the new records. Require
exactly one record per rival including defeated seats. Only production
and coin switches and HQ reserve orders are kept there. The scenario
rebinds the seven original military percentages. Human controls remain
in the existing management extension.

After the opponent records, an optional vector in the same record area
contains only non-default occupancy targets in ascending (seat, flag)
order. Seat zero is the home economy. Each entry holds a u8 seat,
a flag ID and a u8 target from 0 to 11. Check seat, ordering, workplace
and roster size. Absence means twelve places. A pending occupancy command
also selects v18. Existing command numbers stay unchanged.

The Academy is appended to the building enumeration, with native ID 32.
The original 32 catalogue entries including HQ retain their numbers.
Use the wrapper for a live or pending Academy or any changed rival
orders. Earlier saves without these features keep their historical
encoding. Older executables cannot read the wrapper.

Ready academies have no ordinary employee. Rebuild each roster from
workplace worker IDs. Validate the current target (at most twelve), rank, approach,
entrance, indoor position, occupancy flags and coin capacity. A graduate
is an ordinary returning general. No duplicate personnel list, synthetic
output ware or second training clock is serialized.

The six-coin update keeps v18. On resume, a staffed Academy with exactly
two coins in stock and transit combined regains its entry in the coin
demand index. Earlier builds omitted that entry when both slots were
claimed. This applies to every seat after canonical decoding. No stock,
shipment or timer changes during the repair. Validation still reconciles
individual shipments and rejects totals above six. Older two-coin builds
can reject new saves even at two coins because the demand index differs.

## Field defense v19

A field alarm still holds its v4 rank and remaining journey. That route
forgets its origin as steps are consumed. Use v19 while an interceptor
has a source, a survivor is walking back, a rival has an alarm or an
overtaken attacker has already triggered an alarm.
Older readers require every alarm to belong to player zero, including
declines. A one-byte inner version (2–18) and a little-endian u32
record length precede the extra records and the unchanged inner payload.
The records are an ordered map from attacked building to dispatch
building and a vector of homebound trips in return order. Each return
has an owner, rank, destination and journey. An optional trailing set
lists targets where the second attacker has already triggered an
alarm. A soldier who overtakes that attacker at the gate gets a separate
decision. Omit the set when empty. No copy of an active fighter or
extra RNG state is stored.

The first attacker at the target identifies the defending owner. Check
the journey against that attacker, validate the source and reject
unowned destinations, invalid ranks, waits or routes on resume. A
return must enter through the southeast flag and fit the garrison
alongside the resident, reinforcements and other commitments. A
capture or demolition drops the old source link. A legacy interceptor
without that link rejoins its own settlement through ordinary field
recovery. Never infer its home from the closest post.

Old readers cannot open v19. Once all returns and source links are gone
and no rival or second attacker has a pending alarm record, use the
earliest sufficient envelope again. Future combat draws can differ after
the gameplay correction.

## Campaign diplomacy v20

Write this envelope only when a human sortie has cleared one or more
scripted campaign links. Immediately after the standard header store
the inner version as a byte (2–19), then one byte of broken links to
seat zero, then the entire unchanged inner payload. Bits 1–6 identify
the other seats. Reject zero, the self bit, bit seven, Free Play,
missing campaign data and invalid inner versions. The checksum covers
both bytes and the nested payload. Older readers cannot open v20.

On resume use the bound mission's original directed rows. The mask
must be a union of possible one-hop breaks and cover every live human
column. No computer pair can change. Clearing links in both directions
does not create reciprocal links where none existed. Human Free Play
secession remains in its existing record. A pre-v20 campaign with a
human column still in the field supplies evidence for the corresponding
break. Earlier completed attacks have no reliable history to migrate.
A bombardment or captured territory alone is insufficient evidence.
The record validates possible changes, not the authenticity of past
commands. The diplomacy state survives after the last battle ends.

Scout orders and journeys continue to use the existing field and
[survey records](#surveys-v17). The controller identity is rebound
from the verified setup. Target lists, scores and paths under
consideration are temporary. Dispatched columns use ordinary battle
records. Files with unchanged diplomacy need no new envelope.

## Offensive history v21

The optional outer record follows the v19 framing. It contains a
one-byte inner version (2–20), a little-endian u32 extension length,
the offensive history and the previous payload. The normal size,
checksum and canonical re-encoding checks include the whole record.
The extension is limited to 4,096 bytes. It can wrap the campaign
treaty mask, the field defense record and the other existing layers.

The history holds up to eight recent operations per seat. Each records
the sides, target, opening and optional capture ticks, observed pennants,
relative strength, starting recruitment, promotion and casualty counters,
committed soldiers, losses, victories and whether support has left.
The graph samples, actual troops, garrison orders and roads remain in
their existing records. Rebinding checks seat and map bounds, chronology
and counts. Empty histories omit the extension. Older saves resume with
empty memory and keep any live mixed-rank marches. Only new computer
orders require generals. Older readers cannot open v21.

## Native campaigns v22

Only [native TOML campaigns](NATIVE_CAMPAIGNS.md) wrap their existing
campaign payload in v22. The normal header and CRC cover the payload.
One byte selects an inner campaign version from 2 through 21. A
little-endian u32 gives the byte length of a bounded (8192 byte maximum)
bincode record, followed by that record and the inner payload. Existing
Gold and Free Play writers retain their version selection.

The record stores campaign and mission IDs, reached event indices, pending
indices in arrival order, undelivered reward indices, per-kind completion
totals, the next dialog tick and the current diary page. The inner
campaign retains the open and last displayed entry, outcome, exploration,
contacts and stock. Two appended mail variants represent a receipt index
and victory. The ordinary post record preserves read and delete state.

Rebuild the base from the external ID pair. The campaign fingerprint
includes the exact TOML and selected map bytes, Gold cast and AI records
and resolved inventories. Validate the map name, roster, mission number,
landscape, rules, event indices, ordering, page bounds and outstanding
deliveries before replacing a live session. Fresh setup runs on the
temporary base. Restored stock and trigger state replace that setup.
The engine never loads an absolute path, story text or executable code
from the extension. Progress belongs to the host and is independent of
the replay. See [M020.1 verification](M020_1_VERIFICATION.md).
