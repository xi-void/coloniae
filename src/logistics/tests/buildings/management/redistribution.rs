use super::*;

#[test]
fn explicit_page_commands_are_idempotent_independent_and_replayable() {
    let (mut w, r) = flat();
    let mut run = start(&mut w, &r, 1, 0);
    let f = run.logistics().unwrap().depot.flag;
    order(&mut run, Manage::Storage(f, Person(Job::Private), Stop));
    order(&mut run, Manage::Storage(f, Goods(Coin), Export));
    // Two open windows can each send an explicit 'on'. Applying the
    // second command must not invert the first.
    let tick = run.simulation().ticks() + 1;
    for (sequence, cmd) in [
        Manage::SetStoragePage(f, true, Stop, true),
        Manage::SetStoragePage(f, true, Stop, true),
        Manage::SetStoragePage(f, true, Export, true),
        Manage::SetStoragePage(f, false, Stop, true),
        Manage::SetStoragePage(f, false, Stop, false),
        Manage::SetStoragePage(f, false, Stop, false),
    ]
    .into_iter()
    .enumerate()
    {
        run.schedule(
            Stamp {
                tick,
                sequence: sequence as u32,
            },
            Command::Manage(cmd),
        )
        .unwrap();
    }
    use crate::sim::replay::save::{Save, Scenario};
    let encoded = Save::capture(&run, "test.wld", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    assert_eq!(&encoded[8..10], &7u16.to_le_bytes());
    let mut restored = resume_copy(&run);
    assert_eq!(restored.step(), run.step());
    assert_eq!(restored.checkpoint(), run.checkpoint());
    let mut restored = resume_copy(&run);
    let mg = restored.logistics().unwrap().management();
    for j in Job::ALL {
        assert!(mg.policy(f, Person(j), Stop) && mg.policy(f, Person(j), Export));
    }
    for m in Material::ALL {
        assert!(!mg.policy(f, Goods(m), Stop));
        assert_eq!(mg.policy(f, Goods(m), Export), m == Coin);
    }
    order(
        &mut restored,
        Manage::SetStoragePage(f, true, Export, false),
    );
    for j in Job::ALL {
        let mg = restored.logistics().unwrap().management();
        assert!(mg.policy(f, Person(j), Stop) && !mg.policy(f, Person(j), Export));
    }
}

#[test]
fn every_stock_cell_controls_real_dispatch_without_export_loops() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Storehouse), Storehouse);
    advance(&mut run, 6000);
    let base = run.logistics().unwrap();
    let (from, to) = (base.depot.flag, base.depot_at(SITE).unwrap().flag);
    let net = run.network();
    for item in Material::ALL
        .into_iter()
        .map(Goods)
        .chain(Job::ALL.into_iter().map(Person))
    {
        let mut l = base.clone();
        match item {
            Person(j) => l.depot.stock.workers[j as usize] = 1,
            Goods(m) => l.depot.stock.wares[m as usize] = 1,
        }
        for policy in [Stop, Export] {
            assert!(l.manage(0, Manage::Storage(from, item, policy)));
        }
        let dispatch = |l: &mut Logistics| {
            l.process_transfers(net, true);
            l.process_transfers(net, true);
        };
        // Both refusal and two-way redistribution make this store
        // ineligible. A returnee, in contrast, checks only Stop.
        for policy in [Stop, Export] {
            assert!(l.manage(0, Manage::Storage(to, item, policy)));
            if let Person(job) = item {
                assert_eq!(
                    l.return_depot(net, from, job),
                    (policy == Export).then_some(to)
                );
            }
            dispatch(&mut l);
            assert!(l.requests.is_empty() && l.depot.gate.is_none(), "{item:?}");
            assert!(l.manage(0, Manage::Storage(to, item, policy)));
        }
        dispatch(&mut l);
        match item {
            Person(j) => {
                let worker = &l.workers[&l.depot.gate.unwrap()];
                assert_eq!((worker.job, worker.duty), (j, Duty::Transfer(to)));
                assert_eq!(l.depot.stock.workers[j as usize], 0);
            }
            Goods(m) => {
                let v = &l.wares[&l.requests[0]];
                assert_eq!(
                    (v.material, v.target, v.location),
                    (m, to, Location::Reserved)
                );
                assert_eq!(l.stock_left(&l.depot, m), 0);
            }
        }
        l.validate(net, l.tick).unwrap();
    }
}

