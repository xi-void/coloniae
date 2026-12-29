use super::*;

fn start_class(ranks: [u16; 5], coins: u16) -> GoldStart {
    let mut s = supplied(Academy);
    for (job, n) in Job::RANKS.into_iter().zip(ranks) {
        s.inventory.workers[job as usize] = n;
    }
    s.inventory.wares[Coin as usize] = coins;
    s
}

fn reconcile(run: &Replay, soldiers: u32, coins: u64) {
    let l = run.logistics().unwrap();
    let totals = run.overview();
    let c = Coin as usize;
    assert_eq!(
        Job::RANKS
            .iter()
            .map(|&j| totals.workers[j as usize])
            .sum::<u32>(),
        soldiers
    );
    assert_eq!(
        u64::from(totals.wares[c]) + l.production_stats().used[c] + l.demolition_losses()[c],
        coins
    );
    if let Some(b) = l.building_at(SITE) {
        let (here, coming) = l.trainees(b.flag);
        assert!(here.iter().chain(&coming).sum::<u8>() <= l.academy_target(b.flag));
        assert_eq!(here.iter().sum::<u8>() > 0, b.staffed());
        assert!(b.stock[c] + b.inbound[c] <= 6);
        assert_eq!(
            b.inbound[c] as usize,
            l.wares()
                .filter(|(_, w)| w.to_building && w.target == b.flag && w.material == Coin)
                .count()
        );
    }
}

#[test]
fn academy_reservations_share_six_slots_with_direct_shipments() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, start_class([1, 0, 0, 0, 0], 0), Academy);
    advance(&mut run, 6000);
    run.settlement_turn(|net, l| {
        let f = l.building_at(SITE).unwrap().flag;
        let c = Coin as usize;
        l.depot.stock.wares[c] = 8;
        // Hold the porter back across repeated order pulses.
        for n in 1..=6 {
            assert_eq!(l.destination(net, l.depot.flag, Coin), Some(f));
            l.request_nonindustrial(net);
            assert_eq!(l.building(f).unwrap().inbound[c], n);
        }
        l.request_nonindustrial(net);
        assert_eq!(l.available(Coin), 2);
        assert_ne!(l.destination(net, l.depot.flag, Coin), Some(f));
    });
    reconcile(&run, 1, 8);
    let mut restored = resume_copy(&run);
    restored.settlement_turn(|_, l| {
        let f = l.building_at(SITE).unwrap().flag;
        assert!(l.manage(0, Manage::Production(f, false)));
        assert_eq!(l.available(Coin), 8);
        assert_eq!(l.building(f).unwrap().inbound[Coin as usize], 0);
    });
    reconcile(&restored, 1, 8);
}

#[test]
fn academy_six_coin_buffer_counts_deliveries_and_reopens_after_training() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, start_class([60, 0, 0, 0, 0], 80), Academy);
    let f = run.logistics().unwrap().building_at(SITE).unwrap().flag;
    let c = Coin as usize;
    assert_eq!(Academy.capacity(Coin), 6);
    assert_eq!(
        [Barracks, Guardhouse, Watchtower, Fortress].map(|k| k.capacity(Coin)),
        [1, 2, 4, 6]
    );
    let mut reserved = false;
    for _ in 0..18000 {
        run.step();
        let l = run.logistics().unwrap();
        let b = l.building(f).unwrap();
        assert!(b.stock[c] + b.inbound[c] <= 6);
        if b.stock[c] == 5 && b.inbound[c] == 1 && !reserved {
            reserved = true;
            reconcile(&run, 60, 80);
            run = resume_copy(&run);
        } else if b.stock[c] == 6 {
            break;
        }
    }
    assert!(reserved);
    let mut twin = resume_copy(&run);
    for replay in [&mut run, &mut twin] {
        replay.settlement_turn(|net, l| {
            assert_eq!(l.building(f).unwrap().stock[c], 6);
            l.request_nonindustrial(net);
            assert_eq!(l.building(f).unwrap().inbound[c], 0);
            assert_ne!(l.destination(net, l.depot.flag, Coin), Some(f));
        });
        let used = replay.logistics().unwrap().production_stats().used[c];
        advance(replay, 600);
        assert!(replay.logistics().unwrap().production_stats().used[c] > used);
        reconcile(replay, 60, 80);
    }
    assert!(run.checkpoint() == twin.checkpoint());
}

