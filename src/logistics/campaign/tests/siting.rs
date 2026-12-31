use super::*;
use crate::{
    assets::mission::Start,
    world::{Ground, Size},
};
use BuildingKind::*;

fn scenario(home: i32, kinds: &[BuildingKind]) -> Mission {
    let mut stock = Inventory::default();
    stock.wares[BOARD] = 20;
    stock.wares[Material::Stone as usize] = 20;
    stock.workers[HELPER] = 30;
    for job in [
        Job::Builder,
        Job::Private,
        Job::Carpenter,
        Job::Stonemason,
        Job::Farmer,
    ] {
        stock.workers[job as usize] = 3;
    }
    Mission {
        chapter: 1,
        enabled: kinds.iter().fold(0, |mask, &k| mask | (1 << k as u8)),
        actors: [home, 30]
            .map(|x| Start {
                hq: Some(Node { x, y: 20 }),
                stock: stock.clone(),
                ..Default::default()
            })
            .into(),
        ..Default::default()
    }
}

#[test]
fn no_accessible_stone_yields_to_a_feasible_project() {
    // At range six, but on another land mass or enclosed on every side.
    for enclosed in [false, true] {
        let mut world = World::new(64, 48).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let at = Node { x: 36, y: 20 };
        let index = 20 * 64 + 36;
        world.plane_mut(Layer::ObjectHigh)[index] = 0xcc;
        world.plane_mut(Layer::ObjectLow)[index] = 4;
        if enclosed {
            let ring: Vec<_> = fields::nearby(&world, at, 1).collect();
            for n in ring {
                world.plane_mut(Layer::ObjectHigh)[(n.y * 64 + n.x) as usize] = 0xdc;
            }
        } else {
            world.plane_mut(Layer::Continent)[index] = 2;
        }
        let spec = scenario(6, &[Quarry, Well]);
        let (mut n, _, mut c) = Campaign::start(&mut world, &rules, spec, fixture_stock()).unwrap();
        c.rivals[0].on_map(&mut n, |view, cpu, planner| {
            let stock = cpu.depot.stock.clone();
            planner.think(view, cpu, &Posts::default(), 0);
            assert_eq!(cpu.buildings().map(|b| b.kind).collect::<Vec<_>>(), [Well]);
            assert_eq!(view.segments().count(), 1);
            assert_eq!(view.junctions().count(), 2);
            assert!(view.draft().is_none());
            assert_eq!(cpu.depot.stock, stock);
        });
    }
}

#[test]
fn hidden_twins_issue_the_same_foundations_and_roads() {
    let decisions = |changed: bool| {
        let mut world = World::new(80, 48).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let mut spec = scenario(
            if changed { 56 } else { 6 },
            &[Sawmill, Quarry, Guardhouse, Well],
        );
        if changed {
            spec.actors[0].stock.wares[BOARD] = 900;
            spec.actors[0].stock.workers[Job::Private as usize] = 100;
            world.plane_mut(Layer::Resources).fill(0x5f);
            // Close enough for an outer quarry, outside the HQ's sight.
            world.plane_mut(Layer::ObjectHigh)[20 * 80 + 43] = 0xcc;
            world.plane_mut(Layer::ObjectLow)[20 * 80 + 43] = 6;
        }
        let (mut n, _, mut c) = Campaign::start(&mut world, &rules, spec, fixture_stock()).unwrap();
        c.rivals[0].on_map(&mut n, |view, cpu, planner| {
            for tick in [1, 241, 481] {
                cpu.tick = tick;
                planner.think(view, cpu, &Posts::default(), 0);
            }
            let orders: Vec<_> = cpu.buildings().map(|b| (b.kind, b.position)).collect();
            assert_eq!(
                orders.iter().map(|b| b.0).collect::<Vec<_>>(),
                [Sawmill, Guardhouse, Well]
            );
            let roads: Vec<_> = view.segments().map(|(_, r)| r.nodes.clone()).collect();
            (orders, roads)
        })
    };
    assert_eq!(decisions(false), decisions(true));
}

