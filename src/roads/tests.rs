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
    for _ in 0..120 {
        net.count_use(id, &load);
    }
    assert_eq!(net.road_age(id), None);
    assert!(!net.upgraded(id));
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
    for (k, c) in input.iter().cloned() {
        a.schedule(k, c).unwrap();
    }
    for (k, c) in input.iter().rev().cloned() {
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

fn road_command(run: &mut Replay, command: Command) -> Result<Change, Error> {
    let tick = run.simulation().ticks() + 1;
    run.schedule(Stamp { tick, sequence: 0 }, command).unwrap();
    let applied = run.step();
    assert_eq!(applied.len(), 1);
    let Outcome::Build(change) = applied[0].outcome else {
        panic!("expected a construction result")
    };
    change
}

fn toward(at: Node) -> Command {
    Command::RoadTo { player: 0, at }
}

#[test]
fn distant_flag_wraps_both_axes_and_uses_one_draw_per_step_even_on_a_straight() {
    for (start, d) in [(n(22, 8), East), (n(3, 1), NorthWest)] {
        let mut w = flat();
        let r = rules();
        let mut end = start;
        for i in 1..=5 {
            end = w.neighbour(end, d);
            // Ordinary roads may climb three levels per step. The high bit
            // is figure occupancy, not a cliff or a construction cost.
            w.plane_mut(Layer::Height)[(end.y * 24 + end.x) as usize] = 128 + i * 3;
        }
        let mut net = Network::new(&w, &r);
        let a = place(&mut net, start);
        let b = place(&mut net, end);
        net.apply(0, Begin(a, Kind::Land)).unwrap();
        let mut run = Replay::new(net.queries(), 1234);
        let Change::Built { road, to } = road_command(&mut run, toward(end)).unwrap() else {
            panic!()
        };
        assert_eq!(to, b);
        assert_eq!(run.network().road(road).unwrap().steps, [d; 5]);
        assert_eq!(run.network().revision(), net.revision() + 1);
        assert_consistent(run.network());
        assert_eq!(road_command(&mut run, toward(end)), Err(Error::NoDraft));
        assert_eq!(run.network().counts(), (2, 1));
        let mut rng = crate::sim::GameplayRng::new(1234);
        for _ in 0..5 {
            rng.draw();
        }
        run.schedule(
            Stamp {
                tick: 3,
                sequence: 0,
            },
            Command::DrawForTest,
        )
        .unwrap();
        assert_eq!(run.step()[0].outcome, Outcome::Draw(rng.draw()));
    }
}

#[test]
fn equal_length_ties_start_at_north_east_and_depend_on_the_replay_seed() {
    let w = flat();
    let r = rules();
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(5, 6));
    let end = n(6, 5);
    place(&mut net, end);
    net.apply(0, Begin(a, Kind::Land)).unwrap();
    for (seed, expected) in [(0, [NorthEast, East]), (1 << 16, [East, NorthEast])] {
        let mut run = Replay::new(net.queries(), seed);
        let mut copy = Replay::new(net.queries(), seed);
        let result = road_command(&mut run, toward(end));
        assert_eq!(result, road_command(&mut copy, toward(end)));
        assert!(run.checkpoint() == copy.checkpoint());
        let Ok(Change::Built { road, .. }) = result else {
            panic!()
        };
        assert_eq!(run.network().road(road).unwrap().steps, expected);
    }
}

#[test]
fn automatic_detours_avoid_foreign_and_unclaimed_land_trees_borders_and_raw_roads() {
    let mut w = flat();
    let r = rules();
    w.plane_mut(Layer::Owner)[2] = 1;
    w.plane_mut(Layer::Owner)[3] = 7;
    w.plane_mut(Layer::ObjectHigh)[4] = 0xc4;
    w.plane_mut(Layer::Right)[5] = 128;
    w.plane_mut(Layer::Roads)[6] = 1;
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(0, 0));
    let end = n(8, 0);
    place(&mut net, end);
    net.apply(0, Begin(a, Kind::Land)).unwrap();
    let mut run = Replay::new(net.queries(), 17);
    let Change::Built { road, .. } = road_command(&mut run, toward(end)).unwrap() else {
        panic!()
    };
    let path = run.network().road(road).unwrap();
    assert_eq!(path.steps.len(), 9);
    for x in 2..=6 {
        assert!(!path.nodes.contains(&n(x, 0)));
    }
    assert_consistent(run.network());
}

