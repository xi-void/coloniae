//! Physical workers, local inventories and flag-to-flag transport.
mod academy;
pub use academy::ACADEMY_CAPACITY;
pub mod campaign;
mod economy;
mod fields;
mod history;
pub use history::{History, Overview, StatRow};
pub mod mail;
mod management;
mod recovery;
pub use management::{Manage, Management, Policy, StockItem};
mod scenario;
mod stores;
mod validate;
pub use economy::{BuildingKind, Job, Material, Priorities, Priority, PriorityGroup, Production};
pub use scenario::{schedule_economy, ECONOMY_MAP};
use stores::HireError;
mod forestry;
mod industry;
use industry::Works;
pub use industry::{schedule_timber, Blocker, Building, Economy, Outdoor, SiteError, Stage, Task};
mod depot;
mod pack;
mod travel;
mod wildlife;
pub use wildlife::Animal;
pub(crate) use wildlife::Wildlife;
fn slope_speed(speeds: &[[u8; 4]; 3], phase: &mut usize, rise: i16) -> u8 {
    *phase = (*phase + 1) & 3;
    speeds[if rise > 1 {
        0
    } else if rise < -1 {
        2
    } else {
        1
    }][*phase]
}
use crate::roads::{Change, Edit, Error, FlagId, Kind, Load, Mode, Network, RoadId};
use crate::world::{Direction, Node, World, WorldRules};
#[cfg(test)]
use depot::BOARD;
use depot::HELPER;
pub use depot::{Depot, GoldStart, Inventory, PlacementError, Stock};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord,
)]
pub struct WorkerId(u64);
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord,
)]
pub struct WareId(u64);

