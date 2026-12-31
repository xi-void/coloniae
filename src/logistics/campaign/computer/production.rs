//! Economic review of real workplaces and uncommitted stores. No production
//! clock, reservations or knowledge of the resource layer lives here.
use super::*;
use BuildingKind::*;
use Material::*;

const PROJECTS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Cut,
    Waiting,
    Exhausted,
    Blocked,
    Input(Material),
    Meal,
    Working,
}

// A busy gate is a dispatch delay. Keep helpers and unreserved tools
// together at their actual source, as in staff_building.
fn missing_tool(net: &Network, l: &Logistics, district: usize, job: Job) -> Option<Material> {
    let tool = job.tool()?;
    let local = |d: &&Depot| net.walk_component(d.flag) == district;
    (l.depots().filter(local).any(|d| d.stock.helpers() > 0)
        && !l.depots().filter(local).any(|d| l.can_hire(d, job)))
    .then_some(tool)
}

fn incoming(net: &Network, l: &Logistics, district: usize, job: Job, tool: Material) -> bool {
    let local = |f| net.walk_component(f) == district;
    let store = |f| l.controls_store(f) && local(f);
    // A new product first waits indoors, then travels with its maker
    // (target == source) before the flag chooses a receiving warehouse.
    // The to_building bit stays set throughout a warehouse delivery.
    l.buildings()
        .any(|p| p.pending_output() == Some(tool) && local(p.flag))
        || l.wares().any(|(_, w)| {
            w.material == tool
                && w.to_building
                && (store(w.target)
                    || w.target == w.source
                        && l.building(w.source)
                            .is_some_and(|p| p.kind == Metalworks && local(p.flag))
                    || w.target == FlagId::UNASSIGNED
                        && matches!(w.location, Location::Flag { flag, .. } if local(flag)))
        })
        || l.workers().any(|w| {
            w.job == job
                && w.waiting != Some(Wait::Disconnected)
                && match w.duty {
                    Duty::Transfer(to) => store(to),
                    Duty::Returning => store(w.home),
                    _ => false,
                }
        })
}

// Use the same ten-point controls as the distribution window. Return
// to this player's opening weights as soon as the bar is spoken for.
fn distribute_iron(l: &mut Logistics, request: bool) {
    let normal = l.priorities().normal_iron();
    for (kind, base) in [Armory, Metalworks].into_iter().zip(normal) {
        let row = Priority::Input(kind, Iron);
        let mut weight = l.priorities().get(row).unwrap();
        // Keep the adjustment reversible even for a non-decimal profile.
        let want = match (request, kind) {
            (true, Armory) => base % 10,
            (true, Metalworks) => base + (100 - base) / 10 * 10,
            _ => base,
        };
        while weight.abs_diff(want) >= 10 {
            weight = l.adjust(l.depot.owner, row, weight < want).unwrap();
        }
    }
}

// Stopping a shop cancels reservations still at the source. Wait for
// the porter to actually leave with each missing ingredient.
fn shipped(l: &Logistics, b: &Building, m: Material) -> bool {
    let i = m as usize;
    if b.stock[i] > 0 || b.inbound[i] == 0 {
        return b.stock[i] > 0;
    }
    let reserved = l.requests.iter().filter(|id| {
        let w = &l.wares[id];
        w.target == b.flag && w.material == m
    });
    reserved.count() < usize::from(b.inbound[i])
}

fn awaiting_inputs(l: &Logistics, b: &Building) -> bool {
    (b.stock[Iron as usize] == 0 || b.stock[Board as usize] == 0)
        && shipped(l, b, Iron)
        && shipped(l, b, Board)
}

// Between construction turns use the ordinary board pulse to close the
// selected shop's orders. Otherwise it can fill six slots for a single
// job while the first shipment is still on the road.
pub(in crate::logistics::campaign) fn follow_tools(l: &mut Logistics) {
    let Some(b) = l.works.consumers[Iron as usize]
        .iter()
        .map(|f| &l.works.buildings[f])
        .find(|b| b.kind == Metalworks && l.management().producing(b.flag))
    else {
        return;
    };
    let paid = b.started.is_some();
    let restore = paid || shipped(l, b, Iron);
    if paid || awaiting_inputs(l, b) {
        l.manage(l.depot.owner, Manage::Production(b.flag, false));
    }
    if restore {
        distribute_iron(l, false);
    }
}

// Weights are player-wide, even when the construction turn rotates to
// another warehouse. Consider one outstanding request per walking district
// in stable vacancy order. Recheck after each physical delivery.
pub(super) fn tools(net: &Network, l: &mut Logistics) -> BTreeMap<usize, Material> {
    let mut needs = BTreeMap::new();
    for f in &l.works.vacant {
        let b = &l.works.buildings[f];
        if b.exhausted || b.kind.store() || b.kind.garrison() > 0 || !l.management().producing(*f) {
            continue;
        }
        let district = net.walk_component(*f);
        let Some(tool) = missing_tool(net, l, district, b.job()) else {
            continue;
        };
        if !needs.contains_key(&district) && !incoming(net, l, district, b.job(), tool) {
            needs.insert(district, tool);
        }
    }

    let shops = || l.buildings().filter(|b| b.kind == Metalworks);
    if shops().next().is_none() {
        distribute_iron(l, false);
        return needs;
    }
    // Serve open vacancies first. A committed site will need its
    // own trade when the builder leaves. Stores keep their builder.
    for site in l
        .buildings()
        .filter(|b| b.stage != Stage::Ready && !b.kind.store())
    {
        let job = site.kind.job();
        let district = net.walk_component(site.flag);
        if needs.contains_key(&district) {
            continue;
        }
        if let Some(tool) = missing_tool(net, l, district, job) {
            if !incoming(net, l, district, job, tool) {
                needs.insert(district, tool);
            }
        }
    }
    let paid = shops().any(|b| b.started.is_some());
    // A batch takes fourteen 48-tick work passes. Even if follow_tools
    // missed a full shop, the 240-tick review can stop the next start.
    // Keep the live weights until the paid lot finishes.
    let next = shops()
        .filter(|b| {
            !paid
                && b.staffed()
                && b.stage == Stage::Ready
                && !l.full(b.flag)
                && b.pending_output().is_none()
        })
        .filter_map(|b| {
            let &tool = needs.get(&net.walk_component(b.flag))?;
            let supplied = |m: Material| b.stock[m as usize] + b.inbound[m as usize] > 0;
            Some((!supplied(Iron), !supplied(Board), b.flag, tool))
        })
        .min();
    let switches: Vec<_> = shops()
        .filter(|b| b.stage == Stage::Ready)
        .filter_map(|b| {
            let on = next.is_some_and(|(_, _, flag, _)| flag == b.flag) && !awaiting_inputs(l, b);
            (l.management().producing(b.flag) != on).then_some(Manage::Production(b.flag, on))
        })
        .collect();
    let owner = l.depot.owner;
    for order in switches {
        l.manage(owner, order);
    }
    distribute_iron(l, next.is_some_and(|(no_bar, ..)| no_bar));
    if !paid {
        for m in Material::TOOLS {
            let row = Priority::Tool(m);
            let want = if next.is_some_and(|(_, _, _, tool)| tool == m) {
                100
            } else {
                0
            };
            let mut weight = l.priorities().get(row).unwrap();
            while weight != want {
                weight = l.adjust(owner, row, weight < want).unwrap();
            }
        }
    }
    needs
}

