use super::*;
use crate::{
    assets::{PoseStep, Scripts},
    sim::GameplayRng,
    world::Size,
};
use std::sync::Arc;

mod productivity;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteError {
    Locked,
    NoDepot,
    WrongOwner,
    InvalidSite,
    Occupied,
    Gate(Error),
}
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Leveling,
    Construction,
    Ready,
}
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocker {
    NoPath,
    DoorBusy,
    NoWorker(Job),
    Missing(Material),
    NoTrees,
    Exhausted,
    NoField,
    NoGame,
    NoTarget,
    NoFood,
    NoToolSelected,
    BusyTree,
    FullFlag,
    NoDestination,
}
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outdoor {
    Plant,
    Quarry,
    Shoot(Direction),
    Dress,
    Sow,
    Harvest,
    Fish(Direction),
}
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    Outside {
        target: Node,
        stand: Node,
        work: Outdoor,
        pose: Option<usize>,
    },
    Approach,
    Level {
        spot: u8,
        height: u8,
        step: usize,
    },
    Builder,
    Inside,
    ToTree(Node),
    Chop(usize),
    Haul,
    Leave,
    Enter,
    Shipwright {
        target: Node,
        pose: Option<usize>,
    },
}
#[derive(serde::Serialize, serde::Deserialize, Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Economy {
    pub leveled: u64,
    pub built: u64,
    pub converted: u64,
    pub boards_used: u64,
    pub stones_used: u64,
    pub felled: u64,
    pub sawn: u64,
    pub logs_used: u64,
    pub logs_stored: u64,
    pub boards_stored: u64,
    pub fresh_sawn: u64,
    pub fresh_stored: u64,
    pub first_return: Option<(u64, Node, WareId)>,
    pub demand_checks: u64,
    pub route_checks: u64,
    pub lost_claims: u64,
}
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
struct Lot {
    material: Material,
    tree: Option<Node>,
}
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Building {
    pub kind: BuildingKind,
    pub position: Node,
    pub flag: FlagId,
    pub stage: Stage,
    pub assigned: Option<WorkerId>,
    pub blocked: Option<Blocker>,
    pub stock: [u8; 31],
    pub inbound: [u8; 31],
    pub exhausted: bool,
    pub training: u8,
    next_sword: bool,
    pub(super) fully_trained: bool,
    pub built: [u8; 3],
    pub step: u8,
    pub started: Option<u64>,
    /// Display statistic only. No production decision reads these counters.
    pub productivity: u8,
    work_done: u8,
    pub completed: Option<u64>,
    pub(crate) builder_since: u64,
    pub(crate) work_since: Option<u64>,
    logs: VecDeque<Option<Node>>,
    batch: Option<Lot>,
    output: Option<Lot>,
    pub(super) home: bool,
    pub(super) manned: bool,
    pub(super) cutting: Option<Node>,
}

impl Building {
    /// BUILDINGS::Remove discards buffered stock and finished goods. Inputs
    /// already charged at StartWork must never be charged a second time.
    pub(super) fn destroyed(&self) -> [u64; 31] {
        let mut losses = self.stock.map(u64::from);
        if let Some(lot) = self.output {
            losses[lot.material as usize] += 1;
        }
        losses
    }

