use super::*;
use crate::sim::GameplayRng;

const ENHANCED: bool = cfg!(feature = "forest-wildlife");

fn grove(count: i32) -> (World, WorldRules) {
    let mut w = World::new(64, 64).unwrap();
    // Block 18. The hunter is ten steps from the near edge.
    for i in 0..count {
        set(
            &mut w,
            Node {
                x: 32 + i % 8,
                y: 16 + i / 8,
            },
            0xc430,
        );
    }
    (w, WorldRules::uniform_fixture(Ground::Meadow))
}

#[test]
fn forest_births_match_cover_and_consume_one_draw_per_animal() {
    for trees in [0, 31, 32, 64, 65, 100, 127, 128] {
        let (mut w, r) = grove(trees);
        // Keep the population stationary to separate births from migration.
        w.animals.extend([(Node { x: 32, y: 16 }, 6); 4]);
        let (net, mut l) = Logistics::found(&mut w, &r, START, fixture(0, 0)).unwrap();
        let mut rng = GameplayRng::new(1234);
        let mut expected = rng;
        let mut visits = Vec::new();
        for second in 1..=1280 {
            let count = l.wildlife().count();
            l.repopulate(&net, &mut rng);
            if l.wildlife().count() > count {
                visits.push(second);
                expected.draw();
            }
            assert_eq!(rng, expected);
        }
        // Hold prey still to check local limits, phase alignment and wrap.
        let due: &[u16] = match (ENHANCED, trees) {
            (false, 65..) => &[18, 274, 530, 786],
            (true, 32..=64) => &[18, 146],
            (true, 65..=127) => &[18, 50, 82, 146, 210, 274],
            (true, 128..) => &[18, 50, 82, 114, 146, 178, 210, 242],
            _ => &[],
        };
        assert_eq!(visits, due, "{trees} trees");
        assert_eq!(l.wildlife().count(), 4 + visits.len());
        assert_eq!(
            l.works.animals.values().map(Vec::len).sum::<usize>(),
            l.wildlife().count()
        );
        if ENHANCED {
            assert!(l
                .works
                .animals
                .values()
                .filter(|v| v[0] != 6)
                .all(|v| v.len() == 1));
            assert_eq!(l.works.animals[&Node { x: 32, y: 16 }].len(), 4);
        }
    }
}

#[test]
#[cfg(feature = "forest-wildlife")]
fn simultaneous_groves_refill_on_their_own_slots() {
    let (mut w, r) = grove(128);
    // Blocks 18 and 50 are visited in the same second, one phase apart.
    for y in 48..63 {
        for x in 32..40 {
            set(&mut w, Node { x, y }, 0xc430);
        }
    }
    let (net, mut l) = Logistics::found(&mut w, &r, START, fixture(0, 0)).unwrap();
    let mut rng = GameplayRng::new(1234);
    let mut expected = rng;
    for (second, north, south, births) in [
        (18, 1, 1, 2),
        (50, 2, 2, 2),
        (82, 3, 3, 2),
        (114, 4, 4, 2),
        (146, 5, 4, 1),
    ] {
        l.works.wildlife_scan = second - 1;
        l.repopulate(&net, &mut rng);
        for _ in 0..births {
            expected.draw();
        }
        assert_eq!(rng, expected);
        assert_eq!(l.wildlife().filter(|(_, a)| a.node.y < 32).count(), north);
        assert_eq!(l.wildlife().filter(|(_, a)| a.node.y >= 32).count(), south);
    }
}

#[test]
#[cfg(feature = "forest-wildlife")]
fn forest_waits_for_an_unclaimed_tree_without_rolling_species() {
    let (mut w, r) = grove(32);
    let (net, mut l) = Logistics::found(&mut w, &r, START, fixture(0, 0)).unwrap();
    let mut rng = GameplayRng::new(321);
    let mut expected = rng;
    for y in 16..20 {
        for x in 32..40 {
            l.works.claims.insert(Node { x, y });
        }
    }
    l.works.wildlife_scan = 17;
    l.repopulate(&net, &mut rng);
    assert_eq!(l.wildlife().count(), 0);
    assert_eq!(rng, expected);

    let free = Node { x: 39, y: 19 };
    l.works.claims.remove(&free);
    l.works.wildlife_scan = 17;
    l.repopulate(&net, &mut rng);
    expected.draw();
    assert_eq!(rng, expected);
    assert_eq!(l.wildlife().next().unwrap().1.node, free);
}