fn diagnose(net: &Network, l: &Logistics, b: &Building, origin: FlagId) -> State {
    if b.exhausted {
        return State::Exhausted;
    }
    let district = net.walk_component(origin);
    if net.walk_component(b.flag) != district {
        return State::Cut;
    }
    if !l.management().producing(b.flag) {
        return State::Blocked;
    }
    if b.assigned.is_none() {
        return if missing_tool(net, l, district, b.job()).is_some() {
            State::Blocked
        } else {
            State::Waiting
        };
    }
    if b.stage != Stage::Ready || !b.staffed() {
        return State::Waiting;
    }
    if l.full(b.flag) || b.pending_output().is_some() {
        return State::Blocked;
    }
    match b.blocked {
        Some(Blocker::NoPath) => State::Cut,
        Some(Blocker::NoFood) if b.deficit(Fish) == b.kind.capacity(Fish) => State::Meal,
        Some(Blocker::Missing(m)) if b.deficit(m) == b.kind.capacity(m) => State::Input(m),
        Some(_) => State::Blocked,
        None => State::Working,
    }
}

#[derive(Default, Clone, Copy)]
struct Line {
    // Includes foundations, stopped producers and isolated workplaces.
    committed: usize,
    // Planning capacity is local. A detached shop is a repair target,
    // a pending worker is already a claim on a tool.
    local: usize,
    pending: bool,
    staffed: bool,
    exhausted: usize,
    busy: usize,
    stalled: bool,
}

pub(super) struct Review {
    origin: FlagId,
    stock: [usize; 31],
    lines: [Line; 33],
    short: [bool; 31],
    sites: usize,
    large_post_underway: bool,
    meals_needed: usize,
    mines_fed: bool,
    metal_needs_coal: bool,
    tool: Option<Material>,
    smith: bool,
    waiting_shop: Option<FlagId>,
    iron_ready: usize,
    tool_bills: usize,
    spare_miners: usize,
    quarry_crew: bool,
    soldiers: usize,
    generals: usize,
    openings: usize,
    vacancies: usize,
    mint_supply: bool,
    training: usize,
    mobilizing: bool,
    room: bool,
    empty_brewery: bool,
    switched: bool,
    abandon: Option<(Node, FlagId)>,
}

// Include leveling sites, which have a bill before they can accept loads.
pub(super) fn unpaid(b: &Building, material: Material) -> usize {
    let i = material as usize;
    usize::from(
        b.cost(material)
            .saturating_sub(b.built[i] + b.stock[i] + b.inbound[i]),
    )
}

