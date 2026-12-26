//! Player route orders on the shared, stockless four-island map. No local
//! production or construction request at the destination is needed to trade.
use super::*;
use crate::logistics::campaign::{TradeOrder::*, TradeStatus};
use StockItem::{Ware as Goods, Worker as Person};

const AB: [Node; 2] = [PORTS[0], PORTS[1]];
const AC: [Node; 2] = [PORTS[0], PORTS[2]];
const BC: [Node; 2] = [PORTS[1], PORTS[2]];
const ORE: StockItem = Goods(Ore);

fn replay(n: Network<'_>, l: Logistics, c: Campaign) -> Replay<'_> {
    Replay::prepared(n, l, 326).with_test_campaign(c)
}

fn queue(run: &mut Replay, orders: &[TradeOrder]) {
    let tick = run.simulation().ticks() + 1;
    for (sequence, &order) in orders.iter().enumerate() {
        run.schedule(
            Stamp {
                tick,
                sequence: sequence as u32,
            },
            Command::Campaign(Order::Trade(order)),
        )
        .unwrap();
    }
}

fn accept(run: &mut Replay, orders: &[TradeOrder]) {
    queue(run, orders);
    let events = run.step();
    assert_eq!(events.len(), orders.len());
    for event in events {
        assert_eq!(event.outcome, Outcome::Campaign(Ok(())), "{event:?}");
    }
}

fn issue(run: &mut Replay, command: Command) {
    run.schedule(
        Stamp {
            tick: run.simulation().ticks() + 1,
            sequence: 0,
        },
        command,
    )
    .unwrap();
    let events = run.step();
    assert_eq!(
        events[0].outcome,
        Outcome::Campaign(Ok(())),
        "{:?}",
        events[0].command
    );
}

fn reject(run: &mut Replay, order: TradeOrder) {
    let before = run.campaign().unwrap().trade_routes().clone();
    let next = run.campaign().unwrap().next_trade_id();
    queue(run, &[order]);
    let events = run.step();
    assert!(
        matches!(events[0].outcome, Outcome::Campaign(Err(_))),
        "{order:?}"
    );
    let c = run.campaign().unwrap();
    assert_eq!(c.trade_routes(), &before);
    assert_eq!(c.next_trade_id(), next);
}

fn stock(run: &Replay, port: FlagId, item: StockItem) -> u16 {
    let stored = &run.logistics().unwrap().store(port).stock;
    match item {
        Goods(m) => stored.wares[m as usize],
        Person(j) => stored.workers[j as usize],
    }
}

fn aboard(c: &Campaign, ship: usize, item: StockItem) -> usize {
    c.manifest(ship)
        .iter()
        .filter(|&&kind| kind == item)
        .count()
}

fn until(run: &mut Replay, ticks: usize, condition: impl Fn(&Replay) -> bool) {
    for _ in 0..ticks {
        assert!(run.step().is_empty());
        if condition(run) {
            return;
        }
    }
    let c = run.campaign().unwrap();
    panic!(
        "condition not met at tick {}, ship 0 {:?}, cargo {:?}",
        run.simulation().ticks(),
        c.trade_status(0),
        c.manifest(0)
    );
}

fn departed(run: &Replay, item: StockItem) -> bool {
    let c = run.campaign().unwrap();
    c.ships()[0].sailing() && c.manifest(0).contains(&item)
}

fn compare_continuation(run: &mut Replay, ticks: usize) {
    let mut restored = resume(run);
    for _ in 0..ticks {
        assert_eq!(run.step(), restored.step());
    }
    assert!(run.checkpoint() == restored.checkpoint());
}

#[test]
fn validate_assigned_ship_coordinates_before_consulting_the_chart() {
    islands(|n, mut l, mut c, _| {
        let fleet = &mut c.maritime;
        fleet.trade_order(&n, &mut l, Create(AB)).unwrap();
        fleet.trade_order(&n, &mut l, Assign(0, Some(1))).unwrap();
        assert!(fleet.valid(&n, &l));
        fleet.vessels[0].trip.at = Node { x: 0, y: -1 };
        assert!(!fleet.valid(&n, &l));
    });
}

#[test]
fn rejected_storage_command_does_not_dispatch_a_ship_early() {
    islands(|n, mut l, mut c, [a, ..]| {
        let fleet = &mut c.maritime;
        for order in [Create(AB), Set(1, 0, ORE, Some(1)), Assign(0, Some(1))] {
            fleet.trade_order(&n, &mut l, order).unwrap();
        }
        fleet.advance_freight(&n, &mut l, 0, &[]);
        // Stock becomes available between harbor pulses. A stale order
        // for a missing store must not advance the next pickup.
        l.store_mut(a).stock.wares[Ore as usize] = 1;
        let mut run = replay(n, l, c);
        let mut control = resume(&run);
        run.schedule(
            Stamp {
                tick: 1,
                sequence: 0,
            },
            Command::Manage(Manage::Storage(FlagId::UNASSIGNED, ORE, Policy::Stop)),
        )
        .unwrap();
        assert!(matches!(run.step()[0].outcome, Outcome::Campaign(Err(_))));
        control.step();
        assert_eq!(
            run.campaign().unwrap().trade_status(0),
            control.campaign().unwrap().trade_status(0)
        );
        assert!(run.checkpoint() == control.checkpoint());
    });
}

#[test]
fn route_validation_and_ids_survive_deletion_and_pending_commands() {
    islands(|mut n, mut l, mut c, _| {
        assert_eq!(SHIP_CAPACITY, 40);
        let unbuilt = Node { x: 79, y: 9 };
        assert!(c.can_trade(&n, AB));
        assert!(!c.can_trade(&n, [PORTS[0]; 2]));
        assert!(!c.can_trade(&n, [PORTS[0], PORTS[3]]));
        // Even a marked and claimed site is ineligible until complete.
        c.maritime.colonies.insert(unbuilt);
        c.borders(&mut n, &mut l);
        l.found_site(&mut n, 0, unbuilt, BuildingKind::Harbor)
            .unwrap();
        c.maritime.launch(Node { x: 41, y: 38 });
        let mut run = replay(n, l, c);
        for ports in [[PORTS[0]; 2], [PORTS[0], PORTS[3]], [PORTS[0], unbuilt]] {
            reject(&mut run, Create(ports));
        }
        assert_eq!(run.campaign().unwrap().next_trade_id(), 1);
        accept(&mut run, &[Create(AB), Create(AC)]);
        let c = run.campaign().unwrap();
        assert!(c.can_assign(run.network(), 0, 1));
        assert!(!c.can_assign(run.network(), 1, 1));
        assert!(!c.can_assign(run.network(), 2, 1));
        assert!(!c.can_assign(run.network(), 0, 3));
        for order in [
            Assign(1, Some(1)),
            Assign(2, Some(1)),
            Assign(0, Some(3)),
            Ports(1, [PORTS[0], PORTS[3]]),
            Set(1, 2, ORE, Some(1)),
            Set(1, 0, ORE, Some(41)),
            Delete(3),
        ] {
            reject(&mut run, order);
        }
        accept(&mut run, &[Assign(0, Some(2)), Delete(2)]);
        let c = run.campaign().unwrap();
        assert_eq!(c.assigned_route(0), None);
        assert_eq!(c.next_trade_id(), 3);
        // Keep the commands in the save as well as the new ID high-water mark.
        queue(&mut run, &[Create(BC), Assign(0, Some(3)), Pause(3, true)]);
        compare_continuation(&mut run, 120);
        let c = run.campaign().unwrap();
        assert_eq!(c.trade_routes()[&3].ports().collect::<Vec<_>>(), BC);
        assert_eq!(c.trade_status(0), TradeStatus::Paused);
        assert_eq!(c.assigned_route(0), Some(3));
        assert_eq!(c.next_trade_id(), 4);
    });
}

#[test]
fn directions_distinguish_excluded_unlimited_and_finite_cargo() {
    islands(|n, l, c, _| {
        let mut run = replay(n, l, c);
        let builder = Person(Job::Builder);
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, builder, Some(2)),
                AllGoods(1, 0, true),
            ],
        );
        let [out, back] = [0, 1].map(|i| {
            run.campaign().unwrap().trade_routes()[&1]
                .legacy_leg(i)
                .unwrap()
        });
        assert!(!out.wait && !back.wait);
        assert_eq!(out.capacity(), 40);
        assert_eq!(back.capacity(), 0);
        for m in Material::ALL {
            assert_eq!(out.limit(Goods(m)), Some(0));
            assert_eq!(back.limit(Goods(m)), None);
        }
        for j in Job::ALL {
            assert_eq!(out.limit(Person(j)), (j == Job::Builder).then_some(2));
        }
        accept(
            &mut run,
            &[
                AllGoods(1, 0, false),
                Set(1, 0, ORE, Some(38)),
                Wait(1, 1, true),
            ],
        );
        let [out, back] = [0, 1].map(|i| {
            run.campaign().unwrap().trade_routes()[&1]
                .legacy_leg(i)
                .unwrap()
        });
        assert_eq!(out.limit(builder), Some(2));
        assert_eq!(out.limit(Goods(Coal)), None);
        assert!(!out.wait && back.wait);
        assert!(out.fits(ORE, Some(38)));
        assert!(!out.fits(ORE, Some(39)));
        assert!(!out.fits(Goods(Coal), Some(1)));
        assert!(!out.fits(Goods(Coal), Some(0)));
        reject(&mut run, Set(1, 0, ORE, Some(39)));
        accept(&mut run, &[Set(1, 0, ORE, None)]);
        assert_eq!(
            run.campaign().unwrap().trade_routes()[&1]
                .legacy_leg(0)
                .unwrap()
                .capacity(),
            2
        );
    });
}

