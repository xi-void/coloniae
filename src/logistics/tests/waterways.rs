use super::*;
use crate::{assets::Map, sim::replay::save::Save};
use std::{env, path::PathBuf};

#[test]
#[ignore = "requires German Gold and a private copy of Roman IV #33"]
fn roman_iv_waterway_trace() {
    let Some(file) = env::var_os("S2_WATER_SAVE") else {
        return;
    };
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let bytes = std::fs::read(file).unwrap();
    let save = Save::decode(&bytes).unwrap();
    assert_eq!(save.map(), "DATA/MAPS/MISS203.WLD");
    assert_eq!(&bytes[14..18], &0xa9933438u32.to_le_bytes());
    assert_eq!(save.tick(), 83561);
    assert!(save.encode().unwrap() == bytes);
    let mut map = Map::load(&root.join(save.map())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let mut base = Replay::mission(
        &mut map.world,
        &rules,
        save.mission_base(&root).unwrap().unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    base.initialize_reserve();
    let mut run = save.resume(&base).unwrap();
    let net = run.network();
    let l = run.logistics().unwrap();
    let water: Vec<_> = net
        .segments()
        .filter(|(_, r)| r.kind == Kind::Water)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        l.depots()
            .map(|d| l.stock_left(d, Material::Boat))
            .sum::<usize>(),
        27
    );
    assert_eq!(l.production_stats().equipped[BOAT], 0);
    assert!(l.wares().all(|(_, v)| v.material != Material::Boat));
    for d in l.depots() {
        let costs: Vec<_> = water
            .iter()
            .flat_map(|&id| {
                let s = net.road(id).unwrap();
                [s.from, s.to].map(|f| {
                    net.route(d.flag, f, Mode::Walk)
                        .unwrap()
                        .route
                        .map(|p| p.cost)
                })
            })
            .collect();
        eprintln!(
            "{:?} {:?} helpers {} free boats {} gate {:?} walks {costs:?}",
            d.flag,
            d.position,
            d.stock.helpers(),
            l.stock_left(d, Material::Boat),
            d.gate
        );
    }
    assert_eq!(water.len(), 2);
    for &r in &water {
        assert!(l.needed.contains(&r));
        assert!(!l.load.staffed(r));
    }
    let mut previous = BTreeMap::new();
    let mut seen = BTreeMap::new();
    let mut carried = BTreeSet::new();
    let mut twin = resume_copy(&run);
    let mut checkpoints = 0;
    let mut elapsed = 0;
    // Trace the first fish ferried to the gold mine. The survey
    // continuation sends earlier fish to the harbor instead.
    let fish = WareId(6903);
    let mut across = None;
    let mut last = None;
    let mut received = false;
    let mut doorway = None;
    let mut directions = BTreeSet::new();
    for step in 1..=5000 {
        for r in [&mut run, &mut twin] {
            if r.campaign().unwrap().diary().is_some() {
                r.schedule(
                    Stamp {
                        tick: 83561 + step,
                        sequence: u32::MAX,
                    },
                    Command::Campaign(campaign::Order::Continue),
                )
                .unwrap();
            }
        }
        let begin = std::time::Instant::now();
        let outcomes = run.step();
        elapsed += begin.elapsed().as_nanos();
        assert_eq!(outcomes, twin.step());
        let l = run.logistics().unwrap();
        let mut checkpoint = false;
        let location = l.ware(fish).map(|v| v.location);
        if let Some(Location::Carried(id)) = location {
            if let Some(f) = l.workers[&id].entering {
                let b = l.building(f).unwrap();
                assert_eq!(l.wares[&fish].target, f);
                doorway = Some((
                    f,
                    b.stock[Material::Fish as usize],
                    b.inbound[Material::Fish as usize],
                ));
            }
        }
        if last != location {
            eprintln!("{} fish {fish:?} {location:?}", l.tick);
            if location.is_none() {
                assert!(carried.contains(&fish));
                let (f, stock, inbound) = doorway.unwrap();
                let b = l.building(f).unwrap();
                assert_eq!(across, Some(f));
                assert_eq!(l.tick, 86242);
                assert_eq!(b.kind, BuildingKind::GoldMine);
                assert_eq!(b.stock[Material::Fish as usize], stock + 1);
                assert_eq!(b.inbound[Material::Fish as usize] + 1, inbound);
                eprintln!(
                    "{} receipt {:?} {:?} fish {stock} -> {} inbound {inbound} -> {}",
                    l.tick,
                    f,
                    b.kind,
                    b.stock[Material::Fish as usize],
                    b.inbound[Material::Fish as usize]
                );
                received = true;
            }
            last = location;
        }
        if l.tick == 83567 {
            for (r, helpers, boats) in [(water[0], 99, 14), (water[1], 100, 8)] {
                let w = &l.workers[&l.staff[&r].unwrap()];
                let d = l.store(w.home);
                assert_eq!((d.stock.helpers(), d.stock.wares[BOAT]), (helpers, boats));
                assert_eq!(d.gate, Some(w.id));
                assert_eq!(w.duty, Duty::Recruit(r));
            }
        }
        for (r, tick) in [(water[0], 83586), (water[1], 84032)] {
            assert_eq!(l.load.staffed(r), l.tick >= tick);
        }
        for &r in &water {
            let Some(id) = l.staff[&r] else { continue };
            let w = &l.workers[&id];
            let state = (w.duty, w.node, w.cargo);
            if previous.insert(r, state) != Some(state) {
                let d = l.store(w.home);
                let cargo = w.cargo.map(|c| {
                    let ware = &l.wares[&c];
                    (c, ware.material, ware.source, ware.target)
                });
                eprintln!("{} {r:?} {id:?} {:?} {:?} from {:?} helpers {} boats {} equipped {} cargo {cargo:?}",
                    l.tick,w.duty,w.node,w.home,d.stock.helpers(),d.stock.wares[BOAT],l.production_stats().equipped[BOAT]);
                if seen.insert(r, w.duty) != Some(w.duty) {
                    checkpoint = true;
                }
            }
            if let Some(c) = w.cargo {
                assert_eq!(l.wares[&c].location, Location::Carried(id));
                let road = run.network().road(r).unwrap();
                if w.node == road.nodes[road.steps.len() / 2] {
                    directions.insert(w.goal.unwrap());
                }
                if c == fish {
                    across = Some(l.wares[&c].target);
                    assert_eq!(l.wares[&c].material, Material::Fish);
                    assert!(run
                        .network()
                        .route(l.wares[&c].source, l.wares[&c].target, Mode::Walk)
                        .unwrap()
                        .route
                        .is_none());
                }
                if carried.insert(c) && carried.len() == 1 {
                    checkpoint = true;
                }
            }
        }
        if checkpoint || step % 1000 == 0 {
            assert!(run.checkpoint() == twin.checkpoint());
            twin = resume_copy(&run);
            checkpoints += 1;
        }
    }
    let l = run.logistics().unwrap();
    eprintln!(
        "water checks {checkpoints} carried {} no_longer_live {} time_ns/tick {}",
        carried.len(),
        carried.iter().filter(|c| l.ware(**c).is_none()).count(),
        elapsed / 5000
    );
    for r in water {
        assert!(l.load.staffed(r));
    }
    assert_eq!(directions.len(), 2);
    assert!(received);
    assert_eq!(l.production_stats().equipped[BOAT], 2);
    assert_eq!(
        l.depots()
            .map(|d| l.stock_left(d, Material::Boat))
            .sum::<usize>(),
        25
    );
}

const BOAT: usize = Material::Boat as usize;
const NEAR: Node = Node { x: 18, y: 17 };
const FAR: Node = Node { x: 22, y: 17 };

fn coast() -> (World, WorldRules) {
    let (mut w, mut rules) = flat();
    rules.grounds[1] = Ground::Water;
    for x in 18..22 {
        w.plane_mut(Layer::Right)[17 * 32 + x] = 1;
        w.plane_mut(Layer::Lower)[16 * 32 + x + 1] = 1;
    }
    for x in 19..22 {
        w.plane_mut(Layer::Lower)[17 * 32 + x] = 1;
        w.plane_mut(Layer::Right)[16 * 32 + x] = 1;
    }
    (w, rules)
}

fn connect(
    l: &mut Logistics,
    net: &mut Network,
    at: Node,
    kind: Kind,
    dir: Direction,
    steps: usize,
) -> RoadId {
    let f = net.flag_at(at).unwrap();
    l.edit(net, 0, Edit::Begin(f, kind)).unwrap();
    let mut result = Change::Preview(at);
    for _ in 0..steps {
        result = l.edit(net, 0, Edit::Step(dir)).unwrap();
    }
    if net.draft().is_some() {
        result = l.edit(net, 0, Edit::Finish).unwrap();
    }
    let Change::Built { road, .. } = result else {
        panic!()
    };
    road
}
fn crossing<'a>(
    w: &'a mut World,
    r: &'a WorldRules,
    boats: u16,
    reverse: bool,
) -> (Network<'a>, Logistics, RoadId) {
    let mut s = fixture(8, 20);
    s.inventory.wares[BOAT] = boats;
    let (mut net, mut l) = Logistics::found(w, r, START, s).unwrap();
    connect(&mut l, &mut net, GATE, Kind::Land, East, 2);
    l.edit(&mut net, 0, Edit::Place(FAR)).unwrap();
    let (flag, dir) = if reverse { (FAR, West) } else { (NEAR, East) };
    let water = connect(&mut l, &mut net, flag, Kind::Water, dir, 4);
    (net, l, water)
}

