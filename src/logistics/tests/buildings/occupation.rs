//! Real flags and land roads, pre-staffed posts, no installation required.
use super::*;

fn line<'a>(
    w: &'a World,
    rules: &'a WorldRules,
    kinds: &[BuildingKind],
) -> (Network<'a>, Logistics) {
    let (mut net, mut l) = Logistics::at_headquarters(w, rules, START, 0, 0, fixture(0, 0));
    let mut tips = [l.depot.flag; 2];
    for (i, &kind) in kinds.iter().enumerate() {
        let side = i % 2;
        let d = [East, West][side];
        let mut at = net.flag(tips[side]).unwrap().position;
        for _ in 0..6 {
            at = w.neighbour(at, d);
        }
        let at = w.neighbour(at, NorthWest);
        let f = l.found_site(&mut net, 0, at, kind).unwrap();
        l.edit(&mut net, 0, Edit::Begin(tips[side], Kind::Land))
            .unwrap();
        for _ in 0..6 {
            l.edit(&mut net, 0, Edit::Step(d)).unwrap();
        }
        tips[side] = f;
        let id = l
            .new_worker(
                l.depot.flag,
                at,
                Job::General,
                NorthWest,
                Duty::Workplace(f, Task::Inside),
            )
            .id;
        let b = l.works.buildings.get_mut(&f).unwrap();
        b.stage = Stage::Ready;
        b.completed = Some(0);
        b.manned = true;
        b.home = true;
        b.assigned = Some(id);
        l.works.garrisons.insert(f);
        l.works.vacant.remove(&f);
        l.works.index(f);
        let ranks = [0, 3, 2, 1, 4, 0, 3, 2];
        l.local_posts
            .ranks
            .insert(at, ranks[..usize::from(kind.garrison() - 1)].to_vec());
    }
    for _ in 0..9 {
        l.manage(0, Manage::Military(4, true));
    }
    l.manage(0, Manage::Military(1, false));
    l.manage(0, Manage::Military(1, false));
    (net, l)
}

fn landscape() -> (World, WorldRules) {
    let mut w = World::new(256, 32).unwrap();
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    depot::occupy(&mut w, &rules, START, 0).unwrap();
    w.plane_mut(Layer::Right).fill(0);
    (w.with_fixture_owner(0).unwrap(), rules)
}

fn change(run: &mut Replay, tick: u64, sequence: u32, up: bool) {
    run.schedule(
        Stamp { tick, sequence },
        Command::Manage(Manage::Military(4, up)),
    )
    .unwrap();
}

#[test]
fn simultaneous_fortress_response() {
    let (w, r) = landscape();
    for count in [1, 2, 10, 30, 40] {
        let (net, l) = line(&w, &r, &vec![Fortress; count]);
        let mut costs = Vec::new();
        for _ in 0..31 {
            let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 1234);
            change(&mut run, 1, 0, false);
            let start = std::time::Instant::now();
            let applied = run.step();
            costs.push(start.elapsed().as_nanos());
            assert_eq!(applied[0].outcome, Outcome::Campaign(Ok(())));
        }
        costs.sort_unstable();
        let mut run = Replay::prepared(net, l, 1234);
        change(&mut run, 1, 0, false);
        run.step();
        println!(
            "{count} fortresses, command tick median {} ns, p95 {} ns",
            costs[15], costs[29]
        );
        assert_eq!(run.simulation().ticks(), 1);
        let l = run.logistics().unwrap();
        assert_eq!(
            l.workers()
                .filter(|w| w.duty == Duty::Returning && w.job == Job::General)
                .count(),
            count
        );
        assert!(l.local_posts.ranks.values().all(|extra| extra.len() == 7));
        let mut saved = resume_copy(&run);
        for _ in 0..40 {
            run.step();
            saved.step();
        }
        assert!(run.checkpoint() == saved.checkpoint());
    }
}