#[test]
fn staffed_pass_keeps_the_only_large_plot_and_opens_another() {
    // A narrow walkable causeway. Four isolated meadow patches for
    // the two HQs, the farm and the small post, then land across the pass.
    let mut world = World::new(64, 48).unwrap();
    let mut rules = WorldRules::uniform_fixture(Ground::Water);
    rules.grounds[1] = Ground::Desert;
    rules.grounds[2] = Ground::Meadow;
    for layer in [Layer::Lower, Layer::Right] {
        for y in 18..=22 {
            world.plane_mut(layer)[y * 64 + 22..y * 64 + 48].fill(1);
        }
        for x in [6, 26, 30, 36, 42] {
            for y in [19, 20] {
                world.plane_mut(layer)[y * 64 + x - 1..=y * 64 + x].fill(2);
            }
        }
        world.plane_mut(layer)[21 * 64 + 6] = 1;
    }
    world.plane_mut(Layer::ObjectHigh)[19 * 64 + 36] = 0xc4;
    world.plane_mut(Layer::ObjectLow)[19 * 64 + 36] = 0x30;
    let spec = scenario(6, &[Guardhouse, Farm]);
    let mut run = Replay::mission(&mut world, &rules, spec, fixture_stock(), 1234).unwrap();
    let farm = Node { x: 26, y: 20 };
    let beyond = Node { x: 42, y: 20 };
    let inspect = |run: &Replay, expanded: bool| {
        let c = run.campaign().unwrap();
        let r = &c.rivals[0];
        let l = &r.economy;
        let view = Network {
            base: run.network().base,
            state: r.topology.clone(),
        };
        let large: Vec<_> = fields::nearby(view.base.world, l.depot.position, 16)
            .filter(|&n| l.plan_site(&view, 1, n, Farm).is_ok())
            .collect();
        assert!(large.contains(&farm));
        if expanded {
            let post = l.buildings().find(|b| b.kind == Guardhouse).unwrap();
            assert!(l.garrison_inside(post, Some(c)) > 0);
            assert!(large.contains(&beyond));
        } else {
            assert_eq!(large, [farm]);
            assert_eq!(view.queries().owner(beyond), None);
            assert_eq!(view.queries().site(Node { x: 36, y: 20 }).size, Size::Small);
        }
        l.depot.land()
    };
    let land = inspect(&run, false);
    for _ in 0..10000 {
        run.step();
        if run.network().queries().owner(beyond) == Some(1) {
            break;
        }
    }
    assert!(inspect(&run, true) > land);
}

#[test]
fn material_shortfall_and_permissions_apply_to_the_fallback_too() {
    for allow_barracks in [false, true] {
        let mut world = World::new(64, 48).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let mut spec = scenario(6, &[Sawmill, Guardhouse]);
        if allow_barracks {
            spec.enabled |= 1 << Barracks as u8;
        }
        // Enough raw stone for a guardhouse, but the mill's bill is open.
        spec.actors[1].stock.wares[Material::Stone as usize] = 3;
        let (mut n, _, mut c) = Campaign::start(&mut world, &rules, spec, fixture_stock()).unwrap();
        c.rivals[0].on_map(&mut n, |view, cpu, planner| {
            planner.think(view, cpu, &Posts::default(), 0);
            assert_eq!(cpu.buildings().next().unwrap().kind, Sawmill);
            cpu.tick += 240;
            planner.think(view, cpu, &Posts::default(), 0);
            let mut expected = vec![Sawmill];
            if allow_barracks {
                expected.push(Barracks);
            }
            assert_eq!(
                cpu.buildings().map(|b| b.kind).collect::<Vec<_>>(),
                expected
            );
            assert_eq!(cpu.depot.stock.wares[Material::Stone as usize], 3);
            assert!(view.segments().all(|(_, r)| r.steps.len() == 2));
            assert!(cpu
                .buildings()
                .all(|b| view.walk_component(b.flag) == view.walk_component(cpu.depot.flag)));
        });
    }
}

