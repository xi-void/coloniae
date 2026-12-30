//! Changes to the physical map can outlive the settlement that made them.
use super::*;
use crate::{
    assets::mission::Start,
    sim::replay::Outcome,
    world::{Ground, Road},
};

fn connect(run: &mut Replay, from: Node, to: Node, manual: &[Direction]) -> Vec<Node> {
    let mut issue = |command| {
        let tick = run.simulation().ticks() + 1;
        run.schedule(Stamp { tick, sequence: 0 }, command).unwrap();
        let applied = run.step();
        let Outcome::Build(Ok(change)) = applied[0].outcome else {
            panic!("road command failed: {applied:?}");
        };
        change
    };
    let mut result = issue(Command::BeginLand {
        player: 0,
        at: from,
    });
    if manual.is_empty() {
        result = issue(Command::RoadTo { player: 0, at: to });
    }
    for &d in manual {
        result = issue(Command::Build {
            player: 0,
            edit: Edit::Step(d),
        });
    }
    let Change::Built { road, .. } = result else {
        panic!("unfinished road")
    };
    let path = &run.network().road(road).unwrap().nodes;
    assert_eq!(path.last(), Some(&to));
    path.clone()
}

#[test]
fn cleared_forest_opens_both_road_modes_without_a_network_edit() {
    let mut world = World::new(64, 48).unwrap();
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let from = Node { x: 12, y: 15 };
    let tree = from.adjacent(Direction::East);
    let to = tree.adjacent(Direction::East);
    let i = (tree.y * world.width() + tree.x) as usize;
    world.plane_mut(Layer::ObjectHigh)[i] = 0xc4;
    world.plane_mut(Layer::ObjectLow)[i] = 0x31;
    world.plane_mut(Layer::Sites)[i] = 0x68;
    let spec = Mission {
        chapter: 1,
        actors: [12, 34, 54]
            .map(|x| Start {
                hq: Some(Node { x, y: 14 }),
                ..Default::default()
            })
            .into(),
        ..Default::default()
    };
    let (mut net, mut l, mut c) =
        Campaign::start(&mut world, &rules, spec, fixture_stock()).unwrap();
    l.edit(&mut net, 0, Edit::Place(to)).unwrap();
    c.sync_occupancy(&mut net, &l);
    let revision = net.revision();
    let east = |net: &Network| {
        net.queries()
            .road_step(from, Direction::East, Road::Land, 0)
    };
    assert!(!east(&net));
    for word in [0xd79f, 0] {
        c.rivals[1].on_map(&mut net, |view, _, _| view.set_object(tree, word));
        c.sync_occupancy(&mut net, &l);
        assert_eq!(net.revision(), revision);
        assert_eq!(net.queries().object(tree), word);
        assert!(east(&net));
        c.rivals[0].on_map(&mut net, |view, _, _| assert!(east(view)));
    }
    let mut run = Replay::prepared(net, l, 1234).with_test_campaign(c);
    let bytes = Save::capture(&run, "synthetic.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let mut restored = Save::decode(&bytes).unwrap().resume(&run).unwrap();
    assert!(restored.checkpoint() == run.checkpoint());
    assert_eq!(
        connect(&mut run, from, to, &[Direction::East; 2]),
        [from, tree, to]
    );
    assert_eq!(connect(&mut restored, from, to, &[]), [from, tree, to]);
}

#[test]
fn regrowth_and_harvest_change_writer_without_resurrecting_old_objects() {
    synthetic(|net, l, c| {
        let at = Node { x: 15, y: 15 };
        net.set_object(at, 0);
        c.sync_occupancy(net, l);
        for word in [0xc431, 0xcc02, 0xd003] {
            c.rivals[0].on_map(net, |view, _, _| view.set_object(at, word));
            c.sync_occupancy(net, l);
            assert_eq!(net.queries().object(at), word);
            assert!(net.queries().site(at).road_blocked);
            assert_eq!(net.check_site(0, at), Err(Error::InvalidSite));
            net.set_object(at, 0);
            c.sync_occupancy(net, l);
            assert_eq!(net.queries().object(at), 0);
            assert!(!net.queries().site(at).road_blocked);
            c.rivals[0].on_map(net, |view, _, _| assert_eq!(view.queries().object(at), 0));
        }
    });
}

#[test]
fn restored_decay_deadline_cannot_clear_a_rivals_live_tree() {
    synthetic(|net, l, c| {
        let at = Node { x: 15, y: 15 };
        // Older files could record a stump and a new tree separately.
        // Recreate the first projection after decoding such a file.
        net.state.objects.insert(at, 0xd79f);
        c.rivals[0].topology.objects.insert(at, 0xc431);
        net.state.foreign.revisions.clear();
        c.sync_occupancy(net, l);
        assert_eq!(net.queries().object(at), 0xc431);
        l.works.decaying.insert(l.tick, vec![at]);
        l.decay(net);
        c.sync_occupancy(net, l);
        assert_eq!(net.queries().object(at), 0xc431);
        assert!(net.queries().site(at).road_blocked);
    });
}

#[test]
#[ignore = "requires German Gold and a private copy of Roman IV at tick 309066"]
fn roman_iv_guardhouse_road() {
    let Some(path) = std::env::var_os("S2_GUARDHOUSE_SAVE") else {
        return;
    };
    let root = installation();
    let bytes = std::fs::read(path).unwrap();
    let save = Save::decode(&bytes).unwrap();
    assert_eq!(save.tick(), 309066);
    assert_eq!(save.map(), "DATA/MAPS/MISS203.WLD");
    assert_eq!(&bytes[14..18], &0x474a3f8bu32.to_le_bytes());
    assert!(save.encode().unwrap() == bytes);
    let mut map = Map::load(&root.join(save.map())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let mut base = Replay::mission(
        &mut map.world,
        &rules,
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    base.initialize_reserve();
    let from = Node { x: 97, y: 79 };
    let to = Node { x: 102, y: 78 };
    let mut run = save.resume(&base).unwrap();
    let q = run.network().queries();
    for y in 78..=79 {
        for x in 98..=100 {
            let at = Node { x, y };
            assert_eq!(run.world().object(at) & 0xfc00, 0xc400);
            assert_eq!(q.object(at), 0);
            assert_eq!(q.owner(at), Some(0));
            assert!(q.terrain(at).meadow());
            assert!(!q.border(at) && !q.site(at).marked && !q.site(at).road_blocked);
        }
    }
    for (at, word) in [
        (Node { x: 97, y: 80 }, 0xc4b2),
        (Node { x: 97, y: 68 }, 0xc817),
        (Node { x: 97, y: 78 }, 0x4000),
    ] {
        assert_eq!(q.object(at), word);
        assert!(q.site(at).road_blocked);
    }
    let mut auto = Save::decode(&bytes).unwrap().resume(&base).unwrap();
    use Direction::*;
    let path = connect(&mut run, from, to, &[East, East, East, East, NorthEast]);
    assert_eq!(path[3], Node { x: 100, y: 79 });
    assert_eq!(connect(&mut auto, from, to, &[]).len(), 6);
    let built = Save::capture(&auto, "DATA/MAPS/MISS203.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let mut twin = Save::decode(&built).unwrap().resume(&base).unwrap();
    assert!(auto.checkpoint() == twin.checkpoint());
    for _ in 0..128 {
        assert_eq!(auto.step(), twin.step());
    }
    assert!(auto.checkpoint() == twin.checkpoint());
}
