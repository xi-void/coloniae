//! Fixed-tick renderer costs. Density copies are render inputs only. They
//! never step, enter the save path or replace the real mill benchmark.
use super::*;
use crate::render::probe;

#[test]
#[ignore = "installed graphics, release renderer profiling"]
fn rendering_profile() {
    if std::env::var_os("S2_RENDER_PROFILE").is_none() {
        return;
    }
    let root = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    with_grid(24, 100, |mut run, point| {
        for _ in 0..40000 {
            run.step();
        }
        let at = point(2, 2);
        let source = run.logistics().unwrap();
        assert_eq!(source.workers().count(), 1049);
        let before = run.checkpoint();
        measure(&root, &run, 0, at, "grid");
        for count in [1000, 2500, 5000, 10000] {
            let mut l = source.clone();
            l.workers.clear();
            for (i, w) in source
                .workers()
                .collect::<Vec<_>>()
                .into_iter()
                .cycle()
                .take(count)
                .enumerate()
            {
                let mut copy = w.clone();
                copy.id = WorkerId(i as u64 + 1);
                // Offset successive copies so extra figures don't land on
                // the same pixels. Keep the same mix of poses and jobs.
                let band = (i / 1049) as i32;
                copy.node = run.world().wrap(Node {
                    x: w.node.x + band * 7,
                    y: w.node.y + band * 4,
                });
                l.workers.insert(copy.id, copy);
            }
            let view = Replay::prepared(Network::from_queries(run.network().queries()), l, 1234);
            measure(&root, &view, 0, at, "density");
        }
        assert!(run.checkpoint() == before);
    });
    let spec = Mission::load(&root, 5).unwrap();
    let mut m = Map::load(&root.join(spec.path())).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let run = crate::logistics::campaign::Campaign::display_frontier(
        &mut m.world,
        &rules,
        spec,
        GoldStart::load(&root, Stock::Normal).unwrap(),
    );
    measure(
        &root,
        &run,
        m.set,
        run.logistics().unwrap().depot().position,
        "frontier",
    );
}

fn measure(root: &Path, run: &Replay, set: u8, at: Node, case: &str) {
    let size = Resolution::full_hd_fixture();
    let gfx = Graphics::load(root, set).unwrap();
    let flags = FlagSprites::load(root, set).unwrap();
    let actors = Workers::load(root, &gfx, &flags).unwrap();
    let mut ui = Interface::with_resolution(InterfaceArt::load(root, &gfx).unwrap(), size);
    ui.set_ui_scale(crate::render::UiScale::Auto);
    let count = run.logistics().unwrap().workers().count();
    let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
    let mut camera = Camera::at_site(run.world(), run.network(), at).with_resolution(size);
    for zoom in Zoom::ALL {
        if case == "density" && !matches!(u16::from(zoom), 25 | 50 | 100) {
            continue;
        }
        camera = camera.with_zoom(zoom);
        for mode in ["cold", "repeat", "pan", "paused", "return"] {
            if case == "density" && !matches!(mode, "cold" | "repeat" | "paused") {
                continue;
            }
            if mode == "return" {
                let other = camera.with_zoom(zoom.step(zoom != Zoom::ALL[5]));
                scene.draw_live_indexed(other, 0, run, (&flags, &actors), &ui, || None);
            }
            let samples = if matches!(mode, "cold" | "return") {
                1
            } else {
                8
            };
            let mut cpu = 0;
            let mut elapsed = 0;
            // Deduplicate seam copies on the first frame only. Keep the
            // identity sets out of steady redraw and transition timings.
            probe::begin(mode == "cold");
            for _ in 0..samples {
                if mode == "pan" {
                    camera.pan_screen(run.world(), 7, 0);
                }
                let t = thread_ns();
                let start = Instant::now();
                if mode == "repeat" {
                    // Same authoritative tick, repeat the ordinary tick pass.
                    scene.invalidate_language();
                }
                std::hint::black_box(scene.draw_live_indexed(
                    camera,
                    3,
                    run,
                    (&flags, &actors),
                    &ui,
                    || None,
                ));
                elapsed += start.elapsed().as_nanos();
                cpu += thread_ns() - t;
            }
            let details = probe::finish();
            eprintln!("PROFILE_RENDER {case} {count} {} {mode} {samples} {cpu} {elapsed} {:?} {} {details}",u16::from(zoom),scene.counters(),proc_value("/proc/self/status","VmHWM:"));
        }
    }
}
