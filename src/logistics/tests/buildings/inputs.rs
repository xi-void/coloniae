//! Warehouse pull on the same roads and gates used by normal settlements.
use super::*;

#[test]
fn smelter_pipelines_two_inputs_and_recovers_after_a_cut() {
    let (mut w, r) = flat();
    let mut s = supplied(Smelter);
    for m in [Ore, Coal] {
        s.inventory.wares[m as usize] = 24;
    }
    let mut run = Replay::with_hq(&mut w, &r, START, s, 1234).unwrap();
    let mid = Node { x: 19, y: 17 };
    let end = SITE;
    let junction = link(&mut run, GATE, 3);
    link(&mut run, mid, 3);
    let plant = build(&mut run, end, Smelter);
    let enough = |run: &Replay| {
        let b = run.logistics().unwrap().building(plant).unwrap();
        [Ore, Coal].iter().all(|&m| b.inbound[m as usize] >= 2)
    };
    for _ in 0..8000 {
        if enough(&run) {
            break;
        }
        run.step();
    }
    assert!(enough(&run));
    let road = run.network().flag(junction).unwrap().exits[East as usize].unwrap();
    let mut restored = resume_copy(&run);
    for replay in [&mut run, &mut restored] {
        edit(replay, Edit::RemoveRoad(road));
        advance(replay, 240);
        let l = replay.logistics().unwrap();
        l.works.check_demand();
        conserved(l, &[(Ore, 24), (Coal, 24), (Iron, 0)]);
        assert_eq!(link(replay, mid, 3), plant);
        let mut peaks = [0; 2];
        for _ in 0..10_000 {
            replay.step();
            let l = replay.logistics().unwrap();
            let b = l.building(plant).unwrap();
            for (i, m) in [Ore, Coal].into_iter().enumerate() {
                let j = m as usize;
                assert!(b.stock[j] + b.inbound[j] <= b.kind.capacity(m));
                peaks[i] = peaks[i].max(b.stock[j]);
            }
        }
        assert_eq!(peaks, [6, 6]);
        let l = replay.logistics().unwrap();
        assert!(l.production_stats().produced[Iron as usize] > 4);
        conserved(l, &[(Ore, 24), (Coal, 24), (Iron, 0)]);
    }
    assert!(run.checkpoint() == restored.checkpoint());
}

#[test]
fn each_industrial_input_respects_its_own_free_slots() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Smelter), Smelter);
    advance(&mut run, 6000);
    for k in [
        Smelter,
        Armory,
        Mint,
        Metalworks,
        Brewery,
        Bakery,
        Mill,
        Sawmill,
        Slaughterhouse,
        PigFarm,
        DonkeyBreeder,
        IronMine,
        GoldMine,
        GraniteMine,
        CoalMine,
        Shipyard,
        Catapult,
    ] {
        for &open in k.inputs() {
            let mut l = run.logistics().unwrap().clone();
            let f = l.building_at(SITE).unwrap().flag;
            let b = l.works.buildings.get_mut(&f).unwrap();
            assert!(b.stage == Stage::Ready);
            b.kind = k;
            l.works.consumers = Default::default();
            for &m in k.inputs() {
                let alternative = k.size() == crate::world::Size::Mine && m != open;
                l.depot.stock.wares[m as usize] = if alternative { 0 } else { 24 };
                b.stock[m as usize] = if alternative {
                    0
                } else {
                    k.capacity(m) - u8::from(m == open)
                };
            }
            l.works.index(f);
            l.balance_inputs(run.network());
            assert_eq!(l.requests.len(), 1, "{k:?}");
            let cargo = &l.wares[&l.requests[0]];
            assert_eq!((cargo.target, cargo.material), (f, open));
            assert_eq!(l.building(f).unwrap().inbound[open as usize], 1);
            assert!(!l.works.consumers[open as usize].contains(&f));
            l.balance_inputs(run.network());
            assert_eq!(l.requests.len(), 1);
        }
    }
}

