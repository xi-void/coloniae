use super::*;
use crate::{
    assets::mission::Start,
    sim::replay::{
        save::{Save, Scenario},
        Command, Outcome, Replay, Stamp,
    },
    world::Ground,
};
use Material::*;

const PORTS: [Node; 4] = [
    Node { x: 12, y: 9 },
    Node { x: 40, y: 9 },
    Node { x: 68, y: 9 },
    Node { x: 40, y: 41 },
];

fn depot(n: &mut Network, l: &mut Logistics, p: Node) -> FlagId {
    let id = l.found_site(n, 0, p, BuildingKind::Harbor).unwrap();
    let b = l.works.buildings.get_mut(&id).unwrap();
    b.stage = Stage::Ready;
    b.completed = Some(0);
    b.home = true;
    b.manned = true;
    l.works.vacant.remove(&id);
    l.works.index(id);
    let mut d = l.depot.clone();
    d.position = p;
    d.flag = id;
    l.stores.insert(id, d);
    id
}

const SOUTH: Node = Node { x: 68, y: 41 };

/// Three islands opening onto the northern sea, a fourth port opening onto
/// an isolated southern sea. No stock, ships or land claims from a real game.
pub(super) fn islands(test: impl FnOnce(Network, Logistics, Campaign, [FlagId; 4])) {
    let mut world = World::new(96, 64).unwrap();
    let mut rules = WorldRules::uniform_fixture(Ground::Meadow);
    rules.grounds[1] = Ground::Water;
    for layer in [Layer::Lower, Layer::Right] {
        let faces = world.plane_mut(layer);
        for y in 0..64 {
            for x in 0..96 {
                if y < 8
                    || (32..40).contains(&y)
                    || (y < 23 && ((24..30).contains(&x) || (52..58).contains(&x) || x >= 84))
                {
                    faces[y * 96 + x] = 1;
                }
            }
        }
        faces[23 * 96..26 * 96].fill(1);
    }
    for p in PORTS.into_iter().chain([SOUTH]) {
        world.plane_mut(Layer::Lower)[(p.y * 96 + p.x) as usize] |= 0x40;
    }
    // Unoccupied northern landing for an expedition.
    world.plane_mut(Layer::Lower)[9 * 96 + 79] |= 0x40;
    let spec = Mission {
        chapter: 4,
        world_map: "synthetic".into(),
        enabled: u32::MAX,
        actors: vec![Start {
            hq: Some(Node { x: 17, y: 9 }),
            ..Default::default()
        }],
        ..Default::default()
    };
    let start = GoldStart {
        priorities: Priorities::new([10; 12], [70; 32], [0; 31]),
        scripts: crate::assets::Scripts::fixture().into(),
        inventory: Inventory::default(),
        speeds: [[8; 4], [16; 4], [20; 4]],
    };
    let (mut n, mut l, mut c) = Campaign::start(&mut world, &rules, spec, start).unwrap();
    c.maritime.colonies.extend(PORTS);
    c.borders(&mut n, &mut l);
    let docks = PORTS.map(|p| depot(&mut n, &mut l, p));
    c.maritime.launch(Node { x: 13, y: 6 });
    test(n, l, c, docks);
}

pub(super) fn road(n: &mut Network, l: &mut Logistics, from: FlagId, length: usize) -> RoadId {
    l.edit(n, 0, Edit::Begin(from, Kind::Land)).unwrap();
    let mut result = None;
    for _ in 0..length {
        result = Some(l.edit(n, 0, Edit::Step(Direction::East)).unwrap());
    }
    let Some(Change::Built { road, .. }) = result else {
        panic!("no endpoint")
    };
    road
}

fn interrupt(run: &mut Replay, road: RoadId, home: Node, reconnect: u64) {
    let now = run.simulation().ticks();
    for (offset, command) in [
        (
            1,
            Command::Build {
                player: 0,
                edit: Edit::RemoveRoad(road),
            },
        ),
        (
            reconnect,
            Command::BeginLand {
                player: 0,
                at: PORTS[0].adjacent(Direction::SouthEast),
            },
        ),
        (
            reconnect + 1,
            Command::RoadTo {
                player: 0,
                at: home,
            },
        ),
    ] {
        run.schedule(
            Stamp {
                tick: now + offset,
                sequence: 0,
            },
            command,
        )
        .unwrap();
    }
}