fn six<'a>(w: &'a World, rules: &'a WorldRules, preference: u8, ranks: &[u8]) -> Replay<'a> {
    let (net, mut l) = line(w, rules, &[Fortress]);
    for _ in 0..3 {
        assert!(l.manage(0, Manage::Military(4, false)));
    }
    for _ in 0..preference / 25 {
        assert!(l.manage(0, Manage::Military(1, true)));
    }
    l.local_posts.ranks.insert(SITE, ranks.to_vec());
    Replay::prepared(net, l, 1234)
}

fn roster(l: &Logistics, at: Node) -> [usize; 5] {
    l.stationed(l.building_at(at).unwrap(), l.local_ranks(at))
}

#[test]
fn fifth_row_debits_one_rank_walks_home_and_restores_in_flight() {
    let (w, r) = landscape();
    for pref in [0, 25, 50, 75, 100] {
        let mut run = six(&w, &r, pref, &[0, 1, 2, 3, 4]);
        let l = run.logistics().unwrap();
        assert_eq!(l.management().military(1), pref);
        assert_eq!(l.management().military(4), 70);
        assert_eq!(roster(l, SITE), [1, 1, 1, 1, 2]);
        change(&mut run, 1, 0, false);
        let mut copy = resume_copy(&run);
        let mut reference = six(&w, &r, pref, &[0, 1, 2, 3, 4]);
        change(&mut reference, 1, 0, false);
        assert_eq!(run.step(), copy.step());
        reference.step();
        let l = run.logistics().unwrap();
        let weak = pref < 50;
        assert_eq!(l.management().military(4), 60);
        let expected = if weak {
            [1, 1, 1, 1, 1]
        } else {
            [0, 1, 1, 1, 2]
        };
        assert_eq!(roster(l, SITE), expected);
        let job = if weak { Job::General } else { Job::Private };
        let leaving: Vec<_> = l.workers().filter(|w| w.duty == Duty::Returning).collect();
        assert_eq!(leaving.len(), 1);
        let soldier = leaving[0];
        let id = soldier.id;
        assert_eq!(soldier.job, job);
        assert_eq!(soldier.motion.unwrap().from, SITE);
        assert_eq!(soldier.node, SITE.adjacent(SouthEast));
        assert_eq!(soldier.home, l.depot.flag);
        assert_eq!(l.depot.stock.workers[job as usize], 0);
        assert!(run.checkpoint() == copy.checkpoint());
        copy = resume_copy(&run);
        for _ in 0..300 {
            run.step();
            copy.step();
            reference.step();
            let l = run.logistics().unwrap();
            assert!(l.local_posts.arrivals(&w).next().is_none());
            assert_eq!(roster(l, SITE), expected);
            if let Some(worker) = l.workers.get(&id) {
                assert_eq!(worker.job, job);
                assert_eq!(l.depot.stock.workers[job as usize], 0);
            } else {
                assert_eq!(l.depot.stock.workers[job as usize], 1);
                break;
            }
        }
        assert_eq!(
            run.logistics().unwrap().depot.stock.workers[job as usize],
            1
        );
        assert!(
            run.checkpoint() == copy.checkpoint() && run.checkpoint() == reference.checkpoint()
        );
        for v in [&mut run, &mut reference] {
            let tick = v.simulation().ticks() + 1;
            change(v, tick, 0, true);
            v.step();
        }
        let l = run.logistics().unwrap();
        assert_eq!(roster(l, SITE), expected);
        assert_eq!(l.local_posts.arrivals(&w).count(), 1);
        assert_eq!(l.depot.stock.workers[job as usize], 0);
        copy = resume_copy(&run);
        for _ in 0..240 {
            run.step();
            copy.step();
            reference.step();
        }
        assert_eq!(roster(run.logistics().unwrap(), SITE), [1, 1, 1, 1, 2]);
        assert!(
            run.checkpoint() == copy.checkpoint() && run.checkpoint() == reference.checkpoint()
        );
    }
}

