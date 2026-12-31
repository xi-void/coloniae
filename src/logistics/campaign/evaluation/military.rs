//! Per-depot recruitment opportunities and land access episodes.
//! The observer lives only in the tournament's private checkpoint.
use super::*;

#[derive(Default, Serialize, Deserialize)]
pub(in crate::logistics) struct Military {
    opportunities: u64,
    idle: [u64; 5],
    reserved: u64,
    receipts: [u64; 4],
    tuition: u64,
    generation: Option<(u64, usize)>,
    cut: BTreeMap<FlagId, (Node, u64)>,
    reconnected: u64,
    elapsed: u64,
    removed: u64,
}

impl Military {
    // Count failed opportunities before growth. Distinguish an incomplete
    // pair from a shortage of both inputs, even with multiple warehouses.
    pub(in crate::logistics) fn pulse(
        &mut self,
        free: [u16; 3],
        helpers: u16,
        trained: u16,
        held: bool,
    ) {
        self.opportunities += 1;
        self.reserved += u64::from(held);
        if trained == 0 {
            let [beer, sword, shield] = free;
            let reason = match (beer == 0, sword.min(shield) == 0) {
                (true, true) => 0,
                (false, true) => 1,
                (true, false) => 2,
                _ if helpers == 0 => 3,
                _ => 4,
            };
            self.idle[reason] += 1;
        }
    }

    pub(super) fn receive(&mut self, m: Material, store: bool) {
        use Material::*;
        if store {
            if let Some(i) = [Sword, Shield, Beer, Coin].iter().position(|&w| w == m) {
                self.receipts[i] += 1;
            }
        } else if m == Coin {
            self.tuition += 1;
        }
    }

    // Builders and replacements require a walk to a depot. A staffed
    // ferry may still carry freight (measured separately in summary.csv).
    pub(super) fn access(
        &mut self,
        run: &Replay,
        topology: &Topology,
        l: &Logistics,
        events: &mut Vec<String>,
    ) {
        let version = (topology.generation(), l.depots().count());
        if self.generation.replace(version) == Some(version) {
            return;
        }
        let net = Network {
            base: run.network().base,
            state: topology.clone(),
        };
        let homes: BTreeSet<_> = l.depots().map(|d| net.walk_component(d.flag)).collect();
        let now = l.tick;
        let side = l.depot.owner;
        let mut previous = std::mem::take(&mut self.cut);
        for b in l.buildings() {
            let start = previous.remove(&b.flag);
            let at = b.position;
            if !homes.contains(&net.walk_component(b.flag)) {
                if start.is_none() {
                    events.push(format!("{now},{side},road_cut,{},{},0", at.x, at.y));
                }
                self.cut.insert(b.flag, start.unwrap_or((at, now)));
            } else if let Some((_, begin)) = start {
                self.reconnected += 1;
                self.elapsed += now - begin;
                events.push(format!(
                    "{now},{side},reconnected,{},{},{}",
                    at.x,
                    at.y,
                    now - begin
                ));
            }
        }
        self.removed += previous.len() as u64;
        for (at, begin) in previous.into_values() {
            events.push(format!(
                "{now},{side},cut_removed,{},{},{}",
                at.x,
                at.y,
                now - begin
            ));
        }
    }

    pub(super) fn row(&self, run: &Replay, l: &Logistics) -> String {
        let c = run.campaign().unwrap();
        let side = l.depot.owner;
        let enemies = c.enemy_garrisons(run.logistics().unwrap(), side);
        let mut vacancies = 0;
        let mut unfilled = 0;
        for b in l
            .buildings()
            .filter(|b| b.stage == Stage::Ready && b.kind.garrison() > 0)
        {
            let band = army::threat(run.world(), b.position, &enemies);
            let goal = usize::from(l.occupation(b.flag, band));
            let have = if b.staffed() {
                c.posts().committed(side, b.position)
            } else {
                usize::from(b.assigned.is_some())
            };
            vacancies += goal.saturating_sub(have);
            unfilled += usize::from(goal > have);
        }
        let spare = l
            .depots()
            .map(|d| {
                Job::RANKS
                    .into_iter()
                    .map(|j| u64::from(d.stock.workers[j as usize]))
                    .sum::<u64>()
            })
            .sum::<u64>();
        let held = (0..5)
            .map(|i| u64::from(l.management().reserve(i).0))
            .sum::<u64>();
        let open = self
            .cut
            .values()
            .map(|(_, start)| l.tick - start)
            .sum::<u64>();
        let rate = report::mean(10000 * l.counts.trained, l.tick);
        let prod = |m: Material| l.production_stats().produced[m as usize];
        let [both, arms, beer, helpers, other] = self.idle;
        let [s, h, b, c] = self.receipts;
        use Material::*;
        format!("{rate},{},{},{both},{arms},{beer},{helpers},{other},{},{},{},{},{},{s},{h},{b},{c},{},{spare},{held},{unfilled},{vacancies},{},{},{},{},{open}",self.opportunities,self.idle.iter().sum::<u64>(),self.reserved,prod(Sword),prod(Shield),prod(Beer),prod(Coin),self.tuition,self.reconnected,self.elapsed,self.removed,self.cut.len())
    }
}

