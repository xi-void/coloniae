mod ledger;
use super::*;
use crate::{
    logistics::campaign::{army::evacuation_tests::staffed_site, tests::synthetic},
    sim::replay::{
        save::{Save, Scenario},
        Replay,
    },
};

const GUN: Node = Node { x: 19, y: 14 };
const POST: Node = Node { x: 27, y: 14 };
const STONE: usize = Material::Stone as usize;

fn gun(net: &mut Network, l: &mut Logistics, at: Node, ammo: u8) -> FlagId {
    let gate = staffed_site(net, l, at, BuildingKind::Catapult);
    l.works.buildings.get_mut(&gate).unwrap().stock[STONE] = ammo;
    l.works.index(gate);
    gate
}

fn setup(net: &mut Network, l: &mut Logistics, c: &mut Campaign) -> FlagId {
    let gate = gun(net, l, GUN, 4);
    c.rivals[0].on_map(net, |v, e, _| {
        staffed_site(v, e, POST, BuildingKind::Guardhouse);
    });
    c.borders(net, l);
    gate
}

fn ally(c: &mut Campaign) {
    let roster = &mut Arc::make_mut(&mut c.spec).actors;
    roster[0].allies = 2;
    roster[1].allies = 1;
}

fn volley(c: &mut Campaign, net: &mut Network, l: &mut Logistics, rng: &mut GameplayRng, at: u64) {
    l.tick = at;
    c.bombard(net, l, ((at + 46) % 48) as u16, rng);
}

#[test]
fn every_foreign_post_in_the_wrapped_disk_can_be_selected() {
    let w = World::new(64, 48).unwrap();
    let from = Node::default();
    let eligible = [
        Node { x: 63, y: 47 },
        Node { x: 4, y: 0 },
        Node { x: 60, y: 0 },
        Node { x: 0, y: 7 },
        Node { x: 6, y: 41 },
        Node { x: 12, y: 0 },
        Node { x: 52, y: 0 },
        Node { x: 0, y: 36 },
    ];
    let mut found = BTreeSet::new();
    let mut choices = Vec::new();
    for i in 0..eligible.len() as u32 {
        let mut rng = GameplayRng::new(i << 16);
        let hit = acquire(
            &w,
            from,
            |n| eligible.contains(&n) || n == Node { x: 13, y: 0 },
            &mut rng,
            &mut choices,
        )
        .unwrap();
        assert_eq!(choices.len(), eligible.len());
        assert_eq!(hit, choices[i as usize]);
        found.insert(hit);
    }
    assert_eq!(found, BTreeSet::from(eligible));
    assert_eq!(
        facing(&w, from, Node { x: 63, y: 47 }),
        Direction::NorthWest
    );
    let tiny = World::new(8, 8).unwrap();
    acquire(
        &tiny,
        from,
        |_| true,
        &mut GameplayRng::new(0),
        &mut choices,
    );
    assert_eq!(choices.len(), 63);
}

#[test]
fn alliances_cannot_bias_selection_between_two_foreign_owners() {
    crate::logistics::campaign::tests::settlements([12, 34, 53], |net, l, c| {
        let f = setup(net, l, c);
        let other = Node { x: 17, y: 17 };
        staffed_site(net, l, other, BuildingKind::Barracks);
        c.transfer_post(net, l, other, 0, 2, 1);
        c.borders(net, l);
        let mut selected = BTreeSet::new();
        for seed in [0, 1 << 16] {
            let choose = |mut session: Campaign| {
                let mut rng = GameplayRng::new(seed);
                session.fire(net.base.world, &mut l.clone(), &mut rng);
                (session.siege.0[&(0, f)], rng)
            };
            let neutral = choose(c.clone());
            let mut treaty = c.clone();
            ally(&mut treaty);
            assert_eq!(choose(treaty), neutral);
            selected.insert(neutral.0.target);
        }
        assert_eq!(selected, BTreeSet::from([POST, other]));
    });
}

#[test]
fn a_reinforcement_entering_before_impact_keeps_the_post_alive() {
    synthetic(|net, l, c| {
        setup(net, l, c);
        let mut rng = GameplayRng::new(0);
        volley(c, net, l, &mut rng, 0);
        volley(c, net, l, &mut rng, 68);
        let posts = &mut c.military.posts;
        posts.inbound.push(Reinforcement {
            side: 1,
            rank: 4,
            destination: POST,
            trip: Journey::new(POST, VecDeque::new()),
        });
        c.rivals[0].on_map(net, |v, e, _| posts.march(v, e));
        assert_eq!(c.ranks(POST), [4]);
        volley(c, net, l, &mut rng, 69);
        assert_eq!(c.casualties(1), Some(1));
        assert_eq!(c.defender(l, 1, POST), Some(4));
        assert!(c.ranks(POST).is_empty());
    });
}

