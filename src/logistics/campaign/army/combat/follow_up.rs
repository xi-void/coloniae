use super::*;
use crate::{
    logistics::campaign::{army::evacuation_tests::staffed_site, tests::synthetic},
    sim::replay::{
        save::{Save, Scenario},
        Replay,
    },
};

fn soldiers(home: &Logistics, c: &Campaign) -> [u32; 5] {
    let totals = Overview::count(home, home, Some(c));
    Job::RANKS.map(|job| totals.workers[job as usize])
}

#[test]
fn a_replacement_can_join_an_ongoing_attack_only_after_reaching_the_post() {
    synthetic(|net, l, c| {
        let at = Node { x: 19, y: 14 };
        let target = Node { x: 27, y: 14 };
        staffed_site(net, l, at, BuildingKind::Guardhouse);
        c.rivals[0].on_map(net, |view, army, _| {
            staffed_site(view, army, target, BuildingKind::Guardhouse);
        });
        l.edit(net, 0, Edit::Begin(l.depot.flag, Kind::Land))
            .unwrap();
        for _ in 0..7 {
            l.edit(net, 0, Edit::Step(Direction::East)).unwrap();
        }
        l.depot.stock.workers[Job::Private as usize] = 12;
        c.military.posts.ranks.insert(at, vec![4, 4]);
        c.borders(net, l);
        let before = soldiers(l, c);
        c.command(Order::Attack(target), net, l).unwrap();
        let mut rng = GameplayRng::new(153);
        c.war(net, l, 12, &mut rng);
        assert_eq!(c.posts().travelling(0).count(), 1);
        assert_eq!(l.depot.stock.workers[Job::Private as usize], 11);
        assert_eq!(soldiers(l, c), before);
        assert_eq!(c.attackers(net, l, target), 0);
        assert!(c.command(Order::Attack(target), net, l).is_err());
        for _ in 0..300 {
            c.war(net, l, 2, &mut rng);
            if c.posts().travelling(0).next().is_none() && c.combat.gate_defender(target).is_some()
            {
                break;
            }
        }
        assert_eq!(c.military.fallen, [0; 7]);
        assert_eq!(c.combat.gate_defender(target), Some(0));
        assert_eq!(c.attackers(net, l, target), 1);
        let lead = c.armies()[0].clone();
        let combat = c.combat.clone();
        c.command(Order::Sortie(target, 1, false), net, l).unwrap();
        assert_eq!(c.armies().len(), 2);
        assert_eq!(c.armies()[0], lead);
        assert_eq!(c.combat, combat);
        assert_eq!(c.armies()[1].position(), at);
        assert_eq!(c.armies()[1].rank, 0);
        assert_eq!(c.attackers(net, l, target), 0);

        // Save with the first attacker duelling and the second still marching.
        let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 153)
            .with_test_campaign(c.clone());
        let bytes = Save::capture(&run, "synthetic.WLD", Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        let mut restored = Save::decode(&bytes).unwrap().resume(&run).unwrap();
        assert!(run.checkpoint() == restored.checkpoint());
        for _ in 0..800 {
            assert_eq!(run.step(), restored.step());
            assert_eq!(
                soldiers(run.logistics().unwrap(), run.campaign().unwrap()),
                before
            );
            if run.campaign().unwrap().armies().is_empty() {
                break;
            }
        }
        assert!(run.checkpoint() == restored.checkpoint());
        let after = run.campaign().unwrap();
        assert!(after.armies().is_empty());
        assert_eq!(run.network().queries().owner(target), Some(0));
        assert_eq!(after.ranks(target), [0]);
        assert_eq!(after.casualties(1), Some(1));
        assert_eq!(after.casualties(0), Some(0));
        assert_eq!(
            after.attackers(run.network(), run.logistics().unwrap(), target),
            0
        );
    });
}

#[test]
fn interleaved_attacks_keep_marchers_grouped_by_target() {
    synthetic(|net, l, c| {
        let at = Node { x: 19, y: 14 };
        let a = Node { x: 27, y: 14 };
        let b = Node { x: 28, y: 19 };
        staffed_site(net, l, at, BuildingKind::Fortress);
        c.rivals[0].on_map(net, |view, army, _| {
            for target in [a, b] {
                staffed_site(view, army, target, BuildingKind::Guardhouse);
            }
        });
        c.military.posts.ranks.insert(at, vec![4; 8]);
        c.borders(net, l);
        c.command(Order::Attack(a), net, l).unwrap();
        assert_eq!(c.launch(net, l, 0, a), Err("Already under attack"));
        c.command(Order::Attack(b), net, l).unwrap();
        c.command(Order::Sortie(a, 2, false), net, l).unwrap();
        assert_eq!(
            c.armies().iter().map(|b| b.target).collect::<Vec<_>>(),
            [a, a, a, b]
        );
        assert_eq!(c.ranks(at).len(), 4);
    });
}

