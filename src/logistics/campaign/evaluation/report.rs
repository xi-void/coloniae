use super::*;
use crate::world::Size;
use std::{
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

struct Csv(BufWriter<File>);

impl Csv {
    fn open(dir: &Path, file: &str, header: &str) -> Self {
        let mut out = BufWriter::new(File::create_new(dir.join(file)).unwrap());
        writeln!(out, "{header}").unwrap();
        Self(out)
    }
}

pub(super) struct Report {
    roads: Csv,
    military: Csv,
    summary: Csv,
    resources: Csv,
    buildings: Csv,
    events: Csv,
    performance: Csv,
}

#[derive(Default)]
pub(super) struct Clock {
    pub steps: u64,
    pub elapsed: u128,
    pub worst: u128,
}

pub(super) fn mean(n: u64, d: u64) -> String {
    if d == 0 {
        String::new()
    } else {
        format!("{:.3}", n as f64 / d as f64)
    }
}

fn first(t: Option<u64>) -> String {
    t.map_or_else(String::new, |value| value.to_string())
}

impl Report {
    pub fn new(dir: &Path) -> Self {
        Self {
            roads: Csv::open(dir,"roads.csv","case,seed,tick,player,carriers,unassigned,blocked,handoffs,cycles,axis_pairs,rhombuses,ready_near_hq,one,two,three,four,longer,max_steps,aligned_flags,four_way,workshops,aligned_workshops"),
            military: Csv::open(dir,"military.csv",concat!(
                "case,seed,tick,player,recruits_10k,pulses,idle,missing_both,missing_arms,missing_beer,missing_helpers,setting_or_full,reserved_pulses,",
                "swords,shields,beer,coins,swords_stored,shields_stored,beer_stored,coins_stored,coins_delivered,available,held,unfilled,vacancies,",
                "reconnected,reconnect_ticks,removed_cut,open_cuts,open_ticks"
            )),
            summary: Csv::open(dir,"summary.csv",concat!(
                "case,seed,tick,player,ai,cast,nation,allies,defeated,crc32,workers,helpers,ready,sites,staffed_jobs,vacancies,productivity,idle,build_ticks,waiting,boards_short,stone_short,tools_short,output,quiet_ticks,",
                "flags,roads,mean_steps,staffed_pct,donkeys,donkey_loads,deliveries,deliveries_min,delivery_ticks,full_flags,disconnected,depots,busy_gates,stored,unreachable,failed_supply,",
                "private,pfc,sergeant,officer,general,strength,recruits,recruits_min,promotions,promotions_min,new_generals,generals_min,posts,land,land_min,kills,siege_kills,fallen,captured,lost,hq_razed,attacks,failed_attacks,pending,",
                "minerals,discovered,active_mines,exhausted,food,grain,meals,logs,boards,iron,gold,swords,shields,paths,misses,nodes,site_checks,intent,",
                "first_timber,first_mine,first_food,first_expansion,first_recruit,first_promotion,first_general,first_attack,first_stall,first_recovery,civilian_plots,stationed"
            )),
            resources: Csv::open(dir,"resources.csv","case,seed,tick,player,material,inventory,depot_stock,produced,used,produced_min,used_min,destroyed,equipped,ready_tool_short"),
            buildings: Csv::open(dir,"buildings.csv","case,seed,tick,player,kind,ready,sites"),
            events: Csv::open(dir,"decisions.csv","case,seed,tick,player,event,x,y,value"),
            performance: Csv::open(dir,"performance.csv","case,seed,tick,player,category,calls,cpu_ns,mean_ns,max_ns,ticks_s,worst_tick_ns,process_peak_kib,planner_visits,peak_planner_visits"),
        }
    }

    pub fn snapshot(&mut self, run: &Replay, key: &str, nations: &[u8], crc: u32, clock: &Clock) {
        let c = run.campaign().unwrap();
        let home = run.logistics().unwrap();
        let physical = run.network();
        let peak = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        let peak = peak
            .lines()
            .find(|line| line.starts_with("VmHWM:"))
            .and_then(|line| line.split_whitespace().nth(1))
            .unwrap_or("");
        let sides = std::iter::once((&physical.state, home)).chain(c.rival_states());
        for ((topology, l), nation) in sides.zip(nations) {
            let side = l.depot.owner;
            let tick = l.tick;
            let id = format!("{key},{tick},{side}");
            let totals = Overview::count(home, l, Some(c));
            let values = totals.comparison(l);
            let p = l.production_stats();
            let rate = |n: u64| mean(480 * n, tick);
            // Exercise routing on a copy. A census cannot warm a live cache.
            let net = Network {
                base: physical.base,
                state: topology.clone(),
            };
            // Separate actual workplace vacancies from unstaffed sites,
            // cut roads, pending workers and a busy warehouse exit.
            let mut short = [0usize; 31];
            for b in l.buildings().filter(|b| {
                b.stage == Stage::Ready
                    && !b.kind.store()
                    && !b.exhausted
                    && b.assigned.is_none()
                    && l.management().producing(b.flag)
            }) {
                if let Some(tool) = b.job().tool() {
                    let local =
                        |d: &&Depot| net.walk_component(d.flag) == net.walk_component(b.flag);
                    if l.depots().filter(local).any(|d| d.stock.helpers() > 0)
                        && !l.depots().filter(local).any(|d| l.can_hire(d, b.job()))
                    {
                        short[tool as usize] += 1;
                    }
                }
            }
            let mut stored = 0u64;
            for m in Material::ALL {
                let i = m as usize;
                let stocks = l.depots().map(|d| u64::from(d.stock.wares[i])).sum::<u64>();
                stored += stocks;
                let used = p.used[i]
                    + p.equipped[i]
                    + match m {
                        Material::Board => l.economy().boards_used,
                        Material::Stone => l.economy().stones_used,
                        _ => 0,
                    };
                writeln!(
                    self.resources.0,
                    "{id},{m:?},{},{stocks},{},{used},{},{},{},{},{}",
                    totals.wares[i],
                    p.produced[i],
                    rate(p.produced[i]),
                    rate(used),
                    l.demolition_losses()[i],
                    p.equipped[i],
                    short[i]
                )
                .unwrap();
            }
            for k in BuildingKind::ALL {
                let i = k as usize;
                writeln!(
                    self.buildings.0,
                    "{id},{k:?},{},{}",
                    totals.buildings[i], totals.sites[i]
                )
                .unwrap();
            }
            let (flags, roads) = net.counts();
            self.roads.network(&id, &net, l);
            let length = net.segments().map(|(_, r)| r.steps.len() as u64).sum();
            let staffed = net.segments().filter(|(r, _)| l.load.staffed(*r)).count() as u64;
            let full = net.junctions().filter(|(f, _)| l.full(*f)).count();
            let disconnected = l
                .buildings()
                .filter(|b| {
                    !l.depots().any(|d| {
                        d.flag == b.flag || net.freight_connected(d.flag, b.flag, l.load())
                    })
                })
                .count();
            let unreachable = l
                .wares()
                .filter(|(_, w)| {
                    let src = match w.location {
                        Location::Reserved => w.source,
                        Location::Flag { flag, .. } => flag,
                        Location::Carried(_) => return false,
                    };
                    w.delivered.is_none()
                        && src != w.target
                        && net.freight(src, w.target, l.load()).is_none()
                })
                .count();
            // A location counts once even when several sizes fit. Test the
            // smallest unlocked civilian footprint against normal siting rules.
            let civilian = [
                BuildingKind::Woodcutter,
                BuildingKind::Forester,
                BuildingKind::Quarry,
                BuildingKind::Fishery,
                BuildingKind::Hunter,
                BuildingKind::Well,
            ]
            .into_iter()
            .find(|&k| l.building_permitted(k));
            let mut plots = 0usize;
            let stationed: usize = l.buildings().map(|b| l.garrison_inside(b, Some(c))).sum();
            let mut minerals = 0;
            let mut discovered = 0;
            let world = run.world();
            for n in
                (0..world.height()).flat_map(|y| (0..world.width()).map(move |x| Node { x, y }))
            {
                if physical.queries().owner(n) != Some(side) {
                    continue;
                }
                if civilian.is_some_and(|k| l.plan_site(&net, side, n, k).is_ok()) {
                    plots += 1;
                }
                let resource = physical.queries().resource(n);
                if matches!(resource & 0xf8, 0x40 | 0x48 | 0x50 | 0x58)
                    && resource & 7 != 0
                    && l.depots()
                        .any(|d| net.queries().can_approach(d.position, n))
                {
                    minerals += 1;
                    discovered += usize::from(l.signs_at(n).is_some_and(|(k, _)| k < 4));
                }
            }
            let mut jobs = 0;
            let mut filled = 0;
            let mut idle = 0;
            let mut mines = 0;
            let mut exhausted = 0;
            let mut posts = 0;
            let mut waiting = 0;
            let mut shortages = [0; 2];
            let mut tools = 0;
            for b in l.buildings() {
                if b.assigned.is_none()
                    && b.job().tool().is_some()
                    && l.depots().any(|d| d.stock.helpers() > 0)
                    && !l.depots().any(|d| l.can_hire(d, b.job()))
                {
                    tools += 1;
                }
                if b.stage != Stage::Ready {
                    if matches!(b.blocked, Some(Blocker::Missing(_))) {
                        waiting += 1;
                    }
                    for (short, m) in shortages.iter_mut().zip([Material::Board, Material::Stone]) {
                        let i = m as usize;
                        if b.cost(m) > b.built[i] + b.inbound[i] + b.stock[i]
                            && !l.depots().any(|d| l.stock_left(d, m) > 0)
                        {
                            *short += 1;
                        }
                    }
                    continue;
                }
                if !b.kind.store() {
                    jobs += 1;
                    filled += usize::from(b.staffed());
                }
                idle += usize::from(b.kind.shows_productivity() && b.productivity == 0);
                posts += usize::from(b.kind.garrison() > 0);
                if b.kind.size() == Size::Mine {
                    mines += usize::from(b.staffed() && !b.exhausted);
                    exhausted += usize::from(b.exhausted);
                }
            }
            let allies = (0..c.spec.players() as u8)
                .filter(|&j| c.allied(side, j))
                .fold(0u8, |bits, j| bits | (1 << j));
            let ai = u8::from(side != 0 || c.is_free());
            let dead = u8::from(c.defeated & (1 << side) != 0);
            let helpers = l
                .depots()
                .map(|d| u32::from(d.stock.helpers()))
                .sum::<u32>();
            let busy = l.depots().filter(|d| d.gate.is_some()).count();
            let loads = l
                .workers()
                .filter(|w| w.job == Job::Donkey && w.cargo.is_some())
                .count();
            let [a, b, d, e, f] = Job::RANKS.map(|j| totals.workers[j as usize]);
            let food = economy::FOOD
                .iter()
                .map(|&m| totals.wares[m as usize])
                .sum::<u32>();
            let produced = |m: Material| p.produced[m as usize];
            let site_count = totals.sites.iter().sum::<u32>();
            let output = p.produced.iter().sum::<u64>();
            let counts = l.counts();
            record(side, |s| {
                writeln!(self.military.0, "{id},{}", s.military.row(run, l)).unwrap();
                for event in s.events.drain(..) {
                    writeln!(self.events.0, "{key},{event}").unwrap();
                }
                let land_rate = (i64::from(values[0]) - i64::from(s.initial_land)) as f64 * 480.
                    / tick.max(1) as f64;
                let row = &mut self.summary.0;
                write!(row,"{id},{ai},{},{nation},{allies},{dead},{crc:08x},{},{helpers},{},{site_count},{filled},{},{},{idle},{},{waiting},{},{},{tools},{output},{},",
                    c.cast(side),values[2],values[1],jobs-filled,values[6],mean(s.build_time,s.completed),shortages[0],shortages[1],tick-s.last_change).unwrap();
                write!(row,"{flags},{roads},{},{},{},{loads},{},{},{},{full},{disconnected},{},{busy},{stored},{unreachable},{},",
                    mean(length,roads as u64),mean(staffed*100,roads as u64),l.donkeys.len(),counts.delivered,rate(counts.delivered),mean(s.latency,s.arrivals),l.depots().count(),s.failed_supply).unwrap();
                write!(row,"{a},{b},{d},{e},{f},{},{},{},{},{},{},{},{posts},{},{land_rate:.3},{},{},{},{},{},{},{},{},{},",
                    values[4],counts.trained,rate(counts.trained),p.promotions,rate(p.promotions),s.generals,rate(s.generals),values[0],values[7],s.siege_kills,c.casualties(side.into()).unwrap(),s.captured,s.lost,s.razed,s.attacks,s.failed,s.pending.len()).unwrap();
                use Material::*;
                write!(row,"{minerals},{discovered},{mines},{exhausted},{food},{},{},{},{},{},{},{},{},{},{},{},{},{},",
                    produced(Grain),s.meal_count,produced(Log),produced(Board),produced(Iron),produced(Gold),produced(Sword),produced(Shield),s.paths,s.misses,s.nodes,s.sites,s.intent.map_or_else(String::new,|k|format!("{k:?}"))).unwrap();
                let t = &s.first;
                let times = [
                    t.timber,
                    t.mine,
                    t.meals,
                    t.expansion,
                    t.recruit,
                    t.promotion,
                    t.general,
                    t.attack,
                    t.stagnant,
                    t.recovery,
                ];
                writeln!(row, "{},{plots},{stationed}", times.map(first).join(",")).unwrap();
                for (name, t) in [("build", &s.build), ("attack", &s.attack)] {
                    writeln!(
                        self.performance.0,
                        "{id},{name},{},{},{},{},{:.1},{},{peak},{},{}",
                        t.count,
                        t.total,
                        mean(t.total, t.count),
                        t.worst,
                        clock.steps as f64 * 1e9 / clock.elapsed.max(1) as f64,
                        clock.worst,
                        t.visits,
                        t.peak
                    )
                    .unwrap();
                }
            });
        }
        for csv in [
            &mut self.roads,
            &mut self.summary,
            &mut self.buildings,
            &mut self.resources,
            &mut self.events,
            &mut self.performance,
        ] {
            csv.0.flush().unwrap();
        }
    }
}

// Count independent land cycles (E - V + C) separately from geometric
// cells. Four nearby flags need not actually be joined along the edges.
impl Csv {
    fn network(&mut self, id: &str, net: &Network, l: &Logistics) {
        use Direction::*;
        let mut edges = BTreeSet::new();
        let mut land = 0;
        let mut carriers = 0;
        let mut lengths = [0; 5];
        let mut longest = 0;
        let mut degree = BTreeMap::<FlagId, usize>::new();
        for (r, segment) in net.segments().filter(|(_, s)| s.kind == Kind::Land) {
            land += 1;
            let len = segment.steps.len();
            lengths[len.min(5) - 1] += 1;
            longest = longest.max(len);
            for f in [segment.from, segment.to] {
                *degree.entry(f).or_default() += 1;
            }
            carriers += usize::from(l.staff[&r].is_some());
            if let &[a, b] = segment.steps.as_slice() {
                if a == b && matches!(a, East | West | NorthEast | SouthWest) {
                    let (u, v) = (segment.from, segment.to);
                    edges.insert(if matches!(a, East | NorthEast) {
                        (u, v)
                    } else {
                        (v, u)
                    });
                }
            }
        }
        let world = net.base.world;
        let mut components = BTreeSet::new();
        let mut cells = 0;
        let mut aligned = 0;
        let mut workshops = 0;
        let mut aligned_workshops = 0;
        let origin = world.neighbour(l.depot.position, SouthEast);
        let four_way = degree.values().filter(|&&d| d >= 4).count();
        for (f, n) in net.junctions() {
            components.insert(net.walk_component(f));
            let dy = n.y - origin.y;
            let on_grid = dy % 2 == 0 && (n.x - origin.x + dy / 2) % 2 == 0;
            aligned += usize::from(on_grid);
            if l.building(f).is_some_and(|b| {
                b.stage == Stage::Ready
                    && b.kind.size() == crate::world::Size::Medium
                    && b.kind.garrison() == 0
                    && !b.kind.inputs().is_empty()
                    && b.kind != BuildingKind::Catapult
            }) {
                workshops += 1;
                aligned_workshops += usize::from(on_grid);
            }
            let offset = |n, d| world.neighbour(world.neighbour(n, d), d);
            let e = offset(n, East);
            if let (Some(a), Some(b), Some(c)) = (
                net.flag_at(e),
                net.flag_at(offset(n, NorthEast)),
                net.flag_at(offset(e, NorthEast)),
            ) {
                cells += usize::from(
                    [(f, a), (f, b), (a, c), (b, c)]
                        .iter()
                        .all(|edge| edges.contains(edge)),
                );
            }
        }
        let cycles = land + components.len() - net.counts().0;
        let near = l
            .buildings()
            .filter(|b| {
                b.stage == Stage::Ready
                    && territory::distance(world, l.depot.position, b.position) <= 9
            })
            .count();
        let counts = l.counts();
        let [one, two, three, four, longer] = lengths;
        writeln!(
            self.0,
            "{id},{carriers},{},{},{},{cycles},{},{cells},{near},{one},{two},{three},{four},{longer},{longest},{aligned},{four_way},{workshops},{aligned_workshops}",
            land - carriers,
            counts.blocked,
            counts.handoffs,
            edges.len()
        )
        .unwrap();
    }
}