    pub fn cost(&self, m: Material) -> u8 {
        self.kind.cost(m)
    }
    pub fn job(&self) -> Job {
        match self.stage {
            Stage::Leveling => Job::Leveler,
            Stage::Construction => Job::Builder,
            Stage::Ready => self.kind.job(),
        }
    }
    pub fn progress(&self) -> u32 {
        if self.stage == Stage::Ready {
            return 100;
        }
        let used = u32::from(self.built[1] + self.built[2]);
        let partial = if self.step == 0 {
            100
        } else {
            u32::from(self.step) * 100 / 8
        };
        if used == 0 {
            return 0;
        }
        (((used - 1) * 100 + partial)
            / u32::from(self.cost(Material::Board) + self.cost(Material::Stone)))
        .min(100)
    }
    fn wants(&self, m: Material) -> bool {
        let i = m as usize;
        match self.stage {
            Stage::Leveling => false,
            Stage::Construction => {
                self.assigned.is_some()
                    && self.cost(m) > 0
                    && self.built[i] + self.stock[i] + self.inbound[i] < self.cost(m)
            }
            Stage::Ready => {
                !self.exhausted
                    && !self.fully_trained
                    && (self.kind.garrison() == 0 || self.manned)
                    && self.stock[i] + self.inbound[i] < self.kind.capacity(m)
            }
        }
    }
    fn input_score(&self, m: Material, priorities: &Priorities) -> u32 {
        let i = m as usize;
        let filled =
            u32::from(self.stock[i] + self.inbound[i]) * 100 / u32::from(self.kind.capacity(m));
        (100 - filled + 3 * u32::from(priorities.weight(self.kind, m))) / 4
    }
    pub fn pending_output(&self) -> Option<Material> {
        self.output.map(|lot| lot.material)
    }
    pub fn pending_board(&self) -> bool {
        self.output
            .is_some_and(|lot| lot.material == Material::Board)
    }
    pub fn staffed(&self) -> bool {
        self.manned
    }
}
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub(crate) struct Works {
    /// Bound separately by the native save extension, preserving old snapshots.
    #[serde(skip)]
    pub(super) management: Management,
    /// Last per-kind sample used when a new worker arrives. Saved in v7.
    #[serde(skip)]
    pub(crate) starting_rates: [u8; 32],
    pub(super) buildings: BTreeMap<FlagId, Building>,
    pub(super) at: BTreeMap<Node, FlagId>,
    #[serde(skip)]
    pub(crate) scripts: Arc<Scripts>,
    pub(super) stats: Economy,
    pub(super) vacant: BTreeSet<FlagId>,

    pub(super) consumers: [BTreeSet<FlagId>; 31],
    pub(super) priorities: Priorities,
    pub(super) production: Production,
    pub(super) fields: BTreeMap<u64, Vec<Node>>,
    pub(super) saplings: BTreeMap<u64, Vec<Node>>,
    pub(super) animals: BTreeMap<Node, Vec<u8>>,
    pub(super) hunting: bool,
    pub(super) carcasses: BTreeSet<Node>,
    pub(super) wildlife_scan: u8,
    pub(super) garrisons: BTreeSet<FlagId>,
    pub(super) revealed: BTreeSet<Node>,
    pub(super) claims: BTreeSet<Node>,
    pub(super) decaying: BTreeMap<u64, Vec<Node>>,
}
impl Works {
    pub(super) fn new(scripts: Arc<Scripts>, priorities: Priorities) -> Self {
        Self {
            management: Management::default(),
            starting_rates: [0; 32],
            buildings: BTreeMap::new(),
            at: BTreeMap::new(),
            scripts,
            priorities,
            production: Default::default(),
            fields: Default::default(),
            saplings: Default::default(),
            animals: Default::default(),
            hunting: false,
            carcasses: Default::default(),
            wildlife_scan: 0,
            stats: Economy::default(),
            vacant: BTreeSet::new(),
            consumers: Default::default(),
            garrisons: Default::default(),
            revealed: Default::default(),
            claims: BTreeSet::new(),
            decaying: BTreeMap::new(),
        }
    }
    pub(super) fn index(&mut self, flag: FlagId) {
        let b = &self.buildings[&flag];
        for m in [Material::Board, Material::Stone]
            .into_iter()
            .chain(b.kind.inputs().iter().copied())
        {
            let set = &mut self.consumers[m as usize];
            if b.wants(m) {
                set.insert(flag);
            } else {
                set.remove(&flag);
            }
        }
    }

