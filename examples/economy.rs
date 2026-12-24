//! Normal Gold start. Timing and memory sampling are outside the replay.
use settlers2_rs::{
    assets::Map,
    logistics::{schedule_economy, GoldStart, Material::*, Stock, ECONOMY_MAP},
    sim::replay::{Outcome, Replay},
    world::WorldRules,
};
use std::time::Instant;

fn main() {
    let dir = std::path::PathBuf::from(std::env::var_os("S2_DATA").expect("set S2_DATA"));
    let mut m = Map::load(&dir.join(ECONOMY_MAP)).unwrap();
    let rules = WorldRules::load(&dir).unwrap();
    let stock = GoldStart::load(&dir, Stock::Normal).unwrap();
    let mut run = Replay::with_hq(&mut m.world, &rules, m.start.unwrap(), stock, 1234).unwrap();
    schedule_economy(&mut run).unwrap();
    let mut times = Vec::with_capacity(50_000);
    let mut first_tool = None;
    let mut first_meal = None;
    let mut peak = 0;
    for t in 1..=50_000 {
        let start = Instant::now();
        let outcomes = run.step();
        times.push(start.elapsed().as_nanos());
        for cmd in outcomes {
            assert!(
                matches!(
                    cmd.outcome,
                    Outcome::Build(Ok(_)) | Outcome::Found(Ok(_)) | Outcome::Adjusted(Some(_))
                ),
                "{cmd:?}"
            );
        }
        let l = run.logistics().unwrap();
        let p = l.production_stats();
        peak = peak.max(l.workers().count());
        if p.produced[Bread as usize] + p.produced[Ham as usize] > 0 {
            first_meal.get_or_insert(t);
        }
        let stored = p.stored[Tongs as usize..=Bow as usize].iter().sum::<u64>();
        if stored > 0 {
            first_tool.get_or_insert(t);
        }
        if t % 10000 == 0 {
            println!(
                "tick={t} built={} delivered={} stalled_2400={} tools={} returned={stored}",
                l.economy().built,
                l.counts().delivered,
                l.stalled(2400).count(),
                p.tools
            );
        }
    }
    let l = run.logistics().unwrap();
    let p = l.production_stats();
    for m in [
        Grain, Flour, Water, Bread, Pork, Ham, Fish, Coal, Ore, Iron, Board,
    ] {
        let i = m as usize;
        println!(
            "{m:?} produced={} used_in_recipes={} HQ={}",
            p.produced[i],
            p.used[i],
            l.depot().stock.wares()[i]
        );
    }
    times.sort_unstable();
    println!("seed=1234 peak_workers={peak} first_meal={} first_tool_at_hq={} extracted={} routes={} candidate_checks={} tick_ns(p50,p95,p99)={:?}",
        first_meal.unwrap(),first_tool.unwrap(),p.extracted,l.economy().route_checks,l.economy().demand_checks,[times[25000],times[47500],times[49500]]);
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        if let Some(line) = status.lines().find(|line| line.starts_with("VmHWM:")) {
            println!("{line}");
        }
    }
}
