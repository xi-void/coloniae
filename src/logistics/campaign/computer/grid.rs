//! The HQ entrance fixes the phase, including beyond a warehouse or a
//! territorial cut. A direction in a plan always denotes a whole side.
use super::*;
use Direction::*;

pub(super) const AXES: [Direction; 4] = [East, NorthEast, West, SouthWest];
const WINDOW: usize = 16;
// Extra links leave a crew for connecting and staffing a new workshop.
const RESERVE: usize = 4;
const PERIMETER: [Direction; 8] = [
    West, West, NorthEast, NorthEast, East, East, SouthWest, SouthWest,
];

pub(super) fn pair(w: &World, n: Node, d: Direction) -> Node {
    w.neighbour(w.neighbour(n, d), d)
}

// In odd-row storage two NE steps are (+1,-2). Use the original
// headquarters position even after the headquarters itself is lost.
fn aligned(origin: Node, gate: Node) -> bool {
    let rows = gate.y - origin.y;
    rows % 2 == 0 && (gate.x - origin.x + rows / 2) % 2 == 0
}

pub(super) fn intersection(w: &World, l: &Logistics, gate: Node) -> bool {
    aligned(w.neighbour(l.depot.position, SouthEast), gate)
}

// Farm entrance at the SE corner. The house and its extra three
// footprint tiles all lie strictly inside the perimeter.
pub(super) fn interior(w: &World, gate: Node) -> impl Iterator<Item = Node> + '_ {
    let mut row = gate;
    (0..3).flat_map(move |_| {
        row = w.neighbour(row, NorthEast);
        let mut p = row;
        (0..3).map(move |_| {
            p = w.neighbour(p, West);
            p
        })
    })
}

// Derived from real foundations. No second ownership map or save state.
pub(super) fn reserved(w: &World, l: &Logistics) -> BTreeSet<Node> {
    l.buildings()
        .filter(|b| b.kind == BuildingKind::Farm)
        .flat_map(|b| interior(w, w.neighbour(b.position, SouthEast)))
        .collect()
}

pub(super) fn farm_plot(net: &Network, owner: u8, gate: Node) -> bool {
    let q = net.queries();
    let w = net.base.world;
    if !interior(w, gate).all(|n| q.owner(n) == Some(owner) && !q.site(n).road_blocked) {
        return false;
    }
    let mut n = gate;
    for d in PERIMETER {
        if q.owner(n) != Some(owner)
            || q.owner(w.neighbour(n, d)) != Some(owner)
            || (net.flag_at(n).is_none()
                && (net.road_at(n).is_some() || net.check_site(owner, n).is_err()))
        {
            return false;
        }
        let existing = net.flag_at(n).and_then(|f| net.flag(f)?.exits[d as usize]);
        if existing.is_none() && !q.road_step(n, d, Road::Land, owner) {
            return false;
        }
        n = pair(w, n, d);
    }
    true
}

// Only rank already aligned plots. Prefer using existing junctions
// and filling gaps between rows to starting another long branch.
pub(super) fn fit(net: &Network, origin: FlagId, gate: Node) -> i32 {
    let w = net.base.world;
    let local = |f| net.walk_component(f) == net.walk_component(origin);
    let neighbors = AXES
        .into_iter()
        .filter(|&d| net.flag_at(pair(w, gate, d)).is_some_and(local))
        .count();
    24 * i32::from(net.flag_at(gate).is_some_and(local)) + 12 * neighbors.min(2) as i32
}

// Preflight the exact sequence on a disposable topology. Each step pair
// joins two flags that already exist. Never build a long segment, even
// temporarily. An automatic split of another road is not a valid join.
#[derive(Default)]
pub(super) struct Plan {
    edits: Vec<Edit>,
    carriers: usize,
}

impl Plan {
    fn edit(&mut self, view: &mut Network, owner: u8, order: Edit) -> Option<Change> {
        let change = view.apply(owner, order).ok()?;
        self.edits.push(order);
        Some(change)
    }