#[test]
fn refused_privates_do_not_block_free_generals_or_drain_hq_reserves() {
    let (mut w, r) = flat();
    let mut s = supplied(Storehouse);
    for j in [Job::Private, Job::General] {
        s.inventory.workers[j as usize] = 2;
    }
    let mut run = single(&mut w, &r, s, Storehouse);
    run.initialize_reserve();
    advance(&mut run, 6000);
    let l = run.logistics().unwrap();
    let (from, to) = (l.depot.flag, l.depot_at(SITE).unwrap().flag);
    order(&mut run, Manage::Storage(to, Person(Job::Private), Stop));
    for job in [Job::Private, Job::General] {
        order(&mut run, Manage::Storage(from, Person(job), Export));
    }
    let mut walking = None;
    for _ in 0..800 {
        run.step();
        let l = run.logistics().unwrap();
        assert_eq!(l.management().reserve(0), (1, 1));
        assert_eq!(l.management().reserve(4), (1, 1));
        assert_eq!(l.depot.stock.workers[Job::Private as usize], 1);
        assert!(l.workers().all(|w| w.job != Job::Private));
        let generals = l
            .depots()
            .map(|d| d.stock.workers[Job::General as usize])
            .sum::<u16>();
        let mut soldiers = l.workers().filter(|w| w.job == Job::General);
        if let Some(worker) = soldiers.next() {
            assert_eq!(generals, 0);
            assert_eq!(*walking.get_or_insert(worker.id), worker.id);
            assert!(soldiers.next().is_none());
        } else {
            assert_eq!(generals, 1);
        }
    }
    assert!(walking.is_some());
    assert_eq!(
        run.logistics().unwrap().store(to).stock.workers[Job::General as usize],
        1
    );
    order(&mut run, Manage::Storage(to, Person(Job::Private), Stop));
    advance(&mut run, 800);
    assert_eq!(
        run.logistics().unwrap().store(to).stock.workers[Job::Private as usize],
        1
    );
}

#[test]
fn eligible_wares_keep_transport_priority_then_inventory_order() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Storehouse), Storehouse);
    advance(&mut run, 6000);
    let base = run.logistics().unwrap();
    let (from, to) = (base.depot.flag, base.depot_at(SITE).unwrap().flag);
    for (first, blocked, expected) in [(11, Tongs, Hammer), (5, Beer, Coin), (10, Coin, Beer)] {
        let mut l = base.clone();
        for m in [Beer, Coin, Tongs, Hammer] {
            l.depot.stock.wares[m as usize] = 1;
            assert!(l.manage(0, Manage::Storage(from, Goods(m), Export)));
        }
        assert!(l.manage(0, Manage::Transport(first, 0)));
        assert_eq!(l.transport_rank(blocked), 0);
        assert!(l.manage(0, Manage::Storage(to, Goods(blocked), Stop)));
        l.process_transfers(run.network(), true);
        assert_eq!(l.requests.len(), 1);
        let v = &l.wares[&l.requests[0]];
        assert_eq!((v.source, v.target, v.material), (from, to, expected));
        assert_eq!(l.stock_left(&l.depot, blocked), 1);
        assert_eq!(l.stock_left(&l.depot, expected), 0);
    }
}

