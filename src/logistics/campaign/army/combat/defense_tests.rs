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
use BuildingKind::{Fortress, Guardhouse, Watchtower};

const ORIGIN: Node = Node { x: 19, y: 14 };
const TARGET: Node = Node { x: 27, y: 14 };
const NEAR: Node = Node { x: 29, y: 19 };

fn post(
    net: &mut Network,
    home: &mut Logistics,
    c: &mut Campaign,
    side: u8,
    at: Node,
    kind: BuildingKind,
    ranks: &[u8],
) {
    if side == 0 {
        staffed_site(net, home, at, kind);
    } else {
        c.rivals[side as usize - 1].on_map(net, |v, l, _| staffed_site(v, l, at, kind));
    }
    if !ranks.is_empty() {
        c.military.posts.ranks.insert(at, ranks.to_vec());
    }
}

fn total(home: &Logistics, c: &Campaign) -> Vec<u32> {
    std::iter::once(home)
        .chain(c.opponents())
        .map(|army| {
            let o = Overview::count(home, army, Some(c));
            Job::RANKS
                .iter()
                .map(|j| o.workers[*j as usize])
                .sum::<u32>()
                + c.casualties(army.depot.owner as usize).unwrap()
        })
        .collect()
}

fn settings(army: &mut Logistics, max: bool, strong: bool) {
    for _ in 0..4 {
        assert!(army.manage(army.depot.owner, Manage::Military(2, max)));
        assert!(army.manage(army.depot.owner, Manage::Military(1, strong)));
    }
    assert_eq!(army.management().military(2), if max { 100 } else { 0 });
}

#[test]
fn every_matchup_uses_the_targets_defense_percentage_and_rank_preference() {
    for (positions, attacker, defender) in [
        ([12, 34, 53], 0, 1),
        ([34, 12, 53], 1, 0),
        ([53, 12, 34], 1, 2),
    ] {
        for kind in [Guardhouse, Watchtower, Fortress] {
            for max in [false, true] {
                settlements(positions, |net, l, c| {
                    let strong = kind != Watchtower;
                    post(net, l, c, attacker, ORIGIN, Guardhouse, &[0, 0]);
                    post(net, l, c, defender, TARGET, kind, &[4]);
                    c.borders(net, l);
                    for army in
                        std::iter::once(&mut *l).chain(c.rivals.iter_mut().map(|r| &mut r.economy))
                    {
                        let ours = army.depot.owner == defender;
                        settings(army, max == ours, strong == ours);
                    }
                    let before = total(l, c);
                    if attacker == 0 {
                        c.command(Order::Attack(TARGET), net, l).unwrap();
                    } else {
                        c.launch(net, l, attacker, TARGET).unwrap();
                    }
                    let mut rng = GameplayRng::new(1 << 16);
                    let mut field = false;
                    let mut door = false;
                    for _ in 0..2500 {
                        c.war(net, l, 2, &mut rng);
                        assert_eq!(total(l, c), before);
                        assert!(c.alarms.valid(net.base.world, c.armies()));
                        if let Some((owner, rank, _)) = c.defenders().next() {
                            assert!(max);
                            assert_eq!((owner, rank), (defender, if strong { 4 } else { 0 }));
                            assert_eq!(c.posts().field.sources[&TARGET], TARGET);
                            assert_eq!(c.reserves(TARGET), 0);
                            assert_eq!(c.posts().committed(defender, TARGET), 2);
                        }
                        if let Some(duel) = c.combat.duels.get(&TARGET) {
                            field |= duel.field;
                            door |= !duel.field && duel.pose == Pose::Emerge;
                        }
                        if c.armies().is_empty() && c.posts().field.returning.is_empty() {
                            break;
                        }
                    }
                    assert_eq!(field, max);
                    assert!(door || (field && c.casualties(defender as usize) == Some(0)));
                    assert!(c.armies().is_empty() && c.alarms.0.is_empty());
                    assert!(c.posts().field == FieldDefense::default());
                });
            }
        }
    }
}

fn approach(attacker: u8, defender: u8, target: Node) -> Battle {
    let gate = target.adjacent(Direction::SouthEast);
    let at = gate.adjacent(Direction::West);
    Battle {
        attacker,
        defender,
        target,
        origin: ORIGIN,
        rank: 0,
        march: Journey::new(at, VecDeque::from([gate])),
        attack_hp: 3,
        defense_hp: 0,
        next_attack: true,
    }
}

