//! Synthetic starts isolate particular costs. No game or save accepts these
//! as extra commands. The linked mills soak covers ordinary recruitment.
use super::*;

#[test]
#[ignore = "release workload with pre-staffed two-step roads"]
fn dense_carriers() {
    for (side, count) in [(51, 5000), (72, 10000)] {
        let mut w = World::new(256, 256).unwrap();
        let r = WorldRules::uniform_fixture(Ground::Meadow);
        let (_, mut l) = Logistics::found(&mut w, &r, START, fixture(0, 0)).unwrap();
        let mut w = w.with_fixture_owner(0).unwrap();
        for b in w.plane_mut(Layer::Right) {
            *b &= 0x7f;
        }
        let mut net = Network::new(&w, &r);
        let home = net.depot_entrance(GATE, 0);
        let at = |x, y| Node {
            x: GATE.x + 2 * x + y,
            y: GATE.y + 2 * y,
        };
        let build = Instant::now();
        for y in 0..side {
            for x in 0..side {
                if x + y != 0 {
                    net.apply(0, Edit::Place(at(x, y))).unwrap();
                }
            }
        }
        'grid: for y in 0..side {
            for x in 0..side {
                for (d, i) in [(East, x), (SouthEast, y)] {
                    if i + 1 == side {
                        continue;
                    }
                    let from = net.flag_at(at(x, y)).unwrap();
                    net.apply(0, Edit::Begin(from, Kind::Land)).unwrap();
                    net.apply(0, Edit::Step(d)).unwrap();
                    assert!(matches!(
                        net.apply(0, Edit::Step(d)),
                        Ok(Change::Built { .. })
                    ));
                    if net.counts().1 == count {
                        break 'grid;
                    }
                }
            }
        }
        let built = build.elapsed();
        // One initial board in each carrier's hands. Explicit flag deliveries
        // stay in the receiving slots, at most two per destination.
        for (road, s) in net.segments() {
            let cargo = l.reserve(Material::Board, s.to, false, 0);
            assert_eq!(l.requests.pop_back(), Some(cargo));
            let actor = l.new_worker(home, s.nodes[0], Job::Helper, s.steps[0], Duty::Serve(road));
            actor.cargo = Some(cargo);
            actor.goal = Some(s.to);
            let by = actor.id;
            l.wares.get_mut(&cargo).unwrap().location = Location::Carried(by);
            l.staff.insert(road, Some(by));
            l.load.busy(road, 0);
        }
        let mut run = Replay::prepared(net, l, 1234);
        let mut times = Vec::new();
        let mut arrivals = Vec::new();
        for i in 1..=192 {
            let start = Instant::now();
            run.step();
            times.push(start.elapsed().as_nanos());
            let l = run.logistics().unwrap();
            if i == 1 {
                assert_eq!(
                    l.workers()
                        .filter(|w| w.motion.is_some() && w.cargo.is_some())
                        .count(),
                    count
                );
            }
            if i == 96 {
                assert_eq!(l.counts.delivered, count as u64);
                for (id, v) in l.wares() {
                    let Location::Flag { flag, slot } = v.location else {
                        panic!("missing load")
                    };
                    assert_eq!(flag, v.target);
                    assert_eq!(l.slots[&flag][slot as usize], Some(id));
                    arrivals.push(v.delivered.unwrap());
                }
                assert_eq!(arrivals.len(), count);
            }
        }
        let l = run.logistics().unwrap();
        assert_eq!(l.workers().count(), count);
        assert!(l
            .workers()
            .all(|w| w.cargo.is_none() && w.waiting.is_none()));
        let (active, idle) = times.split_at_mut(96);
        active.sort_unstable();
        idle.sort_unstable();
        let bounds = |s: &[u128]| [s[47], s[91], s[95]];
        println!("dense n={count} grid={:?} build={built:?} active_ns={:?} idle_ns={:?} receipt_ticks={:?}..{:?}",run.network().counts(),bounds(active),bounds(idle),arrivals.iter().min(),arrivals.iter().max());
    }
}

#[test]
#[ignore = "release supplier and terrain workload"]
fn supplier_grid() {
    with_grid(16, 0, |run, point| {
        let net = run.network();
        let mut l = run.logistics().unwrap().clone();
        for y in (0..16).step_by(4) {
            for x in (0..16).step_by(4) {
                if x + y == 0 {
                    continue;
                }
                let mut d = l.depot.clone();
                d.flag = net.flag_at(point(x, y)).unwrap();
                d.position = point(x, y).adjacent(NorthWest);
                d.stock.wares[BOARD] = (32 + x + y) as u16;
                l.stores.insert(d.flag, d);
            }
        }
        let mut choices = Vec::new();
        let start = Instant::now();
        for y in 0..16 {
            for x in 0..16 {
                let f = net.flag_at(point(x, y)).unwrap();
                let source = l.supply(net, f, Material::Board).unwrap();
                l.reserve_delivery(source, l.depot.flag, Material::Board);
                choices.push((source, l.hiring(net, f, Job::Helper).unwrap()));
            }
        }
        let elapsed = start.elapsed();
        let crc = crc32fast::hash(&bincode::serialize(&choices).unwrap());
        println!(
            "supplier depots={} orders={} crc={crc:08x} elapsed={elapsed:?}",
            l.depots().count(),
            choices.len()
        );
        let start = Instant::now();
        let mut steps = 0;
        for i in 1..=32 {
            steps += forestry::trail(net, point(1, 1), point(i % 8, 1 + i / 8))
                .unwrap()
                .len();
        }
        println!(
            "outdoor probes=32 steps={steps} elapsed={:?}",
            start.elapsed()
        );
    });
}

#[test]
fn freight_leg_agrees_with_full_backward_route_on_equal_and_busy_paths() {
    with_grid(4, 0, |run, _| {
        let net = run.network();
        let mut load = crate::roads::Load::default();
        for pressure in [0, 1, 2] {
            for (i, (road, _)) in net.segments().enumerate() {
                load.busy(
                    road,
                    match pressure {
                        0 => 0,
                        1 => (i % 6) as u8,
                        _ => 255,
                    },
                );
            }
            for (i, (f, _)) in net.junctions().enumerate() {
                load.waiting(f, if pressure == 0 { 0 } else { (i % 9) as u8 })
                    .unwrap();
            }
            for (from, _) in net.junctions() {
                for (to, _) in net.junctions() {
                    let expected = net
                        .full_freight(from, to, &load)
                        .map(|p| (p.cost, p.roads.first().copied()));
                    let actual = net.freight(from, to, &load).map(|leg| (leg.cost, leg.road));
                    assert_eq!(actual, expected, "{from:?} to {to:?} at {pressure}");
                }
            }
        }
    });
}