#[test]
fn worker_in_transit_waits_when_every_store_refuses_then_enters_once() {
    let (mut w, r) = flat();
    let mut s = supplied(Storehouse);
    s.inventory.workers[Job::Baker as usize] = 2;
    let mut run = single(&mut w, &r, s, Storehouse);
    advance(&mut run, 6000);
    let l = run.logistics().unwrap();
    let (from, to) = (l.depot.flag, l.depot_at(SITE).unwrap().flag);
    let item = Person(Job::Baker);
    order(&mut run, Manage::Storage(from, item, Stop));
    order(&mut run, Manage::Storage(from, item, Export));
    for _ in 0..150 {
        run.step();
        if run
            .logistics()
            .unwrap()
            .workers()
            .any(|w| w.duty == Duty::Transfer(to))
        {
            break;
        }
    }
    let id = run.logistics().unwrap().depot.gate.unwrap();
    order(&mut run, Manage::Storage(to, item, Stop));
    order(&mut run, Manage::Storage(from, item, Export));
    advance(&mut run, 200);
    let l = run.logistics().unwrap();
    assert_eq!(l.workers[&id].waiting, Some(Wait::Disconnected));
    assert_eq!(l.workers[&id].job, Job::Baker);
    assert_eq!(l.depot.stock.workers[Job::Baker as usize], 1);
    assert_eq!(l.store(to).stock.workers[Job::Baker as usize], 0);
    let mut copy = resume_copy(&run);
    for sim in [&mut run, &mut copy] {
        order(sim, Manage::Storage(to, item, Stop));
        advance(sim, 800);
        let l = sim.logistics().unwrap();
        assert!(l.workers().all(|w| w.job != Job::Baker));
        assert_eq!(l.depot.stock.workers[Job::Baker as usize], 1);
        assert_eq!(l.store(to).stock.workers[Job::Baker as usize], 1);
    }
    assert_eq!(run.checkpoint(), copy.checkpoint());
}

#[test]
fn policy_preserves_a_dispatched_load_but_a_cut_or_demolition_releases_it() {
    let (mut w, r) = flat();
    let mut s = supplied(Storehouse);
    s.inventory.wares[Beer as usize] = 2;
    let mut run = single(&mut w, &r, s, Storehouse);
    advance(&mut run, 6000);
    let l = run.logistics().unwrap();
    let (from, to) = (l.depot.flag, l.depot_at(SITE).unwrap().flag);
    let road = run.network().flag(from).unwrap().exits[East as usize].unwrap();
    let export = Manage::Storage(from, Goods(Beer), Export);
    order(&mut run, export);
    for _ in 0..150 {
        run.step();
        if run
            .logistics()
            .unwrap()
            .wares()
            .any(|(_, v)| v.material == Beer)
        {
            break;
        }
    }
    order(&mut run, export);
    for _ in 0..300 {
        run.step();
        if run
            .logistics()
            .unwrap()
            .workers()
            .any(|w| w.duty == Duty::Serve(road) && w.cargo.is_some())
        {
            break;
        }
    }
    let l = run.logistics().unwrap();
    let id = l
        .workers()
        .find(|w| w.duty == Duty::Serve(road))
        .unwrap()
        .cargo
        .unwrap();
    assert_eq!(l.wares[&id].material, Beer);
    let mut destroyed = resume_copy(&run);
    assert_eq!(
        send(
            &mut destroyed,
            Command::Demolish {
                at: SITE,
                entrance: to,
                remove_flag: false
            }
        ),
        Outcome::Campaign(Ok(()))
    );
    let cargo = &destroyed.logistics().unwrap().wares[&id];
    assert_eq!(cargo.location, l.wares[&id].location);
    assert_eq!(cargo.target, FlagId::UNASSIGNED);
    let mut destroyed = resume_copy(&destroyed);
    advance(&mut destroyed, 1200);
    let l = destroyed.logistics().unwrap();
    assert_eq!(l.depot.stock.wares[Beer as usize], 2);
    conserved(l, &[(Beer, 2)]);

    // Stop alone does not revoke a dispatched order.
    order(&mut run, Manage::Storage(to, Goods(Beer), Stop));
    let mut intact = resume_copy(&run);
    advance(&mut intact, 1200);
    let l = intact.logistics().unwrap();
    assert_eq!(l.store(to).stock.wares[Beer as usize], 1);
    conserved(l, &[(Beer, 2)]);

    edit(&mut run, Edit::RemoveRoad(road));
    let mut restored = resume_copy(&run);
    for sim in [&mut run, &mut restored] {
        advance(sim, 240);
        let l = sim.logistics().unwrap();
        assert_ne!(l.ware(id).map(|v| v.target), Some(to));
        conserved(l, &[(Beer, 2)]);
    }
    assert_eq!(run.checkpoint(), restored.checkpoint());
    let mut restored = resume_copy(&run);
    for sim in [&mut run, &mut restored] {
        assert_eq!(link(sim, GATE, 6), to);
        advance(sim, 1200);
        let l = sim.logistics().unwrap();
        assert!(!l.wares.contains_key(&id));
        assert_eq!(l.depot.stock.wares[Beer as usize], 2);
        assert_eq!(l.store(to).stock.wares[Beer as usize], 0);
        conserved(l, &[(Beer, 2)]);
    }
    assert_eq!(run.checkpoint(), restored.checkpoint());
}