#[test]
fn competing_grain_consumers_share_stock_and_respect_weights() {
    let (mut w, r) = flat();
    let mut s = supplied(Mill);
    s.inventory.workers[Brewery.job() as usize] = 1;
    let mut run = Replay::with_hq(&mut w, &r, START, s, 1234).unwrap();
    let near = Node { x: 19, y: 16 };
    link(&mut run, GATE, 3);
    link(&mut run, near.adjacent(SouthEast), 3);
    let a = build(&mut run, near, Mill);
    let b = build(&mut run, SITE, Brewery);
    advance(&mut run, 10_000);
    let mut l = run.logistics().unwrap().clone();
    assert!(l.requests.is_empty());
    l.depot.stock.wares[Grain as usize] = 2;
    assert!(l.adjust(0, Priority::Input(Brewery, Grain), true).is_some());
    l.balance_inputs(run.network());
    assert_eq!(l.wares[&l.requests[0]].target, b);
    // Keep the first porter on the road while another consumer is empty.
    let id = l.requests.pop_front().unwrap();
    l.depot.stock.wares[Grain as usize] -= 1;
    let worker = l.send_from(run.network(), l.depot.flag, Duty::Porter, Some(id));
    l.wares.get_mut(&id).unwrap().location = Location::Carried(worker);
    l.balance_inputs(run.network());
    assert_eq!(l.wares[&l.requests[0]].target, a);
    assert_eq!(l.available(Grain), 0);
    l.balance_inputs(run.network());
    assert_eq!(l.requests.len(), 1);
    conserved(&l, &[(Grain, 2)]);
}

#[test]
fn construction_keeps_the_last_boards_ahead_of_shipyard_refills() {
    competing_site(Shipyard, Board);
}

#[test]
fn construction_keeps_the_last_stones_ahead_of_catapult_ammunition() {
    competing_site(Catapult, Stone);
}

fn competing_site(kind: BuildingKind, m: Material) {
    let (mut w, r) = flat();
    let mut s = supplied(kind);
    s.inventory.wares[m as usize] = u16::from(kind.cost(m));
    let mut run = Replay::with_hq(&mut w, &r, START, s, 1234).unwrap();
    let near = Node { x: 19, y: 16 };
    link(&mut run, GATE, 3);
    let consumer = build(&mut run, near, kind);
    advance(&mut run, 6000);
    link(&mut run, near.adjacent(SouthEast), 3);
    let mill = build(&mut run, SITE, Mill);
    advance(&mut run, 2000);
    let mut l = run.logistics().unwrap().clone();
    let j = m as usize;
    assert!(l.works.consumers[j].contains(&consumer));
    assert!(l.works.consumers[j].contains(&mill));
    l.depot.stock.wares[j] = u16::from(Mill.cost(m));
    l.order_materials(run.network());
    l.balance_inputs(run.network());
    assert_eq!(l.building(mill).unwrap().inbound[j], 1);
    assert_eq!(l.building(consumer).unwrap().inbound[j], 0);
    l.depot.stock.wares[j] += 1;
    l.works.wake.material(m);
    l.balance_inputs(run.network());
    assert_eq!(l.building(consumer).unwrap().inbound[j], 1);
    assert_eq!(l.available(m), 1);
}

#[test]
fn stopping_releases_only_unsent_stock_and_resume_wakes_demand() {
    stop_and_resume(Smelter, Ore);
}

#[test]
fn stopping_a_catapult_only_releases_unlaunched_ammunition() {
    stop_and_resume(Catapult, Stone);
}

fn stop_and_resume(kind: BuildingKind, m: Material) {
    let (mut w, r) = flat();
    let mut s = supplied(kind);
    s.inventory.wares[m as usize] = u16::from(kind.cost(m));
    let mut run = single(&mut w, &r, s, kind);
    advance(&mut run, 6000);
    let mut l = run.logistics().unwrap().clone();
    let f = l.building_at(SITE).unwrap().flag;
    let net = run.network();
    l.depot.stock.wares[m as usize] = 6;
    l.send_freight(net);
    let first = l.wares().find(|(_, w)| w.target == f).unwrap().0;
    l.balance_inputs(net);
    let pending = l.requests[0];
    assert_eq!(l.building(f).unwrap().inbound[m as usize], 2);
    assert!(l.manage(0, Manage::Production(f, false)));
    l.balance_inputs(net);
    assert!(l.requests.is_empty());
    assert_eq!(l.available(m), 5);
    assert!(!l.wares.contains_key(&pending));
    assert!(matches!(l.wares[&first].location, Location::Carried(_)));
    assert!(l.manage(0, Manage::Production(f, true)));
    l.balance_inputs(net);
    assert_eq!(l.requests.len(), 1);
    assert_eq!(l.available(m), 4);
    assert_eq!(l.building(f).unwrap().deficit(m), kind.capacity(m) - 2);
    l.validate(net, l.tick).unwrap();
    conserved(&l, &[(m, 6 + u64::from(kind.cost(m)))]);
}