    #[cfg(test)]
    pub(super) fn check_demand(&self) {
        for material in [Material::Board, Material::Stone].into_iter().chain(
            BuildingKind::ALL
                .into_iter()
                .flat_map(|k| k.inputs().iter().copied()),
        ) {
            let full_scan = self
                .buildings
                .iter()
                .filter_map(|(&f, b)| b.wants(material).then_some(f));
            assert!(self.consumers[material as usize]
                .iter()
                .copied()
                .eq(full_scan));
        }
    }
}
impl Logistics {
    pub fn buildings(&self) -> impl Iterator<Item = &Building> {
        self.works.buildings.values()
    }
    pub fn building(&self, f: FlagId) -> Option<&Building> {
        self.works.buildings.get(&f)
    }
    pub fn building_at(&self, n: Node) -> Option<&Building> {
        self.building(*self.works.at.get(&n)?)
    }
    pub fn production_stats(&self) -> &Production {
        &self.works.production
    }
    pub fn priorities(&self) -> &Priorities {
        &self.works.priorities
    }
    pub(crate) fn adjust(&mut self, player: u8, which: Priority, up: bool) -> Option<u8> {
        if self.depot.owner != player {
            return None;
        }
        self.works.priorities.change(which, up)
    }
    pub(crate) fn reset_priorities(&mut self, player: u8, group: PriorityGroup) -> bool {
        if self.depot.owner != player {
            return false;
        }
        self.works.priorities.reset(group);
        true
    }
    pub fn economy(&self) -> Economy {
        self.works.stats
    }
    pub(crate) fn military_near(&self, net: &Network, n: Node) -> bool {
        super::fields::nearby(net.base.world, n, 4).any(|p| {
            net.state.foreign.military.contains(&p)
                || (self.has_headquarters() && p == self.depot.position)
                || self.building_at(p).is_some_and(|b| b.kind.garrison() > 0)
        })
    }
    /// Shared by the activity menu and the authoritative command path.
    pub(crate) fn plan_site(
        &self,
        net: &Network,
        player: u8,
        at: Node,
        kind: BuildingKind,
    ) -> Result<(Node, Node, bool), SiteError> {
        self.check_site_rules(net, player, at, kind, false)
    }
    fn check_site_rules(
        &self,
        net: &Network,
        player: u8,
        at: Node,
        kind: BuildingKind,
        scripted: bool,
    ) -> Result<(Node, Node, bool), SiteError> {
        if self.disabled & (1 << kind as usize) != 0 {
            return Err(SiteError::Locked);
        }
        let world = net.base.world;
        let n = world.wrap(at);
        let gate = world.neighbour(n, Direction::SouthEast);
        if player != self.depot.owner
            || [n, gate]
                .iter()
                .any(|&p| net.queries().owner(p) != Some(player))
        {
            return Err(SiteError::WrongOwner);
        }
        if net.draft().is_some()
            || self.works.at.contains_key(&n)
            || (self.has_headquarters() && n == self.depot.position)
            || self
                .workers()
                .any(|w| w.node == n || w.motion.is_some_and(|s| s.from == n))
        {
            return Err(SiteError::Occupied);
        }
        let q = net.queries();
        let size = kind.size();
        if (kind == BuildingKind::Harbor && !world.harbor(n))
            || (!scripted && kind.garrison() > 0 && self.military_near(net, n))
            || !q.site(n).allows(size)
            || q.border(gate)
        {
            return Err(SiteError::InvalidSite);
        }
        let level = kind != BuildingKind::Harbor
            && matches!(size, Size::Medium | Size::Large)
            && q.slope(n) != 0;
        if let Some(id) = net.flag_at(gate) {
            let j = net.flag(id).unwrap();
            if j.flag.owner != player
                || j.flag.landing
                || j.exits[Direction::NorthWest as usize].is_some()
                || self.works.buildings.contains_key(&id)
                || (self.has_headquarters() && id == self.depot.flag)
            {
                return Err(SiteError::Occupied);
            }
        } else {
            net.check_site(player, gate).map_err(SiteError::Gate)?;
        }
        Ok((n, gate, level))
    }

    pub(crate) fn found_site(
        &mut self,
        net: &mut Network,
        player: u8,
        at: Node,
        kind: BuildingKind,
    ) -> Result<FlagId, SiteError> {
        let plan = self.plan_site(net, player, at, kind)?;
        self.place_site(net, player, kind, plan)
    }
    // SET_HOUSE calls TRANS::NewBuilding directly, outside the activity menu.
    pub(super) fn place_mission_site(
        &mut self,
        net: &mut Network,
        player: u8,
        n: Node,
        k: BuildingKind,
    ) -> Result<FlagId, SiteError> {
        let plan = self.check_site_rules(net, player, n, k, true)?;
        self.place_site(net, player, k, plan)
    }
    fn place_site(
        &mut self,
        net: &mut Network,
        player: u8,
        kind: BuildingKind,
        (n, gate, level): (Node, Node, bool),
    ) -> Result<FlagId, SiteError> {
        let f = if let Some(id) = net.flag_at(gate) {
            id
        } else {
            let Change::Placed(id) = self
                .edit(net, player, Edit::Place(gate))
                .map_err(SiteError::Gate)?
            else {
                unreachable!()
            };
            id
        };
        net.attach(n, f, kind.size() == Size::Large);
        self.works.buildings.insert(
            f,
            Building {
                kind,
                position: n,
                flag: f,
                stage: if level {
                    Stage::Leveling
                } else {
                    Stage::Construction
                },
                assigned: None,
                blocked: None,
                stock: [0; 31],
                inbound: [0; 31],
                exhausted: false,
                training: 0,
                next_sword: false,
                fully_trained: false,
                built: [0; 3],
                step: 0,
                started: None,
                completed: None,
                builder_since: 0,
                work_since: None,
                productivity: 0,
                work_done: 0,
                logs: VecDeque::new(),
                batch: None,
                output: None,
                home: false,
                manned: false,
                cutting: None,
            },
        );
        self.works.at.insert(n, f);
        self.works.hunting |= kind == BuildingKind::Hunter;
        self.works.vacant.insert(f);
        Ok(f)
    }
    pub(super) fn available(&self, m: Material) -> usize {
        self.stock_left(&self.depot, m)
    }
    fn has_material(&self, m: Material) -> bool {
        self.depots().any(|d| self.stock_left(d, m) > 0)
    }
    pub(super) fn staff_building(&mut self, net: &Network) -> bool {
        for &f in &self.works.vacant {
            if self.contest
                && net.queries().owner(self.works.buildings[&f].position) != Some(self.depot.owner)
            {
                continue;
            }
            let wanted = self.works.buildings[&f].job();
            let source = match self.hiring(net, f, wanted) {
                Ok(f) => f,
                Err(why) => {
                    let reason = match why {
                        HireError::NoPath => Blocker::NoPath,
                        HireError::DoorBusy => Blocker::DoorBusy,
                        HireError::Unavailable => Blocker::NoWorker(wanted),
                    };
                    self.works.buildings.get_mut(&f).unwrap().blocked = Some(reason);
                    continue;
                }
            };
            let job = if wanted == Job::Private {
                self.pick_soldier(self.store(source))
                    .expect("eligible soldier")
            } else {
                wanted
            };
            self.take_employee(source, job);
            let id = self.send_from(net, source, Duty::Workplace(f, Task::Approach), None);
            self.workers.get_mut(&id).unwrap().job = job;
            let b = self.works.buildings.get_mut(&f).unwrap();
            b.assigned = Some(id);
            b.fully_trained = job == Job::General;
            b.blocked = None;

            self.works.vacant.remove(&f);
            self.works.index(f);
            return true;
        }
        false
    }
    pub(super) fn reserve_delivery(&mut self, source: FlagId, target: FlagId, m: Material) {
        let id = self.reserve(m, target, true, self.tick);
        self.wares.get_mut(&id).unwrap().source = source;
        self.record_inbound(target, m);
    }

