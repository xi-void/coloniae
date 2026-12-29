use super::*;

#[test]
fn defeated_hq_evacuates_into_a_live_world_and_restores_mid_flight() {
    use crate::sim::replay::{
        save::{Save, Scenario},
        Replay,
    };
    super::super::tests::synthetic(|net, l, c| {
        let target = c.rivals[0].economy.depot.position;
        let gate = net.base.world.neighbour(target, Direction::SouthEast);
        let stock = &mut c.rivals[0].economy.depot.stock;
        stock.workers[Job::Helper as usize] = 240;
        stock.workers[Job::Baker as usize] = 16;
        stock.wares[Material::Log as usize] = 37;
        let origin = Node { x: 19, y: 14 };
        staffed_site(net, l, origin, BuildingKind::Fortress);
        c.borders(net, l);
        c.domain.seen.insert(target);
        c.military.posts.ranks.insert(origin, vec![4; 8]);
        c.command(Order::Attack(target), net, l).unwrap();
        let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 1234)
            .with_test_campaign(c.clone());
        let rival = |run: &Replay| {
            run.campaign()
                .unwrap()
                .opponents()
                .next()
                .unwrap()
                .workers()
                .count()
        };
        fn restore<'a>(run: &Replay<'a>) -> Replay<'a> {
            let bytes = Save::capture(run, "synthetic.WLD", Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap();
            assert_eq!(u16::from_le_bytes([bytes[8], bytes[9]]), 10);
            let restored = Save::decode(&bytes).unwrap().resume(run).unwrap();
            assert!(restored.checkpoint() == run.checkpoint());
            restored
        }
        let mut timings = vec![];
        for _ in 0..1200 {
            let now = std::time::Instant::now();
            run.step();
            timings.push(now.elapsed().as_nanos());
            if run.campaign().unwrap().defeated != 0 {
                break;
            }
        }
        let enemy = run.campaign().unwrap().opponents().next().unwrap();
        assert!(!enemy.has_headquarters());
        assert_eq!(enemy.depots().count(), 0);
        assert!(run.network().queries().flag(gate).is_none());
        assert!(!run.network().queries().has_road(gate));
        assert_eq!(
            crate::logistics::history::Overview::count(enemy, enemy, None).buildings[24],
            0
        );
        assert_eq!(
            crate::logistics::history::Overview::count(enemy, enemy, None).wares
                [Material::Log as usize],
            0
        );
        assert_eq!(enemy.demolition_losses()[Material::Log as usize], 37);
        assert_eq!(enemy.workers().filter(|w| w.job == Job::Baker).count(), 16);
        assert!(enemy
            .workers()
            .all(|w| w.node == target && w.duty == Duty::Homeless(0)));
        assert!(crate::world::Remains::read(run.network().queries().object(target)).is_some());
        assert!(rival(&run) >= 256);
        let mut resumed = restore(&run);
        let mut max_bones = 0;
        for t in 1..=2450 {
            let now = std::time::Instant::now();
            run.step();
            timings.push(now.elapsed().as_nanos());
            resumed.step();
            if t == 20 {
                let enemy = run.campaign().unwrap().opponents().next().unwrap();
                assert!(
                    enemy
                        .workers()
                        .map(|w| w.node)
                        .collect::<BTreeSet<_>>()
                        .len()
                        > 6
                );
                resumed = restore(&run);
            }
            if t % 100 == 0 {
                assert!(run.checkpoint() == resumed.checkpoint());
                if t == 1000 {
                    resumed = restore(&run);
                }
                let bones = run
                    .network()
                    .state
                    .objects
                    .values()
                    .filter(|&&w| crate::world::bones(w))
                    .count();
                max_bones = max_bones.max(bones);
                // Once the gate is gone this is ordinary ground. Bones
                // are legal here, unlike deaths on an existing flag.
                assert!(run.network().queries().flag(gate).is_none());
            }
        }
        assert_eq!(rival(&run), 0);
        assert!(max_bones > 100);
        assert_eq!(run.network().queries().object(target), 0);
        assert!(!run.network().queries().has_road(target));
        restore(&run);
        let slowest = timings
            .iter()
            .enumerate()
            .max_by_key(|(_, ns)| *ns)
            .unwrap()
            .0
            + 1;
        timings.sort_unstable();
        let n = timings.len();
        eprintln!(
            "256 evacuees over {n} ticks, median {} ns, p95 {} ns, maximum {} ns at tick {slowest}, peak sampled bones {max_bones}",
            timings[n / 2], timings[n * 95 / 100], timings[n - 1]
        );
    });
}

