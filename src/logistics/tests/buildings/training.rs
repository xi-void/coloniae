//! A mint, fortress and two warehouses. Both the synthetic and installed
//! scenarios use ordinary player commands after initial placement.
use super::*;
use Job::{General, Private};
use Manage::{Military, Storage};
use Policy::{Export, Stop};
use StockItem::Worker as Person;

const REAR: Node = Node { x: 19, y: 16 };
const FRONT: Node = Node { x: 27, y: 16 };

fn order(run: &mut Replay, order: Manage) {
    assert_eq!(
        send(run, Command::Manage(order)),
        Outcome::Campaign(Ok(())),
        "{order:?}"
    );
}

fn wait_for(run: &mut Replay, condition: impl Fn(&Logistics) -> bool) {
    for _ in 0..20_000 {
        if condition(run.logistics().unwrap()) {
            return;
        }
        run.step();
    }
    let l = run.logistics().unwrap();
    panic!(
        "tick {}: {:?}, {:?}",
        l.tick,
        l.production_stats(),
        l.buildings().collect::<Vec<_>>()
    );
}

fn stock(l: &Logistics, f: FlagId, job: Job) -> u16 {
    l.store(f).stock.workers[job as usize]
}

fn account(run: &Replay) {
    let l = run.logistics().unwrap();
    // The workplace resident is already a worker. Reinforcements, including
    // those still on the road, are represented separately.
    let mut ranks = [0; 5];
    for (i, job) in Job::RANKS.into_iter().enumerate() {
        ranks[i] = l
            .depots()
            .map(|d| usize::from(d.stock.workers[job as usize]))
            .sum::<usize>()
            + l.workers().filter(|w| w.job == job).count()
            + usize::from(l.management().reserve(i as u8).0)
            + l.local_ranks(SITE)
                .iter()
                .filter(|&&rank| rank as usize == i)
                .count()
            + l.local_posts
                .arrivals(run.world())
                .filter(|a| a.2 == job)
                .count();
    }
    assert_eq!(l.management().reserve(4), (1, 1));
    assert_eq!(l.management().reserve(0), (1, 1));
    // Of six recruits, two trained to officer and general. The HQ started
    // with one other general available and another now held in reserve.
    assert_eq!(ranks, [4, 0, 0, 1, 3], "tick {}", l.tick);
}

