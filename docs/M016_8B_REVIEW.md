# M016.8b · Review of inactivity, territorial losses and planning cost

The [first comparison](M016_8B_INITIAL.csv) and [original verification](M016_8B_VERIFICATION.md)
describe the candidate entering review. The [final comparison](M016_8B_COMPARISON.csv)
uses the same M016.8a reference, rosters, settings and intervals. These
are deterministic matches, not independent samples of human play.

## Why the six games stayed peaceful

I replayed each quiet start and both long quiet endings with a diagnostic
build of the incoming candidate. At each target that passed the headcount,
strategy and legality checks I counted generals in posts, on the same
continent within 42 steps, available after leaving one, allowed by ordinary
sortie settings, and finally available after the AI guard. These are
repeated observations of prospective columns, not separate battles.

| Through 100k | Recruits | Gold mined | Coins made | Promotions | New generals | Short columns |
|---|---:|---:|---:|---:|---:|---:|
| Kampf in der Mitte 1234 | 33 | 7 | 0 | 0 | 0 | 486 |
| Kampf in der Mitte 42 | 37 | 26 | 11 | 29 | 7 | 477 |
| Kampf in der Mitte 8675309 | 38 | 31 | 11 | 14 | 2 | 198 |
| Vier Inseln 1234 | 169 | 23 | 3 | 1 | 0 | 1,737 |
| Vier Inseln 42 | 155 | 17 | 7 | 14 | 2 | 2,060 |
| Vier Inseln 8675309 | 169 | 29 | 2 | 1 | 0 | 995 |