#[test]
fn residents_walk_from_each_storage_kind_to_another_store_with_their_jobs() {
    for destroyed in [
        None,
        Some(BuildingKind::Storehouse),
        Some(BuildingKind::Harbor),
    ] {
        super::super::tests::synthetic(|net, l, _| {
            let at = Node { x: 18, y: 14 };
            // Reuse a legal inland footprint to exercise the completed harbor's
            // evacuation. No seafaring or coast placement is under test here.
            let f = l.found_site(net, 0, at, BuildingKind::Storehouse).unwrap();
            let b = l.works.buildings.get_mut(&f).unwrap();
            b.kind = destroyed.unwrap_or(BuildingKind::Storehouse);
            b.stage = Stage::Ready;
            b.completed = Some(0);
            b.manned = true;
            b.home = true;
            l.works.vacant.remove(&f);
            l.works.index(f);
            l.stores.insert(
                f,
                Depot {
                    position: at,
                    flag: f,
                    owner: 0,
                    stock: Inventory::default(),
                    gate: None,
                    door_open: false,
                    land: 0,
                    logs: Default::default(),
                },
            );
            let (source, destination) = if destroyed.is_some() {
                (f, l.depot.flag)
            } else {
                (l.depot.flag, f)
            };
            let center = l.store(source).position;
            let jobs = [Job::Baker, Job::Builder, Job::Helper]
                .into_iter()
                .chain(Job::RANKS);
            for j in jobs.clone() {
                l.store_mut(source).stock.workers[j as usize] = 1;
            }
            l.store_mut(source).stock.wares[Material::Board as usize] = 19;
            if destroyed.is_some() {
                assert!(l.demolish(net, 0, at));
            } else {
                l.initialize_reserve();
                l.fill_reserve();
                l.destroy_headquarters(net);
            }
            assert!(l.depot_at(center).is_none());
            assert_eq!(l.demolition_losses()[Material::Board as usize], 19);
            for j in jobs.clone() {
                assert_eq!(
                    l.workers()
                        .filter(|w| w.job == j && w.node == center)
                        .count(),
                    1
                );
                assert_eq!(l.store(destination).stock.workers[j as usize], 0);
            }
            let mut rng = GameplayRng::new(29);
            for t in 1..=1400 {
                l.advance(net, t, t as u16, &mut rng);
                if t % 100 == 0 {
                    l.validate(net, t).unwrap();
                }
            }
            for j in jobs.filter(|j| *j != Job::Helper) {
                assert_eq!(
                    l.store(destination).stock.workers[j as usize],
                    1,
                    "{j:?} after {destroyed:?}"
                );
            }
            assert_eq!(l.store(destination).stock.boards(), 0);
            assert!(!l.workers().any(|w| matches!(w.duty, Duty::Homeless(_))));
        });
    }
}

