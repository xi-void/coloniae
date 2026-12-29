//! Same map, seed, bread line and first mine. Only the challenged
//! prerequisite, available buyers or a scenario permission changes.
use super::*;
use crate::{assets::mission::Start, world::Ground};
use BuildingKind::*;
use Material::*;

const BAKER: Node = Node { x: 34, y: 20 };
const SOURCE: Node = Node { x: 26, y: 20 };
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Case {
    Cut,
    Tool,
    Dry,
    Capacity,
}

fn setup(case: Case, allowed: bool) -> (World, WorldRules, Mission) {
    let mut w = World::new(64, 48).unwrap();
    let mut r = WorldRules::uniform_fixture(Ground::Meadow);
    r.grounds[1] = Ground::Mountain1;
    w.plane_mut(Layer::Resources).fill(0x27);
    let at = |n: Node| (n.x + 64 * n.y) as usize;
    if case == Case::Dry {
        for p in fields::nearby(&w, SOURCE, 2)
            .chain([SOURCE])
            .collect::<Vec<_>>()
        {
            w.plane_mut(Layer::Resources)[at(p)] = 0;
        }
    }
    let mut sites = vec![(BAKER, Bakery), (SOURCE, Well)];
    let mines = [
        Node { x: 30, y: 15 },
        Node { x: 30, y: 25 },
        Node { x: 25, y: 24 },
        Node { x: 35, y: 16 },
    ];
    for p in mines
        .into_iter()
        .take(if case == Case::Capacity { 4 } else { 1 })
    {
        use Direction::*;
        for (layer, n) in [
            (Layer::Lower, p.adjacent(NorthEast)),
            (Layer::Right, p),
            (Layer::Lower, p),
            (Layer::Right, p.adjacent(West)),
            (Layer::Lower, p.adjacent(NorthWest)),
            (Layer::Right, p.adjacent(NorthWest)),
        ] {
            w.plane_mut(layer)[at(n)] = 1;
        }
        let deposit: Vec<_> = fields::nearby(&w, p, 2).chain([p]).collect();
        for n in deposit {
            w.plane_mut(Layer::Resources)[at(n)] = 0x4f;
        }
        sites.push((p, IronMine));
    }
    let mut stock = Inventory::default();
    for (m, n) in [
        (Board, 40),
        (Stone, 40),
        (Flour, 500),
        (Water, if case == Case::Dry { 0 } else { 500 }),
        (Ore, 1),
        (Coal, 1),
    ] {
        stock.wares[m as usize] = n;
    }
    for (job, n) in [
        (Job::Helper, 60),
        (Job::Builder, 5),
        (Job::Baker, if case == Case::Tool { 0 } else { 2 }),
        (Job::Metalworker, 1),
        (Job::Founder, 1),
        (Job::Miner, 4),
    ] {
        stock.workers[job as usize] = n;
    }
    let enabled = [Bakery, Well, Metalworks, Smelter]
        .into_iter()
        .filter(|&k| {
            allowed
                || !matches!(
                    (case, k),
                    (Case::Tool, Metalworks) | (Case::Dry, Well) | (Case::Capacity, Bakery)
                )
        })
        .fold(0, |mask, k| mask | (1 << k as u8));
    let spec = Mission {
        chapter: 1,
        enabled,
        actors: vec![
            Start {
                hq: Some(Node { x: 6, y: 20 }),
                ..Default::default()
            },
            Start {
                hq: Some(Node { x: 30, y: 20 }),
                stock,
                sites,
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    (w, r, spec)
}

fn cut(run: &mut Replay) {
    run.automate_home(|c, net, l, _| {
        c.rivals[0].on_map(net, |v, cpu, _| {
            let f = cpu.building_at(BAKER).unwrap().flag;
            let roads: Vec<_> = v.flag(f).unwrap().exits.iter().flatten().copied().collect();
            assert!(!roads.is_empty());
            for id in roads {
                cpu.edit(v, 1, Edit::RemoveRoad(id)).unwrap();
            }
            assert_ne!(v.walk_component(f), v.walk_component(cpu.depot.flag));
        });
        c.sync_occupancy(net, l);
    });
}

fn results(l: &Logistics) -> [u64; 4] {
    let s = l.production_stats();
    [
        l.counts().delivered,
        s.produced[Bread as usize],
        s.used[Bread as usize],
        s.produced[Ore as usize],
    ]
}

fn trial(case: Case, allowed: bool, end: u64) -> [u64; 4] {
    let (mut w, rules, spec) = setup(case, allowed);
    let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 1234).unwrap();
    assert_eq!(run.campaign().unwrap().initial_failures, 0);
    let mut before = [0; 4];
    let mut twin: Option<Replay> = None;
    let restore = match case {
        Case::Dry => 3000,
        Case::Tool => 6000,
        _ => 12000,
    };
    let mut increase = None;
    for t in 1..=end {
        run.step();
        if case == Case::Cut && t == 12000 {
            cut(&mut run);
        }
        let l = &run.campaign().unwrap().rivals[0].economy;
        if t == 6000 && case == Case::Tool {
            assert_eq!(
                l.building_at(BAKER).unwrap().blocked,
                Some(Blocker::NoWorker(Job::Baker))
            );
            assert_eq!(l.production_stats().produced[Bread as usize], 0);
        }
        if t == 6000 && case == Case::Dry {
            assert!(l.building_at(SOURCE).unwrap().exhausted);
        }
        if t == 6000 && case == Case::Capacity {
            assert!(l.buildings().any(|b| b.blocked == Some(Blocker::NoFood)));
            assert!(l.building_at(BAKER).unwrap().productivity >= 60);
        }
        if t == restore {
            before = results(l);
            let bytes = Save::capture(&run, "MISS200.WLD", Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap();
            let copy = Save::decode(&bytes).unwrap().resume(&run).unwrap();
            assert!(run.checkpoint() == copy.checkpoint());
            twin = Some(copy);
        } else if let Some(copy) = &mut twin {
            copy.step();
            if t == restore + 5000 {
                assert!(run.checkpoint() == copy.checkpoint());
                twin = None;
            }
        }
        if increase.is_none() && l.buildings().filter(|b| b.kind == Bakery).count() > 1 {
            increase = Some(t);
            assert!(case == Case::Capacity && allowed);
            assert!(t >= 8640);
        }
    }
    let r = &run.campaign().unwrap().rivals[0];
    let l = &r.economy;
    let s = l.production_stats();
    let count = |k| l.buildings().filter(|b| b.kind == k).count();
    let got = results(l);
    eprintln!("{case:?} allowed={allowed} tick={end} before={before:?} after={got:?} second_bakery={increase:?}");
    assert_eq!(
        count(Bakery),
        1 + usize::from(case == Case::Capacity && allowed)
    );
    assert_eq!(count(Well), 1 + usize::from(case == Case::Dry && allowed));
    for k in [Metalworks, Smelter] {
        assert_eq!(count(k), usize::from(case == Case::Tool && allowed));
    }
    assert_eq!(count(IronMine), if case == Case::Capacity { 4 } else { 1 });
    if case == Case::Tool {
        for n in [
            s.produced[Iron as usize],
            s.produced[RollingPin as usize],
            s.equipped[RollingPin as usize],
            s.tools,
        ] {
            assert_eq!(n, u64::from(allowed));
        }
    }
    if allowed || case == Case::Capacity {
        assert!(l.building_at(BAKER).unwrap().staffed());
        for (now, old) in got.into_iter().zip(before) {
            assert!(now > old);
        }
    } else {
        assert_eq!(got[1..], [0, 0, 0]);
    }
    // Only the mines consume bread. The remainder is stored, waiting
    // inside a building or represented by one physical load.
    let bread = Bread as usize;
    let held = l
        .buildings()
        .map(|b| u64::from(b.stock[bread]) + u64::from(b.pending_output() == Some(Bread)))
        .sum::<u64>();
    let cargo = l
        .wares()
        .filter(|(_, w)| w.material == Bread && w.location != Location::Reserved)
        .count() as u64;
    assert_eq!(
        s.produced[bread],
        s.used[bread] + u64::from(l.depot.stock.wares[bread]) + held + cargo
    );
    got
}

fn verify(end: u64) {
    for case in [Case::Tool, Case::Cut, Case::Dry, Case::Capacity] {
        let active = trial(case, true, end);
        if case != Case::Cut {
            let limited = trial(case, false, end);
            if case == Case::Capacity {
                assert!(active[2] > limited[2] && active[3] > limited[3]);
            }
        }
    }
}
#[test]
fn matched_production() {
    verify(25000);
}

#[test]
#[ignore = "100k production and capacity controls"]
fn matched_production_soak() {
    verify(100000);
}

#[test]
fn groundwater_is_unknown_until_the_worker_searches() {
    let orders = |empty: bool| {
        let (mut w, rules, spec) = setup(Case::Dry, true);
        if empty {
            for tile in w.plane_mut(Layer::Resources) {
                if *tile == 0x27 {
                    *tile = 0;
                }
            }
        }
        let mut run = Replay::mission(&mut w, &rules, spec, fixture_stock(), 1234).unwrap();
        let mut replacement = None;
        for t in 1..=15_000 {
            run.step();
            let l = &run.campaign().unwrap().rivals[0].economy;
            if replacement.is_none() {
                if let Some(b) = l
                    .buildings()
                    .find(|b| b.kind == Well && b.position != SOURCE)
                {
                    assert!(l.building_at(SOURCE).unwrap().exhausted);
                    replacement = Some((t, b.position));
                }
            }
        }
        let l = &run.campaign().unwrap().rivals[0].economy;
        assert_eq!(l.buildings().filter(|b| b.kind == Well).count(), 2);
        assert_eq!(l.production_stats().produced[Water as usize] == 0, empty);
        replacement.unwrap()
    };
    assert_eq!(orders(true), orders(false));
}
