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
    pub(super) fields: BTreeSet<Node>,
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
        Self {
            sources,
            fields: grid::reserved(net.base.world, l),
        }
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
    farm: bool,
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
        farm: bool,
    ) -> Option<(FlagId, Vec<Direction>)> {
        self.find(
            net,
            l,
            service,
            Goal {
                gate,
                farm,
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
        if !grid::intersection(w, l, to)
            || q.owner(to) != Some(owner)
            || net.road_at(to).is_some()
            || service.fields.contains(&to)
        {
            return None;
        }
        let accepts = |f| {
            goal.source
                .map_or_else(|| service.served(net, f), |src| src == f)
        };
        let inside =
            |n| service.fields.contains(&n) || (goal.farm && grid::interior(w, to).any(|p| p == n));
        // A search vertex is a possible *flag*, never a single road tile.
        // Test in build order, including both intermediate ownership and
        // the ability to place the next junction. No diagonal fallback.
        let open = |from, d| {
            let mid = w.neighbour(from, d);
            q.owner(from) == Some(owner)
                && q.owner(mid) == Some(owner)
                && !inside(from)
                && !inside(mid)
                && grid::intersection(w, l, from)
                && net.road_at(from).is_none()
                && (net.flag_at(from).is_some() || net.check_site(owner, from).is_ok())
                && q.road_step(from, d, Road::Land, owner)
                && q.road_step(mid, d, Road::Land, owner)
        };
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
        let mut queue = VecDeque::from([(to, 0usize)]);
        let mut toward = BTreeMap::new();
        let mut cut = Cut::default();
        let mut best = None;
        let mut short = false;
        while let Some((n, depth)) = queue.pop_front() {
            if best.is_some_and(|(score, _)| depth >= score) {
                break;
            }
            #[cfg(test)]
            if let Some(a) = &mut audit {
                a.nodes += 1;
            }
            for d in grid::AXES {
                let from = grid::pair(w, n, d);
                let step = d.opposite();
                if from == to
                    || toward.contains_key(&from)
                    || if recovery {
                        depth * 2 >= RECOVERY_RANGE
                    } else {
                        territory::distance(w, from, to) > RADIUS as i32
                    }
                {
                    continue;
                }
                if !open(from, step) {
                    cut.edges.push((from, step));
                    continue;
                }
                toward.insert(from, step);
                let Some(f) = net.flag_at(from) else {
                    queue.push_back((from, depth + 1));
                    continue;
                };
                if !accepts(f) {
                    cut.flags.push(f);
                    continue;
                }
                // A shortage can clear without a topology change. Never memoize it as a cut.
                if service.spare(net, f) < depth + 1 {
                    short = true;
                    continue;
                }
                let penalty = l.slots(f).iter().flatten().count().saturating_sub(5);
                let score = depth + 1 + penalty;
                if best.is_none_or(|(old, _)| score < old) {
                    best = Some((score, from));
                }
            }
        }
        if let Some((_, origin)) = best {
            let mut at = origin;
            let mut sides = Vec::new();
            while at != to {
                let step = toward[&at];
                sides.push(step);
                at = grid::pair(w, at, step);
            }
            #[cfg(test)]
            if let Some(mut a) = audit {
                a.hit = true;
            }
            return Some((origin, sides));
        }
        if !recovery && !short {
            cut.edges.retain(|(n, _)| !toward.contains_key(n));
            if self.failed.len() >= CACHE_SIZE {
                self.failed.pop_first();
            }
            self.failed.insert(goal, cut);
        }
        None
    }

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
        let src = net.flag_at(at).unwrap();
        let joined = grid::join(net, l, src, &path, target, service.spare(net, src));
        #[cfg(test)]
        if joined {
            evaluation::event(
                l.depot.owner,
                l.tick,
                "repair_branch",
                goal.gate,
                2 * path.len(),
            );
        }
        joined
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
                    farm: false,
                    source: None,
                };
                if let Some((src, path)) = self.find(net, l, service, goal) {
                    if grid::join(net, l, src, &path, f, service.spare(net, src)) {
                        #[cfg(test)]
                        evaluation::event(owner, l.tick, "reconnect", gate, path.len() * 2);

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
                    farm: false,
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
                            farm: false,
                            source: Some(f),
                        };
                        if let Some((_, path)) = self.find(net, l, service, goal) {
                            if path.len() * 2 + 3 <= cost
                                && grid::join(net, l, f, &path, target, spare)
                            {
                                #[cfg(test)]
                                evaluation::event(owner, l.tick, "bypass", start, path.len() * 2);
                                return true;
                            }
                        }
                    }
                }
            }
        }
        false
    }
}

