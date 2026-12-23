//! Headless M002 workload. One site query, one road step and one
//! instrumented gameplay draw per tick. No acting settlers or routing.
use settlers2_rs::assets::Map;
use settlers2_rs::sim::replay::{Command, Replay, Stamp};
use settlers2_rs::world::{Direction, Node, Queries, Road, WorldRules};
use std::hint::black_box;
use std::time::Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const SAMPLES: usize = 101;
    const BATCH: u64 = 11_520;
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").ok_or("set S2_DATA")?);
    let world = Map::load(&root.join("DATA/MAPS/MISS200.WLD"))?.world;
    let rules = WorldRules::load(&root)?;
    let q = Queries::new(&world, &rules);
    let mut run = Replay::new(q, 1234);
    let mut samples = [0f64; SAMPLES];
    let mut count = 0;
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..BATCH {
            let tick = run.simulation().ticks() + 1;
            let n = Node {
                x: (tick % 64) as i32,
                y: ((tick / 64) % 64) as i32,
            };
            let direction = Direction::ALL[(tick % 6) as usize];
            let road = Command::RoadStep {
                from: n,
                direction,
                road: Road::Land,
                player: 0,
            };
            for (sequence, command) in [(2, Command::DrawForTest), (1, road), (0, Command::Site(n))]
            {
                run.schedule(Stamp { tick, sequence }, command).unwrap();
            }
            count += black_box(run.step()).len();
        }
        *sample = start.elapsed().as_nanos() as f64 / BATCH as f64;
    }
    assert_eq!(count as u64, 3 * SAMPLES as u64 * BATCH);
    assert_eq!(run.simulation().frame(), 1);
    samples.sort_by(f64::total_cmp);
    println!("replay-v1 MISS200 seed=1234 ticks={} commands={count} batches={SAMPLES} steps_per_batch={BATCH}",run.simulation().ticks());
    println!(
        "batch mean ns/step  median={:.2}  p95={:.2}  max={:.2}",
        samples[50], samples[95], samples[100]
    );
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for row in status
            .lines()
            .filter(|s| s.starts_with("VmRSS:") || s.starts_with("VmHWM:"))
        {
            println!("{row}");
        }
    }
    Ok(())
}
