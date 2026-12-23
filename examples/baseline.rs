//! Smallest repeatable headless workload. No actors or routing yet.
use settlers2_rs::sim::Simulation;
use std::hint::black_box;
use std::time::Instant;

fn main() {
    const SAMPLES: usize = 101;
    const BATCH: u64 = 11_520;
    let mut times = [0f64; SAMPLES];
    let mut sim = Simulation::with_seed(1234);
    for ns in &mut times {
        let start = Instant::now();
        for _ in 0..BATCH {
            black_box(&mut sim).step();
        }
        *ns = start.elapsed().as_nanos() as f64 / BATCH as f64;
    }
    times.sort_by(f64::total_cmp);
    assert_eq!(sim.ticks(), BATCH * SAMPLES as u64);
    assert_eq!(sim.frame(), 1);
    println!(
        "clock-only seed=1234 ticks={} batches={SAMPLES} steps_per_batch={BATCH}",
        sim.ticks()
    );
    println!(
        "batch mean ns/step  median={:.2}  p95={:.2}  max={:.2}",
        times[50], times[95], times[100]
    );
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for row in status
            .lines()
            .filter(|s| s.starts_with("VmRSS:") || s.starts_with("VmHWM:"))
        {
            println!("{row}");
        }
    }
    println!("routes and ware throughput unavailable in this workload");
}
