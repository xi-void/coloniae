# M016.4 · Iron, tool orders and the one-axe opening

31 December 2026 · [Earlier tool review](M016_4_TOOLS.md) · [Paired seats](M016_4_IRON.csv)

## What happened on Der Ring

**Observed native behavior.** Three builds matter here. The original
is `f63151f`. The first revision is the uncommitted planner recorded
in the [tool review](M016_4_TOOLS.md#one-starting-axe). It is the
**before** side of the new comparison. Replaying it reproduced all
158 summary samples, including passive seats, and every building and
material row. Pairing those results with the original measurements
also reproduced [the first CSV](M016_4_TOOLS.csv) byte for byte.

On seed 1234 the original made 142 weapons by 300k. The first
revision made 107. Both opened with no finished iron. The 35 missing
weapons break down into **30 fewer bars smelted, three more bars left
and two more tools made**. Neither run ended with a paid, unfinished
iron batch. The first revision used five axes and three pickaxes from
the shop. The original made six axes and left one unused. Diverting
two fewer bars to tools alone could never close the gap.

Three observations explain why the opening mattered.

* **Timber.** The first revision ordered for vacancies. A woodcutter's
  site founded at 39,160 was ready at 40,653. At 50k the sixth axe
  was still outside the depots and the workplace was waiting. The
  shop had made five axes, of which four had been equipped alongside
  the opening axe. The first iron mine opened at 78,765, compared with
  67,533 in the original. The original's surplus had hidden the wait.
* **Fuel.** The last coal source ran out at 150,621. The planner
  required six depot meals per mine including the replacement. Three
  competing mines implied 24 meals. Only 18 were free at 150k. No
  replacement was founded until 205,240 or completed until 208,941.
  At 175k and 200k weapons were stuck at 41 swords and 41 shields.
* **Recruitment.** Beer output stayed at 44 and recruitment at 50
  from 250k to 300k. A diagnostic replay at 254,440 showed seven
  complete kits, no beer and no free meals. Both coal mines had two
  loaves coming. The brewery was stopped with six water and no grain.
  The mill still received grain. One farm lacked a field, so the
  capacity test for adding another farm failed. At 300k the depots
  held nine swords, ten shields and nine iron. The kit target had
  stopped the armory. No additional tools were needed to recruit.

**Inference.** The early delay changes construction, transport,
prospecting and subsequent RNG draws. Matching an opening does not
isolate every consequence. Resuming the same positions after the
opening tests whether the later stalls have independent remedies.

## Planner controls

**Intentional engineering deviation.** The [original evidence](M016_4_TOOLS.md#evidence)
supports counting committed sites. The [distribution rows](ARCHAEOLOGY.md#m007-food-mines-tools-and-distribution)
are independent preferences. The following order policy is native.

1. Review current vacancies first. With a shop committed, consider
   the future trade of each actual construction site. Stores retain
   their builder. A possible future site or sign creates no order.
   The same walking district, specialist, helper, tool, assignment
   and delivery checks apply to both kinds of demand.
2. Select one staffed shop, preferring one already supplied. Set
   only the required tool to 100. If no iron is held or inbound,
   temporarily favor the shop using the distribution window's
   ten-point steps. On the tested profiles the armory and metalworks
   move to 0 and 100. A preference of zero still permits deliveries.
   An empty armory can yield a delivery to a connected shop already
   blocked on iron.
3. Use the existing 40-tick pulse between 240-tick construction
   reviews. Once a porter has departed with each missing ingredient,
   stop further orders while the inputs travel. Stopping earlier
   would cancel reservations at the source. Reopen for the batch.
   After payment keep the selection until the completion draw, even
   while stopped. Clear idle weights. Check the physical output
   through its return to storage before asking for the same tool.
4. Restore the opening iron weights once the bar is committed or
   there is no request. Campaign defaults here are 80 and 40. The
   four installed Free Play computer profiles use 100 and 100.
   The profile is derived again on load, like the other defaults.
   Live controls use the existing save fields. No recipe, timing,
   logistics, map permission, RNG or human control was changed.
5. Allow a replacement for the **last exhausted** coal or iron
   source when the staffed smelter's district has no free stock of
   that input and has a meal for the miner. Keep the existing crew,
   survey, site, construction and delivery requirements. Count food
   already at or going to active mines when a staffed bakery and
   waiting kits justify letting grain through to a dry brewery.
6. With no complete kit or free coal, pause mint orders if an
   enabled, staffed armory or smelter has the other ingredient but
   no fuel, shipment, active batch or blocked exit. Inbound coal ends
   this exception. Existing coin targets continue to apply.

## What the stress tests exposed

The first trial with early tool orders and tighter input control
reached 6,598 land and 116 ready buildings at 300k on `lastaxe`.
All five axes and twelve pickaxes had been equipped. Yet the armory
produced just 47 swords and 48 shields. The economy mined 332 coal
and spent 133 on coins, 112 on smelting and 95 on weapons. Eight
coal remained from a supply that included 16 at the start. There
were 102 ore and no iron. This motivated the narrow mint exception.
Retaining paid coin batches matters as promotions compete for fuel.

Two intermediate `retool` trials also showed why zero vacancies
cannot establish sustainability.

* **Seed 8675309.** At 35k there were two bars and a pickaxe on
  the way to storage. A fourth quarry had been founded at 33,880
  and would open at 35,469. A single available pickaxe cleared
  the entire allowance for both missing miners, even though the
  quarry also needed it. A sawmill founded at 35,080 consumed the
  budget for one pickaxe. By 100k there was one bar, no active
  mine and no tool-blocked ready workplace. Both mine proposals
  failed the funding test. The review now charges committed trades
  against a count of specialists, then usable unreserved tools,
  before counting spare miners and pickaxes. This is a calculation
  for proposals. Only normal hiring can equip a worker.
* **Seed 42.** An armory was founded at 28,600. After its hammer,
  the first shield took the last bar. Coal extraction continued,
  but the missing iron mine required a pickaxe. By 100k the
  district had 72 coal, no ore and no iron. When an ore or coal
  crew still needs funding, commissioning the armory now budgets
  for its first weapon as well as any missing hammer.

A third failure needed a different remedy. In the one-axe trial with
the mint change, a quarry, an iron mine and a coal mine competed for
miners and stonemasons. The last active coal source ran out at 215,325.
At 220k a single manufactured pickaxe was in transit and two completed
jobs needed a pickaxe. At 225k the iron mine was extracting again,
but the replacement coal mine had no crew. Through 300k the smelter
stayed at 120 bars, with none left. The armory stayed at 52 swords
and 53 shields. The 100k checks alone missed this cycle.

**Verified original behavior.** `game/trans_net_master.cpp:146–190`
can remove a staffed, exhausted workplace.

**Intentional engineering deviation.** The [native response](../src/logistics/campaign/computer/production.rs)
uses the player's demolition order only for a stranded replacement
coal or iron mine. Check for pending tools, returning workers,
bar supplies and active batches first. Select a staffed, exhausted
mine in walking range with the least stored food, then by flag ID.
Its remaining meals are lost. Keep the entrance flag and roads.
The [ordinary evacuation code](../src/logistics/recovery.rs) sends the
miner back to a depot. There is no new pickaxe or instant reassignment.

The site proposal matters as much as recovery. After protecting the
first bar on seed 42, the first iron mine opened at 33,165. The
armory opened at 39,405 and made 14 swords and 14 shields. But at
73,245 the only coal mine ran dry just after another quarry had been
founded. At 130k the quarry still had no pickaxe, and the planner
had rejected a replacement coal mine because it could not afford a
miner. The final review accepts a reachable staffed, exhausted pit
as a source of skilled labor for this replacement. A survey and a
legal, affordable site are still necessary. Do not demolish until
the replacement is complete and lacks a worker.

## Workshop controls

These are the [same four 100k districts](M016_4_TOOLS.md#controlled-workshops)
with 100 starting bars. The multi-store cases have two warehouses.
Tools are shown as made / equipped / left, including supplied tools.
The first revision and current planner made and equipped the same
tools in these trials. All other tool types were zero.

| District | Tools | Iron used before → after | Held in shop before → after | Swords / shields before → after |
|---|---|---:|---:|---|
| No requests | None | 0 → 0 | 0 → 0 | 0 / 0 → 0 / 0 |
| Armory only needs inputs | None | 100 → 100 | 0 → 0 | 50 / 50 → 50 / 50 |
| Two bakeries and a farm | Pins 2 / 2 / 0, scythe 1 / 1 / 0 | 94 → 99 | 6 → 1 | 45 / 46 → 48 / 48 |
| Two shops, one baker and one scythe supplied | Pin 1 / 1 / 0, scythe 0 / 1 / 0 | 97 → 100 | 3 → 0 | 48 / 48 → 49 / 50 |

No ready jobs were left unstaffed. With no demand, all 100 bars and
158 of 160 boards remained at HQ after construction. The two
multi-store runs used three and one boards in production. Each made
120 loaves. The remaining bar in the first multi-store run had
already departed. A player cannot recall it from the shop.

The [regression test](../src/logistics/campaign/tests/tools.rs) changes
the passive human's iron and tool settings and checks they survive.
It checks the rival's exclusive selection, temporary distribution
and return to idle settings. Two native save points cover the active
iron shift and a paid batch. Both copies continue for 4,000 ticks
before comparing complete checkpoints.

## Matched results

The [paired CSV](M016_4_IRON.csv) gives every automated seat and all
twelve tool types as **produced / equipped / still physical**. Equipped
counts helper conversions, including those using starting stock.
Existing specialists use no new tool. See [the definitions](M016_4_TOOLS.md#match-definitions)
for inventory and `ready_tool_short`. A waiting site, an assigned
worker and a job cut off from its stores are separate from that count.

| All AI seats, first revision → final | 100k, 13 games, 21 seats | 300k, 5 games, 6 seats |
|---|---:|---:|
| Tools made / equipped / left | 99 / 209 / 850 → 94 / 203 / 851 | 48 / 83 / 177 → 56 / 93 / 175 |
| Iron consumed | 718 → 723 | 404 → 482 |
| Ready jobs waiting on a tool | 8 → 6 | 6 → 6 |
| Finished weapons | 611 → 626 | 356 → 425 |
| Boards / meals | 11,041 / 4,012 → 11,314 / 4,084 | 8,629 / 3,364 → 9,271 / 3,420 |
| Ready buildings / posts | 1,110 / 442 → 1,116 / 445 | 434 / 226 → 445 / 223 |
| Land | 52,266 → 51,993 | 25,205 → 24,604 |

These are totals within each matched sample. The 300k set is a
subset of the games. All six remaining tool vacancies at both final
endpoints belong to the opening without a crucible or founder.

### One starting axe, seed 1234

| Measure | 100k original | 100k first revision | 100k final | 300k original | 300k first revision | 300k final |
|---|---:|---:|---:|---:|---:|---:|
| Axes | 6 / 6 / 1 | 5 / 6 / 0 | 5 / 6 / 0 | 6 / 6 / 1 | 5 / 6 / 0 | 5 / 6 / 0 |
| Pickaxes | 0 / 2 / 0 | 1 / 3 / 0 | 1 / 3 / 0 | 0 / 2 / 0 | 3 / 5 / 0 | 15 / 17 / 0 |
| Iron made / used / left | 46 / 40 / 6 | 42 / 39 / 3 | 45 / 44 / 1 | 154 / 148 / 6 | 124 / 115 / 9 | 154 / 154 / 0 |
| Swords / shields | 16 / 17 | 16 / 16 | 19 / 19 | 71 / 71 | 53 / 54 | 66 / 67 |
| Boards / meals | 575 / 279 | 493 / 239 | 605 / 303 | 1,863 / 941 | 1,523 / 707 | 2,112 / 980 |
| Ready buildings / posts | 57 / 25 | 59 / 26 | 63 / 25 | 107 / 64 | 102 / 57 | 124 / 66 |
| Land | 3,000 | 2,904 | 2,720 | 7,073 | 5,764 | 6,937 |

No ready tool shortage remained at either endpoint on any build.
By 25k the final shop had made one axe. By 50k all six axes were
equipped. The armory opened at 15,885 and the first iron mine at
50,493. The early frontier was smaller. At 300k, 72 soldiers had
been recruited, up from 50 in the first revision. The last 25k
added 190 boards, 75 meals, nine iron, seven finished weapons, six
ready buildings and 359 land. The two spent pits removed cost three
loaves in total. No bar or tool was recovered from them.

The final run matched the original's smelting and still finished
nine fewer weapons. Twenty bars went to tools, 133 to finished arms
and one to unfinished work. All manufactured tools were equipped.
The original spent six on tools and retained six bars. The final
frontier was 136 units smaller than the original. The larger economy
does not establish a military advantage.

### Replaying the same position

These are separate continuations with identical starting checkpoints.
The first two start from the first revision. The last starts from
the intermediate blocked coal mine described above.

| Save → endpoint | Event | Weapons before → final | Recruits | Ready | Land |
|---|---|---:|---:|---:|---:|
| 150k → 180k | Replacement coal mine opened at 154,413, previously 208,941 | 82 → 89 | 46 → 49 | 81 → 83 | 4,358 → 4,503 |
| 250k → 300k | Brewery resumed while kits were waiting | 107 → 123 | 50 → 65 | 102 → 107 | 5,764 → 6,207 |
| 225k → 300k | Spent pit removed at 225,160, replacement extracted coal at 227,325 | 105 → 130 | 58 → 71 | 116 → 122 | 6,700 → 6,764 |

Diverting grain had a cost. In the 250k continuation the endpoint
fell from 707 to 687 meals. No further tool was manufactured there.
In the 225k continuation the final planner smelted 151 bars by 300k,
up from 120. Replaying a position with all current decisions enabled
tests recovery. It cannot attribute every later change to one order.

### Other stressed openings

| Case and seed | Tick | Tools made | Iron used | Swords / shields | Boards / meals | Ready / posts | Land |
|---|---:|---|---|---|---|---|---|
| One axe 42 | 100k | 7 → 5 | 47 → 47 | 20 / 20 → 21 / 21 | 539 / 246 → 602 / 218 | 57 / 20 → 58 / 24 | 2,576 → 2,544 |
| One axe 8675309 | 100k | 9 → 5 | 61 → 55 | 25 / 26 → 24 / 25 | 590 / 247 → 617 / 267 | 64 / 23 → 59 / 25 | 2,775 → 3,044 |
| One crucible 42 | 100k | 26 → 26 | 51 → 58 | 12 / 12 → 16 / 16 | 550 / 187 → 301 / 252 | 63 / 27 → 62 / 26 | 2,878 → 3,015 |
| One crucible 8675309 | 100k | 24 → 24 | 33 → 31 | 4 / 4 → 3 / 4 | 575 / 154 → 522 / 195 | 56 / 23 → 59 / 25 | 2,706 → 2,746 |
| One crucible 1234 | 100k | 22 → 23 | 47 → 44 | 12 / 12 → 10 / 11 | 499 / 180 → 563 / 131 | 62 / 30 → 60 / 27 | 3,047 → 2,831 |
| One crucible 1234 | 300k | 22 → 25 | 50 → 67 | 14 / 14 → 21 / 21 | 1,834 / 549 → 1,961 / 489 | 78 / 46 → 69 / 35 | 4,700 → 3,589 |

No ready tool shortage remained in these final samples. On seed 42
the replacement coal mine opened at 78,909. Demolition at 79,000
cost one fish and one loaf. A continuation from the 35k checkpoint
reached 67 iron and 41 weapons at 130k. On 8675309, resuming the
other 35k position reached 31 iron with all nine new pickaxes
equipped by 100k. Both cases are in the installed regression.

**Construction delay on 1234.** By 300k the one-crucible economy
had produced 25 tools, equipped 25 including the opening crucible,
and retained a rolling pin. A second bakery was founded at 140,680.
It had a builder at 141,726. Its pin waited in storage. Three sites
occupied all project slots, including the slot needed for mine
replacement. The last active mine ran dry at 244,077. The settlement
had 1,794 boards and 186 stone at HQ at 300k.

There was no road cut in the samples. The cumulative failed supply
counter rose from 23,638 at 150k to 86,456 at 300k. The
[source search](../src/roads/routing.rs) includes congestion and
has a cost limit of 250. This is consistent with a freight bottleneck.
The measurements do not identify a single offending segment.
The [construction queue](../src/logistics/industry.rs) resumed sending
site materials at 297,119. The guardhouse opened at 301,629 and a
new coal mine at 305,949. The bakery opened at 352,605. At 355k
both pins had been equipped. A separate continuation matched all
11 shared summary rows and reached five active mines, 98 bars
smelted, 29 swords, 30 shields, 79 ready buildings, 39 posts and
3,983 land at 375k. This is a long delay even though work resumed.
No freight costs, routing limits or construction slots were changed.

**No crucible or founder.** Both `depleted` runs remained at
22 ready buildings, 11 posts, 1,456 land and six tool vacancies
at 100k and 300k. The [six trades](M016_4_TOOLS.md#no-crucible-or-founder)
still cannot bootstrap iron. Both runs made zero tools, iron,
weapons, boards and meals.

### Ordinary play

Across the 14 ordinary seats at 100k, weapons rose from 432 to 437,
iron used from 440 to 444,
boards from 7,795 to 8,104 and ready buildings from 727 to 733.
Meals fell from 2,759 to 2,718 and total land from 33,924 to 33,637.
Posts stayed at 282. The one ready pickaxe shortage cleared.
Only the duel seats manufactured tools. The grain, fuel and mine
decisions also affect players with sufficient starting tools.

| Seat at 300k | Pickaxes made / equipped / left | Iron used | Swords / shields | Ready / posts | Land |
|---|---|---|---|---|---|
| Solo | 0 / 1 / 1 → 0 / 2 / 0 | 93 → 116 | 46 / 47 → 58 / 58 | 102 / 62 → 110 / 68 | 6,704 → 6,743 |
| Duel 0 | 13 / 15 / 0 → 5 / 7 / 0 | 75 → 69 | 31 / 31 → 32 / 32 | 99 / 43 → 83 / 35 | 5,061 → 4,426 |
| Duel 1 | 5 / 7 / 0 → 6 / 8 / 0 | 71 → 76 | 33 / 33 → 35 / 35 | 31 / 7 → 37 / 8 | 1,520 → 1,453 |

Seat 0 had no active mine at 300k. The replacement at (97,77)
opened at 298,125. A spent pit was removed at 298,360. The new
mine extracted coal at 302,205. Through 325k this seat made eight
more bars and seven more weapons. The first revision made none
in that interval. Neither final seat gained land in it. Seat 1
had 17 disconnected buildings at 300k. These are opponents in a
single match, so the two results are dependent.

## Reproduction

Use the [original case definitions and shell commands](M016_4_TOOLS.md#reproduction)
with a fresh absolute `runs` path and `side=after`. The two sides of the
present comparison used the same German Gold installation, release-mode
test runners, seeds, seats, intervals and 50k checkpoints. The preserved
first revision runner had SHA-256
`6cfda5d6c2140468d3981c838244336b35582b1df941e14b687bd19fbca4c931`.
It was an intermediate build, never a separate Git revision. Use the
first report's **after** rows as the reference when only the repository
is available. The following checks reproduce both sides from the
reference and fresh output. The pairer also checks physical balances.

```sh
python3 -B - "$runs/after" <<'PY'
import csv, sys
from tools.ai_tools import KEY, results

def seats(path, build):
    with open(path, newline='') as stream:
        return {tuple(row[k] for k in KEY): list(row.values())[5:]
                for row in csv.DictReader(stream) if row['build'] == build}

report = 'docs/M016_4_IRON.csv'
assert seats('docs/M016_4_TOOLS.csv', 'after') == seats(report, 'before')
actual = {k: list(map(str, v)) for k, v in results(sys.argv[1]).items() if k[2] != '0'}
assert actual == seats(report, 'after')
PY
cargo test --locked --lib one_batch_per_missing_tool
cargo test --release --locked --lib tool_soak -- --ignored --nocapture
cargo test --release --locked --lib retooling_supplies_its_own_miners -- --ignored
cargo test --release --locked --lib last_axe_keeps_expanding -- --ignored
```

For the independent replay use fresh directories outside the paired
folders. Leave `S2_AI_INTERVAL=25000` and `S2_AI_SEEDS=1234` set.

```sh
export S2_AI_CHECKPOINT=0 S2_AI_CASES=lastaxe S2_AI_TICKS=300000
S2_AI_DIR="$runs/whole" cargo test --release --locked --lib ai_tournament -- --ignored
S2_AI_DIR="$runs/resumed" S2_AI_RESUME="$runs/after/stress" \
  cargo test --release --locked --lib ai_tournament -- --ignored
```

Compare all rows for the shared ticks in `summary.csv`, `resources.csv`
and `buildings.csv`. The tournament CRC covers the native save and
the separately encoded home pilot. To isolate a later decision, make
another checkpoint by resuming the earlier build at 50k and setting
`S2_AI_CHECKPOINT` to the desired tick, then resume that checkpoint
in a fresh directory with each runner. The intermediate saves are
private. Only measurements are published.

For the extended checks set `S2_AI_INTERVAL=5000` and resume
`retool` from `$runs/after/initial` to 375,000 or `duel` from
`$runs/after/long` to 325,000. Use a new directory each time.

## Verification

* Both release runners produced identical opening CRCs for every pair.
  All 4,108 sampled tool and iron balances, including passive seats,
  reconciled. The current runner's SHA-256 was
  `89101be859a8cbb086a29cdaa9d0f5c67e82592294a56e92d7c7299af1de3abc`.
* The uninterrupted one-axe run matched all 13 summary samples through
  300k, including the final CRC32 `f25fc0b2`. Resuming independently
  from 50k matched all 11 shared samples, 341 resource rows and 352
  building rows. The new runner loaded the earlier revision's
  50k, 150k and 250k states with unchanged CRCs `fc63c0bb`,
  `ec0a3ded` and `98320f5e`. Subsequent decisions can differ.
* `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`
  and `cargo test --locked --no-fail-fast` passed. The default suite
  passed 599 tests and skipped 218. All four focused release tests
  above passed separately, including the one-axe 300k run.
* `cargo build --release --locked` and
  `target/release/coloniae --inspect 33 38` passed. German Gold
  identified MISS200.WLD at (33,38). The [silent Roman I smoke
  test](TESTING.md#native-smoke-test) under isolated Xvfb and XDG
  directories saved at paused tick 24, CRC32 `0b747952`, loaded
  the same tick paused and exited normally. The release executable's
  SHA-256 was `cc85a340358579ffbe8b547af5d1652a43d21849aeba4bf97dbd8d1f09c0f7e6`.
* With German Gold and TimGM6mb,
  `cargo test --release --locked --no-fail-fast -- --include-ignored --nocapture`
  passed 817 tests. Optional private historical save variables were
  unset and those checks can return early. The [historical failures](M016_8A_VERIFICATION.md#separate-historical-failures)
  remain separate. There was no manual campaign playthrough or DOSBox
  comparison. Rebuilding the release after the tests reproduced the
  smoke-tested executable.
* Ran `cargo run --release --locked --example baseline` and the
  corresponding `routing` example. The median clock-only batch mean
  was 9.67 ns per step over 1,163,520 ticks. On grid-v1 seed 6190878
  the mean for 256 walking queries was 45,653 ns and for 256 ware
  queries 143,989 ns. These benchmarks do not measure AI performance.