#[test]
fn fading_remains_allow_roads_and_are_replaced_by_a_new_junction() {
    super::super::tests::synthetic(|net, l, _| {
        let at = net.flag(l.depot.flag).unwrap().position;
        let east = |p| net.base.world.neighbour(p, Direction::East);
        let first = east(at);
        let split = east(first);
        l.leave_bones(net, first);
        l.edit(net, 0, Edit::Begin(l.depot.flag, Kind::Land))
            .unwrap();
        for _ in 0..4 {
            l.edit(net, 0, Edit::Step(Direction::East)).unwrap();
        }
        l.edit(net, 0, Edit::Finish).unwrap();
        assert!(net.road_at(first).is_some());
        assert!(crate::world::bones(net.queries().object(first)));
        l.leave_bones(net, split);
        assert!(crate::world::bones(net.queries().object(split)));
        l.edit(net, 0, Edit::Place(split)).unwrap();
        let flag = net.flag_at(split).unwrap();
        for _ in 0..16 {
            l.tick = Logistics::next_visit(first, l.tick);
            l.decay(net);
            assert!(!crate::world::bones(net.queries().object(split)));
            assert_eq!(net.flag_at(split), Some(flag));
        }
        assert_eq!(net.queries().object(first), 0);
    });
}

#[test]
fn a_stranded_returnee_can_die_and_a_reopened_depot_can_rescue_another() {
    use crate::logistics::{Manage, Policy, StockItem};
    super::super::tests::synthetic(|net, l, _| {
        let home = l.depot.flag;
        let stop = Manage::Storage(home, StockItem::Worker(Job::Baker), Policy::Stop);
        assert!(l.manage(0, stop));
        l.recover_field(net, Node { x: 19, y: 14 }, Job::Baker, Direction::West);
        let mut rng = GameplayRng::new(73);
        l.advance(net, 1, 1, &mut rng);
        assert!(l
            .workers()
            .any(|w| w.job == Job::Baker && matches!(w.duty, Duty::Homeless(_))));
        for t in 2..=4400 {
            l.advance(net, t, t as u16, &mut rng);
        }
        assert!(!l.workers().any(|w| w.job == Job::Baker));
        assert_eq!(l.depot.stock.workers[Job::Baker as usize], 0);
        l.recover_field(net, Node { x: 19, y: 14 }, Job::Baker, Direction::West);
        l.advance(net, 4401, 4401, &mut rng);
        assert!(l.manage(0, stop));
        for t in 4402..=5050 {
            l.advance(net, t, t as u16, &mut rng);
        }
        assert_eq!(l.depot.stock.workers[Job::Baker as usize], 1);
    });
}

#[test]
fn the_shelter_search_is_shared_across_players_and_saved_between_turns() {
    use crate::sim::replay::{
        save::{Save, Scenario},
        Replay,
    };
    super::super::tests::synthetic(|net, l, c| {
        for army in [&mut *l, &mut c.rivals[0].economy] {
            let at = net
                .base
                .world
                .neighbour(army.depot.position, Direction::East);
            army.new_worker(
                army.depot.flag,
                at,
                Job::Builder,
                Direction::East,
                Duty::Homeless(0),
            );
        }
        let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 173)
            .with_test_campaign(c.clone());
        run.step();
        let wandering = |l: &Logistics| l.workers().any(|w| matches!(w.duty, Duty::Homeless(_)));
        assert!(!wandering(run.logistics().unwrap()));
        assert!(wandering(&run.campaign().unwrap().rivals[0].economy));
        let bytes = Save::capture(&run, "synthetic.WLD", Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        let mut resumed = Save::decode(&bytes).unwrap().resume(&run).unwrap();
        for _ in 2..=100 {
            run.step();
            resumed.step();
            assert!(run.checkpoint() == resumed.checkpoint());
        }
        assert!(!wandering(&run.campaign().unwrap().rivals[0].economy));
    });
}