#[test]
fn no_shot_or_rng_draw_for_own_post_unoccupied_site_empty_or_stopped_gun() {
    synthetic(|net, l, c| {
        let gate = gun(net, l, GUN, 4);
        staffed_site(net, l, Node { x: 17, y: 18 }, BuildingKind::Barracks);
        let mut rng = GameplayRng::new(0);
        let seed = rng;
        volley(c, net, l, &mut rng, 0);
        assert_eq!(l.building(gate).unwrap().blocked, Some(Blocker::NoTarget));
        let target = c.rivals[0].on_map(net, |v, e, _| {
            let f = staffed_site(v, e, POST, BuildingKind::Barracks);
            e.works.buildings.get_mut(&f).unwrap().manned = false;
            f
        });
        volley(c, net, l, &mut rng, 48);
        let b = c.rivals[0]
            .economy
            .works
            .buildings
            .get_mut(&target)
            .unwrap();
        b.manned = true;
        b.stage = Stage::Construction;
        volley(c, net, l, &mut rng, 96);
        c.rivals[0]
            .economy
            .works
            .buildings
            .get_mut(&target)
            .unwrap()
            .stage = Stage::Ready;
        assert!(l.manage(0, Manage::Production(gate, false)));
        volley(c, net, l, &mut rng, 144);
        assert_eq!(l.building(gate).unwrap().stock[STONE], 4);
        assert!(l.manage(0, Manage::Production(gate, true)));
        l.works.buildings.get_mut(&gate).unwrap().stock[STONE] = 0;
        volley(c, net, l, &mut rng, 192);
        assert_eq!(
            l.building(gate).unwrap().blocked,
            Some(Blocker::Missing(Material::Stone))
        );
        assert_eq!(l.production_stats().used[STONE], 0);
        assert!(c.siege.is_empty());
        assert_eq!(rng, seed);
    });
}

#[test]
fn alliance_during_flight_preserves_the_shot_and_following_bombardment() {
    synthetic(|net, l, c| {
        let f = setup(net, l, c);
        c.military.posts.ranks.insert(POST, vec![4]);
        let mut rng = GameplayRng::new(0);
        volley(c, net, l, &mut rng, 0);
        assert_eq!(c.siege.0[&(0, f)].target, POST);
        assert_eq!(l.building(f).unwrap().stock[STONE], 3);
        assert_eq!(c.projectiles(20).count(), 0);
        assert_eq!(
            c.projectiles(21).next(),
            Some((GUN, POST, Direction::East, 0))
        );
        volley(c, net, l, &mut rng, 40);
        ally(c);
        let land = c.rivals[0].economy.depot.land;
        for t in 41..=213 {
            volley(c, net, l, &mut rng, t);
            if t == 69 || t == 213 {
                c.borders(net, l);
            }
            assert!(c.allied(0, 1) && c.allied(1, 0));
            assert_eq!(
                c.casualties(1),
                Some(u32::from(t >= 69) + u32::from(t >= 213))
            );
            assert_eq!(
                l.building(f).unwrap().stock[STONE],
                if t < 144 { 3 } else { 2 }
            );
            if t == 69 {
                assert_eq!(c.projectiles(t).next().unwrap().3, 48);
                assert_eq!(c.rivals[0].economy.depot.land, land);
                assert!(c.rivals[0].economy.building_at(POST).is_some());
            }
        }
        assert!(c.rivals[0].economy.building_at(POST).is_none());
        assert!(c.rivals[0].economy.depot.land < land);
        assert!(!c.domain.origins.contains_key(&POST));
        volley(c, net, l, &mut rng, 288);
        assert!(c.siege.is_empty());
        assert_eq!(l.production_stats().used[STONE], 2);
    })
}