fn until(run: &mut Replay, test: impl Fn(&Logistics) -> bool) {
    for _ in 0..4000 {
        if test(run.logistics().unwrap()) {
            return;
        }
        run.step();
    }
    let l = run.logistics().unwrap();
    panic!(
        "timeout tick {} {:?} {:?} {:?}",
        l.tick, l.needed, l.workers, l.wares
    );
}

fn board(run: &mut Replay, to: Node) -> WareId {
    let Outcome::Dispatch(Ok(id)) = send(run, Command::DispatchBoard { player: 0, to }) else {
        panic!()
    };
    id
}

#[test]
fn one_boat_walks_to_the_only_reachable_end_then_delivers_over_water() {
    for reversed in [false, true] {
        let (mut w, r) = coast();
        let (net, l, water) = crossing(&mut w, &r, 1, reversed);
        let far = net.flag_at(FAR).unwrap();
        let home = l.depot.flag;
        assert!(net.route(home, far, Mode::Walk).unwrap().route.is_none());
        assert!(net.freight(home, far, &l.load).is_none());
        let mut run = Replay::prepared(net, l, 1234);
        run = resume_copy(&run);
        until(&mut run, |l| l.staff[&water].is_some());
        let l = run.logistics().unwrap();
        let id = l.staff[&water].unwrap();
        assert_eq!(l.workers[&id].goal, run.network().flag_at(NEAR));
        assert_eq!(l.depot.stock.wares[BOAT], 0);
        assert_eq!(l.depot.stock.helpers(), 6);
        assert_eq!(l.depot.gate, Some(id));
        assert!(run.network().freight(home, far, &l.load).is_none());
        run = resume_copy(&run);
        until(&mut run, |l| l.load.staffed(water));
        let l = run.logistics().unwrap();
        assert_eq!(l.workers[&id].node, NEAR);
        assert_eq!(
            run.network()
                .full_freight(home, far, &l.load)
                .unwrap()
                .roads
                .last(),
            Some(&water)
        );
        let ware = board(&mut run, FAR);
        until(&mut run, |l| {
            l.workers[&id].cargo == Some(ware) && l.workers[&id].node == DEST
        });
        let mut twin = resume_copy(&run);
        for replay in [&mut run, &mut twin] {
            until(replay, |l| l.wares[&ware].delivered.is_some());
            until(replay, |l| {
                l.workers[&id].node == DEST && l.workers[&id].motion.is_none()
            });
            let l = replay.logistics().unwrap();
            assert!(l.slots(far).contains(&Some(ware)));
            assert_eq!(l.counts.recruited, 2);
            economy::conserved(l, &[(Material::Boat, 1), (Material::Board, 20)]);
            assert_eq!(replay.network().road_age(water), None);
        }
        assert!(run.checkpoint() == twin.checkpoint());
    }
}