// The first attack meets a loaded junction only for certain marching times.
// Exercise the same original v9 save with both a single attacker and a wave.
#[test]
#[ignore = "requires German Gold and optional private S2_DEFEAT_SAVE"]
fn miss201_capture_loaded_junction_and_survive_hq_loss() {
    use crate::{
        assets::{FlagSprites, Graphics, Map, Workers},
        sim::replay::{save::Save, Command, Replay, Stamp},
        world::WorldRules,
    };
    use std::path::PathBuf;
    let Some(path) = std::env::var_os("S2_DEFEAT_SAVE") else {
        eprintln!("Private MISS201 reproduction skipped. Set S2_DEFEAT_SAVE to an isolated copy.");
        return;
    };
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let bytes = std::fs::read(path).unwrap();
    let save = Save::decode(&bytes).unwrap();
    assert_eq!(
        u32::from_le_bytes(bytes[14..18].try_into().unwrap()),
        0x89e39c5e
    );
    let name = save.map();
    let mut map = Map::load(&root.join(name)).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let art = Workers::load(&root, &Graphics::load(&root, map.set).unwrap(), &flags).unwrap();
    let base = Replay::mission(
        &mut map.world,
        &rules,
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let first = Node { x: 39, y: 17 };
    let hq = Node { x: 44, y: 11 };
    let second = Node { x: 47, y: 18 };
    let gate = base.world().neighbour(hq, Direction::SouthEast);
    let mut walks = BTreeSet::new();
    let mut fighting = 0;
    // Keep the immediate attacks and add a single soldier one production
    // period later so the junction is still loaded at capture.
    // The Nubian launcher now fires before contact. Its target and hit
    // rolls advance the same gameplay stream used by the gate duel.
    for (size, delay, capture) in [(1, 0, 654), (1, 48, 606), (6, 0, 558)] {
        let mut run = Save::decode(&bytes).unwrap().resume(&base).unwrap();
        let start = run.simulation().ticks();
        assert_eq!(start, 53567);
        let mut replay = Save::decode(&bytes).unwrap().resume(&base).unwrap();
        let mut second_capture = None;
        for dt in 0..=3600 {
            let c = run.campaign().unwrap();
            let e = c.opponents().next().unwrap();
            assert_eq!(c.result(), ResultState::Playing);
            if dt < capture {
                let i = Material::Stone as usize;
                let gun = e.building_at(Node { x: 41, y: 16 }).unwrap();
                assert_eq!(gun.kind, BuildingKind::Catapult);
                // In the survey continuation the replacement arrives nine
                // ticks later. The launch, hit and first captures are unchanged.
                if dt == 240 {
                    assert!(e.expeditions().any(|w| w.job == Job::Geologist));
                }
                assert_eq!(gun.stock[i], if (46..378).contains(&dt) { 3 } else { 4 });
                assert_eq!(e.production_stats().used[i], u64::from(dt >= 46));
                assert_eq!(c.casualties(0), Some(u32::from(dt >= 115)));
                assert_eq!(
                    c.projectiles(start + dt).count(),
                    usize::from((67..119).contains(&dt))
                );
            }
            if dt <= 883 {
                c.military_scene(
                    run.world(),
                    |_, owner, job, m| {
                        if owner == 1 && (m.from == first || m.from == hq) {
                            assert!(Job::RANKS.contains(&job));
                            assert_eq!(art.national(&flags, c.cast(owner)).nation, 3);
                            walks.insert(m.remaining);
                        }
                    },
                    |_, f| {
                        if f.owner == 1 {
                            assert_eq!(art.national(&flags, c.cast(f.owner)).nation, 3);
                            assert!(art.fight(c.cast(f.owner), f).is_some());
                            fighting += 1;
                        }
                    },
                );
            }
            // Replenishment changes the shared RNG history before the
            // fights. Check the occupied flag immediately before capture.
            if delay == 48 && dt == capture - 1 {
                let b = e
                    .buildings()
                    .find(|b| b.position == Node { x: 42, y: 18 })
                    .unwrap();
                assert!(e.slots[&b.flag].iter().flatten().next().is_some());
            }
            if dt == capture {
                assert!(e.has_headquarters());
                assert!(!e.buildings().any(|b| b.kind == BuildingKind::Catapult));
                assert!(run
                    .logistics()
                    .unwrap()
                    .buildings()
                    .any(|b| b.position == first));
                assert!(crate::world::Remains::read(
                    run.network().queries().object(Node { x: 41, y: 16 })
                )
                .is_some());
            }
            if size == 6 && dt == 883 {
                let q = run.network().queries();
                assert!(!e.has_headquarters() && e.depots().next().is_none());
                assert!(q.flag(gate).is_none() && !q.has_road(gate));
                assert!(crate::world::Remains::read(q.object(hq)).is_some());
                assert_eq!(c.defeated & 2, 0);
                assert!(e.workers().filter(|w| w.node == hq).count() > 200);
                assert_eq!(
                    e.buildings()
                        .filter(|b| b.kind.garrison() > 0 && b.manned)
                        .count(),
                    7
                );
                assert_eq!(e.buildings().filter(|b| b.kind.garrison() == 0).count(), 7);
                for b in e.buildings() {
                    assert_eq!(q.owner(b.position), Some(1));
                    assert!(q
                        .flag(run.world().neighbour(b.position, Direction::SouthEast))
                        .is_some());
                }
            }
            // Track the first change of ownership across the whole replay.
            if size == 6 && run.logistics().unwrap().building_at(second).is_some() {
                second_capture.get_or_insert(dt);
            }
            if (capture - 1..=capture + 1).contains(&dt)
                || matches!(dt, 46 | 67 | 114 | 115 | 119 | 1628 | 1629 | 1630)
                || matches!(
                    dt,
                    0 | 1
                        | 240
                        | 300
                        | 377
                        | 378
                        | 518
                        | 574
                        | 580
                        | 600
                        | 605
                        | 606
                        | 607
                        | 722
                        | 882
                        | 883
                        | 884
                        | 943
                        | 1200
                        | 1612
                        | 1613
                        | 1614
                        | 1644
                        | 1645
                        | 1646
                        | 1676
                        | 1677
                        | 1724
                        | 1725
                        | 1900
                        | 2600
                        | 3400
                        | 3600
                )
            {
                let data = Save::capture(&replay, name, save.scenario())
                    .unwrap()
                    .encode()
                    .unwrap();
                replay = Save::decode(&data).unwrap().resume(&base).unwrap();
                assert!(
                    run.checkpoint() == replay.checkpoint(),
                    "wave {size} at {}",
                    start + dt
                );
            }
            let target = match (size, dt) {
                (_, t) if t == delay => Some((first, size)),
                (6, 722) => Some((hq, 1)),
                (6, 943) => Some((
                    second,
                    c.attackers(run.network(), run.logistics().unwrap(), second),
                )),
                _ => None,
            };
            if let Some((at, count)) = target {
                assert!(count > 0);
                for r in [&mut run, &mut replay] {
                    r.schedule(
                        Stamp {
                            tick: start + dt + 1,
                            sequence: 0,
                        },
                        Command::Campaign(Order::Sortie(at, count, true)),
                    )
                    .unwrap();
                }
            }
            run.step();
            replay.step();
        }
        if size == 6 {
            assert_eq!(second_capture, Some(1645));
        }
    }
    eprintln!("Nubian defender remaining motion units {walks:?}, fight frames {fighting}");
    assert_eq!(walks.len(), 16);
    assert!(fighting > 0);
}

pub(super) fn staffed_site(
    net: &mut Network,
    l: &mut Logistics,
    at: Node,
    kind: BuildingKind,
) -> FlagId {
    let f = l.found_site(net, l.depot.owner, at, kind).unwrap();
    let id = l
        .new_worker(
            l.depot.flag,
            at,
            kind.job(),
            Direction::NorthWest,
            Duty::Workplace(f, Task::Inside),
        )
        .id;
    let b = l.works.buildings.get_mut(&f).unwrap();
    b.stage = Stage::Ready;
    b.completed = Some(0);
    b.assigned = Some(id);
    b.manned = true;
    b.home = true;
    if kind.garrison() != 0 {
        l.works.garrisons.insert(f);
    }
    l.works.vacant.remove(&f);
    l.works.index(f);
    f
}

fn free_domination(c: &mut Campaign) {
    let mut free = FreeConfig::default();
    free.reset_roster(3);
    free.goal = 2;
    c.free = Some(free);
    let spec = Arc::make_mut(&mut c.spec);
    spec.free = c.free;
    spec.chapter = 0;
    c.chapter = 0;
    c.world_mode = false;
}

fn continued_free_play(net: &Network, l: &Logistics, c: &Campaign, ticks: usize) -> Campaign {
    use crate::sim::replay::{
        save::{Save, Scenario},
        Replay,
    };
    let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 173)
        .with_test_campaign(c.clone());
    let bytes = Save::capture(&run, "synthetic.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let mut resumed = Save::decode(&bytes).unwrap().resume(&run).unwrap();
    for _ in 0..ticks {
        run.step();
        resumed.step();
    }
    assert!(run.checkpoint() == resumed.checkpoint());
    let end = run.campaign().unwrap();
    assert_eq!(end.result(), ResultState::Playing);
    assert_eq!(end.defeated, 0);
    assert!(end.military.shots.is_empty());
    let data = Save::capture(&resumed, "synthetic.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    assert!(
        Save::decode(&data)
            .unwrap()
            .resume(&run)
            .unwrap()
            .checkpoint()
            == run.checkpoint()
    );
    end.clone()
}

#[test]
fn free_play_hq_loss_reclaims_military_disks_before_pruning_infrastructure() {
    use BuildingKind::*;
    for storage in [None, Some(Storehouse), Some(Harbor)] {
        super::super::tests::settlements([12, 34, 53], |net, l, c| {
            free_domination(c);
            let hq = c.rivals[0].economy.depot.position;
            let gate = net.base.world.neighbour(hq, Direction::SouthEast);
            let fort = Node { x: 40, y: 14 };
            let tower = Node { x: 34, y: 20 };
            let mill = Node { x: 39, y: 18 };
            let site = Node { x: 36, y: 17 };
            let exposed = Node { x: 27, y: 11 };
            let depot = Node { x: 39, y: 11 };
            c.rivals[0].on_map(net, |v, e, _| {
                staffed_site(v, e, fort, Fortress);
                staffed_site(v, e, tower, Guardhouse);
                staffed_site(v, e, mill, Sawmill);
                e.found_site(v, 1, site, Farm).unwrap();
                staffed_site(v, e, exposed, Woodcutter);
                if let Some(kind) = storage {
                    // Inland test footprint exercises the harbor as a store only.
                    let f = e.found_site(v, 1, depot, Storehouse).unwrap();
                    let b = e.works.buildings.get_mut(&f).unwrap();
                    b.kind = kind;
                    b.stage = Stage::Ready;
                    b.completed = Some(0);
                    b.manned = true;
                    b.home = true;
                    e.works.vacant.remove(&f);
                    e.works.index(f);
                    e.stores.insert(
                        f,
                        Depot {
                            position: depot,
                            flag: f,
                            owner: 1,
                            stock: Inventory::default(),
                            gate: None,
                            door_open: false,
                            land: 0,
                            logs: Default::default(),
                        },
                    );
                    e.store_mut(f).stock.wares[Material::Board as usize] = 9;
                }
                e.edit(v, 1, Edit::Begin(e.depot.flag, Kind::Land)).unwrap();
                for _ in 0..6 {
                    e.edit(v, 1, Edit::Step(Direction::East)).unwrap();
                }
                e.depot.stock.workers[Job::Baker as usize] = 3;
                e.depot.stock.wares[Material::Board as usize] = 12;
            });
            c.borders(net, l);
            c.rivals[0].on_map(net, |v, e, _| {
                let fg = e.building_at(fort).unwrap().flag;
                e.edit(v, 1, Edit::Begin(fg, Kind::Land)).unwrap();
                for _ in 0..2 {
                    e.edit(v, 1, Edit::Step(Direction::East)).unwrap();
                }
                e.edit(v, 1, Edit::Finish).unwrap();
            });
            c.borders(net, l);
            c.domain.seen.extend([fort, tower]);
            let link = net.base.world.neighbour(gate, Direction::East);
            assert!(net.queries().has_road(link));
            assert_eq!(net.queries().owner(exposed), Some(1));
            c.rivals[0].on_map(net, |v, e, _| e.destroy_headquarters(v));
            c.share_fire(net, l, hq, 1);
            c.borders(net, l);
            c.check_survivors(l);
            let q = net.queries();
            // The former entrance lies inside the fort's overlap.
            assert_eq!(q.owner(gate), Some(1));
            assert!(!q.has_road(link));
            assert!(q.has_road(net.base.world.neighbour(
                net.base.world.neighbour(fort, Direction::SouthEast),
                Direction::East
            )));
            assert!(q.flag(gate).is_none() && !q.has_road(gate));
            assert_ne!(q.owner(exposed), Some(1));
            assert!(crate::world::Remains::read(q.object(exposed)).is_some());
            let e = &c.rivals[0].economy;
            assert_eq!(e.demolition_losses()[Material::Board as usize], 12);
            assert_eq!(e.workers().filter(|w| w.job == Job::Baker).count(), 3);
            for n in [fort, tower, mill, site] {
                assert!(e.building_at(n).is_some());
                assert_eq!(q.owner(n), Some(1));
                assert_eq!(
                    q.flag(net.base.world.neighbour(n, Direction::SouthEast))
                        .unwrap()
                        .owner,
                    1
                );
            }
            assert!(c.enemy_post(fort) && c.enemy_post(tower));
            assert_eq!(e.depots().count(), usize::from(storage.is_some()));
            if storage.is_some() {
                assert_eq!(e.depot_at(depot).unwrap().stock.boards(), 9);
            }
            assert!(c.rivals[1].economy.has_headquarters());
            let after = continued_free_play(net, l, c, 600);
            let restored = &after.rivals[0].economy;
            assert!(after.enemy_post(fort) && after.enemy_post(tower));
            assert!(restored.building_at(mill).is_some());
            if storage.is_some() {
                let survivor = restored.depot_at(depot).unwrap();
                assert_eq!(survivor.stock.workers[Job::Baker as usize], 3);
            }
        });
    }
}

#[test]
fn free_play_lost_catapult_gate_clears_its_queue_while_the_shot_continues() {
    super::super::tests::settlements([12, 34, 53], |net, l, c| {
        free_domination(c);
        let target = Node { x: 27, y: 14 };
        let at = Node { x: 19, y: 14 };
        let f = staffed_site(net, l, at, BuildingKind::Catapult);
        c.rivals[0].on_map(net, |v, e, _| {
            staffed_site(v, e, target, BuildingKind::Barracks);
        });
        c.borders(net, l);
        l.works.buildings.get_mut(&f).unwrap().stock[2] = 4;
        let mut rng = GameplayRng::new(1);
        c.war(net, l, 46, &mut rng);
        assert!(c.catapult_pose(0, f, 0).is_some());
        assert_eq!(l.production_stats().used[Material::Stone as usize], 1);
        let id = l.reserve(Material::Board, l.depot.flag, true, 0);
        assert_eq!(l.requests.pop_back(), Some(id));
        assert!(l.put(net, f, id));
        assert!(l.demolish(net, 0, at));
        assert!(net.flag(f).is_some());
        l.lose_junction(net, f);
        c.sync_occupancy(net, l);
        assert!(net.flag(f).is_none());
        assert_eq!(l.demolition_losses()[Material::Board as usize], 1);
        assert!(!l.wares.contains_key(&id));
        assert_eq!(l.demolition_losses()[Material::Stone as usize], 3);
        let after = continued_free_play(net, l, c, 80);
        assert_eq!(after.casualties(1), Some(1));
        assert!(after.rivals[0].economy.building_at(target).is_none());
    })
}
