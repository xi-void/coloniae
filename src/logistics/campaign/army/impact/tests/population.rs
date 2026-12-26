//! Distinguish the numbered resident from rank-only reserves, reinforcements
//! still on the road, and workers recovering after the post is lost.
use super::*;
use BuildingKind::{Barracks, Catapult, Fortress, Guardhouse};

const COIN: usize = Material::Coin as usize;
const STONE: usize = Material::Stone as usize;

fn arm(net: &mut Network, l: &mut Logistics, at: Node) {
    let f = staffed_site(net, l, at, Catapult);
    l.works.buildings.get_mut(&f).unwrap().stock[STONE] = 1;
    l.works.index(f);
}

fn post(net: &mut Network, l: &mut Logistics, at: Node, kind: BuildingKind, rank: Job) -> WorkerId {
    let f = staffed_site(net, l, at, kind);
    let b = l.works.buildings.get_mut(&f).unwrap();
    b.stock[COIN] = kind.capacity(Material::Coin);
    let id = b.assigned.unwrap();
    l.workers.get_mut(&id).unwrap().job = rank;
    l.works.index(f);
    id
}

fn resume<'a>(run: &Replay<'a>) -> Replay<'a> {
    let bytes = Save::capture(run, "synthetic.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    assert_eq!(u16::from_le_bytes(bytes[8..10].try_into().unwrap()), 16);
    let restored = Save::decode(&bytes).unwrap().resume(run).unwrap();
    assert!(run.checkpoint() == restored.checkpoint());
    restored
}

fn population(home: &Logistics, army: &Logistics, c: &Campaign) -> [u32; 5] {
    let all = Overview::count(home, army, Some(c));
    Job::RANKS.map(|job| all.workers[job as usize])
}

#[test]
fn last_private_or_general_dies_once_and_never_evacuates_even_after_restore() {
    for (kind, rank, guns) in [(Barracks, Job::Private, 2), (Guardhouse, Job::General, 1)] {
        synthetic(|net, l, c| {
            allies(c);
            for at in [HOME, Node { x: 17, y: 17 }].into_iter().take(guns) {
                arm(net, l, at);
            }
            let id = c.rivals[0].on_map(net, |v, e, _| post(v, e, OTHER, kind, rank));
            c.borders(net, l);
            let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 0)
                .with_test_campaign(c.clone());
            for _ in 0..113 {
                run.step();
            }
            let session = run.campaign().unwrap();
            let e = &session.rivals[0].economy;
            assert_eq!(
                session
                    .projectiles(113)
                    .filter(|s| s.1 == OTHER && s.3 == 47)
                    .count(),
                guns
            );
            assert_eq!(e.building_at(OTHER).unwrap().assigned, Some(id));
            assert_eq!(e.workers[&id].job, rank);
            let mut expected = Overview::count(run.logistics().unwrap(), e, Some(session));
            assert_eq!(expected.workers[rank as usize], 1);
            expected.workers[rank as usize] -= 1;
            expected.buildings[kind as usize] -= 1;
            let coins = u32::from(kind.capacity(Material::Coin));
            expected.wares[COIN] -= coins;
            let mut twin = resume(&run);
            for tick in 114..=480 {
                assert_eq!(run.step(), twin.step());
                let c = run.campaign().unwrap();
                let e = &c.rivals[0].economy;
                let l = run.logistics().unwrap();
                assert!(c.allied(0, 1) && c.allied(1, 0));
                assert_eq!(c.casualties(1), Some(1));
                assert_eq!(c.casualties(0), Some(0));
                assert!(!e.workers.contains_key(&id));
                assert!(e.building_at(OTHER).is_none());
                assert!(!c.posts().ranks.contains_key(&OTHER));
                assert_eq!(population(l, e, c), [0; 5]);
                assert_eq!(e.demolition_losses()[COIN], u64::from(coins));
                assert_eq!(l.production_stats().used[STONE], guns as u64);
                if tick == 114 {
                    assert_eq!(Overview::count(l, e, Some(c)), expected);
                    assert!(matches!(
                        Remains::read(run.network().queries().object(OTHER)),
                        Some(Remains::Fire { .. })
                    ));
                    assert!(run.checkpoint() == twin.checkpoint());
                    twin = resume(&twin);
                }
            }
            assert!(run.checkpoint() == twin.checkpoint());
        });
    }
}

