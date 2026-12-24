use super::*;
use crate::{
    assets::{PoseStep, Scripts},
    sim::GameplayRng,
    world::Size,
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildingKind {
    Woodcutter,
    Sawmill,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Material {
    Log = 0,
    Board = 1,
    Stone = 2,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Job {
    Helper = 0,
    Woodcutter = 1,
    Carpenter = 4,
    Builder = 19,
    Leveler = 20,
}
impl Job {
    fn tool(self) -> Option<usize> {
        Some(match self {
            Self::Builder => 20,
            Self::Leveler => 21,
            Self::Carpenter => 18,
            Self::Woodcutter => 17,
            Self::Helper => return None,
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteError {
    NoDepot,
    WrongOwner,
    InvalidSite,
    Occupied,
    Gate(Error),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Leveling,
    Construction,
    Ready,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blocker {
    NoPath,
    NoWorker(Job),
    Missing(Material),
    NoTrees,
    BusyTree,
    FullFlag,
    NoDestination,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Task {
    Approach,
    Level { spot: u8, height: u8, step: usize },
    Builder,
    Inside,
    ToTree(Node),
    Chop(usize),
    Haul,
    Leave,
    Enter,
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Lot {
    tree: Option<Node>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Building {
    pub kind: BuildingKind,
    pub position: Node,
    pub flag: FlagId,
    pub stage: Stage,
    pub assigned: Option<WorkerId>,
    pub blocked: Option<Blocker>,
    pub stock: [u8; 3],
    pub inbound: [u8; 3],
    pub built: [u8; 3],
    pub step: u8,
    pub started: Option<u64>,
    pub completed: Option<u64>,
    pub(crate) builder_since: u64,
    pub(crate) mill_since: Option<u64>,
    logs: VecDeque<Option<Node>>,
    batch: Option<Lot>,
    output: Option<Lot>,
    pub(super) home: bool,
    pub(super) manned: bool,
    pub(super) cutting: Option<Node>,
}
impl Building {
    pub fn cost(&self, m: Material) -> u8 {
        match m {
            Material::Log => 0,
            Material::Board => 2,
            Material::Stone => {
                if self.kind == BuildingKind::Sawmill {
                    2
                } else {
                    0
                }
            }
        }
    }
    pub fn job(&self) -> Job {
        match self.stage {
            Stage::Leveling => Job::Leveler,
            Stage::Construction => Job::Builder,
            Stage::Ready => {
                if self.kind == BuildingKind::Sawmill {
                    Job::Carpenter
                } else {
                    Job::Woodcutter
                }
            }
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
        (((used - 1) * 100 + partial) / u32::from(2 + self.cost(Material::Stone))).min(100)
    }
    fn wants(&self, m: Material) -> bool {
        let i = m as usize;
        match self.stage {
            Stage::Leveling => false,
            Stage::Construction => {
                self.assigned.is_some()
                    && self.built[i] + self.stock[i] + self.inbound[i] < self.cost(m)
            }
            Stage::Ready => {
                self.kind == BuildingKind::Sawmill
                    && m == Material::Log
                    && self.stock[0] + self.inbound[0] < 6
            }
        }
    }
    pub fn pending_board(&self) -> bool {
        self.output.is_some()
    }
    pub fn staffed(&self) -> bool {
        self.manned
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Works {
    pub(super) buildings: BTreeMap<FlagId, Building>,
    pub(super) at: BTreeMap<Node, FlagId>,
    pub(crate) scripts: Arc<Scripts>,
    pub(super) stats: Economy,
    pub(super) vacant: BTreeSet<FlagId>,

    consumers: [BTreeSet<FlagId>; 3],
    pub(super) stored_trees: VecDeque<Node>,
    pub(super) claims: BTreeSet<Node>,
    pub(super) stumps: BTreeMap<u64, Vec<Node>>,
}
impl Works {
    pub(super) fn new(scripts: Arc<Scripts>) -> Self {
        Self {
            buildings: BTreeMap::new(),
            at: BTreeMap::new(),
            scripts,
            stats: Economy::default(),
            vacant: BTreeSet::new(),
            consumers: Default::default(),
            stored_trees: VecDeque::new(),
            claims: BTreeSet::new(),
            stumps: BTreeMap::new(),
        }
    }
    fn index(&mut self, flag: FlagId) {
        let b = &self.buildings[&flag];
        for m in [Material::Log, Material::Board, Material::Stone] {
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
        for material in [Material::Log, Material::Board, Material::Stone] {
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
    pub fn economy(&self) -> Economy {
        self.works.stats
    }
    /// Shared by the activity menu and the authoritative command path.
    pub(crate) fn plan_site(
        &self,
        net: &Network,
        player: u8,
        at: Node,
        kind: BuildingKind,
    ) -> Result<(Node, Node, bool), SiteError> {
        let world = net.base.world;
        let n = world.wrap(at);
        let gate = world.neighbour(n, Direction::SouthEast);
        if player != self.depot.owner || [n, gate].iter().any(|&p| world.owner(p) != Some(player)) {
            return Err(SiteError::WrongOwner);
        }
        if net.draft().is_some()
            || self.works.at.contains_key(&n)
            || n == self.depot.position
            || self
                .workers()
                .any(|w| w.node == n || w.motion.is_some_and(|s| s.from == n))
        {
            return Err(SiteError::Occupied);
        }
        let q = net.queries();
        let size = match kind {
            BuildingKind::Woodcutter => Size::Small,
            BuildingKind::Sawmill => Size::Medium,
        };
        if !q.site(n).allows(size) || world.border(gate) || q.terrain(gate).any_swim() {
            return Err(SiteError::InvalidSite);
        }
        let level = kind == BuildingKind::Sawmill && q.slope(n) != 0;
        if let Some(id) = net.flag_at(gate) {
            let j = net.flag(id).unwrap();
            if j.flag.owner != player
                || j.flag.landing
                || j.exits[Direction::NorthWest as usize].is_some()
                || self.works.buildings.contains_key(&id)
                || id == self.depot.flag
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
        let (n, gate, level) = self.plan_site(net, player, at, kind)?;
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
        net.attach(n, f);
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
                stock: [0; 3],
                inbound: [0; 3],
                built: [0; 3],
                step: 0,
                started: None,
                completed: None,
                builder_since: 0,
                mill_since: None,
                logs: VecDeque::new(),
                batch: None,
                output: None,
                home: false,
                manned: false,
                cutting: None,
            },
        );
        self.works.at.insert(n, f);
        self.works.vacant.insert(f);
        Ok(f)
    }
    pub(super) fn available(&self, m: Material) -> usize {
        let reserved = self
            .requests
            .iter()
            .filter(|id| self.wares[id].material == m)
            .count();
        usize::from(self.depot.stock.wares[m as usize]) - reserved
    }
    pub(super) fn staff_building(&mut self, net: &Network) -> bool {
        for &f in &self.works.vacant {
            let b = self.works.buildings.get_mut(&f).unwrap();
            let job = b.job();
            let stock = &mut self.depot.stock;
            if stock.workers[job as usize] == 0
                && (stock.helpers() == 0 || stock.wares[job.tool().unwrap()] == 0)
            {
                b.blocked = Some(Blocker::NoWorker(job));
                continue;
            }
            if net
                .route(self.depot.flag, f, Mode::Walk)
                .unwrap()
                .route
                .is_none()
            {
                b.blocked = Some(Blocker::NoPath);
                continue;
            }
            if stock.workers[job as usize] > 0 {
                stock.workers[job as usize] -= 1;
            } else {
                stock.workers[HELPER] -= 1;
                stock.wares[job.tool().unwrap()] -= 1;
                self.works.stats.converted += 1;
            }
            let id = self.send(net, Duty::Workplace(f, Task::Approach), None);
            self.workers.get_mut(&id).unwrap().job = job;
            let b = self.works.buildings.get_mut(&f).unwrap();
            b.assigned = Some(id);
            b.blocked = None;

            self.works.vacant.remove(&f);
            self.works.index(f);
            return true;
        }
        false
    }
    fn order(&mut self, net: &Network, f: FlagId, m: Material) -> bool {
        if self.available(m) == 0 || net.freight(self.depot.flag, f, &self.load).is_none() {
            return false;
        }
        self.reserve(m, f, true, self.tick);
        self.works.buildings.get_mut(&f).unwrap().inbound[m as usize] += 1;
        self.works.index(f);
        true
    }
    pub(super) fn order_materials(&mut self, net: &Network) {
        if !self.requests.is_empty()
            && self.requests.iter().any(|id| {
                net.freight(self.depot.flag, self.wares[id].target, &self.load)
                    .is_some()
            })
        {
            return;
        }
        for m in [Material::Board, Material::Stone] {
            if self.available(m) == 0 {
                continue;
            }
            let flags: Vec<_> = self.works.consumers[m as usize].iter().copied().collect();
            for f in flags {
                if self.order(net, f, m) {
                    return;
                }
            }
        }
    }
    pub(super) fn request_logs(&mut self, net: &Network) {
        let flags: Vec<_> = self.works.consumers[0].iter().copied().collect();
        for f in flags {
            if self.works.buildings[&f].inbound[0] == 0 {
                self.order(net, f, Material::Log);
            }
        }
    }
    pub(super) fn receive(&mut self, id: WareId, f: FlagId) {
        let ware = self.wares.remove(&id).unwrap();
        assert_eq!(ware.target, f);
        let i = ware.material as usize;
        if f == self.depot.flag {
            self.depot.stock.wares[i] += 1;
            let stats = &mut self.works.stats;
            if ware.material == Material::Log {
                stats.logs_stored += 1;
                if let Some(tree) = ware.tree {
                    self.works.stored_trees.push_back(tree)
                }
            } else {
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
            b.blocked = None;
            self.works.index(f);
        }
        self.counts.delivered += 1;
    }
    // Default Gold priorities. The priority controls are outside this milestone.
    fn destination(&mut self, net: &Network, from: FlagId, m: Material) -> Option<FlagId> {
        self.works.stats.route_checks += 1;
        net.customer(from, &self.load, |f| {
            self.works.stats.demand_checks += 1;
            if f == self.depot.flag {
                return 5;
            }
            if f == from || !self.works.consumers[m as usize].contains(&f) {
                return 0;
            }
            let b = &self.works.buildings[&f];
            if b.stage == Stage::Construction {
                return if b.home { 100 } else { 0 };
            }
            let filled = u32::from(b.stock[0] + b.inbound[0]) * 100 / 6;
            (100 - filled + 3 * 70) / 4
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
        let id = w.cargo.unwrap();
        let material = self.wares[&id].material;
        let reason = if self.full(f) {
            Some(Blocker::FullFlag)
        } else if let Some(to) = self.destination(net, f, material) {
            self.wares.get_mut(&id).unwrap().target = to;
            if let Some(b) = self.works.buildings.get_mut(&to) {
                b.inbound[material as usize] += 1;
                self.works.index(to);
            }
            assert!(self.put(net, f, id));
            w.cargo = None;
            None
        } else {
            Some(Blocker::NoDestination)
        };
        self.works.buildings.get_mut(&f).unwrap().blocked = reason;
        w.waiting = reason.map(|r| {
            if r == Blocker::FullFlag {
                Wait::FullFlag
            } else {
                Wait::Disconnected
            }
        });
        reason.is_none()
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
        self.works.vacant.insert(f);
        self.works.index(f);
        true
    }

    pub(super) fn production(&mut self, net: &Network, rng: &mut GameplayRng) {
        if self.works.buildings.is_empty() {
            return;
        }
        let ids: Vec<_> = self.works.buildings.keys().copied().collect();
        for f in ids {
            let b = self.works.buildings.get_mut(&f).unwrap();
            let Some(actor) = b.assigned else { continue };
            if b.stage == Stage::Construction {
                if b.home && self.build_step(f) {
                    self.workers.get_mut(&actor).unwrap().duty = Duty::Returning;
                }
                continue;
            }
            if b.stage != Stage::Ready {
                continue;
            }
            if b.kind == BuildingKind::Woodcutter {
                if b.started.is_some() {
                    b.step += 1;
                    if b.step >= 14 {
                        if b.home {
                            b.started = None;
                            b.step = 0;
                        } else {
                            b.step = 13;
                        }
                    }
                } else if b.home {
                    self.start_chop(net, f, actor, rng);
                }
                continue;
            }
            if !b.home {
                continue;
            }
            if let Some(lot) = b.output.take() {
                b.home = false;
                let mut w = self.workers.remove(&actor).unwrap();
                self.make_cargo(&mut w, Material::Board, lot.tree, f);
                w.duty = Duty::Workplace(f, Task::Leave);
                self.walk(net, &mut w, Direction::SouthEast, true);
                self.workers.insert(actor, w);
            } else if b.started.is_some() {
                b.step += 1;
                if b.step == 5 {
                    b.output = b.batch.take();
                    b.started = None;
                    b.step = 0;
                    self.works.stats.sawn += 1;
                    if b.output.unwrap().tree.is_some() {
                        self.works.stats.fresh_sawn += 1;
                    }
                }
            } else if let Some(tree) = b.logs.pop_front() {
                b.stock[0] -= 1;
                self.works.stats.logs_used += 1;
                b.batch = Some(Lot { tree });
                b.started = Some(self.tick);
                b.mill_since = Some(self.tick);
                b.blocked = None;
                self.works.index(f);
            } else {
                b.blocked = Some(Blocker::Missing(Material::Log))
            }
        }
    }

    pub(crate) fn mill_pose(&self, b: &Building) -> Option<PoseStep> {
        if b.kind != BuildingKind::Sawmill {
            return None;
        }
        let age = self.tick - b.mill_since?;
        self.works
            .scripts
            .mill
            .get(age.div_ceil(2) as usize)
            .copied()
    }
    pub(crate) fn work_pose(&self, w: &Worker) -> Option<PoseStep> {
        match w.duty {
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
