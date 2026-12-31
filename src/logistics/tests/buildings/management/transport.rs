use super::*;
use campaign::review_transport;

// No construction, hiring or consumption in a transport-only interval.
// Count assigned workers and warehouse residents once, allowing for the
// normal helper arrivals. Include tools and carried equipment in goods.
fn ledger(l: &Logistics) -> Overview {
    let mut totals = Overview::count(l, l, None);
    totals.workers[HELPER] -= l.counts().arrivals as u32;
    totals
}

fn trial(start: &GoldStart, steps: u8, animals: u16, load: u16, detour: bool, plan: bool) -> u64 {
    let (mut w, r) = flat();
    let mut s = start.clone();
    s.inventory = supplied(Storehouse).inventory;
    s.inventory.workers[Job::Donkey as usize] = animals;
    s.inventory.wares[Beer as usize] = load;
    let mut run = Replay::with_hq(&mut w, &r, START, s, 1234).unwrap();
    let home = run.logistics().unwrap().depot.flag;
    let gate = Node {
        x: GATE.x + i32::from(steps),
        ..GATE
    };
    if detour {
        edit(&mut run, Edit::Begin(home, Kind::Land));
        for d in [SouthWest; 3]
            .into_iter()
            .chain([East; 6])
            .chain([NorthEast; 3])
        {
            edit(&mut run, Edit::Step(d));
        }
        edit(&mut run, Edit::Finish);
        edit(
            &mut run,
            Edit::Place(Node {
                x: GATE.x - 1,
                y: GATE.y + 3,
            }),
        );
    } else if !plan || !steps.is_multiple_of(2) {
        // Odd-length roads are inherited controls. They cannot be
        // subdivided on the HQ lattice without moving an endpoint.
        link(&mut run, GATE, steps);
    }
    let at = gate.adjacent(NorthWest);
    let store = build(&mut run, at, Storehouse);
    if plan && !detour && steps.is_multiple_of(2) {
        assert!(run.settlement_turn(review_transport));
        assert_eq!(run.network().segments().count(), usize::from(steps / 2));
        assert!(run.network().segments().all(|(_, r)| r.steps == [East; 2]));
        resume_copy(&run);
    }
    while run.simulation().ticks() < 6000 {
        run.step();
    }
    let l = run.logistics().unwrap();
    assert!(l.depot_at(at).is_some());
    assert_eq!(l.unstaffed(), 0);
    let initial = ledger(l);
    let before = l.counts();
    let mut first = None;
    let mut peak = 0;
    let mut full = 0;
    let mut used = false;
    let mut edits = Vec::new();
    order(&mut run, Manage::Storage(home, Goods(Beer), Export));
    loop {
        run.step();
        let t = run.simulation().ticks() - 6000;
        if plan && !detour && load > 1 && t == 240 {
            // Same waiting goods, no available replacement crew.
            let mut short = resume_copy(&run);
            short.settlement_turn(|net, l| {
                l.depot.stock.workers[HELPER] = 0;
                for depot in l.stores.values_mut() {
                    depot.stock.workers[HELPER] = 0;
                }
                let revision = net.revision();
                assert!(!review_transport(net, l));
                assert_eq!(net.revision(), revision);
            });
        }
        if plan && t.is_multiple_of(240) && run.settlement_turn(review_transport) {
            edits.push(t);
            assert_eq!(initial, ledger(run.logistics().unwrap()));
            resume_copy(&run);
        }
        let l = run.logistics().unwrap();
        if detour
            && run.network().segments().any(|(id, s)| {
                s.nodes.iter().all(|n| n.y == GATE.y)
                    && s.steps.iter().all(|&d| d == East)
                    && l.load.usage(id) > 0
            })
        {
            used = true;
        }
        peak = peak.max(l.donkeys.len());
        full += usize::from(l.full(home));
        let n = l.depot_at(at).unwrap().stock.wares[Beer as usize];
        if n > 0 {
            first.get_or_insert(t);
        }
        if n == load {
            assert_eq!(initial, ledger(l));
            conserved(l, &[(Beer, load.into())]);
            let counts = l.counts();
            let route = run
                .network()
                .route(home, store, Mode::Walk)
                .unwrap()
                .route
                .unwrap();
            let layout: Vec<_> = route
                .roads
                .iter()
                .map(|&id| run.network().road(id).unwrap().steps.len())
                .collect();
            eprintln!("transport steps={steps} animals={animals} load={load} detour={detour} plan={plan} layout={layout:?} first={} finish={t} carriers={} packs={peak} handoffs={} blocked={} full={full} edits={edits:?}",first.unwrap(),l.staff.len(),counts.handoffs-before.handoffs,counts.blocked-before.blocked);
            if plan && detour {
                assert!(used && route.cost == u32::from(steps));
            }
            if plan && steps.is_multiple_of(2) {
                assert_eq!(layout, vec![2; usize::from(steps / 2)]);
            } else if !detour {
                assert_eq!(layout, [usize::from(steps)]);
            }
            if load == 1 {
                assert!(edits.is_empty());
            }
            return t;
        }
        assert!(t < 100000);
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn adaptive_corridors_and_parallel_freight() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let start = GoldStart::load(&root, Stock::Normal).unwrap();
    // Eight steps east would put the store entrance on the border.
    for steps in 4..=7 {
        trial(&start, steps, 0, 1, false, true);
        for animals in [0, 1, 3] {
            let unsplit = trial(&start, steps, animals, 236, false, false);
            assert!(trial(&start, steps, animals, 236, false, true) <= unsplit);
        }
    }
    assert!(trial(&start, 6, 0, 236, true, true) < trial(&start, 6, 0, 236, true, false));
}

#[test]
fn cut_branch_with_a_loaded_carrier_reconnects_and_resumes() {
    let (mut w, r) = flat();
    let mut start = supplied(Barracks);
    start.inventory.wares[Hammer as usize] = 2;
    start.inventory.wares[Boat as usize] = 1;
    start.inventory.workers[Job::Donkey as usize] = 1;
    let mut run = Replay::with_hq(&mut w, &r, START, start, 1234).unwrap();
    let road = east(&mut run);
    link(&mut run, DEST, 2);
    let far = build(&mut run, SITE, Barracks);
    advance(&mut run, 6000);
    let initial = ledger(run.logistics().unwrap());
    let id = request(&mut run);
    for _ in 0..500 {
        run.step();
        if run
            .logistics()
            .unwrap()
            .workers()
            .any(|w| !w.porter() && w.cargo == Some(id) && w.motion.is_some())
        {
            break;
        }
    }
    let Location::Carried(by) = run.logistics().unwrap().wares[&id].location else {
        panic!()
    };
    let tile = run.logistics().unwrap().workers[&by].node;
    edit(&mut run, Edit::RemoveRoad(road));
    advance(&mut run, 60);
    let home = run.logistics().unwrap().depot.flag;
    assert!(!run
        .network()
        .freight_connected(home, far, run.logistics().unwrap().load()));
    assert!(run
        .network()
        .flag(far)
        .unwrap()
        .exits
        .iter()
        .any(Option::is_some));
    let mut twin = resume_copy(&run);
    for copy in [&mut run, &mut twin] {
        assert!(copy.settlement_turn(review_transport));
        let l = copy.logistics().unwrap();
        assert_eq!(l.workers[&by].node, tile);
        assert_eq!(l.wares[&id].location, Location::Carried(by));
        assert!(copy.network().freight_connected(home, far, l.load()));
        assert!(!copy.settlement_turn(review_transport));
        for _ in 0..350 {
            copy.step();
            assert_eq!(ledger(copy.logistics().unwrap()), initial);
        }
        let l = copy.logistics().unwrap();
        assert!(l.wares[&id].delivered.is_some());
        assert_eq!(l.unstaffed(), 0);
    }
    assert!(run.checkpoint() == twin.checkpoint());
}

#[test]
fn supplies_and_staff_can_leave_an_independent_warehouse() {
    let (mut w, r) = flat();
    let mut start = supplied(Storehouse);
    start.inventory.workers[Job::Builder as usize] = 2;
    let mut run = single(&mut w, &r, start, Storehouse);
    advance(&mut run, 6000);
    let home = run.logistics().unwrap().depot.flag;
    let store = run.logistics().unwrap().depot_at(SITE).unwrap().flag;
    for item in [Goods(Board), Goods(Stone), Person(Job::Builder)] {
        order(&mut run, Manage::Storage(home, item, Export));
    }
    advance(&mut run, 8000);
    let road = run.network().segments().next().unwrap().0;
    edit(&mut run, Edit::RemoveRoad(road));
    let well = build(&mut run, Node { x: 20, y: 20 }, Well);
    assert!(run.settlement_turn(review_transport));
    let l = run.logistics().unwrap();
    assert!(run.network().freight_connected(store, well, l.load()));
    assert!(!run.network().freight_connected(home, well, l.load()));
    advance(&mut run, 5000);
    let l = run.logistics().unwrap();
    assert_eq!(l.building(well).unwrap().stage, Stage::Ready);
    assert!(l.building(well).unwrap().staffed());
    assert_eq!(l.unstaffed(), 0);
    conserved(l, &[(Board, 12), (Stone, 12)]);
    resume_copy(&run);
}

// Reverse a real transfer on a sloped seven-step road. The same source
// then competes with an opposing export at the other end.
#[test]
#[ignore = "requires German Gold game files"]
fn uphill_return_and_competing_exports() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    for mixed in [false, true] {
        for plan in [false, true] {
            let (mut w, r) = flat();
            w.plane_mut(Layer::Height)[17 * 32 + 19] = 2;
            let mut s = GoldStart::load(&root, Stock::Normal).unwrap();
            s.inventory = supplied(Storehouse).inventory;
            s.inventory.wares[Beer as usize] = 48;
            let water = if mixed { 48 } else { 0 };
            s.inventory.wares[Water as usize] = water;
            let mut run = Replay::with_hq(&mut w, &r, START, s, 1234).unwrap();
            let home = run.logistics().unwrap().depot.flag;
            let store = link(&mut run, GATE, 7);
            build(&mut run, Node { x: 23, y: 16 }, Storehouse);
            advance(&mut run, 6000);
            order(&mut run, Manage::Storage(home, Goods(Beer), Export));
            advance(&mut run, 20000);
            assert_eq!(
                run.logistics().unwrap().store(store).stock.wares[Beer as usize],
                48
            );
            order(&mut run, Manage::Storage(home, Goods(Beer), Export));
            let start = run.simulation().ticks();
            order(&mut run, Manage::Storage(store, Goods(Beer), Export));
            if mixed {
                order(&mut run, Manage::Storage(home, Goods(Water), Export));
            }
            loop {
                run.step();
                let t = run.simulation().ticks() - start;
                if plan && t.is_multiple_of(240) {
                    run.settlement_turn(review_transport);
                }
                let l = run.logistics().unwrap();
                if l.depot.stock.wares[Beer as usize] == 48
                    && l.store(store).stock.wares[Water as usize] == water
                {
                    conserved(l, &[(Beer, 48), (Water, u64::from(water))]);
                    let route = run
                        .network()
                        .route(store, home, Mode::Walk)
                        .unwrap()
                        .route
                        .unwrap();
                    let lengths: Vec<_> = route
                        .roads
                        .iter()
                        .map(|&id| run.network().road(id).unwrap().steps.len())
                        .collect();
                    eprintln!("reverse mixed={mixed} plan={plan} ticks={t} layout={lengths:?}");
                    // An inherited odd span cannot be split into pairs.
                    // Even under load the AI must leave this road intact.
                    assert_eq!(lengths, [7]);
                    break;
                }
                assert!(t < 40000);
            }
        }
    }
}