#[test]
fn forest_uses_live_growth_and_never_culls_after_logging() {
    let (mut w, r) = grove(if ENHANCED { 32 } else { 65 });
    let (mut net, mut l) = Logistics::found(&mut w, &r, START, fixture(0, 0)).unwrap();
    let mut rng = GameplayRng::new(4321);
    let at = Node { x: 32, y: 16 };
    for (object, expected) in [(0xc420, 0), (0xc438, 0), (0xc437, 1), (0, 1), (0xc430, 2)] {
        net.set_object(at, object);
        l.works.wildlife_scan = 17;
        l.repopulate(&net, &mut rng);
        assert_eq!(l.wildlife().count(), expected);
    }
}

#[test]
fn forest_continues_across_native_saves_and_frame_wrap() {
    let (mut w, r) = grove(128);
    let mut a = start(&mut w, &r, 1, 0);
    let mut b = resume_copy(&a);
    for tick in 1..=12000 {
        if matches!(tick, 144 | 400 | 656 | 912 | 1168 | 1680 | 2048 | 11520) {
            b = resume_copy(&b);
        }
        assert_eq!(a.step(), b.step());
        if tick == 144 {
            assert_eq!(a.logistics().unwrap().wildlife().count(), 1);
        }
    }
    assert!(a.checkpoint() == b.checkpoint());
}

#[test]
#[cfg(feature = "forest-wildlife")]
fn mature_grove_supplies_one_connected_hunter() {
    let (mut w, r) = grove(100);
    let mut run = single(&mut w, &r, supplied(Hunter), Hunter);
    for _ in 0..2 {
        let before = run.logistics().unwrap().depot.stock.wares[Ham as usize];
        advance(&mut run, 10000);
        let l = run.logistics().unwrap();
        conserved(l, &[(Ham, 0)]);
        // Ten deliveries per 10k ticks leaves room for construction,
        // walking and haulers. Two windows distinguish refill from a burst.
        assert!(l.depot.stock.wares[Ham as usize] >= before + 10);
        run = resume_copy(&run);
    }
}

#[test]
fn hunter_sharing_a_grove_respects_the_first_claim() {
    let (mut w, r) = grove(0);
    let mut run = single(&mut w, &r, supplied(Hunter), Hunter);
    advance(&mut run, 5000);
    let mut l = run.logistics().unwrap().clone();
    let b = l.building_at(SITE).unwrap();
    let (flag, id) = (b.flag, b.assigned.unwrap());
    let next = TARGET.adjacent(East);
    l.wildlife.add(TARGET, 1);
    l.works.animals.entry(TARGET).or_default().push(1);
    l.works.claims.insert(TARGET);
    l.wildlife.reserve(TARGET, &l.works.scripts);
    let mut rng = GameplayRng::new(1234);
    let mut expected = rng;
    l.start_outside(run.network(), flag, id, &mut rng);
    assert_eq!(l.building(flag).unwrap().blocked, Some(Blocker::NoField));
    assert_eq!(rng, expected);

    l.wildlife.add(next, 1);
    l.works.animals.entry(next).or_default().push(1);
    l.start_outside(run.network(), flag, id, &mut rng);
    assert!(l.works.claims.contains(&TARGET));
    assert_eq!(l.works.claims.contains(&next), ENHANCED);
    if ENHANCED {
        expected.draw();
    }
    assert_eq!(rng, expected);
}

#[cfg(feature = "forest-wildlife")]
#[test]
fn two_hunters_keep_distinct_prey_across_a_native_save() {
    let (mut w, r) = grove(80);
    let mut s = supplied(Hunter);
    s.inventory.workers[Job::Builder as usize] = 2;
    s.inventory.workers[Job::Hunter as usize] = 2;
    let mut run = Replay::with_hq(&mut w, &r, START, s, 1234).unwrap();
    for x in [16, 19] {
        link(&mut run, Node { x, y: 17 }, 3);
    }
    let flags = [19, 22].map(|x| build(&mut run, Node { x, y: 16 }, Hunter));
    // Let both hunters finish a cycle, then restart them on the same pass.
    advance(&mut run, 3_000);
    for producing in [false, true] {
        for flag in flags {
            assert_eq!(
                send(
                    &mut run,
                    Command::Manage(Manage::Production(flag, producing))
                ),
                Outcome::Campaign(Ok(()))
            );
        }
        if !producing {
            advance(&mut run, 1_200);
        }
    }
    // Only the two hunters can hold outdoor claims in this settlement.
    advance(&mut run, 48);
    let l = run.logistics().unwrap();
    assert_eq!(l.works.claims.len(), 2);
    let before = l.production_stats().hunted;
    let mut restored = resume_copy(&run);
    advance(&mut run, 2_000);
    advance(&mut restored, 2_000);
    assert!(restored.checkpoint() == run.checkpoint());
    let l = restored.logistics().unwrap();
    assert!(l.production_stats().hunted >= before + 2);
    conserved(l, &[(Ham, 0)]);
}