impl Review {
    pub(super) fn observe(
        net: &Network,
        l: &Logistics,
        origin: FlagId,
        service: &transport::Service,
        posts: &Posts,
        tool: Option<Material>,
    ) -> Self {
        let local = |f| net.walk_component(f) == net.walk_component(origin);
        let mut r = Self {
            origin,
            stock: [0; 31],
            lines: [Line::default(); 33],
            short: [false; 31],
            sites: 0,
            large_post_underway: false,
            meals_needed: 0,
            mines_fed: true,
            metal_needs_coal: false,
            tool,
            smith: false,
            waiting_shop: None,
            iron_ready: 0,
            tool_bills: 0,
            spare_miners: 0,
            quarry_crew: false,
            soldiers: 0,
            generals: 0,
            openings: 0,
            vacancies: 0,
            mint_supply: false,
            training: 0,
            mobilizing: false,
            room: service.spare(net, origin) >= 2 && !l.full(origin),
            empty_brewery: false,
            switched: false,
            abandon: None,
        };
        // Budget each spare specialist or usable tool once. A pickaxe
        // waiting for a quarry is not also a crew for both missing mines.
        let mut workers = [0usize; Job::ALL.len()];
        let mut tools = [0usize; Material::ALL.len()];
        for d in l.depots().filter(|d| local(d.flag)) {
            for (free, &n) in workers.iter_mut().zip(&d.stock.workers) {
                *free += usize::from(n);
            }
            r.generals += usize::from(d.stock.workers[Job::General as usize]);
            for j in &Job::RANKS[..4] {
                r.soldiers += usize::from(d.stock.workers[*j as usize]);
            }
            for m in Material::ALL {
                let free = l.stock_left(d, m);
                r.stock[m as usize] += free;
                if d.stock.helpers() > 0 {
                    tools[m as usize] += free;
                }
            }
        }
        for b in l.buildings() {
            // The footprint can survive a border change at its door.
            // Retain paid work and cargo for possible recovery, but do
            // not count an inaccessible producer against a replacement.
            if !local(b.flag)
                && (b.kind.output().is_some() && b.kind != Shipyard
                    || matches!(b.kind, Armory | Metalworks | Academy))
                && transport::lost_gate(net, l, b)
            {
                if b.stage != Stage::Ready
                    && b.assigned.is_none()
                    && b.built == [0; 3]
                    && b.stock == [0; 31]
                    && b.inbound == [0; 31]
                {
                    r.abandon.get_or_insert((b.position, b.flag));
                }
                continue;
            }
            let line = &mut r.lines[b.kind as usize];
            // Charge the same district for the builder's work and the
            // remaining bill. A cut site is still a road repair target.
            if b.stage != Stage::Ready && local(b.flag) {
                r.sites += 1;
                r.large_post_underway |= matches!(b.kind, Watchtower | Fortress);
                // Stock left already excludes the source's reservations.
                for m in [Board, Stone] {
                    let i = m as usize;
                    r.stock[i] = r.stock[i].saturating_sub(unpaid(b, m));
                }
            }
            if b.stage == Stage::Ready && local(b.flag) {
                let on = l.management().producing(b.flag);
                r.switched |= b.kind != Metalworks && (!on || !l.management().coins(b.flag));
                if b.kind == Metalworks && b.staffed() {
                    // Idle shops are stopped, but retain their crew and buffer.
                    r.smith = true;
                    let bars = b.stock[Iron as usize] + b.inbound[Iron as usize];
                    r.iron_ready += usize::from(bars);
                    if on
                        && bars == 0
                        && b.stock[Board as usize] > 0
                        && b.blocked == Some(Blocker::Missing(Iron))
                    {
                        r.waiting_shop = Some(b.flag);
                    }
                }
                if b.kind == Smelter && b.staffed() {
                    r.iron_ready +=
                        usize::from(b.started.is_some() || b.pending_output() == Some(Iron));
                }
                if on
                    && b.staffed()
                    && matches!(b.kind, Smelter | Armory)
                    && b.deficit(Coal) == b.kind.capacity(Coal)
                    && b.started.is_none()
                    && b.pending_output().is_none()
                    && !l.full(b.flag)
                {
                    let other = if b.kind == Smelter { Ore } else { Iron };
                    r.metal_needs_coal |= b.stock[other as usize] > 0;
                }
                // Depot counts omit meals already going to mines. A mine
                // with a meal on its way can spare the next grain for beer.
                if b.kind.size() == Size::Mine && on && b.staffed() && !b.exhausted {
                    r.mines_fed &= b.deficit(Fish) < b.kind.capacity(Fish);
                }
                r.empty_brewery |= b.kind == Brewery
                    && b.staffed()
                    && b.stock[Water as usize] > 0
                    && b.stock[Grain as usize] + b.inbound[Grain as usize] == 0
                    && b.started.is_none()
                    && b.pending_output().is_none()
                    && !l.full(b.flag);
            }
            if local(b.flag) && b.kind.garrison() > 0 {
                // Use the ordinary interior minimum as a lower bound. The
                // actual flag band and dispatch remain with the garrison.
                let have = if b.staffed() {
                    posts.committed(l.depot.owner, b.position)
                } else {
                    usize::from(b.assigned.is_some() && b.stage == Stage::Ready)
                };
                r.openings += usize::from(b.stage == Stage::Ready && have == 0);
                r.vacancies += usize::from(l.occupation(b.flag, 0)).saturating_sub(have);
            }
            if b.kind == Mint && local(b.flag) && b.staffed() && l.management().producing(b.flag) {
                r.mint_supply |= b.started.is_some()
                    || b.pending_output() == Some(Coin)
                    || [Gold, Coal].into_iter().all(|m| {
                        let i = m as usize;
                        b.stock[i] + b.inbound[i] > 0 || r.stock[i] > 0
                    });
            }
            if b.kind == Academy {
                line.committed += 1;
                // This gauge measures funded practice, including time
                // waiting for physical replacement coins. Even a full
                // class with a rich treasury can spend half its time waiting.
                if local(b.flag)
                    && b.staffed()
                    && b.productivity >= 50
                    && l.management().producing(b.flag)
                    && b.completed
                        .is_some_and(|t| l.tick.saturating_sub(t) >= 2 * 2880)
                    && l.trainees(b.flag).0.iter().sum::<u8>() >= ACADEMY_CAPACITY - 1
                {
                    r.training += 1;
                }
                continue;
            }
            if b.kind.garrison() > 0 || b.kind.store() {
                line.committed += 1;
                continue;
            }
            let state = diagnose(net, l, b, origin);
            if state == State::Exhausted {
                line.exhausted += 1;
                continue;
            }
            line.committed += 1;
            if local(b.flag) {
                // A foundation will release its builder and need its
                // own trade. Do not promise the same last bar twice.
                if (b.stage != Stage::Ready || b.assigned.is_none())
                    && l.management().producing(b.flag)
                {
                    let job = b.kind.job();
                    if let Some(tool) = job.tool() {
                        if workers[job as usize] > 0 {
                            workers[job as usize] -= 1;
                        } else if tools[tool as usize] > 0 {
                            tools[tool as usize] -= 1;
                        } else {
                            r.tool_bills += 1;
                        }
                    }
                }
                line.local += 1;
                line.pending |= b.stage != Stage::Ready || !b.staffed();
                line.staffed |=
                    b.stage == Stage::Ready && b.staffed() && l.management().producing(b.flag);
                line.stalled |= matches!(state, State::Cut | State::Blocked);
            }
            match state {
                State::Input(m) => r.short[m as usize] = true,
                State::Meal => r.meals_needed += 1,
                State::Working
                    if b.productivity >= 60
                        && b.completed
                            .is_some_and(|t| l.tick.saturating_sub(t) >= 3 * 2880) =>
                {
                    line.busy += 1;
                }
                _ => {}
            }
        }
        let picks = tools[Pickaxe as usize];
        r.spare_miners = workers[Job::Miner as usize] + picks;
        // A pickaxe budgeted for a mine under construction is still
        // visible to can_hire until the miner actually departs.
        r.quarry_crew = workers[Job::Stonemason as usize] > 0
            || picks > 0 && r.spare_miners > r.missing_mines(l, Quarry);
        r
    }

