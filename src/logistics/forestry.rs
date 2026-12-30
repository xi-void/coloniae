use super::*;
use crate::{
    sim::GameplayRng,
    world::{Layer, Remains},
};
use Direction::*;

pub(super) const CUT_RADIUS: usize = 6;

pub(super) fn harvestable(object: u16) -> bool {
    let kind = (object >> 6) & 15;
    object & 0xfc38 == 0xc430 && kind <= 8 && kind != 5
}

pub(super) const MAX_WALK: usize = 60;

/// Shortest passable path on the wrapped sheet, bounded by Gold MAX_WALK.
pub(super) fn trail(net: &Network, from: Node, to: Node) -> Option<VecDeque<Direction>> {
    #[cfg(test)]
    let _timing = crate::profile::time("terrain_goal");
    #[cfg(test)]
    let audit = crate::profile::search("trail", (from, to));
    // The target may be closed (e.g. fish in water). Every walk longer
    // than one step must enter it from a passable neighbour. The start
    // itself can be closed, so allow both zero and one step from there.
    let q = net.queries();
    if from != to
        && !Direction::ALL.into_iter().any(|d| {
            let n = net.base.world.neighbour(to, d);
            n == from || q.can_approach(from, n)
        })
    {
        return None;
    }
    search_trail(
        net,
        from,
        Some(MAX_WALK),
        #[cfg(test)]
        audit,
        |_| true,
        |n| (n == to).then_some(()),
    )
    .map(|(_, path)| path)
}

/// Reuse passability and directional ties for returning workers. A single
/// search can consider several rescue flags and return the selected depot.
pub(super) fn trail_to<T>(
    net: &Network,
    from: Node,
    limit: Option<usize>,
    destination: impl FnMut(Node) -> Option<T>,
) -> Option<(T, VecDeque<Direction>)> {
    search_trail(
        net,
        from,
        limit,
        #[cfg(test)]
        crate::profile::search("rescue", (from, limit)),
        |_| true,
        destination,
    )
}

/// Prove a worker route using only the terrain the planner has observed.
/// As in trail(), the destination itself can be impassable.
pub(super) fn known_trail(
    net: &Network,
    from: Node,
    known: impl Fn(Node) -> bool,
    destination: impl FnMut(Node) -> bool,
) -> bool {
    let mut target = destination;
    search_trail(
        net,
        from,
        Some(MAX_WALK),
        #[cfg(test)]
        crate::profile::search("ai_walk", from),
        known,
        |n| target(n).then_some(()),
    )
    .is_some()
}

fn search_trail<T>(
    net: &Network,
    from: Node,
    limit: Option<usize>,
    #[cfg(test)] mut audit: Option<crate::profile::Search>,
    known: impl Fn(Node) -> bool,
    mut destination: impl FnMut(Node) -> Option<T>,
) -> Option<(T, VecDeque<Direction>)> {
    #[cfg(test)]
    let mut timing = crate::profile::time("terrain");
    #[cfg(test)]
    let mut expanded = 0;
    let world = net.base.world;
    let q = net.queries();
    // The local WLD sheet is bounded and dense. Store just the incoming
    // direction, and reuse the queue and parent storage on subsequent walks.
    thread_local! {
        static SCRATCH: std::cell::Cell<Trail> = std::cell::Cell::default();
    }
    #[derive(Default)]
    struct Trail {
        fringe: VecDeque<(Node, usize)>,
        seen: Vec<Option<Direction>>,
    }
    let mut work = SCRATCH.take();
    let Trail { fringe, seen } = &mut work;
    let index = |p: Node| (p.y * world.width() + p.x) as usize;
    seen.clear();
    seen.resize(world.plane(Layer::Height).len(), None);
    fringe.clear();
    fringe.push_back((from, 0));
    let mut result = None;
    while let Some((at, distance)) = fringe.pop_front() {
        #[cfg(test)]
        {
            expanded += 1;
        }
        if let Some(goal) = destination(at) {
            let mut path = VecDeque::new();
            let mut n = at;
            while n != from {
                let d = seen[index(n)].unwrap();
                path.push_front(d);
                n = world.neighbour(n, d.opposite());
            }
            result = Some((goal, path));
            break;
        }
        if Some(distance) == limit || (at != from && !q.can_pass(at)) {
            continue;
        }
        for d in Direction::ALL {
            let n = world.neighbour(at, d);
            if n == from || seen[index(n)].is_some() || !known(n) {
                continue;
            }
            seen[index(n)] = Some(d);
            fringe.push_back((n, distance + 1));
        }
    }
    #[cfg(test)]
    if let Some(t) = timing.as_mut() {
        t.expanded(expanded);
    }
    #[cfg(test)]
    if let Some(a) = &mut audit {
        a.hit = result.is_some();
        a.nodes = expanded;
    }
    SCRATCH.set(work);
    result
}