fn resume<'a>(run: &Replay<'a>) -> Replay<'a> {
    let bytes = Save::capture(run, "synthetic.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let copy = Save::decode(&bytes).unwrap().resume(run).unwrap();
    assert!(run.checkpoint() == copy.checkpoint());
    copy
}

fn policy(l: &mut Logistics, f: FlagId, item: StockItem, p: Policy) {
    assert!(l.manage(0, Manage::Storage(f, item, p)));
}

fn check_inventory(run: &Replay, initial: &Overview) {
    let l = run.logistics().unwrap();
    let totals = run.overview();
    let stats = l.production_stats();
    for m in Material::ALL {
        let i = m as usize;
        let construction = match m {
            Board => l.economy().boards_used,
            Stone => l.economy().stones_used,
            _ => 0,
        };
        assert_eq!(
            u64::from(initial.wares[i]) + stats.produced[i],
            u64::from(totals.wares[i])
                + stats.used[i]
                + stats.equipped[i]
                + construction
                + l.lost[i],
            "{m:?} at tick {}",
            l.tick
        );
    }
    let workers = |o: &Overview| o.workers.iter().copied().map(u64::from).sum::<u64>();
    assert_eq!(
        workers(initial) + l.counts.arrivals,
        workers(&totals),
        "workers at tick {}",
        l.tick
    );
    assert!(run
        .campaign()
        .unwrap()
        .maritime
        .valid_freight(run.world(), l));
}

#[test]
fn independent_seas_dispatch_only_reachable_hulls() {
    islands(|mut n, mut l, mut c, [a, b, _, e]| {
        c.maritime.colonies.insert(SOUTH);
        c.borders(&mut n, &mut l);
        let south = depot(&mut n, &mut l, SOUTH);
        for (port, m) in [(a, Fish), (e, Sword)] {
            policy(&mut l, port, StockItem::Ware(m), Policy::Export);
            l.store_mut(port).stock.wares[m as usize] = 1;
        }
        let f = &mut c.maritime;
        f.advance(&mut n, &mut l, 99);
        assert_eq!(l.store(e).stock.wares[Sword as usize], 1);
        f.launch(Node { x: 41, y: 38 });
        f.advance(&mut n, &mut l, 99);
        assert!(f.busy(0) && f.busy(1));
        for _ in 0..800 {
            f.advance(&mut n, &mut l, 47);
        }
        assert_eq!(l.store(b).stock.wares[Fish as usize], 1);
        assert_eq!(l.store(south).stock.wares[Sword as usize], 1);
        assert_eq!(f.freight.physical().count(), 0);
    });
}

