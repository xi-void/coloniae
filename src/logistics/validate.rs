//! Validation runs only at the native persistence boundary. Cross-check
//! redundant indexes before the first tick can dereference an entity ID.
use super::*;
use crate::world::Direction::SouthEast;

type Check = Result<(), &'static str>;

fn animals(w: &World, legacy_animals: bool) -> BTreeMap<Node, Vec<u8>> {
    let mut groups = BTreeMap::<Node, Vec<u8>>::new();
    for (n, k) in w.animal_starts(legacy_animals) {
        groups.entry(n).or_default().push(k);
    }
    groups
}

impl Logistics {
    pub(crate) fn water_service(&self, topology: &crate::roads::Topology) -> bool {
        topology.waterways().any(|id| self.staff.contains_key(&id))
            || self
                .workers()
                .any(|w| matches!(w.duty, Duty::RecoverBoat { .. }))
            || self.recruitment_wait == Some(Wait::NoBoat)
    }

    pub(crate) fn restore_water_orders(&mut self, topology: &crate::roads::Topology) {
        for road in topology.waterways() {
            self.staff.insert(road, None);
            self.needed.insert(road);
        }
    }

    pub(crate) fn constants(&self) -> impl serde::Serialize + '_ {
        (
            &self.speeds,
            self.works.scripts.as_ref(),
            self.works.priorities.defaults(),
        )
    }

    pub(crate) fn animal_delta(&mut self, world: &World) {
        for (n, group) in animals(world, false) {
            if self.works.animals.entry(n).or_default() == &group {
                self.works.animals.remove(&n);
            }
        }
    }

    pub(crate) fn rebind(&mut self, source: &Self, world: &World, legacy_animals: bool) -> Check {
        if self.depot.owner != source.depot.owner
            || self.depot.position != source.depot.position
            || self.depot.flag != source.depot.flag
            || !self
                .works
                .priorities
                .restore_defaults(&source.works.priorities)
        {
            return Err("invalid HQ or distribution state");
        }
        self.speeds = source.speeds;
        self.computer_scouts = source.computer_scouts;
        self.computer_barriers = source.computer_barriers.clone();
        self.works.scripts = source.works.scripts.clone();
        self.restore_classes()?;
        self.works.restore_site_demand();
        self.unassigned = self
            .wares
            .iter()
            .filter_map(|(&id, v)| (v.target == FlagId::UNASSIGNED).then_some(id))
            .collect();
        let mut groups = animals(world, legacy_animals);
        for (n, v) in std::mem::take(&mut self.works.animals) {
            if v.is_empty() {
                if groups.remove(&n).is_none() {
                    return Err("invalid animal removal");
                }
            } else {
                if v.iter().any(|&k| k > 8) || groups.get(&n) == Some(&v) {
                    return Err("invalid wildlife change");
                }
                groups.insert(n, v);
            }
        }
        self.works.animals = groups;
        self.restore_wildlife(world, legacy_animals)
    }

    fn depot_id(&self, id: FlagId) -> bool {
        id == self.depot.flag || self.stores.contains_key(&id)
    }

    pub(crate) fn validate(&self, net: &Network, tick: u64) -> Check {
        let w = net.base.world;
        let inside = |&n: &Node| w.wrap(n) == n;
        let works = &self.works;
        if !self.has_headquarters()
            && (self.depot.stock != Inventory::default()
                || !self.depot.logs.is_empty()
                || self.depot.gate.is_some()
                || self.depot.door_open
                || !net.state.objects.contains_key(&self.depot.position)
                || (0..5).any(|rank| self.management().reserve(rank).0 != 0))
        {
            return Err("invalid destroyed headquarters");
        }
        if !self.history.valid(tick) {
            return Err("invalid economic statistics");
        }
        if !self.mailbox.valid(tick, w) {
            return Err("invalid mailbox");
        }
        if self.tick != tick
            || self.phase > 3
            || self.lost.iter().any(|&count| count > i64::MAX as u64)
            || [self.next_worker, self.next_ware, self.queue_order]
                .iter()
                .any(|&v| v > i64::MAX as u64)
        {
            return Err("invalid logistics clock or ID counter");
        }
        if !net.matches_settlement(
            self.has_headquarters().then_some(self.depot.flag),
            works.buildings.keys().copied(),
            &self.staff.keys().copied().collect(),
        ) || !self.needed.iter().copied().eq(self
            .staff
            .iter()
            .filter_map(|(&r, id)| id.is_none().then_some(r)))
        {
            return Err("invalid road or building assignment index");
        }
        if !net.state.valid_usage()
            || self.donkeys.iter().any(|(&r, id)| {
                !net.upgraded(r)
                    || self.workers.get(id).is_none_or(|a| {
                        a.job != Job::Donkey
                            || !matches!(a.duty, Duty::Recruit(i) | Duty::Serve(i) if i == r)
                    })
            })
        {
            return Err("invalid road use or pack assignment");
        }
        let boats = self.workers().filter(|w| w.boatman(net)).count();
        if self.works.production.equipped[Material::Boat as usize] != boats as u64 {
            return Err("unaccounted boat equipment");
        }
        for (&r, assigned) in &self.staff {
            if net.road(r).unwrap().kind == Kind::Water
                && self.load.staffed(r)
                    != assigned
                        .and_then(|id| self.workers.get(&id))
                        .is_some_and(|w| w.duty == Duty::Serve(r))
            {
                return Err("waterway readiness mismatch");
            }
            if let Some(id) = assigned {
                if !matches!(self.workers.get(id).filter(|w| w.job == Job::Helper).map(|w| w.duty), Some(Duty::Recruit(i) | Duty::Serve(i)) if i == r)
                {
                    return Err("road refers to missing carrier");
                }
            }
        }
        for d in self.depots() {
            if d.owner != self.depot.owner
                || !inside(&d.position)
                || net.flag_at(w.neighbour(d.position, SouthEast)) != Some(d.flag)
                || d.gate
                    .is_some_and(|id| self.workers.get(&id).is_none_or(|a| a.home != d.flag))
                || !d.logs.iter().flatten().all(inside)
                || d.logs.len() > usize::from(d.stock.wares[Material::Log as usize])
            {
                return Err("invalid store door, location or log queue");
            }
        }
        if !self
            .stores
            .iter()
            .all(|(f, d)| *f == d.flag && works.at.get(&d.position) == Some(f))
            || works.at.len() != works.buildings.len()
            || !works
                .garrisons
                .iter()
                .copied()
                .eq(works.buildings.iter().filter_map(|(&id, b)| {
                    (b.stage == Stage::Ready && b.kind.garrison() > 0).then_some(id)
                }))
            || !works
                .vacant
                .is_subset(&works.buildings.keys().copied().collect())
        {
            return Err("invalid store or workplace index");
        }
        for (&f, b) in &works.buildings {
            let store = b.kind.store() && b.stage == Stage::Ready;
            let assigned_elsewhere = b.assigned.is_some_and(|id| {
                !matches!(self.workers.get(&id).map(|a| a.duty), Some(Duty::Workplace(i, _)) if i == f)
            });
            if f != b.flag
                || !inside(&b.position)
                || works.at.get(&b.position) != Some(&f)
                || net.flag_at(w.neighbour(b.position, SouthEast)) != Some(f)
                || net.queries().object(b.position) != 0x4000
                || self.stores.contains_key(&f) != store
                || works.vacant.contains(&f)
                    != (b.assigned.is_none() && !store && !works.academies.contains_key(&f))
                || assigned_elsewhere
                || !b.valid_work(tick, w)
            {
                return Err("invalid building location, inventory or worker");
            }
        }
        if !works.valid_demand() {
            return Err("invalid demand index");
        }
        if !works
            .animals
            .keys()
            .chain(&works.revealed)
            .chain(&works.claims)
            .chain(&works.carcasses)
            .all(inside)
            || works
                .fields
                .iter()
                .chain(&works.saplings)
                .chain(&works.decaying)
                .any(|(&due, ns)| due <= tick || !ns.iter().all(inside))
        {
            return Err("invalid scheduled world work");
        }
        // The native overlay and the due queue must describe one and
        // the same lifecycle. Reject impossible phases and orphan timers.
        use crate::world::Remains;
        let mut pending = BTreeSet::new();
        for (&due, nodes) in &works.decaying {
            for &n in nodes {
                if net
                    .state
                    .objects
                    .get(&n)
                    .is_some_and(|&word| Remains::read(word).is_some() || crate::world::bones(word))
                    && (due != Self::next_visit(n, tick) || !pending.insert(n))
                {
                    return Err("invalid destruction deadline");
                }
            }
        }
        for (&n, &word) in &net.state.objects {
            if word & 0xfc00 == 0xe400 && campaign::hull_boards(word).is_none() {
                return Err("invalid ship construction stage");
            }
            if crate::world::bones(word) && (!pending.contains(&n) || net.flag_at(n).is_some()) {
                return Err("invalid fading casualty");
            }
            let Some(remains) = Remains::read(word) else {
                continue;
            };
            if !matches!(
                remains,
                Remains::Fire { visits: 0..=5, .. } | Remains::Ashes { visits: 0..=2, .. }
            ) || word != remains.word()
                || net.flag_at(n).is_some()
                || net.road_at(n).is_some()
                || !pending.contains(&n)
            {
                return Err("invalid destruction state");
            }
        }
        self.validate_expeditions(net)?;
        self.check_workers(net)?;
        self.check_cargo(net)
    }

    fn check_workers(&self, net: &Network) -> Check {
        let world = net.base.world;
        let valid = |n| world.wrap(n) == n;
        let scripts = &self.works.scripts;
        for (&id, a) in &self.workers {
            if a.id != id
                || id.0 >= self.next_worker
                || a.owner != self.depot.owner
                || !self.depot_id(a.home)
                || a.last_progress > self.tick
                || !valid(a.node)
                || a.motion.is_some_and(|m| {
                    m.speed == 0 || !valid(m.from) || world.neighbour(m.from, m.direction) != a.node
                })
                || a.cargo.is_some_and(|c| {
                    self.wares
                        .get(&c)
                        .is_none_or(|v| v.location != Location::Carried(id))
                })
                || a.pickup
                    .is_some_and(|c| self.wares.get(&c).is_none_or(|v| v.claimed_by != Some(id)))
                || a.walk.is_some_and(|(r, f)| {
                    !net.allocated(r, f) || net.road(r).is_some_and(|s| s.other(f).is_none())
                })
                || a.entering.is_some_and(|f| {
                    a.cargo
                        .is_none_or(|c| !self.wares[&c].to_building || self.wares[&c].target != f)
                })
            {
                return Err("invalid worker, cargo or motion reference");
            }
            match a.duty {
                Duty::Homeless(timer)
                    if a.cargo.is_some()
                        || a.pickup.is_some()
                        || a.walk.is_some()
                        || !a.path.is_empty()
                        || a.entering.is_some()
                        || a.retry_revision.is_some()
                        || timer
                            > if Job::RANKS.contains(&a.job) {
                                253
                            } else {
                                129
                            } =>
                {
                    return Err("invalid wandering figure");
                }
                Duty::RecoverBoat { rowing } => {
                    if a.job != Job::Helper
                        || a.pickup.is_some()
                        || a.goal.is_some()
                        || (rowing
                            && (a.walk.is_some() || a.path.len() > crate::world::Road::WATER_LIMIT))
                    {
                        return Err("invalid boat recovery");
                    }
                }
                Duty::Recruit(r) | Duty::Serve(r) => {
                    let road = net.road(r).ok_or("missing assigned road")?;
                    if a.duty == Duty::Recruit(r)
                        && (a.cargo.is_some()
                            || a.pickup.is_some()
                            || if road.kind == Kind::Water {
                                a.goal.and_then(|f| road.other(f)).is_none()
                            } else {
                                a.goal.is_some()
                            })
                    {
                        return Err("invalid recruitment destination");
                    }
                    if !(match a.job {
                        Job::Donkey => self.donkeys.get(&r) == Some(&id),
                        Job::Helper => self.staff.get(&r) == Some(&Some(id)),
                        _ => false,
                    }) {
                        return Err("carrier assignment mismatch");
                    }
                    if a.duty == Duty::Serve(r)
                        && a.entering.is_none()
                        && (net.offset(r, a.node).is_none()
                            || ((a.cargo.is_some() || a.pickup.is_some())
                                && a.goal
                                    .is_none_or(|f| net.road(r).unwrap().other(f).is_none())))
                    {
                        return Err("invalid service position or destination");
                    }
                }
                Duty::Workplace(f, task) => {
                    let b = self.building(f).ok_or("missing workplace")?;
                    if let Some(class) = self.works.academies.get(&f) {
                        if !class.contains(&id)
                            || !matches!(task, Task::Approach | Task::Enter | Task::Inside)
                            || !Job::RANKS[..4].contains(&a.job)
                            || a.cargo.is_some()
                            || (task != Task::Approach && a.node != b.position)
                            || (task == Task::Inside && a.motion.is_some())
                        {
                            return Err("invalid academy assignment");
                        }
                    } else if b.assigned != Some(id)
                        || !(a.job == b.job()
                            || b.kind.garrison() > 0
                                && b.stage == Stage::Ready
                                && Job::RANKS.contains(&a.job))
                    {
                        return Err("worker profession or workplace mismatch");
                    }
                    let ok = match task {
                        Task::Outside {
                            target,
                            stand,
                            work,
                            pose,
                        } => {
                            valid(target)
                                && valid(stand)
                                && pose.is_none_or(|i| i < scripts.outside(work).len())
                                && (!matches!(work, Outdoor::Shoot(_) | Outdoor::Dress)
                                    || self
                                        .works
                                        .animals
                                        .get(&target)
                                        .is_some_and(|v| v.iter().any(|&k| scripts.huntable(k))))
                        }
                        Task::Shipwright { target, pose } => {
                            a.job == Job::Shipwright
                                && b.staffed()
                                && b.started.is_some()
                                && b.work_since.is_none()
                                && b.pending_output().is_none()
                                && !b.home
                                && valid(target)
                                && self.works.claims.contains(&target)
                                && match pose {
                                    Some(i) => {
                                        a.node == target
                                            && a.motion.is_none()
                                            && a.cargo.is_none()
                                            && i < scripts.shipwright.len()
                                    }
                                    None => a.cargo.is_some_and(|id| {
                                        let board = &self.wares[&id];
                                        board.material == Material::Board
                                            && board.source == f
                                            && board.target == f
                                            && board.to_building
                                    }),
                                }
                        }
                        Task::ToTree(n) => valid(n),
                        Task::Level { spot, step, .. } => spot <= 4 && step <= scripts.level.len(),
                        Task::Chop(i) => i < scripts.chop.len(),
                        Task::Enter => a.cargo.is_none_or(|id| {
                            let board = &self.wares[&id];
                            a.job == Job::Shipwright
                                && a.node == b.position
                                && board.material == Material::Board
                                && board.source == f
                                && board.target == f
                                && board.to_building
                        }),
                        Task::Leave => a.cargo.is_some(),
                        _ => true,
                    };
                    if !ok {
                        return Err("invalid workplace task or animation step");
                    }
                }
                Duty::Porter
                    if a.node != self.store(a.home).position
                        && a.cargo.is_none()
                        && a.pickup.is_none() =>
                {
                    return Err("missing porter load")
                }
                Duty::Transfer(f) if !self.controls_store(f) => {
                    return Err("missing transfer depot")
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn check_cargo(&self, net: &Network) -> Check {
        let mut waiting = BTreeMap::new();
        let mut seen = BTreeSet::new();
        let mut held = BTreeMap::<(FlagId, Material), usize>::new();
        let mut inbound = BTreeMap::<FlagId, [u8; 31]>::new();
        for &id in &self.requests {
            let v = self.wares.get(&id).ok_or("missing reserved ware")?;
            if !seen.insert(id)
                || v.location != Location::Reserved
                || !self.controls_store(v.source)
            {
                return Err("invalid reservation");
            }
            let count = held.entry((v.source, v.material)).or_default();
            *count += 1;
            if *count > usize::from(self.store(v.source).stock.wares[v.material as usize]) {
                return Err("overbooked stock");
            }
        }
        for (&f, slots) in &self.slots {
            if net.flag(f).is_none() {
                return Err("missing freight flag");
            }
            waiting.insert(f, slots.iter().flatten().count() as u8);
            for (i, &item) in slots.iter().enumerate() {
                if let Some(id) = item {
                    if !seen.insert(id)
                        || self.wares.get(&id).is_none_or(|v| {
                            v.location
                                != (Location::Flag {
                                    flag: f,
                                    slot: i as u8,
                                })
                        })
                    {
                        return Err("invalid flag slot");
                    }
                }
            }
        }
        if !self.load.consistent(net, &waiting) {
            return Err("invalid routing load");
        }
        for (&id, v) in &self.wares {
            if id.0 >= self.next_ware
                || v.owner != self.depot.owner
                || v.last_progress > self.tick
                || (v.target != FlagId::UNASSIGNED && net.flag(v.target).is_none())
                || !net.allocated_flag(v.source)
                || v.next.is_some_and(|r| {
                    net.road(r)
                        .is_none_or(|s| s.kind == Kind::Water && !self.load.staffed(r))
                })
                || v.claimed_by
                    .is_some_and(|a| self.workers.get(&a).is_none_or(|w| w.pickup != Some(id)))
            {
                return Err("invalid ware identity, source or destination");
            }
            if let Location::Carried(a) = v.location {
                if self.workers.get(&a).is_none_or(|w| w.cargo != Some(id)) {
                    return Err("missing physical carrier");
                }
            } else if !seen.contains(&id) {
                return Err("untracked ware");
            }
            if v.target == FlagId::UNASSIGNED {
                let physical = match v.location {
                    Location::Reserved => false,
                    Location::Flag { .. } => true,
                    Location::Carried(by) => matches!(
                        self.workers.get(&by).map(|w| w.duty),
                        Some(
                            Duty::Serve(_)
                                | Duty::RecoverBoat { .. }
                                | Duty::Displaced
                                | Duty::Returning
                                | Duty::EvacuatingPorter
                        )
                    ),
                };
                if !v.to_building
                    || !physical
                    || v.delivered.is_some()
                    || v.claimed_by.is_some()
                    || v.next.is_some()
                    || !self.unassigned.contains(&id)
                {
                    return Err("invalid interrupted delivery");
                }
                continue;
            }
            if v.to_building && !self.controls_store(v.target) {
                if self.building(v.target).is_none() {
                    return Err("missing ware recipient");
                }
                let returning_board = v.material == Material::Board
                    && matches!(v.location, Location::Carried(by) if
                        self.workers[&by].job == Job::Shipwright &&
                        self.workers[&by].duty == Duty::Workplace(v.target, Task::Enter));
                if v.source == v.target && !returning_board {
                    // A fresh output carried by a producer has not yet
                    // reserved any downstream consumer's capacity.
                    if !matches!(v.location, Location::Carried(by) if matches!(
                        self.workers[&by].duty,
                        Duty::Workplace(f, Task::Haul | Task::Leave | Task::Shipwright { .. }) if f == v.source
                    )) {
                        return Err("unassigned output without its producer");
                    }
                    continue;
                }
                let count = &mut inbound.entry(v.target).or_insert([0; 31])[v.material as usize];
                *count = count.checked_add(1).ok_or("inbound count overflow")?;
            }
        }
        for (&f, b) in &self.works.buildings {
            if b.inbound != inbound.remove(&f).unwrap_or_default() {
                return Err("incoming ware count mismatch");
            }
        }
        Ok(())
    }
}
