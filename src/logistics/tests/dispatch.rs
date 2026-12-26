//! Exercise real slots, stock and worker motions, including saves made
//! between an accepted order and the matching warehouse departure.
use super::*;
use crate::{
    logistics::campaign::Order,
    sim::replay::save::{Save, Scenario},
};

fn crowded<'a>(
    w: &'a mut World,
    r: &'a WorldRules,
    occupied: u16,
    reserved: u16,
    forward: bool,
) -> Replay<'a> {
    let mut stock = fixture(1, occupied + reserved);
    stock.inventory.workers[Job::Scout as usize] = 2;
    stock.inventory.workers[Job::Geologist as usize] = 2;
    let (mut n, mut l) = Logistics::found(w, r, START, stock).unwrap();
    let h = l.depot.flag;
    l.edit(&mut n, 0, Edit::Begin(h, Kind::Land)).unwrap();
    for _ in 0..4 {
        l.edit(&mut n, 0, Edit::Step(East)).unwrap();
    }
    l.edit(&mut n, 0, Edit::Finish).unwrap();
    let target = n.flag_at(DEST).unwrap();
    // Delivered test consignments stay on the entrance. Through freight
    // needs a carrier on the new road to free even the first slot.
    for _ in 0..occupied {
        let id = l.reserve(Material::Board, if forward { target } else { h }, false, 0);
        assert_eq!(l.requests.pop_front(), Some(id));
        l.depot.stock.wares[BOARD] -= 1;
        assert!(l.put(&n, h, id));
    }
    for _ in 0..reserved {
        l.request(&n, 0, DEST, 0).unwrap();
    }
    // A real returning professional is still crossing NW at the first
    // order pulse. The road helper must be able to walk SE concurrently.
    l.new_worker(h, GATE, Job::Baker, NorthWest, Duty::Returning);
    l.validate(&n, 0).unwrap();
    Replay::prepared(n, l, 456)
}

fn issue(run: &mut Replay, tick: u64) {
    for (sequence, order) in [
        Order::Scout(DEST),
        Order::Survey(DEST),
        Order::Scout(DEST),
        Order::Survey(DEST),
    ]
    .into_iter()
    .enumerate()
    {
        run.schedule(
            Stamp {
                tick,
                sequence: sequence as u32,
            },
            Command::Campaign(order),
        )
        .unwrap();
    }
}