#[test]
fn export_is_physical_and_interrupted_delivery_waits_for_a_friendly_port() {
    islands(|mut n, mut l, mut c, [a, b, d, e]| {
        let item = StockItem::Ware(Coin);
        policy(&mut l, a, item, Policy::Export);
        policy(&mut l, d, item, Policy::Stop);
        l.store_mut(a).stock.wares[Coin as usize] = 1;
        let f = &mut c.maritime;
        for _ in 0..400 {
            f.advance(&mut n, &mut l, 99);
            if matches!(f.freight.trips.get(&0), Some(Voyage::Delivery { .. })) {
                break;
            }
        }
        assert_eq!(f.freight_wares(Coin as usize), 1);
        assert!(f.busy(0));
        assert_eq!(l.store(a).stock.wares[Coin as usize], 0);
        let id = f.freight.physical().next().unwrap().cargo.id();
        assert_eq!(f.freight.physical().next().unwrap().lane.to, b);
        assert!(l.demolish(&mut n, 0, PORTS[1]));
        c.removed(&mut n, &mut l, PORTS[1], b);
        let f = &mut c.maritime;
        for _ in 0..800 {
            f.advance(&mut n, &mut l, 99);
        }
        assert_eq!(l.store(e).stock.wares[Coin as usize], 0);
        assert_eq!(f.freight.physical().next().unwrap().cargo.id(), id);
        assert!(f.valid_freight(n.base.world, &l));
        assert!(matches!(
            f.freight.trips.get(&0),
            Some(Voyage::Delivery { port: None, .. })
        ));
        let mut run = Replay::prepared(n, l, 75).with_test_campaign(c);
        let mut twin = resume(&run);
        for replay in [&mut run, &mut twin] {
            replay
                .schedule(
                    Stamp {
                        tick: 1,
                        sequence: 0,
                    },
                    Command::Manage(Manage::Storage(d, item, Policy::Stop)),
                )
                .unwrap();
        }
        for _ in 0..1300 {
            assert_eq!(run.step(), twin.step());
        }
        assert!(run.checkpoint() == twin.checkpoint());
        let f = &run.campaign().unwrap().maritime;
        assert!(!f.busy(0));
        assert_eq!(
            run.logistics().unwrap().store(d).stock.wares[Coin as usize],
            1
        );
        assert_eq!(f.freight_wares(Coin as usize), 0);
    })
}

#[test]
fn waiting_cargo_lost_at_source_but_aboard_workers_keep_their_rank() {
    islands(|mut n, mut l, mut c, [a, b, _, _]| {
        let lane = Lane { from: a, to: b };
        let item = StockItem::Worker(Job::General);
        policy(&mut l, a, item, Policy::Export);
        l.store_mut(a).stock.workers[Job::General as usize] = 1;
        let f = &mut c.maritime;
        for _ in 0..400 {
            f.advance(&mut n, &mut l, 99);
            if matches!(f.freight.trips.get(&0), Some(Voyage::Delivery { .. })) {
                break;
            }
        }
        assert!(matches!(
            f.freight.physical().next().unwrap().cargo,
            Cargo::Worker(_, Job::General)
        ));
        l.store_mut(a).stock.wares[Water as usize] = 1;
        f.freight
            .stage(&mut l, lane, b, StockItem::Ware(Water), true);
        l.store_mut(a).stock.workers[Job::Minter as usize] = 1;
        f.freight
            .stage(&mut l, lane, b, StockItem::Worker(Job::Minter), true);
        let Cargo::Worker(id, Job::Minter) = f.freight.waiting.last().unwrap().cargo else {
            panic!("expected waiting minter");
        };
        assert!(l.demolish(&mut n, 0, PORTS[0]));
        c.removed(&mut n, &mut l, PORTS[0], a);
        assert_eq!(l.lost[Water as usize], 1);
        let worker = &l.workers[&id];
        assert_eq!(worker.job, Job::Minter);
        assert_eq!(worker.node, PORTS[0]);
        assert!(matches!(worker.duty, Duty::Homeless(_)));
        for _ in 0..1300 {
            c.maritime.advance(&mut n, &mut l, 99);
        }
        assert_eq!(l.store(b).stock.workers[Job::General as usize], 1);
        assert_eq!(c.maritime.freight.physical().count(), 0);
    })
}