#[test]
fn full_fortress_loses_one_weakest_rank_per_hit_and_no_soldier_returns_to_stock() {
    synthetic(|net, l, c| {
        allies(c);
        let resident = post(net, l, HOME, Fortress, Job::Private);
        c.military
            .posts
            .ranks
            .insert(HOME, vec![2, 1, 4, 0, 3, 1, 2, 4]);
        c.borders(net, l);
        let mut living = [2, 2, 2, 1, 2];
        assert_eq!(population(l, l, c), living);
        let before = l.depot.stock.clone();
        let mut replacement = None;
        for (i, rank) in [0, 0, 1, 1, 2, 2, 3, 4, 4].into_iter().enumerate() {
            assert!(c.siege_impact(net, l, 1, HOME));
            c.borders(net, l);
            living[rank] -= 1;
            assert_eq!(population(l, l, c), living);
            assert_eq!(c.casualties(0), Some((i + 1) as u32));
            assert!(c.allied(0, 1) && c.allied(1, 0));
            assert_eq!(l.depot.stock, before);
            if i < 8 {
                let b = l.building_at(HOME).unwrap();
                assert_eq!(l.stationed(b, c.ranks(HOME)), living.map(|n| n as usize));
                assert_eq!(b.stock[COIN], 6);
                assert_eq!(l.demolition_losses()[COIN], 0);
                let id = b.assigned.unwrap();
                if i == 0 {
                    // A tied reserve has no WorkerId. The resident survives.
                    assert_eq!(id, resident);
                } else {
                    assert!(!l.workers.contains_key(&resident));
                    assert_eq!(id, *replacement.get_or_insert(id));
                    assert_eq!(l.workers[&id].job, Job::General);
                }
            }
        }
        assert!(l.building_at(HOME).is_none() && !l.workers.contains_key(&replacement.unwrap()));
        assert_eq!(l.demolition_losses()[COIN], 6);
        assert_eq!(population(l, l, c), [0; 5]);
        assert!(!c.siege_impact(net, l, 1, HOME));
        assert_eq!(c.casualties(0), Some(9));
        continue_from_fire(net, l, c);
    });
}

#[test]
fn a_general_on_the_last_step_can_recover_but_the_dead_private_cannot() {
    for early in [false, true] {
        synthetic(|net, l, c| {
            allies(c);
            let at = Node { x: 17, y: 14 };
            let id = post(net, l, at, Barracks, Job::Private);
            c.rivals[0].on_map(net, |v, e, _| arm(v, e, OTHER));
            c.borders(net, l);
            l.edit(net, 0, Edit::Begin(l.depot.flag, Kind::Land))
                .unwrap();
            for _ in 0..5 {
                l.edit(net, 0, Edit::Step(Direction::East)).unwrap();
            }
            l.depot.stock.workers[Job::General as usize] = 1;
            if early {
                c.reinforce(net, l);
            }
            let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 0)
                .with_test_campaign(c.clone());
            for _ in 0..113 {
                run.step();
            }
            let session = run.campaign().unwrap();
            let l = run.logistics().unwrap();
            assert_eq!(population(l, l, session), [1, 0, 0, 0, 1]);
            assert_eq!(session.reserves(at), usize::from(early));
            if !early {
                let relief = &session.posts().inbound[0];
                assert_eq!((relief.trip.at, relief.trip.wait, relief.rank), (at, 9, 4));
            }
            let mut twin = resume(&run);
            for tick in 114..=440 {
                assert_eq!(run.step(), twin.step());
                let session = run.campaign().unwrap();
                let l = run.logistics().unwrap();
                assert!(session.allied(0, 1) && session.allied(1, 0));
                assert_eq!(session.casualties(0), Some(1));
                assert!(!l.workers.contains_key(&id));
                assert_eq!(population(l, l, session), [0, 0, 0, 0, 1]);
                assert!(session.posts().inbound.is_empty());
                assert_eq!(l.building_at(at).is_some(), early);
                if !early && tick <= 122 {
                    let general = l.workers().find(|w| w.job == Job::General).unwrap();
                    let step = (tick < 122).then(|| Motion {
                        from: run.world().neighbour(at, Direction::SouthEast),
                        direction: Direction::NorthWest,
                        remaining: (122 - tick) as u8 * 16,
                        speed: 16,
                    });
                    assert_eq!(general.motion, step);
                }
                if tick == 114 {
                    let general = l.workers().find(|w| w.job == Job::General).unwrap();
                    assert_eq!(general.node, at);
                    if early {
                        assert_eq!(l.building_at(at).unwrap().assigned, Some(general.id));
                    } else {
                        assert_eq!(general.duty, Duty::Returning);
                    }
                    assert!(run.checkpoint() == twin.checkpoint());
                    twin = resume(&twin);
                }
            }
            assert_eq!(
                run.logistics().unwrap().depot.stock.workers[Job::General as usize],
                u16::from(!early)
            );
            assert!(run.checkpoint() == twin.checkpoint());
        });
    }
}
