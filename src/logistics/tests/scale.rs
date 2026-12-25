//! Synthetic territory only. Workers and cargo use the ordinary depot gate.
use super::*;
use crate::sim::replay::save::{Save, Scenario};
use std::time::Instant;

#[path = "../../display/benchmark.rs"]
mod benchmark;

// Give the X11 benchmark the same staffed network as the headless soak.
fn with_grid(side: i32, sites: i32, measure: impl FnOnce(Replay<'_>, &dyn Fn(i32, i32) -> Node)) {
    let mut w = World::new(128, 128).unwrap();
    let r = WorldRules::uniform_fixture(Ground::Meadow);
    let at = Node { x: 48, y: 16 };
    let mut s = fixture(1500, 1000);
    s.inventory.wares[Material::Stone as usize] = 1000;
    s.inventory.wares[Material::Grain as usize] = 1000;
    for job in [Job::Builder, Job::Miller] {
        s.inventory.workers[job as usize] = 100;
    }
    let (_, mut l) = Logistics::found(&mut w, &r, at, s).unwrap();
    let mut w = w.with_fixture_owner(0).unwrap();
    for b in w.plane_mut(Layer::Right) {
        *b &= 0x7f;
    }
    let mut net = Network::new(&w, &r);
    let origin = w.neighbour(at, SouthEast);
    assert_eq!(net.depot_entrance(origin, 0), l.depot.flag);
    let point = |x: i32, y: i32| {
        w.wrap(Node {
            x: origin.x + 4 * x - 2 * y,
            y: origin.y + 4 * y,
        })
    };
    for y in 0..side {
        for x in 0..side {
            if (x, y) != (0, 0) {
                l.edit(&mut net, 0, Edit::Place(point(x, y))).unwrap();
            }
        }
    }
    for y in 0..side {
        for x in 0..side {
            for d in [East, SouthWest] {
                if (d == East && x == side - 1) || (d == SouthWest && y == side - 1) {
                    continue;
                }
                let f = net.flag_at(point(x, y)).unwrap();
                l.edit(&mut net, 0, Edit::Begin(f, Kind::Land)).unwrap();
                for _ in 0..4 {
                    l.edit(&mut net, 0, Edit::Step(d)).unwrap();
                }
                assert!(net.draft().is_none());
            }
        }
    }
    // Distribute sites over both grid axes, near and far from the depot.
    for i in 1..=sites {
        let k = i * (side * side - 1) / sites;
        let gate = point(k % side, k / side);
        let pos = w.neighbour(gate, NorthWest);
        l.found_site(&mut net, 0, pos, BuildingKind::Mill).unwrap();
    }
    measure(Replay::prepared(net, l, 1234), &point);
}

#[test]
#[ignore = "extended headless economy benchmark, use release mode"]
fn linked_mills() {
    let large = std::env::var_os("S2_LARGE_SOAK").is_some();
    let (side, sites, ticks) = if large {
        (24, 100, 100_000)
    } else {
        (8, 16, 30_000)
    };
    with_grid(side, sites, |run, point| {
        soak(run, point, side, sites, ticks, large)
    });
}

fn soak(
    mut run: Replay<'_>,
    point: &dyn Fn(i32, i32) -> Node,
    side: i32,
    sites: i32,
    ticks: u64,
    large: bool,
) {
    let mut resumed = None;
    let mut roundtrips = Vec::new();
    let mut times = Vec::new();
    let mut peak = 0;
    let mut previous = 0;
    let mut recent = 0;
    for i in 1..=ticks {
        let start = Instant::now();
        let events = run.step();
        times.push(start.elapsed().as_nanos());
        if let Some((until, twin)) = &mut resumed {
            let twin: &mut Replay<'_> = twin;
            assert_eq!(events, twin.step());
            if *until == i {
                assert_eq!(run.checkpoint(), twin.checkpoint());
                resumed = None;
            }
        }
        let l = run.logistics().unwrap();
        peak = peak.max(l.workers.len());
        if i % 5000 == 0 {
            if i % 10_000 == 0 {
                let delivered = l.counts.delivered;
                println!(
                    "tick={i} built={} delivered_in_window={} queued={}",
                    l.economy().built,
                    delivered - previous,
                    l.requests.len()
                );
                recent = delivered - previous;
                previous = delivered;
            }
            l.works.check_demand();
            super::economy::conserved(
                l,
                &[
                    (Material::Grain, 1000),
                    (Material::Flour, 0),
                    (Material::Board, 1000),
                    (Material::Stone, 1000),
                ],
            );
        }
        if i % 5000 == 0 {
            let start = Instant::now();
            let bytes = Save::capture(&run, "stress.wld", Scenario::Settlement)
                .unwrap()
                .encode()
                .unwrap();
            let twin = Save::decode(&bytes)
                .unwrap()
                .resume(&run)
                .unwrap_or_else(|e| panic!("tick {i}: {e}"));
            roundtrips.push((bytes.len(), start.elapsed().as_micros()));
            assert_eq!(run.checkpoint(), twin.checkpoint());
            resumed = Some((i + 250, twin));
        }
    }
    let l = run.logistics().unwrap();
    let net = run.network();
    println!(
        "native snapshots={} last (bytes, us)={:?}",
        roundtrips.len(),
        roundtrips.last()
    );
    let mut route_times = Vec::new();
    let mut expansions = 0;
    for i in 1..=128 {
        let f = net
            .flag_at(point(i % side, (i * 7 + i / side) % side))
            .unwrap();
        let start = Instant::now();
        let result = net
            .search(
                l.depot.flag,
                f,
                Mode::Ware,
                crate::roads::FIND_LIMIT,
                l.load(),
            )
            .unwrap();
        route_times.push(start.elapsed().as_nanos());
        expansions += result.stats.expanded;
    }
    let stats = |samples: &mut Vec<u128>| {
        samples.sort_unstable();
        (
            samples[samples.len() / 2],
            samples[samples.len() * 95 / 100],
            samples[samples.len() * 99 / 100],
        )
    };
    let mut waiting = [0; 3];
    for id in l.stalled(2400) {
        waiting[match l.wares[&id].location {
            Location::Reserved => 0,
            Location::Flag { .. } => 1,
            Location::Carried(_) => 2,
        }] += 1;
    }
    println!("waiting [HQ, flag, carried] {waiting:?}");
    println!("mills seed=1234 ticks={ticks} grid={:?} sites={sites} built={} peak_workers={peak} exchanges={} staffed_roads={} deliveries={} stored_flour={} stalled_2400={} tick_ns={:?} route_ns={:?} expanded={expansions}",net.counts(),l.economy().built,l.counts.exchanges,l.counts.recruited,l.counts.delivered,l.production_stats().stored[Material::Flour as usize],l.stalled(2400).count(),stats(&mut times),stats(&mut route_times));
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        println!(
            "{}",
            status
                .lines()
                .find(|line| line.starts_with("VmHWM:"))
                .unwrap_or_default()
        );
    }
    assert_eq!(l.unstaffed(), 0);
    assert!(recent > 0, "no deliveries in the last 10,000 ticks");
    if large {
        assert!(l.counts.exchanges > 0);
        assert!(
            l.economy().built > 33,
            "construction stopped behind production orders"
        );
    }
    assert!(l.production_stats().stored[Material::Flour as usize] > 0);
}