#[test]
fn two_vessels_share_congestion_without_double_collecting() {
    islands(|mut n, mut l, mut c, [a, b, _, _]| {
        let lane = Lane { from: a, to: b };
        let f = &mut c.maritime;
        f.launch(Node { x: 12, y: 5 });
        let manifest = [
            (StockItem::Ware(Fish), 23),
            (StockItem::Worker(Job::Donkey), 5),
            (StockItem::Ware(Hammer), 7),
            (StockItem::Ware(Sword), 20),
        ];
        for (item, quantity) in manifest {
            policy(&mut l, a, item, Policy::Export);
            let stock = &mut l.store_mut(a).stock;
            match item {
                StockItem::Ware(m) => stock.wares[m as usize] = quantity,
                StockItem::Worker(j) => stock.workers[j as usize] = quantity,
            }
            for _ in 0..quantity {
                f.freight.stage(&mut l, lane, b, item, true);
            }
        }
        f.advance(&mut n, &mut l, 99);
        assert_eq!(f.freight.trips.len(), 2);
        let mut peak = 0;
        for _ in 0..1400 {
            f.advance(&mut n, &mut l, 47);
            for trip in f.freight.trips.values() {
                if let Voyage::Delivery { loads, .. } = trip {
                    peak = peak.max(loads.len());
                    assert!(loads.len() <= CAPACITY);
                }
            }
            for (item, quantity) in manifest {
                let stock = &l.store(b).stock;
                let delivered = match item {
                    StockItem::Ware(m) => stock.wares[m as usize],
                    StockItem::Worker(j) => stock.workers[j as usize],
                };
                let moving = f
                    .freight
                    .physical()
                    .filter(|s| s.cargo.item() == item)
                    .count();
                assert_eq!(moving + usize::from(delivered), usize::from(quantity));
            }
            assert!(f.valid_freight(n.base.world, &l));
        }
        assert_eq!(peak, 40);
        assert_eq!(f.freight.physical().count(), 0);
    })
}

#[test]
fn demolition_cancels_only_its_unlaunched_inland_reservation() {
    islands(|mut n, mut l, mut c, [a, b, _, _]| {
        l.depot.stock.wares[Board as usize] = 2;
        road(&mut n, &mut l, a, 5);
        c.maritime.prepare(&mut l, PORTS[1]).unwrap();
        c.maritime.advance(&mut n, &mut l, 99);
        let q = &c.maritime.freight;
        assert_eq!(q.inland.len(), 1);
        let Cargo::Ware(id, Board, _) = q.inland.values().next().unwrap().cargo else {
            panic!("expected a board for the expedition");
        };
        assert_eq!(l.ware(id).unwrap().location, Location::Reserved);
        let other = l.reserve(Board, a, true, l.tick);
        assert!(l.demolish(&mut n, 0, PORTS[1]));
        c.removed(&mut n, &mut l, PORTS[1], b);
        assert!(c.maritime.freight.inland.is_empty());
        assert!(l.ware(id).is_none());
        assert!(l.ware(other).is_some());
        assert_eq!(l.requests, [other]);
        assert_eq!(l.stock_left(&l.depot, Board), 1);
        assert_eq!(l.depot.stock.wares[Board as usize], 2);
    });
}

#[test]
fn ready_expedition_can_take_a_hull_between_freight_pulses() {
    islands(|mut n, mut l, mut c, [a, b, _, _]| {
        let lane = Lane { from: a, to: b };
        let item = StockItem::Ware(Fish);
        policy(&mut l, a, item, Policy::Export);
        l.store_mut(a).stock.wares[Fish as usize] = 41;
        let f = &mut c.maritime;
        for _ in 0..41 {
            f.freight.stage(&mut l, lane, b, item, true);
        }
        f.advance(&mut n, &mut l, 99);
        // While the only freighter is at sea, its destination gets ready.
        l.store_mut(b).stock.workers[Job::Builder as usize] = 1;
        for m in [Board, Stone] {
            l.store_mut(b).stock.wares[m as usize] = required(m);
        }
        f.prepare(&mut l, PORTS[1]).unwrap();
        for _ in 0..800 {
            f.advance(&mut n, &mut l, 47);
            if l.store(b).stock.wares[Fish as usize] == 40 {
                break;
            }
        }
        assert_eq!(l.store(b).stock.wares[Fish as usize], 40);
        assert_eq!(f.freight.waiting.len(), 1);
        assert!(!f.busy(0));
        f.advance(&mut n, &mut l, 99);
        assert!(f.vessels[0].expedition);
        f.launch(Node { x: 12, y: 5 });
        for _ in 0..800 {
            f.advance(&mut n, &mut l, 99);
        }
        assert_eq!(l.store(b).stock.wares[Fish as usize], 41);
        assert!(f.vessels[0].expedition);
    });
}