impl Logistics {
    pub(super) fn start_chop(
        &mut self,
        net: &Network,
        f: FlagId,
        id: WorkerId,
        rng: &mut GameplayRng,
    ) {
        if self.full(f) {
            self.works.buildings.get_mut(&f).unwrap().blocked = Some(Blocker::FullFlag);
            return;
        }
        let world = net.base.world;
        let gate = net.flag(f).unwrap().position;
        let b = self.works.buildings.get_mut(&f).unwrap();
        #[cfg(test)]
        let _role = crate::profile::role(Job::Woodcutter);
        let mut p = b.position;
        let land = world.get(Layer::Continent, p);
        #[cfg(test)]
        let mut audit = crate::profile::search("resource", b.position);
        let mut trees = Vec::new();
        let mut busy = false;
        'search: for radius in 1..=CUT_RADIUS {
            p = world.neighbour(p, NorthWest);
            for d in Direction::ALL {
                for _ in 0..radius {
                    p = world.neighbour(p, d);
                    #[cfg(test)]
                    if let Some(a) = &mut audit {
                        a.nodes += 1;
                    }
                    if world.get(Layer::Continent, p) != land
                        || !harvestable(net.queries().object(p))
                    {
                        continue;
                    }
                    if self.works.claims.contains(&p) {
                        busy = true;
                        continue;
                    }
                    trees.push(p);
                    if trees.len() == 5 {
                        break 'search;
                    }
                }
            }
        }
        if trees.is_empty() {
            b.blocked = Some(if busy {
                Blocker::BusyTree
            } else {
                Blocker::NoTrees
            });
            return;
        }
        let tree = trees[usize::from(rng.draw()) % trees.len()];
        #[cfg(test)]
        if let Some(mut a) = audit {
            a.hit = true;
        }
        let Some(path) = trail(net, gate, tree) else {
            b.blocked = Some(Blocker::NoPath);
            return;
        };
        self.works.claims.insert(tree);
        b.cutting = Some(tree);
        b.home = false;
        b.started = Some(self.tick);
        b.blocked = None;
        let mut w = self.workers.remove(&id).unwrap();
        w.path = path;
        w.duty = Duty::Workplace(f, Task::ToTree(tree));
        self.walk(net, &mut w, SouthEast, true);
        self.workers.insert(id, w);
    }
    // Grow visits row zero on tick one and cycles through 256 rows on
    // every map. Queue only occupied nodes. A pre-existing stump deadline
    // for the same node must not decrement a replacement fire twice.
    pub(super) fn place_fire(&mut self, net: &mut Network, n: Node, fire: Remains) {
        self.fading_object(net, n, fire.word());
    }

    pub(super) fn leave_bones(&mut self, net: &mut Network, n: Node) {
        let q = net.queries();
        if q.object(n) == 0 && q.flag(n).is_none() {
            self.fading_object(net, n, 0xd400 | 0x380 | 47);
        }
    }

    fn fading_object(&mut self, net: &mut Network, n: Node, word: u16) {
        net.set_object(n, word);
        let next = Self::next_visit(n, self.tick);
        let bucket = self.works.decaying.entry(next).or_default();
        bucket.retain(|&at| at != n);
        bucket.push(n);
    }
    pub(super) fn next_visit(n: Node, after: u64) -> u64 {
        after + 1 + u64::from((n.y as u8).wrapping_sub(after as u8))
    }
    pub(super) fn decay(&mut self, net: &mut Network) {
        let Some(nodes) = self.works.decaying.remove(&self.tick) else {
            return;
        };
        for n in nodes {
            // A stale local timer must never advance a rival's replacement.
            let Some(&obj) = net.state.objects.get(&n) else {
                continue;
            };
            let next = if let Some(stage) = Remains::read(obj) {
                stage.next().map_or(0, Remains::word)
            } else if obj & 0xfc00 == 0xd400 {
                // Older saves can have a local stump under another
                // settlement's live tree. Expire only the hidden record.
                if net.state.foreign.scenery.contains_key(&n) {
                    net.state.retire_scenery(n);
                    continue;
                }
                if obj & 0x380 != 0 {
                    obj - 0x80
                } else if obj & 127 == 47 {
                    0xd400 | 0x380 | 48
                } else {
                    0
                }
            } else {
                continue;
            };
            net.set_object(n, next);
            if next != 0 {
                self.works
                    .decaying
                    .entry(self.tick + 256)
                    .or_default()
                    .push(n);
            }
        }
    }
    pub(super) fn offroad(&mut self, net: &Network, w: &mut Worker, to: Node) -> bool {
        #[cfg(test)]
        let _role = crate::profile::role(w.job);
        if w.node == to {
            return true;
        }
        if w.path
            .front()
            .is_none_or(|&d| !net.queries().can_pass(net.base.world.neighbour(w.node, d)))
        {
            let Some(path) = trail(net, w.node, to) else {
                w.waiting = Some(Wait::Disconnected);
                return false;
            };
            w.path = path;
        }
        if let Some(d) = w.path.pop_front() {
            self.walk(net, w, d, false);
        }
        false
    }

    pub(super) fn workplace(
        &mut self,
        net: &mut Network,
        w: &mut Worker,
        f: FlagId,
        task: Task,
        rng: &mut GameplayRng,
    ) {
        let gate = net.flag(f).unwrap().position;
        let site = self.works.buildings[&f].position;
        let world = net.base.world;
        let next = |task| Duty::Workplace(f, task);
        match task {
            Task::Approach => {
                self.release(w);
                if w.node != gate {
                    self.travel_to(net, w, f);
                    self.works.buildings.get_mut(&f).unwrap().blocked =
                        w.waiting.map(|_| Blocker::NoPath);
                    return;
                }
                w.walk = None;
                match w.job {
                    Job::Leveler => {
                        let height = |n| u16::from(net.queries().elevation(n));
                        let sum = height(site)
                            + Direction::ALL
                                .into_iter()
                                .map(|d| height(world.neighbour(site, d)))
                                .sum::<u16>();
                        w.duty = next(Task::Level {
                            spot: 0,
                            height: (sum / 7) as u8,
                            step: 0,
                        });
                        self.walk(net, w, West, false);
                    }
                    Job::Builder => {
                        #[cfg(test)]
                        campaign::evaluation::event(
                            self.depot.owner,
                            self.tick,
                            "builder_here",
                            site,
                            0,
                        );
                        w.duty = next(Task::Builder);
                        self.works.buildings.get_mut(&f).unwrap().builder_since = self.tick;
                        self.works.buildings.get_mut(&f).unwrap().home = true;
                        self.build_step(f);
                    }
                    _ => {
                        w.duty = next(Task::Enter);
                        self.walk(net, w, NorthWest, true);
                    }
                }
            }
            Task::Level { spot, height, step } => {
                if step < self.works.scripts.level.len() {
                    w.duty = next(Task::Level {
                        spot,
                        height,
                        step: step + 1,
                    });
                    return;
                }
                net.survey(w.node, height);
                if spot == 4 {
                    net.survey(site, height);
                    net.survey(gate, height);
                    let b = self.works.buildings.get_mut(&f).unwrap();
                    b.stage = Stage::Construction;
                    b.assigned = None;
                    b.blocked = None;
                    self.works.index(f);
                    self.works.stats.leveled += 1;
                    self.works.vacant.insert(f);
                    w.duty = Duty::Returning;
                    self.walk(net, w, SouthWest, false);
                } else {
                    w.duty = next(Task::Level {
                        spot: spot + 1,
                        height,
                        step: 0,
                    });
                    self.walk(net, w, Direction::ALL[(usize::from(spot) + 4) % 6], false);
                }
            }
            Task::Inside | Task::Builder => {}
            Task::Outside { .. } => self.outside(net, w, f, task, rng),
            Task::Shipwright { target, pose } => self.shipwright(net, w, f, target, pose),
            Task::ToTree(tree) => {
                if !self.offroad(net, w, tree) {
                    return;
                }
                if harvestable(net.queries().object(tree)) {
                    w.duty = next(Task::Chop(0));
                } else {
                    self.works.claims.remove(&tree);
                    self.works.buildings.get_mut(&f).unwrap().cutting = None;
                    w.duty = next(Task::Haul);
                }
            }
            Task::Chop(i) => {
                let tree = w.node;
                if let Some(pose) = self.works.scripts.chop.get(i + 1) {
                    if let Some(stage) = pose.fell {
                        let obj = net.queries().object(tree);
                        net.set_object(tree, (obj & !0x30) | 8 | (u16::from(stage) << 4));
                    }
                    w.duty = next(Task::Chop(i + 1));
                } else {
                    net.set_object(tree, 0xd79f);
                    let until = (tree.y as u64 + 256 - ((self.tick - 1) % 256)) % 256;
                    self.works
                        .decaying
                        .entry(self.tick + until)
                        .or_default()
                        .push(tree);
                    self.works.claims.remove(&tree);
                    self.works.buildings.get_mut(&f).unwrap().cutting = None;
                    self.works.stats.felled += 1;
                    self.works.production.produced[Material::Log as usize] += 1;
                    self.history.output(Material::Log);
                    self.make_cargo(w, Material::Log, Some(tree), f);
                    w.duty = next(Task::Haul);
                }
            }
            Task::Haul | Task::Leave => {
                if !self.offroad(net, w, gate) {
                    return;
                }
                // An invalidated first hull can send the shipwright home
                // still carrying the board. Reserve space before entry. If
                // other supplies filled the yard, use ordinary distribution.
                if w.job == Job::Shipwright
                    && w.cargo
                        .is_some_and(|id| self.wares[&id].material == Material::Board)
                    && self.works.consumers[Material::Board as usize].contains(&f)
                {
                    self.record_inbound(f, Material::Board);
                } else if w.cargo.is_some() && !self.deposit_output(net, w, f) {
                    return;
                }
                w.duty = next(Task::Enter);
                self.walk(net, w, NorthWest, true);
            }
            Task::Enter => {
                if let Some(id) = w.cargo.take() {
                    self.receive(id, f);
                }
                w.duty = next(Task::Inside);
                let b = self.works.buildings.get_mut(&f).unwrap();
                // Only an ordered worker takes the last per-kind sample.
                // Returning after a job or delivery preserves the site's rate.
                #[cfg(test)]
                if !b.manned && b.kind.garrison() > 0 && w.job == Job::General {
                    campaign::evaluation::record(self.depot.owner, |s| s.landings.push(b.position));
                }
                if !b.manned && self.depot.owner == 0 {
                    if b.kind.garrison() > 0 {
                        self.mailbox.building(self.tick, mail::Notice::Occupied, b);
                    } else if b.kind == BuildingKind::Lookout {
                        self.mailbox.building(self.tick, mail::Notice::Lookout, b);
                    }
                }
                #[cfg(test)]
                if !b.manned && !b.kind.inputs().is_empty() && b.kind.garrison() == 0 {
                    campaign::evaluation::event(
                        self.depot.owner,
                        self.tick,
                        "worker_here",
                        site,
                        0,
                    );
                }
                if !b.manned && b.kind.in_statistics() {
                    b.productivity = self.works.starting_rates[b.kind as usize];
                }
                b.home = true;
                b.manned = true;
                b.blocked = None;
                let sight = usize::from(b.kind.sight());
                if b.kind.garrison() > 0 && !self.contest {
                    let gained = super::depot::extend(net, site, self.depot.owner, b.kind.radius());
                    self.depot.land = self.depot.land.saturating_add(gained);
                }
                if b.kind == BuildingKind::Academy {
                    self.works.index(f);
                } else if sight > 0 {
                    self.works.revealed.insert(site);
                    self.works
                        .revealed
                        .extend(super::fields::nearby(world, site, sight));
                    self.works.index(f);
                }
            }
        }
    }
}
