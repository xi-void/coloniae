//! Freight after a cut, from the unsent order through the final doorstep.
use super::*;
use crate::sim::replay::save::{Save, Scenario};

const MID: Node = Node { x: 19, y: 17 };
const COIN: usize = Coin as usize;

fn coin_route<'a>(w: &'a mut World, r: &'a WorldRules) -> Replay<'a> {
    let mut s = supplied(Fortress);
    s.inventory.wares[COIN] = 1;
    let mut run = single(w, r, s, Fortress);
    edit(&mut run, Edit::Place(MID));
    enable_post_coins(&mut run);
    run
}

fn wait_for_coin(run: &mut Replay, ready: impl Fn(&Logistics, &Ware) -> bool) -> WareId {
    for _ in 0..12000 {
        let l = run.logistics().unwrap();
        if let Some((id, _)) = l.wares().find(|(_, v)| v.material == Coin && ready(l, v)) {
            return id;
        }
        run.step();
    }
    panic!("coin did not reach the requested phase");
}

fn cut(run: &mut Replay, from: Node) {
    let net = run.network();
    let road = net.flag(net.flag_at(from).unwrap()).unwrap().exits[East as usize].unwrap();
    edit(run, Edit::RemoveRoad(road));
}

#[test]
fn downstream_cut_before_pickup_in_hand_and_at_intermediate_flag() {
    for phase in 0..4 {
        let (mut w, rules) = flat();
        let mut run = coin_route(&mut w, &rules);
        let mid = run.network().flag_at(MID).unwrap();
        let id = wait_for_coin(&mut run, |l, v| match (phase, v.location) {
            (0, Location::Carried(by)) => l.workers[&by].duty == Duty::Porter,
            (1, Location::Flag { flag, .. }) => flag == l.depot.flag && v.claimed_by.is_some(),
            (2, Location::Carried(by)) => {
                l.workers[&by].goal == Some(mid) && l.workers[&by].motion.is_some()
            }
            (3, Location::Flag { flag, .. }) => flag == mid,
            _ => false,
        });
        let before = run.logistics().unwrap().wares[&id].clone();
        cut(&mut run, MID);
        let mut twin = resume_copy(&run);
        let mut released = false;
        for _ in 0..1200 {
            assert_eq!(run.step(), twin.step());
            let l = run.logistics().unwrap();
            conserved(l, &[(Coin, 1)]);
            let Some(v) = l.ware(id) else { break };
            if v.target != before.target {
                released = true;
                assert_eq!(l.building(before.target).unwrap().inbound[COIN], 0);
                assert!(l.works.consumers[COIN].contains(&before.target));
                assert_eq!(v.source, before.source);
                if v.target == FlagId::UNASSIGNED {
                    assert!(l.unassigned.contains(&id));
                    assert_eq!((v.next, v.claimed_by), (None, None));
                    assert!(l.workers().all(|w| w.pickup != Some(id)));
                } else {
                    assert_eq!(v.target, l.depot.flag);
                }
            }
        }
        assert!(released);
        let l = run.logistics().unwrap();
        assert_eq!(l.depot.stock.wares[COIN], 1);
        assert!(l.unassigned.is_empty() && l.ware(id).is_none());
        assert_eq!(run.checkpoint(), twin.checkpoint());
    }
}

