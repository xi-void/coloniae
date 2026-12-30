use super::*;
// Return physical nodes, excluding the starting node. Direction order is
// the same at seams. Each destination is visited at most once.
pub(super) fn path(
    net: &Network,
    from: Node,
    to: Node,
    limit: usize,
    sea: bool,
) -> Option<VecDeque<Node>> {
    path_avoiding(net, from, to, limit, sea, |_| false)
}

pub(super) fn path_avoiding(
    net: &Network,
    from: Node,
    to: Node,
    limit: usize,
    sea: bool,
    occupied: impl Fn(Node) -> bool,
) -> Option<VecDeque<Node>> {
    #[cfg(test)]
    let _timing = crate::profile::time("field");
    #[cfg(test)]
    let mut audit = crate::profile::search(if sea { "swim" } else { "field" }, (from, to, limit));
    let w = net.base.world;
    if w.wrap(to) != to || w.wrap(from) != from {
        return None;
    }
    let mut visit = VecDeque::from([(from, 0)]);
    let mut parent = BTreeMap::from([(from, from)]);
    let q = net.queries();
    while let Some((n, len)) = visit.pop_front() {
        #[cfg(test)]
        if let Some(a) = &mut audit {
            a.nodes += 1;
        }
        if n == to {
            let mut steps = VecDeque::new();
            let mut at = n;
            while at != from {
                steps.push_front(at);
                at = parent[&at]
            }
            #[cfg(test)]
            if let Some(a) = &mut audit {
                a.hit = true;
            }
            return Some(steps);
        }
        if len >= limit {
            continue;
        }
        for d in Direction::ALL {
            let p = w.neighbour(n, d);
            if parent.contains_key(&p) || (p != to && occupied(p)) {
                continue;
            }
            if sea {
                if !q.terrain(n).edge(d).swim || !water(net, p) {
                    continue;
                }
            } else if !q.terrain(n).edge(d).walk
                || (p != to && matches!(q.object(p) & 0xfc00, 0x4000 | 0xc400 | 0xcc00 | 0xdc00))
            {
                continue;
            }
            parent.insert(p, n);
            visit.push_back((p, len + 1));
        }
    }
    None
}
pub(super) fn water(net: &Network, n: Node) -> bool {
    let t = net.queries().terrain(n);
    Direction::ALL.iter().all(|&d| t.edge(d).swim)
}
pub(super) fn road_path(net: &Network, from: FlagId, to: FlagId) -> Option<VecDeque<Node>> {
    let r = net.route(from, to, Mode::Walk).ok()?.route?;
    let mut steps = VecDeque::new();
    for (&f, id) in r.flags.iter().zip(r.roads) {
        let s = net.road(id)?;
        if s.kind != Kind::Land {
            return None;
        }
        if s.from == f {
            steps.extend(s.nodes.iter().skip(1))
        } else {
            steps.extend(s.nodes.iter().rev().skip(1))
        }
    }
    Some(steps)
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Journey {
    pub at: Node,
    pub route: VecDeque<Node>,
    pub facing: Direction,
    pub wait: u8,
}
impl Journey {
    pub fn new(at: Node, route: VecDeque<Node>) -> Self {
        Self {
            at,
            route,
            facing: Direction::SouthEast,
            wait: 0,
        }
    }
    /// Recheck the next committed land edge before stepping. Both ends of
    /// a building entrance are represented by its southeast edge.
    pub fn road_intact(&self, net: &Network) -> bool {
        let Some(&next) = self.route.front() else {
            return true;
        };
        let w = net.base.world;
        Direction::ALL.into_iter().take(3).any(|d| {
            let at = if w.neighbour(self.at, d) == next {
                self.at
            } else if w.neighbour(next, d) == self.at {
                next
            } else {
                return false;
            };
            matches!((net.road_byte(at) >> (2 * d as u8)) & 3, 1 | 2)
        })
    }

    pub fn walk(&mut self, w: &World, pace: u8) -> bool {
        if self.wait != 0 {
            self.wait -= 1;
            return false;
        }
        let Some(n) = self.route.pop_front() else {
            return true;
        };
        if let Some(d) = Direction::ALL
            .into_iter()
            .find(|&d| w.neighbour(self.at, d) == n)
        {
            self.facing = d
        }
        self.at = n;
        self.wait = pace.saturating_sub(1);
        false
    }
    pub fn valid(&self, w: &World) -> bool {
        let mut at = self.at;
        w.wrap(at) == at
            && self.route.len() <= w.width() as usize * w.height() as usize
            && self.route.iter().all(|&n| {
                let ok = Direction::ALL.iter().any(|&d| w.neighbour(at, d) == n);
                at = n;
                ok
            })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Party {
    pub trip: Journey,
    home: FlagId,
    flag: Node,
    count: u8,
    back: bool,
    surveying: bool,
}
impl Party {
    pub fn valid(&self, w: &World, l: &Logistics) -> bool {
        (self.home == l.depot.flag || l.stores.contains_key(&self.home))
            && self.trip.valid(w)
            && self.flag == w.wrap(self.flag)
            && self.count <= 15
    }
}

// Old saves carried a separate Party record. Only import it, never update two
// copies. Worker owns position, interpolation, depot and profession for both
// specialists, just like a builder or other employee.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
enum Phase {
    Outbound,
    Explore,
    Dig(u8),
    Find(u8),
    Return,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Assignment {
    flag: FlagId,
    phase: Phase,
    route: VecDeque<Node>,
    surveys: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Sign {
    kind: u8,
    size: u8,
    expires: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldWork {
    active: BTreeMap<WorkerId, Assignment>,
    signs: BTreeMap<Node, Sign>,
}

#[cfg(test)]
impl FieldWork {
    pub(super) fn sign_count(&self) -> usize {
        self.signs.len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldView {
    pub id: WorkerId,
    pub at: Node,
    pub job: Job,
    pub facing: Direction,
    pub work: Option<(u16, u8)>,
}

impl Assignment {
    fn work(&self) -> Option<(u16, u8)> {
        match self.phase {
            Phase::Dig(i) => Some((3507, i)),
            Phase::Find(i) => Some((3617, i)),
            _ => None,
        }
    }
}

impl Campaign {
    pub(super) fn migrate_field(
        &mut self,
        net: &Network,
        l: &mut Logistics,
    ) -> Result<(), &'static str> {
        if self.parties.is_empty() && self.domain.signs.is_empty() {
            return Ok(());
        }
        if l.field != FieldWork::default() {
            return Err("duplicate survey states");
        }
        for (n, kind) in std::mem::take(&mut self.domain.signs) {
            // The old overlay retained neither age nor amount.
            l.field.signs.insert(
                n,
                Sign {
                    kind,
                    size: 0,
                    expires: expiry(n, l.tick),
                },
            );
        }
        for p in std::mem::take(&mut self.parties) {
            let from = l.store(p.home).position;
            // Do not debit a second worker, reserve the door, or restart the
            // walk from storage. This specialist was already outside.
            let id = l.depart(net, p.home, p.home, from, Duty::Expedition, None);
            let worker = l.workers.get_mut(&id).unwrap();
            worker.job = Job::Geologist;
            if p.trip.at != from {
                worker.motion = None;
                worker.node = p.trip.at;
                worker.facing = p.trip.facing;
            }
            let Some(flag) = net.flag_at(p.flag).filter(|_| !p.back) else {
                l.dismiss(net, id);
                continue;
            };
            let (phase, route) = if p.surveying {
                (Phase::Explore, p.trip.route)
            } else {
                (Phase::Outbound, VecDeque::new())
            };
            l.field.active.insert(
                id,
                Assignment {
                    flag,
                    phase,
                    route,
                    surveys: p.count,
                },
            );
        }
        l.validate_expeditions(net)
    }
}

impl Logistics {
    pub fn expeditions(&self) -> impl Iterator<Item = FieldView> + '_ {
        self.field.active.iter().map(|(&id, a)| {
            let w = &self.workers[&id];
            FieldView {
                id,
                at: w.node,
                job: w.job,
                facing: w.facing,
                work: a.work(),
            }
        })
    }

    pub(crate) fn field_pose(&self, id: WorkerId) -> Option<crate::assets::PoseStep> {
        let (entry, pose) = self.field.active.get(&id)?.work()?;
        self.works.scripts.geology[usize::from(entry == 3617)]
            .get(usize::from(pose))
            .copied()
    }

    pub fn signs_at(&self, n: Node) -> Option<(u8, u8)> {
        let s = self.field.signs.get(&n)?;
        Some((s.kind, s.size))
    }

    fn field_target(&self, net: &Network, at: Node, job: Job) -> Result<FlagId, &'static str> {
        let flag = net
            .flag_at(at)
            .filter(|&f| {
                net.flag(f)
                    .is_some_and(|j| j.position == at && j.flag.owner == self.depot.owner)
            })
            .ok_or("Keine eigene Fahne")?;
        if net.queries().owner(at) != Some(self.depot.owner) {
            return Err("Kein eigenes Land");
        }
        if !matches!(job, Job::Geologist | Job::Scout) {
            return Err("Unbekannter Auftrag");
        }
        Ok(flag)
    }

    pub fn can_expedition(&self, net: &Network, at: Node, job: Job) -> Result<(), &'static str> {
        // ACTIVITYWIN suppresses both controls on a ready depot's flag.
        // Old F5 replay orders can still target that flag through expedition.
        let flag = self.field_target(net, at, job)?;
        if self.controls_store(flag) {
            return Err("Lagerfahne");
        }
        Ok(())
    }

    pub(crate) fn expedition(
        &mut self,
        net: &Network,
        at: Node,
        job: Job,
    ) -> Result<(), &'static str> {
        let flag = self.field_target(net, at, job)?;
        self.field_orders.push_back((flag, job));
        Ok(())
    }

    // ACTIVITYWIN submits a figure order. Only ORDERS::DoFigure can
    // turn it into a worker, and only on a successful physical departure.
    pub(in crate::logistics) fn dispatch_field_orders(&mut self, net: &Network) {
        if self.field_orders.is_empty() {
            return;
        }
        let mut pending = std::mem::take(&mut self.field_orders);
        let mut blocked = BTreeSet::new();
        pending.retain(|&(flag, job)| {
            if blocked.contains(&(flag, job as usize)) {
                return true;
            }
            let Some(j) = net.flag(flag) else {
                return false;
            };
            if self.field_target(net, j.position, job) != Ok(flag) {
                return false;
            }
            let hire = if job == Job::Scout && self.computer_scouts {
                self.scout_source(net, flag)
            } else {
                self.hiring(net, flag, job)
            };
            match hire {
                Ok(source) => self.send_specialist(net, source, flag, job),
                Err(HireError::DoorBusy) => {
                    blocked.insert((flag, job as usize));
                    return true;
                }
                // A flag order with no eligible source lapses at resolution.
                Err(HireError::NoPath | HireError::Unavailable) => {}
            }
            false
        });
        self.field_orders = pending;
    }

    fn send_specialist(&mut self, net: &Network, source: FlagId, flag: FlagId, job: Job) {
        #[cfg(test)]
        if job == Job::Scout {
            evaluation::event(
                self.depot.owner,
                self.tick,
                "scout",
                net.flag(flag).unwrap().position,
                usize::from(self.store(source).stock.workers[job as usize] == 0),
            );
        }
        self.take_employee(source, job);
        let id = self.send_from(net, source, Duty::Expedition, None);
        self.workers.get_mut(&id).unwrap().job = job;
        #[cfg(test)]
        if job == Job::Geologist {
            evaluation::event(
                self.depot.owner,
                self.tick,
                "geologist",
                net.flag(flag).unwrap().position,
                id.0 as usize,
            );
        }
        self.field.active.insert(
            id,
            Assignment {
                flag,
                phase: Phase::Outbound,
                route: VecDeque::new(),
                surveys: 0,
            },
        );
    }

    pub(in crate::logistics) fn validate_expeditions(
        &self,
        net: &Network,
    ) -> Result<(), &'static str> {
        let world = net.base.world;
        if !self.prospect.valid(world, self.tick) {
            return Err("invalid survey memory");
        }
        if self.field_orders.iter().any(|&(f, job)| {
            !matches!(job, Job::Geologist | Job::Scout)
                || net.flag(f).is_none_or(|j| j.flag.owner != self.depot.owner)
        }) {
            return Err("invalid pending expedition order");
        }
        if self.field.signs.iter().any(|(&n, s)| {
            n != world.wrap(n)
                || s.kind > 5
                || s.size > if s.kind < 4 { 2 } else { 0 }
                || s.expires <= self.tick
                || s.expires > expiry(n, self.tick)
        }) {
            return Err("invalid survey sign");
        }
        let roster = self
            .workers
            .iter()
            .filter(|(_, w)| w.duty == Duty::Expedition)
            .map(|(&id, _)| id);
        if !roster.eq(self.field.active.keys().copied()) {
            return Err("inconsistent expedition roster");
        }
        for (id, a) in &self.field.active {
            let w = &self.workers[id];
            let mut last = w.node;
            // Combat can remove a flag after this tick's field pass. Its
            // ID is never reused. The next pass dismisses the specialist
            // before looking up the destination or advancing the script.
            if !net.allocated_flag(a.flag)
                || net.flag(a.flag).is_some_and(|j| j.flag.owner != w.owner)
                || !matches!(w.job, Job::Geologist | Job::Scout)
                || w.cargo.is_some()
                || w.pickup.is_some()
                || w.entering.is_some()
                || w.goal.is_some()
                || !w.path.is_empty()
                || w.walk.is_some_and(|(r, _)| {
                    a.phase != Phase::Outbound
                        || net.road(r).is_some_and(|s| {
                            s.kind != Kind::Land || net.offset(r, w.node).is_none()
                        })
                })
                || a.surveys > 15
                || (a.surveys == 15 && !matches!(a.phase, Phase::Find(_) | Phase::Return))
                || (a.surveys == 0 && matches!(a.phase, Phase::Find(_)))
                || (w.job == Job::Scout && (a.surveys != 0 || a.work().is_some()))
                || matches!(a.phase, Phase::Dig(93..) | Phase::Find(19..))
                || (a.work().is_some() && w.motion.is_some())
                || (!matches!(a.phase, Phase::Explore | Phase::Return) && !a.route.is_empty())
                || a.route.len() > FIELD_LIMIT
                || !a.route.iter().all(|&n| {
                    let adjacent = heading(world, last, n).is_some();
                    last = n;
                    adjacent
                })
            {
                return Err("invalid field expedition");
            }
        }
        Ok(())
    }
}

// Grow decrements a sign's counter on that map row's turn, deleting it
// on the visit after zero. Reuse the grain scheduler's 256 row cycle.
fn expiry(n: Node, tick: u64) -> u64 {
    fields::next_growth(n.y, tick) + 12 * fields::FIELD_PERIOD
}

fn result(terrain: crate::world::Terrain, resource: u8) -> (u8, u8) {
    let count = resource & 7;
    let kind = if terrain.mountain() {
        match resource & 0xf8 {
            0x48 => 0,
            0x50 => 1,
            0x40 => 2,
            0x58 => 3,
            _ => 5,
        }
    } else if (terrain.meadow() || terrain.0 == [crate::world::Ground::Desert; 6])
        && resource & 0xf8 == 0x20
    {
        4
    } else {
        5
    };
    if count == 0 {
        (5, 0)
    } else if kind >= 4 {
        (kind, 0)
    } else {
        (kind, ((count - 1) / 2).min(2))
    }
}

fn heading(w: &World, from: Node, to: Node) -> Option<Direction> {
    Direction::ALL
        .into_iter()
        .find(|&d| w.neighbour(from, d) == to)
}

fn pass(net: &Network, from: Node, d: Direction, to: Node) -> bool {
    let q = net.queries();
    q.terrain(from).edge(d).walk && !net.base.world.blocked(to) && q.can_pass(to)
}

fn sign_site(net: &Network, n: Node) -> bool {
    let q = net.queries();
    net.flag_at(n).is_none() && q.object(n) & 0xfc00 != 0xc400 && q.can_pass(n)
}

// Two opposite scout destinations can be 30 steps apart. Leave room for
// detours, and stop once the requested targets are accounted for.
const FIELD_LIMIT: usize = 48;
fn reachable(net: &Network, start: Node, destinations: &[Node]) -> BTreeMap<Node, Node> {
    #[cfg(test)]
    let mut audit = crate::profile::search("survey", (start, destinations));
    // Unlike a logger's final step, every survey step, including the
    // target, must pass the occupancy check. A disconnected candidate
    // must not force a full traversal after all reachable ones were found.
    let q = net.queries();
    let mut pending: BTreeSet<_> = destinations
        .iter()
        .copied()
        .filter(|&n| n != start && q.can_approach(start, n))
        .collect();
    let mut parents = BTreeMap::from([(start, start)]);
    let mut queue = VecDeque::from([(start, 0)]);
    while !pending.is_empty() {
        let Some((n, dist)) = queue.pop_front() else {
            break;
        };
        #[cfg(test)]
        if let Some(a) = &mut audit {
            a.nodes += 1;
        }
        if dist == FIELD_LIMIT {
            break;
        }
        for d in Direction::ALL {
            let next = net.base.world.neighbour(n, d);
            if parents.contains_key(&next) || !pass(net, n, d, next) {
                continue;
            }
            parents.insert(next, n);
            pending.remove(&next);
            queue.push_back((next, dist + 1));
        }
    }
    #[cfg(test)]
    if let Some(a) = &mut audit {
        a.hit = destinations.iter().any(|n| parents.contains_key(n));
    }
    parents
}

fn trace(parents: &BTreeMap<Node, Node>, mut to: Node) -> VecDeque<Node> {
    let mut route = VecDeque::new();
    while parents[&to] != to {
        route.push_front(to);
        to = parents[&to];
    }
    route
}

impl Logistics {
    fn choose_field_goal(
        &self,
        net: &Network,
        w: &Worker,
        center: Node,
        campaign: Option<&Campaign>,
        rng: &mut GameplayRng,
    ) -> Option<VecDeque<Node>> {
        let world = net.base.world;
        let scout = w.job == Job::Scout;
        let (radius, limit) = if scout { (15, 3) } else { (12, 20) };
        let layer = world.get(Layer::Continent, center);
        let reserved: BTreeSet<_> = self
            .field
            .active
            .iter()
            .filter_map(|(id, a)| {
                let actor = &self.workers[id];
                (actor.job == w.job && matches!(a.phase, Phase::Explore | Phase::Dig(_)))
                    .then_some(a.route.back().copied().unwrap_or(actor.node))
            })
            .collect();
        let mut candidates: Vec<_> = fields::nearby(world, center, radius)
            .filter(|&n| {
                if n == center || reserved.contains(&n) || world.get(Layer::Continent, n) != layer {
                    return false;
                }
                if scout {
                    let seen = campaign.map_or_else(|| self.scout_seen(world, n), |c| c.seen(n));
                    !seen && net.queries().can_pass(n)
                } else {
                    !self.field.signs.contains_key(&n) && sign_site(net, n)
                }
            })
            .take(limit)
            .collect();
        if candidates.is_empty() {
            return None;
        }
        let parents = reachable(net, w.node, &candidates);
        candidates.retain(|n| parents.contains_key(n));
        if candidates.is_empty() {
            return None;
        }
        let pick = usize::from(rng.draw()) % candidates.len();
        Some(trace(&parents, candidates[pick]))
    }

    fn survey_result(
        &mut self,
        net: &mut Network,
        n: Node,
        campaign: Option<&mut Campaign>,
    ) -> bool {
        if !sign_site(net, n) || self.field.signs.contains_key(&n) {
            return false;
        }
        let q = net.queries();
        let resource = q.resource(n);
        let (kind, size) = result(q.terrain(n), resource);
        if q.object(n) == crate::world::SMALL_STONES {
            net.set_object(n, 0);
        }
        self.field.signs.insert(
            n,
            Sign {
                kind,
                size,
                expires: expiry(n, self.tick),
            },
        );
        self.prospect.report(n, kind, size, self.tick);
        #[cfg(test)]
        evaluation::event(
            self.depot.owner,
            self.tick,
            "sign",
            n,
            usize::from(kind) * 3 + usize::from(size),
        );
        if kind == 5 {
            return false;
        }
        let first = !fields::nearby(net.base.world, n, 4)
            .any(|p| self.field.signs.get(&p).is_some_and(|s| s.kind == kind));
        if first && self.depot.owner == 0 {
            self.mailbox
                .located(self.tick, crate::logistics::mail::Notice::Found(kind), n);
        }
        if let Some(c) = campaign {
            c.found.insert(resource & 0xf8);
            if first {
                c.signals += 1;
            }
        }
        true
    }

    fn field_step(
        &mut self,
        net: &mut Network,
        w: &mut Worker,
        a: &mut Assignment,
        mut campaign: Option<&mut Campaign>,
        rng: &mut GameplayRng,
    ) -> bool {
        let world = net.base.world;
        #[cfg(test)]
        let _role = crate::profile::role(w.job);
        let center = net.flag(a.flag).unwrap().position;
        let at = w.node;
        if a.phase == Phase::Outbound {
            if at != center {
                self.travel_to(net, w, a.flag);
                return w.waiting != Some(Wait::Disconnected);
            }
            w.walk = None;
            if w.job == Job::Geologist && a.surveys == 0 {
                self.prospect.arrive(net, center, self.depot.owner);
            }
        }

        // Walking is delegated to the ordinary worker interpolation. Never
        // advance a script in the host or consume a discovery twice on load.
        if let Some(&next) = a.route.front() {
            if let Some(dir) = heading(world, at, next).filter(|&d| pass(net, at, d, next)) {
                a.route.pop_front();
                self.walk(net, w, dir, false);
                if w.job == Job::Scout {
                    let disk = || std::iter::once(next).chain(fields::nearby(world, next, 4));
                    #[cfg(test)]
                    let gained = disk()
                        .filter(|&n| {
                            campaign
                                .as_ref()
                                .map_or_else(|| !self.scout_seen(world, n), |c| !c.seen(n))
                        })
                        .count();
                    if self.computer_scouts || campaign.is_none() {
                        self.works.revealed.extend(disk());
                    }
                    if let Some(c) = campaign {
                        c.contacts |= c.domain.reveal(net, disk());
                    }
                    #[cfg(test)]
                    if gained > 0 {
                        evaluation::event(self.depot.owner, self.tick, "scout_sight", next, gained);
                    }
                }
                return true;
            }
            // Something now occupies the next step. Plan again from here.
            a.route.clear();
            if a.phase == Phase::Explore {
                a.phase = Phase::Outbound;
            }
        }

        match a.phase {
            Phase::Return if at == center => return false,
            Phase::Explore if w.job == Job::Geologist => {
                if sign_site(net, at)
                    && !self.field.signs.contains_key(&at)
                    && self.workers.values().all(|other| other.node != at)
                {
                    a.phase = Phase::Dig(0);
                    return true;
                }
                a.surveys += 1;
            }
            Phase::Dig(i) if i < 92 => {
                a.phase = Phase::Dig(i + 1);
                return true;
            }
            Phase::Dig(_) => {
                a.surveys += 1;
                if self.survey_result(net, at, campaign.as_deref_mut()) {
                    a.phase = Phase::Find(0);
                    return true;
                }
            }
            Phase::Find(i) if i < 18 => {
                a.phase = Phase::Find(i + 1);
                return true;
            }
            _ => {}
        }

        if a.phase != Phase::Return && a.surveys < 15 {
            if let Some(route) = self.choose_field_goal(net, w, center, campaign.as_deref(), rng) {
                a.route = route;
                a.phase = Phase::Explore;
                return true;
            }
        }
        if at == center {
            return false;
        }
        let parents = reachable(net, at, &[center]);
        if !parents.contains_key(&center) {
            return false;
        }
        a.phase = Phase::Return;
        a.route = trace(&parents, center);
        true
    }

    pub(crate) fn advance_field(
        &mut self,
        net: &mut Network,
        mut campaign: Option<&mut Campaign>,
        rng: &mut GameplayRng,
    ) {
        self.field
            .signs
            .retain(|&n, s| s.expires > self.tick && sign_site(net, n));
        let ids: Vec<_> = self.field.active.keys().copied().collect();
        for id in ids {
            let a = &self.field.active[&id];
            let Some(w) = self.workers.get(&id).filter(|w| w.duty == Duty::Expedition) else {
                self.field.active.remove(&id);
                continue;
            };
            // A deleted flag must not be mistaken for a newly placed flag at
            // the same node. This check also covers an animation in progress.
            if net.flag(a.flag).is_none_or(|j| j.flag.owner != w.owner) {
                self.field.active.remove(&id);
                self.dismiss(net, id);
                continue;
            }
            if w.motion.is_some() {
                continue;
            }
            let mut a = self.field.active.remove(&id).unwrap();
            let mut w = self.workers.remove(&id).unwrap();
            self.release(&w);
            let keep = self.field_step(net, &mut w, &mut a, campaign.as_deref_mut(), rng);
            self.workers.insert(id, w);
            if keep {
                self.field.active.insert(id, a);
            } else {
                self.dismiss(net, id);
            }
        }
    }
}

#[cfg(test)]
mod tests;