#[test]
fn reserved_equipment_and_missing_helpers_delay_service_without_double_spending() {
    let (mut w, r) = coast();
    let (net, mut l, water) = crossing(&mut w, &r, 1, false);
    let far = net.flag_at(FAR).unwrap();
    let held = l.reserve(Material::Boat, far, false, 0);
    let mut reserved = Replay::prepared(
        Network {
            base: net.base,
            state: net.state.clone(),
        },
        l.clone(),
        1234,
    );
    for _ in 0..120 {
        reserved.step();
    }
    let restored = resume_copy(&reserved);
    let stock = restored.logistics().unwrap();
    assert_eq!(stock.wares[&held].location, Location::Reserved);
    assert_eq!(stock.stock_left(&stock.depot, Material::Boat), 0);
    assert_eq!(stock.recruitment_wait, Some(Wait::NoBoat));
    assert_eq!(stock.staff[&water], None);

    l.cancel_requests(|_, _| true);
    l.depot.stock.workers[HELPER] = 1;
    let mut run = Replay::prepared(net, l, 1234);
    for _ in 0..120 {
        run.step();
    }
    assert_eq!(
        run.logistics().unwrap().recruitment_wait,
        Some(Wait::NoHelper)
    );
    assert_eq!(run.logistics().unwrap().depot.stock.wares[BOAT], 1);
    until(&mut run, |l| l.load.staffed(water));
    check(&run, 1, 20);
}

