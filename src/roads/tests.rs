use super::*;
use crate::sim::replay::{Command, Outcome, Replay, Stamp};
use Direction::*;
use Edit::*;

fn n(x: i32, y: i32) -> Node {
    Node { x, y }
}
fn flat() -> World {
    World::new(24, 24).unwrap().with_fixture_owner(0).unwrap()
}
fn rules() -> WorldRules {
    WorldRules {
        grounds: [Ground::Meadow; 23],
        decor_blocks: [false; 55],
        decor_removable: [false; 55],
    }
}
fn place(net: &mut Network, node: Node) -> FlagId {
    let Change::Placed(id) = net.apply(0, Place(node)).unwrap() else {
        panic!()
    };
    id
}
fn connect(net: &mut Network, from: FlagId, kind: Kind, steps: &[Direction]) -> RoadId {
    net.apply(0, Begin(from, kind)).unwrap();
    let mut result = None;
    for &d in steps {
        result = Some(net.apply(0, Step(d)).unwrap());
    }
    let Change::Built { road, .. } = result.unwrap() else {
        panic!("expected endpoint")
    };
    road
}
fn assert_consistent(net: &Network) {
    let t = &net.state;
    assert_eq!(t.flags.len(), t.positions.len());
    let mut inner = BTreeSet::new();
    for (&id, road) in &t.roads {
        assert_eq!(net.flag_at(road.nodes[0]), Some(road.from));
        assert_eq!(net.flag_at(*road.nodes.last().unwrap()), Some(road.to));
        assert_eq!(road.nodes.len(), road.steps.len() + 1);
        assert!(road.steps.len() >= 2);
        for (f, d) in road.ends() {
            assert_eq!(t.flags[&f].exits[d as usize], Some(id));
        }
        for (pair, &d) in road.nodes.windows(2).zip(&road.steps) {
            assert_eq!(net.base.world.neighbour(pair[0], d), pair[1]);
            let (origin, dir) = if d as usize >= 3 {
                (pair[1], d.opposite())
            } else {
                (pair[0], d)
            };
            assert_eq!(
                (net.road_byte(origin) >> (2 * dir as u8)) & 3,
                if road.kind == Kind::Water { 3 } else { 1 }
            );
        }
        for &p in &road.nodes[1..road.steps.len()] {
            assert!(inner.insert(p));
            assert_eq!(net.road_at(p), Some(id));
            assert_eq!(net.flag_at(p), None);
            assert!(net.queries().site(p).road_blocked);
        }
    }
    assert_eq!(inner.len(), t.interiors.len());
    for (&id, j) in &t.flags {
        assert_eq!(net.flag_at(j.position), Some(id));
        for (i, r) in j.exits.iter().enumerate() {
            if let Some(r) = r {
                assert!(t.roads[r].ends().contains(&(id, Direction::ALL[i])));
            }
        }
    }
}

#[test]
fn rejects_foreign_unclaimed_blocked_adjacent_and_duplicate_sites() {
    let mut w = flat();
    let r = rules();
    w.plane_mut(Layer::Owner)[2] = 7;
    w.plane_mut(Layer::Owner)[3] = 1;
    w.plane_mut(Layer::ObjectHigh)[4] = 0xc4;
    let mut net = Network::new(&w, &r);
    let id = place(&mut net, n(0, 0));
    let before = net.state.clone();
    for (x, error) in [
        (-1, Error::InvalidSite),
        (24, Error::Occupied),
        (1, Error::InvalidSite),
        (2, Error::WrongOwner),
        (3, Error::WrongOwner),
        (4, Error::InvalidSite),
    ] {
        assert_eq!(net.apply(0, Place(n(x, 0))), Err(error));
    }
    assert_eq!(net.apply(1, RemoveFlag(id)), Err(Error::WrongOwner));
    assert_eq!(net.apply(0, Begin(id, Kind::Water)), Err(Error::NotCoastal));
    assert_eq!(before, net.state);
    let Change::Placed(other) = net.apply(1, Place(n(3, 0))).unwrap() else {
        panic!()
    };
    assert_eq!(net.route(id, other, Mode::Walk), Err(Error::WrongOwner));
    net.apply(0, Begin(id, Kind::Land)).unwrap();
    for _ in 0..2 {
        net.apply(0, Step(East)).unwrap();
    }
    let before = net.state.clone();
    assert_eq!(net.apply(0, Step(East)), Err(Error::WrongOwner));
    assert_eq!(net.apply(0, Finish), Err(Error::WrongOwner));
    assert_eq!(net.state, before);
}