#[test]
fn loss_of_a_road_after_the_harbor_phase_releases_the_inland_claim() {
    islands(|mut n, mut l, mut c, [a, _, _, _]| {
        l.depot.stock.wares[Board as usize] = 1;
        let link = road(&mut n, &mut l, a, 5);
        c.maritime.prepare(&mut l, PORTS[1]).unwrap();
        c.maritime.advance(&mut n, &mut l, 99);
        assert_eq!(c.maritime.freight.inland.len(), 1);
        // Simulate the late road retirement during border recalculation.
        l.edit(&mut n, 0, Edit::RemoveRoad(link)).unwrap();
        assert!(l.requests.is_empty());
        c.maritime.prune_inland(&l);
        assert!(c.maritime.freight.inland.is_empty());
        assert_eq!(l.stock_left(&l.depot, Board), 1);
        let run = Replay::prepared(n, l, 374).with_test_campaign(c);
        resume(&run);
    });
}

#[test]
fn diverted_builder_leaves_the_manifest_before_the_next_checkpoint() {
    islands(|mut n, mut l, mut c, [a, b, _, _]| {
        l.depot.stock.workers[HELPER] = 4;
        l.depot.stock.workers[Job::Builder as usize] = 1;
        let road = road(&mut n, &mut l, a, 5);
        let home = n.flag(l.depot.flag).unwrap().position;
        c.maritime.prepare(&mut l, PORTS[1]).unwrap();
        let mut run = Replay::prepared(n, l, 941).with_test_campaign(c);
        let initial = run.overview();
        let id = (0..1000)
            .find_map(|_| {
                run.step();
                run.campaign()
                    .unwrap()
                    .maritime
                    .freight
                    .inland
                    .values()
                    .find_map(|s| match s.cargo {
                        Cargo::Worker(id, Job::Builder) => Some(id),
                        _ => None,
                    })
            })
            .expect("builder dispatched to the quay");
        interrupt(&mut run, road, home, 400);
        let mut twin = resume(&run);
        let mut diverted = false;
        for offset in 1..=2400 {
            let applied = run.step();
            assert_eq!(applied, twin.step());
            for event in applied {
                assert!(matches!(event.outcome, Outcome::Build(Ok(_))), "{event:?}");
            }
            let l = run.logistics().unwrap();
            let c = run.campaign().unwrap();
            let returned = l
                .workers
                .get(&id)
                .is_some_and(|w| w.duty == Duty::Returning && w.home == l.depot.flag);
            if returned {
                assert!(!c.maritime.freight.inland.contains_key(&Receipt::Person(id)));
                assert_eq!(l.store(a).stock.workers[Job::Builder as usize], 0);
            }
            if offset == 1 || (returned && !diverted) || offset == 399 {
                assert!(run.checkpoint() == twin.checkpoint());
                twin = resume(&run);
            }
            diverted |= returned;
            if offset == 399 {
                assert_eq!(l.depot.stock.workers[Job::Builder as usize], 1);
            }
            check_inventory(&run, &initial);
        }
        assert!(diverted);
        assert!(run.campaign().unwrap().preparation(b).unwrap().1);
        assert!(run.checkpoint() == twin.checkpoint());
    });
}