#[test]
fn shipyard_output_wakes_pending_order() {
    let (mut w, r) = coast();
    let (mut net, mut l, water) = crossing(&mut w, &r, 0, false);
    l.depot.stock.workers[Job::Shipwright as usize] = 1;
    l.depot.stock.workers[Job::Builder as usize] = 1;
    l.depot.stock.wares[Material::Stone as usize] = 12;
    let at = Node { x: 10, y: 16 };
    l.found_site(&mut net, 0, at, BuildingKind::Shipyard)
        .unwrap();
    connect(&mut l, &mut net, GATE, Kind::Land, West, 6);
    let mut run = Replay::prepared(net, l, 1234);
    for _ in 0..200 {
        run.step();
    }
    assert!(run.logistics().unwrap().needed.contains(&water));
    run = resume_copy(&run);
    until(&mut run, |l| l.load.staffed(water));
    let l = run.logistics().unwrap();
    assert!(l.production_stats().produced[BOAT] > 0);
    economy::conserved(l, &[(Material::Boat, 0)]);
}

fn island_store(net: &mut Network, l: &mut Logistics) -> FlagId {
    let at = FAR
        .adjacent(NorthWest)
        .adjacent(NorthWest)
        .adjacent(NorthWest);
    let f = l.found_site(net, 0, at, BuildingKind::Storehouse).unwrap();
    let b = l.works.buildings.get_mut(&f).unwrap();
    b.stage = Stage::Ready;
    b.completed = Some(0);
    b.home = true;
    b.manned = true;
    l.works.vacant.remove(&f);
    l.works.index(f);
    let mut store = l.depot.clone();
    store.flag = f;
    store.position = at;
    store.stock = Inventory::default();
    store.stock.workers[HELPER] = 8;
    l.stores.insert(f, store);
    connect(l, net, FAR, Kind::Land, NorthWest, 2);
    f
}