#[test]
fn minimum_accepts_only_gold_zero_and_never_rerolls_a_decline() {
    for roll in [0, 1, 100, 101] {
        synthetic(|net, l, c| {
            post(net, l, c, 1, TARGET, Guardhouse, &[3]);
            c.borders(net, l);
            settings(&mut c.rivals[0].economy, false, true);
            let mut rng = GameplayRng::new(roll << 16);
            c.military.battles.push(approach(0, 1, TARGET));
            c.war(net, l, 2, &mut rng);
            let accepts = roll % 101 == 0;
            assert_eq!(c.defenders().count(), usize::from(accepts));
            let after = rng;
            for _ in 0..16 {
                c.war(net, l, 2, &mut rng);
            }
            assert_eq!(after, rng);
            assert_eq!(c.combat.gate_defender(TARGET), (!accepts).then_some(3));
        });
    }
}

#[test]
fn simultaneous_alarms_cannot_reuse_a_gate_fighter_or_the_last_soldier_inside() {
    synthetic(|net, l, c| {
        post(net, l, c, 1, TARGET, Guardhouse, &[]);
        post(net, l, c, 1, NEAR, Watchtower, &[3, 4]);
        let hq = c.rivals[0].economy.depot.position;
        c.borders(net, l);
        let mut gate = approach(0, 1, NEAR);
        gate.march = Journey::new(NEAR.adjacent(Direction::SouthEast), VecDeque::new());
        c.military.battles = vec![gate, approach(0, 1, TARGET), approach(0, 1, hq)];
        c.alarms.0.insert(NEAR, None);
        let mut rng = GameplayRng::new(53);
        let before = total(l, c);
        c.war(net, l, 2, &mut rng);
        assert_eq!(c.combat.gate_defender(NEAR), Some(4));
        assert_eq!(c.defenders().count(), 1);
        assert_eq!(c.defenders().next().unwrap().1, 3);
        assert_eq!(c.posts().field.sources[&TARGET], NEAR);
        assert_eq!(c.alarms.0[&hq], None);
        let rival = &c.rivals[0].economy;
        assert_eq!(
            rival.garrison_inside(rival.building_at(NEAR).unwrap(), Some(c)),
            1
        );
        assert_eq!(total(l, c), before);
        assert!(c.siege_impact(net, l, 0, TARGET));
        assert_eq!(c.posts().field.returning[0].destination, NEAR);
        assert_eq!(total(l, c), before);
        assert!(c.siege_impact(net, l, 0, NEAR));
        assert!(c.posts().field.returning.is_empty());
        assert!(c.rivals[0]
            .economy
            .workers()
            .any(|w| w.job == Job::Officer && w.duty == Duty::Returning));
        assert_eq!(total(l, c), before);
    });
}

fn reload<'a>(run: &Replay<'a>) -> Replay<'a> {
    let bytes = Save::capture(run, "synthetic.WLD", Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    assert_eq!(u16::from_le_bytes([bytes[8], bytes[9]]), 19);
    let copy = Save::decode(&bytes).unwrap().resume(run).unwrap();
    assert!(run.checkpoint() == copy.checkpoint());
    copy
}

#[test]
fn reaching_the_gate_first_neither_inherits_nor_repeats_another_soldiers_alarm() {
    synthetic(|net, l, c| {
        post(net, l, c, 1, TARGET, Guardhouse, &[0, 4]);
        c.borders(net, l);
        let slow = approach(0, 1, TARGET);
        let mut fast = slow.clone();
        let gate = TARGET.adjacent(Direction::SouthEast);
        fast.march = Journey::new(gate, VecDeque::new());
        c.military.battles = vec![slow, fast];
        // The slow soldier's alarm was declined before the other arrived.
        c.alarms.0.insert(TARGET, None);
        c.engagements(net, l, &mut GameplayRng::new(1 << 16));
        assert_eq!(c.armies()[0].position(), gate);
        assert_eq!(c.defenders().next().unwrap().1, 4);
        assert!(c.posts().field.displaced.contains(&TARGET));

        let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 1234)
            .with_test_campaign(c.clone());
        let mut twin = reload(&run);
        for _ in 0..1000 {
            assert_eq!(run.step(), twin.step());
            if run.campaign().unwrap().armies().len() == 1 {
                break;
            }
        }
        let c = run.campaign().unwrap();
        assert_eq!(c.casualties(0), Some(1));
        assert!(c.posts().field.displaced.is_empty());
        assert_eq!(c.alarms.0.get(&TARGET), Some(&None));
        for _ in 0..17 {
            assert_eq!(run.step(), twin.step());
            assert_eq!(run.campaign().unwrap().defenders().count(), 0);
        }
        assert!(run
            .campaign()
            .unwrap()
            .combat
            .gate_defender(TARGET)
            .is_some());
        assert!(run.checkpoint() == twin.checkpoint());
    });
}