#[test]
fn simultaneous_allied_bombardment_uses_local_flags_and_excludes_own_posts() {
    synthetic(|net, l, c| {
        let f = setup(net, l, c);
        let own = Node { x: 17, y: 17 };
        staffed_site(net, l, own, BuildingKind::Guardhouse);
        let g = c.rivals[0].on_map(net, |v, e, _| gun(v, e, Node { x: 28, y: 17 }, 1));
        ally(c);
        c.borders(net, l);
        let mut rng = GameplayRng::new(0);
        volley(c, net, l, &mut rng, 0);
        assert_eq!(c.siege.0[&(0, f)].target, POST);
        assert_eq!(c.siege.0[&(1, g)].target, own);
        assert_eq!(c.projectiles(42).count(), 2);
        volley(c, net, l, &mut rng, 69);
        c.borders(net, l);
        assert_eq!([c.casualties(0), c.casualties(1)], [Some(1); 2]);
        assert!(c.allied(0, 1) && c.allied(1, 0));
    });
}

#[test]
fn drift_spends_one_stone_and_preserves_both_allies() {
    synthetic(|net, l, c| {
        let f = setup(net, l, c);
        ally(c);
        let mut rng = GameplayRng::new(100);
        volley(c, net, l, &mut rng, 0);
        let s = c.siege.0[&(0, f)];
        assert_eq!(distance(net.base.world, POST, s.landing), 1);
        assert!(l.manage(0, Manage::Production(f, false)));
        volley(c, net, l, &mut rng, 69);
        volley(c, net, l, &mut rng, 144);
        assert_eq!(c.casualties(1), Some(0));
        assert!(c.allied(0, 1) && c.allied(1, 0));
        assert_eq!(l.building(f).unwrap().stock[STONE], 3);
        assert_eq!(l.production_stats().used[STONE], 1);
        assert!(c.siege.is_empty());
    })
}

// Isolate a flag over clear ground from other settlements' gameplay draws.
#[test]
fn drift_onto_a_foreign_flag_preserves_it_and_leaves_no_debris() {
    synthetic(|net, l, c| {
        let f = setup(net, l, c);
        let gate = net.base.world.neighbour(POST, Direction::SouthEast);
        let mut rng = GameplayRng::new(55);
        volley(c, net, l, &mut rng, 0);
        assert_eq!(c.siege.0[&(0, f)].landing, gate);
        let check = |net: &Network, c: &Campaign| {
            assert!(c.rivals[0].topology.flag(gate).is_some());
            assert_eq!(net.queries().object(gate), 0);
            assert_eq!(c.casualties(1), Some(0));
        };
        check(net, c);
        volley(c, net, l, &mut rng, IMPACT);
        check(net, c);
    });
}

#[test]
fn drift_leaves_fixed_decoration_through_impact_save_and_continuation() {
    synthetic(|net, l, c| {
        let f = setup(net, l, c);
        volley(c, net, l, &mut GameplayRng::new(100), 0);
        let at = c.siege.0[&(0, f)].landing;
        assert_ne!(at, POST);
        assert!(l.manage(0, Manage::Production(f, false)));
        let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 42)
            .with_test_campaign(c.clone());
        for _ in 1..IMPACT {
            run.step();
            assert_eq!(run.network().queries().object(at), 0);
        }
        run.step();
        assert_eq!(run.network().queries().object(at), 0xc803);
        let mut restored = resume(&run, "synthetic.WLD");
        for tick in IMPACT..=IMPACT + 512 {
            let campaign = restored.campaign().unwrap();
            assert_eq!(
                campaign.projectiles(tick).count(),
                usize::from(tick < CLEAR)
            );
            assert_eq!(campaign.casualties(1), Some(0));
            assert_eq!(restored.network().queries().object(at), 0xc803);
            assert_eq!(
                restored.logistics().unwrap().production_stats().used[STONE],
                1
            );
            assert_eq!(run.step(), restored.step());
        }
        assert!(run.checkpoint() == restored.checkpoint());
    });
}

#[test]
fn two_hits_on_one_post_cannot_kill_twice_or_damage_a_new_owner() {
    for capture in [false, true] {
        synthetic(|net, l, c| {
            setup(net, l, c);
            gun(net, l, Node { x: 17, y: 17 }, 1);
            let mut rng = GameplayRng::new(0);
            volley(c, net, l, &mut rng, 0);
            assert_eq!(c.projectiles(42).count(), 2);
            if capture {
                c.transfer_post(net, l, POST, 1, 0, 3);
                c.borders(net, l);
            }
            volley(c, net, l, &mut rng, 69);
            c.borders(net, l);
            assert_eq!(c.casualties(0), Some(0));
            assert_eq!(c.casualties(1), Some(u32::from(!capture)));
            assert_eq!(l.building_at(POST).is_some(), capture);
            assert_eq!(l.production_stats().used[STONE], 2);
        })
    }
}