#[test]
fn automatic_branch_only_splits_the_clicked_road_and_never_crosses_a_flag() {
    let w = flat();
    let r = rules();
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(3, 8));
    let b = place(&mut net, n(11, 8));
    let start = place(&mut net, n(5, 4));
    let between = place(&mut net, n(6, 6));
    let old = connect(&mut net, a, Kind::Land, &[East; 8]);
    net.apply(0, Begin(start, Kind::Land)).unwrap();
    let mut run = Replay::new(net.queries(), 1);
    assert!(road_command(&mut run, toward(n(4, 8))).is_err()); // too close to a
    assert_eq!(run.network().state, net.state);
    let Change::Built { road, to } = road_command(&mut run, toward(n(7, 8))).unwrap() else {
        panic!()
    };
    let live = run.network();
    assert!(live.road(old).is_none());
    assert_eq!(live.counts(), (5, 3));
    assert_eq!(live.flag_at(n(7, 8)), Some(to));
    assert_eq!(live.road(road).unwrap().steps.len(), 5);
    assert!(live
        .flag(between)
        .unwrap()
        .exits
        .iter()
        .all(Option::is_none));
    assert_eq!(live.route(a, b, Mode::Walk).unwrap().route.unwrap().cost, 8);
    assert_consistent(live);
}

#[test]
fn blocked_or_hostile_targets_preserve_the_draft_network_and_rng() {
    let mut w = flat();
    let r = rules();
    let target = n(8, 8);
    for d in Direction::ALL {
        let p = w.neighbour(target, d);
        w.plane_mut(Layer::ObjectHigh)[(p.y * 24 + p.x) as usize] = 0xc4;
    }
    w.plane_mut(Layer::Owner)[5] = 1;
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(0, 0));
    place(&mut net, target);
    net.apply(1, Place(n(5, 0))).unwrap();
    net.apply(0, Begin(a, Kind::Land)).unwrap();
    net.apply(0, Step(East)).unwrap();
    let mut run = Replay::new(net.queries(), 88);
    let mut idle = Replay::new(net.queries(), 88);
    for (node, error) in [
        (target, Error::Blocked),
        (n(5, 0), Error::WrongOwner),
        (n(0, 0), Error::Loop),
    ] {
        assert_eq!(road_command(&mut run, toward(node)), Err(error));
        idle.step();
        assert!(run.checkpoint() == idle.checkpoint());
    }
}

#[test]
fn waypoint_backtrack_and_cancel_preserve_manual_draft_semantics() {
    let w = flat();
    let r = rules();
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(2, 4));
    let mut run = Replay::new(net.queries(), 42);
    let edit = |edit| Command::Build { player: 0, edit };
    road_command(&mut run, edit(Begin(a, Kind::Land))).unwrap();
    road_command(&mut run, edit(Step(East))).unwrap();
    assert_eq!(
        road_command(&mut run, toward(n(7, 4))),
        Ok(Change::Preview(n(7, 4)))
    );
    assert_eq!(run.network().draft().unwrap().steps, [East; 5]);
    assert_eq!(
        road_command(&mut run, edit(Step(West))),
        Ok(Change::Preview(n(6, 4)))
    );
    assert_eq!(road_command(&mut run, toward(n(3, 4))), Err(Error::Loop));
    assert_eq!(road_command(&mut run, edit(Cancel)), Ok(Change::Cancelled));
    assert_eq!(net.state, run.network().state);
}

#[test]
fn automatic_waterway_needs_open_water_and_counts_the_manual_prefix() {
    let mut w = flat();
    let mut r = rules();
    r.grounds[1] = Ground::Water;
    w.plane_mut(Layer::Lower).fill(1);
    w.plane_mut(Layer::Right).fill(1);
    // A dry south face at x=8 leaves the eastbound edges swimmable,
    // but that intermediate node no longer qualifies as open water.
    for x in [0, 4, 6, 8, 10, 13, 18] {
        w.plane_mut(Layer::Lower)[x] = 0;
    }
    for (x, span, succeeds) in [(0, 4, true), (6, 4, false), (13, 5, false)] {
        let mut net = Network::new(&w, &r);
        let a = place(&mut net, n(x, 0));
        let end = n(x + span, 0);
        place(&mut net, end);
        net.apply(0, Begin(a, Kind::Water)).unwrap();
        net.apply(0, Step(East)).unwrap();
        let mut run = Replay::new(net.queries(), 1);
        let result = road_command(&mut run, toward(end));
        if succeeds {
            let Ok(Change::Built { road, .. }) = result else {
                panic!("{result:?}")
            };
            assert_eq!(run.network().road(road).unwrap().steps, [East; 4]);
        } else {
            assert!(result.is_err());
            assert_eq!(run.network().state, net.state);
        }
    }
}

#[test]
fn distant_click_limit_is_per_waypoint_and_a_manual_step_can_finish() {
    let w = World::new(64, 32).unwrap().with_fixture_owner(0).unwrap();
    let r = rules();
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(0, 0));
    let end = n(20, 0);
    let b = place(&mut net, end);
    net.apply(0, Begin(a, Kind::Land)).unwrap();
    let mut run = Replay::new(net.queries(), 1234);
    assert_eq!(road_command(&mut run, toward(end)), Err(Error::Blocked));
    assert_eq!(net.state, run.network().state);
    assert_eq!(
        road_command(&mut run, toward(n(19, 0))),
        Ok(Change::Preview(n(19, 0)))
    );
    let Change::Built { road, to } = road_command(
        &mut run,
        Command::Build {
            player: 0,
            edit: Step(East),
        },
    )
    .unwrap() else {
        panic!()
    };
    assert_eq!(b, to);
    assert_eq!(run.network().road(road).unwrap().steps, [East; 20]);
}