#[test]
fn academy_restores_two_coin_v18_demand_with_and_without_a_reservation() {
    use crate::sim::replay::save::{Save, Scenario};
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, start_class([12, 0, 0, 0, 0], 0), Academy);
    advance(&mut run, 6000);
    let c = Coin as usize;
    for held in [1, 2] {
        let mut old = resume_copy(&run);
        old.settlement_turn(|net, l| {
            let f = l.building_at(SITE).unwrap().flag;
            l.works.buildings.get_mut(&f).unwrap().stock[c] = held;
            l.depot.stock.wares[c] = 8 - u16::from(held);
            if held == 1 {
                l.request_nonindustrial(net);
            }
            assert_eq!(l.building(f).unwrap().inbound[c], 2 - held);
            // Reproduce the serialized demand index of a full two-slot Academy.
            assert!(l.works.consumers[c].remove(&f));
        });
        let bytes = Save::capture(&old, "test.wld", Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        let save = Save::decode(&bytes).unwrap();
        assert_eq!(save.encode().unwrap(), bytes);
        let mut restored = save.resume(&run).unwrap();
        old.settlement_turn(|_, l| l.works.index(l.building_at(SITE).unwrap().flag));
        assert!(old.checkpoint() == restored.checkpoint());
        advance(&mut restored, 800);
        advance(&mut old, 800);
        assert!(old.checkpoint() == restored.checkpoint());
        reconcile(&restored, 12, 8);
    }
}

#[test]
fn academy_real_rotation_and_save_during_every_phase() {
    for (ranks, cost) in [
        ([1, 1, 1, 1, 2], 4),
        ([8, 0, 0, 0, 0], 11),
        ([0, 0, 0, 5, 0], 5),
        ([0, 0, 0, 0, 4], 0),
    ] {
        let (mut w, r) = flat();
        let n = u32::from(ranks.iter().sum::<u16>());
        let mut run = single(&mut w, &r, start_class(ranks, 16), Academy);
        let mut checked = [false; 5];
        let mut previous = 0;
        for _ in 0..18000 {
            run.step();
            let l = run.logistics().unwrap();
            let b = l.building_at(SITE).unwrap();
            let used = l.production_stats().used[Coin as usize];
            if used > previous {
                assert_eq!(used, previous + 1);
                assert_eq!((run.simulation().frame() + 4) % 32, 0);
                previous = used;
            }
            reconcile(&run, n, 16);
            let phases = [
                b.stage == Stage::Construction && b.built[1] > 0,
                l.trainees(b.flag).1 != [0; 4],
                b.inbound[Coin as usize] > 0
                    && l.wares()
                        .any(|(_, v)| v.material == Coin && v.location != Location::Reserved),
                b.training > 0 && b.staffed(),
                l.workers().any(|w| {
                    w.job == Job::General && w.duty == Duty::Returning && w.motion.is_some()
                }),
            ];
            if let Some(i) = (0..5).find(|&i| !checked[i] && phases[i]) {
                checked[i] = true;
                let mut twin = resume_copy(&run);
                for _ in 0..12 {
                    assert_eq!(run.step(), twin.step());
                    reconcile(&run, n, 16);
                }
                assert!(run.checkpoint() == twin.checkpoint());
            }
        }
        let l = run.logistics().unwrap();
        assert_eq!(l.production_stats().used[Coin as usize], cost, "{ranks:?}");
        assert_eq!(
            l.production_stats().promotions,
            ranks
                .into_iter()
                .enumerate()
                .map(|(i, n)| (4 - i) as u64 * u64::from(n))
                .sum::<u64>()
        );
        assert_eq!(u32::from(l.depot.stock.workers[Job::General as usize]), n);
        if cost > 0 {
            assert_eq!(checked, [true; 5]);
        }
        assert_eq!(Academy.radius(), 0);
        assert_eq!(run.overview().buildings[Academy as usize], 1);
    }
}