    pub(super) fn cancel_unstarted(&self, net: &mut Network, l: &mut Logistics) -> bool {
        let Some((at, f)) = self.abandon else {
            return false;
        };
        let owner = l.depot.owner;
        if net.draft().is_some() || !l.demolish(net, owner, at) {
            return false;
        }
        if net
            .flag(f)
            .is_some_and(|j| j.exits.iter().all(Option::is_none))
            && !l.protects(f)
        {
            let _ = l.edit(net, owner, Edit::RemoveFlag(f));
        }
        true
    }

    fn line(&self, k: BuildingKind) -> Line {
        self.lines[k as usize]
    }

    // Only the competitive Free Play economy adjusts its priorities.
    pub(super) fn prepare_training(&mut self, l: &mut Logistics) {
        self.mobilizing = self.generals < self.guard() && self.soldiers > self.openings;
        if self.mobilizing
            && self.line(Mint).staffed
            && self.stock[Coin as usize] < 4
            && self.stock[Gold as usize] > 0
        {
            let priority = Priority::Input(Mint, Coal);
            if l.priorities()
                .get(priority)
                .is_some_and(|weight| weight < 80)
            {
                l.adjust(l.depot.owner, priority, true);
            }
        }
    }

    fn recruiting(&self) -> bool {
        self.soldiers + self.generals < self.vacancies + self.guard()
    }

    fn guard(&self) -> usize {
        [Fortress, Watchtower]
            .into_iter()
            .find(|&k| self.line(k).committed > 0)
            .map_or(1, |k| usize::from(k.garrison()))
    }

    fn loaded(&self, l: &Logistics, k: BuildingKind) -> bool {
        let line = self.line(k);
        // Gold statistics group the foods together. Require local evidence
        // for every shop as well as output in two completed 2880-tick rows.
        let product = if k == Armory {
            Sword
        } else {
            k.output().unwrap()
        };
        let group = product.group() as usize;
        line.busy > 0
            && line.busy == line.committed
            && (0..2).all(|ago| l.history().row(2, ago).wares[group] > 0)
    }

    /// On expansion shorten a real input leg as well as the depot walk.
    /// The oldest local supplier breaks ties independently of map order.
    pub(super) fn supplier(&self, net: &Network, l: &Logistics, k: BuildingKind) -> Option<Node> {
        if k == Academy {
            return Some(l.store(self.origin).position);
        }
        if self.line(k).committed == 0 || k.inputs().is_empty() || k.garrison() > 0 {
            return None;
        }
        l.buildings()
            .filter(|b| {
                b.kind.output().is_some_and(|m| k.inputs().contains(&m))
                    && b.staffed()
                    && !b.exhausted
                    && l.management().producing(b.flag)
                    && net.walk_component(b.flag) == net.walk_component(self.origin)
            })
            .min_by_key(|b| (b.completed, b.flag))
            .map(|b| b.position)
    }

    pub(super) fn can_start_site(&self) -> bool {
        self.sites < PROJECTS
    }

    // The miner remains at an exhausted mine until it is demolished.
    // Prefer losing the fewest meals, and leave the road intact.
    fn spent_mine(&self, net: &Network, l: &Logistics) -> Option<Node> {
        let district = net.walk_component(self.origin);
        l.buildings()
            .filter(|b| {
                b.exhausted
                    && b.staffed()
                    && b.kind.size() == Size::Mine
                    && net.walk_component(b.flag) == district
            })
            .min_by_key(|b| (b.stock.iter().map(|&n| u16::from(n)).sum::<u16>(), b.flag))
            .map(|b| b.position)
    }

    // A replacement may have lost the last bar while it was being
    // built. Release a miner only once a real workplace needs him.
    // He must still walk back to a depot before he can be dispatched.
    pub(super) fn recover_miner(&self, net: &mut Network, l: &mut Logistics) -> bool {
        if self.tool != Some(Pickaxe)
            || self.iron_ready + self.stock[Iron as usize] != 0
            || net.draft().is_some()
        {
            return false;
        }
        let district = net.walk_component(self.origin);
        let local = |f| net.walk_component(f) == district;
        let stalled = l.works.vacant.iter().any(|f| {
            let b = &l.works.buildings[f];
            matches!(b.kind, CoalMine | IronMine)
                && b.stage == Stage::Ready
                && local(*f)
                && l.management().producing(*f)
                && self.line(b.kind).committed == 1
                && self.line(b.kind).exhausted > 0
                && self.stock[b.kind.output().unwrap() as usize] == 0
        });
        if !stalled
            || missing_tool(net, l, district, Job::Miner).is_none()
            || incoming(net, l, district, Job::Miner, Pickaxe)
            || l.buildings()
                .any(|b| local(b.flag) && b.kind == Metalworks && b.started.is_some())
            || l.wares()
                .any(|(_, w)| w.material == Iron && net.flag(w.source).is_some() && local(w.source))
        {
            return false;
        }
        self.spent_mine(net, l)
            .is_some_and(|at| l.demolish(net, l.depot.owner, at))
    }

    fn missing_mines(&self, l: &Logistics, proposed: BuildingKind) -> usize {
        [IronMine, CoalMine]
            .into_iter()
            .filter(|&mine| {
                mine != proposed && self.line(mine).committed == 0 && l.building_permitted(mine)
            })
            .count()
    }