#[test]
fn an_established_frontier_buys_the_largest_useful_affordable_post() {
    // All versions use the same open, level frontier and a real first
    // garrison. Only the free stone and scenario permissions change.
    for (stone, allow, want) in [
        (30, true, Fortress),
        (8, true, Watchtower),
        (30, false, Watchtower),
        (3, true, Guardhouse),
        (0, true, Barracks),
    ] {
        let mut world = World::new(80, 56).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let mut spec = scenario(6, &[Sawmill, Guardhouse, Barracks, Watchtower]);
        if allow {
            spec.enabled |= 1 << Fortress as u8;
        }
        spec.actors[1].stock.workers[Job::Private as usize] = 50;
        let mut run = Replay::mission(&mut world, &rules, spec, fixture_stock(), 1234).unwrap();
        for _ in 0..10000 {
            run.step();
            if run.campaign().unwrap().rivals[0]
                .economy
                .buildings()
                .any(|b| b.kind == Guardhouse && b.staffed())
            {
                break;
            }
        }
        run.automate_home(|c, net, _, _| {
            let posts = &c.military.posts;
            c.rivals[0].on_map(net, |view, cpu, _| {
                assert!(cpu.buildings().any(|b| b.kind == Sawmill && b.staffed()));
                assert!(cpu.buildings().any(|b| b.kind == Guardhouse && b.staffed()));
                cpu.depot.stock.wares[Material::Stone as usize] = stone;
                let before = cpu.buildings().count();
                let mut planner = computer::Planner::default();
                for _ in 0..3 {
                    cpu.tick += 240;
                    planner.think(view, cpu, posts, 0);
                    if cpu.buildings().count() > before {
                        break;
                    }
                }
                let post = cpu.buildings().last().unwrap();
                assert_eq!(cpu.buildings().count(), before + 1);
                assert_eq!(post.kind, want, "stone={stone} allow={allow}");
            });
        });
    }
}

#[test]
fn an_isolated_site_does_not_spend_a_local_construction_slot() {
    for isolated in [false, true] {
        let mut world = World::new(80, 56).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let mut spec = scenario(6, &[Well]);
        let remote = Node { x: 31, y: 26 };
        spec.actors[1].sites = vec![
            (Node { x: 24, y: 20 }, Woodcutter),
            (Node { x: 36, y: 20 }, Woodcutter),
            (remote, Sawmill),
        ];
        if isolated {
            world.plane_mut(Layer::ObjectHigh)[23 * 80..24 * 80].fill(0xdc);
        }
        let (mut n, _, mut c) = Campaign::start(&mut world, &rules, spec, fixture_stock()).unwrap();
        assert_eq!(c.initial_failures, 0);
        c.rivals[0].on_map(&mut n, |view, cpu, planner| {
            for _ in 0..3 {
                review_transport(view, cpu);
            }
            planner.think(view, cpu, &Posts::default(), 0);
            let flag = cpu.building_at(remote).unwrap().flag;
            assert_eq!(
                view.walk_component(flag) != view.walk_component(cpu.depot.flag),
                isolated
            );
            assert_eq!(cpu.buildings().any(|b| b.kind == Well), isolated);
            assert_eq!(cpu.buildings().count(), 3 + usize::from(isolated));
        });
    }
}

