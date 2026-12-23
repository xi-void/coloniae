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