#[test]
fn forty_shared_places_and_independent_return_goods_without_local_demand() {
    islands(|n, mut l, c, [a, b, _, _]| {
        let s = &mut l.store_mut(a).stock;
        s.wares[Board as usize] = 20;
        s.wares[Stone as usize] = 15;
        s.workers[HELPER] = 5;
        let s = &mut l.store_mut(b).stock;
        s.wares[Coal as usize] = 20;
        s.wares[Ore as usize] = 20;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        let helpers = Person(Job::Helper);
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, Goods(Board), Some(20)),
                Set(1, 0, Goods(Stone), Some(15)),
                Set(1, 0, helpers, Some(5)),
                Wait(1, 0, true),
                Set(1, 1, Goods(Coal), Some(20)),
                Set(1, 1, ORE, Some(20)),
                Wait(1, 1, true),
                Assign(0, Some(1)),
            ],
        );
        until(&mut run, 800, |r| departed(r, Goods(Board)));
        let c = run.campaign().unwrap();
        assert_eq!(c.manifest(0).len(), 40);
        assert_eq!(aboard(c, 0, Goods(Board)), 20);
        assert_eq!(aboard(c, 0, Goods(Stone)), 15);
        assert_eq!(aboard(c, 0, helpers), 5);
        assert_eq!(stock(&run, b, Goods(Board)), 0);
        assert_eq!(stock(&run, a, Goods(Board)), 0);
        check_inventory(&run, &initial);
        // Restore during movement. Consecutive changes of position on open
        // water must be a complete Gold sailing step apart.
        let mut twin = resume(&run);
        let mut previous = c.ships()[0].position();
        let mut last = None;
        let mut edges = 0;
        for tick in 1..=1400 {
            assert_eq!(run.step(), twin.step());
            let c = run.campaign().unwrap();
            let at = c.ships()[0].position();
            if at != previous {
                if let Some(t) = last {
                    assert_eq!(tick - t, 16);
                }
                last = Some(tick);
                edges += 1;
                previous = at;
            }
            if stock(&run, b, Goods(Board)) != 0 {
                break;
            }
        }
        assert!(edges > 10);
        assert!(run.checkpoint() == twin.checkpoint());
        assert_eq!(stock(&run, b, Goods(Board)), 20);
        assert_eq!(stock(&run, b, Goods(Stone)), 15);
        assert!(stock(&run, b, helpers) >= 5);
        // Discharge is atomic. Save at the first receiving tick.
        compare_continuation(&mut run, 20);
        until(&mut run, 400, |r| departed(r, ORE));
        let c = run.campaign().unwrap();
        assert_eq!(aboard(c, 0, ORE), 20);
        assert_eq!(aboard(c, 0, Goods(Coal)), 20);
        compare_continuation(&mut run, 950);
        assert_eq!(stock(&run, a, Goods(Coal)), 20);
        assert_eq!(stock(&run, a, ORE), 20);
        check_inventory(&run, &initial);
    });
}

#[test]
fn take_available_needs_neither_a_full_hold_nor_demand_or_an_empty_loop() {
    islands(|n, mut l, c, [a, b, _, _]| {
        l.store_mut(a).stock.wares[Ore as usize] = 5;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[Create(AB), Set(1, 0, ORE, Some(0)), Assign(0, Some(1))],
        );
        until(&mut run, 500, |r| departed(r, ORE));
        let c = run.campaign().unwrap();
        assert_eq!(c.trade_status(0), TradeStatus::Sailing);
        assert_eq!(c.manifest(0), [ORE; 5]);
        until(&mut run, 900, |r| stock(r, b, ORE) == 5);
        // Allow one repositioning journey after discharge.
        compare_continuation(&mut run, 1000);
        let idle = run.campaign().unwrap().ships()[0].position();
        for _ in 0..1200 {
            run.step();
            let c = run.campaign().unwrap();
            assert_eq!(c.assigned_route(0), Some(1));
            assert_eq!(c.trade_status(0), TradeStatus::Waiting);
            assert_eq!(c.ships()[0].position(), idle);
            assert!(c.manifest(0).is_empty());
        }
        check_inventory(&run, &initial);
    });
}

#[test]
fn finite_limits_leave_space_for_unrestricted_stones() {
    islands(|n, mut l, c, [a, b, _, _]| {
        l.store_mut(a).stock.wares[Board as usize] = 30;
        l.store_mut(a).stock.wares[Stone as usize] = 55;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, Goods(Board), Some(15)),
                Set(1, 0, Goods(Stone), Some(0)),
                Wait(1, 0, true),
                Assign(0, Some(1)),
            ],
        );
        until(&mut run, 500, |r| departed(r, Goods(Stone)));
        let c = run.campaign().unwrap();
        assert_eq!(aboard(c, 0, Goods(Board)), 15);
        assert_eq!(aboard(c, 0, Goods(Stone)), 25);
        until(&mut run, 1000, |r| stock(r, b, Goods(Board)) == 15);
        assert_eq!(stock(&run, b, Goods(Stone)), 25);
        until(&mut run, 1200, |r| departed(r, Goods(Board)));
        let c = run.campaign().unwrap();
        assert_eq!(aboard(c, 0, Goods(Board)), 15);
        assert_eq!(aboard(c, 0, Goods(Stone)), 25);
        check_inventory(&run, &initial);
    });
}

#[test]
fn all_goods_obeys_transport_priority_and_leaves_people_and_refused_cargo() {
    islands(|n, mut l, c, [a, b, _, _]| {
        let s = &mut l.store_mut(a).stock;
        s.wares[Board as usize] = 20;
        s.wares[Ore as usize] = 30;
        s.wares[Fish as usize] = 30;
        s.workers[Job::Builder as usize] = 3;
        s.workers[Job::General as usize] = 1;
        s.workers[HELPER] = 3;
        let rank = l
            .transport_order()
            .iter()
            .position(|&g| g == Ore.group())
            .unwrap();
        assert!(l.manage(0, Manage::Transport(rank as u8, 0)));
        policy(&mut l, b, Goods(Fish), Policy::Stop);
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[Create(AB), AllGoods(1, 0, true), Assign(0, Some(1))],
        );
        until(&mut run, 500, |r| departed(r, ORE));
        let c = run.campaign().unwrap();
        assert_eq!(aboard(c, 0, ORE), 30);
        assert_eq!(aboard(c, 0, Goods(Board)), 10);
        assert_eq!(c.manifest(0).len(), 40);
        compare_continuation(&mut run, 2200);
        assert_eq!(stock(&run, b, ORE), 30);
        assert_eq!(stock(&run, b, Goods(Board)), 20);
        assert_eq!(stock(&run, a, Goods(Fish)), 30);
        assert_eq!(stock(&run, a, Person(Job::Builder)), 3);
        assert_eq!(stock(&run, a, Person(Job::General)), 1);
        issue(
            &mut run,
            Command::Manage(Manage::Storage(b, Goods(Fish), Policy::Stop)),
        );
        until(&mut run, 1800, |r| stock(r, b, Goods(Fish)) == 30);
        check_inventory(&run, &initial);
    });
}

#[test]
fn waiting_vessel_uses_only_its_own_cargo_and_can_depart_on_a_policy_change() {
    islands(|n, mut l, mut c, [a, b, d, _]| {
        c.maritime.launch(Node { x: 14, y: 6 });
        l.store_mut(a).stock.wares[Ore as usize] = 5;
        l.store_mut(a).stock.wares[Coal as usize] = 11;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, ORE, Some(0)),
                Wait(1, 0, true),
                Create(AC),
                Set(2, 0, Goods(Coal), Some(11)),
                Wait(2, 0, true),
                Assign(0, Some(1)),
                Assign(1, Some(2)),
            ],
        );
        until(&mut run, 600, |r| {
            let c = r.campaign().unwrap();
            c.trade_status(0) == TradeStatus::Loading && aboard(c, 0, ORE) == 5
        });
        let at = run.campaign().unwrap().ships()[0].position();
        compare_continuation(&mut run, 1350);
        let c = run.campaign().unwrap();
        assert_eq!(c.trade_status(0), TradeStatus::Loading);
        assert_eq!(c.ships()[0].position(), at);
        assert_eq!(c.manifest(0), [ORE; 5]);
        assert_eq!(stock(&run, a, ORE), 0);
        assert_eq!(stock(&run, b, ORE), 0);
        assert_eq!(stock(&run, d, Goods(Coal)), 11);
        check_inventory(&run, &initial);
        accept(&mut run, &[Wait(1, 0, false)]);
        until(&mut run, 200, |r| departed(r, ORE));
        assert_eq!(run.campaign().unwrap().manifest(0), [ORE; 5]);
        compare_continuation(&mut run, 850);
        assert_eq!(stock(&run, b, ORE), 5);
        check_inventory(&run, &initial);
    });
}

#[test]
fn deleting_a_partially_loaded_route_returns_goods_and_workers_once() {
    islands(|n, mut l, c, [a, b, _, _]| {
        l.store_mut(a).stock.wares[Board as usize] = 4;
        l.store_mut(a).stock.workers[Job::Minter as usize] = 1;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        let minter = Person(Job::Minter);
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, Goods(Board), Some(10)),
                Set(1, 0, minter, Some(1)),
                Wait(1, 0, true),
                Assign(0, Some(1)),
            ],
        );
        until(&mut run, 500, |r| {
            r.campaign().unwrap().manifest(0).len() == 5
        });
        let c = run.campaign().unwrap();
        assert_eq!(c.trade_status(0), TradeStatus::Loading);
        assert_eq!(stock(&run, a, minter), 0);
        check_inventory(&run, &initial);
        accept(&mut run, &[Delete(1)]);
        compare_continuation(&mut run, 600);
        assert_eq!(run.campaign().unwrap().assigned_route(0), None);
        assert!(run.campaign().unwrap().manifest(0).is_empty());
        assert_eq!(stock(&run, a, Goods(Board)), 4);
        assert_eq!(stock(&run, a, minter), 1);
        assert_eq!(stock(&run, b, Goods(Board)), 0);
        check_inventory(&run, &initial);
    });
}

#[test]
fn lowering_a_limit_and_swapping_passengers_replans_only_at_the_loading_dock() {
    islands(|n, mut l, c, [a, b, _, _]| {
        let miner = Person(Job::Miner);
        let builder = Person(Job::Builder);
        l.store_mut(a).stock.wares[Ore as usize] = 5;
        l.store_mut(a).stock.workers[Job::Miner as usize] = 1;
        l.store_mut(a).stock.workers[Job::Builder as usize] = 1;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, ORE, Some(10)),
                Set(1, 0, miner, Some(1)),
                Wait(1, 0, true),
                Assign(0, Some(1)),
            ],
        );
        until(&mut run, 500, |r| {
            let c = r.campaign().unwrap();
            c.trade_status(0) == TradeStatus::Loading && aboard(c, 0, miner) == 1
        });
        assert_eq!(stock(&run, a, ORE), 0);
        assert_eq!(stock(&run, a, miner), 0);
        queue(
            &mut run,
            &[
                Set(1, 0, miner, None),
                Set(1, 0, builder, Some(1)),
                Set(1, 0, ORE, Some(2)),
            ],
        );
        compare_continuation(&mut run, 100);
        let c = run.campaign().unwrap();
        assert_eq!(c.trade_status(0), TradeStatus::Sailing);
        assert_eq!(c.manifest(0).len(), 3);
        assert_eq!(aboard(c, 0, builder), 1);
        assert_eq!(aboard(c, 0, ORE), 2);
        assert_eq!(stock(&run, a, ORE), 3);
        assert_eq!(stock(&run, a, miner), 1);
        until(&mut run, 1000, |r| stock(r, b, builder) == 1);
        assert_eq!(stock(&run, b, ORE), 2);
        assert_eq!(stock(&run, b, miner), 0);
        check_inventory(&run, &initial);
    });
}

