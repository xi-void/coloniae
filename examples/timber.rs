//! One end-to-end command stream with per-tick simulation timings.
use settlers2_rs::{
    assets::Map,
    logistics::{schedule_timber, GoldStart, Stock},
    sim::replay::{Outcome, Replay},
    world::WorldRules,
};
use std::time::Instant;

fn main() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").expect("set S2_DATA"));
    let mut m = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut run = Replay::with_hq(&mut m.world, &rules, m.start.unwrap(), stock, 1234).unwrap();
    schedule_timber(&mut run).unwrap();
    let mut times = Vec::new();
    let mut last = None;
    for _ in 0..30000 {
        let timer = Instant::now();
        let outcomes = run.step();
        times.push(timer.elapsed().as_nanos());
        for c in outcomes {
            assert!(
                matches!(c.outcome, Outcome::Build(Ok(_)) | Outcome::Found(Ok(_))),
                "{c:?}"
            );
        }
        let l = run.logistics().unwrap();
        let s = l.economy();
        let state = (
            s.leveled,
            s.built,
            s.felled,
            s.logs_used,
            s.sawn,
            s.boards_stored,
            s.fresh_stored,
        );
        if last != Some(state) {
            println!("tick {}  leveled {} built {} felled {} logs used {} sawn {} returned {} from new timber {}  HQ {:?}", l.tick(),s.leveled,s.built,s.felled,s.logs_used,s.sawn,s.boards_stored,s.fresh_stored,&l.depot().stock.wares()[..3]);
            last = Some(state);
        }
        if s.first_return.is_some() {
            break;
        }
    }
    let l = run.logistics().unwrap();
    let s = l.economy();
    println!("{s:?}");
    assert!(
        s.first_return.is_some(),
        "{:?} {:?} {:?}",
        l.buildings().collect::<Vec<_>>(),
        l.workers().collect::<Vec<_>>(),
        l.wares().collect::<Vec<_>>()
    );
    assert_eq!((s.built, s.boards_used, s.stones_used), (2, 4, 2));
    times.sort_unstable();
    println!(
        "timber-v1 seed=1234 ticks={} ns/tick median={} p95={} p99={} max={}",
        l.tick(),
        times[times.len() / 2],
        times[times.len() * 95 / 100],
        times[times.len() * 99 / 100],
        times.last().unwrap()
    );
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        if let Some(line) = status.lines().find(|line| line.starts_with("VmHWM:")) {
            println!("{line}");
        }
    }
}
