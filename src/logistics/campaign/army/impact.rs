//! A flying stone is bound to the landing tile. It carries no authority
//! to change treaties or take possession of what it strikes.
use super::*;
use crate::logistics::mail::Notice;
use crate::world::SMALL_STONES;

impl Posts {
    // On the entrance step the journey already points inside the post,
    // although this soldier hasn't joined its garrison. Keep that step
    // when the entrance vanishes. Soldiers still on the road use the
    // ordinary withdrawal path and its existing return schedule.
    fn recover_entrants(&mut self, net: &Network, l: &mut Logistics, at: Node) {
        self.inbound.retain(|r| {
            if r.destination != at || r.side != l.depot.owner || r.trip.at != at || r.trip.wait == 0
            {
                return true;
            }
            let job = Job::RANKS[usize::from(r.rank)];
            let worker = l.recover_field(net, r.trip.at, job, r.trip.facing);
            worker.motion = Some(r.motion(net.base.world));
            false
        });
    }
}

impl Campaign {
    /// SHOTS::Update re-reads the object at impact, including on a miss.
    /// Resolve the live settlement before touching any player-local IDs.
    pub(super) fn siege_impact(
        &mut self,
        net: &mut Network,
        home: &mut Logistics,
        shooter: u8,
        at: Node,
    ) -> bool {
        let owner = std::iter::once(&*home)
            .chain(self.opponents())
            .find(|l| l.building_at(at).is_some() || l.has_headquarters() && l.depot.position == at)
            .map(|l| l.depot.owner);
        let Some(owner) = owner else {
            // Road edges and water are independent of Gold's map object.
            // Signs and flags have separate indexes in the native game.
            let mut cleared = false;
            for (t, l) in std::iter::once((&net.state, &*home)).chain(self.rival_states()) {
                if t.flag(at).is_some() || l.signs_at(at).is_some() {
                    return false;
                }
                match t.objects.get(&at) {
                    Some(0) => cleared = true,
                    Some(_) => return false,
                    None => cleared |= t.cleared(at),
                }
            }
            if (cleared || net.base.object(at) == 0)
                && net.queries().flag(at).is_none()
                && !self.domain.signs.contains_key(&at)
            {
                net.set_object(at, SMALL_STONES);
                for r in &mut self.rivals {
                    r.topology.objects.insert(at, SMALL_STONES);
                }
            }
            return false;
        };
        if owner == shooter {
            return false;
        }
        if owner == 0 {
            self.post_building(home, at, Notice::Hit);
        }
        let army = if owner == 0 {
            &*home
        } else {
            &self.rivals[owner as usize - 1].economy
        };
        let Some(post) = army
            .building_at(at)
            .filter(|b| b.kind.garrison() > 0 && b.stage == Stage::Ready && b.staffed())
        else {
            return false;
        };
        let gate = post.flag;
        let mut inside = army.stationed(post, self.ranks(at));
        if let Some(rank) = self.combat.gate_defender(at) {
            // ARMY::TakeSoldier removes the defender as they emerge. The
            // native duel holds a rank on the roster, possibly promoted
            // since departure. Use the same fallback as melee resolution.
            if inside[usize::from(rank)] != 0 {
                inside[usize::from(rank)] -= 1;
            } else if let Some(current) = self.defender(home, owner, at) {
                inside[usize::from(current)] -= 1;
            }
        }
        // BUILDINGS::HitBuilding always removes the weakest soldier inside,
        // independently of the player's preference for sorties and defense.
        if let Some(rank) = inside.iter().position(|&n| n != 0) {
            #[cfg(test)]
            evaluation::record(shooter, |s| s.siege_kills += 1);
            self.casualty(home, owner, at, rank as u8);
            inside[rank] -= 1;
        }
        if inside == [0; 5] {
            self.disband_column(net, home, at);
            if owner == 0 {
                if home.demolish(net, owner, at) {
                    self.military.posts.recover_entrants(net, home, at);
                    self.release_site(net, home, at, gate);
                }
            } else {
                self.rivals[owner as usize - 1].on_map(net, |view, l, _| {
                    if l.demolish(view, owner, at) {
                        self.military.posts.recover_entrants(view, l, at);
                        self.military.posts.withdraw_post(view, l, at);
                    }
                });
                self.domain.captured.remove(&at);
                self.combat.builders.remove(&at);
            }
            self.share_fire(net, home, at, owner);
            // Keep the old origin until the ordinary end-of-tick borders
            // pass compares all losses and prunes newly exposed roads.
        }
        true
    }
}