#[test]
fn interrupted_construction_recovers_then_reinforces_and_trains_overseas() {
    islands(|mut n, mut l, c, [a, b, _, _]| {
        l.depot.stock.workers[HELPER] = 8;
        l.depot.stock.workers[Job::Builder as usize] = 1;
        l.depot.stock.workers[Job::Private as usize] = 2;
        l.depot.stock.wares[Board as usize] = 2;
        l.depot.stock.wares[Coin as usize] = 8;
        for _ in 0..10 {
            assert!(l.manage(0, Manage::Military(4, true)));
        }
        let link = road(&mut n, &mut l, a, 5);
        let home = n.flag(l.depot.flag).unwrap().position;
        let at = Node { x: 42, y: 9 };
        let site = l.found_site(&mut n, 0, at, BuildingKind::Barracks).unwrap();
        road(&mut n, &mut l, b, 2);
        let mut run = Replay::prepared(n, l, 457).with_test_campaign(c);
        let initial = run.overview();
        let mut after_cut = None;
        let mut soldiers = BTreeSet::new();
        let mut coins = BTreeSet::new();
        let mut twin: Option<Replay> = None;
        for tick in 1..=15_000 {
            let applied = run.step();
            if let Some(t) = &mut twin {
                assert_eq!(applied, t.step());
            }
            for event in applied {
                if event.command == Command::Manage(Manage::Coins(site, true)) {
                    assert_eq!(event.outcome, Outcome::Campaign(Ok(())));
                } else {
                    assert!(matches!(event.outcome, Outcome::Build(Ok(_))), "{event:?}");
                }
            }
            let l = run.logistics().unwrap();
            let f = &run.campaign().unwrap().maritime.freight;
            for s in f.physical() {
                match s.cargo {
                    Cargo::Worker(id, Job::Private) => {
                        soldiers.insert(id);
                    }
                    Cargo::Ware(id, Coin, _) => {
                        coins.insert(id);
                    }
                    _ => {}
                }
            }
            if tick % 37 == 0 {
                check_inventory(&run, &initial);
            }
            let carried = |s: &Shipment| match s.cargo {
                Cargo::Ware(id, Board, _) => {
                    matches!(l.ware(id).unwrap().location, Location::Carried(_))
                }
                _ => false,
            };
            if l.building(site).unwrap().completed == Some(tick) {
                assert!(!l.management().coins(site));
                for replay in std::iter::once(&mut run).chain(twin.iter_mut()) {
                    replay
                        .schedule(
                            Stamp {
                                tick: tick + 1,
                                sequence: 0,
                            },
                            Command::Manage(Manage::Coins(site, true)),
                        )
                        .unwrap();
                }
            } else if after_cut.is_none() && f.inland.values().any(carried) {
                interrupt(&mut run, link, home, 800);
                after_cut = Some(tick + 2);
            } else if after_cut == Some(tick) {
                twin = Some(resume(&run));
            }
        }
        assert!(run.checkpoint() == twin.unwrap().checkpoint());
        check_inventory(&run, &initial);
        let l = run.logistics().unwrap();
        assert_eq!(soldiers.len(), 2);
        assert_eq!(
            l.garrison_inside(l.building(site).unwrap(), run.campaign()),
            2
        );
        assert!(coins.len() >= 4);
        assert!(l.production_stats().promotions >= 4);
        assert_eq!(l.lost[Board as usize], 0);
    })
}

fn production_chain(
    mut n: Network<'_>,
    mut l: Logistics,
    mut c: Campaign,
    [a, b, d, e]: [FlagId; 4],
    logs: u16,
) -> (Replay<'_>, [FlagId; 3], Node) {
    c.maritime.launch(Node { x: 22, y: 3 });
    l.depot.stock.workers[HELPER] = 20;
    l.depot.stock.workers[Job::Builder as usize] = 4;
    l.depot.stock.workers[Job::Carpenter as usize] = 3;
    // Only enough initial boards for the two overseas sawmills.
    // The home shipyard needs overseas production and a returning worker.
    l.store_mut(b).stock.workers[Job::Shipwright as usize] = 1;
    l.depot.stock.wares[Board as usize] = 4;
    l.depot.stock.wares[Stone as usize] = 12;
    l.depot.stock.wares[Log as usize] = logs;
    road(&mut n, &mut l, a, 5);
    let sites = [b, d, e].map(|f| {
        let at = Node {
            x: l.store(f).position.x + 2,
            y: l.store(f).position.y,
        };
        let site = l.found_site(&mut n, 0, at, BuildingKind::Sawmill).unwrap();
        road(&mut n, &mut l, f, 2);
        site
    });
    let mut run = Replay::prepared(n, l, 743).with_test_campaign(c);
    let yard = Node { x: 10, y: 9 };
    for (sequence, command) in [
        Command::Found {
            player: 0,
            at: yard,
            kind: BuildingKind::Shipyard,
        },
        Command::BeginLand {
            player: 0,
            at: yard.adjacent(Direction::SouthEast),
        },
        Command::RoadTo {
            player: 0,
            at: PORTS[0].adjacent(Direction::SouthEast),
        },
    ]
    .into_iter()
    .enumerate()
    {
        run.schedule(
            Stamp {
                tick: 4000,
                sequence: sequence as u32,
            },
            command,
        )
        .unwrap();
    }
    (run, sites, yard)
}

