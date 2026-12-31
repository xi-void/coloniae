//! Use the settlement's live freight graph. A flag with occupied exits
//! may still be on the wrong side of a cut.
use super::*;
use std::cmp::Reverse;

const REPAIRS: usize = 2;
const RADIUS: usize = 16;
const RECOVERY_RANGE: usize = 24;
const CACHE_SIZE: usize = 64;
#[cfg(test)]
pub(super) const MAX_VISITS: usize = (TRIALS + REPAIRS + 1) * (1 + 3 * RADIUS * (RADIUS + 1))
    + (1 + 3 * RECOVERY_RANGE * (RECOVERY_RANGE + 1));

// A legal foundation needs both tiles. A cut with a friendly flag
// remains a repair job, even when the current flood has no solution.
pub(super) fn lost_gate(net: &Network, l: &Logistics, b: &Building) -> bool {
    let gate = net.flag(b.flag).unwrap().position;
    net.queries().owner(gate) != Some(l.depot.owner)
}

// Every walking component is also freight-connected. A staffed ferry
// can carry goods but cannot bring a land carrier or builder across.
pub(super) struct Service {
    sources: BTreeMap<usize, usize>,
}

impl Service {
    pub(super) fn new(net: &Network, l: &Logistics) -> Self {
        let mut sources = BTreeMap::new();
        for d in l.depots() {
            *sources.entry(net.walk_component(d.flag)).or_default() +=
                usize::from(d.stock.helpers());
        }
        for &r in &l.needed {
            let segment = net.road(r).unwrap();
            if let Some(n) = sources.get_mut(&net.walk_component(segment.from)) {
                *n = usize::saturating_sub(*n, 1);
            }
        }
        Self { sources }
    }

    fn served(&self, net: &Network, f: FlagId) -> bool {
        self.sources.contains_key(&net.walk_component(f))
    }