fn save(run: &Replay) -> Vec<u8> {
    Save::capture(run, "dispatch.wld", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap()
}

#[test]
fn workers_cross_busy_entrances_independently_of_slots_and_reservations() {
    for (occupied, reserved) in [(0, 0), (0, 8), (3, 1), (8, 1)] {
        let (mut w, r) = flat();
        let mut run = crowded(&mut w, &r, occupied, reserved, false);
        issue(&mut run, 1);
        let mut replay = resume_copy(&run);
        for tick in 1..=250 {
            let outcomes = run.step();
            assert_eq!(outcomes, replay.step());
            if tick == 1 {
                assert_eq!(outcomes.len(), 4);
                assert!(outcomes
                    .iter()
                    .all(|v| v.outcome == Outcome::Campaign(Ok(()))));
            }
            let l = run.logistics().unwrap();
            let h = l.depot.flag;
            if tick == 16 {
                let carrier = l.depot.gate.unwrap();
                assert!(matches!(l.workers[&carrier].duty, Duty::Recruit(_)));
                assert_eq!(l.workers[&carrier].motion.unwrap().direction, SouthEast);
                let baker = &l.workers[&WorkerId(0)];
                assert_eq!(baker.job, Job::Baker);
                assert_eq!(baker.motion.unwrap().direction, NorthWest);
                assert_eq!(l.depot.stock.workers[Job::Baker as usize], 0);
                assert_eq!(l.slots(h).iter().flatten().count(), usize::from(occupied));
                assert_eq!(l.requests.len(), usize::from(reserved));
            }
            if tick == 32 {
                assert_eq!(l.field_orders.len(), 4);
                assert_eq!(l.depot.stock.workers[Job::Baker as usize], 1);
                assert_eq!(l.depot.stock.workers[Job::Scout as usize], 2);
                assert_eq!(l.depot.stock.workers[Job::Geologist as usize], 2);
                assert_eq!(l.expeditions().count(), 0);
            }
            if tick == 48 {
                assert_eq!(l.field_orders.len(), 3);
                assert_eq!(l.expeditions().next().unwrap().job, Job::Scout);
                assert_eq!(l.depot.stock.workers[Job::Scout as usize], 1);
            }
            if matches!(tick, 16 | 32 | 48) {
                let bytes = save(&run);
                assert_eq!(&bytes[8..10], &5u16.to_le_bytes());
                assert_eq!(bytes, save(&replay));
                replay = resume_copy(&run);
            }
            // The first eligible freight turn interleaves one porter.
            // Full flags and empty queues keep the four original launches.
            let interleaved = occupied < 8 && reserved > 0;
            if tick == 144 {
                assert_eq!(l.field_orders.len(), usize::from(interleaved));
                assert_eq!(l.counts.dispatched, u64::from(interleaved));
            }
            if tick == 176 {
                assert!(l.field_orders.is_empty());
                assert_eq!(l.expeditions().count(), 4);
                assert_eq!(l.counts.recruited, 1);
                assert_eq!(l.staff.len(), 1);
                assert_eq!(l.staff.values().flatten().count(), 1);
            }
            if occupied == 8 {
                assert!(l.full(h));
                assert_eq!(l.requests.len(), 1);
                assert_eq!(l.counts.dispatched, 0);
            }
        }
        assert_eq!(run.checkpoint(), replay.checkpoint());
        assert_eq!(save(&run), save(&resume_copy(&run)));
    }
}

#[test]
fn flag_order_rechecks_connectivity_and_expires_without_a_source() {
    let (mut w, r) = flat();
    let mut run = crowded(&mut w, &r, 8, 0, false);
    let far = run.network().flag_at(DEST).unwrap();
    let road = run.network().flag(far).unwrap().exits[West as usize].unwrap();
    edit(&mut run, Edit::RemoveRoad(road));
    let order = Command::Campaign(Order::Survey(DEST));
    assert_eq!(send(&mut run, order.clone()), Outcome::Campaign(Ok(())));
    while run.simulation().ticks() < 16 {
        run.step();
    }
    let l = run.logistics().unwrap();
    assert!(l.field_orders.is_empty());
    assert_eq!(l.depot.stock.workers[Job::Geologist as usize], 2);
    assert_eq!(send(&mut run, order.clone()), Outcome::Campaign(Ok(())));
    east(&mut run);
    while run.simulation().ticks() < 80 {
        run.step();
    }
    let l = run.logistics().unwrap();
    assert_eq!(l.expeditions().count(), 1);
    assert_eq!(l.depot.stock.workers[Job::Geologist as usize], 1);
    assert_eq!(send(&mut run, order), Outcome::Campaign(Ok(())));
    edit(&mut run, Edit::RemoveFlag(far));
    assert!(run.logistics().unwrap().field_orders.is_empty());
    let mut run = resume_copy(&run);
    for _ in 0..600 {
        run.step();
    }
    assert_eq!(
        run.logistics().unwrap().depot.stock.workers[Job::Geologist as usize],
        2
    );
}

#[test]
fn pending_orders_reject_bad_jobs_and_orphan_flags_before_resume() {
    for orphan in [true, false] {
        let (mut w, r) = flat();
        let (mut n, mut l) = Logistics::found(&mut w, &r, START, fixture(2, 0)).unwrap();
        let bad = if orphan {
            let Change::Placed(flag) = l.edit(&mut n, 0, Edit::Place(DEST)).unwrap() else {
                panic!()
            };
            l.edit(&mut n, 0, Edit::RemoveFlag(flag)).unwrap();
            (flag, Job::Scout)
        } else {
            (l.depot.flag, Job::Baker)
        };
        l.field_orders.push_back(bad);
        let run = Replay::prepared(n, l, 8);
        assert!(Save::decode(&save(&run)).unwrap().resume(&run).is_err());
    }
}

#[test]
fn congestion_soak_drains_freight_and_recovers_specialists() {
    let (mut w, r) = flat();
    let mut run = crowded(&mut w, &r, 8, 0, true);
    let mut twin = resume_copy(&run);
    let mut departures = BTreeSet::new();
    let ticks = if std::env::var_os("S2_LARGE_SOAK").is_some() {
        100_000
    } else {
        5_000
    };
    for tick in 1..=ticks {
        if tick % 5_000 == 1 {
            issue(&mut run, tick);
            issue(&mut twin, tick);
        }
        assert_eq!(run.step(), twin.step());
        let l = run.logistics().unwrap();
        departures.extend(l.expeditions().map(|e| e.id));
        if tick % 500 == 0 {
            let indoors = [Job::Scout, Job::Geologist, Job::Baker]
                .into_iter()
                .map(|j| u64::from(l.depot.stock.workers[j as usize]))
                .sum::<u64>();
            check(&run, 6 - indoors, 8);
            for j in [Job::Scout, Job::Geologist] {
                assert_eq!(
                    usize::from(l.depot.stock.workers[j as usize])
                        + l.workers().filter(|w| w.job == j).count(),
                    2
                );
            }
            l.validate(run.network(), tick).unwrap();
            assert_eq!(run.checkpoint(), twin.checkpoint());
        }
        if tick % 5000 == 0 {
            assert_eq!(l.counts.recruited, 1);
            assert_eq!(l.counts.delivered, 8);
            assert!(l.stalled(1000).next().is_none());
            assert!(l.field_orders.is_empty());
            assert_eq!(l.workers().count(), 1);
            assert_eq!(l.depot.stock.workers[Job::Baker as usize], 1);
            assert_eq!(departures.len() as u64, 4 * (tick / 5000));
        }
        if tick % 5000 == 25 {
            twin = resume_copy(&run);
        }
    }
}

#[test]
fn legacy_envelopes_remain_readable_without_new_activity() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 2, 1);
    let verify = |run: &Replay, v: u16| {
        let bytes = save(run);
        assert_eq!(&bytes[8..10], &v.to_le_bytes());
        assert_eq!(save(&resume_copy(run)), bytes);
    };
    verify(&run, 1);
    for (tick, command) in [
        (
            12,
            Command::RoadTo {
                player: 0,
                at: DEST,
            },
        ),
        (13, Command::Campaign(Order::Scout(DEST))),
    ] {
        run.schedule(Stamp { tick, sequence: 0 }, command).unwrap();
        verify(&run, if tick == 12 { 3 } else { 4 });
    }
}