    // Requiring a spare tool before proposing the next workplace can
    // permanently hide a shortage. Accept a feasible replacement, but
    // order it only for a funded site or an actual vacancy.
    fn crew(&self, net: &Network, l: &Logistics, k: BuildingKind) -> bool {
        let local = |d: &&Depot| net.walk_component(d.flag) == net.walk_component(self.origin);
        let available = |job| l.depots().filter(local).any(|d| l.can_hire(d, job));
        let hired = available(k.job()) && (k != Quarry || self.quarry_crew);
        // Budget the first weapon as well as an armorer's hammer.
        // Once delivered to the armory a bar cannot equip a miner.
        let mining = self.missing_mines(l, k).saturating_sub(self.spare_miners);
        let bars = self.iron_ready + self.stock[Iron as usize];
        if k == Armory
            && self.stock[Iron as usize] > 0
            && mining > 0
            && bars <= self.tool_bills + mining + usize::from(!hired)
        {
            return false;
        }
        if hired {
            return true;
        }
        if k.job().tool().is_none() || k == Metalworks || !available(Job::Helper) {
            return false;
        }
        let mut boards = k.cost(Board) + 1;
        let mut stone = k.cost(Stone);
        if !self.smith {
            if self.line(Metalworks).committed > 0
                || !l.building_permitted(Metalworks)
                || !available(Job::Metalworker)
            {
                return false;
            }
            boards += Metalworks.cost(Board);
            stone += Metalworks.cost(Stone);
        }
        // Without spare miners, optional expansion must leave enough
        // metal to equip the missing ore and coal crews. No pickaxe
        // is actually ordered until a surveyed mine needs its worker.
        bars > self.tool_bills + mining
            && self.stock[Board as usize] >= usize::from(boards)
            && self.stock[Stone as usize] >= usize::from(stone)
    }

    // Rank missing chains, not hidden reserves. A site, an idle miner
    // or a repairable mine still counts. A lost gate or exhaustion
    // releases the slot without granting a new sign or a free crew.
    pub(super) fn mines(&self, net: &Network, l: &Logistics) -> Vec<BuildingKind> {
        // Leave the opening food line room to catch up. Budget the
        // same six-meal reserve used by projects per competing line.
        // A first or sole replacement can start with one real meal.
        let meals = economy::FOOD
            .iter()
            .map(|&m| self.stock[m as usize])
            .sum::<usize>();
        let competing = [IronMine, CoalMine, GraniteMine, GoldMine]
            .iter()
            .map(|&k| self.line(k).committed)
            .sum::<usize>();
        if meals == 0 {
            return Vec::new();
        }
        // Coal is shared by three separate military lines. One more mine
        // needs a blocked consumer, two productive samples, a crew, and
        // the same food reserve and observed signs as the first one.
        let customers = [Smelter, Armory, Mint]
            .into_iter()
            .filter(|&k| self.line(k).committed > 0)
            .count();
        let coal_pressure = self.short[Coal as usize]
            && self.stock[Coal as usize] == 0
            && self.line(CoalMine).committed < customers
            && self.loaded(l, CoalMine);
        let mut kinds = vec![IronMine, CoalMine, GraniteMine, GoldMine];
        kinds.retain(|&k| {
            // The loss of the last fuel or ore producer is a replacement,
            // not a capacity increase. Requiring a new six-meal reserve
            // for every other mine can keep metalworking idle indefinitely.
            let replace = matches!(k, IronMine | CoalMine)
                && self.line(k).committed == 0
                && self.line(k).exhausted > 0
                && self.line(Smelter).staffed
                && self.stock[k.output().unwrap() as usize] == 0;
            (replace || competing == 0 || meals >= 6 * (competing + 1))
                && (self.line(k).committed == 0 || k == CoalMine && coal_pressure)
                && l.building_permitted(k)
                && (self.crew(net, l, k) || replace && self.spent_mine(net, l).is_some())
                && self.stock[Board as usize] >= usize::from(k.cost(Board))
        });
        kinds.sort_by_key(|&k| {
            let item = k.output().unwrap() as usize;
            (
                !(self.short[item] || self.mobilizing && matches!(k, GoldMine | CoalMine)),
                self.line(k).exhausted == 0,
                self.stock[item],
            )
        });
        kinds
    }

    // Stock already excludes reservations and every local construction
    // bill. Leave a fortress in reserve and fund a full rack. A dwindling
    // or inactive source needs an extra rack in hand.
    pub(super) fn siege_budget(&self, l: &Logistics) -> bool {
        // A district still gaining the area of a post without fighting
        // has a better use for builders and stone. Use the same public
        // land series as capacity planning over a longer interval.
        let prior = l.history().row(2, 4).values[0];
        if prior > 0 && u32::from(l.depot.land).saturating_sub(prior) > 120 {
            return false;
        }
        let replenishing = (self.line(Quarry).staffed || self.line(GraniteMine).staffed)
            && (0..2).any(|i| l.history().row(2, i).wares[Stone.group() as usize] > 0);
        let rack = Catapult.capacity(Stone);
        self.room
            && self.sites < PROJECTS
            && self.line(Sawmill).staffed
            && self.stock[Board as usize]
                >= usize::from(Catapult.cost(Board) + Fortress.cost(Board))
            && self.stock[Stone as usize]
                >= usize::from(
                    Catapult.cost(Stone)
                        + Fortress.cost(Stone)
                        + if replenishing { rack } else { 2 * rack },
                )
            && !self.short[Stone as usize]
    }

    // Build a second district while the first is still supplying the opening.
    // The third needs sustained growth or genuine pressure on the stockpile.
    // A six-minute chart row counts output, not deliveries back to a depot.
    fn capacity(&self, l: &Logistics) -> (usize, usize) {
        let land = usize::from(l.depot.land);
        let history = l.history();
        let gained = u32::from(l.depot.land).saturating_sub(history.row(2, 1).values[0]);
        // Compare with one meaningful frontier gain. During a pause
        // in occupation, a funded construction backlog still counts.
        let growing = gained >= 60 || self.sites > 0;
        let pressure = |m: Material, used: u64| {
            let recent: u64 = (0..2)
                .map(|ago| u64::from(history.row(2, ago).wares[m.group() as usize]))
                .sum();
            // Compare the last two rows against the actual average burn rate.
            // Reserve enough for the next wave of three construction sites.
            let bill = usize::from(Fortress.cost(m)) * 3;
            self.stock[m as usize] < bill
                && (growing
                    || u128::from(recent) * u128::from(l.tick) < u128::from(used) * 5760
                    || self.short[m as usize])
        };
        let boards = pressure(
            Board,
            l.economy()
                .boards_used
                .saturating_add(l.production_stats().used[Board as usize]),
        );
        let stones = pressure(
            Stone,
            l.economy()
                .stones_used
                .saturating_add(l.production_stats().used[Stone as usize]),
        );
        let scale = |short: bool| {
            let next = if land >= 900 && growing || land >= 600 && short {
                3
            } else if land >= 450 && (growing || short) {
                2
            } else {
                1
            };
            if short && land >= 450 {
                next.max(2 + land / 1200)
            } else {
                next
            }
        };
        (
            scale(boards),
            scale(stones) + usize::from(land >= 700 && (growing || stones)),
        )
    }