#[test]
fn island_mill_builds_on_imported_materials_and_returns_flour_over_the_only_connection() {
    let (mut w, r) = coast();
    let (mut net, mut l, water) = crossing(&mut w, &r, 0, false);
    let store = island_store(&mut net, &mut l);
    let local = &mut l.store_mut(store).stock;
    local.wares[BOAT] = 1;
    local.workers[Job::Builder as usize] = 1;
    local.workers[Job::Miller as usize] = 1;
    l.depot.stock.wares[Material::Grain as usize] = 12;
    l.depot.stock.wares[Material::Stone as usize] = 12;
    assert!(l.manage(
        0,
        Manage::Storage(store, StockItem::Ware(Material::Flour), Policy::Stop)
    ));
    let mill = l
        .found_site(&mut net, 0, Node { x: 20, y: 20 }, BuildingKind::Mill)
        .unwrap();
    connect(&mut l, &mut net, FAR, Kind::Land, SouthWest, 4);
    assert!(net
        .route(l.depot.flag, mill, Mode::Walk)
        .unwrap()
        .route
        .is_none());
    let mut run = Replay::prepared(net, l, 1234);
    let mut crossed = BTreeSet::new();
    let mut restored = false;
    for _ in 0..12000 {
        run.step();
        let l = run.logistics().unwrap();
        if let Some(id) = l.staff[&water] {
            let carrier = &l.workers[&id];
            assert_eq!(carrier.home, store);
            if let Some(c) = carrier.cargo {
                let m = l.wares[&c].material;
                if carrier.node == DEST {
                    crossed.insert(m);
                    if !restored && m == Material::Grain {
                        run = resume_copy(&run);
                        restored = true;
                    }
                }
            }
        }
        if run.logistics().unwrap().depot.stock.wares[Material::Flour as usize] > 0 {
            break;
        }
    }
    let l = run.logistics().unwrap();
    assert!(
        l.building(mill).unwrap().staffed(),
        "{:?}",
        l.building(mill)
    );
    assert!(restored);
    assert!(l.depot.stock.wares[Material::Flour as usize] > 0);
    for m in [Material::Board, Material::Grain, Material::Flour] {
        assert!(crossed.contains(&m));
    }
    economy::conserved(
        l,
        &[
            (Material::Boat, 1),
            (Material::Grain, 12),
            (Material::Flour, 0),
            (Material::Board, 20),
        ],
    );
    resume_copy(&run);
}