#[test]
fn academy_cut_recovery_pause_demolition_and_no_coins() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, start_class([5, 1, 1, 1, 0], 12), Academy);
    let f = run.logistics().unwrap().building_at(SITE).unwrap().flag;
    for _ in 0..8000 {
        run.step();
        if run.logistics().unwrap().trainees(f).1.iter().sum::<u8>() >= 2 {
            break;
        }
    }
    let road = run.network().flag(f).unwrap().exits[West as usize].unwrap();
    edit(&mut run, Edit::RemoveRoad(road));
    advance(&mut run, 240);
    run = resume_copy(&run);
    assert_eq!(run.logistics().unwrap().trainees(f).1, [0; 4]);
    reconcile(&run, 8, 12);
    assert_eq!(link(&mut run, GATE, 6), f);
    advance(&mut run, 1100);
    let spent = run.logistics().unwrap().production_stats().used[Coin as usize];
    assert!(spent > 0);
    send(&mut run, Command::Manage(Manage::Production(f, false)));
    advance(&mut run, 800);
    assert_eq!(
        run.logistics().unwrap().production_stats().used[Coin as usize],
        spent
    );
    send(&mut run, Command::Manage(Manage::Production(f, true)));
    advance(&mut run, 500);
    assert!(run.logistics().unwrap().building(f).unwrap().staffed());
    send(
        &mut run,
        Command::Demolish {
            at: SITE,
            entrance: f,
            remove_flag: false,
        },
    );
    run = resume_copy(&run);
    advance(&mut run, 2000);
    reconcile(&run, 8, 12);
    let l = run.logistics().unwrap();
    assert!(l.works.academies.is_empty());
    assert_eq!(
        Job::RANKS
            .iter()
            .map(|&j| l.depot.stock.workers[j as usize])
            .sum::<u16>(),
        8
    );
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, start_class([8, 0, 0, 0, 0], 0), Academy);
    advance(&mut run, 10000);
    reconcile(&run, 8, 0);
    assert_eq!(run.logistics().unwrap().trainees(f).0[0], 8);
}

fn resize(run: &mut Replay, entrance: FlagId, places: u8) {
    assert_eq!(
        send(run, Command::Academy { entrance, places }),
        Outcome::Campaign(Ok(()))
    );
    assert_eq!(run.logistics().unwrap().academy_target(entrance), places);
}

#[test]
fn academy_adjusts_live_orders_and_returns_every_surplus_soldier() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, start_class([5, 4, 4, 4, 1], 0), Academy);
    let f = run.logistics().unwrap().building_at(SITE).unwrap().flag;
    assert_eq!(run.logistics().unwrap().academy_target(f), 12);
    send(&mut run, Command::Manage(Manage::Reserve(0, true)));
    for _ in 0..8000 {
        run.step();
        let (here, incoming) = run.logistics().unwrap().trainees(f);
        if here.iter().sum::<u8>() >= 4 && incoming.iter().sum::<u8>() >= 1 {
            break;
        }
    }
    assert_ne!(run.logistics().unwrap().trainees(f).1, [0; 4]);
    let stamp = Stamp {
        tick: run.simulation().ticks() + 1,
        sequence: 0,
    };
    run.schedule(
        stamp,
        Command::Academy {
            entrance: f,
            places: 3,
        },
    )
    .unwrap();
    let mut twin = resume_copy(&run);
    assert_eq!(run.step(), twin.step());
    assert_eq!(run.logistics().unwrap().academy_target(f), 3);
    run = resume_copy(&run);
    advance(&mut run, 800);
    assert_eq!(run.logistics().unwrap().trainees(f).0.iter().sum::<u8>(), 3);
    resize(&mut run, f, 12);
    advance(&mut run, 1500);
    assert_eq!(run.logistics().unwrap().trainees(f).0, [3; 4]);
    assert!(matches!(
        send(
            &mut run,
            Command::Academy {
                entrance: f,
                places: 13
            }
        ),
        Outcome::Campaign(Err(_))
    ));
    for n in (0..12).rev() {
        resize(&mut run, f, n);
        assert_eq!(run.logistics().unwrap().trainees(f).0.iter().sum::<u8>(), n);
        reconcile(&run, 18, 0);
    }
    run = resume_copy(&run);
    advance(&mut run, 1200);
    let l = run.logistics().unwrap();
    assert_eq!(l.academy_target(f), 0);
    assert_eq!(l.management().reserve(0), (1, 1));
    assert_eq!(
        Job::RANKS.map(|j| l.depot.stock.workers[j as usize]),
        [4, 4, 4, 4, 1]
    );
}

