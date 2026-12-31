//! Isolate competition for the same hundred iron bars. All buildings
//! start as foundations. Roads, staffing and freight are autonomous.
use super::*;
use crate::{assets::mission::Start, world::Ground};
use BuildingKind::*;
use Material::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    Idle,
    Weapons,
    Competing,
    Shared,
}

fn district(case: Case) -> Mission {
    let mut stock = Inventory::default();
    for (m, n) in [
        (Board, 160),
        (Stone, 50),
        (Iron, 100),
        (Coal, 100),
        (Beer, 60),
        (Water, 120),
        (Flour, 120),
    ] {
        stock.wares[m as usize] = n;
    }
    for (j, n) in [
        (Job::Helper, 80),
        (Job::Builder, 6),
        (Job::Metalworker, 2),
        (Job::Armorer, 1),
    ] {
        stock.workers[j as usize] = n;
    }
    let mut sites = vec![(Node { x: 25, y: 24 }, Metalworks)];
    if case != Case::Idle {
        sites.push((Node { x: 35, y: 24 }, Armory));
    }
    if matches!(case, Case::Competing | Case::Shared) {
        sites.extend([
            (Node { x: 30, y: 19 }, Bakery),
            (Node { x: 30, y: 29 }, Bakery),
            (Node { x: 25, y: 29 }, Farm),
            (Node { x: 35, y: 19 }, Storehouse),
        ]);
        if case == Case::Shared {
            sites.push((Node { x: 33, y: 27 }, Metalworks));
            stock.workers[Job::Baker as usize] = 1;
            stock.wares[Scythe as usize] = 1;
        }
    }
    Mission {
        chapter: 1,
        enabled: 1 << Metalworks as usize,
        actors: vec![
            Start {
                hq: Some(Node { x: 6, y: 24 }),
                ..Default::default()
            },
            Start {
                hq: Some(Node { x: 30, y: 24 }),
                stock,
                sites,
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

fn trial(case: Case, end: u64) {
    let mut w = World::new(64, 48).unwrap();
    let rules = WorldRules::uniform_fixture(Ground::Meadow);
    let mut run = Replay::mission(&mut w, &rules, district(case), fixture_stock(), 1234).unwrap();
    assert_eq!(run.campaign().unwrap().initial_failures, 0);
    run.automate_home(|_, _, l, _| {
        l.adjust(0, Priority::Input(Armory, Iron), false).unwrap();
        l.adjust(0, Priority::Tool(Saw), true).unwrap();
    });
    let home = run.logistics().unwrap().priorities().clone();
    let iron_weights = |l: &Logistics| {
        [Armory, Metalworks].map(|kind| l.priorities().get(Priority::Input(kind, Iron)).unwrap())
    };
    let normal = iron_weights(&run.campaign().unwrap().rivals[0].economy);
    let mut shifted = false;
    let mut paid = None;
    let mut shipped = false;
    let mut twin: Option<(u64, Replay)> = None;
    for t in 1..=end {
        run.step();
        if let Some((until, ref mut copy)) = twin {
            copy.step();
            if t == until {
                assert!(copy.checkpoint() == run.checkpoint());
                twin = None;
            }
        }
        let l = &run.campaign().unwrap().rivals[0].economy;
        let mut checkpoint = false;
        if !shifted && iron_weights(l) != normal {
            assert_eq!(iron_weights(l), [0, 100]);
            assert!(l.buildings().any(|b| b.kind == Metalworks
                && l.management().producing(b.flag)
                && b.stock[Iron as usize] == 0
                && b.inbound[Iron as usize] == 0));
            let selected: Vec<_> = Material::TOOLS
                .into_iter()
                .filter(|&m| l.priorities().get(Priority::Tool(m)) != Some(0))
                .collect();
            assert!(matches!(selected.as_slice(), [RollingPin] | [Scythe]));
            assert_eq!(l.priorities().get(Priority::Tool(selected[0])), Some(100));
            shifted = true;
            checkpoint = case == Case::Competing;
        }
        if case == Case::Shared && (!shipped || paid.is_none()) {
            let started = l
                .buildings()
                .any(|b| b.kind == Metalworks && b.started.is_some());
            if started && paid.is_none() {
                paid = Some(t);
                checkpoint = true;
            }
            if l.wares().any(|(_, w)| {
                w.material == RollingPin && w.to_building && l.controls_store(w.target)
            }) {
                shipped = true;
            }
        }
        if checkpoint {
            let bytes = Save::capture(&run, "MISS200.WLD", Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap();
            let copy = Save::decode(&bytes).unwrap().resume(&run).unwrap();
            assert!(copy.checkpoint() == run.checkpoint());
            twin = Some((t + 4000, copy));
        }
    }
    let c = run.campaign().unwrap();
    let l = &c.rivals[0].economy;
    let s = l.production_stats();
    let all = Overview::count(run.logistics().unwrap(), l, Some(c));
    let tools: Vec<_> = Material::TOOLS
        .into_iter()
        .filter_map(|m| {
            let i = m as usize;
            (s.produced[i] + s.equipped[i] + u64::from(all.wares[i]) > 0).then_some((
                m,
                s.produced[i],
                s.equipped[i],
                all.wares[i],
            ))
        })
        .collect();
    let iron = Iron as usize;
    let held: u32 = l
        .buildings()
        .filter(|b| b.kind == Metalworks)
        .map(|b| u32::from(b.stock[iron]))
        .sum();
    let vacancies = l
        .buildings()
        .filter(|b| b.stage == Stage::Ready && !b.kind.store() && b.assigned.is_none())
        .count();
    eprintln!("{case:?} {end} tools={tools:?} iron={} used={} buffered={held} boards={} weapons={}/{} ready={} stores={} empty={vacancies} land={} bread={} grain={}",
            all.wares[iron],s.used[iron],s.used[Board as usize],s.produced[Sword as usize],s.produced[Shield as usize],all.buildings.iter().sum::<u32>(),l.depots().count(),l.depot.land,s.produced[Bread as usize],s.produced[Grain as usize]);
    let pins = match case {
        Case::Competing => 2,
        Case::Shared => 1,
        _ => 0,
    };
    let scythes = u64::from(case == Case::Competing);
    assert_eq!(shifted, pins > 0);
    assert_eq!(iron_weights(l), normal);
    assert!(twin.is_none());
    assert_eq!(s.produced[RollingPin as usize], pins);
    assert_eq!(s.equipped[RollingPin as usize], pins);
    assert_eq!(s.produced[Scythe as usize], scythes);
    assert_eq!(s.equipped[Scythe as usize], u64::from(pins > 0));
    assert_eq!(s.tools, pins + scythes);
    assert_eq!(s.used[Board as usize], s.tools);
    assert_eq!(u64::from(all.wares[iron]) + s.used[iron], 100);
    assert_eq!(vacancies, 0);
    assert_eq!(l.depots().count(), 1 + usize::from(pins > 0));
    assert!(l
        .buildings()
        .all(|b| b.stage == Stage::Ready && (b.kind.store() || b.staffed())));
    assert!(l
        .buildings()
        .filter(|b| b.kind == Metalworks)
        .all(|b| !l.management().producing(b.flag) && b.started.is_none()));
    assert!(Material::TOOLS
        .into_iter()
        .all(|m| all.wares[m as usize] == 0 && l.priorities().get(Priority::Tool(m)) == Some(0)));
    let weapons = s.produced[Sword as usize] + s.produced[Shield as usize];
    if case == Case::Idle {
        assert_eq!(s.used[iron], 0);
        assert_eq!(l.depot.stock.wares[iron], 100);
        assert_eq!(
            l.depot.stock.wares[Board as usize],
            160 - u16::from(Metalworks.cost(Board))
        );
    } else {
        assert!(weapons > 0);
    }
    if end == 100000 {
        assert_eq!(s.used[iron], s.tools + weapons);
        if case != Case::Idle {
            assert_eq!(all.wares[iron], held);
            assert!(weapons >= 100 - s.tools - u64::from(Metalworks.capacity(Iron)));
        }
        if case == Case::Weapons {
            assert_eq!(weapons, 100);
        }
    }
    assert_eq!(&home, run.logistics().unwrap().priorities());
    if case == Case::Shared {
        assert!(paid.is_some() && shipped);
    }
}

#[test]
fn one_batch_per_missing_tool() {
    for case in [Case::Idle, Case::Competing, Case::Shared] {
        trial(case, 25000);
    }
}

#[test]
#[ignore = "100k tool and armory controls"]
fn tool_soak() {
    for case in [Case::Idle, Case::Weapons, Case::Competing, Case::Shared] {
        trial(case, 100000);
    }
}
