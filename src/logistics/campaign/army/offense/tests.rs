use super::*;
use crate::{
    logistics::campaign::{
        army::evacuation_tests::staffed_site,
        tests::{settlements, synthetic},
    },
    sim::replay::{
        save::{Save, Scenario},
        Replay,
    },
};
use BuildingKind::{Fortress, Guardhouse};

const TARGET: Node = Node { x: 19, y: 14 };
const POSTS: [Node; 2] = [Node { x: 27, y: 14 }, Node { x: 29, y: 19 }];

fn front(net: &mut Network, home: &mut Logistics, c: &mut Campaign, kind: BuildingKind) {
    staffed_site(net, home, TARGET, kind);
    c.rivals[0].on_map(net, |v, army, _| {
        for at in POSTS {
            staffed_site(v, army, at, Fortress);
            army.works.revealed.insert(at);
            army.works
                .revealed
                .extend(fields::nearby(v.base.world, at, 14));
        }
    });
    for at in POSTS {
        c.military.posts.ranks.insert(at, vec![4; 8]);
    }
    c.borders(net, home);
}

fn snapshot(run: &Replay) -> Vec<u8> {
    Save::capture(run, "synthetic.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap()
}

fn restore<'a>(run: &Replay<'a>) -> Replay<'a> {
    let bytes = snapshot(run);
    let restored = Save::decode(&bytes).unwrap().resume(run).unwrap();
    assert!(run.checkpoint() == restored.checkpoint());
    assert_eq!(snapshot(&restored), bytes);
    restored
}

#[test]
fn two_posts_take_a_weak_frontier_without_ordering_the_hq_guard() {
    synthetic(|net, home, c| {
        front(net, home, c, Guardhouse);
        let army = &mut c.rivals[0].economy;
        army.depot.stock.workers[Job::Private as usize] = 9;
        assert!(army.manage(1, Manage::Reserve(0, true)));
        let stock = army.depot.stock.clone();
        let held = army.management().reserve(0);
        assert!(held.0 > 0);
        let mut rng = GameplayRng::new(1234);
        c.plan_attack(net, home, 1, &mut rng);
        assert_eq!(c.armies().len(), 8);
        for at in POSTS {
            assert_eq!(c.armies().iter().filter(|b| b.origin == at).count(), 4);
            assert_eq!(c.reserves(at), 4);
        }
        assert!(c
            .armies()
            .iter()
            .all(|b| b.target == TARGET && b.rank == 4 && b.position() == b.origin));
        assert_eq!(stock, c.rivals[0].economy.depot.stock);
        assert_eq!(held, c.rivals[0].economy.management().reserve(0));
        c.plan_attack(net, home, 1, &mut rng);
        assert_eq!(c.armies().len(), 8);
        let mut run = Replay::prepared(Network::from_queries(net.queries()), home.clone(), 1234)
            .with_test_campaign(c.clone());
        let mut copy = restore(&run);
        for _ in 0..4000 {
            assert_eq!(run.step(), copy.step());
            if run.campaign().unwrap().armies().is_empty() {
                break;
            }
        }
        assert!(run.checkpoint() == copy.checkpoint());
        assert_eq!(run.network().queries().owner(TARGET), Some(1));
        assert_eq!(run.campaign().unwrap().casualties(0), Some(1));
    });
}

#[test]
fn only_explored_cells_and_visible_pennants_change_the_order() {
    synthetic(|net, home, c| {
        front(net, home, c, Fortress);
        let mut unknown = c.clone();
        unknown.rivals[0].economy.works.revealed.remove(&TARGET);
        assert!(unknown.visible(TARGET)); // Human sight cannot substitute.
        let mut rng = GameplayRng::new(37);
        unknown.plan_attack(net, home, 1, &mut rng);
        assert!(unknown.armies().is_empty());
        assert_eq!(rng, GameplayRng::new(37));

        c.military.posts.ranks.insert(TARGET, vec![0; 3]);
        let mut twin = c.clone();
        twin.military.posts.ranks.insert(TARGET, vec![4; 8]);
        let mut other = home.clone();
        other.depot.stock.workers[Job::General as usize] = 80;
        // A hidden origin must not enter the rotation or consume a draw.
        twin.domain.origins.insert(Node { x: 5, y: 18 }, (0, 9));
        let mut twin_rng = rng;
        c.plan_attack(net, home, 1, &mut rng);
        twin.plan_attack(net, &mut other, 1, &mut twin_rng);
        assert!(!c.armies().is_empty());
        assert_eq!(c.armies(), twin.armies());
        assert_eq!(rng, twin_rng);
    });
}