#[test]
fn demolition_with_no_accepting_store_preserves_the_load_at_its_real_flag() {
    let (mut w, r) = flat();
    let mut s = supplied(Storehouse);
    s.inventory.wares[Beer as usize] = 1;
    let mut run = single(&mut w, &r, s, Storehouse);
    advance(&mut run, 6000);
    let l = run.logistics().unwrap();
    let (from, to) = (l.depot.flag, l.depot_at(SITE).unwrap().flag);
    let stop = Manage::Storage(from, Goods(Beer), Stop);
    let export = Manage::Storage(from, Goods(Beer), Export);
    order(&mut run, stop);
    order(&mut run, export);
    for _ in 0..400 {
        run.step();
        if run
            .logistics()
            .unwrap()
            .workers()
            .any(|w| matches!(w.duty, Duty::Serve(_)) && w.cargo.is_some())
        {
            break;
        }
    }
    let carrier = run
        .logistics()
        .unwrap()
        .workers()
        .find(|w| matches!(w.duty, Duty::Serve(_)))
        .unwrap();
    let (by, id) = (carrier.id, carrier.cargo.unwrap());
    assert_eq!(
        send(
            &mut run,
            Command::Demolish {
                at: SITE,
                entrance: to,
                remove_flag: false
            }
        ),
        Outcome::Campaign(Ok(()))
    );
    let l = run.logistics().unwrap();
    assert_eq!(l.wares[&id].target, FlagId::UNASSIGNED);
    assert_eq!(l.wares[&id].location, Location::Carried(by));
    let mut restored = resume_copy(&run);
    advance(&mut run, 800);
    advance(&mut restored, 800);
    assert_eq!(run.checkpoint(), restored.checkpoint());
    let l = run.logistics().unwrap();
    assert!(matches!(l.wares[&id].location, Location::Flag { flag, .. } if flag == to));
    assert_eq!(l.depot.stock.wares[Beer as usize], 0);
    assert_eq!(l.unassigned, BTreeSet::from([id]));
    let mut invalid = l.clone();
    invalid.wares.get_mut(&id).unwrap().to_building = false;
    assert!(invalid.validate(run.network(), l.tick).is_err());
    let mut restored = resume_copy(&run);
    for sim in [&mut run, &mut restored] {
        // The Stop and Export bits independently exclude the HQ.
        order(sim, stop);
        advance(sim, 100);
        assert_eq!(
            sim.logistics().unwrap().wares[&id].target,
            FlagId::UNASSIGNED
        );
        order(sim, export);
        for _ in 0..80 {
            if (sim.simulation().frame() + 3).is_multiple_of(80) {
                break;
            }
            assert_eq!(
                sim.logistics().unwrap().wares[&id].target,
                FlagId::UNASSIGNED
            );
            sim.step();
        }
        assert!((sim.simulation().frame() + 3).is_multiple_of(80));
        assert_eq!(sim.logistics().unwrap().wares[&id].target, from);
        advance(sim, 800);
        let l = sim.logistics().unwrap();
        assert!(l.unassigned.is_empty() && !l.wares.contains_key(&id));
        assert_eq!(l.depot.stock.wares[Beer as usize], 1);
        conserved(l, &[(Beer, 1)]);
    }
    assert_eq!(run.checkpoint(), restored.checkpoint());
}

