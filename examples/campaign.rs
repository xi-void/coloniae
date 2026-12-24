//! Read-only campaign audit and deterministic headless run.
use settlers2_rs::{
    assets::{Map, Mission},
    logistics::{campaign::Order, GoldStart, Stock},
    sim::replay::{
        save::{Save, Scenario},
        Command, Replay, Stamp,
    },
    world::WorldRules,
};
use std::{path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var_os("S2_DATA").ok_or("set S2_DATA")?);
    let rules = WorldRules::load(&root)?;
    let start = GoldStart::load(&root, Stock::Normal)?;
    let ticks = std::env::var("S2_SESSION_TICKS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(160)
        .max(1);
    let mut failures = 0;
    for n in 1..=19 {
        if std::env::var("S2_SESSION")
            .ok()
            .and_then(|s| s.parse::<u8>().ok())
            .is_some_and(|i| i != n)
        {
            continue;
        }
        let check = || -> Result<(), Box<dyn std::error::Error>> {
            let spec = if n <= 10 {
                Mission::load(&root, n)?
            } else {
                Mission::world(&root, n - 10)?
            };
            let name = spec.path();
            let mut map = Map::load(&root.join(&name))?;
            let mut run = Replay::mission(&mut map.world, &rules, spec, start.clone(), 1234)?;
            let timer = Instant::now();
            let mut samples = Vec::new();
            for tick in 1..=ticks {
                if run.campaign().unwrap().diary().is_some() {
                    run.schedule(
                        Stamp { tick, sequence: 0 },
                        Command::Campaign(Order::Continue),
                    )
                    .unwrap()
                }
                let begin = Instant::now();
                run.step();
                samples.push(begin.elapsed().as_nanos());
                if tick == 13 || tick % 5000 == 0 || tick == ticks {
                    let bytes = Save::capture(&run, &name, Scenario::Settlement)?.encode()?;
                    let resumed = Save::decode(&bytes)?.resume(&run)?;
                    assert!(run.checkpoint() == resumed.checkpoint());
                }
            }
            samples.sort_unstable();
            let c = run.campaign().unwrap();
            let rivals: Vec<_> = c
                .opponents()
                .map(|l| {
                    (
                        l.buildings().count(),
                        l.economy().built,
                        l.workers().count(),
                    )
                })
                .collect();
            println!("session={n} map={name} ticks={ticks} ai(sites,ready,workers)={rivals:?} rejected={} result={:?} ns_p50={} ns_p95={} elapsed={:?}",c.rejected_sites(),c.result(),samples[samples.len()/2],samples[samples.len()*95/100],timer.elapsed());
            Ok(())
        };
        if let Err(e) = check() {
            eprintln!("mission {n}: {e}");
            failures += 1
        }
    }
    if failures > 0 {
        return Err(format!("{failures} session failures").into());
    }
    Ok(())
}