    fn construction(&self, net: &Network, l: &Logistics, plan: &mut Vec<BuildingKind>) {
        let (mills, pits) = self.capacity(l);
        let count = |k| self.line(k).local;
        let boards = self.stock[Board as usize];
        let stone = self.stock[Stone as usize];
        let timber = count(Sawmill).min(mills);
        // Keep the new cutters and a planting area close in time. A mill
        // without feed is a reason to fix supply before adding another.
        let extra = [
            (Quarry, pits),
            (Forester, mills.min(timber + 1)),
            (Woodcutter, 2 * mills.min(timber + 1)),
            (Sawmill, mills),
        ];
        for (k, goal) in extra {
            let line = self.line(k);
            if plan.contains(&k)
                || line.local >= goal
                || line.pending
                || line.stalled
                || !l.building_permitted(k)
            {
                continue;
            }
            if line.local > 0 {
                if !self.room || boards < 6 || (k == Sawmill && stone < 4) {
                    continue;
                }
                if k == Woodcutter && count(Forester) < goal.div_ceil(2).saturating_sub(1) {
                    continue;
                }
                if k == Sawmill
                    && count(Woodcutter) <= 2 * timber
                    && self.stock[Log as usize] < usize::from(Sawmill.capacity(Log))
                {
                    continue;
                }
            }
            if self.crew(net, l, k) {
                plan.push(k);
            }
        }
    }

    pub(super) fn funded_post(&self, kind: BuildingKind) -> bool {
        // A busy gate may clear before the next departure. Allow for
        // another wave of board orders while the roads are catching up.
        let boards = usize::from(kind.cost(Board) + Farm.cost(Board));
        self.line(Sawmill).staffed
            && self.stock[Board as usize] >= boards * if self.room { 1 } else { 2 }
            && self.stock[Stone as usize] >= usize::from(kind.cost(Stone) + Farm.cost(Stone))
    }