#[test]
fn visible_infrastructure_adds_value_only_on_the_victims_land() {
    synthetic(|net, home, c| {
        front(net, home, c, Guardhouse);
        let at = Node { x: 16, y: 17 };
        let value = |c: &Campaign, net: &Network, home: &Logistics| {
            Front {
                campaign: c,
                net,
                home,
                army: &c.rivals[0].economy,
                policy: None,
            }
            .value(TARGET, 0)
        };
        let flag = net.base.world.neighbour(at, Direction::SouthEast);
        c.rivals[0].economy.works.revealed.remove(&at);
        c.rivals[0].economy.works.revealed.remove(&flag);
        let before = value(c, net, home);
        staffed_site(net, home, at, BuildingKind::Mint);
        assert_eq!(value(c, net, home), before);
        c.rivals[0].economy.works.revealed.insert(flag);
        assert_eq!(value(c, net, home), before + 1 + 6);
        c.rivals[0].economy.works.revealed.remove(&flag);
        c.rivals[0].economy.works.revealed.insert(at);
        assert!(value(c, net, home) > before + 1);
        net.state.claims.insert(at, 1);
        assert_eq!(value(c, net, home), before);
    });
}

#[test]
fn human_dispatch_releases_only_the_victim_and_its_direct_allies() {
    for linked in [false, true] {
        settlements([12, 34, 53], |net, home, c| {
            let rows = &mut Arc::make_mut(&mut c.spec).actors;
            rows[1].allies = if linked { 5 } else { 1 };
            rows[2].allies = 3; // Incoming link alone is insufficient.
            front(net, home, c, Guardhouse);
            c.military.posts.ranks.insert(TARGET, vec![4, 4]);
            let mut rng = GameplayRng::new(23);
            c.plan_attack(net, home, 1, &mut rng);
            assert!(c.armies().is_empty());
            assert!(c
                .command(Order::Sortie(POSTS[0], 2, true), net, home)
                .is_err());
            assert!(c.siege_impact(net, home, 0, POSTS[0]));
            c.plan_attack(net, home, 1, &mut rng);
            assert!(c.armies().is_empty() && c.allied(1, 0) && c.allied(2, 0));
            let original = Replay::prepared(
                Network {
                    base: net.base,
                    state: net.state.clone(),
                },
                home.clone(),
                23,
            )
            .with_test_campaign(c.clone());
            assert_ne!(snapshot(&original)[8], 20);
            c.command(Order::Attack(POSTS[0]), net, home).unwrap();
            assert!(!c.allied(1, 0));
            assert_eq!(c.allied(2, 0), !linked);
            assert!(c.allied(2, 1));
            assert_eq!(c.allied(1, 2), linked);
            let mut run = Replay::prepared(Network::from_queries(net.queries()), home.clone(), 23)
                .with_test_campaign(c.clone());
            let bytes = snapshot(&run);
            assert_eq!(bytes[8], 20);
            // An older writer would have saved the same live column
            // without the outer diplomacy record.
            let mut legacy = c.clone();
            legacy.broken_links = 0;
            let old = Replay::prepared(Network::from_queries(net.queries()), home.clone(), 23)
                .with_test_campaign(legacy);
            let migrated = Save::decode(&snapshot(&old))
                .unwrap()
                .resume(&original)
                .unwrap();
            assert_eq!(snapshot(&migrated), bytes);
            for mask in [0, 1, 128] {
                let mut corrupt = bytes.clone();
                corrupt[19] = mask;
                let checksum = crc32fast::hash(&corrupt[18..]);
                corrupt[14..18].copy_from_slice(&checksum.to_le_bytes());
                assert!(Save::decode(&corrupt).is_err());
            }
            let mut copy = Save::decode(&bytes).unwrap().resume(&original).unwrap();
            assert!(run.checkpoint() == copy.checkpoint());
            let mut retaliated = false;
            for _ in 0..1200 {
                assert_eq!(run.step(), copy.step());
                let session = run.campaign().unwrap();
                retaliated |= session
                    .armies()
                    .iter()
                    .any(|b| b.attacker == 1 && b.target == TARGET);
                assert!(session
                    .armies()
                    .iter()
                    .all(|b| b.origin != POSTS[0] || b.attacker != 1));
                if session.armies().is_empty() && retaliated {
                    break;
                }
            }
            assert!(retaliated);
            assert!(run.campaign().unwrap().armies().is_empty());
            assert!(run.checkpoint() == copy.checkpoint());
            let after = restore(&run);
            assert!(!after.campaign().unwrap().allied(1, 0));
            assert_eq!(after.campaign().unwrap().allied(2, 0), !linked);
            if linked {
                let mut bad = c.clone();
                bad.broken_links = 2;
                assert!(bad.restore_diplomacy().is_err());
            }
        });
    }
}