#[test]
fn preview_cancel_undo_and_self_intersection_are_atomic() {
    let w = flat();
    let r = rules();
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(0, 0));
    let b = place(&mut net, n(3, 0));
    let before = net.state.clone();
    net.apply(0, Begin(a, Kind::Land)).unwrap();
    assert_eq!(net.apply(0, Finish), Err(Error::EmptyDraft));
    net.apply(0, Step(East)).unwrap();
    assert_eq!(net.apply(0, Finish), Err(Error::InvalidSite));
    net.apply(0, Step(SouthWest)).unwrap();
    assert_eq!(net.apply(0, Step(NorthWest)), Err(Error::Loop));
    assert_eq!(net.apply(0, Undo), Ok(Change::Preview(n(1, 0))));
    assert_eq!(net.apply(0, Step(West)), Ok(Change::Preview(n(0, 0))));
    assert_eq!(net.apply(0, Undo), Err(Error::EmptyDraft));
    net.apply(0, Step(East)).unwrap();
    assert!(net.route(a, b, Mode::Walk).unwrap().route.is_none());
    assert_eq!(net.road_byte(n(1, 0)), 0);
    net.apply(0, Cancel).unwrap();
    assert_eq!(net.state, before);
    net.apply(0, Begin(a, Kind::Land)).unwrap();
    net.apply(0, Step(West)).unwrap();
    net.apply(0, RemoveFlag(a)).unwrap();
    assert!(net.draft().is_none());
    assert_ne!(place(&mut net, n(0, 0)), a);
    assert_eq!(net.apply(0, Begin(a, Kind::Land)), Err(Error::MissingFlag));
}

#[test]
fn split_and_cascade_removal_invalidate_only_affected_ids() {
    let w = flat();
    let r = rules();
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(2, 0));
    let b = place(&mut net, n(22, 0));
    let old = connect(&mut net, a, Kind::Land, &[West; 4]);
    assert_eq!(
        net.road(old).unwrap().nodes,
        [n(2, 0), n(1, 0), n(0, 0), n(23, 0), n(22, 0)]
    );
    let direct = net.route(a, b, Mode::Walk).unwrap();
    assert_eq!(direct.route.unwrap().cost, 4);
    let before = net.state.clone();
    assert_eq!(net.apply(0, Place(n(1, 0))), Err(Error::InvalidSite));
    assert_eq!(net.state, before);
    let c = place(&mut net, n(0, 0));
    assert!(net.road(old).is_none());
    assert_eq!(net.apply(0, RemoveRoad(old)), Err(Error::MissingRoad));
    assert_consistent(&net);
    let split = net.route(a, b, Mode::Walk).unwrap();
    assert_ne!(split.revision, direct.revision);
    let path = split.route.unwrap();
    assert_eq!(path.flags, [a, c, b]);
    assert_eq!(path.cost, 4);
    assert_eq!(net.route(a, b, Mode::Ware).unwrap().route.unwrap().cost, 24);
    let extra = place(&mut net, n(4, 0));
    let kept = connect(&mut net, a, Kind::Land, &[East; 2]);
    assert_eq!(net.apply(1, RemoveRoad(kept)), Err(Error::WrongOwner));
    net.apply(0, RemoveFlag(c)).unwrap();
    assert_eq!(net.counts(), (3, 1));
    assert_eq!(net.road_byte(n(23, 0)), 0);
    assert!(net.road(kept).is_some());
    assert!(net.route(a, b, Mode::Walk).unwrap().route.is_none());
    assert_eq!(
        net.route(a, extra, Mode::Walk).unwrap().route.unwrap().cost,
        2
    );
    assert_consistent(&net);
}

#[test]
fn branch_can_end_by_splitting_an_existing_road() {
    let mut w = flat();
    let mut r = rules();
    r.grounds[1] = Ground::Water;
    w.plane_mut(Layer::Lower)[2] = 1;
    w.plane_mut(Layer::Right)[2] = 1;
    let junction = n(2, 0);
    let mut manual = Network::new(&w, &r);
    let landing = place(&mut manual, junction);
    assert!(manual.flag(landing).unwrap().flag.landing);
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(0, 0));
    let b = place(&mut net, n(4, 0));
    let c = place(&mut net, n(1, 22));
    let old = connect(&mut net, a, Kind::Land, &[East; 4]);
    connect(&mut net, c, Kind::Land, &[SouthEast; 2]);
    let split = net.flag_at(junction).unwrap();
    assert!(!net.flag(split).unwrap().flag.landing);
    net.apply(0, Begin(split, Kind::Water)).unwrap();
    net.apply(0, Cancel).unwrap();
    assert!(net.road(old).is_none());
    assert_eq!(net.counts(), (4, 3));
    assert_eq!(net.route(c, b, Mode::Walk).unwrap().route.unwrap().cost, 4);
    assert_consistent(&net);
}

