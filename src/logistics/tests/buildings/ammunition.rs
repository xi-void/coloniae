//! Follow real construction, porter and carrier journeys in a settlement
//! without targets. Only the repeated charge test supplies the firing events.
use super::*;

const STONE: usize = Stone as usize;
const NEAR: Node = Node { x: 19, y: 16 };

#[test]
#[ignore = "requires German Gold game files"]
fn installed_catapult_has_distinct_construction_and_ammunition_budgets() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    // GoldStart checks the native costs, job, work steps and input slots
    // against the installed building descriptor.
    let start = GoldStart::load(&root, Stock::Normal).unwrap();
    assert_eq!(start.priorities.weight(Catapult, Stone), 80);
    assert_eq!(Catapult.cost(Stone), 2);
    assert_eq!(Catapult.capacity(Stone), 4);
    assert_eq!(Catapult.job(), Job::Helper);
}

fn check(l: &Logistics, f: FlagId) -> (u8, u8) {
    let b = l.building(f).unwrap();
    let inbound = l
        .wares()
        .filter(|(_, v)| v.to_building && v.target == f && v.material == Stone);
    assert_eq!(inbound.count(), usize::from(b.inbound[STONE]));
    let total = b.inbound[STONE] + b.stock[STONE];
    if b.stage == Stage::Ready {
        assert_eq!((b.built[Board as usize], b.built[STONE]), (4, 2));
        assert!(total <= 4);
    } else {
        assert!(total + b.built[STONE] <= 2);
    }
    conserved(l, &[(Stone, 12), (Board, 12)]);
    (b.stock[STONE], b.inbound[STONE])
}

#[test]
fn catapult_receives_one_stone_then_recovers_the_remaining_orders_after_a_cut() {
    let (mut w, r) = flat();
    let mut run = Replay::with_hq(&mut w, &r, START, supplied(Catapult), 1234).unwrap();
    let middle = link(&mut run, GATE, 3);
    link(&mut run, NEAR.adjacent(SouthEast), 3);
    let f = build(&mut run, SITE, Catapult);
    let mut first = None;
    let mut flags = BTreeSet::new();
    let mut carriers = BTreeSet::new();
    let mut entering = false;
    for _ in 0..8000 {
        run.step();
        let l = run.logistics().unwrap();
        let (stock, _) = check(l, f);
        if l.building(f).unwrap().stage != Stage::Ready {
            continue;
        }
        if stock > 0 {
            assert_eq!(stock, 1);
            assert!(l.ware(first.unwrap()).is_none());
            break;
        }
        if let Some((id, _)) = l
            .wares()
            .find(|(_, v)| v.target == f && v.material == Stone)
        {
            let id = *first.get_or_insert(id);
            match l.ware(id).unwrap().location {
                Location::Reserved => {}
                Location::Flag { flag, .. } => {
                    flags.insert(flag);
                }
                Location::Carried(by) => {
                    carriers.insert(by);
                    entering |= l.workers[&by].entering == Some(f);
                }
            }
        }
    }
    let l = run.logistics().unwrap();
    assert_eq!(l.resident(l.building(f).unwrap()), Some(Job::Helper));
    assert_eq!(flags, BTreeSet::from([l.depot.flag, middle]));
    assert_eq!(carriers.len(), 3); // porter, first road, last road
    assert!(entering);
    assert_eq!(check(l, f), (1, 3));
    let road = run.network().flag(middle).unwrap().exits[East as usize].unwrap();
    let mut twin = resume_copy(&run);
    for replay in [&mut run, &mut twin] {
        edit(replay, Edit::RemoveRoad(road));
        advance(replay, 600);
        let (stock, inbound) = check(replay.logistics().unwrap(), f);
        assert!((1..4).contains(&stock));
        assert_eq!(inbound, 0);
        assert_eq!(link(replay, NEAR.adjacent(SouthEast), 3), f);
        for _ in 0..3000 {
            replay.step();
            check(replay.logistics().unwrap(), f);
        }
        let l = replay.logistics().unwrap();
        assert_eq!(check(l, f), (4, 0));
        assert_eq!(l.production_stats().used[STONE], 0);
        assert_eq!(l.economy().stones_used, 2);
    }
    assert_eq!(run.checkpoint(), twin.checkpoint());
}