#[test]
fn a_return_must_use_the_gate_and_have_a_reserved_place() {
    synthetic(|net, l, c| {
        post(net, l, c, 1, TARGET, Guardhouse, &[0]);
        c.borders(net, l);
        let w = net.base.world;
        let gate = TARGET.adjacent(Direction::SouthEast);
        let trip = Journey::new(gate, VecDeque::from([TARGET]));
        let homebound = Reinforcement {
            rank: 4,
            side: 1,
            destination: TARGET,
            trip,
        };
        c.military.posts.field.returning.push(homebound.clone());
        assert!(c.validate_defense(w, l).is_ok());
        c.military.posts.field.returning[0].trip.at = TARGET.adjacent(Direction::West);
        assert!(c.validate_defense(w, l).is_err());
        c.military.posts.field.returning[0].trip.at = gate;
        c.military.posts.field.returning.push(homebound);
        assert!(c.validate_defense(w, l).is_err());
        c.military.posts.field.returning.pop();
        c.casualty(l, 1, TARGET, 0);
        c.casualty(l, 1, TARGET, 0);
        let army = &mut c.rivals[0].economy;
        let f = army.building_at(TARGET).unwrap().flag;
        army.works.buildings.get_mut(&f).unwrap().blocked = Some(Blocker::NoPath);
        for _ in 0..17 {
            c.rivals[0].on_map(net, |v, army, _| c.military.posts.march_defenders(v, army));
            assert!(c.validate_defense(w, l).is_ok());
        }
        let army = &c.rivals[0].economy;
        let post = army.building_at(TARGET).unwrap();
        assert_eq!(army.resident(post), Some(Job::General));
        assert!(post.fully_trained && post.blocked.is_none());
    });
}

#[test]
fn rival_support_survives_reload_on_approach_in_combat_and_on_the_walk_home() {
    settlements([53, 12, 34], |net, l, c| {
        post(net, l, c, 2, TARGET, Guardhouse, &[]);
        post(net, l, c, 2, NEAR, Fortress, &[4]);
        c.borders(net, l);
        c.military.battles.push(approach(1, 2, TARGET));
        let before = total(l, c);
        let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 1234)
            .with_test_campaign(c.clone());
        run.step();
        let mut twin = reload(&run);
        let mut checked = [false; 3];
        for _ in 0..1500 {
            assert_eq!(run.step(), twin.step());
            let session = run.campaign().unwrap();
            assert_eq!(total(run.logistics().unwrap(), session), before);
            let phase = match session.combat.duels.get(&TARGET) {
                Some(d) if d.pose == Pose::Ready => Some(0),
                Some(d) if d.pose == Pose::Fall => Some(1),
                _ if session
                    .posts()
                    .field
                    .returning
                    .first()
                    .is_some_and(|r| r.trip.wait > 0) =>
                {
                    Some(2)
                }
                _ => None,
            };
            if let Some(i) = phase {
                if !checked[i] {
                    assert!(twin.checkpoint() == run.checkpoint());
                    twin = reload(&run);
                    checked[i] = true;
                }
            }
            if session.armies().is_empty() && session.posts().field.returning.is_empty() {
                break;
            }
        }
        assert!(run.checkpoint() == twin.checkpoint());
        assert_eq!(checked, [true; 3]);
        let c = run.campaign().unwrap();
        assert_eq!(&c.military.fallen[..3], &[0, 1, 0]);
        assert_eq!(c.ranks(NEAR), [4]);
        assert!(c.ranks(TARGET).is_empty());
        assert!(c.alarms.0.is_empty());
    });
}

#[test]
fn captured_support_post_cannot_reclaim_an_interceptor_after_recapture() {
    synthetic(|net, l, c| {
        post(net, l, c, 1, TARGET, Guardhouse, &[]);
        post(net, l, c, 1, NEAR, Watchtower, &[4]);
        c.borders(net, l);
        c.military.battles.push(approach(0, 1, TARGET));
        let mut rng = GameplayRng::new(0);
        c.war(net, l, 2, &mut rng);
        assert_eq!(c.posts().field.sources[&TARGET], NEAR);
        for (old, new) in [(1, 0), (0, 1)] {
            c.casualty(l, old, NEAR, 0);
            c.transfer_post(net, l, NEAR, old, new, 0);
            c.borders(net, l);
            assert!(c.posts().field.sources.is_empty());
            assert_eq!(c.defenders().next().unwrap().0, 1);
        }
        let before = total(l, c);
        let at = c.defenders().next().unwrap().2.at;
        c.disband_column(net, l, TARGET);
        assert!(c.alarms.0.is_empty() && c.posts().field.returning.is_empty());
        assert_eq!(total(l, c), before);
        assert_eq!(c.reserves(NEAR), 0);
        assert!(c.rivals[0]
            .economy
            .workers()
            .any(|w| w.node == at && w.job == Job::General && w.duty == Duty::Returning));
    });
}