#[test]
fn two_inland_clicks_send_both_generals_home_one_at_a_time() {
    let (w, r) = landscape();
    let mut run = six(&w, &r, 0, &[0, 1, 2, 3, 4]);
    let resident = run
        .logistics()
        .unwrap()
        .building_at(SITE)
        .unwrap()
        .assigned
        .unwrap();
    change(&mut run, 1, 0, false);
    change(&mut run, 25, 0, false);
    run.step();
    let l = run.logistics().unwrap();
    assert_eq!(roster(l, SITE), [1, 1, 1, 1, 1]);
    assert_eq!(l.building_at(SITE).unwrap().assigned, Some(resident));
    let first = l.workers().find(|w| w.duty == Duty::Returning).unwrap().id;
    assert_ne!(first, resident);
    let mut restored = resume_copy(&run);
    for tick in 2..=300 {
        assert_eq!(run.step(), restored.step());
        let l = run.logistics().unwrap();
        let remaining = usize::from(tick < 25);
        assert_eq!(roster(l, SITE), [1, 1, 1, 1, remaining]);
        assert!(l.local_posts.arrivals(&w).next().is_none());
        let mut generals = remaining + usize::from(l.depot.stock.workers[Job::General as usize]);
        for soldier in l.workers().filter(|w| w.duty == Duty::Returning) {
            assert!(soldier.id == first || soldier.id == resident);
            assert_eq!(soldier.job, Job::General);
            generals += 1;
        }
        assert_eq!(generals, 2);
        if tick == 25 {
            assert_eq!(l.management().military(4), 50);
            assert_eq!(l.workers[&resident].duty, Duty::Returning);
            restored = resume_copy(&restored);
        }
    }
    assert_eq!(
        run.logistics().unwrap().depot.stock.workers[Job::General as usize],
        2
    );
    assert!(run.checkpoint() == restored.checkpoint());
}

#[test]
fn unique_resident_general_keeps_id_and_all_sizes_obey_gold_floor() {
    let (w, r) = landscape();
    let mut run = six(&w, &r, 0, &[2, 0, 3, 1, 0]);
    let id = run
        .logistics()
        .unwrap()
        .building_at(SITE)
        .unwrap()
        .assigned
        .unwrap();
    change(&mut run, 1, 0, false);
    run.step();
    let l = run.logistics().unwrap();
    assert_eq!(l.workers[&id].job, Job::General);
    assert_eq!(l.workers[&id].duty, Duty::Returning);
    assert_ne!(l.building_at(SITE).unwrap().assigned, Some(id));
    assert_eq!(roster(l, SITE), [2, 1, 1, 1, 0]);
    resume_copy(&run);

    let (net, l) = line(&w, &r, &[Barracks, Guardhouse, Watchtower, Fortress]);
    let mut run = Replay::prepared(net, l, 1234);
    for i in 1..=10 {
        change(&mut run, i, 0, false);
        run.step();
        let l = run.logistics().unwrap();
        let mut total = 0;
        for b in l.buildings() {
            let want = (u64::from(b.kind.garrison()) * (10 - i) / 10).max(1) as usize;
            let soldiers = roster(l, b.position);
            assert_eq!(soldiers.iter().sum::<usize>(), want);
            assert_eq!(l.occupation(b.flag, 0) as usize, want);
            assert_eq!(l.garrison_inside(b, None), want);
            if want == 1 {
                assert_eq!(soldiers, [1, 0, 0, 0, 0]);
            }
            total += want;
        }
        assert_eq!(
            total + l.workers().filter(|w| w.duty == Duty::Returning).count(),
            20
        );
        run = resume_copy(&run);
    }
}

