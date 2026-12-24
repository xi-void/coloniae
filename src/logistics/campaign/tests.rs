use super::*;
use crate::{
    assets::Map,
    sim::replay::{
        save::{Save, Scenario},
        Command, Replay, Stamp,
    },
};
use std::path::PathBuf;
fn installation() -> PathBuf {
    std::env::var_os("S2_DATA").unwrap().into()
}
fn fixture(chapter: u8, test: impl FnOnce(&mut Network, &mut Logistics, &mut Campaign)) {
    let root = installation();
    let spec = if chapter <= 10 {
        Mission::load(&root, chapter)
    } else {
        Mission::world(&root, chapter - 10)
    }
    .unwrap();
    let mut map = Map::load(&root.join(spec.path())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let (mut n, mut l, mut c) = Campaign::start(
        &mut map.world,
        &rules,
        spec,
        GoldStart::load(&root, Stock::Normal).unwrap(),
    )
    .unwrap();
    test(&mut n, &mut l, &mut c)
}

#[test]
#[ignore = "requires German Gold game files"]
fn all_roman_gate_graphs_fire_once_and_activate_their_map_object() {
    for chapter in 1..=10 {
        fixture(chapter, |net, l, c| {
            assert_eq!(c.rejected_sites(), 0, "chapter {chapter}");
            let (&id, trigger) = c.spec.events.iter().find(|(_, e)| e.counter == 99).unwrap();
            let Trigger::Owned(at) = trigger.trigger else {
                panic!("expected a territory objective")
            };
            // Isolate the installed gate pair independently of the earlier tutorial.
            c.active.fill(None);
            c.active[0] = Some(id);
            c.active[1] = Some(99);
            c.events(net, l);
            assert_eq!(c.result(), ResultState::Playing);
            net.state.claims.insert(at, 0);
            c.events(net, l);
            assert_eq!(c.result(), ResultState::Victory);
            assert_eq!(c.unlocked(), if chapter == 10 { 0 } else { 1 << chapter });
            assert!(c.diary().is_some());
            c.command(Order::Continue, net, l).unwrap();
            c.events(net, l);
            assert_eq!(c.counts[&99], 1);
            assert_eq!(net.queries().object(at), 0xc817, "chapter {chapter}");
        })
    }
}
#[test]
#[ignore = "requires German Gold game files"]
fn world_checks_require_human_survival_and_follow_local_successor_masks() {
    for chapter in 11..=19 {
        fixture(chapter, |net, l, c| {
            let mut rng = GameplayRng::new(0);
            let mut lose = c.clone();
            c.defeated = (1 << c.spec.players()) - 2;
            c.advance(net, l, 157, 158, &mut rng);
            assert_eq!(c.result(), ResultState::Playing);
            c.advance(net, l, 158, 159, &mut rng);
            assert_eq!(c.result(), ResultState::Victory);
            assert_eq!(c.unlocked(), c.spec.successors);
            lose.defeated = 1;
            lose.advance(net, l, 158, 159, &mut rng);
            assert_eq!(lose.result(), ResultState::Defeat);
            assert_eq!(lose.unlocked(), 0);
        })
    }
}
#[test]
#[ignore = "requires German Gold game files"]
fn first_chapter_stock_permission_diary_survey_and_restored_continuation() {
    let root = installation();
    let spec = Mission::load(&root, 1).unwrap();
    let mut map = Map::load(&root.join(spec.path())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let mut run = Replay::mission(
        &mut map.world,
        &rules,
        spec,
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let depot = run.logistics().unwrap().depot();
    assert_eq!(
        (
            depot.stock.boards(),
            depot.stock.helpers(),
            depot.stock.workers[21]
        ),
        (15, 40, 4)
    );
    let flag = run.network().flag(depot.flag).unwrap().position;
    assert_eq!(depot.position, Node { x: 33, y: 39 });
    let c = run.campaign().unwrap();
    assert_eq!(c.enabled, (1 << 0) | (1 << 2) | (1 << 5));
    assert!(!c.permits(BuildingKind::Fortress));
    for _ in 0..12 {
        run.step();
    }
    assert!(run.campaign().unwrap().diary().is_none());
    run.step();
    assert_eq!(run.campaign().unwrap().diary(), Some(0));
    run.schedule(
        Stamp {
            tick: 14,
            sequence: 0,
        },
        Command::Campaign(Order::Continue),
    )
    .unwrap();
    run.schedule(
        Stamp {
            tick: 15,
            sequence: 0,
        },
        Command::Campaign(Order::Survey(flag)),
    )
    .unwrap();
    for _ in 0..3 {
        run.step();
    }
    assert_eq!(run.logistics().unwrap().expeditions().count(), 1);
    assert_eq!(run.logistics().unwrap().depot.stock.workers[21], 3);
    let bytes = Save::capture(&run, "MISS200.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    assert_eq!(&bytes[8..10], &4u16.to_le_bytes());
    let mut restored = Save::decode(&bytes).unwrap().resume(&run).unwrap();
    let mut sounds = BTreeSet::new();
    for _ in 0..5000 {
        let l = run.logistics().unwrap();
        for e in l.expeditions().filter(|e| e.work.is_some()) {
            let frame = l.field_pose(e.id).unwrap();
            assert!(!frame.figure && matches!(frame.picture,314..=329|357..=363));
            sounds.insert(frame.sound);
        }
        run.step();
        restored.step();
    }
    assert!(sounds.contains(&6) && sounds.contains(&31));
    assert!(run.checkpoint() == restored.checkpoint());
    assert_eq!(run.logistics().unwrap().expeditions().count(), 0);
    assert_eq!(run.logistics().unwrap().field.sign_count(), 15);
    assert_eq!(run.logistics().unwrap().depot.stock.workers[21], 4);
}

#[test]
#[ignore = "requires German Gold game files"]
fn second_mission_computer_builds_and_delivers_across_restore() {
    let root = installation();
    let spec = Mission::load(&root, 2).unwrap();
    let mut map = Map::load(&root.join(spec.path())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let mut run = Replay::mission(
        &mut map.world,
        &rules,
        spec,
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    for _ in 0..2500 {
        run.step();
    }
    let save = Save::capture(&run, "MISS201.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let mut resumed = Save::decode(&save).unwrap().resume(&run).unwrap();
    for _ in 0..5500 {
        run.step();
        resumed.step();
    }
    assert!(run.checkpoint() == resumed.checkpoint());
    let side = run.campaign().unwrap().opponents().next().unwrap();
    assert!(side.economy().built > 0);
    assert!(side.workers().count() > 1);
}

pub(super) fn synthetic(test: impl FnOnce(&mut Network, &mut Logistics, &mut Campaign)) {
    use crate::{assets::mission::Start, world::Ground};
    let mut world = World::new(64, 48).unwrap();
    let mut rules = WorldRules::uniform_fixture(Ground::Meadow);
    rules.grounds[1] = Ground::Water;
    for layer in [Layer::Lower, Layer::Right] {
        world.plane_mut(layer)[..8 * 64].fill(1)
    }
    for x in [12, 47] {
        world.plane_mut(Layer::Lower)[9 * 64 + x] |= 0x40
    }
    let spec = Mission {
        chapter: 1,
        world_map: "synthetic".into(),
        enabled: u32::MAX,
        successors: 2,
        actors: [12, 34]
            .map(|x| Start {
                hq: Some(Node { x, y: 14 }),
                ..Default::default()
            })
            .to_vec(),
        ..Default::default()
    };
    let stock = GoldStart {
        priorities: Priorities::new([10; 12], [70; 32], [0; 31]),
        scripts: crate::assets::Scripts::fixture().into(),
        inventory: Inventory::default(),
        speeds: [[8; 4], [16; 4], [20; 4]],
    };
    let (mut n, mut l, mut c) = Campaign::start(&mut world, &rules, spec, stock).unwrap();
    test(&mut n, &mut l, &mut c)
}

#[test]
fn hq_influence_and_wrapping_paths_respect_the_terrain() {
    synthetic(|net, l, c| {
        let at = l.depot.position;
        assert!(c.seen(at));
        assert_eq!(net.queries().owner(at), Some(0));
        assert_eq!(net.queries().owner(Node { x: 23, y: 14 }), None);
        assert_eq!(net.queries().owner(Node { x: 34, y: 14 }), Some(1));
        assert!(field::path(net, at, Node { x: 12, y: 4 }, 16, false).is_none());
        let start = Node { x: 63, y: 5 };
        let end = Node { x: 0, y: 5 };
        let plan = field::path(net, start, end, 1, true).unwrap();
        assert_eq!(plan, VecDeque::from([end]));
        let journey = field::Journey::new(start, VecDeque::from([at]));
        assert!(!journey.valid(net.base.world));
        let base = c.clone();
        c.domain.captured.insert(at, 7);
        assert!(c.rebind(&base, net, l, 0).is_err());
    })
}

#[test]
fn shipyard_consumes_thirteen_boards_before_a_builder_can_found_a_port() {
    synthetic(|net, l, c| {
        let port = Node { x: 12, y: 9 };
        let dest = Node { x: 47, y: 9 };
        let yard = Node { x: 17, y: 11 };
        let mut f = None;
        for (n, kind) in [(port, BuildingKind::Harbor), (yard, BuildingKind::Shipyard)] {
            let id = l.found_site(net, 0, n, kind).unwrap();
            let b = l.works.buildings.get_mut(&id).unwrap();
            b.stage = Stage::Ready;
            b.manned = true;
            b.home = true;
            if n == port {
                let mut d = l.depot.clone();
                d.position = n;
                d.flag = id;
                l.stores.insert(id, d);
                f = Some(id);
            }
        }
        let dock = f.unwrap();
        c.command(Order::Ships(yard), net, l).unwrap();
        assert!(c.command(Order::Expedition(port), net, l).is_err());
        let work = l.building_at(yard).unwrap().flag;
        for count in 1..=13 {
            l.works.buildings.get_mut(&work).unwrap().stock[1] = 1;
            c.maritime.advance(net, l, 46);
            for _ in 0..600 {
                c.maritime.advance(net, l, 47);
            }
            assert_eq!(c.ships().len(), usize::from(count == 13));
            assert_eq!(l.works.production.used[1], count);
        }
        c.command(Order::Expedition(port), net, l).unwrap();
        l.store_mut(dock).stock.wares[1] = 4;
        l.store_mut(dock).stock.wares[2] = 6;
        for _ in 0..800 {
            c.maritime.advance(net, l, 99);
        }
        assert!(!c.ships()[0].expedition);
        // A second run of the same loading request can equip a builder.
        // Conversion and embarkation must account for exactly one worker.
        let mut conversion = c.clone();
        let mut economy = l.clone();
        let mut roads = Network::from_queries(net.queries());
        let stock = &mut economy.store_mut(dock).stock;
        stock.workers[HELPER] = 1;
        stock.wares[Material::Hammer as usize] = 1;
        conversion.maritime.advance(&mut roads, &mut economy, 99);
        let stock = &economy.store(dock).stock;
        assert_eq!(stock.workers[Job::Builder as usize], 1);
        assert_eq!(stock.workers[HELPER], 0);
        assert_eq!(stock.wares[Material::Hammer as usize], 0);
        conversion.maritime.advance(&mut roads, &mut economy, 99);
        assert!(conversion.ships()[0].expedition);
        assert_eq!(economy.store(dock).stock, Inventory::default());
        assert_eq!(
            economy.works.production.equipped[Material::Hammer as usize],
            1
        );

        l.store_mut(dock).stock.workers[Job::Builder as usize] = 1;
        c.maritime.advance(net, l, 99);
        assert!(c.ships()[0].expedition);
        assert_eq!(l.store(dock).stock, Inventory::default());
        assert!(c
            .command(Order::Explore(1, Direction::West), net, l)
            .is_err());
        let mut old = c.clone();
        old.command(Order::Sail(dest), net, l).unwrap();
        c.command(Order::Explore(0, Direction::West), net, l)
            .unwrap();
        assert_eq!(old.ships(), c.ships());
        assert!(c.command(Order::Found, net, l).is_err());
        assert_eq!(net.queries().owner(dest), None);
        for _ in 0..1000 {
            c.maritime.advance(net, l, 99);
        }
        assert!(c.ships()[0].landed());
        assert!(c.command(Order::Land(1), net, l).is_err());
        c.command(Order::Land(0), net, l).unwrap();
        assert!(c.command(Order::Found, net, l).is_err());
        assert!(!c.ships()[0].expedition);
        let b = l.building_at(dest).unwrap();
        assert_eq!(b.stage, Stage::Construction);
        assert_eq!((b.stock[1], b.stock[2]), (4, 6));
        assert_eq!(l.workers[&b.assigned.unwrap()].job, Job::Builder);
    })
}