fn live_animals(l: &Logistics) -> usize {
    // The actor stays indexed between the shot and dressing the carcass.
    l.wildlife().count() - l.works.carcasses.len()
}

#[test]
#[ignore = "matched 100k-tick wildlife and hunting comparison"]
fn forest_yield() {
    println!("enhanced,trees,hunter,alive_50k,alive_100k,hunted,ham_at_hq");
    for trees in [0, 48, 80, 100, 128] {
        for hunter in [false, true] {
            let (mut w, r) = grove(trees);
            let mut run = if hunter {
                single(&mut w, &r, supplied(Hunter), Hunter)
            } else {
                start(&mut w, &r, 12, 12)
            };
            let tick = run.simulation().ticks() as usize;
            advance(&mut run, 50000 - tick);
            let halfway = live_animals(run.logistics().unwrap());
            advance(&mut run, 50000);
            let l = run.logistics().unwrap();
            conserved(l, &[(Ham, 0)]);
            println!(
                "{ENHANCED},{trees},{hunter},{halfway},{},{},{}",
                live_animals(l),
                l.production_stats().hunted,
                l.depot.stock.wares[Ham as usize]
            );
        }
    }
}

#[test]
#[ignore = "matched 100k-tick food deliveries from woodland and bread"]
fn forest_food_yield() {
    food_matrix("fixture", fixture(24, 24));
}

#[test]
#[ignore = "same meadow with German Gold speeds, priorities and scripts"]
fn forest_food_installed() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut start = GoldStart::load(&root, Stock::Normal).unwrap();
    start.inventory = fixture(24, 24).inventory;
    food_matrix("installed", start);
}

fn food_matrix(rules: &str, mut start: GoldStart) {
    // All four road segments are staffed even when the western site is empty.
    // The bakery has a one-segment haul. The hunters have one and two.
    let bread = [(10, Well), (13, Bakery), (19, Mill), (22, Farm)];
    let woods = [(13, Forester), (19, Hunter), (22, Hunter)];
    start.inventory.wares[Stone as usize] = 12;
    start.inventory.workers[Job::Builder as usize] = 2;
    println!("rules,enhanced,seed,trees,meal,workers,boards,stones,first_tick,first_50k,last_50k,total,produced,pickups,last_pickups,blocked,live25,live50,live75,live100,planted,grain,flour,water,hunt_starts,no_game,claimed,no_path,full_flag,no_grain,no_flour,no_water,hunt_home,largest_planted_block");
    for seed in [1234, 17, 2026, 65537, 0x1234_5678, 0xcafe_2040] {
        for trees in [0, 80, 128] {
            let [bread_yield, ham_yield] = [(Bread, bread.as_slice()), (Ham, woods.as_slice())]
                .map(|(meal, sites)| {
                    let (mut w, r) = grove(trees);
                    w.plane_mut(Layer::Resources)[16 * 64 + 10] = 0x21;
                    let mut s = start.clone();
                    for &(_, kind) in sites {
                        if kind != Well {
                            s.inventory.workers[kind.job() as usize] += 1;
                        }
                    }
                    let mut run = Replay::with_hq(&mut w, &r, START, s, seed).unwrap();
                    for x in [10, 13] {
                        edit(&mut run, Edit::Place(Node { x, y: 17 }));
                    }
                    for x in [10, 13, 16, 19] {
                        link(&mut run, Node { x, y: 17 }, 3);
                    }
                    // Match the founding tick at each x, including the unused well slot.
                    if meal == Ham {
                        advance(&mut run, 1);
                    }
                    for &(x, kind) in sites {
                        build(&mut run, Node { x, y: 16 }, kind);
                    }
                    measure_food(&mut run, rules, seed, trees, meal, sites.len())
                });
            // Require a working control. Winning on receipts with one fewer
            // producer also wins per worker. Do not impose this on bare sites.
            for (period, bread, ham) in [
                ("full run", bread_yield.0, ham_yield.0),
                ("last half", bread_yield.1, ham_yield.1),
            ] {
                assert!(
                    bread > 0,
                    "{rules} seed {seed}, {trees} trees, {period}: no bread"
                );
                if ENHANCED && trees > 0 {
                    assert!(
                        ham > bread,
                        "{rules} seed {seed}, {trees} trees, {period}: {ham} ham, {bread} bread"
                    );
                }
            }
        }
    }
}

