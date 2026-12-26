//! Measure bounded uncached queries over a split grid of physical roads.
#[path = "../tests/support/mod.rs"]
mod support;
use settlers2_rs::roads::{Mode, Network, FIND_LIMIT};
use settlers2_rs::world::{Ground, World, WorldRules};
use std::time::Instant;
use support::{grid, Stream, SEED};

fn main() {
    let w = World::new(128, 128).unwrap().with_fixture_owner(0).unwrap();
    let r = WorldRules::uniform_fixture(Ground::Meadow);
    let mut net = Network::new(&w, &r);
    let g = grid(&mut net, 48);
    println!(
        "grid-v1 seed={SEED} flags={} roads={} queue_samples={} limit={FIND_LIMIT}",
        g.ids.len(),
        g.edges.len(),
        g.queue.len()
    );
    for mode in [Mode::Walk, Mode::Ware] {
        let mut rng = Stream(SEED);
        let mut times = Vec::new();
        let mut hits = [0; 256];
        let mut misses = [0; 256];
        let mut widths = Vec::new();
        let (mut failed, mut expanded, mut failed_expanded, mut ties, mut improved, mut pruned) =
            (0, 0, 0, 0, 0, 0);
        for _ in 0..256 {
            let a = g.ids[rng.next() % g.ids.len()];
            let b = g.ids[rng.next() % g.ids.len()];
            let start = Instant::now();
            let s = net.search(a, b, mode, FIND_LIMIT, &g.load).unwrap();
            let elapsed = start.elapsed().as_nanos();
            times.push(elapsed);
            widths.push(s.stats.peak_frontier);
            expanded += s.stats.expanded;
            ties += s.stats.equal_cost;
            improved += s.stats.improved;
            pruned += s.stats.over_limit;
            if s.route.is_none() {
                misses[failed] = elapsed;
                failed += 1;
                failed_expanded += s.stats.expanded;
            } else {
                hits[times.len() - 1 - failed] = elapsed;
            }
        }
        widths.sort_unstable();
        let first = times[0];
        let hits = &mut hits[..times.len() - failed];
        let misses = &mut misses[..failed];
        hits.sort_unstable();
        misses.sort_unstable();
        times.sort_unstable();
        println!("{mode:?} queries=256 failed={failed} expansions={expanded} failed_expansions={failed_expanded} equal={ties} improved={improved} over_limit={pruned}");
        println!(
            "time_ns first={first} mean={} success_p50={} failure_p50={}",
            times.iter().sum::<u128>() / times.len() as u128,
            hits[hits.len() / 2],
            misses[misses.len() / 2]
        );
        println!(
            "frontier p50/p95/max={}/{}/{} time_ns p50/p95/max={}/{}/{}",
            widths[127], widths[243], widths[255], times[127], times[243], times[255]
        );
    }
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines().filter(|s| s.starts_with("VmHWM:")) {
            println!("{line}");
        }
    }
}