#[test]
fn rapid_commands_coalesce_and_incoming_soldiers_are_counted_once() {
    let (w, r) = landscape();
    let (net, mut l) = line(&w, &r, &[Fortress]);
    l.local_posts.ranks.get_mut(&SITE).unwrap().truncate(5);
    l.depot.stock.workers[Job::Private as usize] = 3;
    for _ in 0..3 {
        l.manage(0, Manage::Military(4, false));
    }
    let mut run = Replay::prepared(net, l, 1234);
    for (tick, sequence, up) in [
        (1, 0, false),
        (1, 1, true),
        (2, 0, true),
        (3, 0, false),
        (4, 0, false),
    ] {
        change(&mut run, tick, sequence, up);
    }
    let mut copy = resume_copy(&run);
    for tick in 1..=400 {
        assert_eq!(run.step(), copy.step());
        let l = run.logistics().unwrap();
        let here = roster(l, SITE).iter().sum::<usize>();
        let inbound = l.local_posts.arrivals(&w).count();
        let out = l.workers().filter(|w| w.duty == Duty::Returning).count();
        assert_eq!(
            here + inbound
                + out
                + usize::from(l.depot.stock.workers[22])
                + usize::from(l.depot.stock.workers[26]),
            9
        );
        if tick == 1 {
            assert_eq!((here, inbound, out), (6, 0, 0));
        }
        if tick == 2 || tick == 3 {
            assert_eq!((here, inbound, out), (6, 1, 0));
        }
        if tick == 4 {
            assert_eq!((here, inbound, out), (4, 1, 2));
        }
        if [2, 4, 36, 140].contains(&tick) {
            copy = resume_copy(&copy);
        }
    }
    assert_eq!(roster(run.logistics().unwrap(), SITE), [2, 1, 1, 1, 0]);
    assert!(run.checkpoint() == copy.checkpoint());
}

#[test]
fn cut_road_and_stopped_depot_prevent_withdrawal_until_a_route_reopens() {
    let (w, r) = landscape();
    for cut in [false, true] {
        let (mut net, mut l) = line(&w, &r, &[Barracks]);
        let f = l.depot.flag;
        let stop = Manage::Storage(f, StockItem::Worker(Job::General), Policy::Stop);
        if cut {
            let road = net.flag(f).unwrap().exits[East as usize].unwrap();
            l.edit(&mut net, 0, Edit::RemoveRoad(road)).unwrap();
        } else {
            assert!(l.manage(0, stop));
        }
        let mut run = Replay::prepared(net, l, 1234);
        change(&mut run, 1, 0, false);
        run.step();
        advance(&mut run, 63);
        assert_eq!(roster(run.logistics().unwrap(), SITE), [1, 0, 0, 0, 1]);
        run = resume_copy(&run);
        if cut {
            link(&mut run, GATE, 6);
        } else {
            send(&mut run, Command::Manage(stop));
        }
        advance(&mut run, 300);
        let l = run.logistics().unwrap();
        assert_eq!(roster(l, SITE), [1, 0, 0, 0, 0]);
        assert_eq!(l.depot.stock.workers[26], 1);
        resume_copy(&run);
    }
}

#[test]
fn shared_hq_exit_reinforces_every_post_without_duplicate_bookings() {
    let (w, r) = landscape();
    let (net, mut l) = line(&w, &r, &[Fortress; 10]);
    for ranks in l.local_posts.ranks.values_mut() {
        ranks.truncate(6);
    }
    l.depot.stock.workers[Job::Private as usize] = 20;
    l.manage(0, Manage::Military(4, false));
    let mut run = Replay::prepared(net, l, 1234);
    change(&mut run, 1, 0, true);
    for tick in 1..=1400 {
        run.step();
        let l = run.logistics().unwrap();
        let free = usize::from(l.depot.stock.workers[Job::Private as usize]);
        let walking = l.local_posts.arrivals(&w).count();
        let extra = l.local_posts.ranks.values().map(Vec::len).sum::<usize>();
        assert_eq!(free + walking + extra, 80);
        if tick == 1 {
            assert_eq!(walking, 1);
        }
        assert!(l.local_posts.ranks.values().all(|v| v.len() <= 8));
        assert!(l
            .workers()
            .all(|w| w.duty != Duty::Returning || !Job::RANKS.contains(&w.job)));
        if tick == 280 || tick == 750 {
            run = resume_copy(&run);
        }
    }
    assert!(run
        .logistics()
        .unwrap()
        .local_posts
        .ranks
        .values()
        .all(|v| v.len() == 8));
}