fn resume<'a>(run: &Replay<'a>, name: &str) -> Replay<'a> {
    let bytes = Save::capture(run, name, Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    if !run.campaign().unwrap().siege.is_empty() {
        let outer = u16::from_le_bytes(bytes[8..10].try_into().unwrap());
        assert_eq!(
            if outer == 17 {
                u16::from(bytes[18])
            } else {
                outer
            },
            16
        );
    }
    let restored = Save::decode(&bytes).unwrap().resume(run).unwrap();
    assert!(restored.checkpoint() == run.checkpoint());
    restored
}

#[test]
fn restore_during_loading_launch_flight_last_approach_impact_and_reload() {
    synthetic(|net, l, c| {
        setup(net, l, c);
        ally(c);
        let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 0)
            .with_test_campaign(c.clone());
        let mut twin = resume(&run, "synthetic.WLD");
        for t in 1..=310 {
            assert_eq!(run.step(), twin.step());
            if matches!(
                t,
                45 | 66 | 83 | 113 | 114 | 116 | 118 | 141 | 188 | 189 | 258 | 310
            ) {
                assert!(twin.checkpoint() == run.checkpoint());
                if (45..=188).contains(&t) {
                    assert!(!run.campaign().unwrap().siege.is_empty());
                }
                twin = resume(&twin, "synthetic.WLD");
            }
        }
        assert!(run.campaign().unwrap().allied(0, 1));
        assert!(run.logistics().unwrap().production_stats().used[STONE] > 0);
    })
}

#[test]
fn old_pending_hit_keeps_its_deadline_without_a_second_debit() {
    synthetic(|net, l, c| {
        let f = setup(net, l, c);
        ally(c);
        c.military.shots.push((16, POST, 1));
        let run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 1234)
            .with_test_campaign(c.clone());
        let mut copy = resume(&run, "legacy.WLD");
        for t in 1..=17 {
            copy.step();
            let c = copy.campaign().unwrap();
            assert_eq!(c.casualties(1), Some(u32::from(t >= 16)));
            assert!(c.allied(0, 1));
            let l = copy.logistics().unwrap();
            assert_eq!(l.building(f).unwrap().stock[STONE], 4);
            assert_eq!(l.production_stats().used[STONE], 0);
        }
    })
}

#[test]
fn siege_save_rejects_bad_times_geometry_and_duplicate_sources() {
    synthetic(|net, l, c| {
        let f = setup(net, l, c);
        volley(c, net, l, &mut GameplayRng::new(0), 0);
        let valid = |siege: &Siege| siege.valid(net, &c.rivals, 0);
        assert!(valid(&c.siege));
        let s = c.siege.0[&(0, f)];
        let mut future = Network::from_queries(net.queries());
        let unallocated = gun(&mut future, &mut l.clone(), Node { x: 17, y: 17 }, 1);
        for gate in [l.depot.flag, unallocated, FlagId::UNASSIGNED] {
            assert!(!valid(&Siege(BTreeMap::from([((0, gate), s)]))));
        }
        for bad in [
            Shot { started: 1, ..s },
            Shot { from: POST, ..s },
            Shot {
                target: Node { x: -1, y: 0 },
                ..s
            },
            Shot { landing: GUN, ..s },
            Shot {
                direction: Direction::West,
                ..s
            },
        ] {
            let mut altered = c.siege.clone();
            altered.0.insert((0, f), bad);
            assert!(!valid(&altered));
        }
        c.siege.0.insert((0, l.depot.flag), s);
        assert!(!valid(&c.siege));
    })
}

#[test]
fn demolition_and_removing_the_flag_do_not_cancel_a_saved_shot() {
    synthetic(|net, l, c| {
        let gate = setup(net, l, c);
        volley(c, net, l, &mut GameplayRng::new(0), 0);
        assert!(l.demolish(net, 0, GUN));
        c.removed(net, l, GUN, gate);
        l.edit(net, 0, Edit::RemoveFlag(gate)).unwrap();
        c.sync_occupancy(net, l);
        let mut run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 0)
            .with_test_campaign(c.clone());
        let mut twin = resume(&run, "synthetic.WLD");
        for _ in 0..IMPACT {
            assert_eq!(run.step(), twin.step());
        }
        assert_eq!(twin.campaign().unwrap().casualties(1), Some(1));
        assert!(run.checkpoint() == twin.checkpoint());
    });
}