#[test]
fn inland_orders_cross_the_sea_and_return_as_finished_goods() {
    islands(|n, l, c, ports| {
        let [a, b, d, _] = ports;
        let soak = std::env::var_os("S2_MARITIME_SOAK").is_some();
        let (mut run, sites, yard) = production_chain(n, l, c, ports, if soak { 300 } else { 24 });
        let initial = run.overview();
        let mut states = [false; 5];
        let mut workers = BTreeSet::new();
        let mut boards = BTreeSet::new();
        let mut returned = BTreeSet::new();
        let mut shipwright = false;
        let mut twin = None;
        let mut peak = 0;
        let until = if soak { 100_000 } else { 15_000 };
        let start = std::time::Instant::now();
        for tick in 1..=until {
            let applied = run.step();
            for event in &applied {
                assert!(
                    matches!(event.outcome, Outcome::Found(Ok(_)) | Outcome::Build(Ok(_))),
                    "{event:?}"
                );
            }
            if let Some(other) = &mut twin {
                let t: &mut Replay = other;
                assert_eq!(applied, t.step());
            }
            if tick % 37 == 0 {
                check_inventory(&run, &initial);
            }
            let l = run.logistics().unwrap();
            let f = &run.campaign().unwrap().maritime;
            peak = peak.max(f.freight.trips.len());
            for s in f.freight.physical() {
                match s.cargo {
                    Cargo::Worker(id, Job::Carpenter) => {
                        workers.insert(id);
                    }
                    Cargo::Worker(_, Job::Shipwright) if s.lane.to == a => {
                        shipwright = true;
                    }
                    Cargo::Ware(id, Board, _) if s.lane.to == a => {
                        returned.insert(id);
                    }
                    Cargo::Ware(id, Board, _) => {
                        boards.insert(id);
                    }
                    _ => {}
                }
            }
            // Save exactly when an unloaded board has acquired its next
            // inland reservation, before the next porter has picked it up.
            let onward = boards.iter().any(|id| {
                l.ware(*id).is_some_and(|v| {
                    sites.contains(&v.target)
                        && [b, d].contains(&v.source)
                        && v.location == Location::Reserved
                        && l.requests.contains(id)
                })
            });
            let now = [
                !f.freight.inland.is_empty(),
                !f.freight.waiting.is_empty(),
                f.freight
                    .trips
                    .values()
                    .any(|t| matches!(t, Voyage::Pickup(_))),
                f.freight
                    .trips
                    .values()
                    .any(|t| matches!(t, Voyage::Delivery { .. })),
                onward,
            ];
            if now
                .iter()
                .zip(states)
                .any(|(&active, seen)| active && !seen)
                || tick % 2000 == 0
            {
                for (seen, active) in states.iter_mut().zip(now) {
                    *seen |= active;
                }
                if let Some(t) = &twin {
                    assert!(run.checkpoint() == t.checkpoint());
                }
                twin = Some(resume(&run));
            }
        }
        let l = run.logistics().unwrap();
        let stats = l.production_stats();
        eprintln!("ticks={until} elapsed={:?} active={peak} states={states:?} workers={} boards={} produced={} returned={} boats={} delivered={}", start.elapsed(),workers.len(),boards.len(), stats.produced[Board as usize], returned.len(), stats.produced[Boat as usize], l.counts.delivered);
        assert!(states.into_iter().all(|v| v));
        assert!(run.checkpoint() == twin.unwrap().checkpoint());
        assert_eq!(peak, 2);
        assert_eq!(workers.len(), 2);
        assert_eq!(boards.len(), 4);
        assert!(shipwright);
        for f in &sites[..2] {
            assert!(l.building(*f).unwrap().staffed());
        }
        assert!(!l.building(sites[2]).unwrap().staffed());
        assert!(l.building_at(yard).unwrap().staffed());
        assert_eq!(
            stats.produced[Board as usize],
            u64::from(initial.wares[Log as usize])
        );
        assert!(returned.len() > 2);
        assert!(stats.produced[Boat as usize] >= if soak { 100 } else { 1 });
        check_inventory(&run, &initial);
    })
}