All 18 seats recruited, but nine mined no gold and only three trained
generals. On Vier Inseln even the two graduates on seed 42 were absent
from eligible posts at the sampled opportunities. On the duel at 8675309
the best ordinary allowance was one. On 42 the home pilot had enough
in nearby posts 12 times but never enough after the normal distance and
sortie shares. Removing the extra guard alone would not have opened a
single attack in the six starts. The [supply histories](M016_8B_VERIFICATION.md#gold-availability)
distinguish scarce deposits from late minting and incomplete promotion.
All six eventually fought.

**Kampf in der Mitte 42.** After the last order at 196,520, seat zero
still held 28 generals in its posts. In all 209 checks after 250k against
(112,56), 26 were within reach and 16 could leave if every post simply
kept one. The normal share and distance reduced that to four, the extra
guard to zero. The target required five. There were no generals in stores
and 51 post vacancies at the end. Training alone cannot concentrate an
army already spread across 37 posts.

**Vier Inseln 42.** After 203,961 the leading seat one had 44 generals
in posts and none in stores at the late checks. At most 20 were within
reach, ten could leave keeping one, and two qualified under ordinary
rules. Of 638 checks after 250k, only 51 would have passed without the
extra guard. All were against (104,140), where two were needed and
one could leave safely. The other seats had no generals at their
448 checks. Seat zero had mined 119 gold but made only one coin after
losing coal access. The commander declines a marginal opportunity. I
kept the guard and rank checks. One outlying victory can sever an
entire district, and the same is true of a defeat.

## What broke the road network

I paired each road_cut with reconnected or cut_removed on the same
seat and building, keeping unmatched intervals open. In the eight
competitive 300k runs 679 intervals ended with restored access
(median 371 ticks, 552 within 3,600, 14 over 50k). Another 206 ended
in removal, 34 after more than 50k. Of the 111 open intervals, 108
were already over 50k old. The cutoff establishes persistent isolation,
not proof that a future territorial change cannot help.

The 111 include 75 cuts at loss of a post, five at HQ loss and 26
freshly taken posts. The corresponding M016.8a counts were 21, zero
and four. I traced territorial pruning in the initial build, including
two continuations from tick 150k. The table counts standalone junctions
and subsequently removed segments. Removing a junction also destroys
its adjacent roads. The last column counts buildings still isolated at
300k from that event.

| Map, seed | Tick | Losing seat | Post lost | Junctions | Further roads | Open |
|---|---:|---:|---|---:|---:|---:|
| Vier Inseln 42 | 176,307 | 3 | (150,69) | 2 | 0 | 21 |
| Vier Inseln 8675309 | 208,064 | 2 | (76,119) | 5 | 0 | 14 |
| Der Ring teams 1234 | 180,198 | 3 | (50,98) | 1 | 9 | 11 |

The five other persistent cuts preceded combat. In the duel on 1234
seat zero lost a road at 56,722. On Vier Inseln 42 seat zero lost a
junction and two additional roads at 32,741 and four roads at 46,839.
Seat two lost one road at 64,891. On 8675309 seat two lost one at
66,143. The border update removed routes crossing lost cells as
settlements expanded. These were neither attack orders nor discretionary
demolitions to make room for a building. The attacker does acquire
outposts faster than it can supply them, but the larger problem in
the aggregate count is the damage left in the losing economy.

**Correction.** At (106,60) in the duel a legal approach required 23
steps to reach a served flag. Other enclosures faced a usable segment
but no reachable junction. After both normal repairs fail, competitive
Free Play can try one approach up to 24 steps every eighth construction
review. It rotates across cut gates and only extends the search for
a component with a staffed post. A branch off an existing land road
costs a second available helper and a three-step preference for an
existing junction. Simulate both edits before issuing either. Nothing
is placed on a failed plan. This uses the ordinary road controls and
does not reclaim lost land, cross water or force carrier availability.

## Where the CPU time went

I timed sections of the incoming attack planner separately with the
thread CPU clock on the X270. The sample includes the five hostile
maps on 1234 and the two quiet maps on 8675309 at 100k plus the two
quiet maps on 42 at 300k. This instrumented sample includes clock
overhead and is distinct from the 48-game comparison.

| Section | Calls | CPU seconds |
|---|---:|---:|
| Observed targets | 17,551 | 0.801 |
| Consolidation and active battles | 16,903 | 0.052 |
| Strength history and own replacement data | 251,012 | 0.680 |
| Legality including frontier disk | 243,522 | 12.987 |
| Source eligibility and ranking | 204,523 | 3.333 |
| Opening requirement and memory | 26,146 | 0.075 |
| Follow-up requirement | 87 | 0.0002 |
| Scoring | 125 | 0.014 |
| Physical approach paths | 214 | 0.522 |

The planner was checking the frontier for targets the army could
never reach in strength. Now the observed target must first pass the
strategy and headcount checks. Build one list of eligible posts per
decision, retaining per-target distance and share. Frontier authority
still precedes the first random draw, the diagnostic readiness event
and every dispatch. There is no cross-tick cache or new save state.
History, retry memory and reinforcement tests were relatively cheap.

## Final measurements

The X270 (i5-6300U) ran concurrent single-threaded matches under a
variable desktop load. Use the [same commands](M016_8B_VERIFICATION.md#reproduction-and-measurement-definitions)
with `S2_AI_LATENCY=1` on the test process and capture stderr. Sort the
last field of `latency attack` lines as nanoseconds and take nearest-rank
percentiles. The original measurements had no latency stream. I replayed
the incoming candidate in a separate optimized diagnostic build without
the section clocks for the distribution. All 2,268 seat samples matched.
That replay includes trace overhead and different code generation.

| Attack reviews | Calls | Total CPU s | Mean µs | p95 µs | p99 µs | p99.9 µs | Maximum ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| M016.8a, 48 | 177,427 | 5.74 | 32.3 | — | — | — | 38.10 |
| Initial M016.8b, 48 | 180,000 | 15.75 | 87.5 | — | — | — | 19.13 |
| Initial replay, 48 | 180,000 | 19.25 | 107.0 | 946 | 1,512 | 2,309 | 23.61 |
| Final M016.8b, 48 | 180,000 | 2.87 | 16.0 | 56 | 173 | 533 | 19.68 |
| Final, nine extended | 189,170 | 13.79 | 72.9 | 117 | 319 | 15,769 | 128.90 |

The long competitive attack total fell from 30.23 to 13.79 s. Build
CPU grew from 57.65 to 68.53 s for the 48, and 35.93 to 43.10 s for
the eight competitive continuations. Combined decision CPU thus fell
only from 73.40 to 71.40 s for the short sample. It is unsafe to
attribute the entire construction change to the extra repair search.
Most games never used it and the runs shared the host with other jobs.

**Outlier.** The worst long review exceeded one 8 Hz tick on Der Ring
free for all, seat three, between 185k and 190k. Replaying 150k–190k
alone peaked at 65.22 ms. A separate `S2_SEARCH_AUDIT=1` continuation
logged 138 field searches, 48 hits, 97 repeat keys, 1,101,618 visited
nodes and 1.10 s CPU in the shared field path routine. That routine
also serves non-attack movement. An individual failure can explore the
whole reachable area, with up to six routes checked per review. Repeated
endpoints do not prove an unchanged route under changing obstacles and
sight. No stale failure cache was added. The mean improvement does not
guarantee smooth worst-case pacing.

| Competitive games | Initial 15 at 100k | Final 15 at 100k | Initial eight at 300k | Final eight at 300k |
|---|---:|---:|---:|---:|
| Openings / failed / repeated failures | 92 / 14 / 0 | 94 / 14 / 0 | 230 / 25 / 11 | 233 / 23 / 5 |
| Supporting waves / won | 14 / 8 | 14 / 8 | 5 / 3 | 6 / 4 |
| Captures / held / linked | 70 / 68 / 51 | 72 / 70 / 55 | 201 / 182 / 155 | 206 / 191 / 172 |
| Deaths / attacking generals lost | 1,047 / 137 | 1,056 / 136 | 1,144 / 165 | 1,163 / 156 |
| Recruits / new generals | 1,449 / 592 | 1,449 / 593 | 1,523 / 763 | 1,527 / 789 |
| Land / disconnected buildings | 123,093 / 131 | 123,093 / 120 | 86,608 / 111 | 86,265 / 130 |
| Meals / boards | 11,374 / 29,054 | 11,375 / 29,059 | 18,122 / 40,899 | 18,308 / 41,321 |
| Defeated / surviving stalled seats | 0 / 1 | 0 / 1 | 2 / 2 | 2 / 2 |

No lower rank died attacking. Against M016.8a the eight long games
still reduced deaths from 2,054 to 1,163, raised general production
from 300 to 789 and increased retained posts from 150 to 191.
All six slow starts remained peaceful at 100k and fought later.
The duel on 42 gained five extra captures and last attacked at 198,200.
The losing side had just three posts at 300k. The duel at 8675309
last attacked at 216,920. From 240k onward seat zero had only one
eligible general on 421 prospective columns and one had none on 381.
Vier Inseln 42 stayed identical. These endings leave a role for siege.

**Repairs and regressions.** Four short and six extended games changed
checksum, each first diverging after a new repair. Four short repairs
immediately reconnected nine buildings. In the extended games 21
repairs (12 splits) reconnected 49, including 20 on the duel at 42.
On seed 1234 the capture of (106,60) at 126,720 received an 18-step
supply road 40 ticks later. Across all cuts 766 reconnected, 686 within
3,600 ticks, with median delay 204 ticks. Another 183 were removed.
Of 130 still open, 122 were older than 50k. Fresh captures account
for 18, losses of posts 104, HQ losses four and other cuts four.

The additional open cuts came primarily from changes of fortune on
Der Ring. Free for all ended with 12 more. Seat one alone retained
five cuts after losing (82,94) at 237,279 and eight after (86,89) at
244,053. The team game ended with six more, including 14 isolated by
the loss of (63,11) at 184,326 and six at (60,115) at 246,971. In both
cases seat two lost its HQ. A settlement without a depot cannot supply
a new road. The duel on 42 lost 208 meals as the stronger army took
five more posts, while the team game gained 406 meals. I kept the
change for faster actual recovery and better access to occupied posts.
It does not reduce every form of disruption or save a defeated economy.

## Final checks

* Formatting, strict Clippy on all targets and locked default tests passed
  (587 passed, 215 ignored). The release installed-data command in the
  [verification procedure](M016_8B_VERIFICATION.md#build-and-verification)
  passed 802 tests. The new isolated-road control requires spare workers
  for both segments, an actual new junction and a connected walking
  component. The separate historical comparison still produces the same
  two passes and six failing assertions as M016.8a. Installation and
  private save hashes were unchanged.
* The 48 matches and nine extensions agreed at all 609 overlapping
  seat samples. Protected Roman IV 1234 remained at `41c45eb4` at 300k.
  The developing campaign and fog controls reproduced the initial hashes.
  A live 50k reload reproduced decisions and inventories, 44 resumed
  hashes matched in a fresh process, and 17 older seat hashes matched
  at 150k before continuing under the new planner. The shuffled
  100k Free Play restore passed.
* The release build, inspect, baseline and routing examples passed.
  The native smoke test loaded the paused Roman I slot at the saved
  tick 26 and exited normally. SHA-256 for the release executable was
  `ffc9d2a0db82624fd4767debc9362968c488c5bbf127d95694b767533962a937`
  and for the tournament runner
  `913098d5f56bd6cc65cde6aaf9f09e938a08d0f23ad4d88e85906f169e07b3d7`.
