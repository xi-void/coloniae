use super::*;

fn roman_iv(test: impl FnOnce(Replay<'_>)) {
    let Some(path) = std::env::var_os("S2_SEAFARING_SAVE") else {
        eprintln!("Set S2_SEAFARING_SAVE to a private copy of Roman IV at tick 6733.");
        return;
    };
    let root = installation();
    let bytes = std::fs::read(path).unwrap();
    let save = Save::decode(&bytes).unwrap();
    assert_eq!(&bytes[14..18], &0xb4776bdeu32.to_le_bytes());
    assert_eq!(save.map(), "DATA/MAPS/MISS203.WLD");
    assert_eq!(save.tick(), 6733);
    let mut map = Map::load(&root.join(save.map())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let base = Replay::mission(
        &mut map.world,
        &rules,
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let run = save.resume(&base).unwrap();
    assert_eq!(run.campaign().unwrap().chapter(), 4);
    test(run);
}

#[test]
#[ignore = "requires German Gold and S2_SEAFARING_SAVE"]
fn miss203_harbor_entrance() {
    roman_iv(|mut run| {
        let c = run.campaign().unwrap();
        let net = run.network();
        let l = run.logistics().unwrap();
        let n = Node { x: 8, y: 36 };
        let gate = Node { x: 8, y: 37 };
        let q = net.queries();
        assert_eq!(q.owner(Node { x: 10, y: 37 }), Some(0));
        assert!(c.permits(BuildingKind::Harbor) && c.permits(BuildingKind::Shipyard));
        assert!(run.world().harbor(n));
        assert_eq!(q.site(n).size, crate::world::Size::Large);
        assert!(q.terrain(gate).any_swim() && q.terrain(gate).any_walk());
        assert_eq!(net.flag_at(gate), None);
        for kind in [
            BuildingKind::Harbor,
            BuildingKind::Farm,
            BuildingKind::Woodcutter,
        ] {
            assert_eq!(l.plan_site(net, 0, n, kind), Ok((n, gate, false)));
        }
        run.schedule(
            Stamp {
                tick: 6734,
                sequence: 0,
            },
            Command::Found {
                player: 0,
                at: n,
                kind: BuildingKind::Harbor,
            },
        )
        .unwrap();
        let outcome = run.step()[0].outcome;
        let f = run.network().flag_at(gate).unwrap();
        assert_eq!(outcome, crate::sim::replay::Outcome::Found(Ok(f)));
        assert!(!run.network().flag(f).unwrap().flag.landing);
        let snapshot = Save::capture(&run, "DATA/MAPS/MISS203.WLD", Scenario::Settlement).unwrap();
        let restored = Save::decode(&snapshot.encode().unwrap())
            .unwrap()
            .resume(&run)
            .unwrap();
        assert_eq!(run.overview(), restored.overview());
    })
}

#[test]
#[ignore = "requires German Gold"]
fn miss203_shipping_starts_locked() {
    fixture(4, |net, l, c| {
        for k in [BuildingKind::Harbor, BuildingKind::Shipyard] {
            assert!(!c.permits(k));
            assert_eq!(
                l.plan_site(net, 0, Node { x: 8, y: 36 }, k),
                Err(SiteError::Locked)
            );
        }
    })
}

use crate::sim::replay::Outcome;

fn point(x: i32, y: i32) -> Node {
    Node { x, y }
}

fn order(run: &mut Replay, command: Command) {
    let tick = run.simulation().ticks() + 1;
    run.schedule(Stamp { tick, sequence: 0 }, command.clone())
        .unwrap();
    let result = run.step()[0].outcome;
    assert!(
        matches!(
            result,
            Outcome::Found(Ok(_)) | Outcome::Build(Ok(_)) | Outcome::Campaign(Ok(()))
        ),
        "{tick} {command:?} {result:?}"
    );
}

fn build(run: &mut Replay, at: Node, kind: BuildingKind, to: Node) {
    order(
        run,
        Command::Found {
            player: 0,
            at,
            kind,
        },
    );
    let gate = run.world().neighbour(at, Direction::SouthEast);
    order(
        run,
        Command::BeginLand {
            player: 0,
            at: gate,
        },
    );
    order(run, Command::RoadTo { player: 0, at: to });
    assert!(run.network().draft().is_none());
}

fn round_trip<'a>(run: &Replay<'a>) -> Replay<'a> {
    let data = Save::capture(run, "DATA/MAPS/MISS203.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let copy = Save::decode(&data).unwrap().resume(run).unwrap();
    assert!(
        run.checkpoint() == copy.checkpoint(),
        "at tick {}",
        run.simulation().ticks()
    );
    copy
}

fn course(run: &mut Replay, i: usize, dest: Node) {
    let c = run.campaign().unwrap();
    let courses = c.courses(run.network(), i);
    let side = courses
        .iter()
        .position(|&n| n == Some(dest))
        .unwrap_or_else(|| panic!("no course to {dest:?} among {courses:?}"));
    order(
        run,
        Command::Campaign(Order::Explore(i as u16, Direction::ALL[side])),
    );
}

fn until(run: &mut Replay, limit: u64, done: impl Fn(&Replay) -> bool) {
    while !done(run) {
        assert!(run.simulation().ticks() < limit, "missed deadline {limit}");
        if run.campaign().unwrap().diary().is_some() {
            order(run, Command::Campaign(Order::Continue));
        } else {
            run.step();
        }
    }
}

#[test]
#[ignore = "requires German Gold and S2_SEAFARING_SAVE, run in release mode"]
fn miss203_four_harbors() {
    use BuildingKind::*;
    roman_iv(|mut run| {
        let home = point(8, 36);
        let island = point(40, 46);
        let yards = [point(10, 27), point(9, 26)];
        let colonies = [point(33, 67), point(39, 35)];
        build(&mut run, home, Harbor, point(13, 36));
        build(&mut run, yards[1], Shipyard, point(9, 29));
        build(&mut run, point(23, 23), Quarry, point(24, 27));
        build(&mut run, point(16, 34), Forester, point(15, 33));
        for n in yards {
            until(&mut run, 18000, |r| {
                r.logistics().unwrap().building_at(n).unwrap().stage == Stage::Ready
            });
            order(&mut run, Command::Campaign(Order::Ships(n)));
        }
        until(&mut run, 20000, |r| {
            r.logistics().unwrap().depot_at(home).is_some()
        });
        order(&mut run, Command::Campaign(Order::Expedition(home)));
        run = round_trip(&run);
        until(&mut run, 26000, |r| {
            r.campaign().unwrap().ships().iter().any(|v| v.expedition)
        });
        let i = run
            .campaign()
            .unwrap()
            .ships()
            .iter()
            .position(|v| v.expedition)
            .unwrap();
        assert_eq!(run.campaign().unwrap().manifest(i).len(), 11);
        // The DOS register offers NE, SE and S here. The western
        // arrows must not pick up a second copy of the eastern coast.
        assert_eq!(
            run.campaign().unwrap().courses(run.network(), i),
            [
                None,
                Some(colonies[1]),
                Some(island),
                Some(point(14, 101)),
                None,
                None
            ]
        );
        course(&mut run, i, island);
        run = round_trip(&run);
        until(&mut run, 28000, |r| {
            r.campaign().unwrap().ships()[i].landed()
        });
        assert!(run.campaign().unwrap().seen(point(36, 47)));
        order(&mut run, Command::Campaign(Order::Land(i as u16)));
        run = round_trip(&run);
        until(&mut run, 32000, |r| {
            r.logistics().unwrap().depot_at(island).is_some()
        });
        build(&mut run, point(41, 48), Woodcutter, point(40, 47));
        until(&mut run, 33000, |r| r.simulation().ticks() >= 27001);
        for at in [home, island] {
            order(&mut run, Command::Campaign(Order::Expedition(at)));
        }
        until(&mut run, 39000, |r| {
            r.campaign().unwrap().ships().len() >= 4
        });
        for at in yards {
            let flag = run.logistics().unwrap().building_at(at).unwrap().flag;
            order(&mut run, Command::Manage(Manage::Production(flag, false)));
        }
        until(&mut run, 46000, |r| {
            r.campaign()
                .unwrap()
                .ships()
                .iter()
                .filter(|s| s.expedition)
                .count()
                == 2
        });
        let ids: Vec<_> = run
            .campaign()
            .unwrap()
            .ships()
            .iter()
            .enumerate()
            .filter_map(|(i, v)| v.expedition.then_some(i))
            .collect();
        for (&i, dest) in ids.iter().zip(colonies) {
            course(&mut run, i, dest);
        }
        run = round_trip(&run);
        for i in ids {
            until(&mut run, 48000, |r| {
                r.campaign().unwrap().ships()[i].landed()
            });
            order(&mut run, Command::Campaign(Order::Land(i as u16)));
        }
        until(&mut run, 56000, |r| {
            r.logistics().unwrap().depots().count() == 5
        });
        let outposts = [point(35, 67), point(39, 32), point(37, 33)];
        build(&mut run, outposts[0], Quarry, point(34, 68));
        build(&mut run, outposts[1], Quarry, point(40, 36));
        build(&mut run, outposts[2], Barracks, point(40, 36));
        let mut cargo = Vec::new();
        let mut resumed = None;
        while run.simulation().ticks() < 62000 {
            run.step();
            if let Some(twin) = &mut resumed {
                Replay::step(twin);
            }
            let c = run.campaign().unwrap();
            for i in 0..c.ships().len() {
                for item in c.manifest(i) {
                    if !cargo.contains(&item) {
                        cargo.push(item);
                        eprintln!("{} ship {i} {item:?}", run.simulation().ticks());
                        if let Some(twin) = &resumed {
                            assert!(run.checkpoint() == twin.checkpoint());
                        }
                        resumed = Some(round_trip(&run));
                    }
                }
            }
        }
        assert!(run.checkpoint() == resumed.unwrap().checkpoint());
        assert!(
            cargo.contains(&StockItem::Worker(Job::Stonemason))
                && cargo.contains(&StockItem::Ware(Material::Board))
        );
        let l = run.logistics().unwrap();
        for at in outposts.into_iter().chain([point(41, 48)]) {
            assert!(l.building_at(at).unwrap().staffed(), "{at:?}");
        }
        for at in colonies {
            assert!(l.depot_at(at).unwrap().stock.wares[Material::Stone as usize] > 0);
        }
        for at in colonies {
            let f = run.logistics().unwrap().depot_at(at).unwrap().flag;
            order(
                &mut run,
                Command::Manage(Manage::Storage(
                    f,
                    StockItem::Ware(Material::Stone),
                    Policy::Export,
                )),
            );
        }
        until(&mut run, 67000, |r| {
            r.logistics().unwrap().depot_at(home).unwrap().stock.wares[Material::Stone as usize] > 0
        });
        let restored = round_trip(&run);
        eprintln!(
            "Roman IV returned stone by tick {}, {} ships, {} harbors",
            restored.simulation().ticks(),
            restored.campaign().unwrap().ships().len(),
            restored.logistics().unwrap().depots().count() - 1
        );

        // No iron consumer exists on this island. Selection alone must
        // bring ore from the inland store, aboard ship and into stock.
        use TradeOrder::*;
        let ore = StockItem::Ware(Material::Ore);
        let stock = |r: &Replay| {
            r.logistics().unwrap().depot_at(island).unwrap().stock.wares[Material::Ore as usize]
        };
        let initial = stock(&run);
        let total = run.overview().wares[Material::Ore as usize];
        let trade = |r: &mut Replay, op| order(r, Command::Campaign(Order::Trade(op)));
        trade(&mut run, Create([home, island]));
        trade(&mut run, Set(1, 0, ore, Some(5)));
        trade(&mut run, Wait(1, 0, true));
        for i in [0, 1] {
            trade(&mut run, Assign(i, Some(1)));
        }
        until(&mut run, 78000, |r| {
            (0..2).any(|i| r.campaign().unwrap().trade_status(i) == TradeStatus::Loading)
        });
        run = round_trip(&run);
        until(&mut run, 85000, |r| {
            (0..2).any(|i| r.campaign().unwrap().manifest(i) == [ore; 5])
        });
        trade(&mut run, Set(1, 0, ore, Some(0)));
        assert!((0..2).any(|i| run.campaign().unwrap().manifest(i) == [ore; 5]));
        let mut copy = round_trip(&run);
        while stock(&run) < initial + 5 {
            assert!(run.simulation().ticks() < 88000);
            run.step();
            copy.step();
        }
        assert!(run.checkpoint() == copy.checkpoint());
        assert_eq!(
            round_trip(&run).overview().wares[Material::Ore as usize],
            total
        );
        eprintln!(
            "Roman IV delivered ore by tick {}",
            run.simulation().ticks()
        );
    });
}

#[test]
fn refused_landfall_and_recall_retain_the_manifest() {
    roman_coast(|net, l, c| {
        let home = point(12, 9);
        let destination = point(47, 9);
        let f = l.found_site(net, 0, home, BuildingKind::Harbor).unwrap();
        let b = l.works.buildings.get_mut(&f).unwrap();
        b.stage = Stage::Ready;
        b.home = true;
        b.manned = true;
        l.works.vacant.remove(&f);
        l.works.index(f);
        let mut d = l.depot.clone();
        d.flag = f;
        d.position = home;
        d.stock.workers[Job::Builder as usize] = 1;
        d.stock.wares[1] = 4;
        d.stock.wares[2] = 6;
        let before = d.stock.clone();
        l.stores.insert(f, d);
        c.command(Order::Expedition(home), net, l).unwrap();
        assert_eq!(l.store(f).stock, Inventory::default());
        c.maritime.launch(point(12, 7));
        c.maritime.advance(net, l, 99);
        let manifest = c.manifest(0);
        assert_eq!(manifest.len(), 11);
        // Only the eastern heading is offered, although sailing west
        // through the seam is the shortest way to that destination.
        assert_eq!(
            c.courses(net, 0),
            [None, None, Some(destination), None, None, None]
        );
        c.command(Order::Sail(destination), net, l).unwrap();
        let mut crossed_seam = false;
        for _ in 0..700 {
            let from = c.ships()[0].position();
            c.maritime.advance(net, l, 99);
            crossed_seam |= from.x == 0 && c.ships()[0].position().x == net.base.world.width() - 1;
        }
        assert!(crossed_seam);
        assert!(c.ships()[0].landed());
        net.state.claims.insert(destination, 1);
        assert!(c.command(Order::Land(0), net, l).is_err());
        assert_eq!(manifest, c.manifest(0));
        c.command(Order::Recall(0), net, l).unwrap();
        assert!(c.command(Order::Recall(0), net, l).is_err());
        assert!(c.command(Order::Land(0), net, l).is_err());
        for _ in 0..700 {
            c.maritime.advance(net, l, 99);
        }
        assert_eq!(l.store(f).stock, before);
        assert!(c.manifest(0).is_empty());
        assert!(!c.recalling(0));
        net.state.claims.remove(&destination);
        c.command(Order::Expedition(home), net, l).unwrap();
        c.maritime.advance(net, l, 99);
        c.command(Order::Sail(destination), net, l).unwrap();
        c.maritime.advance(net, l, 99);
        let pos = c.ships()[0].position();
        c.command(Order::Recall(0), net, l).unwrap();
        assert_eq!(c.ships()[0].position(), pos);
        assert!(c.ships()[0].sailing());
        assert_eq!(manifest, c.manifest(0));
        for _ in 0..100 {
            c.maritime.advance(net, l, 99);
        }
        assert_eq!(l.store(f).stock, before);
    })
}