#[test]
fn mine_food_uses_one_budget_across_alternatives_and_legacy_stock() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Smelter), Smelter);
    advance(&mut run, 6000);
    let mut l = run.logistics().unwrap().clone();
    let f = l.building_at(SITE).unwrap().flag;
    l.works.buildings.get_mut(&f).unwrap().kind = CoalMine;
    l.works.consumers = Default::default();
    l.works.index(f);
    for m in [Bread, Ham, Fish] {
        l.depot.stock.wares[m as usize] = 1;
    }
    l.send_freight(run.network());
    l.balance_inputs(run.network());
    let mine = l.building(f).unwrap();
    assert_eq!(mine.inbound.iter().sum::<u8>(), 2);
    assert_eq!(l.requests.len(), 1);
    for &m in CoalMine.inputs() {
        assert_eq!(mine.deficit(m), 0);
    }
    // A pre-upgrade mine can already have a different meal in every slot.
    let mut old = mine.clone();
    old.inbound.fill(0);
    for &m in old.kind.inputs() {
        old.stock[m as usize] = 1;
    }
    assert!(old.kind.inputs().iter().all(|&m| old.deficit(m) == 0));
    old.stock[Fish as usize] = 0;
    old.stock[Ham as usize] = 0;
    assert!(old.kind.inputs().iter().all(|&m| old.deficit(m) == 1));
}

#[test]
fn rebuilding_demand_after_every_tick_keeps_the_same_ports_and_cargo() {
    let (mut w, rules) = flat();
    let mut run = single(&mut w, &rules, supplied(Smelter), Smelter);
    advance(&mut run, 6000);
    let mut warm = run.logistics().unwrap().clone();
    let target = warm.building_at(SITE).unwrap().flag;
    for m in [Ore, Coal] {
        warm.depot.stock.wares[m as usize] = 24;
    }
    let mut cold = warm.clone();
    let mut a = Network::from_queries(run.network().queries());
    let mut b = Network::from_queries(run.network().queries());
    let mut rng = crate::sim::GameplayRng::new(0);
    let mut resumed = crate::sim::GameplayRng::new(0);
    for step in 1..=2400 {
        cold.works.wake = Default::default();
        for (l, net, r) in [
            (&mut warm, &mut a, &mut rng),
            (&mut cold, &mut b, &mut resumed),
        ] {
            if matches!(step, 87 | 161) {
                assert!(l.manage(0, Manage::Production(target, step == 161)));
            }
            l.advance(net, l.tick + 1, step, r);
        }
        assert!(warm == cold, "rebuilding the index changed step {step}");
    }
    assert!(warm.production_stats().produced[Iron as usize] > 0);
    conserved(&warm, &[(Ore, 24), (Coal, 24), (Iron, 0)]);
}