#[test]
fn finish_new_flag_and_physical_effects_survive_removal() {
    let mut w = flat();
    let mut r = rules();
    r.grounds[0] = Ground::Mountain1;
    r.decor_removable[2] = true;
    for i in [1, 2] {
        w.plane_mut(Layer::ObjectLow)[i] = i as u8;
        w.plane_mut(Layer::ObjectHigh)[i] = 0xc8;
    }
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(0, 0));
    net.apply(0, Begin(a, Kind::Land)).unwrap();
    for _ in 0..3 {
        net.apply(0, Step(East)).unwrap();
    }
    let Change::Built { road, to } = net.apply(0, Finish).unwrap() else {
        panic!()
    };
    assert_eq!(net.flag_at(n(3, 0)), Some(to));
    assert!(net.mountain_road(n(1, 0)));
    assert_eq!(net.queries().object(n(1, 0)), 0xc801);
    assert_eq!(net.queries().object(n(2, 0)), 0);
    net.apply(0, RemoveRoad(road)).unwrap();
    assert!(!net.mountain_road(n(1, 0)));
    assert_eq!(net.queries().object(n(2, 0)), 0);
    assert_eq!(w.object(n(2, 0)), 0xc802);
}

#[test]
fn water_costs_length_owners_and_walk_exclusion() {
    let mut w = flat();
    let mut r = rules();
    r.grounds[1] = Ground::Water;
    w.plane_mut(Layer::Lower).fill(1);
    w.plane_mut(Layer::Right).fill(1);
    for x in [0, 4, 10, 15] {
        w.plane_mut(Layer::Lower)[x] = 0;
    }
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(0, 0));
    let b = place(&mut net, n(4, 0));
    assert!(net.flag(a).unwrap().flag.landing);
    let id = connect(&mut net, a, Kind::Water, &[East; 4]);
    assert_consistent(&net);
    assert!(net.route(a, b, Mode::Walk).unwrap().route.is_none());
    assert_eq!(net.route(a, b, Mode::Ware).unwrap().route.unwrap().cost, 14);
    let mut load = Load::default();
    load.busy(id, 3);
    load.waiting(a, 4).unwrap();
    load.waiting(b, 8).unwrap();
    assert_eq!(load.waiting(b, 9), Err(Error::Capacity));
    assert_eq!(
        net.search(a, b, Mode::Ware, 7, &load)
            .unwrap()
            .route
            .unwrap()
            .cost,
        7
    );
    assert_eq!(
        net.search(b, a, Mode::Ware, 12, &load)
            .unwrap()
            .route
            .unwrap()
            .cost,
        12
    );
    assert!(net
        .search(b, a, Mode::Ware, 11, &load)
        .unwrap()
        .route
        .is_none());
    let c = place(&mut net, n(10, 0));
    place(&mut net, n(15, 0));
    net.apply(0, Begin(c, Kind::Water)).unwrap();
    for _ in 0..4 {
        net.apply(0, Step(East)).unwrap();
    }
    let before = net.state.clone();
    assert_eq!(net.apply(0, Step(East)), Err(Error::WaterLimit));
    assert_eq!(before, net.state);
}

