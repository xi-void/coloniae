//! Read a private campaign copy and compare continuous play with repeated
//! checkpoint restores. Never write into a player's save directory.
use settlers2_rs::{
    assets::Map,
    logistics::{
        campaign::{Order, SHIP_CAPACITY},
        GoldStart, Stock,
    },
    sim::replay::{
        save::{Save, Scenario},
        Command, Replay, Stamp,
    },
    world::WorldRules,
};
use std::{collections::BTreeMap, env, path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(env::var_os("S2_DATA").ok_or("set S2_DATA")?);
    let path = PathBuf::from(env::var_os("S2_MARITIME_SAVE").ok_or("set S2_MARITIME_SAVE")?);
    let save = Save::read(&path)?;
    let name = save.map().to_owned();
    let mut map = Map::load(&root.join(&name))?;
    let rules = WorldRules::load(&root)?;
    let spec = save
        .mission_base(&root)?
        .ok_or("expected a campaign or free game")?;
    let mut base = Replay::mission(
        &mut map.world,
        &rules,
        spec,
        GoldStart::load(&root, Stock::Normal)?,
        1234,
    )?;
    base.initialize_reserve();
    let mut run = save.resume(&base)?;
    let mut restored = Save::read(&path)?.resume(&base)?;
    let ticks = env::var("S2_MARITIME_TICKS").map_or(Ok(100_000u64), |s| s.parse())?;
    if ticks == 0 {
        return Err("positive tick count required".into());
    }
    let start = run.simulation().ticks();
    let mut samples = Vec::new();
    let mut activity = BTreeMap::new();
    let mut checks = 0;
    let mut peak = 0;
    let mut last_status = Vec::new();
    for step in 1..=ticks {
        if run.campaign().unwrap().diary().is_some() {
            for twin in [&mut run, &mut restored] {
                let stamp = Stamp {
                    tick: twin.simulation().ticks() + 1,
                    sequence: u32::MAX,
                };
                if !twin.scheduled(stamp) {
                    twin.schedule(stamp, Command::Campaign(Order::Continue))
                        .unwrap();
                }
            }
        }
        let before = Instant::now();
        let outcomes = run.step();
        samples.push(before.elapsed().as_nanos());
        assert_eq!(outcomes, restored.step());
        let c = run.campaign().unwrap();
        last_status.resize(c.ships().len(), None);
        for (i, v) in c.ships().iter().enumerate() {
            let cargo = c.manifest(i).len();
            assert!(cargo <= SHIP_CAPACITY);
            peak = peak.max(cargo);
            if let Some(id) = c.assigned_route(i) {
                let port = c.ship_port(i);
                let state = (port, v.sailing());
                let (legs, loaded) = activity.entry(id).or_insert((0u64, 0u64));
                if v.sailing() && last_status[i] != Some(state) {
                    *legs += 1;
                    *loaded += u64::from(cargo != 0);
                }
                last_status[i] = Some(state);
            }
        }
        if step == 1 || step % 5000 == 0 || step == ticks {
            assert!(
                run.checkpoint() == restored.checkpoint(),
                "divergence at step {step}"
            );
            let bytes = Save::capture(&run, &name, Scenario::Settlement)?.encode()?;
            restored = Save::decode(&bytes)?.resume(&base)?;
            assert!(
                run.checkpoint() == restored.checkpoint(),
                "reload at step {step}"
            );
            checks += 1;
        }
    }
    samples.sort_unstable();
    println!("map={name} start={start} end={} steps={ticks} restores={checks} peak={peak} observed_legs(total,loaded)={activity:?} tick_ns_p50={} tick_ns_p95={}",
        run.simulation().ticks(), samples[samples.len()/2], samples[samples.len()*95/100]);
    Ok(())
}