#[cfg(test)]
mod tests {
    mod debris;
    mod population;

    use super::*;
    use crate::logistics::campaign::{
        army::evacuation_tests::staffed_site,
        tests::{settlements, synthetic},
    };
    use crate::sim::replay::{
        save::{Save, Scenario},
        Replay,
    };
    use crate::world::Remains;

    const HOME: Node = Node { x: 19, y: 14 };
    const OTHER: Node = Node { x: 27, y: 14 };

    fn allies(c: &mut Campaign) {
        let actors = &mut Arc::make_mut(&mut c.spec).actors;
        actors[0].allies = 2;
        actors[1].allies = 1;
    }

    fn continue_from_fire(net: &Network, l: &Logistics, c: &Campaign) {
        let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 42)
            .with_test_campaign(c.clone());
        let bytes = Save::capture(&run, "synthetic.WLD", Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        let mut restored = Save::decode(&bytes).unwrap().resume(&run).unwrap();
        assert!(run.checkpoint() == restored.checkpoint());
        for _ in 0..96 {
            run.step();
            restored.step();
        }
        assert!(run.checkpoint() == restored.checkpoint());
    }

    fn frontier(net: &mut Network, l: &mut Logistics, c: &mut Campaign) {
        staffed_site(net, l, HOME, BuildingKind::Fortress);
        c.rivals[0].on_map(net, |v, e, _| {
            staffed_site(v, e, OTHER, BuildingKind::Fortress);
        });
        for at in [HOME, OTHER] {
            c.military.posts.ranks.insert(at, vec![4, 3]);
            c.domain.seen.insert(at);
        }
        c.borders(net, l);
    }

    #[test]
    fn allied_fire_kills_weakest_then_releases_land_roads_and_inbound_soldiers_once() {
        synthetic(|net, l, c| {
            allies(c);
            let f = staffed_site(net, l, HOME, BuildingKind::Fortress);
            let coin = Material::Coin as usize;
            l.works.buildings.get_mut(&f).unwrap().stock[coin] = 1;
            l.works.index(f);
            c.military.posts.ranks.insert(HOME, vec![4]);
            c.borders(net, l);
            let exposed = Node { x: 23, y: 14 };
            let g = staffed_site(net, l, exposed, BuildingKind::Woodcutter);
            l.edit(net, 0, Edit::Begin(f, Kind::Land)).unwrap();
            for _ in 0..4 {
                l.edit(net, 0, Edit::Step(Direction::East)).unwrap();
            }
            let road = Node { x: 22, y: 15 };
            assert!(net.queries().has_road(road));
            let old_land = l.depot.land;
            let old_edges = net.state.edges.clone();
            assert_eq!(net.queries().owner(exposed), Some(0));
            assert_eq!(c.defender(l, 0, HOME), Some(4));
            assert!(c.siege_impact(net, l, 1, HOME));
            c.borders(net, l);
            assert!(c.allied(0, 1) && c.allied(1, 0));
            assert_eq!(c.casualties(0), Some(1));
            assert_eq!(l.resident(l.building(f).unwrap()), Some(Job::General));
            assert_eq!(c.reserves(HOME), 0);
            assert_eq!(l.depot.land, old_land);
            assert_eq!(net.state.edges, old_edges);
            assert!(l.building(g).is_some());

            c.military.posts.inbound.push(Reinforcement {
                side: 0,
                rank: 2,
                destination: HOME,
                trip: Journey::new(road, VecDeque::new()),
            });
            assert!(c.siege_impact(net, l, 1, HOME));
            assert!(!c.siege_impact(net, l, 1, HOME));
            c.borders(net, l);
            assert!(c.allied(0, 1) && c.allied(1, 0));
            assert_eq!(c.casualties(0), Some(2));
            assert!(c.posts().inbound.is_empty());
            assert!(l
                .workers()
                .any(|w| w.node == road && w.job == Job::RANKS[2]));
            assert_eq!(l.demolition_losses()[coin], 1);
            assert_eq!(
                l.mailbox()
                    .letters
                    .iter()
                    .filter(|m| m.notice == Notice::Hit)
                    .count(),
                2
            );
            assert!(!c.domain.origins.contains_key(&HOME));
            assert!(l.building(f).is_none() && l.building(g).is_none());
            assert!(net.flag(g).is_none() && !net.queries().has_road(road));
            assert_ne!(net.queries().owner(exposed), Some(0));
            assert!(l.depot.land < old_land);
            assert_ne!(net.state.edges, old_edges);
            for n in [HOME, exposed] {
                let fire = net.queries().object(n);
                assert!(matches!(Remains::read(fire), Some(Remains::Fire { .. })));
                assert_eq!(c.rivals[0].topology.objects.get(&n), Some(&fire));
            }
            assert!(c.rivals[0].economy.history().is_empty());
            continue_from_fire(net, l, c);
        });
    }