#[test]
fn upgrade_waits_for_supply_then_recruits_once_at_a_busy_entrance() {
    let (mut w, r) = flat();
    let (mut n, mut l) = Logistics::found(&mut w, &r, START, fixture(4, 8)).unwrap();
    let h = l.depot.flag;
    l.edit(&mut n, 0, Edit::Begin(h, Kind::Land)).unwrap();
    for _ in 0..4 {
        l.edit(&mut n, 0, Edit::Step(East)).unwrap();
    }
    let Change::Built { road, .. } = l.edit(&mut n, 0, Edit::Finish).unwrap() else {
        panic!()
    };
    l.staff_roads(&n);
    n.count_use(road, &l.load);
    assert_eq!(n.road_age(road), Some(0));
    let mut rng = crate::sim::GameplayRng::new(789);
    for tick in 1..=42 {
        l.advance(&mut n, tick, tick as u16 + 1, &mut rng);
    }
    for _ in 0..100 {
        n.count_use(road, &l.load);
    }
    assert!(n.upgraded(road));
    l.orders(&n);
    assert_eq!(l.road_donkey(road), None);
    let before = l.depot.stock.helpers();
    l.depot.stock.workers[Job::Donkey as usize] = 1;
    let blocker = l.staff[&road].unwrap();
    l.depot.gate = Some(blocker);
    l.orders(&n);
    assert!(l.donkeys.is_empty());
    assert_eq!(l.depot.stock.workers[Job::Donkey as usize], 1);
    l.depot.gate = None;
    for _ in 0..8 {
        let id = l.reserve(Material::Board, h, false, 42);
        assert_eq!(l.requests.pop_front(), Some(id));
        l.depot.stock.wares[BOARD] -= 1;
        assert!(l.put(&n, h, id));
    }
    assert!(l.full(h));
    l.orders(&n);
    let id = l.road_donkey(road).unwrap();
    assert_eq!(l.workers[&id].motion.unwrap().from, START);
    assert_eq!(l.depot.stock.workers[Job::Donkey as usize], 0);
    assert_eq!(l.depot.stock.helpers(), before);
    l.validate(&n, 42).unwrap();
    let mut bad = l.clone();
    bad.donkeys.insert(road, blocker);
    assert!(bad.validate(&n, 42).is_err());
    l.edit(&mut n, 0, Edit::RemoveRoad(road)).unwrap();
    for tick in 43..=180 {
        l.advance(&mut n, tick, tick as u16 + 1, &mut rng);
    }
    l.validate(&n, 180).unwrap();
    assert_eq!(l.depot.stock.workers[Job::Donkey as usize], 1);
    assert!(l.donkeys.is_empty() && l.full(h));
}