impl Campaign {
    pub(crate) fn display_frontier<'a>(
        world: &'a mut World,
        rules: &'a WorldRules,
        mission: Mission,
        stock: GoldStart,
    ) -> Replay<'a> {
        use crate::sim::replay::{Command, Stamp};
        let (net, l, c, _, _) = Self::controlled_frontier(world, rules, mission, stock);
        let mut run = Replay::prepared(net, l, 0).with_test_campaign(c);
        for tick in 1..=66 {
            if run.campaign().unwrap().diary().is_some() {
                run.schedule(
                    Stamp { tick, sequence: 0 },
                    Command::Campaign(Order::Continue),
                )
                .unwrap();
            }
            run.step();
        }
        let c = run.campaign().unwrap();
        assert!(c.diary().is_none() && c.projectiles(66).next().is_some());
        run
    }

    /// Share the installed Roman V test position with the display benchmark.
    fn controlled_frontier<'a>(
        world: &'a mut World,
        rules: &'a WorldRules,
        mission: Mission,
        stock: GoldStart,
    ) -> (Network<'a>, Logistics, Self, FlagId, Node) {
        let (mut net, mut l, mut c) = Campaign::start(world, rules, mission, stock).unwrap();
        let w = net.base.world;
        let hq = l.depot.position;
        // Use legal building plots on the installed map, then arrange a
        // change of hands without waiting for a full campaign playthrough.
        let at = fields::nearby(w, hq, 5)
            .find(|&n| l.plan_site(&net, 0, n, BuildingKind::Catapult).is_ok())
            .unwrap();
        let gate = gun(&mut net, &mut l, at, 1);
        let enemy = fields::nearby(w, hq, 9)
            .filter(|&n| distance(w, at, n) <= 12 && distance(w, at, n) >= 6)
            .find(|&n| l.plan_site(&net, 0, n, BuildingKind::Barracks).is_ok())
            .unwrap();
        staffed_site(&mut net, &mut l, enemy, BuildingKind::Barracks);
        c.borders(&mut net, &mut l);
        c.transfer_post(&mut net, &mut l, enemy, 0, 1, 1);
        c.borders(&mut net, &mut l);
        assert_eq!(net.queries().owner(enemy), Some(1));
        (net, l, c, gate, enemy)
    }
}

#[test]
#[ignore = "German Gold Roman V with a controlled frontier"]
fn im_oedland_firing_at_a_captured_post_releases_its_claim() {
    use crate::assets::Map;
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mission = Mission::load(&root, 5).unwrap();
    assert!(mission.path().ends_with("MISS204.WLD"));
    let mut map = Map::load(&root.join(mission.path())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let (mut net, mut l, mut c, gate, enemy) = Campaign::controlled_frontier(
        &mut map.world,
        &rules,
        mission,
        GoldStart::load(&root, Stock::Normal).unwrap(),
    );
    let hq = l.depot.position;
    let at = l.building(gate).unwrap().position;
    let garrison = &c.rivals[0].economy;
    let id = garrison.building_at(enemy).unwrap().assigned.unwrap();
    let job = garrison.workers[&id].job;
    let mut personnel = Overview::count(&l, garrison, Some(&c)).workers;
    assert_eq!(job, Job::PrivateFirstClass);
    personnel[job as usize] -= 1;
    let capture = |net: &Network, l: &Logistics, c: &Campaign| {
        use crate::assets::{FlagSprites, Graphics, InterfaceArt, Workers};
        use crate::render::{Camera, Interface, Renderer, Resolution};
        let Some(dir) = std::env::var_os("S2_SIEGE_FRAMES") else {
            return;
        };
        let run = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 0)
            .with_test_campaign(c.clone());
        let size = Resolution::ALL[3];
        let camera = Camera::at_site(run.world(), run.network(), hq).with_resolution(size);
        let gfx = Graphics::load(&root, map.set).unwrap();
        let flags = FlagSprites::load(&root, map.set).unwrap();
        let art = Workers::load(&root, &gfx, &flags).unwrap();
        let ui = Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), size);
        let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
        let pixels = scene.draw_play(camera, 0, &run, &flags, &art, &ui);
        let mut out = format!("P6\n{} {}\n255\n", size.size().0, size.size().1).into_bytes();
        for rgb in pixels {
            out.extend_from_slice(&rgb.to_be_bytes()[1..]);
        }
        let path = std::path::PathBuf::from(dir).join(format!("roman-v-{}.ppm", l.tick));
        std::fs::write(path, out).unwrap();
    };
    let mut rng = GameplayRng::new(0);
    volley(&mut c, &mut net, &mut l, &mut rng, 0);
    assert_eq!(c.siege.0[&(0, gate)].target, enemy);
    capture(&net, &l, &c);
    for t in [43, 68] {
        volley(&mut c, &mut net, &mut l, &mut rng, t);
        capture(&net, &l, &c);
    }
    volley(&mut c, &mut net, &mut l, &mut rng, 69);
    c.borders(&mut net, &mut l);
    capture(&net, &l, &c);
    volley(&mut c, &mut net, &mut l, &mut rng, 73);
    assert_eq!(c.projectiles(73).count(), 0);
    capture(&net, &l, &c);
    let survivors = &c.rivals[0].economy;
    assert!(!survivors.workers.contains_key(&id));
    assert_eq!(Overview::count(&l, survivors, Some(&c)).workers, personnel);
    assert!(matches!(
        crate::world::Remains::read(net.queries().object(enemy)),
        Some(crate::world::Remains::Fire { .. })
    ));
    assert!(!c.domain.origins.contains_key(&enemy));
    assert_ne!(net.queries().owner(enemy), Some(1));
    assert_eq!(c.casualties(1), Some(1));
    eprintln!(
        "MISS204 controlled gun={at:?} barracks={enemy:?} new_owner={:?}",
        net.queries().owner(enemy)
    );
}

