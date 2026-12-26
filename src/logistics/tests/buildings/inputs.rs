//! Warehouse pull on the same roads and gates used by normal settlements.
use super::*;

#[test]
fn smelter_pipelines_two_inputs_and_recovers_after_a_cut() {
    let (mut w, r) = flat();
    let mut s = supplied(Smelter);
    for m in [Ore, Coal] {
        s.inventory.wares[m as usize] = 24;
    }
    let mut run = Replay::with_hq(&mut w, &r, START, s, 1234).unwrap();
    let mid = Node { x: 19, y: 17 };
    let end = SITE;
    let junction = link(&mut run, GATE, 3);
    link(&mut run, mid, 3);
    let plant = build(&mut run, end, Smelter);
    let enough = |run: &Replay| {
        let b = run.logistics().unwrap().building(plant).unwrap();
        [Ore, Coal].iter().all(|&m| b.inbound[m as usize] >= 2)
    };
    for _ in 0..8000 {
        if enough(&run) {
            break;
        }
        run.step();
    }
    assert!(enough(&run));
    let road = run.network().flag(junction).unwrap().exits[East as usize].unwrap();
    let mut restored = resume_copy(&run);
    for replay in [&mut run, &mut restored] {
        edit(replay, Edit::RemoveRoad(road));
        advance(replay, 240);
        let l = replay.logistics().unwrap();
        l.works.check_demand();
        conserved(l, &[(Ore, 24), (Coal, 24), (Iron, 0)]);
        assert_eq!(link(replay, mid, 3), plant);
        let mut peaks = [0; 2];
        for _ in 0..10_000 {
            replay.step();
            let l = replay.logistics().unwrap();
            let b = l.building(plant).unwrap();
            for (i, m) in [Ore, Coal].into_iter().enumerate() {
                let j = m as usize;
                assert!(b.stock[j] + b.inbound[j] <= b.kind.capacity(m));
                peaks[i] = peaks[i].max(b.stock[j]);
            }
        }
        assert_eq!(peaks, [6, 6]);
        let l = replay.logistics().unwrap();
        assert!(l.production_stats().produced[Iron as usize] > 4);
        conserved(l, &[(Ore, 24), (Coal, 24), (Iron, 0)]);
    }
    assert!(run.checkpoint() == restored.checkpoint());
}

#[test]
fn each_industrial_input_respects_its_own_free_slots() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Smelter), Smelter);
    advance(&mut run, 6000);
    for k in [
        Smelter,
        Armory,
        Mint,
        Metalworks,
        Brewery,
        Bakery,
        Mill,
        Sawmill,
        PigFarm,
        DonkeyBreeder,
        IronMine,
        GoldMine,
        GraniteMine,
        CoalMine,
        Shipyard,
    ] {
        for &open in k.inputs() {
            let mut l = run.logistics().unwrap().clone();
            let f = l.building_at(SITE).unwrap().flag;
            let b = l.works.buildings.get_mut(&f).unwrap();
            assert!(b.stage == Stage::Ready);
            b.kind = k;
            l.works.consumers = Default::default();
            for &m in k.inputs() {
                l.depot.stock.wares[m as usize] = 24;
                b.stock[m as usize] = k.capacity(m) - u8::from(m == open);
            }
            l.works.index(f);
            l.request_inputs(run.network());
            assert_eq!(l.requests.len(), 1, "{k:?}");
            let cargo = &l.wares[&l.requests[0]];
            assert_eq!((cargo.target, cargo.material), (f, open));
            assert_eq!(l.building(f).unwrap().inbound[open as usize], 1);
            assert!(!l.works.consumers[open as usize].contains(&f));
            l.request_inputs(run.network());
            assert_eq!(l.requests.len(), 1);
        }
    }
}

#[test]
fn competing_grain_consumers_share_stock_and_respect_weights() {
    let (mut w, r) = flat();
    let mut s = supplied(Mill);
    s.inventory.workers[Brewery.job() as usize] = 1;
    let mut run = Replay::with_hq(&mut w, &r, START, s, 1234).unwrap();
    let near = Node { x: 19, y: 16 };
    link(&mut run, GATE, 3);
    link(&mut run, near.adjacent(SouthEast), 3);
    let a = build(&mut run, near, Mill);
    let b = build(&mut run, SITE, Brewery);
    advance(&mut run, 10_000);
    let mut l = run.logistics().unwrap().clone();
    assert!(l.requests.is_empty());
    l.depot.stock.wares[Grain as usize] = 2;
    assert!(l.adjust(0, Priority::Input(Brewery, Grain), true).is_some());
    l.request_inputs(run.network());
    assert_eq!(l.wares[&l.requests[0]].target, b);
    // Keep the first porter on the road while another consumer is empty.
    let id = l.requests.pop_front().unwrap();
    l.depot.stock.wares[Grain as usize] -= 1;
    let worker = l.send_from(run.network(), l.depot.flag, Duty::Porter, Some(id));
    l.wares.get_mut(&id).unwrap().location = Location::Carried(worker);
    l.request_inputs(run.network());
    assert_eq!(l.wares[&l.requests[0]].target, a);
    assert_eq!(l.available(Grain), 0);
    l.request_inputs(run.network());
    assert_eq!(l.requests.len(), 1);
    conserved(&l, &[(Grain, 2)]);
}

#[test]
fn construction_keeps_the_last_boards_ahead_of_shipyard_refills() {
    let (mut w, r) = flat();
    let mut s = supplied(Shipyard);
    s.inventory.wares[Board as usize] = u16::from(Shipyard.cost(Board));
    let mut run = Replay::with_hq(&mut w, &r, START, s, 1234).unwrap();
    let near = Node { x: 19, y: 16 };
    link(&mut run, GATE, 3);
    let yard = build(&mut run, near, Shipyard);
    advance(&mut run, 6000);
    link(&mut run, near.adjacent(SouthEast), 3);
    let mill = build(&mut run, SITE, Mill);
    advance(&mut run, 2000);
    let mut l = run.logistics().unwrap().clone();
    let j = Board as usize;
    assert!(l.works.consumers[j].contains(&yard));
    assert!(l.works.consumers[j].contains(&mill));
    l.depot.stock.wares[j] = u16::from(Mill.cost(Board));
    l.order_materials(run.network());
    l.request_inputs(run.network());
    assert_eq!(l.building(mill).unwrap().inbound[j], 1);
    assert_eq!(l.building(yard).unwrap().inbound[j], 0);
    l.depot.stock.wares[j] += 1;
    l.request_inputs(run.network());
    assert_eq!(l.building(yard).unwrap().inbound[j], 1);
    assert_eq!(l.available(Board), 1);
}