    // Both direct and reserved deliveries occupy one unit of the same
    // capacity. A store has ordinary construction inputs until it opens.
    pub(super) fn record_inbound(&mut self, target: FlagId, m: Material) {
        if !self.controls_store(target) {
            self.works.buildings.get_mut(&target).unwrap().inbound[m as usize] += 1;
            self.works.index(target);
        }
    }
    pub(super) fn order_materials(&mut self, net: &Network) {
        // Keep one reachable construction request in the same FIFO as
        // production. Waiting for the entire queue to drain starves sites
        // under sustained load, even with ample materials in the depot.
        if self.requests.iter().any(|id| {
            let cargo = &self.wares[id];
            cargo.to_building
                && self
                    .works
                    .buildings
                    .get(&cargo.target)
                    .is_some_and(|b| b.stage == Stage::Construction)
                && net
                    .freight(cargo.source, cargo.target, &self.load)
                    .is_some()
        }) {
            return;
        }
        // A new site's boards must not jump ahead of an older site's
        // stone indefinitely. Merge the two ordered demand indexes and
        // keep the board-before-stone tie break within the same site.
        let boards = &self.works.consumers[Material::Board as usize];
        let stones = &self.works.consumers[Material::Stone as usize];
        let materials = [Material::Board, Material::Stone].map(|m| (m, self.has_material(m)));
        for &f in boards.union(stones) {
            let b = &self.works.buildings[&f];
            if b.stage != Stage::Construction {
                continue;
            }
            for (m, available) in materials {
                if available && b.wants(m) {
                    if let Some(source) = self.supply(net, f, m) {
                        self.reserve_delivery(source, f, m);
                        return;
                    }
                }
            }
        }
    }
    // Keep the 240-frame order and single-inbound rule for garrisons
    // and the existing stone store. Neither is a production recipe.
    pub(super) fn request_nonindustrial(&mut self, net: &Network) {
        let mut orders = Vec::new();
        for m in [Material::Coin, Material::Stone] {
            for &f in &self.works.consumers[m as usize] {
                let b = &self.works.buildings[&f];
                if b.stage == Stage::Ready
                    && self.management().ordering(f)
                    && b.inbound[m as usize] == 0
                {
                    orders.push((
                        std::cmp::Reverse(self.works.priorities.weight(b.kind, m)),
                        f,
                        m,
                    ));
                }
            }
        }
        orders.sort_unstable();
        for (_, f, m) in orders {
            if let Some(source) = self.supply(net, f, m) {
                self.reserve_delivery(source, f, m);
            }
        }
    }

