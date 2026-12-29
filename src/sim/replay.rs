//! Tick-ordered replay and in-memory comparison. The save module owns the disk format.
use super::Simulation;
pub mod save;
use crate::logistics::campaign::{Campaign, Order};
use crate::logistics::{BuildingKind, Job, Manage, SiteError};
use crate::logistics::{DispatchError, GoldStart, Logistics, PlacementError, WareId};
use crate::roads::{Change, Edit, Error as RoadError, FlagId, Mode, Network, Topology};
use crate::world::{Direction, Layer, Node, Queries, Road, Site, World, WorldRules};
use std::collections::{btree_map::Entry, BTreeMap};

#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug,
)]
pub struct Stamp {
    pub tick: u64,
    pub sequence: u32,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Command {
    ResetPriorities {
        player: u8,
        group: crate::logistics::PriorityGroup,
    },
    Adjust {
        player: u8,
        which: crate::logistics::Priority,
        up: bool,
    },
    Found {
        player: u8,
        at: Node,
        kind: BuildingKind,
    },
    BeginLand {
        player: u8,
        at: Node,
    },
    DispatchBoard {
        player: u8,
        to: Node,
    },
    Build {
        player: u8,
        edit: Edit,
    },
    Route {
        from: FlagId,
        to: FlagId,
        mode: Mode,
    },
    Site(Node),
    RoadStep {
        from: Node,
        direction: Direction,
        road: Road,
        player: u8,
    },
    /// Instrumentation for seeded fixture runs only. Never sent by the viewer.
    DrawForTest,
    Campaign(Order),
    /// Distant terrain click. Append so existing save command tags stay stable.
    RoadTo {
        player: u8,
        at: Node,
    },
    Manage(Manage),
    Demolish {
        at: Node,
        entrance: FlagId,
        remove_flag: bool,
    },
    Maritime(Box<crate::logistics::campaign::MaritimeOrder>),
    Academy {
        entrance: FlagId,
        places: u8,
    },
}

impl Command {
    pub(super) fn interaction(&self) -> bool {
        matches!(
            self,
            Self::Maritime(_)
                | Self::Academy { .. }
                | Self::Manage(_)
                | Self::Demolish { .. }
                | Self::Campaign(
                    Order::Scout(_)
                        | Order::Sortie(..)
                        | Order::Explore(..)
                        | Order::Land(_)
                        | Order::Recall(_)
                        | Order::Trade(_)
                )
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    PrioritiesReset(bool),
    Adjusted(Option<u8>),
    Found(Result<FlagId, SiteError>),
    Dispatch(Result<WareId, DispatchError>),
    Build(Result<Change, RoadError>),
    Route(Result<Option<Hop>, RoadError>),
    Site(Site),
    RoadStep(bool),
    Draw(u16),
    Campaign(Result<(), &'static str>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hop {
    pub next: Option<FlagId>,
    pub cost: u32,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Applied {
    pub stamp: Stamp,
    pub command: Command,
    pub outcome: Outcome,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScheduleError {
    NotFuture(Stamp),
    Duplicate(Stamp),
}

pub struct Replay<'a> {
    campaign: Option<Box<Campaign>>,
    logistics: Option<Logistics>,
    network: Network<'a>,
    sim: Simulation,
    pending: BTreeMap<Stamp, Command>,
}

impl<'a> Replay<'a> {
    pub fn new(queries: Queries<'a>, seed: u32) -> Self {
        Self {
            campaign: None,
            logistics: None,
            network: Network::from_queries(queries),
            sim: Simulation::with_seed(seed),
            pending: BTreeMap::new(),
        }
    }

    #[cfg(test)]
    pub(crate) fn prepared(network: Network<'a>, logistics: Logistics, seed: u32) -> Self {
        Self {
            network,
            campaign: None,
            logistics: Some(logistics),
            sim: Simulation::with_seed(seed),
            pending: BTreeMap::new(),
        }
    }

    #[cfg(test)]
    pub(crate) fn with_test_campaign(mut self, campaign: Campaign) -> Self {
        self.campaign = Some(Box::new(campaign));
        self
    }

    /// Initial setting only. Existing snapshots supply their own reserve targets.
    pub fn initialize_reserve(&mut self) {
        if let Some(l) = &mut self.logistics {
            l.initialize_reserve();
        }
    }

    pub fn can_demolish(&self, n: Node) -> bool {
        self.logistics()
            .is_some_and(|l| l.can_demolish(&self.network, 0, n))
            && self.campaign().is_none_or(|c| c.can_demolish(n))
    }

    fn demolish(
        &mut self,
        at: Node,
        entrance: FlagId,
        remove_flag: bool,
    ) -> Result<(), &'static str> {
        if !self.can_demolish(at) {
            return Err("Abbruch nicht möglich");
        }
        let l = self.logistics.as_mut().unwrap();
        if l.building_at(at).is_none_or(|b| b.flag != entrance)
            || !l.demolish(&mut self.network, 0, at)
        {
            return Err("Gebäude nicht mehr vorhanden");
        }
        if let Some(c) = self.campaign.as_mut() {
            c.removed(&mut self.network, l, at, entrance);
        }
        if remove_flag {
            l.edit(&mut self.network, 0, Edit::RemoveFlag(entrance))
                .map_err(|_| "Gebäude abgerissen, Flagge bleibt")?;
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn settlement_turn<T>(
        &mut self,
        turn: impl FnOnce(&mut Network, &mut Logistics) -> T,
    ) -> T {
        turn(&mut self.network, self.logistics.as_mut().unwrap())
    }

    #[cfg(test)]
    pub(crate) fn automate_home(
        &mut self,
        turn: impl FnOnce(&mut Campaign, &mut Network, &mut Logistics, &mut super::GameplayRng),
    ) {
        turn(
            self.campaign.as_deref_mut().unwrap(),
            &mut self.network,
            self.logistics.as_mut().unwrap(),
            &mut self.sim.gameplay,
        );
    }

    pub fn campaign(&self) -> Option<&Campaign> {
        self.campaign.as_deref()
    }
    pub fn mission(
        world: &'a mut World,
        rules: &'a WorldRules,
        spec: crate::assets::Mission,
        stock: GoldStart,
        seed: u32,
    ) -> Result<Self, String> {
        let records = world.animals.len();
        let (network, mut logistics, session) = Campaign::start(world, rules, spec, stock)?;
        let mut sim = Simulation::with_seed(seed);
        logistics.roll_map_rabbits(network.base.world, records, &mut sim.gameplay);
        Ok(Self {
            campaign: Some(Box::new(session)),
            logistics: Some(logistics),
            network,
            sim,
            pending: BTreeMap::new(),
        })
    }
    pub fn network(&self) -> &Network<'a> {
        &self.network
    }

    pub fn with_hq(
        world: &'a mut World,
        rules: &'a WorldRules,
        node: Node,
        start: GoldStart,
        seed: u32,
    ) -> Result<Self, PlacementError> {
        let (network, mut depot) = Logistics::found(world, rules, node, start)?;
        let mut sim = Simulation::with_seed(seed);
        depot.roll_map_rabbits(
            network.base.world,
            network.base.world.animals.len(),
            &mut sim.gameplay,
        );
        Ok(Self {
            network,
            campaign: None,
            logistics: Some(depot),
            sim,
            pending: BTreeMap::new(),
        })
    }

    pub fn world(&self) -> &'a World {
        self.network.base.world
    }
    pub fn logistics(&self) -> Option<&Logistics> {
        self.logistics.as_ref()
    }

    fn build(&mut self, player: u8, edit: Edit) -> Result<Change, RoadError> {
        match self.logistics.as_mut() {
            Some(system) => system.edit(&mut self.network, player, edit),
            None => self.network.apply(player, edit),
        }
    }

    fn road_to(&mut self, player: u8, at: Node) -> Result<Change, RoadError> {
        let mut rng = self.sim.gameplay;
        let path = self.network.construction_path(player, at, &mut rng)?;
        // No interleaved commands or actor updates. Each prefix is a private
        // extension. Only the final step can split, link and notify logistics.
        let mut result = Change::Preview(at);
        for (i, d) in path.into_iter().enumerate() {
            match self.build(player, Edit::Step(d)) {
                Ok(change) => result = change,
                Err(error) => {
                    for _ in 0..i {
                        self.build(player, Edit::Undo).expect("private road prefix");
                    }
                    return Err(error);
                }
            }
        }
        self.sim.gameplay = rng;
        Ok(result)
    }

    pub fn simulation(&self) -> &Simulation {
        &self.sim
    }

    pub fn scheduled(&self, stamp: Stamp) -> bool {
        self.pending.contains_key(&stamp)
    }

    /// The caller assigns sequence numbers. They may restart each tick.
    /// Reject conflicting input without replacing an earlier command.
    pub fn schedule(&mut self, stamp: Stamp, command: Command) -> Result<(), ScheduleError> {
        if stamp.tick <= self.sim.ticks() {
            return Err(ScheduleError::NotFuture(stamp));
        }
        match self.pending.entry(stamp) {
            Entry::Occupied(_) => Err(ScheduleError::Duplicate(stamp)),
            Entry::Vacant(slot) => {
                slot.insert(command);
                Ok(())
            }
        }
    }

    /// The caller owns the trace so long runs need not retain the entire history.
    pub fn step(&mut self) -> Vec<Applied> {
        self.sim.step();
        let mut applied = Vec::new();
        let mut previous_occupation = None;
        while self
            .pending
            .first_key_value()
            .is_some_and(|(key, _)| key.tick == self.sim.ticks())
        {
            let (stamp, command) = self.pending.pop_first().unwrap();
            let outcome = match command {
                Command::ResetPriorities { player, group } => Outcome::PrioritiesReset(
                    self.logistics
                        .as_mut()
                        .is_some_and(|l| l.reset_priorities(player, group)),
                ),
                Command::Adjust { player, which, up } => Outcome::Adjusted(
                    self.logistics
                        .as_mut()
                        .and_then(|l| l.adjust(player, which, up)),
                ),
                Command::Found { player, at, kind } => Outcome::Found(
                    self.logistics
                        .as_mut()
                        .ok_or(SiteError::NoDepot)
                        .and_then(|l| l.found_site(&mut self.network, player, at, kind)),
                ),
                Command::Build { player, edit } => Outcome::Build(self.build(player, edit)),
                Command::RoadTo { player, at } => Outcome::Build(self.road_to(player, at)),
                Command::BeginLand { player, at } => Outcome::Build(
                    self.network
                        .flag_at(at)
                        .ok_or(RoadError::MissingFlag)
                        .and_then(|id| {
                            self.build(player, Edit::Begin(id, crate::roads::Kind::Land))
                        }),
                ),
                Command::DispatchBoard { player, to } => Outcome::Dispatch(
                    self.logistics
                        .as_mut()
                        .ok_or(DispatchError::NoDepot)
                        .and_then(|l| l.request(&self.network, player, to, stamp.tick)),
                ),
                Command::Route { from, to, mode } => {
                    let result = if let Some(l) = self.logistics() {
                        self.network
                            .search(from, to, mode, crate::roads::FIND_LIMIT, l.load())
                    } else {
                        self.network.route(from, to, mode)
                    };
                    Outcome::Route(result.map(|s| {
                        s.route.map(|path| Hop {
                            next: path.flags.get(1).copied(),
                            cost: path.cost,
                        })
                    }))
                }
                Command::Site(node) => Outcome::Site(self.network.queries().site(node)),
                Command::RoadStep {
                    from,
                    direction,
                    road,
                    player,
                } => Outcome::RoadStep(
                    self.network
                        .queries()
                        .road_step(from, direction, road, player),
                ),
                Command::Academy { entrance, places } => Outcome::Campaign(
                    self.logistics
                        .as_mut()
                        .filter(|_| self.campaign.as_ref().is_none_or(|c| !c.halted()))
                        .is_some_and(|l| l.set_academy_target(&self.network, 0, entrance, places))
                        .then_some(())
                        .ok_or("Auftrag nicht möglich"),
                ),
                Command::Manage(order) => Outcome::Campaign(
                    self.logistics
                        .as_mut()
                        .filter(|_| self.campaign.as_ref().is_none_or(|c| !c.halted()))
                        .is_some_and(|l| {
                            if matches!(order, Manage::Military(4..=6, _) | Manage::ResetMilitary) {
                                previous_occupation
                                    .get_or_insert_with(|| l.management().occupation_settings());
                            }
                            order.flag().is_none_or(|f| {
                                self.network.flag(f).is_some_and(|j| {
                                    self.network.queries().owner(j.position) == Some(0)
                                })
                            }) && l.manage(0, order)
                        })
                        .then_some(())
                        .ok_or("Auftrag nicht möglich"),
                ),
                Command::Demolish {
                    at,
                    entrance,
                    remove_flag,
                } => Outcome::Campaign(self.demolish(at, entrance, remove_flag)),
                Command::Maritime(ref order) => {
                    Outcome::Campaign(match (&mut self.campaign, &mut self.logistics) {
                        (Some(session), Some(l)) => {
                            session.maritime_command(&self.network, l, order)
                        }
                        _ => Err("No campaign"),
                    })
                }
                Command::Campaign(order) => {
                    Outcome::Campaign(match (&mut self.campaign, &mut self.logistics) {
                        (Some(session), Some(l)) => session.command(order, &mut self.network, l),
                        (None, Some(l)) => match order {
                            Order::Survey(n) => l.expedition(&self.network, n, Job::Geologist),
                            Order::Scout(n) => l.expedition(&self.network, n, Job::Scout),
                            _ => Err("No campaign"),
                        },
                        _ => Err("No campaign"),
                    })
                }
                Command::DrawForTest => Outcome::Draw(self.sim.gameplay.draw()),
            };
            if matches!(outcome, Outcome::Campaign(Ok(())))
                && matches!(
                    command,
                    Command::Manage(
                        Manage::Storage(..) | Manage::StoragePage(..) | Manage::SetStoragePage(..)
                    )
                )
            {
                if let (Some(c), Some(l)) = (&mut self.campaign, &mut self.logistics) {
                    c.trade_policy_changed(l);
                }
            }
            applied.push(Applied {
                stamp,
                command,
                outcome,
            });
        }
        if let Some(logistics) = &mut self.logistics {
            if let Some(session) = &self.campaign {
                session.cover_imports(&self.network, logistics);
            }
            logistics.advance_home(
                &mut self.network,
                self.sim.ticks(),
                self.sim.frame(),
                &mut self.sim.gameplay,
                self.campaign.as_deref().map(Campaign::posts),
            );
            if let Some(previous) = previous_occupation {
                logistics.occupation_changed(
                    &self.network,
                    self.campaign.as_deref_mut(),
                    previous,
                    self.sim.frame(),
                );
            }
            if let Some(session) = &mut self.campaign {
                session.advance(
                    &mut self.network,
                    logistics,
                    self.sim.ticks(),
                    self.sim.frame(),
                    &mut self.sim.gameplay,
                );
            } else {
                logistics.advance_posts(&mut self.network, self.sim.frame());
                logistics.advance_field(&mut self.network, None, &mut self.sim.gameplay);
            }
            self.network.state.usage.decay(self.sim.frame());
            logistics.sample_history(self.campaign.as_deref_mut(), self.sim.frame());
        }
        applied
    }

    /// Exact typed comparison. Immutable map inputs are borrowed, pending work
    /// is copied only at explicit checkpoints. No dependence on host hashes.
    pub fn checkpoint(&self) -> Checkpoint<'a> {
        Checkpoint {
            campaign: self.campaign.clone(),
            logistics: self.logistics.clone(),
            queries: self.network.base,
            topology: self.network.state.clone(),
            sim: self.sim,
            pending: self.pending.iter().map(|(&s, c)| (s, c.clone())).collect(),
        }
    }
}

pub struct Checkpoint<'a> {
    campaign: Option<Box<Campaign>>,
    logistics: Option<Logistics>,
    topology: Topology,
    queries: Queries<'a>,
    sim: Simulation,
    pending: Vec<(Stamp, Command)>,
}

impl PartialEq for Checkpoint<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.campaign == other.campaign
            && self.sim == other.sim
            && self.logistics == other.logistics
            && self.pending == other.pending
            && self.topology == other.topology
            && self.queries.rules == other.queries.rules
            && self.queries.flags == other.queries.flags
            && self.same_world(other)
    }
}
impl Eq for Checkpoint<'_> {}