/// One tick's custody changes at a harbor door. The fleet drains these
/// after ordinary road movement, before any checkpoint may be taken.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
enum Receipt {
    Goods(WareId),
    Person(WorkerId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispatchError {
    NoDepot,
    WrongOwner,
    InvalidTarget,
    NoStock,
    Unreachable,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Location {
    /// In the depot's stock, reserved against subsequent requests.
    Reserved,
    Carried(WorkerId),
    Flag {
        flag: FlagId,
        slot: u8,
    },
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Ware {
    pub source: FlagId,
    pub material: Material,
    /// Tree coordinate follows harvested timber through sawing.
    pub tree: Option<Node>,
    pub to_building: bool,
    pub owner: u8,
    /// A cancelled order or a fresh product can temporarily have no recipient.
    /// Keep the native FlagId wire layout even in this state.
    pub target: FlagId,
    pub location: Location,
    pub delivered: Option<u64>,
    pub last_progress: u64,
    pub claimed_by: Option<WorkerId>,
    next: Option<RoadId>,
    queued: u64,
}
/// Original board-only interface. Use `wares()` for the whole economy.
pub type Board = Ware;

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Motion {
    pub from: Node,
    pub direction: Direction,
    pub remaining: u8,
    pub speed: u8,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Duty {
    Workplace(FlagId, Task),
    Recruit(RoadId),
    Serve(RoadId),
    Porter,
    Returning,
    Displaced,
    Expedition,
    Transfer(FlagId),
    EvacuatingPorter,
    /// Gold's off-road search. Zero means the initial lifetime has yet to be drawn.
    Homeless(u8),
    /// The equipped helper retains the boat until physically back indoors.
    RecoverBoat {
        rowing: bool,
    },
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wait {
    Disconnected,
    FullFlag,
    RemovedRoad,
    NoHelper,
    DoorBusy,
    NoBoat,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Worker {
    pub home: FlagId,
    pub job: Job,
    path: VecDeque<Direction>,
    entering: Option<FlagId>,
    retry_revision: Option<u64>,
    pub id: WorkerId,
    pub owner: u8,
    /// As in Gold, node is the destination during interpolation.
    pub node: Node,
    pub motion: Option<Motion>,
    pub facing: Direction,
    pub duty: Duty,
    pub cargo: Option<WareId>,
    pub pickup: Option<WareId>,
    pub waiting: Option<Wait>,
    pub last_progress: u64,
    goal: Option<FlagId>,
    walk: Option<(RoadId, FlagId)>,
}
impl Worker {
    pub(crate) fn boatman(&self, net: &Network) -> bool {
        match self.duty {
            Duty::Recruit(r) | Duty::Serve(r) => net.road(r).is_some_and(|s| s.kind == Kind::Water),
            Duty::RecoverBoat { .. } => true,
            _ => false,
        }
    }

    pub fn fat(&self) -> bool {
        self.id.0 & 3 == 3
    }
    pub fn porter(&self) -> bool {
        matches!(self.duty, Duty::Porter | Duty::EvacuatingPorter)
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Counts {
    pub recruited: u64,
    pub arrivals: u64,
    pub trained: u64,
    pub dispatched: u64,
    pub handoffs: u64,
    pub exchanges: u64,
    pub pickups: u64,
    pub delivered: u64,
    pub returned: u64,
    pub deposited: u64,
    pub blocked: u64,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Logistics {
    #[serde(skip)]
    pub(crate) mailbox: mail::Mailbox,
    #[serde(skip)]
    pub(crate) evacuation: recovery::Evacuation,
    // M012 save extension. Keep pre-M012 bincode layout intact.
    #[serde(skip)]
    pub(crate) field: campaign::FieldWork,
    #[serde(skip)]
    pub(crate) prospect: campaign::Prospect,
    #[serde(skip)]
    pub(crate) field_orders: VecDeque<(FlagId, Job)>,
    #[serde(skip)]
    pub(crate) lost: [u64; 31],
    #[serde(skip)]
    pub(crate) local_posts: campaign::Posts,
    #[serde(skip)]
    pub(crate) history: History,
    pub(crate) works: Works,
    #[serde(skip)]
    disabled: u32,
    // Shared immutable scenario input, rebound from the verified base on load.
    #[serde(skip)]
    computer_barriers: std::sync::Arc<[crate::assets::mission::ComputerBarrier]>,
    #[serde(skip)]
    contest: bool,
    // Controller identity, derived from the scenario (including the test pilot).
    #[serde(skip)]
    computer_scouts: bool,
    #[serde(skip)]
    shipyards: BTreeSet<Node>,
    // Drained by the campaign in the same tick, before any territory changes.
    #[serde(skip)]
    yard_events: Vec<campaign::YardEvent>,
    depot: Depot,
    stores: BTreeMap<FlagId, Depot>,
    #[serde(skip)]
    speeds: [[u8; 4]; 3],
    phase: usize,
    tick: u64,
    #[serde(skip)]
    pub(crate) wildlife: Wildlife,
    #[serde(skip)]
    pub(crate) donkeys: BTreeMap<RoadId, WorkerId>,
    // Scratch space during the order and transfer phases only. Soldiers
    // crossing a depot exit are represented by journeys, not WorkerIds.
    #[serde(skip)]
    departing: BTreeSet<FlagId>,
    #[serde(skip)]
    harbor_receipts: Vec<(FlagId, Receipt)>,
    staff: BTreeMap<RoadId, Option<WorkerId>>,
    needed: BTreeSet<RoadId>,
    requests: VecDeque<WareId>,
    slots: BTreeMap<FlagId, [Option<WareId>; 8]>,
    workers: BTreeMap<WorkerId, Worker>,
    wares: BTreeMap<WareId, Ware>,
    /// Derived index of cargo with no destination. Rebuilt on save restore.
    #[serde(skip)]
    unassigned: BTreeSet<WareId>,
    load: Load,
    next_worker: u64,
    next_ware: u64,
    queue_order: u64,
    counts: Counts,
    pub recruitment_wait: Option<Wait>,
    pub dispatch_wait: Option<Wait>,
}

impl Logistics {
    pub(crate) fn found<'a>(
        world: &'a mut World,
        rules: &'a WorldRules,
        node: Node,
        start: GoldStart,
    ) -> Result<(Network<'a>, Self), PlacementError> {
        let position = world.wrap(node);
        let owner = 0;
        let land = depot::occupy(world, rules, position, owner)?;
        world.prepare_walk_regions(rules);
        Ok(Self::at_headquarters(
            world, rules, position, owner, land, start,
        ))
    }

    fn at_headquarters<'a>(
        world: &'a World,
        rules: &'a WorldRules,
        position: Node,
        owner: u8,
        land: u16,
        start: GoldStart,
    ) -> (Network<'a>, Self) {
        let mut network = Network::new(world, rules);
        let flag = network.depot_entrance(world.neighbour(position, Direction::SouthEast), owner);
        let depot = Depot {
            position,
            flag,
            owner,
            stock: start.inventory,
            gate: None,
            door_open: false,
            land,
            logs: Default::default(),
        };
        let mut works = Works::new(start.scripts, start.priorities);
        works.initial_fields(world);
        (
            network,
            Self {
                mailbox: Default::default(),
                evacuation: Default::default(),
                field: Default::default(),
                field_orders: VecDeque::new(),
                prospect: Default::default(),
                lost: [0; 31],
                local_posts: Default::default(),
                history: History::default(),
                disabled: 0,
                computer_barriers: Default::default(),
                contest: false,
                computer_scouts: false,
                shipyards: Default::default(),
                yard_events: Vec::new(),
                wildlife: Wildlife::initial(owner, &works.animals),
                works,
                depot,
                stores: Default::default(),
                speeds: start.speeds,
                phase: 0,
                tick: 0,
                donkeys: BTreeMap::new(),
                departing: BTreeSet::new(),
                harbor_receipts: Vec::new(),
                staff: BTreeMap::new(),
                needed: BTreeSet::new(),
                requests: VecDeque::new(),
                slots: BTreeMap::new(),
                workers: BTreeMap::new(),
                wares: BTreeMap::new(),
                unassigned: BTreeSet::new(),
                load: Load::default(),
                next_worker: 0,
                next_ware: 0,
                queue_order: 0,
                counts: Counts::default(),
                recruitment_wait: None,
                dispatch_wait: None,
            },
        )
    }
    pub fn has_headquarters(&self) -> bool {
        !self.evacuation.hq_lost
    }
    pub fn depot(&self) -> &Depot {
        &self.depot
    }
    pub fn workers(&self) -> impl Iterator<Item = &Worker> {
        self.workers.values()
    }
    pub fn boards(&self) -> impl Iterator<Item = (WareId, &Ware)> {
        self.wares().filter(|(_, w)| w.material == Material::Board)
    }
    pub fn wares(&self) -> impl Iterator<Item = (WareId, &Ware)> {
        self.wares.iter().map(|(&id, b)| (id, b))
    }
    pub fn board(&self, id: WareId) -> Option<&Ware> {
        self.ware(id).filter(|w| w.material == Material::Board)
    }
    pub fn ware(&self, id: WareId) -> Option<&Ware> {
        self.wares.get(&id)
    }
    pub fn slots(&self, flag: FlagId) -> [Option<WareId>; 8] {
        self.slots.get(&flag).copied().unwrap_or([None; 8])
    }
    pub fn counts(&self) -> Counts {
        self.counts
    }
    pub fn unstaffed(&self) -> usize {
        self.needed.len()
    }
    pub fn load(&self) -> &Load {
        &self.load
    }
    pub fn tick(&self) -> u64 {
        self.tick
    }
    pub fn stalled(&self, age: u64) -> impl Iterator<Item = WareId> + '_ {
        self.wares()
            .filter(move |(_, b)| {
                b.delivered.is_none() && self.tick.saturating_sub(b.last_progress) >= age
            })
            .map(|p| p.0)
    }

    pub(crate) fn request(
        &mut self,
        net: &Network,
        player: u8,
        destination: Node,
        tick: u64,
    ) -> Result<WareId, DispatchError> {
        let target = net
            .flag_at(destination)
            .filter(|&f| f != self.depot.flag)
            .ok_or(DispatchError::InvalidTarget)?;
        if player != self.depot.owner || net.flag(target).unwrap().flag.owner != player {
            return Err(DispatchError::WrongOwner);
        }
        if self.available(Material::Board) == 0 {
            return Err(DispatchError::NoStock);
        }
        if net.freight(self.depot.flag, target, &self.load).is_none() {
            return Err(DispatchError::Unreachable);
        }
        Ok(self.reserve(Material::Board, target, false, tick))
    }
    fn reserve(
        &mut self,
        material: Material,
        target: FlagId,
        to_building: bool,
        tick: u64,
    ) -> WareId {
        let id = WareId(self.next_ware);
        self.next_ware += 1;
        self.reserve_at(id, self.depot.flag, material, target, to_building, tick);
        id
    }

    fn reserve_at(
        &mut self,
        id: WareId,
        source: FlagId,
        material: Material,
        target: FlagId,
        to_building: bool,
        tick: u64,
    ) {
        debug_assert!(!self.wares.contains_key(&id));
        #[cfg(test)]
        campaign::evaluation::record(self.depot.owner, |s| {
            s.sent.insert(id, tick);
        });
        self.wares.insert(
            id,
            Ware {
                source,
                material,
                tree: None,
                to_building,
                owner: self.depot.owner,
                target,
                location: Location::Reserved,
                delivered: None,
                last_progress: tick,
                claimed_by: None,
                next: None,
                queued: 0,
            },
        );
        #[cfg(test)]
        campaign::evaluation::military::transfer(self, id, "reserve");
        self.requests.push_back(id);
    }

    fn note_receipt(&mut self, f: FlagId, receipt: Receipt) {
        if self.contest
            && self.depot.owner == 0
            && self
                .building(f)
                .is_some_and(|b| b.kind == BuildingKind::Harbor)
        {
            self.harbor_receipts.push((f, receipt));
        }
    }

    pub(crate) fn protects(&self, id: FlagId) -> bool {
        (self.has_headquarters() && id == self.depot.flag)
            || self.building(id).is_some()
            || self.slots.contains_key(&id)
            || self.wares.values().any(|b| b.target == id)
    }

    pub(crate) fn edit(
        &mut self,
        net: &mut Network,
        player: u8,
        edit: Edit,
    ) -> Result<Change, Error> {
        #[cfg(test)]
        let _timing = crate::profile::time("edit");
        if let Edit::RemoveFlag(id) = edit {
            if self.protects(id) {
                return Err(Error::ProtectedFlag);
            }
        }
        // Only a removal or an interior split can retire an assignment.
        // Capture those IDs before the change destroys the old incidence.
        let mut affected = [None; 6];
        if let Edit::RemoveFlag(f) = edit {
            if let Some(j) = net.flag(f) {
                affected = j.exits;
            }
            affected.sort_unstable();
        } else {
            affected[0] = match edit {
                Edit::RemoveRoad(r) => Some(r),
                Edit::Place(n) => net.road_at(n),
                Edit::Step(d) => net.draft().and_then(|b| net.road_at(b.tip().adjacent(d))),
                Edit::Finish => net.draft().and_then(|b| net.road_at(b.tip())),
                _ => None,
            };
        }
        // Preserve only the short return legs that can disappear in this edit.
        let waterways = affected.map(|id| {
            let road = net.road(id?)?;
            (road.kind == Kind::Water).then(|| road.clone())
        });
        let rev = net.revision();
        let change = net.apply(player, edit)?;
        if net.revision() == rev {
            return Ok(change);
        }
        // Any shortcut can change an outstanding next hop. Never invalidate
        // physical cargo. Drop obsolete reservations and wake waiting jobs.
        for (r, water) in affected.into_iter().zip(waterways) {
            let Some(r) = r else { continue };
            if net.road(r).is_some() {
                continue;
            }
            if let Some(id) = self.donkeys.remove(&r) {
                self.retire_carrier(net, id, None);
            }
            self.needed.remove(&r);
            self.load.retire(r);
            if let Some(Some(id)) = self.staff.remove(&r) {
                self.retire_carrier(net, id, water.as_ref());
            }
        }
        if matches!(edit, Edit::RemoveFlag(_) | Edit::RemoveRoad(_)) {
            self.interrupt_journeys(net);
            if let Edit::RemoveFlag(flag) = edit {
                self.field_orders.retain(|&(f, _)| f != flag);
            }
        }
        if let Change::Placed(id) | Change::Built { to: id, .. } = change {
            for road in net.flag(id).unwrap().exits.into_iter().flatten() {
                if let std::collections::btree_map::Entry::Vacant(slot) = self.staff.entry(road) {
                    slot.insert(None);
                    self.needed.insert(road);
                }
            }
        }
        self.reroute(net, change == Change::Removed);
        Ok(change)
    }

    #[cfg(test)]
    fn advance(
        &mut self,
        net: &mut Network,
        tick: u64,
        frame: u16,
        rng: &mut crate::sim::GameplayRng,
    ) {
        self.advance_home(net, tick, frame, rng, None)
    }

    pub(crate) fn advance_home(
        &mut self,
        net: &mut Network,
        tick: u64,
        frame: u16,
        rng: &mut crate::sim::GameplayRng,
        posts: Option<&campaign::Posts>,
    ) {
        // TRANS resets the shared search after the figure pass on frames
        // divisible by 24. Reopen it before the following pass, including wrap.
        if frame % 24 == 1 {
            self.evacuation.searched = false;
        }
        let deaths = self.advance_economy(net, tick, frame, rng, posts);
        for at in deaths {
            self.leave_bones(net, at);
        }
    }

    // Opponents share the primary terrain's fading objects.
    fn advance_economy(
        &mut self,
        net: &mut Network,
        tick: u64,
        frame: u16,
        rng: &mut crate::sim::GameplayRng,
        posts: Option<&campaign::Posts>,
    ) -> Vec<Node> {
        self.tick = tick;
        let mut deaths = Vec::new();
        // Process by persistent figure ID. Spawns from this tick's later
        // order phase first move on the following tick.
        #[cfg(test)]
        let worker_time = crate::profile::time("workers");
        let mut active = std::mem::take(&mut self.workers);
        let mut deployed = false;
        active.retain(|_, w| {
            // Land assignments wake on topology edits. A displaced worker
            // also rechecks when a new depot opens or an obstruction clears.
            let retry_overland = frame.is_multiple_of(240)
                && matches!(
                    w.duty,
                    Duty::Returning | Duty::EvacuatingPorter | Duty::RecoverBoat { .. }
                );
            if w.retry_revision == Some(net.revision())
                && !retry_overland
                && (w.waiting != Some(Wait::FullFlag) || self.full(w.home))
            {
                return true;
            }
            w.retry_revision = None;
            let was_recruit = matches!(w.duty, Duty::Recruit(_));
            let keep = self.advance_worker(net, w, rng);
            deployed |= was_recruit && matches!(w.duty, Duty::Serve(_)) && w.boatman(net);
            if !keep && w.duty == Duty::Homeless(1) {
                deaths.push(w.node);
            }
            if keep
                && w.waiting == Some(Wait::Disconnected)
                && w.duty == Duty::Returning
                && w.cargo.is_none()
                && w.motion.is_none()
            {
                self.release(w);
                w.walk = None;
                w.path.clear();
                w.duty = Duty::Homeless(0);
            }
            if w.waiting == Some(Wait::Disconnected)
                && matches!(
                    w.duty,
                    Duty::Returning
                        | Duty::EvacuatingPorter
                        | Duty::RecoverBoat { .. }
                        | Duty::Recruit(_)
                        | Duty::Workplace(_, Task::Approach)
                )
            {
                w.retry_revision = Some(net.revision());
            }
            keep
        });
        self.workers = active;
        if deployed {
            // Rerouting can release a pickup held by another worker. Wait
            // until the complete actor map is back, before issuing orders.
            self.works.wake.network_changed();
            self.reroute(net, false);
        }
        #[cfg(test)]
        drop(worker_time);
        self.roam(net, rng);
        if frame.is_multiple_of(240) {
            self.request_nonindustrial(net);
        }
        let transfers = (frame + 2).is_multiple_of(4);
        if transfers || frame.is_multiple_of(16) {
            self.departing = posts
                .unwrap_or(&self.local_posts)
                .departing(net.base.world, self);
        }
        if frame.is_multiple_of(16) {
            self.orders(net);
        } else if frame.is_multiple_of(2) {
            self.balance_inputs(net);
        }
        if (frame + 2).is_multiple_of(48) {
            self.production(net, rng, (frame + 2).is_multiple_of(960));
        }
        // Auslagern is gate-limited. Recheck active depots every half
        // second, after the usual recruitment and freight order phase.
        if transfers {
            self.process_transfers(net, (frame + 2).is_multiple_of(48));
        }
        self.departing.clear();
        if (frame + 1).is_multiple_of(400) {
            self.works.sample_productivity();
        }
        if (frame + 4).is_multiple_of(32) {
            self.promote();
            self.train_academies(net);
        }
        // TRANS::Tick retries unassigned freight after garrison processing.
        if (frame + 3).is_multiple_of(80) {
            self.redispatch(net);
        }
        self.grow_fields(net);
        self.decay(net);
        if (frame + 1).is_multiple_of(240) {
            self.replenish_stores();
        }
        if self.depot.owner == 0 && (frame + 7).is_multiple_of(8) {
            self.repopulate(net, rng);
        }
        deaths
    }

    fn exit_busy(&self, f: FlagId) -> bool {
        self.store(f).gate.is_some() || self.departing.contains(&f)
    }

    fn send_from(
        &mut self,
        net: &Network,
        source: FlagId,
        duty: Duty,
        cargo: Option<WareId>,
    ) -> WorkerId {
        debug_assert!(!self.exit_busy(source));
        let from = self.store(source).position;
        let id = self.depart(net, source, source, from, duty, cargo);
        let depot = self.store_mut(source);
        depot.gate = Some(id);
        depot.door_open = true;
        id
    }
    fn depart(
        &mut self,
        net: &Network,
        home: FlagId,
        exit: FlagId,
        from: Node,
        duty: Duty,
        cargo: Option<WareId>,
    ) -> WorkerId {
        let node = net.flag(exit).unwrap().position;
        let facing = Direction::SouthEast;
        let actor = self.new_worker(home, node, Job::Helper, facing, duty);
        actor.motion = Some(Motion {
            from,
            direction: facing,
            remaining: 242,
            speed: 14,
        });
        actor.cargo = cargo;
        actor.id
    }

    fn new_worker(
        &mut self,
        home: FlagId,
        node: Node,
        job: Job,
        facing: Direction,
        duty: Duty,
    ) -> &mut Worker {
        let id = WorkerId(self.next_worker);
        self.next_worker += 1;
        self.place_worker(id, home, node, job, facing, duty)
    }

    fn place_worker(
        &mut self,
        id: WorkerId,
        home: FlagId,
        node: Node,
        job: Job,
        facing: Direction,
        duty: Duty,
    ) -> &mut Worker {
        debug_assert!(!self.workers.contains_key(&id));
        self.workers.entry(id).or_insert(Worker {
            home,
            job,
            entering: None,
            retry_revision: None,
            path: VecDeque::new(),
            id,
            node,
            owner: self.depot.owner,
            motion: None,
            facing,
            duty,
            cargo: None,
            pickup: None,
            waiting: None,
            last_progress: self.tick,
            goal: None,
            walk: None,
        })
    }

    fn staff_roads(&mut self, net: &Network) {
        if self.needed.is_empty() {
            return;
        }
        if self.depots().all(|d| self.exit_busy(d.flag)) {
            self.recruitment_wait = Some(Wait::DoorBusy);
            return;
        }
        // A displaced helper gets first refusal if its road was rebuilt.
        let returning: BTreeSet<_> = self
            .workers
            .values()
            .filter(|w| w.duty == Duty::Displaced && w.job == Job::Helper)
            .filter_map(|w| net.road_at(w.node))
            .collect();
        let mut available = self.depots().filter(|d| !self.exit_busy(d.flag)).count();
        let mut staffed = Vec::new();
        let needed = std::mem::take(&mut self.needed);
        for &road in &needed {
            if returning.contains(&road) && net.road(road).unwrap().kind == Kind::Land {
                continue;
            }
            let segment = net.road(road).unwrap();
            let boat = segment.kind == Kind::Water;
            let order = if boat {
                self.boat_supplier(net, segment)
            } else {
                self.hiring(net, segment.from, Job::Helper)
                    .map(|f| (f, None))
            };
            let (source, shore) = match order {
                Ok(pair) => pair,
                Err(HireError::Unavailable) if boat => {
                    self.recruitment_wait.get_or_insert(
                        if self.depots().any(|d| d.stock.helpers() > 0) {
                            Wait::NoBoat
                        } else {
                            Wait::NoHelper
                        },
                    );
                    continue;
                }
                Err(HireError::Unavailable) => {
                    self.recruitment_wait = Some(Wait::NoHelper);
                    break;
                }
                Err(why) => {
                    self.recruitment_wait
                        .get_or_insert(if matches!(why, HireError::DoorBusy) {
                            Wait::DoorBusy
                        } else {
                            Wait::Disconnected
                        });
                    continue;
                }
            };
            self.store_mut(source).stock.workers[HELPER] -= 1;
            if boat {
                self.store_mut(source).stock.wares[Material::Boat as usize] -= 1;
                self.works.production.equipped[Material::Boat as usize] += 1;
            }
            let id = self.send_from(net, source, Duty::Recruit(road), None);
            self.workers.get_mut(&id).unwrap().goal = shore;
            self.staff.insert(road, Some(id));
            self.counts.recruited += 1;
            staffed.push(road);
            available -= 1;
            if available == 0 {
                break;
            }
        }
        self.needed = needed;
        for r in staffed {
            self.needed.remove(&r);
        }
    }

    fn orders(&mut self, net: &Network) {
        self.recruitment_wait = None;
        self.dispatch_wait = None;
        // A normal launch spans the next 16-frame pulse. Give each
        // class two consecutive chances at first use. Roads also carry
        // the freight, so give them a second turn. The seven turns avoid
        // locking to the 48-tick pattern of alternating porters and troops.
        // Fall through at every unused gate in the usual priority order.
        #[derive(Clone, Copy, PartialEq)]
        enum Service {
            Roads,
            Pack,
            Field,
            Workplace,
            Returns,
            Freight,
        }
        use Service::*;
        let turns = [Roads, Workplace, Freight, Roads, Pack, Field, Returns];
        let first = turns[((self.tick / 32) % turns.len() as u64) as usize];
        let normal = [Roads, Pack, Field, Workplace, Returns, Freight];
        for service in std::iter::once(first).chain(normal.into_iter().filter(|&s| s != first)) {
            match service {
                Roads => self.staff_roads(net),
                Pack => self.staff_upgrades(net),
                Field => self.dispatch_field_orders(net),
                Workplace => {
                    while self.depots().any(|d| !self.exit_busy(d.flag)) {
                        if !self.staff_building(net) {
                            break;
                        }
                    }
                }
                Returns => self.collect_returns(net),
                Freight => self.send_freight(net),
            }
        }
    }

    fn send_freight(&mut self, net: &Network) {
        #[cfg(test)]
        let _timing = crate::profile::time("send_freight");
        self.order_materials(net);
        self.balance_inputs(net);
        if self.requests.is_empty() {
            return;
        }
        if self.depots().all(|d| self.exit_busy(d.flag)) {
            self.dispatch_wait = Some(Wait::DoorBusy);
            return;
        }
        // Drain one pass over the existing FIFO. A launch takes only its
        // own gate. Keep the order of every deferred load, including those
        // behind a busy exit or a temporarily unreachable destination.
        let mut wait = Wait::Disconnected;
        let mut launched = false;
        for _ in 0..self.requests.len() {
            let id = self.requests.pop_front().unwrap();
            let ware = &self.wares[&id];
            if self.exit_busy(ware.source) {
                wait = Wait::DoorBusy;
            } else if self.full(ware.source) {
                wait = Wait::FullFlag;
            } else if net.freight(ware.source, ware.target, &self.load).is_some() {
                self.launch_freight(net, id);
                launched = true;
                continue;
            }
            self.requests.push_back(id);
        }
        if !launched {
            self.dispatch_wait = Some(wait);
        }
    }

    fn launch_freight(&mut self, net: &Network, id: WareId) {
        let source = self.wares[&id].source;
        let material = self.wares[&id].material;
        let porter = self.send_from(net, source, Duty::Porter, Some(id));
        self.freight_departed(source);
        self.store_mut(source).stock.wares[material as usize] -= 1;
        let tree = if material == Material::Log {
            self.store_mut(source).logs.pop_front().flatten()
        } else {
            None
        };
        let board = self.wares.get_mut(&id).unwrap();
        board.tree = tree;
        board.location = Location::Carried(porter);
        board.last_progress = self.tick;
        #[cfg(test)]
        campaign::evaluation::shipment(self, id, true);
        self.counts.dispatched += 1;
        self.wake_store(source);
    }

    fn full(&self, f: FlagId) -> bool {
        self.slots
            .get(&f)
            .is_some_and(|s| s.iter().all(Option::is_some))
    }
    fn put(&mut self, net: &Network, flag: FlagId, id: WareId) -> bool {
        let slots = self.slots.entry(flag).or_default();
        let Some(slot) = slots.iter().position(Option::is_none) else {
            return false;
        };
        slots[slot] = Some(id);
        self.load
            .waiting(flag, slots.iter().flatten().count() as u8)
            .unwrap();
        let board = self.wares.get_mut(&id).unwrap();
        board.location = Location::Flag {
            flag,
            slot: slot as u8,
        };
        board.last_progress = self.tick;
        board.queued = self.queue_order;
        self.queue_order += 1;
        board.claimed_by = None;
        if board.target == flag && !board.to_building {
            board.next = None;
            board.delivered = Some(self.tick);
            self.counts.delivered += 1;
        } else {
            self.route_at_flag(net, flag, id);
            if flag != self.depot.flag {
                self.counts.handoffs += 1;
            }
        }
        true
    }

    fn remove_slot(&mut self, id: WareId) {
        let Location::Flag { flag, slot } = self.wares[&id].location else {
            unreachable!()
        };
        let slots = self.slots.get_mut(&flag).unwrap();
        assert_eq!(slots[slot as usize].take(), Some(id));
        let count = slots.iter().flatten().count() as u8;
        self.load.waiting(flag, count).unwrap();
        if count >= 4 {
            self.works.wake.cheaper_route();
        }
        if count == 0 {
            self.slots.remove(&flag);
        } else if count == 7 && self.controls_store(flag) {
            self.wake_store(flag);
        }
    }

    fn take(&mut self, w: &mut Worker, id: WareId) {
        self.remove_slot(id);
        let b = self.wares.get_mut(&id).unwrap();
        assert_eq!(b.claimed_by, Some(w.id));
        b.location = Location::Carried(w.id);
        b.claimed_by = None;
        b.next = None;
        b.last_progress = self.tick;
        w.pickup = None;
        w.cargo = Some(id);
        self.counts.pickups += 1;
    }
}

/// M004 scripted input. No direct construction or worker/ware injection.
/// This path is checked on MISS200 (normal unlimited stock).
pub fn schedule_delivery(run: &mut crate::sim::replay::Replay<'_>) -> Result<Node, &'static str> {
    use crate::sim::replay::{Command, Stamp};
    let hq = run.logistics().ok_or("requires an HQ")?.depot();
    let mut at = run.network().flag(hq.flag).unwrap().position;
    let step = Direction::SouthEast;
    let player = hq.owner;
    let mut commands = Vec::new();
    for tick in [1, 9] {
        commands.push((tick, Command::BeginLand { player, at }));
        for delta in [2, 4] {
            commands.push((
                tick + delta,
                Command::Build {
                    player,
                    edit: Edit::Step(step),
                },
            ));
            at = run.world().neighbour(at, step);
        }
        commands.push((
            tick + 6,
            Command::Build {
                player,
                edit: Edit::Finish,
            },
        ));
    }
    commands.push((96, Command::DispatchBoard { player, to: at }));
    for (tick, command) in commands {
        run.schedule(
            Stamp {
                tick,
                sequence: 100,
            },
            command,
        )
        .map_err(|_| "delivery requires a fresh replay")?;
    }
    Ok(at)
}

#[cfg(test)]
mod tests;