#[test]
fn demolition_keeps_the_same_ware_and_equipment_through_every_return() {
    for phase in 0..5 {
        let (mut w, r) = coast();
        let (net, mut l, water) = crossing(&mut w, &r, 1, false);
        let far = net.flag_at(FAR).unwrap();
        if phase == 4 {
            for _ in 0..8 {
                let item = l.reserve(Material::Board, far, false, 0);
                assert_eq!(l.requests.pop_front(), Some(item));
                l.depot.stock.wares[BOARD] -= 1;
                assert!(l.put(&net, far, item));
            }
        }
        let mut run = Replay::prepared(net, l, 1234);
        until(&mut run, |l| l.staff[&water].is_some());
        let id = run.logistics().unwrap().staff[&water].unwrap();
        let mut cargo = None;
        if phase >= 3 {
            until(&mut run, |l| l.load.staffed(water));
            cargo = Some(board(&mut run, FAR));
        }
        until(&mut run, |l| {
            let w = &l.workers[&id];
            match phase {
                0 => w.duty == Duty::Recruit(water) && w.walk.is_some() && w.motion.is_some(),
                1 => w.duty == Duty::Serve(water) && w.node == NEAR && w.motion.is_none(),
                2 => w.duty == Duty::Serve(water) && w.node == DEST && w.motion.is_some(),
                3 => w.node == DEST && w.motion.is_some() && w.cargo == cargo,
                _ => w.waiting == Some(Wait::FullFlag) && w.cargo == cargo,
            }
        });
        run = resume_copy(&run);
        edit(&mut run, Edit::RemoveRoad(water));
        let l = run.logistics().unwrap();
        assert_eq!(l.depot.stock.wares[BOAT], 0);
        assert!(l.workers.contains_key(&id));
        assert_eq!(l.workers[&id].cargo, cargo);
        let mut twin = resume_copy(&run);
        for replay in [&mut run, &mut twin] {
            until(replay, |l| !l.workers.contains_key(&id));
            let l = replay.logistics().unwrap();
            assert_eq!(l.depot.stock.wares[BOAT], 1);
            assert_eq!(l.production_stats().equipped[BOAT], 0);
            if let Some(c) = cargo {
                assert!(matches!(l.wares[&c].location, Location::Flag { .. }));
                assert!(l.wares[&c].claimed_by.is_none());
            }
            check(replay, 8, 20);
        }
        assert!(run.checkpoint() == twin.checkpoint());
    }
}

#[test]
fn competing_crossings_share_one_boat_only_after_the_first_helper_returns() {
    let (mut w, r) = coast();
    for x in 10..14 {
        w.plane_mut(Layer::Right)[17 * 32 + x] = 1;
        w.plane_mut(Layer::Lower)[16 * 32 + x + 1] = 1;
    }
    let (mut net, mut l, first) = crossing(&mut w, &r, 1, false);
    connect(&mut l, &mut net, GATE, Kind::Land, West, 2);
    let at = Node { x: 14, y: 17 };
    let second = connect(&mut l, &mut net, at, Kind::Water, West, 4);
    let mut run = Replay::prepared(net, l, 1234);
    until(&mut run, |l| l.load.staffed(first) && l.needed.len() == 1);
    assert!(run.logistics().unwrap().needed.contains(&second));
    edit(&mut run, Edit::RemoveRoad(first));
    until(&mut run, |l| l.load.staffed(second));
    let mut old = second;
    for _ in 0..8 {
        run = resume_copy(&run);
        edit(&mut run, Edit::RemoveRoad(old));
        let f = run.network().flag_at(at).unwrap();
        edit(&mut run, Edit::Begin(f, Kind::Water));
        for _ in 0..4 {
            edit(&mut run, Edit::Step(West));
        }
        old = run.network().flag(f).unwrap().exits[West as usize].unwrap();
        until(&mut run, |l| l.load.staffed(old));
        let l = run.logistics().unwrap();
        assert_eq!(l.workers().filter(|w| w.boatman(run.network())).count(), 1);
        assert!(l.needed.is_empty());
        economy::conserved(l, &[(Material::Boat, 1)]);
        check(&run, 8, 20);
    }
    edit(&mut run, Edit::RemoveRoad(old));
    until(&mut run, |l| l.depot.stock.wares[BOAT] == 1);
    assert_eq!(
        run.logistics().unwrap().production_stats().equipped[BOAT],
        0
    );
}