#[test]
#[ignore = "requires German Gold and a private copy of Roman IV #34"]
fn roman_iv_siege_trace() {
    use crate::{
        assets::Map,
        sim::replay::{Command, Stamp},
    };
    let Some(path) = std::env::var_os("S2_SIEGE_SAVE") else {
        return;
    };
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(bytes[14..18], 0x8c2b15ddu32.to_le_bytes());
    let save = Save::decode(&bytes).unwrap();
    assert_eq!(save.tick(), 112386);
    let file = save.map().to_owned();
    assert_eq!(file, "DATA/MAPS/MISS203.WLD");
    let mut map = Map::load(&root.join(&file)).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let mut base = Replay::mission(
        &mut map.world,
        &rules,
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    base.initialize_reserve();
    let mut run = save.resume(&base).unwrap();
    let mut twin = Save::decode(&bytes).unwrap().resume(&base).unwrap();
    let l = run.logistics().unwrap();
    let at = Node { x: 83, y: 38 };
    let b = l.building_at(at).unwrap();
    let f = b.flag;
    assert_eq!(
        (
            b.kind,
            b.stage,
            b.staffed(),
            b.built[STONE],
            b.stock[STONE],
            b.inbound[STONE]
        ),
        (BuildingKind::Catapult, Stage::Ready, true, 2, 0, 1)
    );
    let before = l.production_stats().used[STONE];
    let mut previous = 0;
    let mut delivered = 0;
    let mut peak = 0;
    let mut launches = 0;
    let mut max_stock = 0;
    let mut impacts = 0;
    let mut removals = 0;
    let mut restores = 0;
    let mut times = Vec::new();
    let mut last = Vec::new();
    let mut ledger = ledger::Ledger::open(&run);
    let mut land = run.campaign().unwrap().rivals[0].economy.depot.land;
    let ticks = std::env::var("S2_SIEGE_TICKS").map_or(5000, |s| s.parse::<u64>().unwrap());
    for step in 1..=ticks {
        let tick = 112386 + step;
        for r in [&mut run, &mut twin] {
            if r.campaign().unwrap().diary().is_some() {
                r.schedule(
                    Stamp {
                        tick,
                        sequence: u32::MAX,
                    },
                    Command::Campaign(Order::Continue),
                )
                .unwrap();
            }
        }
        let start = std::time::Instant::now();
        let outcomes = run.step();
        times.push(start.elapsed().as_nanos());
        if step <= 5000 {
            // The twin is still at the preceding tick, even across a reload.
            if let Some(&shot) = twin.campaign().unwrap().siege.0.get(&(0, f)) {
                if shot.started + IMPACT == tick {
                    ledger.impact(&twin, &run, shot);
                }
            }
            ledger.check(&run);
        }
        assert_eq!(outcomes, twin.step());
        let l = run.logistics().unwrap();
        let b = l.building(f).unwrap();
        let c = run.campaign().unwrap();
        let shot = c.siege.0.get(&(0, f));
        let phase = shot.map(|s| tick - s.started);
        let start = phase == Some(0);
        launches += u64::from(start);
        let stock = b.stock[STONE];
        let due = b.inbound[STONE];
        assert!(stock + due <= 4);
        let cargo: Vec<_> = l
            .wares()
            .filter(|(_, w)| w.target == f && w.to_building && w.material == Material::Stone)
            .map(|(id, w)| (id, w.source, w.location))
            .collect();
        assert_eq!(cargo.len(), usize::from(due));
        if step <= 300 && cargo != last {
            eprintln!("{tick} stock={stock} inbound={due} {cargo:?}");
        }
        // Each transfer into the house retires the physical ID. No edits
        // or other consumers can cancel a delivery in this private trace.
        if step > 1 {
            delivered += last
                .iter()
                .filter(|(id, _, _)| l.ware(*id).is_none())
                .count() as u64;
        }
        last = cargo;
        assert_eq!(delivered, launches + u64::from(stock), "tick {tick}");
        assert_eq!(l.production_stats().used[STONE] - before, launches);
        peak = peak.max(due);
        max_stock = max_stock.max(stock);
        if stock != previous || start || phase == Some(IMPACT) {
            eprintln!("{tick} stock={stock} inbound={due} delivered={delivered} used={launches} phase={phase:?} shot={shot:?} fallen={:?}",c.casualties(1));
        }
        previous = stock;
        if phase == Some(IMPACT) {
            impacts += 1;
            let s = shot.unwrap();
            if s.landing == s.target && !c.domain.origins.contains_key(&s.target) {
                removals += 1;
                eprintln!(
                    "{tick} destroyed {:?} owner={:?} land={land}->{}",
                    s.target,
                    run.network().queries().owner(s.target),
                    c.rivals[0].economy.depot.land
                );
            }
        }
        land = c.rivals[0].economy.depot.land;
        if (launches == 1 && matches!(phase, Some(0 | 21 | 42 | 68 | 69 | 73 | 143)))
            || matches!(
                tick,
                112961
                    | 112962
                    | 113537
                    | 113538
                    | 115841
                    | 115842
                    | 115265
                    | 115266
                    | 115697
                    | 115698
                    | 116705
                    | 116706
                    | 116993
                    | 116994
            )
            || step % 1000 == 0
            || step == ticks
        {
            assert!(run.checkpoint() == twin.checkpoint(), "tick {tick}");
            twin = resume(&twin, &file);
            if step <= 5000 {
                ledger.check(&twin);
            }
            restores += 1;
        }
    }
    times.sort_unstable();
    eprintln!("siege ticks={ticks} delivered={delivered} used={launches} stored={previous} peak_stock={max_stock} peak_inbound={peak} restores={restores} impacts={impacts} destroyed={removals} fallen={:?} step_ns_p50_p95_p99_max={:?}",run.campaign().unwrap().casualties(1),[50,95,99,100].map(|q|times[(times.len()-1)*q/100]));
    assert!(peak > 1 && launches >= 2 && impacts > 0);
    if ticks == 5000 {
        ledger.finish(&run);
        assert_eq!(
            (delivered, launches, previous, impacts, removals),
            (31, 31, 0, 31, 1)
        );
        assert_eq!(run.campaign().unwrap().casualties(1), Some(24));
        assert_eq!((max_stock, peak), (3, 4));
    }
}

#[test]
#[ignore = "headless catapult stress measurement"]
fn siege_volley_cost() {
    use std::time::Instant;
    for (cap, enemy) in [
        (1, true),
        (4, true),
        (usize::MAX, true),
        (usize::MAX, false),
    ] {
        synthetic(|net, l, c| {
            let w = net.base.world;
            let mut count = 0;
            for at in fields::nearby(w, POST, RANGE) {
                if l.plan_site(net, 0, at, BuildingKind::Catapult).is_ok() {
                    gun(net, l, at, 1);
                    count += 1;
                    if count == cap {
                        break;
                    }
                }
            }
            assert!(count >= cap.min(4));
            if enemy {
                c.rivals[0].on_map(net, |v, e, _| {
                    staffed_site(v, e, POST, BuildingKind::Barracks)
                });
            }
            c.borders(net, l);
            let mut samples = Vec::new();
            for _ in 0..100 {
                let mut n = Network::from_queries(net.queries());
                let (mut home, mut copy, mut rng) = (l.clone(), c.clone(), GameplayRng::new(0));
                let begin = Instant::now();
                volley(&mut copy, &mut n, &mut home, &mut rng, 0);
                let search = begin.elapsed().as_nanos();
                assert_eq!(copy.projectiles(21).count(), if enemy { count } else { 0 });
                let begin = Instant::now();
                for tick in 1..69 {
                    volley(&mut copy, &mut n, &mut home, &mut rng, tick);
                }
                let flight = begin.elapsed().as_nanos() / 68;
                let begin = Instant::now();
                volley(&mut copy, &mut n, &mut home, &mut rng, 69);
                copy.borders(&mut n, &mut home);
                let impact = begin.elapsed().as_nanos();
                assert_eq!(copy.casualties(1), Some(u32::from(enemy)));
                samples.push([search, flight, impact]);
            }
            let median = std::array::from_fn::<_, 3, _>(|i| {
                samples.sort_by_key(|s| s[i]);
                samples[50][i]
            });
            eprintln!("count={count} enemy={enemy} median_ns_search_flight_per_tick_impact_with_borders={median:?}");
        })
    }
}

#[test]
#[ignore = "installed Roman V frontier and graphics"]
fn zoom_return_reveals_terrain_in_inactive_views() {
    use crate::assets::{FlagSprites, Graphics, InterfaceArt, Map, Workers};
    use crate::render::{Camera, Interface, Renderer, Resolution, Zoom};
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mission = Mission::load(&root, 5).unwrap();
    let mut map = Map::load(&root.join(mission.path())).unwrap();
    let gfx = Graphics::load(&root, map.set).unwrap();
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let art = Workers::load(&root, &gfx, &flags).unwrap();
    let (net, l, mut c, _, _) = Campaign::controlled_frontier(
        &mut map.world,
        gfx.rules(),
        mission,
        GoldStart::load(&root, Stock::Normal).unwrap(),
    );
    let world = net.base.world;
    let at = fields::nearby(world, l.depot.position, 24)
        .find(|&n| !c.seen(n))
        .unwrap();
    let size = Resolution::VGA;
    let camera = Camera::at(world, at)
        .with_resolution(size)
        .with_zoom(Zoom::ALL[1]);
    let mut scene = Renderer::with_resolution(world, &gfx, size);
    let before = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 0)
        .with_test_campaign(c.clone());
    let hidden = scene
        .draw_settlement(camera, 0, &before, &flags, &art)
        .to_vec();
    scene.draw_settlement(camera.with_zoom(Zoom::ORIGINAL), 0, &before, &flags, &art);
    c.domain.reveal(&net, fields::nearby(world, at, 4));
    // Branch from the same tick, revealing an equal number of distant
    // fields. A count alone cannot identify fog in independent snapshots.
    let mut branch = before.campaign().unwrap().clone();
    let added = c.explored_count() - branch.explored_count();
    let away = world.wrap(Node {
        x: at.x + world.width() / 2,
        y: at.y,
    });
    branch.domain.reveal(
        &net,
        fields::nearby(world, away, 24)
            .filter(|&n| !c.seen(n))
            .take(added),
    );
    assert_eq!(branch.explored_count(), c.explored_count());
    let alternate = Replay::prepared(Network::from_queries(net.queries()), l.clone(), 0)
        .with_test_campaign(branch);
    let after = Replay::prepared(Network::from_queries(net.queries()), l, 0).with_test_campaign(c);
    let pixels = scene.draw_settlement(camera, 0, &after, &flags, &art);
    let mut cold = Renderer::with_resolution(world, &gfx, size);
    assert!(pixels != hidden && pixels == cold.draw_settlement(camera, 0, &after, &flags, &art));

    scene.draw_settlement(camera.with_zoom(Zoom::ORIGINAL), 0, &after, &flags, &art);
    let ui = Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), size);
    let mut fresh = Renderer::with_resolution(world, &gfx, size);
    assert!(
        scene.draw_play(camera, 0, &alternate, &flags, &art, &ui)
            == fresh.draw_play(camera, 0, &alternate, &flags, &art, &ui)
    );
}