#[test]
fn a_post_cannot_send_or_train_its_gate_fighter_during_a_follow_up() {
    synthetic(|net, l, c| {
        let home = Node { x: 19, y: 14 };
        let other = Node { x: 27, y: 14 };
        let f = staffed_site(net, l, home, BuildingKind::Fortress);
        c.rivals[0].on_map(net, |v, army, _| {
            staffed_site(v, army, other, BuildingKind::Guardhouse);
        });
        c.military.posts.ranks.insert(home, vec![1, 1, 2, 3, 4]);
        c.military.posts.ranks.insert(other, vec![4, 4]);
        c.borders(net, l);
        c.command(Order::Attack(other), net, l).unwrap();
        c.launch(net, l, 1, home).unwrap();
        // Stage the counterattack at the door with no field interceptor.
        let gate = net.base.world.neighbour(home, Direction::SouthEast);
        c.military.battles[1].march = Journey::new(gate, VecDeque::new());
        c.alarms.0.insert(home, None);
        let mut rng = GameplayRng::new(1);
        c.engagements(net, l, &mut rng);
        assert_eq!(c.combat.gate_defender(home), Some(3));
        assert_eq!(l.garrison_inside(l.building(f).unwrap(), Some(c)), 4);
        // The duty slot in the quota already covers the gate defender.
        assert_eq!(c.attackers(net, l, other), 2);
        c.command(Order::Attack(other), net, l).unwrap();
        assert_eq!(c.armies()[1].rank, 2);
        assert_eq!(c.ranks(home), [1, 1, 3]);

        let post = l.works.buildings.get_mut(&f).unwrap();
        post.training = 21;
        post.stock[Material::Coin as usize] = 1;
        l.promote_garrisons(&mut c.military.posts.ranks, |at| c.combat.gate_defender(at));
        assert_eq!(
            l.stationed(l.building(f).unwrap(), c.ranks(home)),
            [0, 2, 1, 1, 0]
        );
        // Switching to weak defense mid-fight cannot kill a different rank.
        l.manage(0, Manage::Military(1, false));
        let duel = c.combat.duels.get_mut(&home).unwrap();
        duel.begin(Pose::Fall);
        duel.elapsed = Pose::Fall.duration() - 1;
        c.engagements(net, l, &mut rng);
        assert_eq!(c.casualties(0), Some(1));
        assert_eq!(
            l.stationed(l.building(f).unwrap(), c.ranks(home)),
            [0, 2, 1, 0, 0]
        );
    });
}

#[test]
fn reconnected_barracks_cannot_accept_both_a_follower_and_a_warehouse_soldier() {
    for dispatch_during_entry in [false, true] {
        synthetic(|net, l, c| {
            let at = Node { x: 18, y: 14 };
            staffed_site(net, l, at, BuildingKind::Barracks);
            c.borders(net, l);
            c.casualty(l, 0, at, 0);
            c.transfer_post(net, l, at, 0, 1, 3);
            c.borders(net, l);
            c.casualty(l, 1, at, 3);
            c.transfer_post(net, l, at, 1, 0, 2);
            c.borders(net, l);
            l.edit(net, 0, Edit::Begin(l.depot.flag, Kind::Land))
                .unwrap();
            for _ in 0..6 {
                l.edit(net, 0, Edit::Step(Direction::East)).unwrap();
            }
            l.depot.stock.workers[Job::Private as usize] = 1;
            let gate = net.base.world.neighbour(at, Direction::SouthEast);
            c.military.battles.push(Battle {
                attacker: 0,
                defender: 1,
                target: at,
                origin: l.depot.position,
                rank: 4,
                march: Journey::new(gate, VecDeque::new()),
                attack_hp: 7,
                defense_hp: 0,
                next_attack: true,
            });
            let before = soldiers(l, c);
            let mut rng = GameplayRng::new(123);
            if dispatch_during_entry {
                c.engagements(net, l, &mut rng);
                assert_eq!(c.combat.duels[&at].pose, Pose::Enter);
            }
            c.war(net, l, 12, &mut rng);
            assert_eq!(c.posts().travelling(0).count(), 1);
            for _ in 0..160 {
                c.war(net, l, 2, &mut rng);
                assert_eq!(soldiers(l, c), before);
                assert_eq!(c.posts().committed(0, at), 2);
            }
            assert!(c.armies().is_empty());
            assert_eq!(c.ranks(at), [0]);
            assert!(l
                .workers()
                .any(|w| w.job == Job::General && w.node == gate && w.duty == Duty::Returning));
        });
    }
}