#[test]
fn a_treaty_record_cannot_authorize_its_own_first_attack() {
    settlements([12, 34, 53], |_, _, c| {
        let rows = &mut Arc::make_mut(&mut c.spec).actors;
        rows[0].allies = 2;
        rows[1].allies = 1;
        c.broken_links = 2;
        assert!(c.restore_diplomacy().is_err());
        // A legal attack on player two can release both directions.
        Arc::make_mut(&mut c.spec).actors[2].allies = 2;
        c.restore_diplomacy().unwrap();
        assert!(!c.allied(0, 1) && !c.allied(1, 0) && c.allied(2, 1));
    });
}

#[test]
fn distant_campaign_posts_leave_the_scout_at_home() {
    synthetic(|net, home, c| {
        let at = Node { x: 40, y: 14 };
        c.rivals[0].on_map(net, |v, army, _| {
            staffed_site(v, army, at, Guardhouse);
            army.works
                .revealed
                .extend(fields::nearby(v.base.world, at, 12));
            army.depot.stock.workers[Job::Scout as usize] = 1;
            army.edit(v, 1, Edit::Begin(army.depot.flag, Kind::Land))
                .unwrap();
            for _ in 0..6 {
                army.edit(v, 1, Edit::Step(Direction::East)).unwrap();
            }
        });
        c.borders(net, home);
        assert!(c.rivals[0].economy.field_orders.is_empty());
        // The same remote flag can explore in hostile Free Play.
        let mut free = FreeConfig::default();
        free.reset_roster(2);
        c.free = Some(free);
        c.scout_frontier(net, home, at, 1);
        assert_eq!(c.rivals[0].economy.field_orders.len(), 1);
    });
}