// Mint ---- HQ --- training store --- fortress ----- frontline store
#[test]
fn release_and_redistribute_generals_to_front_then_replace_from_training_store() {
    let (mut w, rules) = flat();
    let mut start = fixture(28, 24);
    start.inventory.workers[Job::Builder as usize] = 3;
    start.inventory.workers[Job::Minter as usize] = 1;
    start.inventory.workers[General as usize] = 2;
    let inputs = [
        (Board, 24),
        (Stone, 24),
        (Beer, 6),
        (Shield, 6),
        (Sword, 6),
        (Gold, 4),
        (Coal, 4),
        (Coin, 0),
    ];
    for (m, count) in inputs {
        start.inventory.wares[m as usize] = count as u16;
    }
    let mut run = Replay::with_hq(&mut w, &rules, START, start, 1234).unwrap();
    run.initialize_reserve();
    let hq = run.logistics().unwrap().depot.flag;
    for _ in 0..2 {
        order(&mut run, Military(1, false));
        order(&mut run, Military(4, true));
    }
    link(&mut run, GATE, 3);
    let rear = build(&mut run, REAR, Storehouse);
    wait_for(&mut run, |l| l.depot_at(REAR).is_some());
    order(&mut run, Storage(hq, Person(Private), Export));
    wait_for(&mut run, |l| stock(l, rear, Private) == 5);
    assert_eq!(run.logistics().unwrap().counts.trained, 6);
    order(&mut run, Storage(hq, Person(Private), Export));

    link(&mut run, REAR.adjacent(SouthEast), 3);
    let fort = build(&mut run, SITE, Fortress);
    wait_for(&mut run, |l| l.local_ranks(SITE) == [0]);
    let l = run.logistics().unwrap();
    let resident = l.building(fort).unwrap().assigned.unwrap();
    assert_eq!(l.workers[&resident].job, Private);
    assert_eq!(stock(l, rear, Private), 3);
    order(&mut run, Manage::Coins(fort, true));
    link(&mut run, SITE.adjacent(SouthEast), 5);
    let front = build(&mut run, FRONT, Storehouse);
    wait_for(&mut run, |l| l.depot_at(FRONT).is_some());
    edit(&mut run, Edit::Begin(hq, Kind::Land));
    for _ in 0..4 {
        edit(&mut run, Edit::Step(West));
    }
    edit(&mut run, Edit::Finish);
    build(&mut run, Node { x: 12, y: 16 }, Mint);
    wait_for(&mut run, |l| l.production_stats().used[Coin as usize] == 4);
    let l = run.logistics().unwrap();
    assert_eq!(l.production_stats().produced[Coin as usize], 4);
    assert_eq!(l.production_stats().promotions, 7);
    assert_eq!(l.workers[&resident].job, General);
    assert_eq!(l.local_ranks(SITE), [3]);
    conserved(l, &inputs);
    account(&run);

    // Set both receiving policies first. The next open door may now
    // dispatch before a later command can disable the training store.
    for f in [hq, rear] {
        order(&mut run, Storage(f, Person(General), Stop));
    }
    for f in [hq, rear] {
        order(&mut run, Storage(f, Person(General), Export));
    }
    wait_for(&mut run, |l| {
        l.workers()
            .any(|w| w.job == General && w.duty == Duty::Transfer(front))
    });
    let l = run.logistics().unwrap();
    let exported = l
        .workers()
        .find(|w| w.job == General && w.duty == Duty::Transfer(front))
        .unwrap()
        .id;
    assert_ne!(resident, exported);
    assert_eq!(stock(l, hq, General), 0);
    order(&mut run, Military(4, false));
    let l = run.logistics().unwrap();
    let leaving = &l.workers[&resident];
    assert_eq!(leaving.home, front);
    assert_eq!(leaving.duty, Duty::Returning);
    assert_eq!(leaving.motion.unwrap().from, SITE);
    assert_eq!(l.occupation(fort, 0), 1);
    assert_eq!(stock(l, front, General), 0);

    let mut twin = resume_copy(&run);
    for game in [&mut run, &mut twin] {
        order(game, Military(4, true));
        let l = game.logistics().unwrap();
        assert_eq!(l.occupation(fort, 0), 2);
        let mut incoming = l.local_posts.arrivals(game.world());
        let arrival = incoming.next().unwrap();
        assert_eq!(arrival.2, Private);
        assert!(incoming.next().is_none());
        assert_eq!(stock(l, rear, Private), 2);
    }
    assert!(run.checkpoint() == twin.checkpoint());
    twin = resume_copy(&twin);
    let mut walked = [BTreeSet::new(), BTreeSet::new()];
    for _ in 0..1000 {
        assert_eq!(run.step(), twin.step());
        account(&run);
        let l = run.logistics().unwrap();
        for (i, id) in [resident, exported].into_iter().enumerate() {
            if let Some(worker) = l.workers.get(&id) {
                assert_eq!(worker.job, General);
                walked[i].insert(worker.node);
            }
        }
        assert_eq!(
            usize::from(stock(l, front, General))
                + [resident, exported]
                    .into_iter()
                    .filter(|id| l.workers.contains_key(id))
                    .count(),
            2
        );
    }
    for nodes in &walked {
        for x in 22..=27 {
            assert!(nodes.contains(&Node { x, y: 17 }), "missed {x}: {nodes:?}");
        }
    }
    for x in 16..22 {
        assert!(walked[1].contains(&Node { x, y: 17 }));
    }
    assert!(run.checkpoint() == twin.checkpoint());
    let l = run.logistics().unwrap();
    assert_eq!(stock(l, front, General), 2);
    assert_eq!(stock(l, rear, Private), 2);
    assert_eq!(
        l.stationed(l.building(fort).unwrap(), l.local_ranks(SITE)),
        [1, 0, 0, 1, 0]
    );
    conserved(l, &inputs);
}