#[test]
fn interrupted_gold_load_reaches_a_store_with_its_original_identity() {
    let (mut w, r) = coast();
    let (mut net, mut l, water) = crossing(&mut w, &r, 1, false);
    let store = island_store(&mut net, &mut l);
    let gold = Material::Gold;
    l.depot.stock.wares[gold as usize] = 1;
    let home = l.depot.flag;
    assert!(l.manage(
        0,
        Manage::Storage(home, StockItem::Ware(gold), Policy::Export)
    ));
    let mut run = Replay::prepared(net, l, 1234);
    until(&mut run, |l| {
        l.workers()
            .any(|w| w.duty == Duty::Serve(water) && w.node == DEST && w.cargo.is_some())
    });
    let l = run.logistics().unwrap();
    let carrier = l.staff[&water].unwrap();
    let id = l.workers[&carrier].cargo.unwrap();
    assert_eq!(l.wares[&id].target, store);
    assert_eq!(l.wares[&id].material, gold);
    edit(&mut run, Edit::RemoveRoad(water));
    let mut twin = resume_copy(&run);
    for replay in [&mut run, &mut twin] {
        until(replay, |l| l.wares[&id].target == FlagId::UNASSIGNED);
        *replay = resume_copy(replay);
        let f = replay.network().flag_at(NEAR).unwrap();
        edit(replay, Edit::Begin(f, Kind::Water));
        for _ in 0..4 {
            edit(replay, Edit::Step(East));
        }
        until(replay, |l| l.store(store).stock.wares[gold as usize] == 1);
        let l = replay.logistics().unwrap();
        assert!(l.ware(id).is_none());
        assert_eq!(l.next_ware, 1);
        economy::conserved(l, &[(Material::Boat, 1), (gold, 1)]);
    }
    assert!(run.checkpoint() == twin.checkpoint());
}

#[test]
fn freight_uses_the_land_detour_until_deployment_and_after_demolition() {
    let (mut w, r) = coast();
    let (mut net, mut l, water) = crossing(&mut w, &r, 1, false);
    let far = net.flag_at(FAR).unwrap();
    let near = net.flag_at(NEAR).unwrap();
    let detour = connect(&mut l, &mut net, NEAR, Kind::Land, SouthWest, 2);
    connect(&mut l, &mut net, Node { x: 17, y: 19 }, Kind::Land, East, 4);
    connect(
        &mut l,
        &mut net,
        Node { x: 21, y: 19 },
        Kind::Land,
        NorthEast,
        2,
    );
    let mut run = Replay::prepared(net, l, 1234);
    let hop = |r: &Replay| {
        r.network()
            .freight(near, far, r.logistics().unwrap().load())
            .unwrap()
            .road
            .unwrap()
    };
    assert_eq!(hop(&run), detour);
    until(&mut run, |l| l.load.staffed(water));
    assert_eq!(hop(&run), water);
    assert_eq!(
        run.network()
            .route(near, far, Mode::Walk)
            .unwrap()
            .route
            .unwrap()
            .roads[0],
        detour
    );
    edit(&mut run, Edit::RemoveRoad(water));
    assert_eq!(hop(&run), detour);
    let id = board(&mut run, FAR);
    until(&mut run, |l| l.wares[&id].delivered.is_some());
    check(&run, 8, 20);
}

#[test]
fn cutting_the_approach_releases_the_order_but_not_the_boat_in_transit() {
    let (mut w, r) = coast();
    let (net, l, water) = crossing(&mut w, &r, 1, false);
    let path = net.flag(l.depot.flag).unwrap().exits[East as usize].unwrap();
    let mut run = Replay::prepared(net, l, 1234);
    until(&mut run, |l| {
        l.staff[&water].is_some_and(|id| l.workers[&id].walk.is_some())
    });
    edit(&mut run, Edit::RemoveRoad(path));
    run = resume_copy(&run);
    assert!(run.logistics().unwrap().needed.contains(&water));
    assert_eq!(run.logistics().unwrap().depot.stock.wares[BOAT], 0);
    until(&mut run, |l| l.depot.stock.wares[BOAT] == 1);
    let home = run.logistics().unwrap().depot.flag;
    edit(&mut run, Edit::Begin(home, Kind::Land));
    for _ in 0..2 {
        edit(&mut run, Edit::Step(East));
    }
    until(&mut run, |l| l.load.staffed(water));
    economy::conserved(run.logistics().unwrap(), &[(Material::Boat, 1)]);
}