    /// Keep a single unsent production order per warehouse. The gate can
    /// admit its next order as soon as the porter leaves, independently
    /// of how many earlier loads are still crossing the road network.
    pub(super) fn request_inputs(&mut self, net: &Network) {
        use std::cmp::Reverse;
        let demand = Material::ALL.into_iter().filter(|&m| {
            !matches!(m, Material::Coin | Material::Stone)
                && !self.works.consumers[m as usize].is_empty()
        });
        if demand.clone().next().is_none() {
            return;
        }
        let mut free: BTreeMap<_, _> = self
            .depots()
            .filter(|d| !self.full(d.flag))
            .map(|d| (d.flag, d.stock.wares))
            .collect();
        // Held stock is still in inventory. Count each reservation once,
        // including exports, construction and maritime bookings.
        for id in &self.requests {
            let w = &self.wares[id];
            if w.to_building
                && !matches!(w.material, Material::Coin | Material::Stone)
                && self
                    .building(w.target)
                    .is_some_and(|b| b.stage == Stage::Ready && b.kind.capacity(w.material) > 0)
            {
                free.remove(&w.source);
            } else if let Some(stock) = free.get_mut(&w.source) {
                stock[w.material as usize] -= 1;
            }
        }
        let mut orders = Vec::new();
        for m in demand {
            let j = m as usize;
            if !free.values().any(|stock| stock[j] > 0) {
                continue;
            }
            for &f in &self.works.consumers[j] {
                let b = &self.works.buildings[&f];
                if b.stage != Stage::Ready || !self.management().ordering(f) {
                    continue;
                }
                // A missing first unit precedes a top-up. Within each
                // class use the same fill and distribution score as output.
                let covered = b.stock[j] + b.inbound[j];
                orders.push((
                    covered > 0,
                    Reverse(b.input_score(m, &self.works.priorities)),
                    f,
                    m,
                ));
            }
        }
        if orders.is_empty() {
            return;
        }
        let supplier = |f, m: Material, stock: &BTreeMap<FlagId, [u16; 31]>| {
            net.supplier(
                f,
                Mode::Ware,
                &self.load,
                stock
                    .iter()
                    .filter_map(|(&s, n)| (n[m as usize] > 0).then_some(s)),
            )
        };
        // Leave reachable sites their unpaid boards without putting a
        // site's entire bill in the porter queue.
        if orders.iter().any(|o| o.3 == Material::Board) {
            let j = Material::Board as usize;
            for &f in &self.works.consumers[j] {
                let b = &self.works.buildings[&f];
                if b.stage != Stage::Construction {
                    continue;
                }
                let mut left =
                    u16::from(b.cost(Material::Board) - b.built[j] - b.stock[j] - b.inbound[j]);
                while left > 0 {
                    let Some(source) = supplier(f, Material::Board, &free) else {
                        break;
                    };
                    let stock = &mut free.get_mut(&source).unwrap()[j];
                    let n = left.min(*stock);
                    *stock -= n;
                    left -= n;
                }
            }
        }
        orders.sort_unstable();
        let mut grants = Vec::new();
        for equal in orders.chunk_by_mut(|a, b| a.0 == b.0 && a.1 == b.1) {
            let first = self.counts.dispatched as usize % equal.len();
            equal.rotate_left(first);
            for &(_, _, f, m) in equal.iter() {
                if let Some(source) = supplier(f, m, &free) {
                    free.remove(&source);
                    grants.push((source, f, m));
                }
                if free.is_empty() {
                    break;
                }
            }
            if free.is_empty() {
                break;
            }
        }
        for (source, f, m) in grants {
            self.reserve_delivery(source, f, m);
        }
    }