#[test]
fn connected_site_receives_its_bill_without_a_builder() {
    let (mut w, r) = flat();
    let mut stock = supplied(Mill);
    stock.inventory.workers[Job::Builder as usize] = 0;
    let mut run = Replay::with_hq(&mut w, &r, START, stock, 1234).unwrap();
    let f = build(&mut run, SITE, Mill);
    advance(&mut run, 400);
    let mut old = run.logistics().unwrap().clone();
    assert_eq!(old.counts.dispatched, 0);
    for m in [Board, Stone] {
        assert!(old.works.consumers[m as usize].remove(&f));
    }
    old.rebind(run.logistics().unwrap(), run.world(), false)
        .unwrap();
    old.works.check_demand();
    assert_eq!(link(&mut run, GATE, 6), f);
    let mut direct = run.logistics().unwrap().clone();
    assert_eq!(
        direct.destination(run.network(), direct.depot.flag, Board),
        Some(f)
    );
    advance(&mut run, 80);
    let b = run.logistics().unwrap().building(f).unwrap();
    assert!(b.inbound[Board as usize] > 0);
    let mut twin = resume_copy(&run);
    for replay in [&mut run, &mut twin] {
        advance(replay, 1800);
        let l = replay.logistics().unwrap();
        let b = l.building(f).unwrap();
        assert_eq!(b.assigned, None);
        assert_eq!(b.built, [0; 3]);
        assert_eq!(b.stage, Stage::Construction);
        for m in [Board, Stone] {
            assert_eq!(b.stock[m as usize], Mill.cost(m));
            assert_eq!(b.inbound[m as usize], 0);
        }
        assert_eq!(l.counts.dispatched, 4);
        assert_eq!(
            send(
                replay,
                Command::Demolish {
                    at: SITE,
                    entrance: f,
                    remove_flag: false
                }
            ),
            Outcome::Campaign(Ok(()))
        );
        advance(replay, 80);
        let l = replay.logistics().unwrap();
        for m in [Board, Stone] {
            assert_eq!(l.demolition_losses()[m as usize], u64::from(Mill.cost(m)));
        }
    }
    assert!(run.checkpoint() == twin.checkpoint());
}

#[test]
fn workshop_fills_while_waiting_for_its_specialist_without_processing() {
    let (mut w, r) = flat();
    let mut stock = supplied(Bakery);
    stock.inventory.workers[Job::Baker as usize] = 0;
    stock.inventory.wares[Flour as usize] = 12;
    stock.inventory.wares[Water as usize] = 12;
    let mut run = single(&mut w, &r, stock, Bakery);
    advance(&mut run, 5000);
    let l = run.logistics().unwrap();
    let b = l.building_at(SITE).unwrap();
    assert_eq!(b.stage, Stage::Ready);
    assert!(!b.staffed());
    assert_eq!(b.stock[Flour as usize], Bakery.capacity(Flour));
    assert_eq!(l.production_stats().used[Flour as usize], 0);
    assert_eq!(l.production_stats().produced[Bread as usize], 0);
    resume_copy(&run);
}

#[test]
fn last_survey_opens_freight_even_while_the_only_builder_is_busy() {
    let (mut w, rules) = flat();
    let n = SITE.adjacent(East);
    w.plane_mut(Layer::Height)[(n.x + n.y * 32) as usize] = 2;
    let mut stock = supplied(Sawmill);
    stock.inventory.workers[Job::Leveler as usize] = 1;
    let mut run = Replay::with_hq(&mut w, &rules, START, stock, 1234).unwrap();
    let mid = Node { x: 19, y: 16 };
    link(&mut run, GATE, 3);
    link(&mut run, mid.adjacent(SouthEast), 3);
    build(&mut run, mid, Shipyard);
    let flag = build(&mut run, SITE, Sawmill);
    assert_eq!(
        run.logistics().unwrap().building(flag).unwrap().stage,
        Stage::Leveling
    );
    let mut delivered = false;
    for _ in 0..4000 {
        run.step();
        let l = run.logistics().unwrap();
        let b = l.building(flag).unwrap();
        if b.stage == Stage::Leveling {
            assert_eq!((b.stock, b.inbound), ([0; 31], [0; 31]));
            assert!(!l.works.consumers[Board as usize].contains(&flag));
        } else if b.assigned.is_none() && b.stock[Board as usize] > 0 {
            assert_eq!(b.built, [0; 3]);
            assert_eq!(l.economy().leveled, 1);
            delivered = true;
            break;
        }
    }
    assert!(delivered);
    let mut twin = resume_copy(&run);
    for game in [&mut run, &mut twin] {
        advance(game, 6000);
        let b = game.logistics().unwrap().building(flag).unwrap();
        assert_eq!(b.stage, Stage::Ready);
        assert!(b.staffed());
    }
    assert!(run.checkpoint() == twin.checkpoint());
}
