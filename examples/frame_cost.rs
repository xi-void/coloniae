//! Fixed input timing and visual comparisons, independent of X11 pacing.
//! Optional S2_DISPATCH_SAVE selects the three Roman II conquest ticks.
//! S2_COMPARE_REDRAWS pairs the live and forced redraw paths on a held tick.
use settlers2_rs::{
    assets::{FlagSprites, Graphics, InterfaceArt, Map, Workers},
    logistics::{campaign::Order, schedule_economy, GoldStart, Stock, ECONOMY_MAP},
    render::{Camera, Interface, Renderer, Resolution},
    sim::replay::{
        save::{Save, Scenario},
        Command, Replay, Stamp,
    },
    world::Node,
};
use std::time::Instant;

// The Linux scheduler counter can lag by a time slice. Read it around
// a batch, never around individual frames. Exclude drawing the first pose.
fn cpu_ns() -> u64 {
    std::fs::read_to_string("/proc/thread-self/schedstat")
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap()
}

fn main() {
    let dir = std::path::PathBuf::from(std::env::var_os("S2_DATA").expect("set S2_DATA"));
    let save = std::env::var_os("S2_DISPATCH_SAVE")
        .map(|path| Save::read(std::path::Path::new(&path)).unwrap());
    let file = save.as_ref().map_or(ECONOMY_MAP, Save::map).to_owned();
    let mut map = Map::load(&dir.join(&file)).unwrap();
    let gfx = Graphics::load(&dir, map.set).unwrap();
    let stock = GoldStart::load(&dir, Stock::Normal).unwrap();
    let (mut base, center, ticks, phases) = if let Some(save) = save {
        assert_eq!(save.tick(), 49396);
        let fresh = Replay::mission(
            &mut map.world,
            gfx.rules(),
            save.mission_base(&dir).unwrap().unwrap(),
            stock,
            1234,
        )
        .unwrap();
        let mut run = save.resume(&fresh).unwrap();
        for (sequence, (x, y)) in [(28, 22), (33, 27), (36, 31)].into_iter().enumerate() {
            run.schedule(
                Stamp {
                    tick: 49397,
                    sequence: sequence as u32,
                },
                Command::Campaign(Order::Sortie(Node { x, y }, 1, true)),
            )
            .unwrap();
        }
        (run, Node { x: 33, y: 27 }, 450, 1)
    } else {
        let start = map.start.unwrap();
        let mut run = Replay::with_hq(&mut map.world, gfx.rules(), start, stock, 1234).unwrap();
        schedule_economy(&mut run).unwrap();
        (run, start, 30_000, 8)
    };
    for _ in 0..ticks {
        base.step();
    }
    let size = Resolution::ALL[3];
    let camera = Camera::at_site(base.world(), base.network(), center).with_resolution(size);
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let workers = Workers::load(&dir, &gfx, &flags).unwrap();
    let ui = Interface::with_resolution(InterfaceArt::load(&dir, &gfx).unwrap(), size);
    if std::env::var_os("S2_COMPARE_REDRAWS").is_some() {
        let mut scene = Renderer::with_resolution(base.world(), &gfx, size);
        let mut full = Renderer::with_resolution(base.world(), &gfx, size);
        let mut previous = Vec::new();
        let mut changes = 0;
        for fraction in 0..16 {
            scene.motion_substep(fraction);
            full.motion_substep(fraction);
            let pixels = scene.draw_live(camera, 0, &base, (&flags, &workers), &ui, || None);
            assert!(pixels == full.draw_play(camera, 0, &base, &flags, &workers, &ui));
            changes += usize::from(fraction > 0 && pixels != previous);
            previous = pixels.to_vec();
            assert_eq!(scene.cues(), full.cues());
        }
        println!(
            "tick={} visible_changes={changes}",
            base.simulation().ticks()
        );
        // Alternate order on the same renderer. No minimap is open.
        // draw_play forces the road comparison and full object traversal.
        const FRAMES: u64 = 128;
        for pair in 0..12 {
            let mut cpu = [0; 2];
            for live in [pair % 2 == 0, pair % 2 != 0] {
                let start = cpu_ns();
                for i in 0..FRAMES {
                    scene.motion_substep((i % 16) as u8);
                    let frame = if live {
                        scene.draw_live(camera, 0, &base, (&flags, &workers), &ui, || None)
                    } else {
                        scene.draw_play(camera, 0, &base, &flags, &workers, &ui)
                    };
                    std::hint::black_box(frame);
                }
                cpu[usize::from(live)] = (cpu_ns() - start) / FRAMES;
            }
            println!("pair={pair} full_cpu_ns={} live_cpu_ns={}", cpu[0], cpu[1]);
        }
        return;
    }
    let snapshot = Save::capture(&base, &file, Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    let mut reference = None;
    for trial in 0..std::env::var("S2_TRIALS").map_or(3, |s| s.parse::<usize>().unwrap()) {
        let mut run = Save::decode(&snapshot).unwrap().resume(&base).unwrap();
        let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
        let mut held = Renderer::with_resolution(run.world(), &gfx, size);
        let first = held
            .draw_live(camera, 0, &run, (&flags, &workers), &ui, || None)
            .to_vec();
        let start = cpu_ns();
        const BATCH: u64 = 128;
        for i in 1..=BATCH {
            held.motion_substep((i % 16) as u8);
            std::hint::black_box(held.draw_live(camera, 0, &run, (&flags, &workers), &ui, || None));
        }
        let held_cpu = (cpu_ns() - start) / BATCH;
        assert!(held.draw_live(camera, 0, &run, (&flags, &workers), &ui, || None) == first);
        drop(held);

        let mut samples = Vec::new();
        let mut digest = crc32fast::Hasher::new();
        let mut captures = Vec::new();
        for i in 0..if phases == 1 { 270 } else { 32 } {
            let start = Instant::now();
            run.step();
            let step = start.elapsed().as_nanos();
            let tick = run.simulation().ticks();
            for phase in 0..phases {
                scene.motion_substep(phase * 2);
                let start = Instant::now();
                let pixels = scene.draw_live(camera, i / 2, &run, (&flags, &workers), &ui, || None);
                let draw = start.elapsed().as_nanos();
                digest.update(bytemuck::cast_slice(pixels));
                for &(n, id, f) in scene.cues() {
                    digest.update(&n.x.to_le_bytes());
                    digest.update(&n.y.to_le_bytes());
                    digest.update(&[id, f]);
                }
                if matches!(tick, 49938 | 49970 | 50003) {
                    captures.push((tick, step, draw));
                }
                if i > 0 {
                    samples.push((phase, draw));
                }
            }
        }
        let bytes = Save::capture(&run, &file, Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        let signature = (digest.finalize(), crc32fast::hash(&bytes));
        assert_eq!(*reference.get_or_insert(signature), signature);
        let median = |substep| {
            let mut times: Vec<_> = samples
                .iter()
                .filter_map(|&(p, d)| ((p != 0) == substep).then_some(d))
                .collect();
            times.sort_unstable();
            times.get(times.len() / 2).copied()
        };
        println!(
            "trial={trial} pixels_cues={:08x} save={:08x} held_cpu_ns={held_cpu} \
             tick_draw_ns={:?} substep_draw_ns={:?} captures_ns={captures:?}",
            signature.0,
            signature.1,
            median(false),
            median(true)
        );
    }
}