#[test]
fn large_post_leaves_the_last_opening_for_a_civilian_build() {
    for civilian in [false, true] {
        let mut world = World::new(80, 56).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let mut spec = scenario(6, &[Guardhouse]);
        if civilian {
            spec.enabled |= 1 << Well as u8;
        }
        spec.actors[1].sites = vec![
            (Node { x: 24, y: 20 }, Fortress),
            (Node { x: 36, y: 20 }, Armory),
        ];
        spec.actors[1].stock.workers[Job::Private as usize] = 50;
        let (mut n, _, mut c) = Campaign::start(&mut world, &rules, spec, fixture_stock()).unwrap();
        c.rivals[0].on_map(&mut n, |view, cpu, planner| {
            assert!(review_transport(view, cpu));
            assert!(review_transport(view, cpu));
            planner.think(view, cpu, &Posts::default(), 0);
            assert_eq!(cpu.buildings().count(), 2 + usize::from(civilian));
            assert_eq!(cpu.buildings().any(|b| b.kind == Well), civilian);
        });
    }
}

#[test]
fn expanding_home_guard_is_paid_from_available_privates() {
    for available in [5, 50] {
        let mut world = World::new(80, 56).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let mut spec = scenario(6, &[]);
        spec.actors[1].sites = vec![
            (Node { x: 24, y: 20 }, Fortress),
            (Node { x: 36, y: 20 }, Armory),
        ];
        spec.actors[1].stock.workers[Job::Private as usize] = available;
        let (mut n, _, mut c) = Campaign::start(&mut world, &rules, spec, fixture_stock()).unwrap();
        c.rivals[0].on_map(&mut n, |view, cpu, planner| {
            for _ in 0..15 {
                cpu.tick += 240;
                planner.think(view, cpu, &Posts::default(), 0);
                assert_eq!(
                    cpu.depot.stock.workers[Job::Private as usize]
                        + u16::from(cpu.management().reserve(0).0),
                    available
                );
            }
            let expected = if available == 5 {
                1
            } else {
                Fortress.garrison()
            };
            assert_eq!(cpu.management().reserve(0), (expected, expected));
        });
    }
}

#[test]
fn a_fortress_only_opening_does_not_spend_the_whole_districts_reserve() {
    let mut world = World::new(80, 56).unwrap();
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut spec = scenario(6, &[Fortress]);
    spec.actors[1].stock.workers[Job::Private as usize] = 50;
    let mut run = Replay::mission(&mut world, &rules, spec, fixture_stock(), 1234).unwrap();
    for _ in 0..20000 {
        run.step();
    }
    let l = &run.campaign().unwrap().rivals[0].economy;
    assert_eq!(l.buildings().count(), 1);
    let post = l.buildings().next().unwrap();
    assert_eq!(post.kind, Fortress);
    assert!(post.staffed());
    assert_eq!(
        l.economy().stones_used,
        u64::from(Fortress.cost(Material::Stone))
    );
}

#[test]
fn a_depleted_quarry_releases_capacity_only_for_a_reachable_crewed_patch() {
    // Two single stones are farther apart than the diameter of a mason's
    // search. There is ample stone in storage throughout the trial.
    for masons in [1, 2] {
        let mut world = World::new(64, 48).unwrap();
        let rules = WorldRules::uniform_fixture(Ground::Meadow);
        let mut spec = scenario(6, &[Quarry]);
        spec.actors[1].stock.workers[Job::Stonemason as usize] = masons;
        for x in [20, 40] {
            world.plane_mut(Layer::ObjectHigh)[20 * 64 + x] = 0xcc;
            world.plane_mut(Layer::ObjectLow)[20 * 64 + x] = 1;
        }
        let mut run = Replay::mission(&mut world, &rules, spec, fixture_stock(), 1234).unwrap();
        for _ in 0..10000 {
            run.step();
        }
        let l = &run.campaign().unwrap().rivals[0].economy;
        assert_eq!(l.production_stats().quarried, u64::from(masons));
        assert_eq!(l.buildings().count(), usize::from(masons));
        assert!(l.buildings().all(|b| b.kind == Quarry && b.exhausted));
        assert_eq!(l.depot.stock.wares[Material::Stone as usize], 20 + masons);
    }
}