#[test]
fn the_scout_leaves_through_the_real_gate_and_reveals_only_its_owners_map() {
    synthetic(|net, home, c| {
        let at = Node { x: 28, y: 14 };
        c.rivals[0].on_map(net, |v, army, _| {
            staffed_site(v, army, at, Guardhouse);
            army.works
                .revealed
                .extend(fields::nearby(v.base.world, at, 12));
            army.works.revealed.insert(at);
            army.depot.stock.workers[Job::Scout as usize] = 1;
            army.depot.stock.wares[Material::Bow as usize] = 3;
            army.depot.stock.workers[HELPER] = 4;
            army.edit(v, 1, Edit::Begin(army.depot.flag, Kind::Land))
                .unwrap();
            for _ in 0..6 {
                army.edit(v, 1, Edit::Step(Direction::West)).unwrap();
            }
        });
        c.borders(net, home);
        let before = c.rivals[0].economy.works.revealed.len();
        let human = c.explored_count();
        assert_eq!(c.rivals[0].economy.field_orders.len(), 1);
        c.scout_frontier(net, home, at, 1);
        assert_eq!(c.rivals[0].economy.field_orders.len(), 1);
        let mut run = Replay::prepared(Network::from_queries(net.queries()), home.clone(), 42)
            .with_test_campaign(c.clone());
        let mut twin = restore(&run);
        let mut active = false;
        for _ in 0..16000 {
            assert_eq!(run.step(), twin.step());
            let session = run.campaign().unwrap();
            let rival = &session.rivals[0].economy;
            if !active && rival.works.revealed.len() > before {
                assert!(rival.expeditions().any(|e| e.job == Job::Scout));
                assert!(run.checkpoint() == twin.checkpoint());
                twin = restore(&run);
                active = true;
            }
            if active && rival.depot.stock.workers[Job::Scout as usize] > 0 {
                break;
            }
        }
        let session = run.campaign().unwrap();
        let rival = &session.rivals[0].economy;
        assert!(active && run.checkpoint() == twin.checkpoint());
        assert_eq!(rival.depot.stock.workers[Job::Scout as usize], 1);
        assert_eq!(rival.depot.stock.wares[Material::Bow as usize], 3);
        assert_eq!(session.explored_count(), human);
        assert!(rival.field_orders.is_empty());
    });
}

#[test]
fn scout_conversions_protect_hunters_lookouts_helpers_and_bows() {
    synthetic(|net, home, _| {
        use Material::{Board, Bow, Bread, Iron};
        let at = Node { x: 18, y: 14 };
        let f = home.found_site(net, 0, at, BuildingKind::Hunter).unwrap();
        home.edit(net, 0, Edit::Begin(home.depot.flag, Kind::Land))
            .unwrap();
        for _ in 0..6 {
            home.edit(net, 0, Edit::Step(Direction::East)).unwrap();
        }
        home.computer_scouts = true;
        home.depot.stock.workers[HELPER] = 8;
        home.depot.stock.wares[Bow as usize] = 2;
        assert_eq!(home.scout_source(net, f), Err(HireError::Unavailable));
        home.depot.stock.wares[Bread as usize] = 6;
        assert_eq!(home.scout_source(net, f), Ok(home.depot.flag));
        home.depot.stock.workers[HELPER] = 1;
        assert_eq!(home.scout_source(net, f), Err(HireError::Unavailable));
        home.depot.stock.workers[HELPER] = 8;
        home.depot.stock.workers[Job::Hunter as usize] = 1;
        home.depot.stock.wares[Bow as usize] = 1;
        assert_eq!(home.scout_source(net, f), Err(HireError::Unavailable));
        let shop = staffed_site(net, home, Node { x: 8, y: 14 }, BuildingKind::Metalworks);
        home.edit(net, 0, Edit::Begin(home.depot.flag, Kind::Land))
            .unwrap();
        for _ in 0..4 {
            home.edit(net, 0, Edit::Step(Direction::West)).unwrap();
        }
        for item in [Board, Iron] {
            home.works.buildings.get_mut(&shop).unwrap().stock[item as usize] = 1;
        }
        assert_eq!(home.scout_source(net, f), Ok(home.depot.flag));
        let flag = net.flag(f).unwrap().position;
        let mut pending = home.clone();
        pending.works.buildings.get_mut(&f).unwrap().kind = BuildingKind::Lookout;
        pending.depot.stock.workers[Job::Scout as usize] = 1;
        assert!(pending.scout_source(net, f).is_err());
        pending.depot.stock.workers[Job::Scout as usize] = 2;
        assert!(pending.scout_source(net, f).is_ok());
        home.expedition(net, flag, Job::Scout).unwrap();
        home.dispatch_field_orders(net);
        assert_eq!(home.depot.stock.workers[HELPER], 7);
        assert_eq!(home.depot.stock.wares[Bow as usize], 0);
        assert_eq!(home.production_stats().equipped[Bow as usize], 1);
        assert_eq!(home.expeditions().next().unwrap().job, Job::Scout);
    });
}

