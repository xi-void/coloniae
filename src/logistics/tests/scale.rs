//! Synthetic territory only. Workers and cargo use the ordinary depot gate.
use super::*;
use crate::sim::replay::save::{Save, Scenario};
use std::time::Instant;

#[cfg(target_os = "linux")]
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

#[test]
#[ignore = "extended dynamic economy benchmark, use release mode"]
fn repeated_freight_cuts() {
    use Material::{Board, Flour, Grain, Stone};
    let large = std::env::var_os("S2_LARGE_SOAK").is_some();
    let (side, sites, cycles) = if large { (24, 100, 12) } else { (8, 16, 5) };
    with_grid(side, sites, |mut run, _| {
        let home = run.logistics().unwrap().depot.flag;
        let mut peak_pending = 0;
        let mut edits = 0;
        let mut throughput = Vec::new();
        let mut previous = Counts::default();
        let audit = |run: &Replay| {
            let l = run.logistics().unwrap();
            l.validate(run.network(), l.tick).unwrap();
            l.works.check_demand();
            super::economy::conserved(
                l,
                &[(Grain, 1000), (Flour, 0), (Board, 1000), (Stone, 1000)],
            );
            for (id, v) in l.wares() {
                if let Location::Flag { flag, .. } = v.location {
                    if v.target != flag && v.next.is_none() {
                        assert!(l.unassigned.contains(&id) && v.claimed_by.is_none());
                    }
                }
            }
        };
        let start = Instant::now();
        for cycle in 0..cycles {
            for i in 0..3000 {
                assert!(run.step().is_empty());
                if i % 250 == 0 {
                    audit(&run);
                }
            }
            let l = run.logistics().unwrap();
            println!(
                "before cut {} tick={} unstaffed={} HQ slots={} pending={} stalled_2400={} pickups={} handoffs={} blocked={}",
                cycle + 1, l.tick, l.unstaffed(), l.slots(home).iter().flatten().count(),
                l.unassigned.len(), l.stalled(2400).count(), l.counts.pickups - previous.pickups,
                l.counts.handoffs - previous.handoffs, l.counts.blocked - previous.blocked
            );
            // Remove an active approach. Alternate a detour with a full
            // separation, letting carriers finish steps on the deleted legs.
            let directions = if cycle % 4 == 3 {
                vec![East, SouthWest]
            } else if cycle % 2 == 0 {
                vec![East]
            } else {
                vec![SouthWest]
            };
            for &d in &directions {
                let r = run.network().flag(home).unwrap().exits[d as usize].unwrap();
                edit(&mut run, Edit::RemoveRoad(r));
                edits += 1;
                audit(&run);
            }
            let mut twin = resume_copy(&run);
            for _ in 0..160 {
                assert_eq!(run.step(), twin.step());
                peak_pending = peak_pending.max(run.logistics().unwrap().unassigned.len());
            }
            assert!(run.checkpoint() == twin.checkpoint());
            audit(&run);
            for d in directions {
                edit(&mut run, Edit::Begin(home, Kind::Land));
                for _ in 0..4 {
                    edit(&mut run, Edit::Step(d));
                }
                assert!(run.network().draft().is_none());
                audit(&run);
            }
            let counts = run.logistics().unwrap().counts;
            throughput.push(counts.delivered - previous.delivered);
            previous = counts;
        }
        for i in 0..6000 {
            run.step();
            if i % 250 == 0 {
                audit(&run);
            }
        }
        audit(&run);
        let l = run.logistics().unwrap();
        println!("dynamic mills seed=1234 grid={:?} sites={sites} ticks={} cuts={edits} deliveries={throughput:?} recovery={} peak_unassigned={peak_pending} pending={} stalled_2400={} elapsed={:?}",
            run.network().counts(),l.tick,l.counts.delivered - previous.delivered,l.unassigned.len(),l.stalled(2400).count(),start.elapsed());
        assert!(peak_pending > 0);
        assert!(l.counts.delivered > previous.delivered);
        assert!(l.unassigned.is_empty());
        assert!(l.stalled(2400).next().is_none());
    });
}

mod movement;

#[test]
fn scarce_grain_covers_sixteen_mills_before_any_second_unit() {
    with_grid(8, 16, |run, point| {
        let net = run.network();
        let mut l = run.logistics().unwrap().clone();
        let grain = Material::Grain as usize;
        let sites: Vec<_> = l.works.buildings.keys().copied().collect();
        for &f in &sites {
            let b = l.works.buildings.get_mut(&f).unwrap();
            b.stage = Stage::Ready;
            b.completed = Some(0);
            l.works.index(f);
        }
        // Separate stocked gates isolate the allocator from porter motion.
        l.depot.stock.wares[grain] = 1;
        for i in 1..64 {
            let f = net.flag_at(point(i % 8, i / 8)).unwrap();
            if !sites.contains(&f) {
                let mut d = l.depot.clone();
                d.flag = f;
                d.position = point(i % 8, i / 8).adjacent(NorthWest);
                l.stores.insert(f, d);
            }
            if l.stores.len() == 15 {
                break;
            }
        }
        l.balance_inputs(net);
        assert_eq!(l.requests.len(), 16);
        assert!(sites
            .iter()
            .all(|&f| l.building(f).unwrap().inbound[grain] == 1));
        assert!(l.depots().all(|d| l.stock_left(d, Material::Grain) == 0));
        let mut cold = l.clone();
        let blocked = l.requests[5];
        for economy in [&mut l, &mut cold] {
            let source = economy.wares[&blocked].source;
            economy.cancel_requests(|v, _| v.source == source);
            economy.balance_inputs(net);
            assert!(!economy.wares.contains_key(&blocked));
            assert_eq!(economy.requests.len(), 16);
            economy.send_freight(net);
            assert_eq!(economy.counts.dispatched, 16);
            assert!(economy.requests.is_empty());
            assert!(sites
                .iter()
                .all(|&f| economy.building(f).unwrap().inbound[grain] == 1));
        }
        assert_eq!(l, cold);
    });
}