#[test]
fn split_replaces_the_hop_without_revoking_a_committed_coin() {
    let (mut w, rules) = flat();
    let mut s = supplied(Fortress);
    s.inventory.wares[COIN] = 1;
    let mut run = single(&mut w, &rules, s, Fortress);
    enable_post_coins(&mut run);
    let id = wait_for_coin(&mut run, |_, v| v.claimed_by.is_some());
    let before = run.logistics().unwrap().wares[&id].clone();
    assert_eq!(
        send(
            &mut run,
            Command::Manage(Manage::Coins(before.target, false))
        ),
        Outcome::Campaign(Ok(()))
    );
    edit(&mut run, Edit::Place(MID));
    let l = run.logistics().unwrap();
    let v = &l.wares[&id];
    assert_eq!(v.target, before.target);
    assert_eq!(l.building(v.target).unwrap().inbound[COIN], 1);
    assert!(l.unassigned.is_empty());
    assert!(run.network().road(before.next.unwrap()).is_none());
    let road = run.network().road(v.next.unwrap()).unwrap();
    assert_eq!(road.other(l.depot.flag), run.network().flag_at(MID));
    let mut twin = resume_copy(&run);
    advance(&mut run, 1600);
    advance(&mut twin, 1600);
    assert_eq!(run.checkpoint(), twin.checkpoint());
    let l = run.logistics().unwrap();
    assert!(l.ware(id).is_none());
    assert_eq!(l.production_stats().promotions, 1);
    conserved(l, &[(Coin, 1)]);
}

#[test]
fn isolated_coin_waits_for_reconnection_and_enabled_demand() {
    let (mut w, rules) = flat();
    let mut run = coin_route(&mut w, &rules);
    let mid = run.network().flag_at(MID).unwrap();
    let id = wait_for_coin(
        &mut run,
        |_, v| matches!(v.location, Location::Flag {flag,..} if flag == mid),
    );
    let l = run.logistics().unwrap();
    let coin = l.wares[&id].clone();
    let home = l.depot.flag;
    cut(&mut run, MID);
    cut(&mut run, GATE);
    for cmd in [
        Manage::Coins(coin.target, false),
        Manage::Storage(home, StockItem::Ware(Coin), Policy::Stop),
    ] {
        assert_eq!(
            send(&mut run, Command::Manage(cmd)),
            Outcome::Campaign(Ok(()))
        );
    }
    advance(&mut run, 480);
    let mut resumed = resume_copy(&run);
    for sim in [&mut run, &mut resumed] {
        assert_eq!(link(sim, GATE, 3), mid);
        assert_eq!(link(sim, MID, 3), coin.target);
        advance(sim, 240);
        let l = sim.logistics().unwrap();
        assert_eq!(l.unassigned, BTreeSet::from([id]));
        assert_eq!(l.wares[&id].location, coin.location);
        assert_eq!(l.wares[&id].last_progress, coin.last_progress);
        assert_eq!(l.building(coin.target).unwrap().inbound[COIN], 0);
        assert_eq!(
            send(sim, Command::Manage(Manage::Coins(coin.target, true))),
            Outcome::Campaign(Ok(()))
        );
        advance(sim, 80);
        let l = sim.logistics().unwrap();
        assert_eq!(l.wares[&id].target, coin.target);
        assert_eq!(l.building(coin.target).unwrap().inbound[COIN], 1);
        advance(sim, 800);
        let l = sim.logistics().unwrap();
        assert!(l.ware(id).is_none());
        assert_eq!(l.depot.stock.wares[COIN], 0);
        conserved(l, &[(Coin, 1)]);
    }
    assert_eq!(run.checkpoint(), resumed.checkpoint());
}

#[test]
fn coin_stop_or_cut_cancels_only_unsent_stock() {
    let (mut w, rules) = flat();
    let mut run = single(&mut w, &rules, supplied(Fortress), Fortress);
    enable_post_coins(&mut run);
    advance(&mut run, 9000);
    for stop in [false, true] {
        let mut l = run.logistics().unwrap().clone();
        let mut net = Network::from_queries(run.network().queries());
        let target = l.building_at(SITE).unwrap().flag;
        l.depot.stock.wares[COIN] = 1;
        l.request_nonindustrial(&net);
        assert_eq!(l.available(Coin), 0);
        assert_eq!(l.building(target).unwrap().inbound[COIN], 1);
        if stop {
            assert!(l.manage(0, Manage::Coins(target, false)));
        } else {
            let road = net.flag(target).unwrap().exits[West as usize].unwrap();
            l.edit(&mut net, 0, Edit::RemoveRoad(road)).unwrap();
        }
        assert_eq!(l.available(Coin), 1);
        assert_eq!(l.building(target).unwrap().inbound[COIN], 0);
        assert!(l.wares.is_empty() && l.requests.is_empty());
        l.validate(&net, l.tick).unwrap();
    }
}