    pub(super) fn receive(&mut self, id: WareId, f: FlagId) {
        let ware = self.wares.remove(&id).unwrap();
        assert_eq!(ware.target, f);
        let i = ware.material as usize;
        if self.controls_store(f) {
            self.note_receipt(f, Receipt::Goods(id));
            self.store_mut(f).stock.wares[i] += 1;
            self.works.production.stored[i] += 1;
            let stats = &mut self.works.stats;
            if ware.material == Material::Log {
                stats.logs_stored += 1;
                self.store_mut(f).logs.push_back(ware.tree);
            } else if ware.material == Material::Board {
                stats.boards_stored += 1;
                if let Some(tree) = ware.tree {
                    stats.fresh_stored += 1;
                    stats.first_return.get_or_insert((self.tick, tree, id));
                }
            }
        } else {
            let b = self.works.buildings.get_mut(&f).unwrap();
            b.stock[i] += 1;
            b.inbound[i] -= 1;
            if i == 0 {
                b.logs.push_back(ware.tree);
            }
            if !b.exhausted {
                b.blocked = None;
            }
            self.works.index(f);
        }
        self.counts.delivered += 1;
    }
    // Direct output uses the weighted demand and route cost.
    pub(super) fn destination(
        &mut self,
        net: &Network,
        from: FlagId,
        m: Material,
    ) -> Option<FlagId> {
        // FindWareDest also scores the current flag. An exporting
        // store excludes itself through its ordinary admission policy.
        self.works.stats.route_checks += 1;
        net.customer(from, &self.load, |f| {
            self.works.stats.demand_checks += 1;
            let depot = if !self.evacuation.hq_lost && f == self.depot.flag {
                Some(&self.depot)
            } else {
                self.stores.get(&f)
            };
            if let Some(depot) = depot {
                return if self.works.management.accepts(f, StockItem::Ware(m)) {
                    depot.storage_score(m)
                } else {
                    0
                };
            }
            if !self.works.management.ordering(f) || !self.works.consumers[m as usize].contains(&f)
            {
                return 0;
            }
            let b = &self.works.buildings[&f];
            if b.stage == Stage::Construction {
                return if !b.home {
                    0
                } else if m == Material::Board {
                    u32::from(self.works.priorities.boards)
                } else {
                    100
                };
            }
            b.input_score(m, &self.works.priorities)
        })
    }
    pub(super) fn make_cargo(
        &mut self,
        w: &mut Worker,
        m: Material,
        tree: Option<Node>,
        from: FlagId,
    ) {
        let id = WareId(self.next_ware);
        self.next_ware += 1;
        self.wares.insert(
            id,
            Ware {
                source: from,
                owner: w.owner,
                material: m,
                tree,
                to_building: true,
                target: from,
                location: Location::Carried(w.id),
                delivered: None,
                last_progress: self.tick,
                claimed_by: None,
                next: None,
                queued: 0,
            },
        );
        w.cargo = Some(id);
    }
    pub(super) fn deposit_output(&mut self, net: &Network, w: &mut Worker, f: FlagId) -> bool {
        if self.full(f) {
            self.works.buildings.get_mut(&f).unwrap().blocked = Some(Blocker::FullFlag);
            w.waiting = Some(Wait::FullFlag);
            return false;
        }
        let id = w.cargo.take().unwrap();
        let material = self.wares[&id].material;
        if let Some(to) = self.destination(net, f, material) {
            self.wares.get_mut(&id).unwrap().target = to;
            self.record_inbound(to, material);
        } else {
            // BUILDINGS::PutAtFlag still deposits a finished product if
            // no customer accepts it. It occupies a real slot until routed.
            self.mark_unassigned(id);
        }
        assert!(self.put(net, f, id));
        self.works.buildings.get_mut(&f).unwrap().blocked = None;
        w.waiting = None;
        true
    }
    pub(super) fn build_step(&mut self, f: FlagId) -> bool {
        let b = self.works.buildings.get_mut(&f).unwrap();
        if (1..=8).contains(&b.step) {
            b.step += 1;
            return false;
        }
        for m in [Material::Board, Material::Stone] {
            let i = m as usize;
            if b.built[i] == b.cost(m) {
                continue;
            }
            if b.stock[i] == 0 {
                b.step = 0;
                b.blocked = Some(Blocker::Missing(m));
                return false;
            }
            b.stock[i] -= 1;
            b.built[i] += 1;
            b.step = 1;
            b.blocked = None;
            if i == 1 {
                self.works.stats.boards_used += 1
            } else {
                self.works.stats.stones_used += 1
            }
            return false;
        }
        b.stage = Stage::Ready;
        b.step = 0;
        b.home = false;
        b.assigned = None;
        b.completed = Some(self.tick);
        self.works.stats.built += 1;
        if !b.kind.store() {
            self.works.vacant.insert(f);
        }
        if b.kind.garrison() > 0 {
            self.works.garrisons.insert(f);
        }
        self.works.index(f);
        true
    }