#[test]
fn gold_reuses_lowest_slot_before_a_previously_discovered_equal_cost_path() {
    let w = flat();
    let r = rules();
    let mut net = Network::new(&w, &r);
    let goal = place(&mut net, n(0, 0));
    let first = place(&mut net, n(4, 0));
    let near = place(&mut net, n(1, 2));
    let second = place(&mut net, n(3, 2));
    let start = place(&mut net, n(5, 2));
    connect(&mut net, goal, Kind::Land, &[East; 4]);
    connect(&mut net, first, Kind::Land, &[SouthEast; 2]);
    let earlier = net.route(start, goal, Mode::Walk).unwrap();
    let cut = connect(&mut net, goal, Kind::Land, &[SouthEast; 2]);
    connect(&mut net, near, Kind::Land, &[East; 2]);
    connect(&mut net, second, Kind::Land, &[East; 2]);
    let walk = net.route(start, goal, Mode::Walk).unwrap();
    assert!(walk.stats.equal_cost > 0);
    assert_ne!(walk.revision, earlier.revision);
    assert_eq!(walk.route.unwrap().flags, [start, second, near, goal]);
    let ware = net.route(start, goal, Mode::Ware).unwrap().route.unwrap();
    assert_eq!(ware.flags, [start, first, goal]);
    assert_eq!(ware.cost, 26);
    assert_eq!(
        net.route(start, start, Mode::Walk)
            .unwrap()
            .route
            .unwrap()
            .cost,
        0
    );
    net.apply(0, RemoveRoad(cut)).unwrap();
    assert_eq!(
        net.route(start, goal, Mode::Walk).unwrap().route,
        earlier.route
    );
}

#[test]
fn replay_orders_placement_build_and_route_and_captures_drafts() {
    let w = flat();
    let r = rules();
    let q = Queries::new(&w, &r);
    let mut a = Replay::new(q, 1234);
    let mut b = Replay::new(q, 1234);
    let commands = [
        Place(n(0, 0)),
        Begin(FlagId(0), Kind::Land),
        Step(East),
        Step(East),
        Finish,
    ];
    let mut input: Vec<_> = commands
        .into_iter()
        .enumerate()
        .map(|(i, edit)| {
            (
                Stamp {
                    tick: if i < 3 { 1 } else { 2 },
                    sequence: i as u32,
                },
                Command::Build { player: 0, edit },
            )
        })
        .collect();
    input.push((
        Stamp {
            tick: 2,
            sequence: 5,
        },
        Command::Route {
            from: FlagId(0),
            to: FlagId(1),
            mode: Mode::Walk,
        },
    ));
    for &(k, c) in &input {
        a.schedule(k, c).unwrap();
    }
    for &(k, c) in input.iter().rev() {
        b.schedule(k, c).unwrap();
    }
    assert_eq!(a.step(), b.step());
    let mid = a.checkpoint();
    assert_eq!(mid, b.checkpoint());
    assert!(a.network().draft().is_some());
    let trace = a.step();
    assert_eq!(trace, b.step());
    assert!(
        matches!(trace.last().unwrap().outcome,Outcome::Route(Ok(Some(h))) if h.cost==2 && h.next==Some(FlagId(1)))
    );
    assert_eq!(a.checkpoint(), b.checkpoint());
    assert_ne!(a.checkpoint(), mid);
}

#[test]
fn shortcut_and_changed_loads_require_fresh_route_choices() {
    let w = flat();
    let r = rules();
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(0, 0));
    let b = place(&mut net, n(4, 0));
    let c = place(&mut net, n(1, 2));
    let d = place(&mut net, n(5, 2));
    connect(&mut net, a, Kind::Land, &[SouthEast; 2]);
    connect(&mut net, c, Kind::Land, &[East; 4]);
    connect(&mut net, d, Kind::Land, &[NorthWest; 2]);
    let old = net.route(a, b, Mode::Walk).unwrap();
    let shortcut = connect(&mut net, a, Kind::Land, &[East; 4]);
    let now = net.route(a, b, Mode::Walk).unwrap();
    assert_eq!(now.revision, old.revision + 1);
    let old = old.route.unwrap();
    assert!(old.roads.iter().all(|&id| net.road(id).is_some()));
    assert_eq!(old.cost, 8);
    assert_eq!(now.route.unwrap().roads, [shortcut]);
    let mut load = Load::default();
    load.busy(shortcut, 35);
    let alternate = net.search(a, b, Mode::Ware, FIND_LIMIT, &load).unwrap();
    assert_eq!(alternate.revision, now.revision);
    assert_eq!(alternate.route.unwrap().flags, [a, c, d, b]);
    load.waiting(c, 5).unwrap();
    assert_eq!(
        net.search(a, b, Mode::Ware, FIND_LIMIT, &load)
            .unwrap()
            .route
            .unwrap()
            .roads,
        [shortcut]
    );
    assert_consistent(&net);
}