#[test]
fn every_material_returns_from_a_cut_store_route_without_a_new_id() {
    let (mut w, rules) = flat();
    let mut run = single(&mut w, &rules, supplied(Storehouse), Storehouse);
    advance(&mut run, 6000);
    for m in Material::ALL {
        let mut net = Network::from_queries(run.network().queries());
        let mut l = run.logistics().unwrap().clone();
        let home = l.depot.flag;
        let to = l.depot_at(SITE).unwrap().flag;
        let i = m as usize;
        l.depot.stock.wares[i] += 1;
        let count = l.depot.stock.wares[i];
        l.reserve_delivery(home, to, m);
        let id = l.requests[0];
        let road = net.flag(to).unwrap().exits[West as usize].unwrap();
        let mut rng = crate::sim::GameplayRng::new(0);
        l.send_freight(&net);
        let mut step = |l: &mut Logistics, net: &mut Network| {
            let tick = l.tick + 1;
            l.advance(net, tick, (tick + 1) as u16, &mut rng);
        };
        for _ in 0..40 {
            step(&mut l, &mut net);
            if matches!(l.wares[&id].location, Location::Flag { .. }) {
                break;
            }
        }
        assert_eq!(l.wares[&id].next, Some(road));
        l.edit(&mut net, 0, Edit::RemoveRoad(road)).unwrap();
        assert_eq!(l.unassigned, BTreeSet::from([id]));
        assert_eq!(l.slots(home)[0], Some(id));
        l.redispatch(&net);
        assert_eq!(l.wares[&id].target, home);
        assert_eq!(l.depot.stock.wares[i], count - 1);
        for _ in 0..300 {
            step(&mut l, &mut net);
            assert_eq!(
                l.depot.stock.wares[i] + u16::from(l.ware(id).is_some()),
                count
            );
        }
        assert!(l.ware(id).is_none());
        assert_eq!(l.store(to).stock.wares[i], 0);
        l.validate(&net, l.tick).unwrap();
    }
}