#[test]
fn academy_sustains_two_independent_classes_and_drains_a_large_queue() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, start_class([52, 0, 0, 0, 0], 64), Academy);
    let a = run.logistics().unwrap().building_at(SITE).unwrap().flag;
    let b = build(&mut run, Node { x: 10, y: 16 }, Academy);
    let start = run.network().flag_at(GATE).unwrap();
    edit(&mut run, Edit::Begin(start, Kind::Land));
    for _ in 0..6 {
        edit(&mut run, Edit::Step(West));
    }
    let mut both = false;
    let mut previous = (0, 0);
    let mut steady = 0;
    for t in 0..36000 {
        run.step();
        let l = run.logistics().unwrap();
        let used = l.production_stats().used[Coin as usize];
        let promotions = l.production_stats().promotions;
        if used > previous.0 {
            let advances = promotions - previous.1;
            assert!((used - previous.0..=4 * (used - previous.0)).contains(&advances));
            if advances == 4 * (used - previous.0) {
                steady += used - previous.0;
            }
            previous = (used, promotions);
        }
        if t % 100 == 0 {
            reconcile(&run, 52, 64);
            both |= [a, b]
                .iter()
                .all(|&f| l.trainees(f).0.iter().sum::<u8>() == 12);
        }
    }
    let l = run.logistics().unwrap();
    eprintln!("two schools: full={both}, four-advance coins={steady}, paid={previous:?}");
    assert!(both);
    assert_eq!(steady, 46);
    assert_eq!(previous, (58, 208));
    assert_eq!(l.depot.stock.workers[Job::General as usize], 52);
    reconcile(&run, 52, 64);
}

#[test]
fn academy_releases_a_blocked_porters_coin_when_closed() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, start_class([1, 0, 0, 0, 0], 0), Academy);
    advance(&mut run, 6000);
    for pause in [false, true] {
        let mut l = run.logistics().unwrap().clone();
        let mut net = Network::from_queries(run.network().queries());
        let home = l.depot.flag;
        let f = l.building_at(SITE).unwrap().flag;
        l.depot.stock.wares[Coin as usize] = 1;
        l.request_nonindustrial(&net);
        l.send_freight(&net);
        let porter = l.depot.gate.unwrap();
        let cargo = l.workers[&porter].cargo.unwrap();
        assert_eq!(l.ware(cargo).unwrap().material, Coin);
        // The flag fills between departure and attempted deposit.
        for _ in 0..8 {
            let id = l.reserve(Board, home, false, l.tick);
            assert_eq!(l.requests.pop_back(), Some(id));
            l.depot.stock.wares[BOARD] -= 1;
            assert!(l.put(&net, home, id));
        }
        if pause {
            assert!(l.manage(0, Manage::Production(f, false)));
        } else {
            assert!(l.set_academy_target(&net, 0, f, 0));
        }
        assert_eq!(l.building(f).unwrap().inbound[Coin as usize], 1);
        let mut rng = crate::sim::GameplayRng::new(0);
        for frame in 1..=80 {
            l.advance(&mut net, l.tick + 1, frame, &mut rng);
        }
        assert_eq!(l.available(Coin), 1);
        assert!(l.ware(cargo).is_none());
        assert_eq!(l.building(f).unwrap().inbound[Coin as usize], 0);
        assert_eq!(l.production_stats().used[Coin as usize], 0);
    }
}