#[test]
#[ignore = "uses installed mission rows and leader profiles on a controlled frontier"]
fn roman_promises_and_attack_intervals_survive_a_hostile_human_order() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    for chapter in [2, 4, 6, 8, 9, 10] {
        let mission = Mission::load(&root, chapter).unwrap();
        // Keep a common reachable front. Only the script's pact graph and
        // installed attack profile are inputs to this isolated decision.
        settlements([12, 34, 53], |net, home, c| {
            for (dest, source) in Arc::make_mut(&mut c.spec)
                .actors
                .iter_mut()
                .zip(&mission.actors)
            {
                dest.allies = source.allies;
                dest.computer.clone_from(&source.computer);
            }
            front(net, home, c, Guardhouse);
            c.military.posts.ranks.insert(TARGET, vec![4, 4]);
            let mut rng = GameplayRng::new(54);
            let period = u64::from(mission.actors[1].computer.as_ref().unwrap().attack_tick);
            let protected = matches!(chapter, 2 | 4 | 10);
            assert_eq!(c.allied(1, 0), protected);
            let mut probe = c.clone();
            for round in 1..=period * 16 {
                home.tick = 40 * (round - 1) + 1;
                probe.plan_attack(net, home, 1, &mut rng);
                if !probe.armies().is_empty() {
                    assert_eq!(round % period, 0);
                    break;
                }
            }
            assert_eq!(probe.armies().is_empty(), protected, "Roman {chapter}");
            c.command(Order::Attack(POSTS[0]), net, home).unwrap();
            assert!(!c.allied(1, 0));
            assert!(!c.allied(2, 0));
            assert_eq!(c.allied(1, 2), matches!(chapter, 4 | 8 | 9 | 10));
            assert_eq!(c.allied(2, 1), c.allied(1, 2));
            for round in 1..=period * 16 {
                home.tick += 40;
                c.plan_attack(net, home, 1, &mut rng);
                if c.armies().iter().any(|b| b.attacker == 1) {
                    assert_eq!(round % period, 0);
                    return;
                }
            }
            panic!("Roman {chapter} did not attack after release");
        });
    }
}

#[test]
fn generals_are_a_hard_limit_even_on_a_weak_rank_order() {
    synthetic(|net, home, c| {
        front(net, home, c, Guardhouse);
        let mut rng = GameplayRng::new(1);
        for at in POSTS {
            c.military
                .posts
                .ranks
                .insert(at, vec![0, 0, 1, 1, 2, 2, 3, 3]);
        }
        c.rivals[0].economy.depot.stock.workers[Job::General as usize] = 20;
        c.plan_attack(net, home, 1, &mut rng);
        assert!(c.armies().is_empty() && c.offensives.is_empty());
        // A single eligible general cannot carry a column of officers.
        c.military.posts.ranks.get_mut(&POSTS[0]).unwrap()[7] = GENERAL;
        c.plan_attack(net, home, 1, &mut rng);
        assert!(c.armies().is_empty());
        let before = c.clone();
        assert_eq!(
            c.send(net, home, Issuer::Computer(1), TARGET, 2, false),
            Err("Insufficient generals")
        );
        assert!(before == *c);
        c.send(net, home, Issuer::Computer(1), TARGET, 1, false)
            .unwrap();
        assert_eq!(c.armies()[0].rank, GENERAL);
        assert_eq!(
            c.rivals[0].economy.depot.stock.workers[Job::General as usize],
            20
        );
        for at in POSTS {
            assert!(c.ranks(at).iter().all(|&rank| rank < GENERAL));
        }
    });
}