#[test]
fn parallel_roads_keep_the_physical_edge_that_won_the_search() {
    let w = flat();
    let r = rules();
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(0, 0));
    let b = place(&mut net, n(2, 0));
    let direct = connect(&mut net, a, Kind::Land, &[East, East]);
    let detour = connect(&mut net, a, Kind::Land, &[SouthEast, East, NorthEast]);
    let mut load = Load::default();
    load.busy(direct, 20);
    let best = net
        .search(a, b, Mode::Ware, FIND_LIMIT, &load)
        .unwrap()
        .route
        .unwrap();
    assert_eq!(best.roads, [detour]);
    assert_eq!(best.cost, 13);
    assert_eq!(
        net.route(a, b, Mode::Walk).unwrap().route.unwrap().roads,
        [direct]
    );
    net.apply(0, RemoveRoad(direct)).unwrap();
    assert_eq!(
        net.route(a, b, Mode::Walk).unwrap().route.unwrap().roads,
        [detour]
    );
    assert_consistent(&net);
}

#[test]
fn long_physical_path_obeys_inclusive_search_limit_without_panel_capacity() {
    let w = World::new(256, 8).unwrap().with_fixture_owner(0).unwrap();
    let r = rules();
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(0, 0));
    let b = place(&mut net, n(250, 0));
    let road = connect(&mut net, a, Kind::Land, &[East; 250]);
    assert_eq!(
        net.route(a, b, Mode::Walk).unwrap().route.unwrap().cost,
        250
    );
    assert!(net
        .search(a, b, Mode::Walk, 249, &Load::default())
        .unwrap()
        .route
        .is_none());
    assert!(net.route(a, b, Mode::Ware).unwrap().route.is_none());
    let mut load = Load::default();
    load.busy(road, 0);
    assert_eq!(
        net.search(a, b, Mode::Ware, FIND_LIMIT, &load)
            .unwrap()
            .route
            .unwrap()
            .cost,
        250
    );
    assert_consistent(&net);
}

#[test]
fn all_six_exits_commit_without_leaking_draft_bits() {
    let w = flat();
    let r = rules();
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(0, 0));
    for d in Direction::ALL {
        let interior = w.neighbour(n(0, 0), d);
        let b = place(&mut net, w.neighbour(interior, d));
        net.apply(0, Begin(a, Kind::Land)).unwrap();
        net.apply(0, Step(d)).unwrap();
        assert_eq!(net.road_byte(interior), 0);
        let preview = net.preview_byte(interior);
        assert_ne!(preview, 0);
        assert!(net.route(a, b, Mode::Walk).unwrap().route.is_none());
        net.apply(0, Step(d)).unwrap();
        assert_eq!(net.road_byte(interior) & preview, preview);
        assert_consistent(&net);
    }
    assert_eq!(net.road_byte(n(0, 0)), 0x55);
    assert_eq!(net.counts(), (7, 6));
    net.apply(0, RemoveFlag(a)).unwrap();
    assert_eq!(net.counts(), (6, 0));
    assert_consistent(&net);
}

#[test]
fn producer_scores_are_distance_adjusted_and_stop_after_ten_positive_hits() {
    let w = flat();
    let rules = rules();
    let mut net = Network::new(&w, &rules);
    let flags: Vec<_> = (0..12).map(|i| place(&mut net, n(2 * i, 12))).collect();
    let mut roads = Vec::new();
    for &from in &flags[..11] {
        roads.push(connect(&mut net, from, Kind::Land, &[East, East]));
    }
    let mut load = Load::default();
    let pick = |load: &Load, second| {
        net.customer(flags[0], load, |f| {
            if f == flags[1] {
                5
            } else if f == flags[2] {
                second
            } else {
                0
            }
        })
    };
    // The two costs are 12 and 24. Equal adjusted scores retain the first.
    assert_eq!(pick(&load, 6), Some(flags[1]));
    assert_eq!(pick(&load, 7), Some(flags[2]));
    load.busy(roads[1], 20);
    assert_eq!(pick(&load, 7), Some(flags[1]));
    assert_eq!(
        net.customer(flags[0], &load, |f| if f == flags[0] {
            0
        } else if f == flags[11] {
            100
        } else if f == flags[10] {
            70
        } else {
            5
        }),
        Some(flags[10])
    );
    assert_eq!(net.customer(flags[0], &load, |_| 0), None);
    for id in roads {
        load.busy(id, 23);
    }
    // Ten 25-point edges put flag 10 above STORE_DIST (245).
    assert_eq!(
        net.customer(flags[0], &load, |f| if f == flags[10] { 100 } else { 0 }),
        None
    );
}
