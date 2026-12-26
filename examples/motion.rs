//! Simulated display schedules. No sleeps, window or display throughput claims.
use settlers2_rs::{
    assets::{FlagSprites, Graphics, InterfaceArt, Map, Workers},
    logistics::{schedule_delivery, Duty, GoldStart, Stock},
    render::{Camera, Interface, Renderer, Resolution},
    sim::{
        replay::{
            save::{Save, Scenario},
            Replay,
        },
        Pacer, TICK,
    },
    world::Node,
};
use std::time::Duration;

fn main() {
    let dir = std::path::PathBuf::from(std::env::var_os("S2_DATA").expect("set S2_DATA"));
    let file = "DATA/MAPS/MISS200.WLD";
    let mut m = Map::load(&dir.join(file)).unwrap();
    let gfx = Graphics::load(&dir, m.set).unwrap();
    let mut run = Replay::with_hq(
        &mut m.world,
        gfx.rules(),
        m.start.unwrap(),
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    schedule_delivery(&mut run).unwrap();
    for _ in 0..512 {
        run.step();
        if run
            .logistics()
            .unwrap()
            .workers()
            .any(|w| matches!(w.duty, Duty::Serve(_)) && w.cargo.is_some() && w.motion.is_some())
        {
            break;
        }
    }
    let at = run
        .logistics()
        .unwrap()
        .workers()
        .find(|w| matches!(w.duty, Duty::Serve(_)) && w.cargo.is_some() && w.motion.is_some())
        .unwrap()
        .node;
    sample(&dir, m.set, &gfx, &run, file, at);
    for variable in [
        "S2_OCCUPATION_SAVE",
        "S2_SERVICE_SAVE",
        "S2_EXPEDITION_SAVE",
    ] {
        let Some(path) = std::env::var_os(variable) else {
            continue;
        };
        let save = Save::read(std::path::Path::new(&path)).unwrap();
        let file = save.map().to_owned();
        let mut map = Map::load(&dir.join(&file)).unwrap();
        let gfx = Graphics::load(&dir, map.set).unwrap();
        let base = Replay::mission(
            &mut map.world,
            gfx.rules(),
            save.mission_base(&dir).unwrap().unwrap(),
            GoldStart::load(&dir, Stock::Normal).unwrap(),
            1234,
        )
        .unwrap();
        let mut run = save.resume(&base).unwrap();
        let at = if variable == "S2_OCCUPATION_SAVE" {
            assert_eq!(run.simulation().ticks(), 8201);
            for _ in 0..240 {
                run.step();
            }
            Node { x: 23, y: 104 }
        } else {
            run.campaign().unwrap().ships()[0].position()
        };
        sample(&dir, map.set, &gfx, &run, &file, at);
    }
}

fn sample(dir: &std::path::Path, set: u8, gfx: &Graphics, run: &Replay<'_>, file: &str, at: Node) {
    let flags = FlagSprites::load(dir, set).unwrap();
    let actors = Workers::load(dir, gfx, &flags).unwrap();
    let size = Resolution::ALL[3];
    let cam = Camera::at_site(run.world(), run.network(), at).with_resolution(size);
    let bytes = Save::capture(run, file, Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let snapshot = || Save::decode(&bytes).unwrap();
    let mut control = snapshot().resume(run).unwrap();
    for _ in 0..128 {
        control.step();
    }
    println!(
        "map={file} seed=1234 start={} target={at:?} final={} receipt={}",
        snapshot().tick(),
        control.simulation().ticks(),
        control.logistics().unwrap().counts().delivered
    );
    let mut first_frame = None;
    for hz in [30, 60, 120] {
        for speed in [1, 2, 4, 8, 16] {
            let mut sim = snapshot().resume(run).unwrap();
            let ui = Interface::with_resolution(InterfaceArt::load(dir, gfx).unwrap(), size);
            let mut scene = Renderer::with_resolution(sim.world(), gfx, size);
            let mut clock = Pacer::default();
            let mut previous = Duration::ZERO;
            let mut changes = 0;
            let mut last = None;
            let mut same_tick = 0;
            let mut tick_hash = 0;
            // Sample one display second from the same loaded step. Catch
            // up to a common checkpoint headlessly after the final frame.
            for i in 0..=hz {
                let now = Duration::from_nanos(i * 1_000_000_000 / hz);
                for _ in 0..clock.advance((now - previous) * speed) {
                    sim.step();
                }
                previous = now;
                assert_eq!(clock.due(), 0);
                scene.motion_substep(clock.substep());
                let pixels = scene.draw_live(cam, 0, &sim, (&flags, &actors), &ui, || None);
                let hash = crc32fast::hash(bytemuck::cast_slice(pixels));
                let tick = sim.simulation().ticks();
                if let Some((t, h)) = last {
                    if tick == t {
                        same_tick += 1;
                        changes += usize::from(h != hash);
                    }
                } else {
                    tick_hash = hash;
                    assert_eq!(*first_frame.get_or_insert(hash), hash);
                    assert!(sim.checkpoint() == run.checkpoint());
                    // Freeze the clock, then force a fresh paint after a pan.
                    let mut moved = cam;
                    moved.pan(sim.world(), 17, -11);
                    scene.draw_live(moved, 0, &sim, (&flags, &actors), &ui, || None);
                    let back = scene.draw_live(cam, 0, &sim, (&flags, &actors), &ui, || None);
                    assert_eq!(crc32fast::hash(bytemuck::cast_slice(back)), hash);
                }
                last = Some((tick, hash));
            }
            assert_eq!(
                sim.simulation().ticks(),
                snapshot().tick() + u64::from(speed) * (1000 / TICK.as_millis() as u64)
            );
            while sim.simulation().ticks() < control.simulation().ticks() {
                sim.step();
            }
            assert!(sim.checkpoint() == control.checkpoint());
            if run.campaign().is_none() && speed == 1 {
                assert!(changes > 0, "stationary render between movement ticks");
            }
            println!("hz={hz} speed={speed} tick_pixels={tick_hash:08x} changed_within_tick={changes}/{same_tick}");
        }
    }
}