    pub(super) fn projects(&self, net: &Network, l: &Logistics) -> Vec<BuildingKind> {
        if !self.can_start_site() {
            return Vec::new();
        }
        let crew = |k| self.crew(net, l, k);
        let free = |m: Material| self.stock[m as usize];
        let count = |k| self.line(k).committed;
        let need = |m: Material| self.short[m as usize] && free(m) == 0;
        let meals = economy::FOOD.iter().map(|&m| free(m)).sum::<usize>();
        let mut plan = Vec::new();

        // Start a chain only from observed supplies. In particular a vacant
        // metalworker without tongs cannot bootstrap their own workshop.
        let forge = self.tool.is_some()
            && self.tool != Some(Tongs)
            && count(Metalworks) == 0
            && crew(Metalworks)
            && l.building_permitted(Metalworks);
        if (forge || need(Iron))
            && free(Iron) == 0
            && count(Smelter) == 0
            && free(Ore) > 0
            && free(Coal) > 0
            && crew(Smelter)
        {
            plan.push(Smelter);
        }
        if forge
            && (free(Iron) > 0 || self.iron_ready > 0)
            && free(Board) > usize::from(Metalworks.cost(Board))
        {
            plan.push(Metalworks);
        }

        // Do not mistake an empty downstream buffer for low capacity.
        // Look upstream first, requiring surplus feed for a second processor.
        let bread = self.meals_needed > 0 || meals < 6;
        // A mill can take the entire harvest before a brewery opens.
        // Look for a second growing area when the two chains compete.
        // A pending, blocked or disconnected farm cannot justify another.
        let grain = self.line(Farm);
        let shared = count(Mill) > 0 && (count(Brewery) > 0 || count(Armory) > 0);
        if shared
            && grain.committed == 1
            && grain.staffed
            && !grain.stalled
            && self.room
            && free(Grain) < 6
            && free(Beer) < 6
            && free(Board) >= 6
            && free(Stone) >= 4
            && crew(Farm)
            && (0..2).all(|ago| l.history().row(2, ago).wares[Grain.group() as usize] > 0)
        {
            plan.push(Farm);
        }
        for (k, pressure) in [
            (
                Farm,
                bread && need(Grain) && free(Flour) < 6 && (free(Water) > 0 || count(Well) > 0),
            ),
            (Mill, bread && need(Flour) && free(Grain) >= 6),
            (Well, need(Water)),
            (
                Bakery,
                self.meals_needed > 0 && meals == 0 && free(Flour) >= 6 && free(Water) >= 6,
            ),
            (Smelter, need(Iron) && free(Ore) >= 6 && free(Coal) >= 6),
        ] {
            if pressure && !plan.contains(&k) && self.loaded(l, k) && crew(k) {
                plan.push(k);
            }
        }

        // Preserve the first timber line and access to stone ahead of
        // optional expansion. Existing tool requests still come first.
        for (k, goal) in [(Sawmill, 1), (Woodcutter, 2), (Forester, 1), (Quarry, 1)] {
            let line = self.line(k);
            if line.local < goal
                && !line.stalled
                && (crew(k) || line.local == 0 && line.exhausted == 0)
            {
                plan.push(k);
            }
        }
        // The first expansion competes with the opening. Later frontiers
        // yield to civilian projects and purchases for recruitment.
        let opening = !l.buildings().any(|b| b.kind.garrison() > 0);
        if opening {
            plan.extend([Guardhouse, Barracks, Watchtower, Fortress]);
        }
        for k in [Farm, Well, Mill, Bakery, Fishery] {
            if count(k) > 0 || plan.contains(&k) {
                continue;
            }
            let spent = self.line(k).exhausted;
            // One exploratory alternative avoids covering a dry district
            // with speculative wells and fisheries.
            let replace = match k {
                Well => spent == 1 && need(Water),
                Fishery => spent == 1 && bread,
                _ => false,
            };
            if spent == 0 || (replace && crew(k)) {
                plan.push(k);
            }
        }
        // Preserve the opening and material needed for food and timber.
        // Gold stock is evidence for a mint, never a substitute for coal.
        let metal = free(Coal) > 0 && (free(Ore) > 0 || free(Iron) > 0);
        let kits = free(Sword).min(free(Shield));
        let arms = l.building_permitted(Armory) && (crew(Armory) || count(Armory) > 0);
        let funded = free(Board) >= 6 && free(Stone) >= 4 && (meals >= 3 || count(Bakery) > 0);
        if funded {
            // Direct shipments to the smelter or armory can leave the
            // depot empty even when a local coal mine is productive.
            let coal = free(Coal) > 0 || meals >= 6 && self.line(CoalMine).busy > 0;
            let mint_coal = coal || (self.mobilizing && meals >= 6 && self.line(CoalMine).staffed);
            if count(Mint) == 0 && free(Gold) > 0 && mint_coal && crew(Mint) {
                plan.push(Mint);
            }
            let schools = count(Academy);
            let tuition = free(Coin) > 0
                || count(Mint) > 0
                    && (free(Gold) > 0 || l.production_stats().produced[Coin as usize] > 0);
            let demand = self.mobilizing && self.soldiers >= 2
                || self.soldiers >= 4
                || self.soldiers > 0 && count(Armory) > 0
                || self.soldiers == 0 && count(Armory) > 0 && count(Brewery) > 0;
            // Keep a full refill per existing school in uncommitted stores.
            let expand = self.training == schools
                && free(Coin) >= usize::from(Academy.capacity(Coin)) * schools
                && self.soldiers >= 4 * schools
                && count(Mint) > 0
                && count(GoldMine) > 0
                && count(CoalMine) > 0;
            if tuition && demand && (schools == 0 || expand) && free(Stone) >= 7 {
                plan.push(Academy);
            }
            if arms
                && metal
                && kits < 6
                && count(Smelter) == 0
                && free(Ore) > 0
                && crew(Smelter)
                && !plan.contains(&Smelter)
            {
                plan.push(Smelter);
            }
            if count(Armory) == 0
                && arms
                && free(Iron) > 0
                && coal
                && kits < 6
                && self.tool.is_none()
            {
                plan.push(Armory);
            }
            if count(Brewery) == 0
                && free(Beer) < 6
                && (kits > 0 || count(Armory) > 0)
                && crew(Brewery)
                // A mill can reserve every new grain at dispatch. A
                // productive local farm and a food buffer also qualify.
                && (free(Grain) > 0 || meals >= 6 && self.line(Farm).busy > 0)
                && free(Water) > 0
            {
                plan.push(Brewery);
            }
        }
        // Each additional workshop needs a full refill of every input
        // after open orders. Keep one refill for the competing bread and
        // coal lines too. Check actual output from every existing shop.
        if funded && self.room && meals >= 12 {
            for (k, pressure) in [
                (
                    Armory,
                    self.recruiting() && kits == 0 && free(Beer) >= 3 && self.tool.is_none(),
                ),
                (Brewery, self.recruiting() && free(Beer) == 0 && kits >= 3),
                (
                    Mint,
                    count(Academy) > 0 && self.soldiers > 0 && free(Coin) == 0,
                ),
            ] {
                if pressure
                    && count(k) > 0
                    && self.loaded(l, k)
                    && crew(k)
                    && k.inputs().iter().all(|&m| {
                        let shared = matches!(m, Grain | Water | Coal);
                        free(m) >= usize::from(k.capacity(m)) * (1 + usize::from(shared))
                    })
                {
                    plan.push(k);
                }
            }
        }
        self.construction(net, l, &mut plan);
        // A tower or fortress can tie up a builder for several reviews.
        // Keep the last opening for a mine or civilian project. Substituting
        // a cheaper post here would still use the same opening.
        if !opening && !(self.large_post_underway && self.sites + 1 == PROJECTS) {
            plan.extend([Fortress, Watchtower, Guardhouse, Barracks]);
        }
        plan.retain(|&k| {
            l.building_permitted(k)
                && [Board, Stone]
                    .into_iter()
                    .all(|m| usize::from(k.cost(m)) <= free(m))
                && (k.garrison() == 0 || crew(k))
        });
        plan
    }