    pub(super) fn production(&mut self, net: &mut Network, rng: &mut GameplayRng, update: bool) {
        #[cfg(test)]
        let _timing = crate::profile::time("production");
        use BuildingKind::*;
        self.fill_reserve();
        let ids: Vec<_> = self.works.buildings.keys().copied().collect();
        for f in ids {
            let b = self.works.buildings.get_mut(&f).unwrap();
            let Some(actor) = b.assigned else { continue };
            if b.stage == Stage::Construction {
                let store = b.kind.store();
                if b.home && self.build_step(f) {
                    if store {
                        self.open_store(f, actor);
                    }
                    self.workers.get_mut(&actor).unwrap().duty = Duty::Returning;
                }
                continue;
            }
            if b.stage == Stage::Ready && b.kind.garrison() > 0 {
                if b.staffed() && b.training < 100 {
                    b.training += match b.kind.size() {
                        Size::Small => 1,
                        Size::Medium => 2,
                        _ => 4,
                    };
                }
                continue;
            }
            if update && b.staffed() && b.stage == Stage::Ready {
                b.finish_interval();
            }
            if b.stage != Stage::Ready || b.exhausted {
                continue;
            }
            // An indoor worker away with the output (including a wait at
            // a full flag) still gets one SendOutput pass. Outdoor work
            // keeps its started batch until the worker has returned.
            if b.staffed() && !b.home && b.started.is_none() {
                b.work_done += 1;
            }
            // Gold checks stop only at StartWork. A finished lot can still
            // leave and a batch that consumed its inputs must complete.
            if !self.works.management.producing(f) && b.started.is_none() && b.output.is_none() {
                continue;
            }
            if b.staffed() && b.started.is_some() {
                b.work_done += 2;
            }
            // Boat batches have an indoor script start. A ship board uses
            // the same 14 work passes, including the wait for the worker.
            let building_hull = b.kind == Shipyard && b.started.is_some() && b.work_since.is_none();
            if building_hull
                || matches!(
                    b.kind,
                    Woodcutter | Farm | Fishery | Forester | Quarry | Hunter
                )
            {
                if b.started.is_some() {
                    b.step += 1;
                    if b.step >= b.kind.steps() {
                        if b.home {
                            b.started = None;
                            b.step = 0;
                        } else {
                            b.step -= 1;
                        }
                    }
                } else if b.home {
                    if b.kind == Woodcutter {
                        self.start_chop(net, f, actor, rng);
                    } else {
                        self.start_outside(net, f, actor, rng);
                    }
                    self.count_start(f);
                }
                continue;
            }
            if !b.home {
                continue;
            }
            if b.kind == Lookout {
                continue;
            }
            if b.kind == Shipyard
                && self.shipyards.contains(&b.position)
                && b.started.is_none()
                && b.output.is_none()
            {
                self.yard_events.push(campaign::YardEvent::Start(f));
                continue;
            }
            if b.kind == Catapult {
                // In the single-player sandbox there is no opposing garrison.
                // Gold never fires at friendly buildings or consumes a stone without a target.
                b.blocked = Some(if b.stock[Material::Stone as usize] == 0 {
                    Blocker::Missing(Material::Stone)
                } else {
                    Blocker::NoTarget
                });
                continue;
            }
            if let Some(lot) = b.output.take() {
                b.work_done += 1;
                b.home = false;
                let mut w = self.workers.remove(&actor).unwrap();
                self.make_cargo(&mut w, lot.material, lot.tree, f);
                w.duty = Duty::Workplace(f, Task::Leave);
                self.walk(net, &mut w, Direction::SouthEast, true);
                self.workers.insert(actor, w);
            } else if b.started.is_some() {
                b.step += 1;
                if b.step < b.kind.steps() {
                    continue;
                }
                let product = match b.kind {
                    DonkeyBreeder => {
                        self.breed(net, f);
                        continue;
                    }
                    Armory => {
                        b.next_sword = !b.next_sword;
                        if b.next_sword {
                            Material::Shield
                        } else {
                            Material::Sword
                        }
                    }
                    Metalworks => {
                        let Some(t) = self.works.priorities.tool(rng) else {
                            // A player can disable every tool mid-batch.
                            b.step -= 1;
                            b.blocked = Some(Blocker::NoToolSelected);
                            continue;
                        };
                        self.works.production.tools += 1;
                        t
                    }
                    k => k.output().expect("fixed indoor product"),
                };
                let lot = b.batch.take().unwrap_or(Lot {
                    material: product,
                    tree: None,
                });
                b.output = Some(lot);
                b.started = None;
                b.step = 0;
                b.blocked = None;
                self.works.production.produced[product as usize] += 1;
                self.history.output(product);
                if b.kind == Sawmill {
                    self.works.stats.sawn += 1;
                    if lot.tree.is_some() {
                        self.works.stats.fresh_sawn += 1;
                    }
                }
            } else {
                self.begin_batch(net, f, rng);
                self.count_start(f);
            }
        }
    }

    fn count_start(&mut self, f: FlagId) {
        let b = self.works.buildings.get_mut(&f).unwrap();
        if b.started.is_some() {
            b.work_done += 2;
        }
    }

    fn begin_batch(&mut self, net: &mut Network, f: FlagId, rng: &mut GameplayRng) {
        let b = self.works.buildings.get_mut(&f).unwrap();
        let kind = b.kind;
        if kind == BuildingKind::Metalworks
            && self
                .works
                .priorities
                .tools
                .iter()
                .all(|&weight| weight == 0)
        {
            b.blocked = Some(Blocker::NoToolSelected);
            return;
        }
        let mut inputs = kind.inputs();
        if kind.size() == Size::Mine {
            let Some(meal) = inputs.iter().find(|&&m| b.stock[m as usize] > 0) else {
                b.blocked = Some(Blocker::NoFood);
                return;
            };
            inputs = std::slice::from_ref(meal);
        }
        // Check the whole recipe before taking any stock or deposit.
        if let Some(&m) = inputs.iter().find(|&&m| b.stock[m as usize] == 0) {
            b.blocked = Some(Blocker::Missing(m));
            return;
        }
        if kind.size() == Size::Mine || kind == BuildingKind::Well {
            if !super::fields::extract(net, b.position, kind, rng) {
                if self.depot.owner == 0 && !b.exhausted {
                    self.mailbox.exhausted(self.tick, b);
                }
                b.mark_exhausted();
                self.works.index(f);
                return;
            }
            if kind != BuildingKind::Well {
                self.works.production.extracted += 1;
            }
        }
        for &m in inputs {
            b.stock[m as usize] -= 1;
            self.works.production.used[m as usize] += 1;
        }
        if kind == BuildingKind::Sawmill {
            self.works.stats.logs_used += 1;
            b.batch = Some(Lot {
                material: Material::Board,
                tree: b.logs.pop_front().expect("log provenance"),
            });
        }
        b.started = Some(self.tick);
        b.work_since = Some(self.tick);
        b.blocked = None;
        self.works.index(f);
    }