impl Checkpoint<'_> {
    fn same_world(&self, other: &Self) -> bool {
        let a = self.queries.world;
        let b = other.queries.world;
        if std::ptr::eq(a, b) {
            return true;
        }
        // Exclude stored lighting, editor figure hints, scratch space, sight
        // and recomputable site results. The occupied footprint is an input.
        use Layer::*;
        a.width() == b.width()
            && a.height() == b.height()
            && [
                Height, Lower, Right, Roads, ObjectLow, ObjectHigh, Territory, Resources, Continent,
            ]
            .iter()
            .all(|&l| a.plane(l) == b.plane(l))
            && [(Sites, 0x80), (Owner, 7)].iter().all(|&(layer, mask)| {
                a.plane(layer)
                    .iter()
                    .zip(b.plane(layer))
                    .all(|(x, y)| (x ^ y) & mask == 0)
            })
    }
}

impl std::fmt::Debug for Checkpoint<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Checkpoint")
            .field("simulation", &self.sim)
            .field("pending", &self.pending)
            .field("topology", &self.topology)
            .field("logistics", &self.logistics)
            .field("width", &self.queries.world.width())
            .field("height", &self.queries.world.height())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Pacer;
    use crate::world::{Ground, World, WorldRules};
    use std::time::Duration;

    fn rules() -> WorldRules {
        WorldRules {
            grounds: [Ground::Meadow; 23],
            decor_blocks: [false; 55],
            decor_removable: [false; 55],
        }
    }

    fn key(tick: u64, sequence: u32) -> Stamp {
        Stamp { tick, sequence }
    }

    #[test]
    fn rejects_late_and_duplicate_commands_without_replacing_work() {
        let w = World::new(8, 8).unwrap();
        let r = rules();
        let mut run = Replay::new(Queries::new(&w, &r), 1234);
        let stamp = key(1, 1);
        let site = Command::Site(Node::default());
        assert_eq!(
            run.schedule(key(0, 0), site.clone()),
            Err(ScheduleError::NotFuture(key(0, 0)))
        );
        run.schedule(stamp, Command::DrawForTest).unwrap();
        let before = run.checkpoint();
        assert_eq!(
            run.schedule(stamp, site.clone()),
            Err(ScheduleError::Duplicate(stamp))
        );
        assert_eq!(run.checkpoint(), before);
        assert_eq!(run.step()[0].outcome, Outcome::Draw(0));
        assert_eq!(
            run.schedule(stamp, site),
            Err(ScheduleError::NotFuture(stamp))
        );
        assert!(run.step().is_empty());
    }

    #[test]
    fn traces_match_with_backlog_reordered_input_and_frame_wrap() {
        let w = World::new(8, 8).unwrap();
        let r = rules();
        let q = Queries::new(&w, &r);
        let probe = Command::Site(Node { x: -1, y: -1 });
        let road = Command::RoadStep {
            from: Node { x: 7, y: 7 },
            direction: Direction::SouthEast,
            road: Road::Land,
            player: 0,
        };
        let commands = [
            (key(1, 0), probe.clone()),
            (key(1, 3), Command::DrawForTest),
            (key(1, 9), road.clone()),
            (key(8, 1), Command::DrawForTest),
            (key(11519, 2), Command::DrawForTest),
            (key(11520, 1), probe),
            (key(11520, 2), Command::DrawForTest),
            (key(11521, 0), road),
        ];
        let mut a = Replay::new(q, 1234);
        let mut b = Replay::new(q, 1234);
        for (s, c) in commands.clone() {
            a.schedule(s, c).unwrap();
        }
        for (s, c) in commands[..4].iter().rev().cloned() {
            b.schedule(s, c).unwrap();
        }
        let mut trace = Vec::new();
        let mut clock = Pacer::default();
        for ms in [1, 124, 1387, 1438613] {
            let mut steps = clock.advance(Duration::from_millis(ms));
            while steps > 0 {
                for _ in 0..steps {
                    if b.simulation().ticks() == 8 {
                        for (s, c) in commands[4..].iter().rev().cloned() {
                            b.schedule(s, c).unwrap();
                        }
                    }
                    let expected = a.step();
                    let actual = b.step();
                    assert_eq!(actual, expected);
                    trace.extend(actual);
                    for _ in 0..b.simulation().ticks() % 5 {
                        std::hint::black_box(b.simulation().animation());
                    }
                    if b.simulation().ticks() >= 9 {
                        assert_eq!(a.checkpoint(), b.checkpoint());
                    }
                }
                steps = clock.advance(Duration::ZERO);
            }
        }
        assert_eq!((b.simulation().ticks(), b.simulation().frame()), (11521, 2));
        assert_eq!(
            trace
                .iter()
                .map(|a| (a.stamp, a.command.clone()))
                .collect::<Vec<_>>(),
            commands
        );
        assert_eq!(trace[0].outcome, Outcome::Site(q.site(Node { x: 7, y: 7 })));
        assert_eq!(trace[2].outcome, Outcome::RoadStep(true));
        let draws: Vec<_> = trace
            .iter()
            .filter_map(|record| match record.outcome {
                Outcome::Draw(word) => Some(word),
                _ => None,
            })
            .collect();
        assert_eq!(draws, [0, 0x8269, 0x4134, 0xe1ae]);
    }

    #[test]
    fn checkpoint_includes_pending_work_rng_and_world_but_excludes_presentation() {
        let w = World::new(8, 8).unwrap();
        let mut other = World::new(8, 8).unwrap();
        let r = rules();
        let q = Queries::new(&w, &r);
        let mut a = Replay::new(q, 0);
        let mut b = Replay::new(q, 0);
        assert_ne!(a.checkpoint(), Replay::new(q, 1).checkpoint());
        other.plane_mut(Layer::Light)[0] = 42;
        other.plane_mut(Layer::Sites)[0] = 0x78;
        other.plane_mut(Layer::Owner)[0] = 0xf7;
        assert_eq!(
            a.checkpoint(),
            Replay::new(Queries::new(&other, &r), 0).checkpoint()
        );
        other.plane_mut(Layer::Height)[0] = 0x80;
        assert_ne!(
            a.checkpoint(),
            Replay::new(Queries::new(&other, &r), 0).checkpoint()
        );
        a.schedule(key(1, 0), Command::DrawForTest).unwrap();
        assert_ne!(a.checkpoint(), b.checkpoint());
        b.schedule(key(1, 0), Command::Site(Node::default()))
            .unwrap();
        assert_ne!(a.checkpoint(), b.checkpoint());
        a.step();
        b.step();
        assert_ne!(a.checkpoint(), b.checkpoint());
        assert_eq!(
            *b.simulation(),
            Simulation {
                ticks: 1,
                frame: 2,
                ..Simulation::with_seed(0)
            }
        );
    }
}