    /// Issue only ordinary player orders. Keep the last kit producers from
    /// monopolizing coal, ore and grain when their partner is blocked.
    pub(super) fn defense(&self, net: &Network, l: &mut Logistics) {
        let count = |k| self.line(k).committed;
        let military = count(Armory) + count(Mint) + count(Academy) + count(Brewery) > 0;
        // A lost school or brewery must not leave the old suppression
        // orders active forever.
        if !military && !self.switched {
            return;
        }
        let side = l.depot.owner;
        if military && l.has_headquarters() {
            // An expanding frontier can call on the same soldiers as the
            // home guard. Build a reserve one private at a time, up to the
            // largest post we have commissioned, while two crews are free.
            let guard = self.guard() as u8;
            let wanted = l.management().reserve(0).1;
            let free = l.depot.stock.workers[Job::Private as usize];
            if wanted > 1
                && self.openings > self.soldiers + self.generals
                && net.walk_component(l.depot.flag) == net.walk_component(self.origin)
            {
                l.manage(side, Manage::Reserve(0, false));
            } else if (wanted == 0 && (free >= 2 || count(Armory) > 0))
                || (wanted < guard && free >= 2 * u16::from(guard))
            {
                l.manage(side, Manage::Reserve(0, true));
            }
        }
        let stock = |m: Material| self.stock[m as usize];
        let kits = stock(Sword).min(stock(Shield));
        let meal_count: usize = economy::FOOD.iter().map(|&m| stock(m)).sum();
        let local = |f| net.walk_component(f) == net.walk_component(self.origin);
        // A vacant defensive post takes precedence over a replacement
        // class. Send only the missing number back through the door.
        let mut missing = self.openings.saturating_sub(self.soldiers + self.generals);
        // An empty mint input slot between deliveries is not a reason
        // to dismiss a class. A staffed, supplied district can refill it.
        let renewable =
            self.line(Mint).staffed && self.line(GoldMine).staffed && self.line(CoalMine).staffed;
        let mut targets = Vec::new();
        for (&f, class) in &l.works.academies {
            if !local(f) {
                continue;
            }
            let b = &l.works.buildings[&f];
            let funded = b.stock[Coin as usize] + b.inbound[Coin as usize] > 0
                || stock(Coin) > 0
                || self.mint_supply
                || renewable;
            let mut target = if funded { ACADEMY_CAPACITY } else { 0 };
            if missing > 0 {
                target = target.min(class.len().saturating_sub(missing) as u8);
                missing = missing.saturating_sub(class.len());
            }
            if l.academy_target(f) != target {
                targets.push((f, target));
            }
        }
        for (f, target) in targets {
            l.set_academy_target(net, side, f, target);
        }
        let train = l.works.academies.iter().any(|(&f, class)| {
            local(f)
                && l.academy_target(f) > 0
                && l.management().producing(f)
                && (self.soldiers > 0 || !class.is_empty())
        });
        // A mint can ship directly to a nearby post without ever adding
        // to depot stock. Let every post yield scarce coins to a local
        // class. The ordinary switch leaves dispatched loads intact.
        let scarce = train && stock(Coin) < 4;
        // A nearby mill can win every grain even against a higher
        // distribution weight. When equipment is waiting and the mines
        // have food, yield a delivery to an empty staffed brewery.
        // Leave all paid batches and existing shipments intact.
        let backlog = kits >= 3 && stock(Beer) == 0 && self.line(Brewery).local > 0;
        let backed = backlog && self.mines_fed && self.line(Bakery).staffed;
        let brew_next = self.empty_brewery
            && kits > 0
            && stock(Beer) == 0
            && (backed || meal_count >= 12 || backlog && meal_count >= 6 && self.meals_needed == 0);
        // Where the armory is waiting on beer and mine food is scarce,
        // rest a mine with two complete refills banked per consumer.
        // Leave the entire first refill available for a cold restart.
        let conserve = |m: Material, customers: usize| {
            let buffer = 6 * customers.max(1);
            (
                backlog && meal_count < 6 && stock(m) >= 2 * buffer,
                stock(m) < buffer || meal_count >= 12 || count(Brewery) == 0,
            )
        };
        // The mint can win every new coal delivery. Yield the next one
        // when there is no kit and only fuel stands in the way of a
        // smelt or weapon. Inbound fuel clears the stall.
        let yield_fuel = self.metal_needs_coal && kits == 0 && stock(Coal) == 0;
        let goal = if self.recruiting() {
            self.guard().max(6)
        } else {
            6
        };
        let mut orders = Vec::new();
        for b in l
            .buildings()
            .filter(|b| b.stage == Stage::Ready && local(b.flag))
        {
            let f = b.flag;
            let on = l.management().producing(f);
            if b.kind.garrison() > 0 {
                let enabled = l.management().coins(f);
                if scarce && enabled {
                    orders.push(Manage::Coins(f, false));
                } else if !scarce && !enabled && (stock(Coin) > 0 || self.mint_supply) {
                    orders.push(Manage::Coins(f, true));
                }
                continue;
            }
            let (surplus, short) = match b.kind {
                IronMine if !b.exhausted => conserve(Ore, count(Smelter)),
                CoalMine if !b.exhausted => {
                    conserve(Coal, count(Smelter) + count(Armory) + count(Mint))
                }
                GoldMine if !b.exhausted => conserve(Gold, count(Mint)),
                Mill => (brew_next, !brew_next),
                Brewery => (
                    stock(Beer) >= goal
                        || (meal_count < 3
                            && stock(Grain) < 3
                            && count(Bakery) > 0
                            && !backed
                            && b.stock[Grain as usize] + b.inbound[Grain as usize] == 0),
                    stock(Beer) < goal.div_ceil(2),
                ),
                Armory => {
                    // A nearer armory can win every new bar. Yield only
                    // when both shops are empty and the requested tool
                    // actually failed to start. An inbound bar suffices.
                    let yield_bar = b.stock[Iron as usize] + b.inbound[Iron as usize] == 0
                        && self
                            .waiting_shop
                            .is_some_and(|shop| net.freight_connected(f, shop, l.load()));
                    (kits >= goal || yield_bar, kits < goal.div_ceil(2))
                }
                Smelter => (stock(Iron) >= 8, stock(Iron) < 4 || self.tool.is_some()),
                Mint => (stock(Coin) >= 12 || yield_fuel, stock(Coin) < 6),
                _ => continue,
            };
            if (on && surplus) || (!on && short && !surplus) {
                orders.push(Manage::Production(f, !on));
            }
        }
        for order in orders {
            l.manage(side, order);
        }
    }
}

#[test]
fn extra_quarry_leaves_tools_for_both_mines() {
    crate::logistics::campaign::tests::synthetic(|net, l, _| {
        l.depot.stock.workers[HELPER] = 10;
        let service = transport::Service::new(net, l);
        for (miners, masons, picks, allowed) in [
            (0, 0, 2, false),
            (0, 0, 3, true),
            (1, 0, 2, true),
            (0, 1, 0, true),
        ] {
            l.depot.stock.workers[Job::Miner as usize] = miners;
            l.depot.stock.workers[Job::Stonemason as usize] = masons;
            l.depot.stock.wares[Pickaxe as usize] = picks;
            let review = Review::observe(net, l, l.depot.flag, &service, &Posts::default(), None);
            assert!(l.can_hire(&l.depot, Job::Stonemason));
            assert_eq!(review.crew(net, l, Quarry), allowed);
        }
    });
}
