use super::*;
use crate::{
    assets::mission::{ComputerBarrier, Start},
    world::{Ground, Queries, Size},
};
use BuildingKind::*;

fn barrier(x: i32, y: i32, radius: u16) -> ComputerBarrier {
    ComputerBarrier {
        center: Node { x, y },
        radius,
    }
}

#[test]
fn computer_barriers_ignore_stagger_and_do_not_wrap() {
    let w = World::new(64, 48).unwrap();
    for y in [20, 21] {
        let b = barrier(20, y, 10);
        let at = |dx, dy| Node {
            x: 20 + dx,
            y: y + dy,
        };
        assert!(b.contains(at(0, 0)));
        assert!(b.contains(at(9, 0)));
        assert!(!b.contains(at(10, 0)));
        assert!(!b.contains(at(11, 0)));
        assert!(b.contains(at(-7, -7))); // sqrt(98) truncates to 9
        assert!(!b.contains(at(6, 8)));
        assert!(!b.contains(at(1, -10)));
        assert_eq!(
            territory::distance(&w, b.center, at(7, 7)),
            if y == 20 { 11 } else { 10 }
        );
        assert!(b.contains(at(7, 7)));
    }
    let b = barrier(0, 0, 2);
    for p in [
        Node { x: 63, y: 0 },
        Node { x: 0, y: 47 },
        Node { x: 63, y: 47 },
    ] {
        assert_eq!(territory::distance(&w, b.center, p), 1);
        assert!(!b.contains(p));
        assert!(!barrier(p.x, p.y, 2).contains(b.center));
    }
}

fn scenario(
    enabled: u32,
    barriers: &[ComputerBarrier],
    test: impl FnOnce(&mut Network, &mut Logistics, &mut Campaign),
) {
    let mut world = World::new(64, 48).unwrap();
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut stock = Inventory::default();
    stock.wares[BOARD] = 20;
    stock.wares[Material::Stone as usize] = 20;
    stock.workers[Job::Private as usize] = 2;
    stock.workers[HELPER] = 8;
    let spec = Mission {
        chapter: 1,
        enabled,
        actors: [12, 42]
            .map(|x| Start {
                hq: Some(Node { x, y: 20 }),
                stock: stock.clone(),
                ..Default::default()
            })
            .into(),
        barriers: barriers.into(),
        ..Default::default()
    };
    let (mut n, mut l, mut c) = Campaign::start(&mut world, &rules, spec, fixture_stock()).unwrap();
    test(&mut n, &mut l, &mut c)
}

#[test]
fn computer_barriers_bind_site_checks_and_commits_but_exempt_humans() {
    let zones = [barrier(12, 20, 12), barrier(46, 20, 3), barrier(49, 20, 2)];
    scenario(u32::MAX, &zones, |net, home, c| {
        assert!(home
            .plan_site(net, 0, Node { x: 18, y: 20 }, Fortress)
            .is_ok());
        c.rivals[0].on_map(net, |view, cpu, _| {
            let at = Node { x: 48, y: 20 };
            for kind in [Sawmill, Lookout, Catapult] {
                assert!(cpu.plan_site(view, 1, at, kind).is_ok());
            }
            for kind in [Barracks, Guardhouse, Watchtower, Fortress] {
                assert_eq!(
                    cpu.plan_site(view, 1, at, kind),
                    Err(SiteError::InvalidSite)
                );
                assert_eq!(
                    cpu.found_site(view, 1, at, kind),
                    Err(SiteError::InvalidSite)
                );
            }
            assert!(cpu.building_at(at).is_none());
            // Only the second of the overlapping circles covers this node.
            let alias = Node {
                x: 49 + view.base.world.width(),
                y: 20,
            };
            assert_eq!(
                cpu.found_site(view, 1, alias, Barracks),
                Err(SiteError::InvalidSite)
            );
        });
    });
}

#[test]
fn computer_barriers_check_the_building_not_the_flag() {
    let at = Node { x: 48, y: 20 };
    for (y, allowed) in [(20, false), (21, true)] {
        scenario(u32::MAX, &[barrier(48, y, 1)], |net, _, c| {
            c.rivals[0].on_map(net, |view, cpu, _| {
                assert_eq!(cpu.found_site(view, 1, at, Guardhouse).is_ok(), allowed);
            });
        });
    }
}