#[test]
fn loss_of_the_loading_dock_cannot_destroy_goods_and_people_already_on_deck() {
    islands(|n, mut l, c, [a, b, d, _]| {
        let miner = Person(Job::Miner);
        l.store_mut(a).stock.wares[Ore as usize] = 6;
        l.store_mut(a).stock.workers[Job::Miner as usize] = 2;
        for item in [ORE, miner] {
            policy(&mut l, d, item, Policy::Stop);
        }
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, ORE, Some(10)),
                Set(1, 0, miner, Some(2)),
                Wait(1, 0, true),
                Assign(0, Some(1)),
            ],
        );
        until(&mut run, 500, |r| {
            r.campaign().unwrap().manifest(0).len() == 8
        });
        let c = run.campaign().unwrap();
        assert_eq!(c.trade_status(0), TradeStatus::Loading);
        let aboard_before = c.manifest(0);
        issue(
            &mut run,
            Command::Demolish {
                at: PORTS[0],
                entrance: a,
                remove_flag: false,
            },
        );
        let c = run.campaign().unwrap();
        assert_eq!(c.trade_status(0), TradeStatus::Interrupted);
        assert_eq!(c.manifest(0), aboard_before);
        assert_eq!(stock(&run, b, ORE), 0);
        compare_continuation(&mut run, 1200);
        assert!(run.campaign().unwrap().manifest(0).is_empty());
        assert_eq!(stock(&run, b, ORE), 6);
        assert_eq!(stock(&run, b, miner), 2);
        assert_eq!(run.logistics().unwrap().lost[Ore as usize], 0);
        check_inventory(&run, &initial);
    });
}

#[test]
fn a_route_overrides_automatic_exports_on_its_own_sea_only() {
    islands(|mut n, mut l, mut c, [a, b, d, e]| {
        c.maritime.colonies.insert(SOUTH);
        c.borders(&mut n, &mut l);
        let south = depot(&mut n, &mut l, SOUTH);
        c.maritime.launch(Node { x: 14, y: 6 });
        c.maritime.launch(Node { x: 41, y: 38 });
        for (port, m) in [(a, Fish), (e, Sword)] {
            policy(&mut l, port, Goods(m), Policy::Export);
            l.store_mut(port).stock.wares[m as usize] = 1;
        }
        policy(&mut l, d, Goods(Fish), Policy::Stop);
        l.store_mut(a).stock.wares[Ore as usize] = 1;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[Create(AC), Set(1, 0, ORE, Some(0)), Assign(0, Some(1))],
        );
        compare_continuation(&mut run, 1400);
        assert_eq!(stock(&run, d, ORE), 1);
        assert_eq!(stock(&run, south, Goods(Sword)), 1);
        accept(&mut run, &[Pause(1, true)]);
        compare_continuation(&mut run, 1200);
        let c = run.campaign().unwrap();
        assert_eq!(c.assigned_route(0), Some(1));
        assert_eq!(c.trade_status(0), TradeStatus::Paused);
        assert_eq!(c.trade_status(1), TradeStatus::Free);
        assert_eq!(stock(&run, a, Goods(Fish)), 1);
        assert_eq!(stock(&run, b, Goods(Fish)), 0);
        accept(&mut run, &[Delete(1)]);
        until(&mut run, 1800, |r| stock(r, b, Goods(Fish)) == 1);
        check_inventory(&run, &initial);
    });
}

#[test]
fn two_ships_share_one_route_without_collecting_a_unit_twice() {
    islands(|n, mut l, mut c, [a, b, _, _]| {
        c.maritime.launch(Node { x: 14, y: 6 });
        l.store_mut(a).stock.wares[Ore as usize] = 55;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, ORE, Some(0)),
                Assign(0, Some(1)),
                Assign(1, Some(1)),
            ],
        );
        until(&mut run, 400, |r| {
            let c = r.campaign().unwrap();
            (0..2).all(|i| c.ships()[i].sailing() && !c.manifest(i).is_empty())
        });
        let c = run.campaign().unwrap();
        let mut sizes = [c.manifest(0).len(), c.manifest(1).len()];
        sizes.sort_unstable();
        assert_eq!(sizes, [15, 40]);
        assert_eq!(stock(&run, a, ORE), 0);
        check_inventory(&run, &initial);
        compare_continuation(&mut run, 1400);
        assert_eq!(stock(&run, b, ORE), 55);
        check_inventory(&run, &initial);
    });
}

#[test]
fn same_goods_both_directions_exchange_only_original_stocks_even_after_reload() {
    islands(|n, mut l, c, [a, b, _, _]| {
        l.store_mut(a).stock.wares[Ore as usize] = 7;
        l.store_mut(b).stock.wares[Ore as usize] = 3;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, ORE, Some(0)),
                Set(1, 1, ORE, Some(0)),
                Assign(0, Some(1)),
            ],
        );
        until(&mut run, 800, |r| departed(r, ORE));
        assert_eq!(run.campaign().unwrap().manifest(0), [ORE; 7]);
        until(&mut run, 1000, |r| {
            departed(r, ORE) && stock(r, b, ORE) == 7
        });
        assert_eq!(run.campaign().unwrap().manifest(0), [ORE; 3]);
        compare_continuation(&mut run, 1200);
        let mut copy = resume(&run);
        for _ in 0..1800 {
            assert_eq!(run.step(), copy.step());
            assert_eq!(stock(&run, a, ORE), 3);
            assert_eq!(stock(&run, b, ORE), 7);
            assert!(run.campaign().unwrap().manifest(0).is_empty());
        }
        check_inventory(&run, &initial);
        assert!(run.checkpoint() == copy.checkpoint());
    });
}

#[test]
fn onward_trade_reaches_a_new_island_but_cannot_cycle_to_the_origin() {
    islands(|n, mut l, mut c, [a, b, d, _]| {
        c.maritime.launch(Node { x: 41, y: 6 });
        c.maritime.launch(Node { x: 69, y: 6 });
        l.store_mut(a).stock.wares[Ore as usize] = 9;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[
                Create(AB),
                Create(BC),
                Create([PORTS[2], PORTS[0]]),
                Set(1, 0, ORE, Some(0)),
                Set(2, 0, ORE, Some(0)),
                Set(3, 0, ORE, Some(0)),
                Assign(0, Some(1)),
                Assign(1, Some(2)),
                Assign(2, Some(3)),
            ],
        );
        until(&mut run, 1800, |r| {
            aboard(r.campaign().unwrap(), 1, ORE) == 9
        });
        compare_continuation(&mut run, 1300);
        let mut twin = resume(&run);
        for _ in 0..2000 {
            assert_eq!(run.step(), twin.step());
            assert_eq!(stock(&run, a, ORE), 0);
            assert_eq!(stock(&run, b, ORE), 0);
            assert_eq!(stock(&run, d, ORE), 9);
        }
        assert!(run.checkpoint() == twin.checkpoint());
        check_inventory(&run, &initial);
    });
}

#[test]
fn editing_and_pausing_at_sea_preserve_the_old_destination_until_unloaded() {
    islands(|n, mut l, c, [a, b, d, _]| {
        l.store_mut(a).stock.wares[Ore as usize] = 14;
        l.store_mut(a).stock.wares[Coal as usize] = 3;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[Create(AB), Set(1, 0, ORE, Some(7)), Assign(0, Some(1))],
        );
        until(&mut run, 800, |r| departed(r, ORE));
        let manifest = run.campaign().unwrap().manifest(0);
        assert_eq!(manifest, [ORE; 7]);
        let before = run.campaign().unwrap().ships()[0].position();
        accept(
            &mut run,
            &[
                Ports(1, AC),
                Set(1, 0, ORE, None),
                Set(1, 0, Goods(Coal), Some(0)),
                Pause(1, true),
            ],
        );
        let c = run.campaign().unwrap();
        assert_eq!(c.trade_routes()[&1].ports().collect::<Vec<_>>(), AC);
        assert_eq!(c.manifest(0), manifest);
        assert_eq!(c.ship_port(0), Some(b));
        assert!(territory::distance(run.world(), before, c.ships()[0].position()) <= 1);
        compare_continuation(&mut run, 1450);
        let c = run.campaign().unwrap();
        assert_eq!(c.trade_status(0), TradeStatus::Paused);
        assert_eq!(stock(&run, b, ORE), 7);
        assert_eq!(stock(&run, a, ORE), 7);
        assert_eq!(stock(&run, a, Goods(Coal)), 3);
        assert_eq!(stock(&run, d, ORE), 0);
        accept(&mut run, &[Pause(1, false)]);
        until(&mut run, 2150, |r| stock(r, d, Goods(Coal)) == 3);
        check_inventory(&run, &initial);
    });
}

#[test]
fn reassignment_and_deletion_at_sea_do_not_relabel_or_abandon_cargo() {
    islands(|n, mut l, c, [a, b, d, _]| {
        l.store_mut(a).stock.wares[Ore as usize] = 8;
        l.store_mut(b).stock.workers[Job::General as usize] = 1;
        l.store_mut(b).stock.workers[Job::Private as usize] = 2;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        let officer = Person(Job::General);
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, ORE, Some(4)),
                Create(BC),
                Set(2, 0, officer, Some(0)),
                Assign(0, Some(1)),
            ],
        );
        until(&mut run, 650, |r| departed(r, ORE));
        accept(&mut run, &[Assign(0, Some(2))]);
        let c = run.campaign().unwrap();
        assert_eq!(c.assigned_route(0), Some(2));
        assert_eq!(c.manifest(0), [ORE; 4]);
        compare_continuation(&mut run, 100);
        until(&mut run, 1100, |r| departed(r, officer));
        assert_eq!(stock(&run, b, ORE), 4);
        assert_eq!(stock(&run, a, ORE), 4);
        assert_eq!(stock(&run, b, Person(Job::Private)), 2);
        accept(&mut run, &[Delete(2)]);
        let c = run.campaign().unwrap();
        assert_eq!(c.assigned_route(0), None);
        assert_eq!(c.manifest(0), [officer]);
        assert_eq!(c.ship_port(0), Some(d));
        compare_continuation(&mut run, 1300);
        assert_eq!(stock(&run, d, officer), 1);
        assert_eq!(stock(&run, b, officer), 0);
        assert_eq!(stock(&run, a, ORE), 4);
        check_inventory(&run, &initial);
    });
}