    fn edge(
        &mut self,
        view: &mut Network,
        l: &Logistics,
        f: FlagId,
        d: Direction,
    ) -> Option<FlagId> {
        let w = view.base.world;
        let owner = l.depot.owner;
        let at = view.flag(f)?.position;
        let mid = w.neighbour(at, d);
        let end = pair(w, at, d);
        if !AXES.contains(&d)
            || !intersection(w, l, at)
            || !intersection(w, l, end)
            || [at, mid, end]
                .iter()
                .any(|&p| view.queries().owner(p) != Some(owner))
        {
            return None;
        }
        if let Some(id) = view.flag(f)?.exits[d as usize] {
            let road = view.road(id)?;
            return (road.kind == Kind::Land
                && road.steps.len() == 2
                && road.steps[0] == road.steps[1])
                .then(|| road.other(f))
                .flatten();
        }
        if view.road_at(mid).is_some() || view.road_at(end).is_some() {
            return None;
        }
        let dest = if let Some(to) = view.flag_at(end) {
            to
        } else {
            let Change::Placed(to) = self.edit(view, owner, Edit::Place(end))? else {
                return None;
            };
            to
        };
        self.edit(view, owner, Edit::Begin(f, Kind::Land))?;
        if !matches!(self.edit(view, owner, Edit::Step(d))?, Change::Preview(_)) {
            return None;
        }
        let Change::Built { to, .. } = self.edit(view, owner, Edit::Step(d))? else {
            return None;
        };
        self.carriers += 1;
        (dest == to).then_some(to)
    }

    pub(super) fn route(
        view: &mut Network,
        l: &Logistics,
        from: FlagId,
        path: &[Direction],
        gate: Node,
        spare: usize,
        farm: bool,
    ) -> Option<Self> {
        if !intersection(view.base.world, l, gate) || view.road_at(gate).is_some() {
            return None;
        }
        let mut plan = Self::default();
        let target = if let Some(f) = view.flag_at(gate) {
            f
        } else {
            let Change::Placed(f) = plan.edit(view, l.depot.owner, Edit::Place(gate))? else {
                return None;
            };
            f
        };
        let mut f = from;
        for &d in path {
            f = plan.edge(view, l, f, d)?;
        }
        if f != target {
            return None;
        }
        if farm {
            for d in PERIMETER {
                f = plan.edge(view, l, f, d)?;
            }
        }
        (f == target && plan.carriers <= spare).then_some(plan)
    }

    // Only the road planner places flags. The shared foundation handler
    // must find its entrance already connected to the supplying store.
    pub(super) fn build(
        self,
        net: &mut Network,
        l: &mut Logistics,
        origin: FlagId,
        at: Node,
        kind: BuildingKind,
    ) {
        #[cfg(test)]
        let steps = self.carriers * 2;
        self.commit(net, l);
        let gate = net.base.world.neighbour(at, SouthEast);
        let flag = net.flag_at(gate).expect("preflighted entrance");
        assert_eq!(net.walk_component(flag), net.walk_component(origin));
        #[cfg(test)]
        evaluation::event(
            l.depot.owner,
            l.tick,
            "connected_gate",
            gate,
            net.counts().1,
        );
        let reused = l
            .found_site(net, l.depot.owner, at, kind)
            .expect("preflighted foundation");
        assert_eq!(reused, flag);
        #[cfg(test)]
        evaluation::placed(l, at, kind, steps);
    }

    pub(super) fn commit(self, net: &mut Network, l: &mut Logistics) {
        for order in self.edits {
            let _change = l
                .edit(net, l.depot.owner, order)
                .expect("preflighted grid road");
            #[cfg(test)]
            if let Change::Built { road, .. } = _change {
                let r = net.road(road).unwrap();
                assert!(
                    r.steps.len() == 2 && r.steps[0] == r.steps[1] && AXES.contains(&r.steps[0])
                );
                evaluation::event(l.depot.owner, l.tick, "grid_leg", r.nodes[0], r.steps.len());
            }
        }
    }
}

pub(super) fn join(
    net: &mut Network,
    l: &mut Logistics,
    from: FlagId,
    path: &[Direction],
    target: FlagId,
    spare: usize,
) -> bool {
    let mut view = Network {
        base: net.base,
        state: net.state.clone(),
    };
    let gate = net.flag(target).unwrap().position;
    let Some(plan) = Plan::route(&mut view, l, from, path, gate, spare, false) else {
        return false;
    };
    plan.commit(net, l);
    true
}

// Keep work space around current and planned farms and foresters.
// A new corner also prevents adjacent mine entrances. Use visible
// terrain and legal footprints only, never the resource layer.
fn protected(net: &Network, l: &Logistics, n: Node) -> bool {
    let q = net.queries();
    let w = net.base.world;
    q.owner(n) != Some(l.depot.owner)
        || w.harbor(n)
        || q.site(n).size == Size::Mine
        || q.can_grow(n)
            && l.buildings().any(|b| {
                !b.exhausted
                    && match b.kind {
                        BuildingKind::Farm => territory::distance(w, b.position, n) <= 2,
                        BuildingKind::Forester => territory::distance(w, b.position, n) <= 3,
                        _ => false,
                    }
            })
}