#[test]
fn repeated_ammunition_debits_reopen_exactly_one_place_each() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Catapult), Catapult);
    advance(&mut run, 6000);
    let mut l = run.logistics().unwrap().clone();
    let f = l.building_at(SITE).unwrap().flag;
    let mut net = Network::from_queries(run.network().queries());
    let mut rng = crate::sim::GameplayRng::new(0);
    assert_eq!(check(&l, f), (4, 0));
    for frame in 1u16..=2400 {
        if frame.is_multiple_of(144) && l.building(f).unwrap().stock[STONE] > 0 {
            let before = l.building(f).unwrap().deficit(Stone);
            l.consume_ammunition(f);
            assert_eq!(l.building(f).unwrap().deficit(Stone), before + 1);
        }
        l.advance(&mut net, l.tick + 1, frame, &mut rng);
        check(&l, f);
    }
    assert_eq!(l.production_stats().used[STONE], 10);
    assert_eq!(l.economy().stones_used, 2);
    assert_eq!(check(&l, f), (0, 0));
    assert_eq!(
        l.building(f).unwrap().blocked,
        Some(Blocker::Missing(Stone))
    );
}

#[test]
fn stopped_catapult_releases_a_stone_returned_by_a_blocked_porter() {
    let (mut w, r) = flat();
    let mut run = single(&mut w, &r, supplied(Catapult), Catapult);
    advance(&mut run, 6000);
    let mut l = run.logistics().unwrap().clone();
    let f = l.building_at(SITE).unwrap().flag;
    let mut net = Network::from_queries(run.network().queries());
    l.consume_ammunition(f);
    l.send_freight(&net);
    let home = l.depot.flag;
    let porter = l.store(home).gate.unwrap();
    let cargo = l.workers[&porter].cargo.unwrap();
    assert_eq!(l.ware(cargo).unwrap().material, Stone);
    assert_eq!(check(&l, f), (3, 1));

    // Saturate the departure flag after this porter has physically left.
    for _ in 0..8 {
        let id = l.reserve(Board, home, false, l.tick);
        assert_eq!(l.requests.pop_back(), Some(id));
        l.depot.stock.wares[BOARD] -= 1;
        assert!(l.put(&net, home, id));
    }
    assert!(l.manage(0, Manage::Production(f, false)));
    assert_eq!(check(&l, f), (3, 1));
    let mut rng = crate::sim::GameplayRng::new(0);
    for frame in 1..=80 {
        l.advance(&mut net, l.tick + 1, frame, &mut rng);
        check(&l, f);
    }
    assert_eq!(check(&l, f), (3, 0));
    assert_eq!(l.available(Stone), 6);
    assert!(l.ware(cargo).is_none());
    assert!(l.requests.is_empty());
}

#[test]
fn catapult_accepts_direct_quarry_output_and_keeps_excess_in_storage() {
    let (mut w, r) = flat();
    set(&mut w, TARGET, 0xcc05);
    let mut s = supplied(Quarry);
    s.priorities.base[Catapult as usize] = 80;
    s.inventory.wares[STONE] = 2;
    let mut run = Replay::with_hq(&mut w, &r, START, s, 1234).unwrap();
    link(&mut run, GATE, 3);
    let f = build(&mut run, NEAR, Catapult);
    advance(&mut run, 6000);
    let l = run.logistics().unwrap();
    assert_eq!(
        l.building(f).unwrap().blocked,
        Some(Blocker::Missing(Stone))
    );
    link(&mut run, NEAR.adjacent(SouthEast), 3);
    let source = build(&mut run, SITE, Quarry);
    let mut direct = BTreeSet::new();
    for _ in 0..15000 {
        run.step();
        let l = run.logistics().unwrap();
        for (id, v) in l
            .wares()
            .filter(|(_, v)| v.source == source && v.target == f)
        {
            assert_eq!(v.material, Stone);
            direct.insert(id);
        }
        conserved(l, &[(Stone, 2)]);
    }
    let l = run.logistics().unwrap();
    assert_eq!(direct.len(), 4);
    assert_eq!(l.building(f).unwrap().stock[STONE], 4);
    assert_eq!(l.depot.stock.wares[STONE], 1);
    assert_eq!(l.production_stats().quarried, 5);
}
