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
        // A stationary pair ends the faster refill. Further births
        // stay on the original slots even when the cursor wraps.
        let due: &[u16] = match (ENHANCED, trees) {
            (false, 65..) => &[18, 274, 530, 786],
            (true, 32..=64) => &[18, 274],
            (true, 65..=127) => &[18, 82, 146, 274],
            (true, 128..) => &[18, 50, 82, 146],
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
    for y in 48..64 {
        for x in 32..40 {
            set(&mut w, Node { x, y }, 0xc430);
        }
    }
    let (net, mut l) = Logistics::found(&mut w, &r, START, fixture(0, 0)).unwrap();
    let mut rng = GameplayRng::new(1234);
    let mut expected = rng;
    for (second, north, south, births) in [(18, 1, 1, 2), (50, 2, 2, 2), (82, 3, 2, 1)] {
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
            let halfway = run.logistics().unwrap().wildlife().count();
            advance(&mut run, 50000);
            let l = run.logistics().unwrap();
            conserved(l, &[(Ham, 0)]);
            println!(
                "{ENHANCED},{trees},{hunter},{halfway},{},{},{}",
                l.wildlife().count(),
                l.production_stats().hunted,
                l.depot.stock.wares[Ham as usize]
            );
        }
    }
}
