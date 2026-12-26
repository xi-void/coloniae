mod support;
use settlers2_rs::roads::{Change, Edit, Kind, Mode, Network};
use settlers2_rs::world::{Direction, Ground, World, WorldRules};
use support::{grid, Grid, Stream, SEED};

// Independent forward, repeated edge relaxation. Does not read the solver's
// adjacency, frontier, penalties or predecessors.
fn reference(g: &Grid, start: usize, ware: bool) -> Vec<u32> {
    let mut cost = vec![u32::MAX; g.ids.len()];
    cost[start] = 0;
    for _ in 1..g.ids.len() {
        let mut changed = false;
        for &(a, b, _, weight) in &g.edges {
            for (i, j) in [(a, b), (b, a)] {
                let step = if ware { weight + g.queue[i] } else { 2 };
                let c = cost[i].saturating_add(step);
                if c < cost[j] {
                    cost[j] = c;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    cost
}

#[test]
fn seeded_weighted_graph_matches_independent_distances_after_edits() {
    let side = 10;
    let w = World::new(32, 32).unwrap().with_fixture_owner(0).unwrap();
    let r = WorldRules::uniform_fixture(Ground::Meadow);
    let mut net = Network::new(&w, &r);
    let mut g = grid(&mut net, side);
    let mut rng = Stream(SEED);
    // Equal two-edge walks. Searching backward from 11 discovers 10
    // (west) before 1 (northwest), despite the lower ID of 1.
    let tied = net.route(g.ids[0], g.ids[11], Mode::Walk).unwrap();
    assert_eq!(tied.route.unwrap().flags, [g.ids[0], g.ids[10], g.ids[11]]);
    for pass in 0..3 {
        let mut probes = Stream(SEED);
        for _ in 0..64 {
            let (a, b) = (probes.next() % 100, probes.next() % 100);
            let limit = [0, 12, 65, 250][probes.next() % 4];
            for mode in [Mode::Walk, Mode::Ware] {
                assert_eq!(
                    net.search(g.ids[a], g.ids[b], mode, limit, &g.load)
                        .unwrap()
                        .route,
                    slot_path(&net, &g, a, b, mode, limit)
                );
            }
        }
        for start in [0, 17, 50, 94] {
            for mode in [Mode::Walk, Mode::Ware] {
                let costs = reference(&g, start, mode == Mode::Ware);
                for (i, &expected) in costs.iter().enumerate() {
                    let result = net
                        .search(g.ids[start], g.ids[i], mode, 250, &g.load)
                        .unwrap();
                    assert_eq!(
                        result.route.as_ref().map(|p| p.cost),
                        (expected <= 250).then_some(expected)
                    );
                    if let Some(path) = result.route {
                        assert_eq!(path.flags.first(), Some(&g.ids[start]));
                        assert_eq!(path.flags.last(), Some(&g.ids[i]));
                        assert_eq!(path.roads.len() + 1, path.flags.len());
                        for (pair, id) in path.flags.windows(2).zip(path.roads) {
                            assert_eq!(net.road(id).unwrap().other(pair[0]), Some(pair[1]));
                        }
                    }
                }
            }
        }
        if pass == 0 {
            let from = side * (side / 2 - 1);
            let to = from + side;
            assert!(net
                .route(g.ids[from], g.ids[to], Mode::Walk)
                .unwrap()
                .route
                .is_none());
            net.apply(0, Edit::Begin(g.ids[from], Kind::Land)).unwrap();
            net.apply(0, Edit::Step(Direction::SouthEast)).unwrap();
            let Change::Built { road, .. } =
                net.apply(0, Edit::Step(Direction::SouthEast)).unwrap()
            else {
                panic!()
            };
            g.edges.push((from, to, road, 12));
        } else if pass == 1 {
            for _ in 0..48 {
                let (_, _, id, _) = g.edges.swap_remove(rng.next() % g.edges.len());
                net.apply(0, Edit::RemoveRoad(id)).unwrap();
            }
        }
    }
}

// Slow slot-by-slot control for the complete ordered path. Independent of
// the dense index and heap, including after both halves become connected.
fn slot_path(
    net: &Network,
    g: &Grid,
    from: usize,
    to: usize,
    mode: Mode,
    limit: u32,
) -> Option<settlers2_rs::roads::Route> {
    use settlers2_rs::roads::Route;
    let mut slots = vec![Some(to)];
    let mut closed = vec![false; g.ids.len()];
    let mut distances = vec![u32::MAX; g.ids.len()];
    let mut parent = vec![None; g.ids.len()];
    distances[to] = 0;
    loop {
        let (cost, slot, i) = slots
            .iter()
            .enumerate()
            .filter_map(|(s, &v)| v.map(|i| (distances[i], s, i)))
            .min()?;
        if i == from {
            let mut path = Route {
                flags: vec![g.ids[i]],
                roads: Vec::new(),
                cost,
            };
            let mut at = i;
            while let Some((j, id)) = parent[at] {
                path.flags.push(g.ids[j]);
                path.roads.push(id);
                at = j;
            }
            return Some(path);
        }
        closed[i] = true;
        for id in net.flag(g.ids[i]).unwrap().exits.iter().flatten() {
            let &(a, b, _, weight) = g.edges.iter().find(|e| e.2 == *id).unwrap();
            let j = if i == a { b } else { a };
            let next = cost
                + if mode == Mode::Walk {
                    2
                } else {
                    weight + g.queue[j]
                };
            if closed[j] || next > limit || next >= distances[j] {
                continue;
            }
            if distances[j] == u32::MAX {
                if let Some(empty) = slots.iter_mut().find(|v| v.is_none()) {
                    *empty = Some(j);
                } else {
                    slots.push(Some(j));
                }
            }
            distances[j] = next;
            parent[j] = Some((i, *id));
        }
        slots[slot] = None;
    }
}