    #[test]
    fn captured_target_uses_its_current_owner_and_drops_the_claim_on_destruction() {
        settlements([12, 34, 53], |net, l, c| {
            staffed_site(net, l, HOME, BuildingKind::Barracks);
            c.borders(net, l);
            c.transfer_post(net, l, HOME, 0, 1, 2);
            c.borders(net, l);
            assert_eq!(c.builder(HOME, 1), 0);
            assert!(!c.siege_impact(net, l, 1, HOME));
            assert_eq!(c.casualties(1), Some(0));
            assert!(c.siege_impact(net, l, 2, HOME));
            assert!(!c.siege_impact(net, l, 0, HOME));
            c.borders(net, l);
            assert_eq!(c.casualties(1), Some(1));
            assert!(c.rivals[0].economy.building_at(HOME).is_none());
            assert!(!c.domain.captured.contains_key(&HOME));
            assert!(!c.combat.builders.contains_key(&HOME));
            assert_eq!(net.queries().owner(HOME), Some(0));
            assert!(Remains::read(net.queries().object(HOME)).is_some());
            continue_from_fire(net, l, c);
        });
    }

    #[test]
    fn missed_stones_leave_only_decor_on_empty_ground() {
        synthetic(|net, l, c| {
            allies(c);
            let f = staffed_site(net, l, HOME, BuildingKind::Woodcutter);
            let flag = net.flag(f).unwrap().position;
            let ground = net.base.world.neighbour(HOME, Direction::West);
            for at in [ground, flag, HOME, l.depot.position] {
                assert!(!c.siege_impact(net, l, 1, at));
                assert!(c.allied(0, 1) && c.allied(1, 0));
            }
            assert_eq!(net.queries().object(ground), 0xc803);
            assert_eq!(net.queries().object(flag), 0);
            assert_eq!(net.flag_at(flag), Some(f));
            assert!(l.has_headquarters() && l.building(f).is_some());
            assert_eq!(c.casualties(0), Some(0));
        });
    }

    #[test]
    fn only_a_successful_conventional_free_play_sortie_breaks_the_treaty() {
        synthetic(|net, l, c| {
            frontier(net, l, c);
            allies(c);
            assert!(c.command(Order::Attack(OTHER), net, l).is_err());
            let mut free = FreeConfig::default();
            free.reset_roster(2);
            free.alliances = 2;
            c.free = Some(free);
            assert!(c.siege_impact(net, l, 0, OTHER));
            assert!(c.command(Order::Sortie(OTHER, 9, true), net, l).is_err());
            assert!(c.allied(0, 1) && c.allied(1, 0));
            for (side, target) in [(0, OTHER), (1, HOME)] {
                assert_eq!(
                    c.send(net, l, Issuer::Computer(side), target, 1, true),
                    Err("Allied or inactive")
                );
            }
            assert!(c.armies().is_empty() && c.allied(0, 1) && c.allied(1, 0));
            c.command(Order::Attack(OTHER), net, l).unwrap();
            assert!(!c.allied(0, 1) && !c.allied(1, 0));
            assert_eq!(c.armies().len(), 1);
            // A corrupted checkpoint must not recreate this attack with
            // the same treaty still in force.
            c.free = Some(free);
            assert!(c.validate_encounters().is_err());
        });
    }