#[test]
#[ignore = "requires German Gold game files"]
fn akarte07_train_with_mined_gold_then_move_two_generals_to_front() {
    fn connect(run: &mut Replay, from: FlagId, at: Node, kind: BuildingKind) -> FlagId {
        let f = build(run, at, kind);
        edit(run, Edit::Begin(from, Kind::Land));
        let target = at.adjacent(SouthEast);
        let road = send(
            run,
            Command::RoadTo {
                player: 0,
                at: target,
            },
        );
        assert!(matches!(road, Outcome::Build(Ok(Change::Built { to, .. })) if to == f));
        f
    }

    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut map = crate::assets::Map::load(&root.join(ECONOMY_MAP)).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let start = GoldStart::load(&root, Stock::Normal).unwrap();
    assert_eq!(start.inventory().workers()[General as usize], 0);
    for m in [Gold, Coin] {
        assert_eq!(start.inventory().wares()[m as usize], 0);
    }
    let mut run = Replay::with_hq(&mut map.world, &rules, map.start.unwrap(), start, 1234).unwrap();
    run.initialize_reserve();
    let hq = run.logistics().unwrap().depot.flag;
    for _ in 0..2 {
        order(&mut run, Military(1, false));
    }
    for _ in 0..5 {
        order(&mut run, Military(4, true));
    }
    let rear = connect(&mut run, hq, Node { x: 15, y: 51 }, Storehouse);
    advance(&mut run, 5_000);
    order(&mut run, Storage(hq, Person(Private), Export));
    advance(&mut run, 1_950);
    order(&mut run, Storage(hq, Person(Private), Export));
    let site = Node { x: 12, y: 46 };
    let fort = connect(&mut run, rear, site, Fortress);
    // The occupied fortress opens access to the goldfield to the northwest.
    advance(&mut run, 10_000);
    order(&mut run, Manage::Coins(fort, true));
    let front = connect(&mut run, hq, Node { x: 10, y: 56 }, Storehouse);
    connect(&mut run, hq, Node { x: 9, y: 51 }, Mint);
    connect(&mut run, fort, Node { x: 5, y: 43 }, GoldMine);
    advance(&mut run, 14_000);
    let l = run.logistics().unwrap();
    assert!(l.production_stats().produced[Gold as usize] >= 8);
    assert_eq!(l.production_stats().used[Coin as usize], 8);
    assert_eq!(l.production_stats().promotions, 20);
    assert_eq!(
        l.stationed(l.building(fort).unwrap(), l.local_ranks(site)),
        [0, 0, 0, 0, 5]
    );

    // First release to the nearest store while it still takes generals.
    order(&mut run, Military(4, false));
    advance(&mut run, 400);
    let l = run.logistics().unwrap();
    assert_eq!(stock(l, rear, General), 1);
    let privates = stock(l, rear, Private);
    assert!(privates > 1);
    for f in [hq, rear] {
        order(&mut run, Storage(f, Person(General), Stop));
    }
    for f in [hq, rear] {
        order(&mut run, Storage(f, Person(General), Export));
    }
    order(&mut run, Military(4, false));
    advance(&mut run, 100);
    let l = run.logistics().unwrap();
    assert_eq!(stock(l, front, General), 0);
    assert_eq!(stock(l, rear, General), 0);
    // Both soldiers now walk home. Transfer ends at the rear exit.
    assert_eq!(
        l.workers()
            .filter(|w| w.job == General && w.duty == Duty::Returning && w.home == front)
            .count(),
        2
    );
    let mut restored = resume_copy(&run);
    for game in [&mut run, &mut restored] {
        order(game, Military(4, true));
        advance(game, 400);
        let l = game.logistics().unwrap();
        assert_eq!(stock(l, rear, Private), privates - 1);
        assert_eq!(stock(l, front, General), 2);
        assert_eq!(
            l.stationed(l.building(fort).unwrap(), l.local_ranks(site)),
            [1, 0, 0, 0, 3]
        );
        assert_eq!(l.management().reserve(0), (1, 1));
    }
    assert!(run.checkpoint() == restored.checkpoint());
}