#[test]
fn distant_flag_detours_around_a_live_road_instead_of_splitting_it() {
    let w = flat();
    let r = rules();
    let mut net = Network::new(&w, &r);
    let a = place(&mut net, n(3, 8));
    place(&mut net, n(11, 8));
    let old = connect(&mut net, a, Kind::Land, &[East; 8]);
    let c = place(&mut net, n(7, 4));
    let end = n(7, 12);
    place(&mut net, end);
    net.apply(0, Begin(c, Kind::Land)).unwrap();
    let mut run = Replay::new(net.queries(), 1234);
    let Change::Built { road, .. } = road_command(&mut run, toward(end)).unwrap() else {
        panic!()
    };
    let live = run.network();
    assert_eq!(live.road(old), net.road(old));
    assert_eq!(live.counts(), (4, 2));
    assert!(live.road(road).unwrap().steps.len() > 8);
    assert_consistent(live);
}

#[test]
fn promotion_counts_staffed_uses_before_decay_and_follows_both_wrapped_halves() {
    for uses in [99, 100] {
        let w = flat();
        let rules = rules();
        let mut net = Network::new(&w, &rules);
        let a = place(&mut net, n(2, 0));
        place(&mut net, n(22, 0));
        let old = connect(&mut net, a, Kind::Land, &[West; 4]);
        let mut load = Load::default();
        for _ in 0..110 {
            net.count_use(old, &load);
        }
        assert_eq!(net.road_age(old), Some(0));
        load.busy(old, 255);
        for _ in 0..uses {
            net.count_use(old, &load);
        }
        net.state.usage.decay(499);
        let age = if uses == 99 { 98 } else { 100 };
        assert_eq!(net.road_age(old), Some(age));
        let mid = place(&mut net, n(0, 0));
        assert_eq!(net.road_age(old), None);
        let halves: Vec<_> = net.flag(mid).unwrap().exits.into_iter().flatten().collect();
        assert_eq!(halves.len(), 2);
        for &r in &halves {
            assert_eq!(net.road_age(r), Some(age));
            for &p in &net.road(r).unwrap().nodes {
                assert_eq!(
                    net.state.improved_flag(p),
                    uses == 100 && net.flag_at(p).is_some()
                );
            }
        }
        assert_eq!(net.road_byte(n(23, 0)) & 3, if uses == 100 { 2 } else { 1 });
        for frame in (11499..11520).chain(0..499) {
            net.state.usage.decay(frame);
        }
        assert_eq!(
            net.road_age(halves[0]),
            Some(if uses == 99 { 97 } else { 100 })
        );
        net.apply(0, RemoveFlag(mid)).unwrap();
        assert!(net.state.valid_usage());
        assert!(net.state.usage.improved.is_empty());
    }
}

#[test]
fn supplier_ties_live_load_and_recycled_graph_slots() {
    let (w, r) = (flat(), rules());
    let mut net = Network::new(&w, &r);
    let goal = place(&mut net, n(0, 0));
    // West has the earlier permanent ID. East is discovered first.
    let west = place(&mut net, n(22, 0));
    let east = place(&mut net, n(2, 0));
    let mut load = Load::default();
    let select =
        |net: &Network, mode, load: &Load, a, b| net.supplier(goal, mode, load, [b, a].into_iter());
    assert_eq!(select(&net, Mode::Walk, &load, west, east), None);
    let a = connect(&mut net, goal, Kind::Land, &[West; 2]);
    let b = connect(&mut net, goal, Kind::Land, &[East; 2]);
    assert_eq!(select(&net, Mode::Walk, &load, west, east), Some(west));
    load.busy(a, 0);
    load.busy(b, 0);
    load.waiting(west, 8).unwrap();
    assert_eq!(select(&net, Mode::Ware, &load, west, east), Some(east));
    load.busy(b, 6);
    assert_eq!(select(&net, Mode::Ware, &load, west, east), Some(west));
    net.apply(0, RemoveFlag(west)).unwrap();
    let new = place(&mut net, n(22, 0));
    assert_ne!(new, west);
    assert_eq!(net.route(new, goal, Mode::Walk).unwrap().stats.expanded, 0);
    connect(&mut net, goal, Kind::Land, &[West; 2]);
    assert_eq!(select(&net, Mode::Walk, &load, new, east), Some(east));
    assert_eq!(net.route(west, goal, Mode::Walk), Err(Error::MissingFlag));
    let cold = Network::from_queries(net.queries());
    for mode in [Mode::Walk, Mode::Ware] {
        assert_eq!(
            cold.search(new, east, mode, 250, &load),
            net.search(new, east, mode, 250, &load)
        );
    }
}
