//! A deterministic end-to-end run with the external installation, no display.
use settlers2_rs::{
    assets::Map,
    logistics::{schedule_delivery, GoldStart, Location, Stock},
    sim::replay::{Outcome, Replay},
    world::WorldRules,
};
use std::time::Instant;
fn main() {
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").expect("set S2_DATA"));
    let rules = WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let mut run = Replay::with_hq(&mut map.world, &rules, map.start.unwrap(), stock, 1234).unwrap();
    let target = schedule_delivery(&mut run).unwrap();
    let mut last = None;
    let mut time = Vec::new();
    for _ in 0..512 {
        let start = Instant::now();
        let commands = run.step();
        time.push(start.elapsed().as_nanos());
        for c in commands {
            assert!(
                matches!(c.outcome, Outcome::Build(Ok(_)) | Outcome::Dispatch(Ok(_))),
                "{c:?}"
            );
        }
        let l = run.logistics().unwrap();
        let actors: Vec<_> = l
            .workers()
            .map(|w| (w.id, w.duty, w.node, w.cargo, w.waiting))
            .collect();
        let state = (actors, l.counts());
        if last.as_ref() != Some(&state) {
            println!(
                "t={} helpers={} boards={} {:?} {:?}",
                l.tick(),
                l.depot().stock.helpers(),
                l.depot().stock.boards(),
                state.0,
                l.boards().next().map(|(_, b)| b.location)
            );
            last = Some(state);
        }
        if l.counts().delivered == 1 {
            break;
        }
    }
    let l = run.logistics().unwrap();
    let (_, b) = l.boards().next().unwrap();
    assert!(
        matches!(b.location,Location::Flag{flag,..} if Some(flag)==run.network().flag_at(target))
    );
    assert_eq!(l.counts().delivered, 1);
    time.sort_unstable();
    println!(
        "delivery-v1 seed=1234 ticks={} ns/tick median={} p95={} max={} {:?}",
        l.tick(),
        time[time.len() / 2],
        time[time.len() * 95 / 100],
        time.last().unwrap(),
        l.counts()
    );
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        if let Some(line) = status.lines().find(|line| line.starts_with("VmHWM:")) {
            println!("{line}");
        }
    }
}