    pub(crate) fn production_pose(&self, b: &Building) -> Option<PoseStep> {
        let age = self.tick - b.work_since?;
        self.works
            .scripts
            .indoor
            .get(&b.kind)?
            .get(age.div_ceil(2) as usize)
            .copied()
    }
    pub(crate) fn picture(&self, k: BuildingKind) -> usize {
        self.works.scripts.pictures[k as usize]
    }
    pub(crate) fn work_pose(&self, w: &Worker) -> Option<PoseStep> {
        match w.duty {
            Duty::Workplace(
                _,
                Task::Outside {
                    work,
                    pose: Some(i),
                    ..
                },
            ) => self.works.scripts.outside(work).get(i).copied(),
            Duty::Workplace(_, Task::Shipwright { pose: Some(i), .. }) => {
                self.works.scripts.shipwright.get(i).copied()
            }
            Duty::Workplace(_, Task::Chop(i)) => self.works.scripts.chop.get(i).copied(),
            Duty::Workplace(_, Task::Level { step, .. }) if w.motion.is_none() && step > 0 => {
                self.works.scripts.level.get(step - 1).copied()
            }
            _ => None,
        }
    }
}

/// A reproducible command stream, using the original MISS200 landscape.
/// No inventory, terrain or actors are injected.
pub fn schedule_timber(run: &mut crate::sim::replay::Replay<'_>) -> Result<(), &'static str> {
    use crate::sim::replay::{Command, Stamp};
    use Direction::*;
    let hq = run
        .logistics()
        .ok_or("timber requires a headquarters")?
        .depot();
    let mut at = run.network().flag(hq.flag).unwrap().position;
    let mut tick = 1;
    let mut sequence = Vec::new();
    for (direction, n, kind) in [
        (SouthWest, 2, BuildingKind::Woodcutter),
        (East, 3, BuildingKind::Sawmill),
    ] {
        sequence.push(Command::BeginLand { player: 0, at });
        for _ in 0..n {
            sequence.push(Command::Build {
                player: 0,
                edit: Edit::Step(direction),
            });
            at = run.world().neighbour(at, direction);
        }
        sequence.push(Command::Build {
            player: 0,
            edit: Edit::Finish,
        });
        sequence.push(Command::Found {
            player: 0,
            at: run.world().neighbour(at, NorthWest),
            kind,
        });
    }
    for command in sequence {
        run.schedule(
            Stamp {
                tick,
                sequence: 100,
            },
            command,
        )
        .map_err(|_| "timber requires a fresh replay")?;
        tick += 2;
    }
    Ok(())
}

impl Building {
    pub(super) fn valid_work(&self, tick: u64, w: &World) -> bool {
        let coords = |n: &Node| *n == w.wrap(*n);
        if self.productivity > 100
            || self.work_done > 100
            || self.training > 104
            || self.step > 64
            || self.builder_since > tick
            || [self.started, self.completed, self.work_since]
                .into_iter()
                .flatten()
                .any(|t| t > tick)
            || self.completed.is_some() != (self.stage == Stage::Ready)
            || self.logs.len() != usize::from(self.stock[Material::Log as usize])
            || !self
                .logs
                .iter()
                .flatten()
                .chain(self.cutting.iter())
                .chain(
                    self.batch
                        .iter()
                        .chain(self.output.iter())
                        .filter_map(|lot| lot.tree.as_ref()),
                )
                .all(coords)
        {
            return false;
        }
        let mut allowed = [0u8; 31];
        for m in [Material::Board, Material::Stone] {
            let i = m as usize;
            if self.built[i] > self.cost(m) {
                return false;
            }
            if self.stage == Stage::Construction {
                allowed[i] = self.cost(m) - self.built[i];
            }
        }
        if self.stage == Stage::Ready {
            for &m in self.kind.inputs() {
                allowed[m as usize] = self.kind.capacity(m);
            }
        }
        (0..31)
            .all(|i| u16::from(self.stock[i]) + u16::from(self.inbound[i]) <= u16::from(allowed[i]))
    }
}

impl Works {
    pub(super) fn valid_demand(&self) -> bool {
        let mut expected: [BTreeSet<FlagId>; 31] = Default::default();
        for (&f, b) in &self.buildings {
            for m in [Material::Board, Material::Stone]
                .into_iter()
                .chain(b.kind.inputs().iter().copied())
            {
                if b.wants(m) {
                    expected[m as usize].insert(f);
                }
            }
        }
        self.consumers == expected
    }
}