#[test]
fn three_recruits_refill_after_reserve_release_training_and_reconnection() {
    let (w, r) = landscape();
    let (mut net, mut l) = line(&w, &r, &[Fortress]);
    let b = l.building_at(SITE).unwrap();
    let id = b.assigned.unwrap();
    l.workers.get_mut(&id).unwrap().job = Job::Private;
    l.local_posts.ranks.insert(SITE, vec![0, 0]);
    l.depot.stock.workers[Job::Private as usize] = 5;
    l.depot.stock.workers[Job::Helper as usize] = 4;
    for m in [Beer, Sword, Shield] {
        l.depot.stock.wares[m as usize] = 1;
    }
    assert!(l.manage(0, Manage::Reserve(0, true)));
    let road = net.flag(l.depot.flag).unwrap().exits[East as usize].unwrap();
    l.edit(&mut net, 0, Edit::RemoveRoad(road)).unwrap();
    let mut run = Replay::prepared(net, l, 1234);
    advance(&mut run, 64);
    let l = run.logistics().unwrap();
    assert_eq!(l.management().occupation_settings(), [100, 30, 100]);
    assert_eq!(roster(l, SITE), [3, 0, 0, 0, 0]);
    assert_eq!(l.management().reserve(0), (1, 1));
    assert_eq!(l.depot.stock.workers[Job::Private as usize], 4);
    run = resume_copy(&run);
    link(&mut run, GATE, 6);
    advance(&mut run, 146);
    let l = run.logistics().unwrap();
    assert!(l.local_posts.travelling(0).count() >= 2);
    let mut copy = resume_copy(&run);
    for _ in 0..450 {
        assert_eq!(run.step(), copy.step());
    }
    assert!(run.checkpoint() == copy.checkpoint());
    let l = run.logistics().unwrap();
    assert_eq!(l.counts.trained, 1);
    assert_eq!(l.management().reserve(0), (1, 1));
    assert_eq!(roster(l, SITE), [8, 0, 0, 0, 0]);
    send(&mut run, Command::Manage(Manage::Reserve(0, false)));
    advance(&mut run, 240);
    assert_eq!(roster(run.logistics().unwrap(), SITE), [9, 0, 0, 0, 0]);
    // Withdraw, then raise demand again before the soldiers reach storage.
    for up in [false, false, true, true] {
        send(&mut run, Command::Manage(Manage::Military(4, up)));
    }
    assert_eq!(roster(run.logistics().unwrap(), SITE), [7, 0, 0, 0, 0]);
    advance(&mut run, 480);
    assert_eq!(roster(run.logistics().unwrap(), SITE), [9, 0, 0, 0, 0]);
}

#[test]
fn three_privates_reach_nine_while_the_hq_dispatches_boards() {
    let (w, r) = landscape();
    let (net, mut l) = line(&w, &r, &[Fortress]);
    let b = l.building_at(SITE).unwrap();
    let (id, gate) = (b.assigned.unwrap(), b.flag);
    l.workers.get_mut(&id).unwrap().job = Job::Private;
    l.local_posts.ranks.insert(SITE, vec![0, 0]);
    l.depot.stock.workers[Job::Private as usize] = 6;
    l.depot.stock.workers[Job::Helper as usize] = 1;
    l.depot.stock.wares[Material::Board as usize] = 8;
    for _ in 0..8 {
        l.request(&net, 0, net.flag(gate).unwrap().position, 0)
            .unwrap();
    }
    assert_eq!(l.management().occupation_settings(), [100, 30, 100]);
    assert_eq!(roster(&l, SITE), [3, 0, 0, 0, 0]);
    let mut run = Replay::prepared(net, l, 1234);
    for _ in 0..400 {
        assert!(run.step().is_empty());
        let l = run.logistics().unwrap();
        assert_eq!(
            roster(l, SITE)[0]
                + l.local_posts.travelling(0).count()
                + usize::from(l.depot.stock.workers[Job::Private as usize]),
            9
        );
        assert!(l.depot.gate.is_none() || l.local_posts.departing(&w, l).is_empty());
    }
    let l = run.logistics().unwrap();
    assert_eq!(roster(l, SITE), [9, 0, 0, 0, 0]);
    assert!(l.counts.delivered > 0);
    l.validate(run.network(), l.tick()).unwrap();
}
