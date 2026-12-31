use super::*;
use crate::logistics::campaign::tests::free_coast;
use BuildingKind::{Catapult, Sawmill};

const TARGET_POST: Node = Node { x: 27, y: 14 };
const STONE: usize = Material::Stone as usize;

fn frontier(net: &mut Network, home: &mut Logistics, c: &mut Campaign) {
    c.rivals[0].on_map(net, |v, l, _| {
        staffed_site(v, l, TARGET_POST, Guardhouse);
    });
    staffed_site(net, home, Node { x: 9, y: 14 }, Sawmill);
    home.edit(net, 0, Edit::Begin(home.depot.flag, Kind::Land))
        .unwrap();
    for _ in 0..3 {
        home.edit(net, 0, Edit::Step(Direction::West)).unwrap();
    }
    c.borders(net, home);
    home.depot.stock.wares[Material::Board as usize] = 24;
    home.depot.stock.wares[STONE] = 28;
    home.depot.stock.workers[Job::Helper as usize] = 12;
    home.depot.stock.workers[Job::Builder as usize] = 2;
}

fn propose(net: &mut Network, l: &mut Logistics, c: &Campaign) -> Option<FlagId> {
    let front = c.opposition(net, l, 0);
    computer::Planner::default().review(
        net,
        l,
        c.posts(),
        c.alliance_row(0),
        &c.domain.captured,
        front,
    );
    l.buildings().find(|b| b.kind == Catapult).map(|b| b.flag)
}

#[test]
fn siege_investment_requires_sight_funding_crew_and_an_unprotected_target() {
    free_coast([12, 34], |net, home, c| {
        frontier(net, home, c);
        let trial = |c: &Campaign, stock: u16, helpers: u16| {
            let mut l = home.clone();
            l.depot.stock.wares[STONE] = stock;
            l.depot.stock.workers[Job::Helper as usize] = helpers;
            propose(&mut Network::from_queries(net.queries()), &mut l, c)
        };
        assert!(trial(c, 28, 12).is_some());
        assert!(trial(c, 10, 12).is_none());
        assert!(trial(c, 28, 2).is_none());
        c.free.as_mut().unwrap().explore = true;
        assert!(!c.seen(TARGET_POST));
        assert!(trial(c, 28, 12).is_none());
        c.free.as_mut().unwrap().explore = false;
        Arc::make_mut(&mut c.spec).actors[0].allies = 2;
        assert!(trial(c, 28, 12).is_none());
        Arc::make_mut(&mut c.spec).actors[0].allies = 0;
        c.free = None;
        assert!(trial(c, 28, 12).is_none());
    });
}

#[test]
fn planned_catapult_gets_a_road_crew_and_real_ammunition_across_reload() {
    free_coast([12, 34], |net, home, c| {
        frontier(net, home, c);
        let f = propose(net, home, c).unwrap();
        let gun = home.building(f).unwrap();
        assert!(!gun.staffed());
        assert!(distance(net.base.world, gun.position, TARGET_POST) <= CATAPULT_RANGE as i32);
        assert_eq!(net.walk_component(home.depot.flag), net.walk_component(f));
        c.sync_occupancy(net, home);
        let mut run = Replay::prepared(Network::from_queries(net.queries()), home.clone(), 1234)
            .with_test_campaign(c.clone());
        let mut twin = restore(&run);
        let mut fired = false;
        for _ in 0..8000 {
            assert_eq!(run.step(), twin.step());
            let l = run.logistics().unwrap();
            if !fired && l.production_stats().used[STONE] > 0 {
                let b = l.building(f).unwrap();
                assert!(b.staffed());
                assert_eq!(l.resident(b), Some(Job::Helper));
                assert_eq!(l.economy().stones_used, 2);
                assert!(l.depot.stock.wares[STONE] <= 25);
                fired = true;
                twin = restore(&run);
            }
            if run.campaign().unwrap().casualties(1) == Some(1) {
                break;
            }
        }
        assert!(fired);
        assert_eq!(run.campaign().unwrap().casualties(1), Some(1));
        assert!(run.checkpoint() == twin.checkpoint());
    });
}