#[test]
fn losing_a_receiver_keeps_passengers_aboard_until_a_friendly_port_accepts_them() {
    islands(|n, mut l, c, [a, b, d, e]| {
        let miner = Person(Job::Miner);
        l.store_mut(a).stock.workers[Job::Miner as usize] = 2;
        policy(&mut l, d, miner, Policy::Stop);
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[Create(AB), Set(1, 0, miner, Some(0)), Assign(0, Some(1))],
        );
        until(&mut run, 650, |r| departed(r, miner));
        issue(
            &mut run,
            Command::Manage(Manage::Storage(a, miner, Policy::Stop)),
        );
        issue(
            &mut run,
            Command::Demolish {
                at: PORTS[1],
                entrance: b,
                remove_flag: false,
            },
        );
        compare_continuation(&mut run, 1250);
        let c = run.campaign().unwrap();
        assert_eq!(c.manifest(0), [miner; 2]);
        assert_eq!(c.trade_status(0), TradeStatus::Interrupted);
        assert_eq!(c.assigned_route(0), Some(1));
        assert_eq!(stock(&run, e, miner), 0);
        assert_eq!(stock(&run, d, miner), 0);
        check_inventory(&run, &initial);
        issue(
            &mut run,
            Command::Manage(Manage::Storage(d, miner, Policy::Stop)),
        );
        until(&mut run, 1600, |r| stock(r, d, miner) == 2);
        assert!(run.campaign().unwrap().manifest(0).is_empty());
        accept(&mut run, &[Ports(1, AC)]);
        compare_continuation(&mut run, 1000);
        assert_ne!(
            run.campaign().unwrap().trade_status(0),
            TradeStatus::Interrupted
        );
        assert_eq!(stock(&run, d, miner), 2);
        check_inventory(&run, &initial);
    });
}

#[test]
fn an_expedition_waits_for_explicit_release_even_with_a_paused_route() {
    islands(|n, mut l, c, [a, b, _, _]| {
        for m in [Board, Stone] {
            l.store_mut(a).stock.wares[m as usize] = required(m);
        }
        l.store_mut(a).stock.workers[Job::Builder as usize] = 1;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(&mut run, &[Create(AB), Assign(0, Some(1))]);
        issue(&mut run, Command::Campaign(Order::Expedition(PORTS[0])));
        accept(
            &mut run,
            &[
                AllGoods(1, 0, true),
                Set(1, 0, Person(Job::Builder), Some(1)),
            ],
        );
        compare_continuation(&mut run, 500);
        accept(&mut run, &[Pause(1, true)]);
        compare_continuation(&mut run, 500);
        let c = run.campaign().unwrap();
        assert_eq!(c.preparation(a), Some(([4, 6], true)));
        assert_eq!(c.trade_status(0), TradeStatus::Paused);
        assert!(!c.ships()[0].expedition);
        assert!(c.manifest(0).is_empty());
        assert_eq!(stock(&run, b, Goods(Board)), 0);
        accept(&mut run, &[Assign(0, None)]);
        until(&mut run, 800, |r| {
            r.campaign().unwrap().ships()[0].expedition
        });
        let c = run.campaign().unwrap();
        assert!(!c.can_assign(run.network(), 0, 1));
        assert_eq!(c.trade_status(0), TradeStatus::Expedition);
        assert_eq!(c.manifest(0).len(), 11);
        assert_eq!(aboard(c, 0, Goods(Board)), 4);
        assert_eq!(aboard(c, 0, Goods(Stone)), 6);
        assert_eq!(aboard(c, 0, Person(Job::Builder)), 1);
        reject(&mut run, Assign(0, Some(1)));
        compare_continuation(&mut run, 400);
        check_inventory(&run, &initial);
    });
}

#[test]
fn road_carrier_interruption_recovers_without_duplicating_harbor_stock() {
    islands(|mut n, mut l, c, [a, b, _, _]| {
        l.depot.stock.workers[HELPER] = 15;
        l.depot.stock.wares[Ore as usize] = 14;
        l.depot.stock.workers[Job::Carpenter as usize] = 1;
        let link = road(&mut n, &mut l, a, 5);
        let home = n.flag(l.depot.flag).unwrap().position;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        let carpenter = Person(Job::Carpenter);
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, ORE, Some(7)),
                Set(1, 0, carpenter, Some(1)),
                Wait(1, 0, true),
                Assign(0, Some(1)),
            ],
        );
        until(&mut run, 1200, |r| {
            let l = r.logistics().unwrap();
            l.wares.values().any(|v| {
                v.source == l.depot.flag
                    && v.target == a
                    && v.material == Ore
                    && matches!(v.location, Location::Carried(_))
            })
        });
        assert_eq!(stock(&run, b, ORE), 0);
        interrupt(&mut run, link, home, 650);
        let mut twin = resume(&run);
        let mut received = false;
        let mut loaded = false;
        for offset in 1..=8000 {
            let events = run.step();
            assert_eq!(events, twin.step());
            for event in events {
                assert!(matches!(event.outcome, Outcome::Build(Ok(_))), "{event:?}");
            }
            if offset < 650 {
                assert_eq!(stock(&run, b, ORE), 0);
            }
            if offset % 61 == 0 {
                check_inventory(&run, &initial);
            }
            let c = run.campaign().unwrap();
            if offset == 2 || (!loaded && c.trade_status(0) == TradeStatus::Loading) {
                loaded |= c.trade_status(0) == TradeStatus::Loading;
                assert!(run.checkpoint() == twin.checkpoint());
                twin = resume(&run);
            }
            if stock(&run, b, ORE) == 7 {
                received = true;
                break;
            }
        }
        assert!(loaded && received);
        assert!(run.checkpoint() == twin.checkpoint());
        assert_eq!(stock(&run, b, carpenter), 1);
        assert_eq!(run.logistics().unwrap().lost[Ore as usize], 0);
        check_inventory(&run, &initial);
    });
}

#[test]
fn an_empty_return_brings_the_ship_back_for_a_second_load() {
    islands(|n, mut l, c, [a, b, _, _]| {
        l.store_mut(a).stock.wares[Ore as usize] = 45;
        let mut run = replay(n, l, c);
        let initial = run.overview();
        accept(
            &mut run,
            &[Create(AB), Set(1, 0, ORE, Some(0)), Assign(0, Some(1))],
        );
        until(&mut run, 650, |r| departed(r, ORE));
        assert_eq!(run.campaign().unwrap().manifest(0), [ORE; 40]);
        until(&mut run, 1150, |r| {
            let c = r.campaign().unwrap();
            stock(r, b, ORE) == 40 && c.ships()[0].sailing() && c.manifest(0).is_empty()
        });
        assert_eq!(stock(&run, a, ORE), 5);
        compare_continuation(&mut run, 100);
        until(&mut run, 900, |r| departed(r, ORE));
        assert_eq!(run.campaign().unwrap().manifest(0), [ORE; 5]);
        until(&mut run, 1000, |r| stock(r, b, ORE) == 45);
        check_inventory(&run, &initial);
    });
}

#[test]
fn a_dedicated_ship_supplies_an_overseas_sawmill_then_brings_boards_home_to_the_yard() {
    islands(|n, l, c, ports| {
        let [a, b, _, _] = ports;
        let (mut run, sites, yard) = production_chain(n, l, c, ports, 18);
        let initial = run.overview();
        let shipwright = Person(Job::Shipwright);
        let carpenter = Person(Job::Carpenter);
        let builder = Person(Job::Builder);
        let helpers = Person(Job::Helper);
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, Goods(Board), Some(4)),
                Set(1, 0, Goods(Stone), Some(4)),
                Set(1, 0, helpers, Some(3)),
                Set(1, 0, carpenter, Some(1)),
                Set(1, 0, builder, Some(1)),
                Wait(1, 0, true),
                Assign(0, Some(1)),
            ],
        );
        until(&mut run, 3900, |r| departed(r, carpenter));
        let c = run.campaign().unwrap();
        assert_eq!(c.manifest(0).len(), 13);
        assert_eq!(aboard(c, 0, Goods(Board)), 4);
        assert_eq!(aboard(c, 0, builder), 1);
        // All initial boards have left home. Change the outward leg to
        // feed the sawmill, then leave both legs alone until production.
        accept(
            &mut run,
            &[
                AllGoods(1, 0, false),
                Set(1, 0, helpers, None),
                Set(1, 0, builder, None),
                Set(1, 0, carpenter, None),
                Set(1, 0, Goods(Log), Some(0)),
                Wait(1, 0, false),
                Set(1, 1, shipwright, Some(1)),
                Set(1, 1, Goods(Board), Some(0)),
            ],
        );
        let mut copy = resume(&run);
        let mut legs = [false; 3];
        let mut inland = [false; 2];
        while run.simulation().ticks() < 18_000 {
            let events = run.step();
            assert_eq!(events, copy.step());
            for event in events {
                assert!(
                    matches!(event.outcome, Outcome::Found(Ok(_)) | Outcome::Build(Ok(_))),
                    "{event:?}"
                );
            }
            if run.simulation().ticks() % 31 != 0 {
                continue;
            }
            check_inventory(&run, &initial);
            let c = run.campaign().unwrap();
            assert_eq!(c.assigned_route(0), Some(1));
            assert!(c.manifest(1).is_empty());
            for (i, (kind, dest)) in [(shipwright, a), (Goods(Log), b), (Goods(Board), a)]
                .into_iter()
                .enumerate()
            {
                legs[i] |= c.ship_port(0) == Some(dest) && aboard(c, 0, kind) > 0;
            }
            let l = run.logistics().unwrap();
            for v in l
                .wares
                .values()
                .filter(|v| matches!(v.location, Location::Carried(_)))
            {
                inland[0] |= v.source == b && v.target == sites[0] && v.material == Log;
                inland[1] |= v.source == a
                    && v.material == Board
                    && l.building(v.target)
                        .is_some_and(|s| s.kind == BuildingKind::Shipyard);
            }
        }
        assert!(run.checkpoint() == copy.checkpoint());
        assert_eq!(legs, [true; 3]);
        assert_eq!(inland, [true; 2]);
        let l = run.logistics().unwrap();
        assert!(l.building(sites[0]).unwrap().staffed());
        assert!(!l.building(sites[1]).unwrap().staffed());
        assert!(l.building_at(yard).unwrap().staffed());
        let stats = l.production_stats();
        assert_eq!(stats.produced[Board as usize], 18);
        assert!(stats.produced[Boat as usize] > 0);
        check_inventory(&run, &initial);
    });
}