    #[test]
    fn a_gate_defender_is_not_inside_and_both_fighters_recover_at_the_gate() {
        synthetic(|net, l, c| {
            frontier(net, l, c);
            let army = &mut c.rivals[0].economy;
            assert!(army.manage(1, Manage::Military(1, false)));
            c.command(Order::Attack(OTHER), net, l).unwrap();
            let mut rng = GameplayRng::new(153);
            for _ in 0..300 {
                c.engagements(net, l, &mut rng);
                if c.combat.defender_outside(OTHER) {
                    break;
                }
            }
            assert_eq!(c.combat.gate_defender(OTHER), Some(0));
            let gate = c.armies()[0].position();
            assert!(c.siege_impact(net, l, 0, OTHER));
            assert_eq!(c.ranks(OTHER), [4]);
            assert_eq!(c.casualties(1), Some(1));
            assert!(c.siege_impact(net, l, 0, OTHER));
            c.borders(net, l);
            assert_eq!(c.casualties(1), Some(2));
            assert!(c.armies().is_empty());
            assert!(c.validate_encounters().is_ok());
            assert!(l.workers().any(|w| w.node == gate && w.job == Job::General));
            let e = &c.rivals[0].economy;
            assert!(e.workers().any(|w| w.node == gate && w.job == Job::Private));
            assert!(e.building_at(OTHER).is_none());
        });
    }
}

#[test]
fn ai_alliance_survives_friendly_fire_land_loss_and_restore() {
    use crate::logistics::campaign::{army::evacuation_tests::staffed_site, tests::settlements};
    use crate::sim::replay::{
        save::{Save, Scenario},
        Replay,
    };
    settlements([53, 12, 34], |net, l, c| {
        let target = Node { x: 19, y: 14 };
        let gun = Node { x: 27, y: 14 };
        for (i, start) in Arc::make_mut(&mut c.spec).actors.iter_mut().enumerate() {
            start.allies = 0b111 & !(1 << i);
        }
        c.rivals[0].on_map(net, |v, e, _| {
            staffed_site(v, e, target, BuildingKind::Guardhouse);
        });
        c.rivals[1].on_map(net, |v, e, _| {
            let f = staffed_site(v, e, gun, BuildingKind::Catapult);
            e.works.buildings.get_mut(&f).unwrap().stock[Material::Stone as usize] = 2;
            e.works.index(f);
        });
        c.borders(net, l);
        let before = c.rivals[0].economy.depot.land;
        let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 0)
            .with_test_campaign(c.clone());
        for tick in 1..=2400 {
            run.step();
            let c = run.campaign().unwrap();
            assert!(c.armies().is_empty());
            for i in 0..3 {
                for j in 0..3 {
                    assert_eq!(c.allied(i, j), i != j);
                }
            }
            if tick == 70 || tick == 300 {
                let bytes = Save::capture(&run, "synthetic.WLD", Scenario::Settlement)
                    .unwrap()
                    .encode()
                    .unwrap();
                let restored = Save::decode(&bytes).unwrap().resume(&run).unwrap();
                assert!(run.checkpoint() == restored.checkpoint());
                run = restored;
            }
        }
        let c = run.campaign().unwrap();
        assert_eq!(c.casualties(1), Some(1));
        assert!(c.rivals[0].economy.building_at(target).is_none());
        assert!(c.rivals[0].economy.depot.land < before);
    });
}