#[test]
fn gun_stops_for_shortage_or_new_ally_in_range_and_resumes_without_a_duplicate() {
    free_coast([12, 34, 53], |net, home, c| {
        frontier(net, home, c);
        let f = staffed_site(net, home, Node { x: 16, y: 14 }, Catapult);
        home.depot.stock.wares[STONE] = 3;
        propose(net, home, c);
        assert!(!home.management().producing(f));
        home.depot.stock.wares[STONE] = 30;
        propose(net, home, c);
        assert!(home.management().producing(f));
        Arc::make_mut(&mut c.spec).actors[0].allies = 2;
        propose(net, home, c);
        assert!(!home.management().producing(f));
        assert_eq!(home.buildings().filter(|b| b.kind == Catapult).count(), 1);
    });
}

#[test]
fn dispatch_holds_fire_while_generals_take_the_weakened_post() {
    free_coast([12, 34], |net, home, c| {
        front(net, home, c, Guardhouse);
        c.free.as_mut().unwrap().explore = true;
        c.rivals[0]
            .economy
            .works
            .revealed
            .remove(&home.depot.position);
        let gate = c.rivals[0].on_map(net, |v, l, _| {
            staffed_site(v, l, Node { x: 28, y: 11 }, Catapult)
        });
        c.military.posts.ranks.insert(TARGET, vec![0]);
        assert!(c.siege_impact(net, home, 1, TARGET));
        c.plan_attack(net, home, 1, &mut GameplayRng::new(1));
        assert!(!c.armies().is_empty());
        assert!(c
            .armies()
            .iter()
            .all(|b| b.rank == GENERAL && b.target == TARGET));
        assert!(!c.rivals[0].economy.management().producing(gate));
    });
}

#[test]
fn returning_front_does_not_spend_the_same_ammunition_twice() {
    free_coast([12, 34], |net, home, c| {
        c.rivals[0].on_map(net, |v, l, _| {
            staffed_site(v, l, TARGET_POST, Guardhouse);
        });
        let old = staffed_site(net, home, Node { x: 15, y: 14 }, Catapult);
        let new = staffed_site(net, home, Node { x: 18, y: 14 }, Catapult);
        for (start, steps) in [(home.depot.flag, 3), (old, 3)] {
            home.edit(net, 0, Edit::Begin(start, Kind::Land)).unwrap();
            for _ in 0..steps {
                home.edit(net, 0, Edit::Step(Direction::East)).unwrap();
            }
        }
        c.borders(net, home);
        for gun in [old, new] {
            assert_eq!(net.walk_component(gun), net.walk_component(home.depot.flag));
            assert_eq!(home.building(gun).unwrap().deficit(Material::Stone), 4);
        }
        assert!(home.manage(0, Manage::Production(old, false)));
        // A restart needs two racks including its margin. The running
        // gun needs one of those racks for its own empty slots.
        let rack = u16::from(Catapult.capacity(Material::Stone));
        let reserve = u16::from(Fortress.cost(Material::Stone));
        home.depot.stock.wares[STONE] = reserve + 2 * rack;
        propose(net, home, c);
        assert!(!home.management().producing(old));
        assert!(home.management().producing(new));
        home.depot.stock.wares[STONE] += rack;
        propose(net, home, c);
        assert!(home.management().producing(old));
        assert!(home.management().producing(new));
    });
}

#[test]
fn occupation_risk_requires_a_known_gun_within_actual_range() {
    free_coast([12, 34], |net, home, c| {
        let at = Node { x: 15, y: 14 };
        let gun = c.rivals[0].on_map(net, |v, l, _| {
            l.found_site(v, 1, TARGET_POST, Catapult).unwrap()
        });
        let risk = |c: &Campaign, at| {
            Front {
                campaign: c,
                net,
                home,
                army: home,
                policy: None,
            }
            .siege_risk(at, 1)
        };
        c.free.as_mut().unwrap().explore = true;
        assert_eq!(risk(c, at), 0);
        c.domain.seen.insert(TARGET_POST);
        assert_eq!(risk(c, at), 40);
        let b = c.rivals[0].economy.works.buildings.get_mut(&gun).unwrap();
        b.stage = Stage::Ready;
        assert_eq!(risk(c, at), 80);
        assert_eq!(risk(c, Node { x: 14, y: 14 }), 0);
        c.rivals[0]
            .economy
            .works
            .buildings
            .get_mut(&gun)
            .unwrap()
            .stock[STONE] = 4;
        assert_eq!(risk(c, at), 80);
    });
}