// Roads can take the three extra footprint tiles of a large house.
// Allow an optional link on open ground only if another suitable large
// site survives nearby, clear of the entire proposed edit.
fn room(net: &Network, l: &Logistics, tiles: &[Node]) -> bool {
    let w = net.base.world;
    let q = net.queries();
    let owner = Some(l.depot.owner);
    let large = |n| q.owner(n) == owner && q.site(n).size == Size::Large;
    !tiles.iter().any(|&n| {
        large(n)
            || [East, SouthEast, SouthWest]
                .into_iter()
                .any(|d| large(w.neighbour(n, d)))
    }) || fields::nearby(w, tiles[0], 4)
        .any(|p| tiles.iter().all(|&n| territory::distance(w, n, p) > 2) && large(p))
}

// Join only existing, served neighbors. If the opposite corner is
// empty, require two *built* sides and a store or building on at least two of the three flags.
// Never grow another block from an empty speculative corner.
pub(super) fn complete(net: &mut Network, l: &mut Logistics, service: &transport::Service) -> bool {
    if net.draft().is_some() {
        return false;
    }
    let owner = l.depot.owner;
    let w = net.base.world;
    let waiting: BTreeSet<_> = l
        .needed
        .iter()
        .map(|&r| net.walk_component(net.road(r).unwrap().from))
        .collect();
    let count = net.counts().0;
    let offset = (l.tick / 240) as usize * WINDOW % count.max(1);
    let mut corner = None;
    let mut side = None;
    let active = |f| l.controls_store(f) || l.building(f).is_some_and(|b| !b.exhausted);
    for (f, n) in net
        .junctions()
        .chain(net.junctions())
        .skip(offset)
        .take(WINDOW.min(count))
    {
        let spare = service.spare(net, f);
        if !intersection(w, l, n)
            || spare <= RESERVE
            || waiting.contains(&net.walk_component(f))
            || net.queries().owner(n) != Some(owner)
        {
            continue;
        }
        let exits = net.flag(f).unwrap().exits;
        for d in [East, NorthEast] {
            if exits[d as usize].is_some() {
                continue;
            }
            let end = pair(w, n, d);
            let Some(g) = net.flag_at(end) else { continue };
            let mid = w.neighbour(n, d);
            if net.walk_component(f) == net.walk_component(g)
                && net.queries().owner(end) == Some(owner)
                && net.road_at(mid).is_none()
                && net.queries().road_step(n, d, Road::Land, owner)
                && !service.fields.contains(&mid)
                && !protected(net, l, mid)
                && room(net, l, &[mid])
            {
                side = Some((f, g, d));
                break;
            }
        }
        if side.is_some() {
            break;
        }
        if spare < RESERVE + 2 || corner.is_some() || !active(f) {
            continue;
        }
        let arm = |d: Direction| {
            let r = exits[d as usize]?;
            let s = net.road(r)?;
            let other = s.other(f)?;
            (s.kind == Kind::Land
                && s.steps.len() == 2
                && s.steps[0] == s.steps[1]
                && l.load.staffed(r)
                && net.queries().owner(pair(w, n, d)) == Some(owner))
            .then_some(other)
        };
        for x in [East, West] {
            let Some(a) = arm(x) else { continue };
            for y in [NorthEast, SouthWest] {
                let Some(b) = arm(y) else { continue };
                let left = pair(w, n, x);
                let right = pair(w, n, y);
                let at = pair(w, left, y);
                let tiles = [at, w.neighbour(left, y), w.neighbour(right, x)];
                if (active(a) || active(b))
                    && net.road_at(at).is_none()
                    && net.check_site(owner, at).is_ok()
                    && tiles.into_iter().all(|p| {
                        !service.fields.contains(&p)
                            && !protected(net, l, p)
                            && !net.queries().site(p).road_blocked
                    })
                    && room(net, l, &tiles)
                    && Direction::ALL.into_iter().all(|d| {
                        let house = w.neighbour(w.neighbour(at, d), NorthWest);
                        net.queries().owner(house) != Some(owner)
                            || net.queries().site(house).size != Size::Mine
                    })
                {
                    corner = Some((a, y, b, x, at));
                }
            }
        }
    }
    if let Some((a, b, d)) = side {
        if join(net, l, a, &[d], b, service.spare(net, a)) {
            #[cfg(test)]
            evaluation::event(owner, l.tick, "grid_side", net.flag(a).unwrap().position, 2);
            return true;
        }
    }
    if let Some((a, y, b, x, _at)) = corner {
        if join(net, l, a, &[y, x.opposite()], b, service.spare(net, a)) {
            #[cfg(test)]
            evaluation::event(owner, l.tick, "grid_corner", _at, 4);
            return true;
        }
    }
    false
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::logistics::campaign::tests::synthetic;

    fn staffed(net: &mut Network, l: &mut Logistics) {
        let mut rng = GameplayRng::new(1);
        for _ in 0..800 {
            let t = l.tick + 1;
            l.advance(net, t, t as u16, &mut rng);
        }
        assert!(net.segments().all(|(r, _)| l.load.staffed(r)));
    }

    fn extend(net: &mut Network, l: &mut Logistics, from: FlagId, d: Direction) -> FlagId {
        let n = pair(net.base.world, net.flag(from).unwrap().position, d);
        let Change::Placed(to) = l.edit(net, l.depot.owner, Edit::Place(n)).unwrap() else {
            panic!()
        };
        assert!(join(net, l, from, &[d], to, 1));
        to
    }

    fn fill(net: &mut Network, l: &mut Logistics) -> bool {
        let service = transport::Service::new(net, l);
        complete(net, l, &service)
    }

    #[test]
    fn odd_and_even_rows_leave_the_house_off_the_grid() {
        let w = World::new(64, 48).unwrap();
        for y in [0, 1, 16, 17, 47] {
            let origin = Node { x: 0, y };
            for d in AXES {
                let gate = pair(&w, origin, d);
                assert!(aligned(origin, gate));
                assert!(!aligned(origin, w.neighbour(gate, NorthWest)));
                assert!(!aligned(origin, w.neighbour(gate, d)));
            }
        }
    }

    #[test]
    fn closes_an_idle_rhombus_only_with_crew_and_owned_ground() {
        synthetic(|net, l, _| {
            let home = l.depot.flag;
            l.depot.stock.workers[HELPER] = 20;
            let a = extend(net, l, home, East);
            let b = extend(net, l, home, SouthWest);
            let c = extend(net, l, a, SouthWest);
            assert!(!fill(net, l));
            staffed(net, l);
            let mid = net
                .base
                .world
                .neighbour(net.flag(b).unwrap().position, East);
            let rev = net.revision();
            l.depot.stock.workers[HELPER] = RESERVE as u16;
            assert!(!fill(net, l));
            l.depot.stock.workers[HELPER] += 1;
            net.state.claims.insert(mid, 6);
            assert!(!fill(net, l));
            net.state.claims.insert(mid, l.depot.owner);
            assert_eq!(net.revision(), rev);
            let walk = || net.route(home, c, Mode::Walk).unwrap().route.unwrap().cost;
            assert_eq!(walk(), 4);
            assert!(fill(net, l));
            assert_eq!(net.counts(), (4, 4));
            assert_eq!(
                net.route(home, c, Mode::Walk).unwrap().route.unwrap().cost,
                4
            );
            assert_eq!(net.route(b, c, Mode::Walk).unwrap().route.unwrap().cost, 2);
            assert_eq!(l.needed.len(), 1);
            assert_eq!(l.depot.stock.workers[HELPER], RESERVE as u16 + 1);
            assert!(!fill(net, l));
            staffed(net, l);
            assert!(!fill(net, l));
            assert_eq!(l.staff.len(), 4);
        });
    }

    #[test]
    fn a_workshop_reuses_a_served_gate_without_an_extra_carrier() {
        synthetic(|net, l, _| {
            let home = l.depot.flag;
            let gate = extend(net, l, home, East);
            let house = net
                .base
                .world
                .neighbour(net.flag(gate).unwrap().position, NorthWest);
            l.depot.stock.workers[HELPER] = 20;
            l.depot.stock.wares[Material::Board as usize] = 10;
            l.depot.stock.wares[Material::Stone as usize] = 10;
            l.disabled = !(1u32 << BuildingKind::Well as u8);
            Planner::default().think(net, l, &Posts::default(), 0);
            assert_eq!(l.building_at(house).unwrap().flag, gate);
            assert!(net.flag(gate).unwrap().exits[NorthWest as usize].is_none());
            assert_eq!(net.counts(), (2, 1));
            assert!(net.draft().is_none());
        });
    }

    #[test]
    fn corner_needs_two_staffed_arms_and_does_not_seed_empty_roads() {
        synthetic(|net, l, _| {
            let home = l.depot.flag;
            l.depot.stock.workers[HELPER] = 20;
            let a = extend(net, l, home, East);
            let b = extend(net, l, home, SouthWest);
            staffed(net, l);
            assert!(!fill(net, l));
            let w = net.base.world;
            for gate in [a, b] {
                let at = w.neighbour(net.flag(gate).unwrap().position, NorthWest);
                l.found_site(net, l.depot.owner, at, BuildingKind::Well)
                    .unwrap();
            }
            l.depot.stock.workers[HELPER] = RESERVE as u16 + 1;
            assert!(!fill(net, l));
            l.depot.stock.workers[HELPER] += 1;
            let corner = pair(w, net.flag(a).unwrap().position, SouthWest);
            let blocked = w.neighbour(corner, West);
            net.state.claims.insert(blocked, 6);
            assert!(!fill(net, l));
            assert_eq!(net.counts(), (3, 2));
            net.state.claims.insert(blocked, l.depot.owner);
            assert!(fill(net, l));
            assert_eq!(net.counts(), (4, 4));
            assert_eq!(l.needed.len(), 2);
            assert!(net.flag_at(corner).is_some());
            staffed(net, l);
            for _ in 0..10 {
                assert!(!fill(net, l));
                l.tick += 240;
            }
        });
    }

    #[test]
    fn farm_reserves_the_interior_and_pays_for_all_eight_sides() {
        synthetic(|net, l, _| {
            let home = l.depot.flag;
            let owner = l.depot.owner;
            let w = net.base.world;
            let origin = net.flag(home).unwrap().position;
            let path = [East, East, SouthWest, SouthWest];
            let gate = path.iter().fold(origin, |n, &d| pair(w, n, d));
            let house = w.neighbour(gate, NorthWest);
            assert!(farm_plot(net, owner, gate));
            let center = pair(w, pair(w, origin, East), SouthWest);
            net.state.claims.insert(center, 6);
            assert!(!farm_plot(net, owner, gate));
            net.state.claims.insert(center, owner);
            l.depot.stock.workers[HELPER] = 20;
            assert!(l.plan_site(net, owner, house, BuildingKind::Farm).is_ok());
            let trial = |spare| {
                let mut view = Network {
                    base: net.base,
                    state: net.state.clone(),
                };
                Plan::route(&mut view, l, home, &path, gate, spare, true)
            };
            assert!(trial(7).is_none());
            assert_eq!(net.counts(), (1, 0));
            let plan = trial(8).unwrap();
            plan.build(net, l, home, house, BuildingKind::Farm);
            assert_eq!(net.counts(), (8, 8));
            assert_eq!(l.needed.len(), 8);
            staffed(net, l);
            assert!(reserved(w, l).contains(&center));
            for _ in 0..10 {
                assert!(!fill(net, l));
                l.tick += 240;
            }
            assert!(interior(w, gate).all(|n| net.flag_at(n).is_none() && net.road_at(n).is_none()));
        });
    }

    #[test]
    fn large_then_medium_keeps_both_foundations_but_reverse_loses_the_large_plot() {
        for large_first in [true, false] {
            synthetic(|net, l, _| {
                let owner = l.depot.owner;
                let w = net.base.world;
                let home = l.depot.flag;
                let left = pair(w, pair(w, net.flag(home).unwrap().position, East), East);
                let right = pair(w, left, East);
                let large = w.neighbour(left, NorthWest);
                let medium = w.neighbour(right, NorthWest);
                l.depot.stock.workers[HELPER] = 20;
                assert_eq!(net.queries().site(large).size, Size::Large);
                let mut view = Network {
                    base: net.base,
                    state: net.state.clone(),
                };
                let plan = Plan::route(&mut view, l, home, &[East; 3], right, 3, false).unwrap();
                plan.commit(net, l);
                assert!(l.buildings().next().is_none());
                let f = net.flag_at(left).unwrap();
                let g = net.flag_at(right).unwrap();
                assert_eq!(net.walk_component(home), net.walk_component(g));
                assert_eq!(net.queries().site(large).size, Size::Large);
                if large_first {
                    assert_eq!(
                        l.found_site(net, owner, large, BuildingKind::Academy)
                            .unwrap(),
                        f
                    );
                    assert_eq!(
                        l.found_site(net, owner, medium, BuildingKind::Bakery)
                            .unwrap(),
                        g
                    );
                    assert_eq!(l.buildings().count(), 2);
                } else {
                    assert_eq!(
                        l.found_site(net, owner, medium, BuildingKind::Bakery)
                            .unwrap(),
                        g
                    );
                    assert_eq!(net.queries().site(large).size, Size::Medium);
                    assert!(l
                        .plan_site(net, owner, large, BuildingKind::Academy)
                        .is_err());
                }
            });
        }
    }
}