#[test]
fn old_save_with_a_missing_hop_releases_the_consumer_once() {
    let (mut w, rules) = flat();
    let (mut net, mut l) = Logistics::found(&mut w, &rules, START, supplied(Mill)).unwrap();
    let gate = l.found_site(&mut net, 0, SITE, Mill).unwrap();
    let home = l.depot.flag;
    // Reconstruct the old writer's record at an isolated construction site.
    let id = l.reserve(Board, gate, true, 0);
    l.requests.pop_back();
    l.depot.stock.wares[BOARD] -= 1;
    l.record_inbound(gate, Board);
    assert!(l.put(&net, home, id));
    assert_eq!(l.unassigned, BTreeSet::from([id]));
    l.unassigned.clear();
    l.wares.get_mut(&id).unwrap().target = gate;
    l.record_inbound(gate, Board);
    let base = Replay::prepared(net, l, 1234);
    let bytes = Save::capture(&base, "test.wld", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let mut run = Save::decode(&bytes).unwrap().resume(&base).unwrap();
    let l = run.logistics().unwrap();
    assert_eq!(l.building(gate).unwrap().inbound[BOARD], 0);
    assert_eq!(l.unassigned, BTreeSet::from([id]));
    assert_eq!(l.slots(home)[0], Some(id));
    let mut twin = resume_copy(&run);
    advance(&mut run, 400);
    advance(&mut twin, 400);
    assert_eq!(run.checkpoint(), twin.checkpoint());
    assert_eq!(run.logistics().unwrap().depot.stock.boards(), 12);
}

#[test]
#[ignore = "requires German Gold and a private copy of Roman III at tick 63124"]
fn miss202_both_stranded_coins_reach_the_promotion_fortress() {
    let Some(path) = std::env::var_os("S2_STRANDED_SAVE") else {
        eprintln!("Set S2_STRANDED_SAVE to a private copy of the tick 63124 save.");
        return;
    };
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let bytes = std::fs::read(path).unwrap();
    let save = Save::decode(&bytes).unwrap();
    assert_eq!(&bytes[14..18], &0x3eec356au32.to_le_bytes());
    assert_eq!(save.map(), "DATA/MAPS/MISS202.WLD");
    let mut map = crate::assets::Map::load(&root.join(save.map())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let base = Replay::mission(
        &mut map.world,
        &rules,
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut run = save.resume(&base).unwrap();
    let l = run.logistics().unwrap();
    let target = l.building_at(Node { x: 23, y: 104 }).unwrap().flag;
    let ids = [WareId(3470), WareId(3605)];
    assert_eq!(l.tick(), 63124);
    assert_eq!(l.unassigned, BTreeSet::from(ids));
    assert!(run
        .campaign()
        .unwrap()
        .opponents()
        .all(|l| l.unassigned.is_empty()));
    assert_eq!(l.building(target).unwrap().inbound[COIN], 1);
    for (id, at, old, progress) in [
        (ids[0], Node { x: 26, y: 98 }, Node { x: 64, y: 95 }, 58850),
        (ids[1], Node { x: 57, y: 72 }, Node { x: 60, y: 72 }, 62087),
    ] {
        let v = &l.wares[&id];
        let flag = run.network().flag_at(at).unwrap();
        assert_eq!(v.location, Location::Flag { flag, slot: 0 });
        assert_eq!(l.slots(flag)[0], Some(id));
        assert_eq!((v.material, v.last_progress), (Coin, progress));
        assert_eq!((v.claimed_by, v.next), (None, None));
        assert_eq!(l.building_at(old).unwrap().inbound[COIN], 0);
    }
    let mut twin = resume_copy(&run);
    let mut legs = [0; 2];
    let mut arrived = [None; 2];
    while run.simulation().ticks() < 66000 {
        let before = run.logistics().unwrap();
        let stock = before.building(target).unwrap().stock[COIN];
        let held = ids.map(|id| before.ware(id).map(|v| v.location));
        assert!(run.step().is_empty());
        assert!(twin.step().is_empty());
        let l = run.logistics().unwrap();
        let tick = l.tick();
        for (i, id) in ids.into_iter().enumerate() {
            if let Some(v) = l.ware(id) {
                assert_eq!(
                    v.target,
                    if tick < 63196 {
                        FlagId::UNASSIGNED
                    } else {
                        target
                    }
                );
                if matches!(v.location, Location::Carried(_)) && held[i] != Some(v.location) {
                    legs[i] += 1;
                }
            } else if arrived[i].is_none() {
                assert!(matches!(held[i], Some(Location::Carried(_))));
                assert_eq!(l.building(target).unwrap().stock[COIN], stock + 1);
                arrived[i] = Some(tick);
            }
        }
        if matches!(tick, 63196 | 63216 | 64500 | 65500) {
            assert!(run.checkpoint() == twin.checkpoint());
            twin = resume_copy(&twin);
        }
    }
    assert!(run.checkpoint() == twin.checkpoint());
    println!("MISS202 {ids:?} pickups {legs:?}, received {arrived:?}");
    // Same two chains with the independent warehouse refills sharing
    // the roads. Receipt still requires the final carrier and stock credit.
    assert_eq!(arrived, [Some(63589), Some(65764)]);
    assert_eq!(legs, [5, 39]);
}

#[test]
fn full_intermediate_flag_waits_then_exchanges_and_rechecks_at_deposit() {
    let (mut w, rules) = flat();
    let mut run = coin_route(&mut w, &rules);
    let mid = run.network().flag_at(MID).unwrap();
    let id = wait_for_coin(
        &mut run,
        |l, v| matches!(v.location, Location::Carried(by) if l.workers[&by].goal == Some(mid)),
    );
    let mut net = Network::from_queries(run.network().queries());
    let mut l = run.logistics().unwrap().clone();
    let old = l.wares[&id].target;
    let home = l.depot.flag;
    let stop = Manage::Storage(home, StockItem::Ware(Iron), Policy::Stop);
    assert!(l.manage(0, stop));
    for _ in 0..8 {
        let load = l.reserve(Iron, FlagId::UNASSIGNED, true, l.tick);
        l.requests.pop_back();
        l.mark_unassigned(load);
        assert!(l.put(&net, mid, load));
    }
    let mut rng = crate::sim::GameplayRng::new(0);
    let mut step = |l: &mut Logistics, net: &mut Network| {
        let tick = l.tick + 1;
        l.advance(net, tick, (tick + 1) as u16, &mut rng);
        conserved(l, &[(Coin, 1), (Iron, 8)]);
    };
    for _ in 0..160 {
        step(&mut l, &mut net);
    }
    let Location::Carried(by) = l.wares[&id].location else {
        panic!()
    };
    assert_eq!(l.workers[&by].waiting, Some(Wait::FullFlag));
    assert_eq!(l.wares[&id].target, old);
    assert_eq!(l.building(old).unwrap().inbound[COIN], 1);
    let road = net.flag(mid).unwrap().exits[East as usize].unwrap();
    l.edit(&mut net, 0, Edit::RemoveRoad(road)).unwrap();
    assert!(l.full(mid));
    assert!(l.manage(0, stop));
    for _ in 0..1200 {
        step(&mut l, &mut net);
        if l.counts.exchanges == 1 {
            break;
        }
    }
    assert_eq!(l.counts.exchanges, 1);
    assert!(l.full(mid) && l.slots(mid).contains(&Some(id)));
    assert_eq!(l.building(old).unwrap().inbound[COIN], 0);
    assert_ne!(l.wares[&id].target, old);
    l.validate(&net, l.tick).unwrap();
    for _ in 0..2200 {
        step(&mut l, &mut net);
    }
    assert!(l.wares.is_empty());
    assert_eq!(l.depot.stock.wares[COIN], 1);
}

#[test]
fn redistribution_delivers_at_the_current_consumer_without_a_pickup() {
    let (mut w, rules) = flat();
    let mut run = single(&mut w, &rules, supplied(Mill), Mill);
    advance(&mut run, 8000);
    let mut l = run.logistics().unwrap().clone();
    let gate = l.building_at(SITE).unwrap().flag;
    let id = l.reserve(Grain, FlagId::UNASSIGNED, true, l.tick);
    l.requests.pop_back();
    l.mark_unassigned(id);
    assert!(l.put(run.network(), gate, id));
    let before = l.counts;
    l.redispatch(run.network());
    let b = l.building(gate).unwrap();
    assert_eq!(b.stock[Grain as usize], 1);
    assert_eq!(b.inbound[Grain as usize], 0);
    assert_eq!(l.counts.pickups, before.pickups);
    assert_eq!(l.counts.delivered, before.delivered + 1);
    assert!(l.unassigned.is_empty() && l.ware(id).is_none());
    assert_eq!(l.slots(gate), [None; 8]);
    l.validate(run.network(), l.tick).unwrap();
    conserved(&l, &[(Grain, 1)]);
}

#[test]
fn redistribution_scores_competing_consumers_and_local_storage() {
    let (mut w, rules) = flat();
    let mut s = supplied(Mill);
    s.inventory.workers[Job::Miller as usize] = 2;
    let mut run = single(&mut w, &rules, s, Mill);
    let home = run.logistics().unwrap().depot.flag;
    edit(&mut run, Edit::Begin(home, Kind::Land));
    for _ in 0..6 {
        edit(&mut run, Edit::Step(West));
    }
    edit(&mut run, Edit::Finish);
    let west = build(&mut run, Node { x: 10, y: 16 }, Mill);
    advance(&mut run, 10000);
    let net = run.network();
    let mut l = run.logistics().unwrap().clone();
    let east = l.building_at(SITE).unwrap().flag;
    // The lower-ID mill already expects five units. The other should
    // win even though the HQ itself can collect the sack.
    l.depot.stock.wares[Grain as usize] = 5;
    for _ in 0..5 {
        l.reserve_delivery(home, east, Grain);
    }
    let id = l.reserve(Grain, FlagId::UNASSIGNED, true, l.tick);
    l.requests.pop_back();
    l.mark_unassigned(id);
    assert!(l.put(net, home, id));
    for (east_on, west_on, expected) in [
        (true, true, west),
        (true, false, east),
        (false, false, home),
    ] {
        let mut candidate = l.clone();
        assert!(candidate.manage(0, Manage::Production(east, east_on)));
        assert!(candidate.manage(0, Manage::Production(west, west_on)));
        candidate.redispatch(net);
        assert_eq!(candidate.wares[&id].target, expected);
        assert_eq!(candidate.wares[&id].next.is_none(), expected == home);
        candidate.validate(net, candidate.tick).unwrap();
        conserved(&candidate, &[(Grain, 6)]);
    }
}

#[test]
fn loaded_coin_cut_keeps_custody_through_rebuild_detour_loss_and_isolation() {
    #[derive(Debug, Clone, Copy)]
    enum Case {
        Rebuild,
        Detour,
        NoRoad,
        Demolish,
        Isolated,
    }
    use Case::*;
    for case in [Rebuild, Detour, NoRoad, Demolish, Isolated] {
        let (mut w, r) = flat();
        let mut run = coin_route(&mut w, &r);
        let mid = run.network().flag_at(MID).unwrap();
        let home = run.logistics().unwrap().depot.flag;
        let id = wait_for_coin(&mut run, |l, v| {
            matches!(v.location,Location::Carried(by) if {
                let a=&l.workers[&by];
                a.goal==Some(mid) && a.motion.is_some() && a.node!=MID
            })
        });
        let Location::Carried(by) = run.logistics().unwrap().wares[&id].location else {
            unreachable!()
        };
        let stop = Command::Manage(Manage::Storage(
            home,
            StockItem::Worker(Job::Helper),
            Policy::Stop,
        ));
        cut(&mut run, GATE);
        assert_eq!(run.network().flag_at(GATE), Some(home));
        assert_eq!(run.network().flag_at(MID), Some(mid));
        let a = &run.logistics().unwrap().workers[&by];
        assert_eq!((a.duty, a.cargo), (Duty::Displaced, Some(id)));
        let stranded = a.node;
        let mut twin = resume_copy(&run);
        for sim in [&mut run, &mut twin] {
            match case {
                Rebuild => {
                    assert_eq!(link(sim, GATE, 3), mid);
                }
                Detour => {
                    edit(sim, Edit::Begin(home, Kind::Land));
                    for dir in [SouthEast, SouthEast, East, NorthEast, NorthEast] {
                        edit(sim, Edit::Step(dir));
                    }
                    assert!(sim
                        .network()
                        .route(home, mid, Mode::Walk)
                        .unwrap()
                        .route
                        .is_some());
                }
                Demolish => {
                    let entrance = sim.logistics().unwrap().building_at(SITE).unwrap().flag;
                    assert_eq!(
                        send(
                            sim,
                            Command::Demolish {
                                at: SITE,
                                entrance,
                                remove_flag: false
                            }
                        ),
                        Outcome::Campaign(Ok(()))
                    );
                }
                Isolated => {
                    assert_eq!(send(sim, stop.clone()), Outcome::Campaign(Ok(())));
                    advance(sim, 500);
                    let l = sim.logistics().unwrap();
                    assert_eq!(l.workers[&by].node, stranded);
                    assert_eq!(l.wares[&id].location, Location::Carried(by));
                    assert_eq!(l.workers[&by].waiting, Some(Wait::Disconnected));
                    assert_eq!(send(sim, stop.clone()), Outcome::Campaign(Ok(())));
                }
                NoRoad => {}
            }
        }
        assert_eq!(run.checkpoint(), twin.checkpoint());
        twin = resume_copy(&run);
        let mut deposited = false;
        for _ in 0..2400 {
            let previous = run.logistics().unwrap().workers.get(&by).map(|w| w.node);
            assert_eq!(run.step(), twin.step());
            let l = run.logistics().unwrap();
            conserved(l, &[(Coin, 1)]);
            if let Some(a) = l.workers.get(&by) {
                if let Some(p) = previous.filter(|&p| p != a.node) {
                    let m = a.motion.unwrap();
                    assert_eq!(m.from, p);
                    assert_eq!(run.world().neighbour(p, m.direction), a.node);
                }
            }
            if let Some(v) = l.ware(id) {
                if matches!(v.location, Location::Flag { .. }) {
                    deposited = true;
                }
                if !deposited {
                    assert_eq!(v.location, Location::Carried(by));
                }
            }
        }
        assert_eq!(run.checkpoint(), twin.checkpoint());
        let l = run.logistics().unwrap();
        assert!(deposited && l.ware(id).is_none(), "{case:?}");
        if matches!(case, Rebuild | Detour) {
            assert_eq!(l.production_stats().promotions, 1, "{case:?}");
        } else {
            assert_eq!(l.depot.stock.wares[COIN], 1, "{case:?}");
        }
    }
}

#[test]
fn returning_load_at_a_saturated_home_walks_to_a_free_connected_slot() {
    let (mut w, r) = flat();
    let (mut net, mut l) = Logistics::found(&mut w, &r, START, fixture(0, 8)).unwrap();
    let home = l.depot.flag;
    let to = match l.edit(&mut net, 0, Edit::Place(DEST)).unwrap() {
        Change::Placed(f) => f,
        _ => unreachable!(),
    };
    for _ in 0..8 {
        let id = l.reserve(Board, home, false, 0);
        l.requests.pop_back();
        l.depot.stock.wares[BOARD] -= 1;
        assert!(l.put(&net, home, id));
    }
    let full = l.slots(home);
    let load = l.reserve(Board, to, false, 0);
    l.requests.pop_back();
    let actor = l.new_worker(home, GATE, Job::Helper, West, Duty::Returning);
    actor.cargo = Some(load);
    let by = actor.id;
    l.wares.get_mut(&load).unwrap().location = Location::Carried(by);
    let mut run = Replay::prepared(net, l, 1234);
    advance(&mut run, 24);
    let l = run.logistics().unwrap();
    assert_eq!(l.workers[&by].waiting, Some(Wait::FullFlag));
    assert_eq!(l.wares[&load].location, Location::Carried(by));
    assert_eq!(link(&mut run, GATE, 4), to);
    let mut twin = resume_copy(&run);
    for _ in 0..200 {
        assert_eq!(run.step(), twin.step());
        let l = run.logistics().unwrap();
        assert_eq!(l.slots(home), full);
        assert_eq!(l.wares().count(), 9);
        if l.wares[&load].delivered.is_some() {
            break;
        }
        assert_eq!(l.wares[&load].location, Location::Carried(by));
    }
    assert_eq!(run.checkpoint(), twin.checkpoint());
    let l = run.logistics().unwrap();
    assert!(matches!(l.wares[&load].location,Location::Flag{flag,..} if flag==to));
    assert_eq!(l.workers[&by].node, DEST);
}