#[test]
fn unchanged_cut_skips_the_flood_and_a_new_border_reopens_it() {
    crate::logistics::campaign::tests::synthetic(|net, l, _| {
        l.depot.stock.workers[HELPER] = 2;
        let origin = net.flag(l.depot.flag).unwrap().position;
        let gate = Node {
            x: origin.x + 4,
            ..origin
        };
        let goal = Goal {
            gate,
            farm: false,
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
        assert_eq!(reopened, (l.depot.flag, vec![Direction::East; 2]));
        assert_eq!(
            Searches::default().find(net, l, &service, goal),
            Some(reopened)
        );
    });
}

#[test]
fn isolated_post_needs_a_full_crew_and_cannot_branch_off_grid() {
    crate::logistics::campaign::tests::synthetic(|net, l, _| {
        let origin = net.flag(l.depot.flag).unwrap().position;
        let at = |x| Node {
            x: origin.x + x,
            ..origin
        };
        let owner = l.depot.owner;
        let Change::Placed(target) = l.edit(net, owner, Edit::Place(at(4))).unwrap() else {
            panic!()
        };
        let mut queries = Searches::default();
        for helpers in [1, 2] {
            l.depot.stock.workers[HELPER] = helpers;
            let service = Service::new(net, l);
            let goal = Goal {
                gate: at(4),
                farm: false,
                source: None,
            };
            assert_eq!(
                queries.recover(net, l, &service, goal, target),
                helpers == 2
            );
            assert_eq!(net.counts(), if helpers == 1 { (2, 0) } else { (3, 2) });
        }
        assert_eq!(l.needed.len(), 2);
        let Change::Placed(off) = l.edit(net, owner, Edit::Place(at(-3))).unwrap() else {
            panic!()
        };
        l.depot.stock.workers[HELPER] = 20;
        let service = Service::new(net, l);
        let goal = Goal {
            gate: at(-3),
            farm: false,
            source: None,
        };
        assert!(!queries.recover(net, l, &service, goal, off));
        assert_eq!(net.counts(), (4, 2));
    });
}

#[test]
fn blocked_intersection_takes_a_whole_cell_detour_or_nothing() {
    crate::logistics::campaign::tests::synthetic(|net, l, _| {
        let owner = l.depot.owner;
        let home = l.depot.flag;
        let w = net.base.world;
        let blocked = grid::pair(w, net.flag(home).unwrap().position, Direction::East);
        let gate = grid::pair(w, blocked, Direction::East);
        net.state.claims.insert(blocked, 6);
        let Change::Placed(target) = l.edit(net, owner, Edit::Place(gate)).unwrap() else {
            panic!()
        };
        let goal = Goal {
            gate,
            farm: false,
            source: Some(home),
        };
        let mut search = Searches::default();
        l.depot.stock.workers[HELPER] = 3;
        assert!(!search.recover(net, l, &Service::new(net, l), goal, target));
        assert_eq!(net.counts(), (2, 0));
        l.depot.stock.workers[HELPER] = 4;
        assert!(search.recover(net, l, &Service::new(net, l), goal, target));
        assert_eq!(net.counts(), (5, 4));
        assert!(net.flag_at(blocked).is_none());
        assert_eq!(l.needed.len(), 4);
    });
}