    pub(super) fn spare(&self, net: &Network, f: FlagId) -> usize {
        self.sources
            .get(&net.walk_component(f))
            .copied()
            .unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Goal {
    gate: Node,
    house: Option<Node>,
    // None accepts any junction served by a depot.
    source: Option<FlagId>,
}

// A failed flood proves a cut. As long as its boundary is closed and
// none of the encountered flags qualifies, changes inside can only shrink
// the reachable set. Test the actual edge predicates, including ownership
// and harvestable obstacles, even without a topology revision.
#[derive(Clone, Debug, Default)]
struct Cut {
    edges: Vec<(Node, Direction)>,
    flags: Vec<FlagId>,
}

// Pure negative memo. Hits and misses occupy exactly the same proposal
// slot. Restoring cold cannot move the cursor or change an order.
#[derive(Clone, Debug, Default)]
pub(super) struct Searches {
    revision: u64,
    failed: BTreeMap<Goal, Cut>,
    #[cfg(test)]
    floods: usize,
}

impl PartialEq for Searches {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Searches {}

impl Searches {
    pub(super) fn access(
        &mut self,
        net: &Network,
        l: &Logistics,
        service: &Service,
        gate: Node,
        house: Node,
    ) -> Option<(FlagId, Vec<Direction>)> {
        self.find(
            net,
            l,
            service,
            Goal {
                gate,
                house: Some(house),
                source: None,
            },
        )
    }

    fn find(
        &mut self,
        net: &Network,
        l: &Logistics,
        service: &Service,
        goal: Goal,
    ) -> Option<(FlagId, Vec<Direction>)> {
        let (at, path) = self.scan(net, l, service, goal, false)?;
        Some((net.flag_at(at)?, path))
    }

    fn scan(
        &mut self,
        net: &Network,
        l: &Logistics,
        service: &Service,
        goal: Goal,
        recovery: bool,
    ) -> Option<(Node, Vec<Direction>)> {
        let owner = l.depot.owner;
        let q = net.queries();
        let w = net.base.world;
        let to = goal.gate;
        let accepts = |f| {
            goal.source
                .map_or_else(|| service.served(net, f), |src| src == f)
        };
        let open =
            |from, d| q.owner(from) == Some(owner) && q.road_step(from, d, Road::Land, owner);
        if self.revision != net.revision() {
            self.failed.clear();
            self.revision = net.revision();
        }
        if !recovery
            && self.failed.get(&goal).is_some_and(|cut| {
                !cut.flags.iter().any(|&f| accepts(f))
                    && !cut.edges.iter().any(|&(n, d)| open(n, d))
            })
        {
            return None;
        }
        if !recovery {
            self.failed.remove(&goal);
        }
        #[cfg(test)]
        {
            self.floods += 1;
        }
        #[cfg(test)]
        let mut audit = crate::profile::search("ai_road", (owner, to, goal.source));
        // Search backwards, testing every step in construction order. Use
        // a complete disk so a budget interruption never becomes a cut.
        let mut queue = VecDeque::from([(to, 0usize)]);
        let mut toward = BTreeMap::new();
        let mut cut = Cut::default();
        let mut best = None;
        while let Some((n, depth)) = queue.pop_front() {
            if (recovery && depth >= RECOVERY_RANGE)
                || best.is_some_and(|(score, _)| depth >= score)
            {
                break;
            }
            #[cfg(test)]
            if let Some(a) = &mut audit {
                a.nodes += 1;
            }
            for d in Direction::ALL {
                let from = w.neighbour(n, d);
                let step = d.opposite();
                if Some(from) == goal.house
                    || from == to
                    || toward.contains_key(&from)
                    || (!recovery
                        && depth >= RADIUS
                        && territory::distance(w, from, to) > RADIUS as i32)
                {
                    continue;
                }
                if !open(from, step) {
                    cut.edges.push((from, step));
                    continue;
                }
                toward.insert(from, step);
                let f = net.flag_at(from);
                let penalty = if let Some(flag) = f {
                    if !accepts(flag) {
                        cut.flags.push(flag);
                        continue;
                    }
                    // Prefer a short detour around a congested junction.
                    l.slots(flag).iter().flatten().count().saturating_sub(5)
                } else if let Some(id) = recovery.then(|| net.road_at(from)).flatten() {
                    // A branch costs another carrier for the split. Only
                    // consider a served land segment with both helpers.
                    let road = net.road(id)?;
                    if road.kind != Kind::Land
                        || service.spare(net, road.from) < 2
                        || net.check_site(owner, from).is_err()
                    {
                        continue;
                    }
                    3
                } else {
                    queue.push_back((from, depth + 1));
                    continue;
                };
                let score = depth + 1 + penalty;
                if best.is_none_or(|(old, _)| score < old) {
                    best = Some((score, from));
                }
            }
        }
        if let Some((_, origin)) = best {
            let mut at = origin;
            let mut steps = Vec::new();
            while at != to {
                let step = toward[&at];
                steps.push(step);
                at = w.neighbour(at, step);
            }
            #[cfg(test)]
            if let Some(mut a) = audit {
                a.hit = true;
            }
            return Some((origin, steps));
        }
        if recovery {
            return None;
        }
        cut.edges.retain(|(n, _)| !toward.contains_key(n));
        if self.failed.len() >= CACHE_SIZE {
            self.failed.pop_first();
        }
        self.failed.insert(goal, cut);
        None
    }

    // A cut may leave a post beside a road but boxed out of every
    // existing junction. Preflight the split AND connection before
    // changing the road or displacing its carrier.
    fn recover(
        &mut self,
        net: &mut Network,
        l: &mut Logistics,
        service: &Service,
        goal: Goal,
        target: FlagId,
    ) -> bool {
        let Some((at, path)) = self.scan(net, l, service, goal, true) else {
            return false;
        };
        let owner = l.depot.owner;
        let src = if let Some(id) = net.flag_at(at) {
            if service.spare(net, id) == 0 || link(net, owner, id, &path, target).is_none() {
                return false;
            }
            id
        } else {
            let mut trial = Network {
                base: net.base,
                state: net.state.clone(),
            };
            let Ok(Change::Placed(id)) = trial.apply(owner, Edit::Place(at)) else {
                return false;
            };
            if link(&trial, owner, id, &path, target).is_none() {
                return false;
            }
            let Ok(Change::Placed(id)) = l.edit(net, owner, Edit::Place(at)) else {
                return false;
            };
            #[cfg(test)]
            evaluation::event(owner, l.tick, "repair_split", at, path.len());
            id
        };
        #[cfg(test)]
        evaluation::event(owner, l.tick, "repair_branch", goal.gate, path.len());
        connect(net, l, src, path);
        true
    }

    pub(super) fn maintain(
        &mut self,
        net: &mut Network,
        l: &mut Logistics,
        service: &Service,
        captured: &BTreeMap<Node, u8>,
        competitive: bool,
        relief: Option<Node>,
    ) -> bool {
        if net.draft().is_some() {
            return false;
        }
        let owner = l.depot.owner;
        if !service.sources.values().any(|&n| n > 0) {
            return false;
        }
        let mut candidates = Vec::new();
        // Keep all possible attachment points of a useful fragment,
        // including empty junctions beyond a blocked workplace gate.
        let mut demand = BTreeMap::new();
        for b in l.buildings() {
            *demand.entry(net.walk_component(b.flag)).or_insert(0usize) +=
                if b.kind.garrison() > 0 && captured.get(&b.position) == Some(&owner) {
                    // A takeover loses its old supply road. Count the
                    // garrison it can support, retaining the rotating repair.
                    3 + usize::from(b.kind.garrison())
                } else if b.stage == Stage::Ready {
                    1
                } else {
                    3
                };
        }
        for (&f, slots) in &l.slots {
            if net.flag(f).is_none() {
                continue;
            }
            *demand.entry(net.walk_component(f)).or_default() += slots.iter().flatten().count();
        }
        for (f, n) in net.junctions() {
            let weight = demand
                .get(&net.walk_component(f))
                .copied()
                .unwrap_or_default();
            if weight > 0 && !service.served(net, f) && net.queries().owner(n) == Some(owner) {
                candidates.push((Reverse(weight), f, n));
            }
        }
        candidates.sort_unstable();
        if !candidates.is_empty() {
            // Reserve the first slot for the largest unmet demand. Rotate
            // the other across every gate, even when the best is boxed in.
            let round = l.tick / 240;
            let (_, isolated, entrance) = candidates[(round / 8) as usize % candidates.len()];
            let others = candidates.len() - 1;
            if others > 0 {
                candidates[1..].rotate_left((l.tick / 240) as usize % others);
            }
            for &(_, f, gate) in candidates.iter().take(REPAIRS) {
                let goal = Goal {
                    gate,
                    house: None,
                    source: None,
                };
                if let Some((src, path)) = self.find(net, l, service, goal) {
                    if service.spare(net, src) > 0 && link(net, owner, src, &path, f).is_some() {
                        #[cfg(test)]
                        evaluation::event(owner, l.tick, "reconnect", gate, path.len());
                        connect(net, l, src, path);
                        return true;
                    }
                }
            }
            // One wider search every eighth review. Rotate independently
            // so that a besieged gate cannot monopolize recovery.
            let urgent = relief
                .and_then(|at| l.building_at(at))
                .filter(|b| !service.served(net, b.flag))
                .and_then(|b| net.flag(b.flag).map(|gate| (b.flag, gate.position)));
            if competitive && (round.is_multiple_of(8) || urgent.is_some()) {
                let (f, gate) = urgent.unwrap_or((isolated, entrance));
                let goal = Goal {
                    gate,
                    house: None,
                    source: None,
                };
                if l.buildings().any(|b| {
                    b.kind.garrison() > 0
                        && b.staffed()
                        && net.walk_component(b.flag) == net.walk_component(f)
                }) && self.recover(net, l, service, goal, f)
                {
                    return true;
                }
            }
        }
        self.relieve(net, l, service)
    }
}

// Group physical waiting loads by next leg. The oldest actual recipient
// is a candidate for a bypass, even when it is a workshop rather than HQ.
#[derive(Default)]
struct Queue {
    count: usize,
    oldest: u64,
    target: Option<FlagId>,
    bulk: bool,
}

impl Searches {
    fn relieve(&mut self, net: &mut Network, l: &mut Logistics, service: &Service) -> bool {
        let mut queues = BTreeMap::<_, Queue>::new();
        for (&f, slots) in &l.slots {
            for id in slots.iter().flatten() {
                let w = &l.wares[id];
                let Some(r) = w.next else { continue };
                if !l.load.staffed(r) || net.road(r).is_none_or(|s| s.kind != Kind::Land) {
                    continue;
                }
                let line = queues.entry((f, r)).or_default();
                line.count += 1;
                let age = l.tick.saturating_sub(w.last_progress);
                if line.target.is_none() || age > line.oldest {
                    line.oldest = age;
                    line.target = Some(w.target);
                }
                line.bulk |=
                    l.management()
                        .policy(w.source, StockItem::Ware(w.material), Policy::Export)
                        && l.depots()
                            .any(|d| d.flag == w.source && l.stock_left(d, w.material) >= 16);
            }
        }
        let Some(((f, r), line)) = queues
            .into_iter()
            .filter(|((_, r), q)| {
                // A transient door burst is not enough. Require either a
                // standing bulk order or sustained pressure on a used road.
                q.bulk || (q.count >= 3 && (q.oldest >= 180 || net.road_age(*r) >= Some(12)))
            })
            .max_by_key(|(key, q)| (q.bulk, q.count, q.oldest, Reverse(*key)))
        else {
            return false;
        };
        let spare = service.spare(net, f);
        if spare == 0 {
            return false;
        }
        let owner = l.depot.owner;
        let target = line.target.unwrap();
        let start = net.flag(f).unwrap().position;
        let segment = net.road(r).unwrap();
        if segment.other(f) != Some(target) && net.flag(target).is_some() {
            let gate = net.flag(target).unwrap().position;
            let direct = territory::distance(net.base.world, start, gate) as usize;
            if direct <= RADIUS && net.queries().owner(gate) == Some(owner) {
                if let Some(old) = net.route(f, target, Mode::Walk).ok().and_then(|s| s.route) {
                    // Price the extra carrier, and avoid spending scarce
                    // large sites for a marginal saving on a minor flow.
                    let cost = old.cost as usize;
                    if cost >= direct + 3 {
                        let goal = Goal {
                            gate,
                            house: None,
                            source: Some(f),
                        };
                        if let Some((_, path)) = self.find(net, l, service, goal) {
                            let mut n = start;
                            let plots = path
                                .iter()
                                .take(path.len() - 1)
                                .filter(|&&d| {
                                    n = net.base.world.neighbour(n, d);
                                    matches!(net.queries().site(n).size, Size::Large | Size::Mine)
                                })
                                .count();
                            if path.len() + 3 + plots <= cost
                                && link(net, owner, f, &path, target).is_some()
                            {
                                #[cfg(test)]
                                evaluation::event(owner, l.tick, "bypass", start, path.len());
                                connect(net, l, f, path);
                                return true;
                            }
                        }
                    }
                }
            }
        }
        let len = segment.steps.len();
        if len < 5 || spare < 2 || (l.donkeys.contains_key(&r) && !line.bulk && line.count < 6) {
            return false;
        }
        // Under sustained one-way pressure, keep an odd remainder on
        // the sending side. For lighter traffic favour fewer handoffs.
        // Price the whole replacement crew while the old carrier returns.
        let legs = (if line.bulk || line.count >= 5 {
            len / 2
        } else {
            len / 3
        })
        .clamp(2, 3)
        .min(spare);
        let mut trial = Network {
            base: net.base,
            state: net.state.clone(),
        };
        let mut flags = Vec::new();
        for i in 1..legs {
            let offset = (len * i).div_ceil(legs);
            let at = segment.nodes[if segment.from == f {
                offset
            } else {
                len - offset
            }];
            if trial.apply(owner, Edit::Place(at)).is_ok() {
                flags.push(at);
            }
        }
        for &at in &flags {
            l.edit(net, owner, Edit::Place(at))
                .expect("preflighted split");
            #[cfg(test)]
            evaluation::event(owner, l.tick, "split", at, len);
        }
        !flags.is_empty()
    }
}

#[test]
fn unchanged_cut_skips_the_flood_and_a_new_border_reopens_it() {
    crate::logistics::campaign::tests::synthetic(|net, l, _| {
        let origin = net.flag(l.depot.flag).unwrap().position;
        let gate = Node {
            x: origin.x + 4,
            ..origin
        };
        let goal = Goal {
            gate,
            house: None,
            source: None,
        };
        let service = Service::new(net, l);
        let mut queries = Searches::default();
        for d in Direction::ALL {
            net.state.claims.insert(gate.adjacent(d), 7);
        }
        let rev = net.revision();
        for _ in 0..40 {
            assert!(queries.find(net, l, &service, goal).is_none());
        }
        assert_eq!(queries.floods, 1);
        let n = gate.adjacent(Direction::West);
        net.state.claims.insert(n, l.depot.owner);
        assert_eq!(net.revision(), rev);
        let reopened = queries.find(net, l, &service, goal).unwrap();
        assert_eq!(queries.floods, 2);
        assert_eq!(reopened, (l.depot.flag, vec![Direction::East; 4]));
        assert_eq!(
            Searches::default().find(net, l, &service, goal),
            Some(reopened)
        );
    });
}

#[test]
fn isolated_post_can_branch_off_a_served_segment_with_two_spare_carriers() {
    crate::logistics::campaign::tests::synthetic(|net, l, _| {
        let start = net.flag(l.depot.flag).unwrap().position;
        let mid = Node {
            x: start.x + 3,
            ..start
        };
        let end = Node {
            x: start.x + 6,
            ..start
        };
        let gate = Node {
            y: start.y + 4,
            ..mid
        };
        let owner = l.depot.owner;
        l.depot.stock.workers[Job::Helper as usize] = 4;
        l.edit(net, owner, Edit::Place(end)).unwrap();
        connect(net, l, l.depot.flag, vec![Direction::East; 6]);
        let Change::Placed(target) = l.edit(net, owner, Edit::Place(gate)).unwrap() else {
            panic!()
        };
        // Only the interior of the served road faces the enclave.
        for n in fields::nearby(net.base.world, gate, 6) {
            if n.y > mid.y && (n.x != mid.x || n.y > gate.y) {
                net.state.claims.insert(n, 7);
            }
        }
        let goal = Goal {
            gate,
            house: None,
            source: None,
        };
        let mut queries = Searches::default();
        for helpers in [1, 2] {
            l.depot.stock.workers[Job::Helper as usize] = helpers + l.needed.len() as u16;
            let service = Service::new(net, l);
            assert!(queries.find(net, l, &service, goal).is_none());
            assert_eq!(
                queries.recover(net, l, &service, goal, target),
                helpers == 2
            );
            assert_eq!(net.junctions().count(), if helpers == 2 { 4 } else { 3 });
            assert_eq!(
                net.walk_component(l.depot.flag) == net.walk_component(target),
                helpers == 2
            );
        }
    });
}