// One command batch at startup. The stockpile is intentionally large enough
// to sustain the longest run without mutating inventory during the test.
// S2_MARITIME_SOAK=1 selects 100,000 ticks, including a full hour at 8 Hz.
#[test]
fn sustained_iron_ore_route_with_return_cargo_and_a_competing_supply_line() {
    islands(|mut n, mut l, mut c, [a, b, d, _]| {
        let soak = std::env::var_os("S2_MARITIME_SOAK").is_some();
        let ticks = if soak { 100_000 } else { 7500 };
        c.maritime.launch(Node { x: 14, y: 6 });
        c.maritime.launch(Node { x: 15, y: 6 });
        l.store_mut(a).stock.wares[Ore as usize] = 16000;
        l.store_mut(b).stock.wares[Coal as usize] = 8000;
        l.depot.stock.wares[Board as usize] = 1500;
        l.depot.stock.workers[HELPER] = 15;
        road(&mut n, &mut l, a, 5);
        let mut run = replay(n, l, c);
        let initial = run.overview();
        let start = std::time::Instant::now();
        accept(
            &mut run,
            &[
                Create(AB),
                Set(1, 0, ORE, Some(0)),
                Wait(1, 0, true),
                Set(1, 1, Goods(Coal), Some(17)),
                Assign(0, Some(1)),
                Assign(1, Some(1)),
                Create(AC),
                Set(2, 0, Goods(Board), Some(8)),
                Wait(2, 0, true),
                Assign(2, Some(2)),
            ],
        );
        let mut twin = None;
        let mut last_ore = 0;
        let mut last_coal = 0;
        let mut active = [false; 3];
        let mut peak = 0;
        for tick in 2..=ticks {
            assert!(run.step().is_empty());
            if let Some(other) = &mut twin {
                let t: &mut Replay = other;
                assert!(t.step().is_empty());
            }
            if tick % 113 == 0 {
                check_inventory(&run, &initial);
                let c = run.campaign().unwrap();
                let mut sailing = 0;
                for (i, seen) in active.iter_mut().enumerate() {
                    let cargo = c.manifest(i);
                    assert_eq!(c.assigned_route(i), Some(if i == 2 { 2 } else { 1 }));
                    if cargo.is_empty() || !c.ships()[i].sailing() {
                        continue;
                    }
                    sailing += 1;
                    *seen = true;
                    if i == 2 {
                        assert_eq!(cargo, [Goods(Board); 8]);
                    } else if cargo[0] == ORE {
                        assert_eq!(cargo, [ORE; 40]);
                    } else {
                        assert_eq!(cargo, [Goods(Coal); 17]);
                    }
                }
                peak = peak.max(sailing);
            }
            // Check forward progress repeatedly, so one early burst cannot
            // conceal a later stall in either direction.
            if tick % 2500 == 0 {
                let ore = stock(&run, b, ORE);
                let coal = stock(&run, a, Goods(Coal));
                assert!(
                    ore > last_ore && coal > last_coal,
                    "tick {tick}: {ore}, {coal}"
                );
                last_ore = ore;
                last_coal = coal;
                if let Some(copy) = &twin {
                    assert!(run.checkpoint() == copy.checkpoint());
                }
            }
            if tick == ticks - 1500 {
                twin = Some(resume(&run));
            }
        }
        assert_eq!(run.simulation().ticks(), ticks);
        assert!(run.checkpoint() == twin.unwrap().checkpoint());
        assert!(active.into_iter().all(|v| v));
        assert!(peak >= 2);
        let boards = stock(&run, d, Goods(Board));
        assert!(boards >= 8);
        check_inventory(&run, &initial);
        let l = run.logistics().unwrap();
        assert_eq!(
            l.lost[Ore as usize] + l.lost[Coal as usize] + l.lost[Board as usize],
            0
        );
        eprintln!(
            "trade ticks={ticks} ore={last_ore} coal={last_coal} boards={boards} simultaneous={peak} elapsed={:?}",
            start.elapsed()
        );
    });
}