fn measure_food(
    run: &mut Replay,
    rules: &str,
    seed: u32,
    trees: i32,
    meal: Material,
    workers: usize,
) -> (u16, u16) {
    let mut first_tick = None;
    let mut first = 0;
    let mut first_pickups = 0;
    let mut live = [0; 4];
    let mut hunt_starts = 0;
    let mut hunt_home = 0;
    let (mut no_game, mut claimed, mut no_path, mut full_flag) = (0, 0, 0, 0);
    let (mut no_grain, mut no_flour, mut no_water) = (0, 0, 0);
    let i = meal as usize;
    for tick in run.simulation().ticks() + 1..=100_000 {
        assert!(run.step().is_empty());
        let l = run.logistics().unwrap();
        let stock = l.depot.stock.wares[i];
        if stock > 0 {
            first_tick.get_or_insert(tick);
        }
        if tick % 25_000 == 0 {
            l.works.check_demand();
            live[(tick / 25_000 - 1) as usize] = live_animals(l);
            assert_eq!(l.production_stats().stored[i], u64::from(stock));
        }
        if tick == 50_000 {
            first = stock;
            first_pickups = l.counts().pickups;
        }
        // Count second-half worker-ticks with each reported impediment.
        if tick > 50_000 {
            for b in l.buildings() {
                if b.kind == Hunter && b.started.is_some() {
                    hunt_starts += u32::from(b.started == Some(tick));
                    hunt_home += u32::from(b.home);
                }
                match (b.kind, b.blocked) {
                    (Hunter, Some(Blocker::NoGame)) => no_game += 1,
                    (Hunter, Some(Blocker::NoField)) => claimed += 1,
                    (Hunter, Some(Blocker::NoPath)) => no_path += 1,
                    (_, Some(Blocker::FullFlag)) => full_flag += 1,
                    (Mill, Some(Blocker::Missing(Grain))) => no_grain += 1,
                    (Bakery, Some(Blocker::Missing(Flour))) => no_flour += 1,
                    (Bakery, Some(Blocker::Missing(Water))) => no_water += 1,
                    _ => {}
                }
            }
        }
    }
    let l = run.logistics().unwrap();
    assert_eq!(l.tick(), 100_000);
    assert_eq!(l.buildings().filter(|b| b.staffed()).count(), workers);
    assert_eq!(l.staff.values().flatten().count(), 4);
    conserved(
        l,
        &[
            (Board, 24),
            (Stone, 12),
            (Grain, 0),
            (Water, 0),
            (Flour, 0),
            (Bread, 0),
            (Ham, 0),
        ],
    );
    let total = l.depot.stock.wares[i];
    let costs = l.economy();
    let counts = l.counts();
    let p = l.production_stats();
    // The forester's whole planting radius is in the four western blocks.
    let q = run.network().queries();
    let mut cover = [0; 4];
    for y in 0..32 {
        for x in 0..32 {
            if q.object(Node { x, y }) & 0xfc38 == 0xc430 {
                cover[(x / 16 + 2 * (y / 16)) as usize] += 1;
            }
        }
    }
    let largest = cover.into_iter().max().unwrap();
    let [a, b, c, d] = live;
    println!(
        "{rules},{ENHANCED},{seed},{trees},{meal:?},{workers},{},{},{},{first},{},{total},{},{},{},{},{a},{b},{c},{d},{},{},{},{},{hunt_starts},{no_game},{claimed},{no_path},{full_flag},{no_grain},{no_flour},{no_water},{hunt_home},{largest}",
        costs.boards_used, costs.stones_used, first_tick.map_or(String::new(), |t| t.to_string()),
        total - first, p.produced[i], counts.pickups, counts.pickups - first_pickups, counts.blocked,
        p.trees_planted, p.produced[Grain as usize], p.produced[Flour as usize], p.produced[Water as usize],
    );
    (total, total - first)
}