/// Portable profile with no installation or save dependencies. Timing probes
/// run on copies of the live economy just before a normal harbor pulse.
#[test]
#[ignore = "opt-in maritime performance measurements"]
fn four_port_freight_profile() {
    use std::{
        hint::black_box,
        time::{Duration, Instant},
    };

    fn report(name: &str, mut values: Vec<u64>) {
        values.sort_unstable();
        let n = values.len();
        assert!(n > 0);
        eprintln!(
            "{name} n={n} mean={:.2} p50={} p95={} max={}",
            values.iter().sum::<u64>() as f64 / n as f64,
            values[(n - 1) / 2],
            values[(95 * n).div_ceil(100) - 1],
            values[n - 1],
        );
    }

    islands(|n, l, c, ports| {
        let (mut run, _, _) = production_chain(n, l, c, ports, 300);
        let initial = run.overview();
        let mut balance = Vec::new();
        let mut routing = Vec::new();
        let mut queued = BTreeMap::new();
        let mut boarded = BTreeSet::new();
        let mut quay_wait = Vec::new();
        let mut order_wait = Vec::new();
        let mut elapsed = Duration::ZERO;
        let ticks = 100_000u64;

        for tick in 1..=ticks {
            if run.simulation().frame() % 100 == 98 {
                let net = run.network();
                let mut probe = run.campaign().unwrap().maritime.clone();
                let mut stores = run.logistics().unwrap().clone();
                let from = probe.vessels[balance.len() % 2].position();
                // Warm the water components, excluding the one-time map
                // scan. Rotate across the three reachable destinations.
                let at = PORTS[balance.len() % 3];
                assert!(probe.can_dock(net, from, at));
                let start = Instant::now();
                let path = probe.sea_route(net, from, at);
                routing.push(start.elapsed().as_nanos() as u64);
                black_box(path.expect("reachable destination"));

                let start = Instant::now();
                probe.balance(net, &mut stores);
                balance.push(start.elapsed().as_nanos() as u64);
                black_box((&probe, &stores));
            }

            let start = Instant::now();
            let events = run.step();
            elapsed += start.elapsed();
            for event in events {
                assert!(matches!(
                    event.outcome,
                    Outcome::Found(Ok(_)) | Outcome::Build(Ok(_))
                ));
            }
            let q = &run.campaign().unwrap().maritime.freight;
            for s in &q.waiting {
                queued.entry(s.cargo.id()).or_insert(tick);
            }
            for trip in q.trips.values() {
                if let Voyage::Delivery { loads, .. } = trip {
                    for s in loads {
                        let id = s.cargo.id();
                        if boarded.insert(id) {
                            quay_wait.push(tick - queued.remove(&id).unwrap_or(tick));
                            order_wait.push(tick - s.since);
                        }
                    }
                }
            }
        }

        check_inventory(&run, &initial);
        let q = &run.campaign().unwrap().maritime.freight;
        // No losses or diversions in this run. Exclude loads still sailing.
        let aboard = q.physical().count() - q.waiting.len();
        let discharged = boarded.len() - aboard;
        assert!(discharged > 0);
        eprintln!(
            "ticks={ticks} replay_seconds={:.6} ticks_per_second={:.1} loaded={} aboard={aboard} discharged={discharged} units_per_game_hour={:.2}",
            elapsed.as_secs_f64(), ticks as f64 / elapsed.as_secs_f64(), boarded.len(),
            discharged as f64 * 28_800.0 / ticks as f64,
        );
        report("balance_ns", balance);
        report("sea_route_ns", routing);
        report("quay_to_load_ticks", quay_wait);
        report("reservation_to_load_ticks", order_wait);
    });
}

mod trade;
