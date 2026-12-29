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
            planner.think(view, cpu);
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
                planner.think(view, cpu);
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
        for x in [6, 25, 30, 37, 43] {
            for y in [19, 20] {
                world.plane_mut(layer)[y * 64 + x - 1..=y * 64 + x].fill(2);
            }
        }
        world.plane_mut(layer)[21 * 64 + 6] = 1;
    }
    world.plane_mut(Layer::ObjectHigh)[19 * 64 + 37] = 0xc4;
    world.plane_mut(Layer::ObjectLow)[19 * 64 + 37] = 0x30;
    let spec = scenario(6, &[Guardhouse, Farm]);
    let mut run = Replay::mission(&mut world, &rules, spec, fixture_stock(), 1234).unwrap();
    let farm = Node { x: 25, y: 20 };
    let beyond = Node { x: 43, y: 20 };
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
            assert_eq!(view.queries().site(Node { x: 37, y: 20 }).size, Size::Small);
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
            planner.think(view, cpu);
            assert_eq!(cpu.buildings().next().unwrap().kind, Sawmill);
            cpu.tick += 240;
            planner.think(view, cpu);
            let mut expected = vec![Sawmill];
            if allow_barracks {
                expected.push(Barracks);
            }
            assert_eq!(
                cpu.buildings().map(|b| b.kind).collect::<Vec<_>>(),
                expected
            );
            assert_eq!(cpu.depot.stock.wares[Material::Stone as usize], 3);
            assert_eq!(view.segments().count(), expected.len());
        });
    }
}