// Optional high-volume trace. Include direct producer shipments, which
// never appear in warehouse stock, and log the pre-growth local kit.
thread_local! {
    static TRACE:bool=std::env::var_os("S2_AI_CHAIN").is_some();
}

pub(in crate::logistics) fn transfer(l: &Logistics, id: WareId, action: &str) {
    use Material::*;
    if !TRACE.with(|&v| v) {
        return;
    }
    let w = &l.wares[&id];
    if matches!(
        w.material,
        Grain | Water | Beer | Sword | Shield | Gold | Coin | Iron | Ore | Coal
    ) {
        let at = l
            .building(w.target)
            .map_or(l.depot.position, |b| b.position);
        event(
            l.depot.owner,
            l.tick,
            &format!("{action}_{:?}", w.material),
            at,
            id.0 as usize,
        );
    }
}

pub(in crate::logistics) fn stock(
    s: &mut Metrics,
    d: &Depot,
    tick: u64,
    free: [u16; 3],
    helpers: u16,
    percent: u8,
) {
    if TRACE.with(|&v| v) {
        let [b, a, h] = free;
        s.events.push(format!(
            "{tick},{},kit_{percent}_{b}_{a}_{h},{},{},{helpers}",
            d.owner, d.position.x, d.position.y
        ));
    }
}

#[test]
fn recruitment_opportunities_use_free_local_kits_and_pre_growth_helpers() {
    let mut m = Military::default();
    for kit in [[0, 0, 1], [1, 0, 1], [1, 1, 0], [0, 1, 1]] {
        m.pulse(kit, 10, 0, false);
    }
    m.pulse([1; 3], 0, 0, false);
    m.pulse([1; 3], 1, 0, true);
    m.pulse([3; 3], 3, 3, false);
    assert_eq!((m.opportunities, m.reserved), (7, 1));
    assert_eq!(m.idle, [1, 2, 1, 1, 1]);
    m.receive(Material::Coin, true);
    m.receive(Material::Coin, false);
    assert_eq!((m.receipts[3], m.tuition), (1, 1));
}

// Optional retrospective diagnostics. No change to benchmark envelopes,
// orders or visibility. Report changes only, including the first sample.
#[derive(Default)]
pub(super) struct Conquests {
    land: Option<u16>,
    posts: BTreeMap<Node, [usize; 5]>,
}

impl Conquests {
    pub(super) fn observe(
        &mut self,
        c: &Campaign,
        roads: &Topology,
        l: &Logistics,
        events: &mut Vec<String>,
    ) {
        let side = l.depot.owner;
        let tick = l.tick;
        let land = l.depot.land;
        if self.land.replace(land) != Some(land) {
            events.push(format!("{tick},{side},area,0,0,{land}"));
        }
        self.posts
            .retain(|at, _| c.domain.captured.get(at) == Some(&side));
        for (&at, &owner) in &c.domain.captured {
            if owner != side {
                continue;
            }
            let Some(b) = l.building_at(at) else {
                continue;
            };
            let inside = l.garrison_inside(b, Some(c));
            let committed = c.posts().committed(side, at);
            let mut local = 0;
            let mut total = 0;
            for d in l.depots() {
                let spare = Job::RANKS
                    .into_iter()
                    .map(|j| usize::from(d.stock.workers[j as usize]))
                    .sum::<usize>();
                total += spare;
                if spare > 0 && roads.walk_component(d.flag) == roads.walk_component(b.flag) {
                    local += spare;
                }
            }
            let state = [
                inside,
                committed,
                local,
                total,
                usize::from(b.kind.garrison()),
            ];
            if self.posts.insert(at, state) != Some(state) {
                events.push(format!(
                    "{tick},{side},post:{committed}:{local}:{total}:{},{},{},{inside}",
                    state[4], at.x, at.y
                ));
            }
        }
    }
}