#[test]
fn computer_barriers_allow_the_planner_to_build_industry() {
    for (kind, restricted) in [(Sawmill, true), (Guardhouse, true), (Guardhouse, false)] {
        let zones = [barrier(42, 20, 12)];
        scenario(
            1 << kind as u8,
            if restricted { &zones } else { &[] },
            |net, _, c| {
                c.rivals[0].on_map(net, |view, cpu, planner| {
                    planner.think(view, cpu, &Posts::default(), 0);
                    assert_eq!(
                        cpu.buildings().next().map(|b| b.kind),
                        (!restricted || kind == Sawmill).then_some(kind)
                    );
                });
            },
        );
    }
}

#[test]
#[ignore = "requires German Gold campaign files"]
fn roman_x_computer_barriers() {
    let root = installation();
    let spec = Mission::load(&root, 10).unwrap();
    let mut map = Map::load(&root.join(spec.path())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let w = &map.world;
    let q = Queries::new(w, &rules);
    assert_eq!((w.width(), w.height()), (128, 128));
    let [south, north] = *spec.barriers else {
        unreachable!()
    };
    assert!(south.center.y - north.center.y > 20); // disjoint footprints
    for (b, small_sites, large_sites) in [(south, [21, 5], [21, 2]), (north, [19, 4], [12, 3])] {
        let mut totals = [0; 4];
        let mut stored = [0; 2];
        let mut plots = [0; 2];
        let mut large = [0; 2];
        for y in 0..w.height() {
            for x in 0..w.width() {
                let n = Node { x, y };
                let old = territory::distance(w, n, b.center) <= i32::from(b.radius);
                let new = b.contains(n);
                totals[2 * usize::from(new) + usize::from(old)] += 1;
                if old != new {
                    let i = usize::from(new);
                    stored[i] += usize::from(matches!(w.get(Layer::Sites, n) & 7, 2..=4));
                    let site = q.site(n);
                    plots[i] += usize::from(site.allows(Size::Small));
                    large[i] += usize::from(site.allows(Size::Large));
                }
            }
        }
        eprintln!("{b:?} [neither, released, blocked, both]={totals:?} stored={stored:?} plots={plots:?} large={large:?}");
        assert_eq!(totals, [16043, 36, 10, 295]);
        assert_eq!(stored, small_sites);
        assert_eq!(plots, small_sites);
        assert_eq!(large, large_sites);
    }
    let (mut net, _, mut c) = Campaign::start(
        &mut map.world,
        &rules,
        spec,
        GoldStart::load(&root, Stock::Normal).unwrap(),
    )
    .unwrap();
    // A scripted fortress stands at the southern center before autonomous play.
    assert_eq!(
        c.rivals[0].economy.building_at(south.center).unwrap().kind,
        Fortress
    );
    // Filter for initial ownership, spacing, flags and terrain before
    // measuring the change in each planner's nine-ring HQ search.
    for r in &mut c.rivals {
        r.on_map(&mut net, |view, cpu, _| {
            let mut unrestricted = cpu.clone();
            unrestricted.computer_barriers = Default::default();
            let owner = cpu.depot.owner;
            let mut counts = [0; 4];
            for n in fields::nearby(view.base.world, cpu.depot.position, 9) {
                if unrestricted.plan_site(view, owner, n, Guardhouse).is_err() {
                    continue;
                }
                let old = c.spec.barriers.iter().any(|b| {
                    territory::distance(view.base.world, n, b.center) <= i32::from(b.radius)
                });
                let new = cpu.plan_site(view, owner, n, Guardhouse).is_err();
                assert_eq!(new, c.spec.barriers.iter().any(|b| b.contains(n)));
                counts[2 * usize::from(new) + usize::from(old)] += 1;
            }
            eprintln!("opening player {owner} [neither, released, blocked, both]={counts:?}");
            assert_eq!(
                counts,
                if owner == 1 {
                    [48, 8, 1, 9]
                } else {
                    [29, 0, 0, 0]
                }
            );
        })
    }
}