#[test]
fn queued_route_creation_uses_the_trade_extension_even_before_the_first_launch() {
    islands(|n, l, mut c, _| {
        c.maritime.vessels.clear();
        let mut run = replay(n, l, c);
        queue(&mut run, &[Create(AB), Set(1, 0, ORE, Some(0))]);
        let bytes = Save::capture(&run, "synthetic.WLD", Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        assert_eq!(&bytes[8..10], &12u16.to_le_bytes());
        let mut loaded = Save::decode(&bytes).unwrap().resume(&run).unwrap();
        assert_eq!(loaded.step(), run.step());
        assert_eq!(
            loaded.campaign().unwrap().trade_routes()[&1]
                .legacy_leg(0)
                .unwrap()
                .limit(ORE),
            Some(0)
        );
        assert!(loaded.checkpoint() == run.checkpoint());
    });
}

mod cycles {
    use super::*;
    use crate::logistics::campaign::{MaritimeOrder, NameTarget, TradeRoute};

    fn plan(ports: &[Node]) -> TradeRoute {
        let mut r = TradeRoute::default();
        for &p in ports {
            r.add(p);
        }
        r
    }
    fn apply(id: u32, plan: TradeRoute) -> Command {
        Command::Maritime(Box::new(MaritimeOrder::Apply {
            id,
            plan,
            name: None,
        }))
    }

    #[test]
    fn four_stops_split_through_cargo_names_and_atomic_edit() {
        islands(|mut n, mut l, mut c, [a, b, d, _]| {
            let fourth = Node { x: 79, y: 9 };
            c.maritime.colonies.insert(fourth);
            c.borders(&mut n, &mut l);
            let e = depot(&mut n, &mut l, fourth);
            l.store_mut(a).stock.wares[Ore as usize] = 35;
            l.store_mut(a).stock.workers[Job::Miner as usize] = 5;
            l.store_mut(b).stock.wares[Coal as usize] = 20;
            let mut run = replay(n, l, c);
            let initial = run.overview();
            let mut r = plan(&[PORTS[0], PORTS[1], PORTS[2], fourth]);
            r.stops[0].set(2, ORE, Some(20));
            r.stops[0].set(3, ORE, Some(15));
            r.stops[0].set(4, Person(Job::Miner), Some(5));
            r.stops[1].set(4, Goods(Coal), Some(20));
            r.stops[1].wait = true;
            issue(&mut run, apply(1, r));
            accept(&mut run, &[Assign(0, Some(1))]);
            until(&mut run, 1100, |r| stock(r, b, ORE) == 20);
            let c = run.campaign().unwrap();
            assert_eq!(aboard(c, 0, ORE), 15);
            assert_eq!(c.manifest(0).len(), 40);
            assert_eq!(aboard(c, 0, Goods(Coal)), 20);
            let mut original = resume(&run);
            let names = [
                (NameTarget::Harbor(PORTS[0]), b"Ostia".as_slice()),
                (NameTarget::Route(1), b"Erz"),
                (NameTarget::Ship(0), b"Fortuna"),
            ];
            for (key, name) in names {
                issue(
                    &mut run,
                    Command::Maritime(Box::new(MaritimeOrder::Rename(key, name.to_vec()))),
                );
                original.step();
            }
            for _ in 0..50 {
                run.step();
                original.step();
            }
            assert_eq!(run.simulation(), original.simulation());
            assert_eq!(run.logistics(), original.logistics());
            let mut changed = run.campaign().unwrap().trade_routes()[&1].clone();
            changed.stops.swap(0, 1);
            changed.remove(3);
            issue(&mut run, apply(1, changed));
            compare_continuation(&mut run, 2200);
            let c = run.campaign().unwrap();
            for (key, name) in names {
                assert_eq!(c.maritime_name(key), Some(name));
            }
            assert_eq!(stock(&run, d, ORE), 15);
            assert_eq!(stock(&run, e, Person(Job::Miner)), 5);
            assert_eq!(stock(&run, e, Goods(Coal)), 20);
            check_inventory(&run, &initial);
        });
    }

    #[test]
    fn three_services_cycle_over_one_hundred_twenty_places() {
        islands(|n, mut l, mut c, [a, b, d, _]| {
            for x in 14..=16 {
                c.maritime.launch(Node { x, y: 6 });
            }
            let mut r = plan(&PORTS[..3]);
            for (side, (f, m)) in [(a, Board), (b, Ore), (d, Fish)].into_iter().enumerate() {
                l.store_mut(f).stock.wares[m as usize] = 16000;
                r.stops[side].set([2, 3, 1][side], Goods(m), Some(40));
                r.stops[side].wait = true;
            }
            l.store_mut(a).stock.wares[Coal as usize] = 4000;
            l.store_mut(b).stock.wares[Stone as usize] = 4000;
            let mut run = replay(n, l, c);
            let initial = run.overview();
            issue(&mut run, apply(1, r));
            accept(
                &mut run,
                &[
                    Assign(0, Some(1)),
                    Assign(1, Some(1)),
                    Create(AC),
                    Set(2, 0, Goods(Coal), Some(7)),
                    Assign(2, Some(2)),
                    Create(AB),
                    Set(3, 1, Goods(Stone), Some(6)),
                    Assign(3, Some(3)),
                ],
            );
            let ticks = if std::env::var_os("S2_MARITIME_SOAK").is_some() {
                100_000
            } else {
                4500
            };
            let mut twin = resume(&run);
            let mut serviced = [false; 4];
            for t in 3..=ticks {
                assert_eq!(run.step(), twin.step());
                if t % 43 == 0 {
                    check_inventory(&run, &initial);
                    let c = run.campaign().unwrap();
                    for (i, s) in serviced.iter_mut().enumerate() {
                        let n = c.manifest(i).len();
                        assert!(n <= 40);
                        if n != 0 {
                            assert_eq!(n, [40, 40, 7, 6][i]);
                            *s = true;
                        }
                    }
                }
                if t % 5000 == 325 {
                    assert_eq!(run.checkpoint(), twin.checkpoint());
                    twin = resume(&run);
                }
            }
            assert_eq!(run.checkpoint(), twin.checkpoint());
            assert_eq!(serviced, [true; 4]);
            let delivered = [
                stock(&run, b, Goods(Board)),
                stock(&run, d, ORE),
                stock(&run, a, Goods(Fish)),
                stock(&run, d, Goods(Coal)),
                stock(&run, a, Goods(Stone)),
            ];
            assert!(delivered.iter().all(|&n| n > 0));
            assert!(delivered[..3].iter().all(|&n| n >= 80));
            eprintln!("cyclic trade ticks={ticks} delivered={delivered:?}");
            check_inventory(&run, &initial);
        });
    }

    #[test]
    fn unrestricted_through_load_reserves_space_for_a_later_finite_pickup() {
        islands(|n, mut l, c, [a, b, d, _]| {
            l.store_mut(a).stock.wares[Ore as usize] = 60;
            l.store_mut(b).stock.wares[Board as usize] = 10;
            let mut run = replay(n, l, c);
            let mut r = plan(&PORTS[..3]);
            r.stops[0].wait = true;
            r.stops[0].set(3, ORE, Some(0));
            r.stops[1].set(3, Goods(Board), Some(10));
            issue(&mut run, apply(1, r));
            accept(&mut run, &[Assign(0, Some(1))]);
            until(&mut run, 1200, |r| stock(r, d, ORE) > 0);
            assert_eq!(stock(&run, d, ORE), 30);
            assert_eq!(stock(&run, d, Goods(Board)), 10);
        });
    }

    #[test]
    fn intermediate_loss_cancels_remote_bookings_and_rebuilding_restores_service() {
        islands(|mut n, mut l, mut c, [a, b, d, _]| {
            road(&mut n, &mut l, a, 5);
            l.depot.stock.wares[Ore as usize] = 15;
            l.store_mut(a).stock.wares[Board as usize] = 50;
            let mut r = plan(&PORTS[..3]);
            r.stops[0].set(3, Goods(Board), Some(0));
            r.stops[0].set(3, ORE, Some(15));
            c.maritime_command(
                &n,
                &mut l,
                &MaritimeOrder::Apply {
                    id: 1,
                    plan: r,
                    name: None,
                },
            )
            .unwrap();
            c.maritime
                .trade_order(&n, &mut l, Assign(0, Some(1)))
                .unwrap();
            assert_eq!(
                l.requests.len(),
                15,
                "finite ore must compete with unlimited dock stock"
            );
            assert!(l.demolish(&mut n, 0, PORTS[1]));
            c.removed(&mut n, &mut l, PORTS[1], b);
            assert!(l.requests.is_empty());
            assert!(c.route_interrupted(1));
            assert!(c.maritime.valid(&n, &l));
            // Model a completed replacement at the original surveyed site.
            n.set_object(PORTS[1], 0);
            c.maritime.colonies.insert(PORTS[1]);
            c.borders(&mut n, &mut l);
            let restored = depot(&mut n, &mut l, PORTS[1]);
            l.store_mut(restored).stock.wares[Ore as usize] = 0;
            let mut run = replay(n, l, c);
            let initial = run.overview();
            compare_continuation(&mut run, 2000);
            assert!(!run.campaign().unwrap().route_interrupted(1));
            assert_eq!(run.campaign().unwrap().assigned_route(0), Some(1));
            assert!(stock(&run, d, Goods(Board)) > 0);
            check_inventory(&run, &initial);
        });
    }

    #[test]
    fn edited_pair_round_trips_player_order_and_no_op_preserves_a_waiting_hold() {
        islands(|n, mut l, c, [a, _, _, _]| {
            l.store_mut(a).stock.wares[Ore as usize] = 3;
            let mut run = replay(n, l, c);
            let mut r = plan(&AB);
            r.stops[0].set(2, ORE, Some(10));
            r.stops[0].set(2, Goods(Board), Some(8));
            r.stops[0].wait = true;
            issue(&mut run, apply(1, r));
            accept(&mut run, &[Assign(0, Some(1))]);
            until(&mut run, 600, |r| {
                r.campaign().unwrap().trade_status(0) == TradeStatus::Loading
            });
            let mut twin = resume(&run);
            let plan = run.campaign().unwrap().trade_routes()[&1].clone();
            issue(&mut run, apply(1, plan));
            twin.step();
            assert_eq!(run.checkpoint(), twin.checkpoint());
        });
    }

    #[test]
    fn refused_pickup_does_not_block_through_freight() {
        islands(|n, mut l, c, [a, b, d, _]| {
            l.store_mut(a).stock.wares[Ore as usize] = 40;
            l.store_mut(b).stock.wares[Board as usize] = 40;
            policy(&mut l, d, Goods(Board), Policy::Stop);
            let mut r = plan(&PORTS[..3]);
            r.stops[0].set(3, ORE, Some(0));
            r.stops[1].set(3, Goods(Board), Some(40));
            r.stops[1].wait = true;
            let mut run = replay(n, l, c);
            let initial = run.overview();
            issue(&mut run, apply(1, r));
            accept(&mut run, &[Assign(0, Some(1))]);
            until(&mut run, 1600, |r| stock(r, d, ORE) == 40);
            assert_eq!(stock(&run, b, Goods(Board)), 40);
            issue(
                &mut run,
                Command::Manage(Manage::Storage(d, Goods(Board), Policy::Stop)),
            );
            compare_continuation(&mut run, 1800);
            assert_eq!(stock(&run, d, Goods(Board)), 40);
            check_inventory(&run, &initial);
        });
    }

    #[test]
    fn unavailable_through_space_does_not_prevent_the_next_full_pickup() {
        islands(|n, mut l, c, [a, b, d, _]| {
            l.store_mut(a).stock.wares[Ore as usize] = 100;
            l.store_mut(b).stock.wares[Board as usize] = 40;
            let mut r = plan(&PORTS[..3]);
            r.stops[0].set(3, ORE, Some(0));
            r.stops[1].set(3, Goods(Board), Some(40));
            let mut run = replay(n, l, c);
            issue(&mut run, apply(1, r));
            accept(&mut run, &[Assign(0, Some(1))]);
            until(&mut run, 1600, |r| stock(r, d, Goods(Board)) == 40);
            assert_eq!(stock(&run, a, ORE), 100);
            compare_continuation(&mut run, 500);
        });
    }

    #[test]
    fn invalid_or_stale_plan_does_not_change_reservations_or_rng() {
        islands(|n, l, c, _| {
            let mut run = replay(n, l, c);
            issue(&mut run, apply(1, plan(&PORTS[..3])));
            let live = run.campaign().unwrap().trade_routes()[&1].clone();
            let mut invalid = live.clone();
            invalid.stops[2].port = PORTS[3];
            let mut dangling = live.clone();
            dangling.stops[1].set(19, ORE, Some(5));
            for r in [invalid, dangling, plan(&PORTS[..3])] {
                let mut control = resume(&run);
                run.schedule(
                    Stamp {
                        tick: run.simulation().ticks() + 1,
                        sequence: 0,
                    },
                    apply(1, r),
                )
                .unwrap();
                assert!(matches!(run.step()[0].outcome, Outcome::Campaign(Err(_))));
                control.step();
                assert_eq!(run.checkpoint(), control.checkpoint());
            }
        });
    }
}

mod direct {
    use super::*;
    use crate::logistics::campaign::{MaritimeOrder, ShipOrder, TransferList};
    use ShipOrder::*;

    fn cmd(op: ShipOrder) -> Command {
        Command::Maritime(Box::new(MaritimeOrder::Transport(0, op)))
    }
    fn send(run: &mut Replay, op: ShipOrder) {
        issue(run, cmd(op));
        *run = resume(run);
    }
    fn move_to(target: FlagId, automatic: bool) -> ShipOrder {
        Sail {
            load: None,
            target,
            automatic,
        }
    }
    fn list(dock: FlagId, items: &[(StockItem, u8)]) -> TransferList {
        TransferList {
            dock,
            items: items.to_vec(),
        }
    }
    fn dock(run: &mut Replay, port: FlagId) {
        until(run, 1800, |r| {
            r.campaign()
                .unwrap()
                .moored(r.network(), r.logistics().unwrap(), 0)
                == Some(port)
        });
        *run = resume(run);
    }
    fn rejected(run: &mut Replay, op: ShipOrder) {
        let mut control = resume(run);
        run.schedule(
            Stamp {
                tick: run.simulation().ticks() + 1,
                sequence: 0,
            },
            cmd(op),
        )
        .unwrap();
        assert!(matches!(run.step()[0].outcome, Outcome::Campaign(Err(_))));
        control.step();
        assert_eq!(control.checkpoint(), run.checkpoint());
    }

    #[test]
    fn only_automatic_vessels_can_back_export_reservations() {
        islands(|mut n, mut l, mut c, [a, b, d, _]| {
            policy(&mut l, a, ORE, Policy::Export);
            policy(&mut l, d, ORE, Policy::Stop);
            l.store_mut(a).stock.wares[Ore as usize] = 3;
            // An unclaimed export can predate the manual order.
            c.maritime.balance(&n, &mut l);
            assert_eq!(c.maritime.freight.waiting.len(), 1);
            assert!(c.can_collect(&n, 0, PORTS[0]));
            c.maritime_command(&n, &mut l, &MaritimeOrder::Transport(0, move_to(a, false)))
                .unwrap();
            assert!(!c.can_collect(&n, 0, PORTS[1]));
            let f = &mut c.maritime;
            f.advance(&mut n, &mut l, 99);
            f.advance(&mut n, &mut l, 99);
            assert!(f.freight.waiting.is_empty());
            assert_eq!(l.store(a).stock.wares[Ore as usize], 3);
            f.launch(Node { x: 14, y: 6 });
            for _ in 0..800 {
                f.advance(&mut n, &mut l, 99);
            }
            assert_eq!(l.store(b).stock.wares[Ore as usize], 3);
            assert_eq!(c.moored(&n, &l, 0), Some(a));
            assert!(c.manual_ship(0));
            assert!(c.manifest(0).is_empty());
            assert!(c.can_collect(&n, 0, PORTS[0]));
            assert!(!c.can_collect(&n, 0, PORTS[3]));
        });
    }

    #[test]
    fn expedition_pickup_cannot_back_an_automatic_export() {
        islands(|mut n, mut l, mut c, [a, b, _, _]| {
            policy(&mut l, a, ORE, Policy::Export);
            l.store_mut(a).stock.wares[Ore as usize] = 3;
            c.maritime_command(&n, &mut l, &MaritimeOrder::Transport(0, move_to(a, false)))
                .unwrap();
            let fleet = &mut c.maritime;
            fleet.launch(Node { x: 14, y: 6 });
            l.store_mut(b).stock.workers[Job::Builder as usize] = 1;
            for m in [Board, Stone] {
                l.store_mut(b).stock.wares[m as usize] = required(m);
            }
            fleet.prepare(&mut l, PORTS[1]).unwrap();
            fleet.advance(&mut n, &mut l, 99);
            assert!(fleet.vessels[1].loading());
            assert!(fleet.freight.waiting.is_empty());
            assert_eq!(l.store(a).stock.wares[Ore as usize], 3);
        });
    }

    #[test]
    fn cancelled_pickup_keeps_room_for_its_waiting_passenger() {
        islands(|n, mut l, mut c, [a, b, _, _]| {
            let item = Person(Job::Geologist);
            let j = Job::Geologist as usize;
            l.store_mut(a).stock.workers[j] = u16::MAX;
            l.store_mut(b).stock.workers[j] = 1;
            c.maritime.vessels[0].trip.at = Node { x: 40, y: 7 };
            let order = Sail {
                load: Some(list(b, &[(item, 1)])),
                target: a,
                automatic: false,
            };
            c.maritime_command(&n, &mut l, &MaritimeOrder::Transport(0, order))
                .unwrap();
            c.maritime
                .freight
                .stage(&mut l, Lane { from: a, to: b }, b, item, true);
            assert_eq!(l.store(a).stock.workers[j], u16::MAX - 1);
            assert_eq!(c.dock_room(&l, a, item), 0);
            c.maritime.balance(&n, &mut l);
            assert_eq!(l.store(a).stock.workers[j], u16::MAX);
            assert_eq!(c.manifest(0), [item]);
            assert!(c.maritime.freight.waiting.is_empty());
        });
    }

    #[test]
    fn manual_and_scheduled_arrivals_share_the_last_storage_slot() {
        islands(|mut n, mut l, mut c, [a, b, _, _]| {
            l.store_mut(a).stock.wares[Ore as usize] = 2;
            l.store_mut(b).stock.wares[Ore as usize] = u16::MAX - 1;
            let at = Node { x: 12, y: 7 };
            c.maritime.vessels[0].trip.at = at;
            c.maritime.launch(at);
            let order = Sail {
                load: Some(list(a, &[(ORE, 1)])),
                target: b,
                automatic: true,
            };
            c.maritime_command(&n, &mut l, &MaritimeOrder::Transport(0, order))
                .unwrap();
            for action in [Create(AB), Set(1, 0, ORE, Some(1)), Assign(1, Some(1))] {
                c.maritime.trade_order(&n, &mut l, action).unwrap();
            }
            c.maritime.advance_freight(&n, &mut l, 0, &[]);
            assert_eq!(c.manifest(1), [ORE]);
            for _ in 0..800 {
                c.maritime.advance(&mut n, &mut l, 99);
            }
            assert_eq!(l.store(b).stock.wares[Ore as usize], u16::MAX);
            assert!(c.manifest(0).is_empty());
            assert_eq!(c.manifest(1), [ORE]);
            assert!(c.maritime.valid(&n, &l));
            // The player withdraws one unit. The freighter can now discharge.
            c.maritime_command(
                &n,
                &mut l,
                &MaritimeOrder::Transport(0, Load(list(b, &[(ORE, 1)]))),
            )
            .unwrap();
            let mut run = replay(n, l, c);
            compare_continuation(&mut run, 120);
            assert_eq!(stock(&run, b, ORE), u16::MAX);
            assert_eq!(run.campaign().unwrap().manifest(0), [ORE]);
            assert!(run.campaign().unwrap().manifest(1).is_empty());
        });
    }

    #[test]
    fn discharge_fits_remaining_storage_and_preserves_the_excess() {
        islands(|n, mut l, c, [a, b, d, _]| {
            l.store_mut(a).stock.wares[Ore as usize] = 40;
            for port in [b, d] {
                l.store_mut(port).stock.wares[Ore as usize] = u16::MAX - 1;
            }
            let mut run = replay(n, l, c);
            let before = run.overview();
            send(&mut run, move_to(a, true));
            dock(&mut run, a);
            send(&mut run, Load(list(a, &[(ORE, 40)])));
            assert!(!run
                .campaign()
                .unwrap()
                .can_collect(run.network(), 0, PORTS[0]));
            send(&mut run, move_to(b, true));
            dock(&mut run, b);
            assert_eq!(stock(&run, b, ORE), u16::MAX);
            assert_eq!(run.campaign().unwrap().manifest(0), [ORE; 39]);
            assert_eq!(
                run.campaign().unwrap().trade_status(0),
                TradeStatus::Interrupted
            );
            send(&mut run, move_to(d, false));
            dock(&mut run, d);
            assert_eq!(
                run.campaign()
                    .unwrap()
                    .dock_room(run.logistics().unwrap(), d, ORE),
                1
            );
            rejected(&mut run, Unload(list(d, &[(ORE, 2)])));
            send(&mut run, Unload(list(d, &[(ORE, 1)])));
            assert_eq!(
                run.campaign()
                    .unwrap()
                    .dock_room(run.logistics().unwrap(), d, ORE),
                0
            );
            assert_eq!(run.campaign().unwrap().manifest(0), [ORE; 38]);
            check_inventory(&run, &before);
        });
    }

    #[test]
    fn newly_unloaded_ore_joins_the_road_while_hq_coal_is_inbound() {
        islands(|mut n, mut l, mut c, [a, b, _, _]| {
            road(&mut n, &mut l, a, 5);
            let at = Node { x: 20, y: 9 };
            let plant = l.found_site(&mut n, 0, at, BuildingKind::Smelter).unwrap();
            let hq = l.depot.flag;
            road(&mut n, &mut l, hq, 3);
            let house = l.works.buildings.get_mut(&plant).unwrap();
            house.stage = Stage::Ready;
            house.completed = Some(0);
            l.works.index(plant);
            l.store_mut(b).stock.wares[Ore as usize] = 80;
            c.maritime.vessels[0].trip.at = Node { x: 40, y: 7 };
            let mut rng = crate::sim::GameplayRng::new(0);
            let voyage = |l: &mut Logistics, n: &mut Network, c: &mut Campaign, order| {
                c.maritime_command(n, l, &MaritimeOrder::Transport(0, order))
                    .unwrap();
                for _ in 0..1800 {
                    c.maritime.advance(n, l, 47);
                    if c.manual_target(0).is_none() {
                        return;
                    }
                }
                panic!("manual voyage failed to complete");
            };
            // Prime the negative result before either shipload is ashore.
            l.balance_inputs(&n);
            l.depot.stock.wares[Coal as usize] = 18;
            l.reserve_delivery(hq, plant, Coal);
            for trip in 1..=2 {
                if trip == 2 {
                    voyage(&mut l, &mut n, &mut c, move_to(b, true));
                    l.send_freight(&n);
                    l.balance_inputs(&n);
                }
                voyage(
                    &mut l,
                    &mut n,
                    &mut c,
                    Sail {
                        load: Some(list(b, &[(ORE, 40)])),
                        target: a,
                        automatic: true,
                    },
                );
                assert_eq!(l.store(a).stock.wares[Ore as usize], 40 * trip - (trip - 1));
                for frame in 1..=2 {
                    l.advance(&mut n, l.tick + 1, frame, &mut rng);
                }
                assert!(l.requests.iter().any(|id| {
                    let w = &l.wares[id];
                    w.source == a && w.material == Ore && w.target == plant
                }));
                assert_eq!(c.dock_stock(&l, a, ORE), usize::from(39 * trip));
                let b = l.building(plant).unwrap();
                assert_eq!(u16::from(b.inbound[Ore as usize]), trip);
                assert!(b.inbound[Coal as usize] > 0);
                if trip == 1 {
                    assert!(c
                        .maritime_command(
                            &n,
                            &mut l,
                            &MaritimeOrder::Transport(0, Load(list(a, &[(ORE, 40)])))
                        )
                        .is_err());
                }
            }
        });
    }

    #[test]
    fn mixed_hold_partial_delivery_and_empty_return() {
        islands(|n, mut l, c, [a, b, d, e]| {
            let cargo = [
                (Goods(Board), 12),
                (Goods(Stone), 8),
                (Goods(Beer), 5),
                (Goods(Bread), 6),
                (Goods(Pickaxe), 3),
                (Person(Job::Geologist), 2),
                (Person(Job::Builder), 2),
            ];
            for (item, count) in cargo {
                let stock = &mut l.store_mut(a).stock;
                match item {
                    Goods(m) => stock.wares[m as usize] = count as u16,
                    Person(j) => stock.workers[j as usize] = count as u16,
                }
            }
            l.store_mut(a).stock.wares[Ore as usize] = 3;
            let mut run = replay(n, l, c);
            let before = run.overview();
            run.schedule(
                Stamp {
                    tick: 1,
                    sequence: 0,
                },
                cmd(move_to(a, true)),
            )
            .unwrap();
            let saved = Save::capture(&run, "synthetic.WLD", Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap();
            assert_eq!(saved[8..10], 14u16.to_le_bytes());
            compare_continuation(&mut run, 2);
            dock(&mut run, a);
            rejected(
                &mut run,
                Sail {
                    load: Some(list(a, &cargo)),
                    target: e,
                    automatic: true,
                },
            );
            rejected(&mut run, Load(list(a, &[(ORE, 1), (ORE, 1)])));
            send(&mut run, Load(list(a, &cargo)));
            assert_eq!(run.campaign().unwrap().manifest(0).len(), 38);
            rejected(&mut run, Load(list(a, &[(ORE, 3)])));
            rejected(&mut run, Release);
            accept(&mut run, &[Create(AB)]);
            reject(&mut run, Assign(0, Some(1)));
            send(
                &mut run,
                Sail {
                    load: Some(list(a, &[(ORE, 2)])),
                    target: b,
                    automatic: false,
                },
            );
            assert_eq!(run.campaign().unwrap().manifest(0).len(), 40);
            compare_continuation(&mut run, 79);
            dock(&mut run, b);
            assert_eq!(stock(&run, b, Goods(Board)), 0);
            let partial = [(Goods(Board), 5), (Person(Job::Geologist), 1)];
            send(&mut run, Unload(list(b, &partial)));
            assert_eq!(run.campaign().unwrap().manifest(0).len(), 34);
            rejected(&mut run, Unload(list(b, &[(Goods(Board), 8)])));
            send(&mut run, move_to(d, true));
            dock(&mut run, d);
            for (item, count) in cargo {
                let part = partial.iter().find(|p| p.0 == item).map_or(0, |p| p.1);
                assert_eq!(stock(&run, b, item), u16::from(part));
                assert_eq!(stock(&run, d, item), u16::from(count - part));
            }
            assert_eq!(stock(&run, d, ORE), 2);
            send(&mut run, move_to(a, true));
            dock(&mut run, a);
            assert!(run.campaign().unwrap().manifest(0).is_empty());
            accept(&mut run, &[Assign(0, Some(1))]);
            assert!(!run.campaign().unwrap().manual_ship(0));
            rejected(&mut run, move_to(b, true));
            compare_continuation(&mut run, 100);
            check_inventory(&run, &before);
        });
    }

    #[test]
    fn diverted_cancelled_and_interrupted_holds_stay_aboard() {
        islands(|n, mut l, c, [a, b, d, e]| {
            l.store_mut(a).stock.wares[Ore as usize] = 10;
            policy(&mut l, d, ORE, Policy::Stop);
            let mut run = replay(n, l, c);
            let before = run.overview();
            send(&mut run, move_to(a, true));
            dock(&mut run, a);
            send(
                &mut run,
                Sail {
                    load: Some(list(a, &[(ORE, 10)])),
                    target: b,
                    automatic: true,
                },
            );
            compare_continuation(&mut run, 28);
            rejected(&mut run, move_to(e, true));
            send(&mut run, move_to(d, true));
            send(&mut run, Cancel);
            compare_continuation(&mut run, 100);
            assert_eq!(run.campaign().unwrap().manifest(0), [ORE; 10]);
            send(&mut run, move_to(b, true));
            issue(
                &mut run,
                Command::Demolish {
                    at: PORTS[1],
                    entrance: b,
                    remove_flag: false,
                },
            );
            assert_eq!(
                run.campaign().unwrap().trade_status(0),
                TradeStatus::Interrupted
            );
            compare_continuation(&mut run, 650);
            send(&mut run, move_to(d, true));
            dock(&mut run, d);
            assert_eq!(run.campaign().unwrap().manifest(0), [ORE; 10]);
            rejected(&mut run, Unload(list(d, &[(ORE, 1)])));
            issue(
                &mut run,
                Command::Manage(Manage::Storage(d, ORE, Policy::Stop)),
            );
            send(&mut run, Unload(list(d, &[(ORE, 10)])));
            send(&mut run, Release);
            assert_eq!(stock(&run, d, ORE), 10);
            assert!(run.campaign().unwrap().trade_routes().is_empty());
            check_inventory(&run, &before);
        });
    }

    #[test]
    fn harbor_names_follow_sites_independently_of_orders_and_can_be_reset() {
        use crate::logistics::campaign::NameTarget;
        islands(|mut n, mut l, mut c, [_, b, _, _]| {
            let target = NameTarget::Harbor(PORTS[1]);
            let rename = |text: &[u8]| MaritimeOrder::Rename(target, text.to_vec());
            let text = b"Gro\xe1e Bucht";
            c.maritime_command(&n, &mut l, &rename(text)).unwrap();
            assert!(l.demolish(&mut n, 0, PORTS[1]));
            c.removed(&mut n, &mut l, PORTS[1], b);
            assert!(c.maritime_command(&n, &mut l, &rename(b"Lost")).is_err());
            assert!(c.maritime.valid(&n, &l));
            n.set_object(PORTS[1], 0);
            c.maritime.colonies.insert(PORTS[1]);
            c.borders(&mut n, &mut l);
            let restored = depot(&mut n, &mut l, PORTS[1]);
            let mut run = replay(n, l, c);
            send(&mut run, move_to(restored, true));
            assert_eq!(
                run.campaign().unwrap().maritime_name(target),
                Some(text.as_slice())
            );
            issue(&mut run, Command::Maritime(Box::new(rename(&[]))));
            assert_eq!(run.campaign().unwrap().maritime_name(target), None);
            dock(&mut run, restored);
            assert_eq!(run.campaign().unwrap().maritime_name(target), None);
        });
    }

    #[test]
    fn manual_reexport_of_the_last_import_survives_without_a_service() {
        islands(|n, mut l, c, [a, b, d, _]| {
            l.store_mut(a).stock.wares[Ore as usize] = 1;
            let mut run = replay(n, l, c);
            let before = run.overview();
            send(&mut run, move_to(a, true));
            dock(&mut run, a);
            for (from, to) in [(a, b), (b, d), (d, a)] {
                send(&mut run, Load(list(from, &[(ORE, 1)])));
                send(&mut run, move_to(to, true));
                dock(&mut run, to);
            }
            assert_eq!(stock(&run, a, ORE), 1);
            check_inventory(&run, &before);
        });
    }

    #[test]
    fn cannot_spend_road_reservations_or_expedition_supplies() {
        islands(|n, mut l, mut c, [a, b, _, _]| {
            let f = &mut c.maritime;
            f.vessels[0].trip.at = Node { x: 12, y: 7 };
            let id = l.reserve(Ore, b, true, l.tick);
            l.wares.get_mut(&id).unwrap().source = a;
            l.store_mut(a).stock.wares[Ore as usize] = 3;
            f.prepare(&mut l, PORTS[0]).unwrap();
            l.store_mut(a).stock.wares[Board as usize] = 4;
            l.store_mut(a).stock.workers[Job::Builder as usize] = 1;
            let attempt = |c: &mut Campaign, l: &mut Logistics, items: &[(StockItem, u8)]| {
                let before = (c.clone(), l.clone());
                assert!(c
                    .maritime_command(&n, l, &MaritimeOrder::Transport(0, Load(list(a, items))))
                    .is_err());
                assert_eq!((&*c, &*l), (&before.0, &before.1));
            };
            attempt(&mut c, &mut l, &[(ORE, 3)]);
            attempt(&mut c, &mut l, &[(ORE, 2), (Goods(Board), 1)]);
            attempt(&mut c, &mut l, &[(Person(Job::Builder), 1)]);
            c.maritime.vessels[0].expedition = true;
            attempt(&mut c, &mut l, &[(ORE, 2)]);
        })
    }
}

fn plant_at(n: &mut Network, l: &mut Logistics, dock: FlagId) -> FlagId {
    let pos = l.store(dock).position;
    let at = Node {
        x: pos.x + 2,
        y: pos.y,
    };
    let plant = l.found_site(n, 0, at, BuildingKind::Smelter).unwrap();
    road(n, l, dock, 2);
    let b = l.works.buildings.get_mut(&plant).unwrap();
    b.stage = Stage::Ready;
    b.completed = Some(0);
    l.works.index(plant);
    plant
}

#[test]
fn independent_industrial_districts_launch_together_and_keep_their_own_gates() {
    islands(|mut n, mut l, _, docks| {
        let plants = docks.map(|f| {
            l.store_mut(f).stock.wares[Ore as usize] = 15;
            plant_at(&mut n, &mut l, f)
        });
        l.balance_inputs(&n);
        assert_eq!(l.requests.len(), docks.len());
        l.send_freight(&n);
        assert_eq!(l.counts.dispatched, 4);
        l.balance_inputs(&n);
        l.send_freight(&n);
        assert_eq!(l.counts.dispatched, 4);
        assert_eq!(l.requests.len(), 4);
        for (f, to) in docks.into_iter().zip(plants) {
            let porter = l.store(f).gate.unwrap();
            let id = l.workers[&porter].cargo.unwrap();
            assert_eq!(l.wares[&id].target, to);
            assert_eq!(l.wares[&id].location, Location::Carried(porter));
            assert_eq!(l.stock_left(l.store(f), Ore), 13);
            let b = l.building(to).unwrap();
            assert_eq!((b.stock[Ore as usize], b.inbound[Ore as usize]), (0, 2));
        }
    });
}

#[test]
fn scheduled_loading_leaves_connected_industry_its_uncovered_stock() {
    islands(|mut n, mut l, mut c, [a, _, _, _]| {
        let plant = plant_at(&mut n, &mut l, a);
        l.store_mut(a).stock.wares[Ore as usize] = 10;
        l.balance_inputs(&n);
        assert_eq!(l.stock_left(l.store(a), Ore), 9);
        c.maritime.vessels[0].trip.at = Node { x: 12, y: 7 };
        let f = &mut c.maritime;
        for order in [Create(AB), Set(1, 0, ORE, Some(0)), Assign(0, Some(1))] {
            f.trade_order(&n, &mut l, order).unwrap();
        }
        f.advance_trade(&n, &mut l, true, true);
        assert_eq!(c.manifest(0), [ORE; 4]);
        assert_eq!(l.stock_left(l.store(a), Ore), 5);
        assert_eq!(l.building(plant).unwrap().deficit(Ore), 5);
        assert_eq!(c.dock_stock(&l, a, ORE), 5);
    });
}

#[test]
fn automatic_import_covers_its_place_until_released_or_unloaded() {
    islands(|mut n, mut l, mut c, [a, b, _, _]| {
        let plant = plant_at(&mut n, &mut l, a);
        l.store_mut(b).stock.wares[Ore as usize] = 6;
        let lane = Lane { from: b, to: a };
        for _ in 0..6 {
            c.maritime.freight.stage(&mut l, lane, plant, ORE, false);
        }
        c.cover_imports(&n, &mut l);
        l.store_mut(a).stock.wares[Ore as usize] = 8;
        l.balance_inputs(&n);
        assert!(l.requests.is_empty());
        let lost = c.maritime.freight.waiting.pop().unwrap();
        lost.cargo.store(&mut l, b);
        c.cover_imports(&n, &mut l);
        l.balance_inputs(&n);
        assert_eq!(l.requests.len(), 1);
        for shipment in c.maritime.freight.waiting.drain(..) {
            shipment.unload(&n, &mut l, a);
        }
        c.cover_imports(&n, &mut l);
        l.balance_inputs(&n);
        assert_eq!(l.requests.len(), 6);
        assert_eq!(l.stock_left(l.store(a), Ore), 7);
        assert_eq!(l.stock_left(l.store(b), Ore), 1);
        assert_eq!(l.building(plant).unwrap().deficit(Ore), 0);
    });
}

#[test]
fn catapult_ammunition_counts_automatic_imports_and_protects_local_stones() {
    islands(|mut n, mut l, mut c, [a, b, _, _]| {
        let f = plant_at(&mut n, &mut l, a);
        l.works.buildings.get_mut(&f).unwrap().kind = BuildingKind::Catapult;
        l.works.consumers = Default::default();
        l.works.index(f);
        let item = Goods(Stone);
        let lane = Lane { from: b, to: a };
        l.store_mut(b).stock.wares[Stone as usize] = 4;
        for _ in 0..4 {
            c.maritime.freight.stage(&mut l, lane, f, item, false);
        }
        c.cover_imports(&n, &mut l);
        l.store_mut(a).stock.wares[Stone as usize] = 6;
        l.balance_inputs(&n);
        assert!(l.requests.is_empty());

        // Release the ship's bookings. One local porter can now reserve a
        // unit and scheduled exports must leave the other three available.
        for shipment in c.maritime.freight.waiting.drain(..) {
            shipment.cargo.store(&mut l, b);
        }
        c.cover_imports(&n, &mut l);
        l.balance_inputs(&n);
        assert_eq!(l.building(f).unwrap().inbound[Stone as usize], 1);
        let fleet = &mut c.maritime;
        fleet.vessels[0].trip.at = Node { x: 12, y: 7 };
        for order in [Create(AB), Set(1, 0, item, Some(0)), Assign(0, Some(1))] {
            fleet.trade_order(&n, &mut l, order).unwrap();
        }
        fleet.advance_trade(&n, &mut l, true, true);
        assert_eq!(c.manifest(0), [item; 2]);
        assert_eq!(l.stock_left(l.store(a), Stone), 3);
    });
}

#[test]
fn automatic_ship_budgets_two_meals_across_three_foods() {
    islands(|mut n, mut l, mut c, [a, b, _, _]| {
        let f = plant_at(&mut n, &mut l, a);
        l.works.buildings.get_mut(&f).unwrap().kind = BuildingKind::IronMine;
        l.works.consumers = Default::default();
        l.works.index(f);
        for &food in economy::FOOD {
            l.store_mut(b).stock.wares[food as usize] = 1;
        }
        for _ in 0..3 {
            c.maritime.balance(&n, &mut l);
            c.cover_imports(&n, &mut l);
            assert_eq!(
                c.maritime
                    .freight
                    .physical()
                    .filter(|s| s.target == f)
                    .count(),
                2
            );
            assert_eq!(l.works.wake.room(l.building(f).unwrap(), Bread), 0);
        }
        assert!(l.manage(0, Manage::Production(f, false)));
        c.maritime.balance(&n, &mut l);
        assert!(c.maritime.freight.physical().all(|s| s.target != f));
        assert!(economy::FOOD
            .iter()
            .all(|&food| l.stock_left(l.store(b), food) == 1));
    });
}