#[test]
fn old_alarm_without_a_source_resumes_and_recovers_on_its_own_map() {
    synthetic(|net, l, c| {
        let target = l.depot.position;
        c.military.battles.push(approach(1, 0, target));
        let at = c.armies()[0].position();
        c.alarms
            .0
            .insert(target, Some((4, Journey::new(at, VecDeque::new()))));
        let run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 42)
            .with_test_campaign(c.clone());
        let bytes = Save::capture(&run, "synthetic.WLD", Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        assert!(u16::from_le_bytes([bytes[8], bytes[9]]) <= 18);
        let mut copy = Save::decode(&bytes).unwrap().resume(&run).unwrap();
        assert!(copy.checkpoint() == run.checkpoint());
        copy.automate_home(|c, net, l, _| {
            c.disband_column(net, l, target);
            assert!(l
                .workers()
                .any(|w| w.job == Job::General && w.node == at && w.duty == Duty::Returning));
            assert!(c.alarms.0.is_empty());
        });
    });
}

#[test]
fn a_rival_alarm_belongs_to_the_lead_attacker_and_its_own_source() {
    synthetic(|net, l, c| {
        post(net, l, c, 1, TARGET, Guardhouse, &[4]);
        c.borders(net, l);
        c.military.battles.push(approach(0, 1, TARGET));
        c.war(net, l, 2, &mut GameplayRng::new(0));
        c.military.battles.push(approach(0, 1, TARGET));
        let w = net.base.world;
        assert!(c.alarms.valid(w, c.armies()));
        assert!(c.validate_defense(w, l).is_ok());
        c.military.battles[0].march.at = ORIGIN;
        assert!(!c.alarms.valid(w, c.armies()));
        c.military
            .posts
            .field
            .sources
            .insert(TARGET, l.depot.position);
        assert!(c.validate_defense(w, l).is_err());
    });
}

#[test]
#[ignore = "requires German Gold game files"]
fn two_computers_defend_captured_guardhouses_on_tor_an_tor() {
    use crate::{assets::Map, world::WorldRules};
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut setup = FreeConfig::default();
    setup.reset_roster(3);
    setup.leaders[..3].copy_from_slice(&[0, 9, 6]);
    setup.explore = false;
    let rules = WorldRules::load(&root).unwrap();
    let name = "DATA/MAPS4/KARTE10.WLD";
    let mut map = Map::load(&root.join(name)).unwrap();
    let mut run = Replay::mission(
        &mut map.world,
        &rules,
        setup.mission(&root, name).unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1 << 16,
    )
    .unwrap();
    let a = Node { x: 20, y: 25 };
    let b = Node { x: 28, y: 19 };
    run.automate_home(|c, net, l, _| {
        for at in [a, b] {
            post(net, l, c, 0, at, Guardhouse, &[]);
        }
        c.borders(net, l);
        for (at, owner) in [(a, 1), (b, 2)] {
            c.casualty(l, 0, at, 0);
            l.depot.stock.workers[Job::Private as usize] -= 1;
            c.transfer_post(net, l, at, 0, owner, 0);
            c.military.posts.ranks.insert(at, vec![0, 0]);
            c.rivals[owner as usize - 1].economy.depot.stock.workers[Job::Private as usize] -= 3;
        }
        c.borders(net, l);
        c.launch(net, l, 1, b).unwrap();
        c.launch(net, l, 2, a).unwrap();
    });
    for _ in 0..64 {
        run.step();
        if run.campaign().unwrap().defenders().count() == 2 {
            break;
        }
    }
    let campaign = run.campaign().unwrap();
    assert_eq!(
        campaign
            .defenders()
            .map(|(side, _, _)| side)
            .collect::<BTreeSet<_>>(),
        BTreeSet::from([1, 2])
    );
    assert_eq!(
        campaign.posts().field.sources,
        BTreeMap::from([(a, a), (b, b)])
    );
    let bytes = Save::capture(&run, name, Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let mut twin = Save::decode(&bytes).unwrap().resume(&run).unwrap();
    assert!(twin.checkpoint() == run.checkpoint());
    if let Some(dir) = std::env::var_os("S2_DEFENSE_DIR") {
        use std::io::Write;
        std::fs::File::create_new(std::path::PathBuf::from(dir).join("interception.s2rs"))
            .unwrap()
            .write_all(&bytes)
            .unwrap();
    }
    let mut paired = BTreeSet::new();
    for _ in 0..1400 {
        assert_eq!(run.step(), twin.step());
        let c = run.campaign().unwrap();
        for (&at, d) in &c.combat.duels {
            if d.field {
                paired.insert(at);
            }
        }
        if c.armies().is_empty() && c.posts().field.returning.is_empty() {
            break;
        }
    }
    assert_eq!(paired, BTreeSet::from([a, b]));
    assert!(run.campaign().unwrap().armies().is_empty());
    assert!(twin.checkpoint() == run.checkpoint());
}