#[test]
fn a_mixed_front_sends_just_the_generals_and_remembers_across_versions() {
    synthetic(|net, home, c| {
        front(net, home, c, Guardhouse);
        for at in POSTS {
            c.military
                .posts
                .ranks
                .insert(at, vec![0, 0, 1, 1, 2, 3, 4, 4]);
        }
        c.plan_attack(net, home, 1, &mut GameplayRng::new(5));
        assert_eq!(c.armies().len(), 4);
        assert!(c.armies().iter().all(|b| b.rank == GENERAL));
        let replay = |session| {
            Replay::prepared(Network::from_queries(net.queries()), home.clone(), 5)
                .with_test_campaign(session)
        };
        let run = replay(c.clone());
        let data = snapshot(&run);
        assert_eq!(data[8], 21);
        restore(&run);
        let mut legacy = c.clone();
        legacy.offensives = Offensives::default();
        let old = replay(legacy);
        assert_ne!(snapshot(&old)[8], 21);
        assert!(restore(&old).campaign().unwrap().offensives.is_empty());
        for pos in [18, 19, 20, 21, 22] {
            let mut damaged = data.clone();
            damaged[pos] = u8::MAX;
            let checksum = crc32fast::hash(&damaged[18..]);
            damaged[14..18].copy_from_slice(&checksum.to_le_bytes());
            assert!(Save::decode(&damaged).is_err());
        }
    });
}

#[test]
fn trained_replacements_join_a_live_column_and_supply_the_conquest() {
    // The captured post and the supplied origin share a grid row.
    settlements([12, 33], |net, home, c| {
        front(net, home, c, Fortress);
        c.military
            .posts
            .ranks
            .insert(TARGET, vec![0, 0, 0, 0, 0, 0, 3, 3]);
        c.rivals[0].on_map(net, |v, army, _| {
            army.edit(v, 1, Edit::Begin(army.depot.flag, Kind::Land))
                .unwrap();
            for _ in 0..6 {
                army.edit(v, 1, Edit::Step(Direction::West)).unwrap();
            }
            army.depot.stock.workers[Job::General as usize] = 16;
            army.depot.stock.workers[HELPER] = 8;
        });
        c.sync_occupancy(net, home);
        let mut rng = GameplayRng::new(1234);
        c.plan_attack(net, home, 1, &mut rng);
        assert_eq!(c.armies().len(), 8);
        let mut run = Replay::prepared(Network::from_queries(net.queries()), home.clone(), 1234)
            .with_test_campaign(c.clone());
        let mut sent = 8;
        let mut supported = false;
        let mut captured = false;
        let mut twin = restore(&run);
        for _ in 0..9000 {
            assert_eq!(run.step(), twin.step());
            let session = run.campaign().unwrap();
            if !captured && session.domain.captured.get(&TARGET) == Some(&1) {
                captured = true;
                twin = restore(&run);
            }
            let committed = session.armies().len() + session.casualties(1).unwrap() as usize;
            if !captured && committed > sent {
                assert!(!supported);
                supported = true;
                assert!(session.casualties(0).unwrap() > 0);
                assert!(session
                    .armies()
                    .iter()
                    .all(|b| b.rank == GENERAL && b.target == TARGET));
                let at_home = session
                    .armies()
                    .iter()
                    .filter(|b| b.position() == b.origin)
                    .count();
                assert!(at_home >= 2);
                // The first follower may already have reached the exit.
                sent = committed;
                twin = restore(&run);
            }
            if captured && session.armies().is_empty() {
                let rival = &session.rivals[0];
                let post = rival.economy.building_at(TARGET).unwrap();
                if rival.topology.walk_component(post.flag)
                    == rival.topology.walk_component(rival.economy.depot.flag)
                    && rival.economy.garrison_inside(post, Some(session)) >= 3
                {
                    assert!(supported);
                    assert!(run.checkpoint() == twin.checkpoint());
                    restore(&run);
                    return;
                }
            }
        }
        panic!("no consolidated capture, sent {sent}, supported {supported}, captured {captured}");
    });
}

mod siege;