#[test]
fn refused_fresh_production_fills_real_slots_and_resumes_after_admission() {
    let (mut w, r) = flat();
    let mut s = supplied(Brewery);
    for m in [Grain, Water] {
        s.inventory.wares[m as usize] = 9;
    }
    let mut run = single(&mut w, &r, s, Brewery);
    let home = run.logistics().unwrap().depot.flag;
    let refuse = Manage::Storage(home, Goods(Beer), Stop);
    let export = Manage::Storage(home, Goods(Beer), Export);
    order(&mut run, refuse);
    order(&mut run, export);
    for _ in 0..25000 {
        run.step();
        if run.logistics().unwrap().building_at(SITE).unwrap().blocked == Some(Blocker::FullFlag) {
            break;
        }
    }
    let l = run.logistics().unwrap();
    let b = l.building_at(SITE).unwrap();
    assert_eq!(b.blocked, Some(Blocker::FullFlag));
    assert!(l.full(b.flag));
    assert_eq!(l.unassigned.len(), 8);
    for id in &l.unassigned {
        let ware = &l.wares[id];
        assert_eq!(ware.material, Beer);
        assert!(matches!(ware.location, Location::Flag { flag, .. } if flag == b.flag));
        assert_eq!(ware.target, FlagId::UNASSIGNED);
    }
    let brewer = &l.workers[&b.assigned.unwrap()];
    assert_eq!(brewer.waiting, Some(Wait::FullFlag));
    assert_eq!(l.wares[&brewer.cargo.unwrap()].material, Beer);
    let initial = [(Grain, 9), (Water, 9), (Beer, 0)];
    conserved(l, &initial);
    let mut restored = resume_copy(&run);
    for sim in [&mut run, &mut restored] {
        order(sim, refuse);
        advance(sim, 100);
        assert_eq!(sim.logistics().unwrap().unassigned.len(), 8);
        order(sim, export);
        advance(sim, 6000);
        let l = sim.logistics().unwrap();
        assert!(l.unassigned.is_empty());
        assert_eq!(l.depot.stock.wares[Beer as usize], 9);
        conserved(l, &initial);
    }
    assert_eq!(run.checkpoint(), restored.checkpoint());
}

#[test]
fn personnel_follow_the_free_door_and_alternate_with_real_freight() {
    for cargo in [0, 4] {
        let (mut w, rules) = flat();
        let mut stock = supplied(Storehouse);
        stock.inventory.workers[Job::General as usize] = 5;
        stock.inventory.wares[Beer as usize] = cargo;
        let mut run = single(&mut w, &rules, stock, Storehouse);
        advance(&mut run, 6000);
        let l = run.logistics().unwrap();
        let (from, to) = (l.depot.flag, l.depot_at(SITE).unwrap().flag);
        for item in [Goods(Beer), Person(Job::General)] {
            order(&mut run, Manage::Storage(from, item, Export));
        }
        let mut ids = std::collections::BTreeSet::new();
        let mut departures = Vec::new();
        let mut mixed = false;
        let mut twin = resume_copy(&run);
        for _ in 0..1200 {
            assert_eq!(run.step(), twin.step());
            let l = run.logistics().unwrap();
            let people: Vec<_> = l.workers().filter(|w| w.job == Job::General).collect();
            assert_eq!(
                people.len()
                    + l.depots()
                        .map(|d| d.stock.workers[Job::General as usize] as usize)
                        .sum::<usize>(),
                5
            );
            for w in people {
                if ids.insert(w.id) {
                    assert_eq!(w.duty, Duty::Transfer(to));
                    assert_eq!(l.depot.gate, Some(w.id));
                    departures.push(l.tick());
                }
            }
            mixed |= ids.len() < 5
                && !ids.is_empty()
                && (1..cargo).contains(&l.depot.stock.wares[Beer as usize]);
            conserved(l, &[(Beer, u64::from(cargo))]);
        }
        assert!(run.checkpoint() == twin.checkpoint());
        assert_eq!(departures.len(), 5);
        assert!(departures.windows(2).all(|p| p[1] - p[0] >= 19));
        if cargo == 0 {
            assert!(
                departures.windows(2).all(|p| p[1] - p[0] == 20),
                "{departures:?}"
            );
        } else {
            assert!(mixed, "{departures:?}");
        }
        let end = run.logistics().unwrap().store(to);
        assert_eq!(end.stock.workers[Job::General as usize], 5);
        assert_eq!(end.stock.wares[Beer as usize], cargo);
    }
}
