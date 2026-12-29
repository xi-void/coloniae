//! Opt-in desktop workload. This module is included only by the library
//! tests so it can reuse the private mill grid without adding game modes.
use super::*;
use crate::{
    assets::{FlagSprites, Graphics, InterfaceArt, Map, Mission, Workers},
    logistics::campaign::{FreeConfig, Order},
    render::{Camera, Interface, Renderer, Resolution, Zoom},
    sim::{Pacer, TICK},
};
use coloniae_gl_present::Pixels;
use minifb::{Key, MouseMode, Window, WindowOptions};
use std::path::Path;
#[path = "pump.rs"]
mod pump;
#[path = "render_profile.rs"]
mod render_profile;
#[path = "viewport.rs"]
mod viewport;
use viewport::Scaling;
#[path = "output.rs"]
mod output;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "wm.rs"]
mod wm;

fn scene_size() -> Resolution {
    match std::env::var("S2_BENCH_SIZE").as_deref() {
        Ok("800x600") => Resolution::ALL[1],
        Ok("1920x1080") => Resolution::full_hd_fixture(),
        Ok("854x480") | Err(_) => Resolution::ALL[3],
        Ok(other) => panic!("unsupported benchmark size {other}"),
    }
}
fn proc_value(file: &str, key: &str) -> u64 {
    std::fs::read_to_string(file)
        .unwrap()
        .lines()
        .find(|line| line.starts_with(key))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap()
}
// schedstat can lag by a time slice. Use the thread clock for short
// intervals and keep the original aggregate counter for comparability.
fn thread_ns() -> u64 {
    use rustix::time::{clock_gettime, ClockId};
    let t = clock_gettime(ClockId::ThreadCPUTime);
    t.tv_sec as u64 * 1_000_000_000 + t.tv_nsec as u64
}
fn cpu_ms() -> f64 {
    std::fs::read_to_string("/proc/thread-self/schedstat")
        .unwrap()
        .split_whitespace()
        .next()
        .unwrap()
        .parse::<f64>()
        .unwrap()
        / 1e6
}
fn quantile(v: &[u128], p: usize) -> f64 {
    if v.is_empty() {
        return 0.;
    }
    v[(v.len() * p).div_ceil(100) - 1] as f64 / 1e6
}
fn bench(root: &Path, case: &str, run: &Replay, set: u8, at: Node, window: &mut Window) {
    let size = scene_size();
    let mut output = output::Output::new(window);
    output.set_fullscreen(true);
    let profile = std::env::var("S2_BENCH_VISUAL")
        .unwrap_or_else(|_| "gold".into())
        .parse()
        .unwrap();
    let start = std::time::Instant::now();
    let visuals = crate::assets::Visuals::load(profile, Path::new("visuals/cozy")).unwrap();
    eprintln!("VISUAL {profile:?} {:?}", start.elapsed());
    let gfx = Graphics::load(root, set).unwrap().with_visuals(&visuals);
    let flags = FlagSprites::load(root, set).unwrap();
    let workers = Workers::load(root, &gfx, &flags).unwrap();

    let count: usize = std::env::var("S2_FRAMES")
        .ok()
        .and_then(|s| s.parse().ok())
        .expect("S2_FRAMES must be a positive frame count");
    assert!(count > 0);
    let mut presenter = viewport::Presenter::default();
    output.drain(window);
    let checkpoint = run.checkpoint();
    eprintln!(
        "SETUP {case} tick={} workers={} rivals={:?}",
        run.simulation().ticks(),
        run.logistics().unwrap().workers().count(),
        run.campaign()
            .into_iter()
            .flat_map(|c| c.opponents())
            .map(|l| l.workers().count())
            .collect::<Vec<_>>()
    );
    let zooms = std::env::var("S2_ZOOMS")
        .unwrap_or_else(|_| if case == "jump" { "25" } else { "100" }.to_owned());
    let gpu_timing = std::env::var_os("S2_GPU_TIME").is_some();
    let cache_start = Renderer::with_resolution(run.world(), &gfx, size).counters()[4];
    let rates = std::env::var("S2_RATES").unwrap_or_default();
    let trace = std::env::var_os("S2_TRACE_FRAMES").is_some();
    let trace_cpu = std::env::var_os("S2_TRACE_CPU").is_some();
    let conditions = zooms.split(',').flat_map(|z| {
        let zoom = Zoom::try_from(z.parse::<u16>().unwrap()).unwrap();
        [0, 1, 2, 4, 8, 16].map(|rate| (zoom, rate))
    });
    for (zoom, rate) in conditions {
        if !rates.is_empty() && !rates.split(',').any(|r| r.parse() == Ok(rate)) {
            continue;
        }
        // Start every rate at exactly the same tick, including queued orders.
        let mut run = Save::capture(run, "scene.wld", Scenario::Settlement)
            .unwrap()
            .resume(run)
            .unwrap();
        assert_eq!(checkpoint, run.checkpoint());
        eprintln!("ZOOM {}", u16::from(zoom));
        let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
        let mut camera = Camera::at_site(run.world(), run.network(), at)
            .with_resolution(size)
            .with_zoom(zoom);
        let mut ui = Interface::with_resolution(InterfaceArt::load(root, &gfx).unwrap(), size);
        ui.set_ui_scale(crate::render::UiScale::Auto);
        match case {
            "windows" => {
                ui.toggle_priorities();
                ui.toggle_main();
            }
            "labels" => {
                for key in [Key::C, Key::S] {
                    ui.map_key(key, false, &run, &mut camera);
                }
            }
            "aid" => ui.toggle_aid(),
            "ship-pan" | "load-pan" | "course-pan" => ui.benchmark_vessel(&run, &mut camera, case),
            "trade-pan" => ui.open_trade(&run, None, None),
            "minimap-pan" => {
                ui.map_key(Key::L, false, &run, &mut camera);
            }
            _ => {}
        }
        ui.set_paused(rate == 0);
        ui.set_rate(rate.max(1));
        let mut frames = Vec::with_capacity(count);
        let mut ticks = Vec::with_capacity(count * 2);
        let mut draw = Vec::with_capacity(count);
        let mut scale = Vec::with_capacity(count);
        let mut present = Vec::with_capacity(count);
        let mut samples = Vec::new();
        if trace {
            samples.reserve(count);
        }
        let mut cpu_frames = Vec::with_capacity(if trace_cpu { count } else { 0 });
        let mut cpu_ticks = Vec::with_capacity(if trace_cpu { count * 3 } else { 0 });
        let sample = || if trace_cpu { thread_ns() } else { 0 };
        let mut pacer = Pacer::default();
        let mut debt = 0;
        let mut last = Instant::now();
        let mut start = last;
        let mut previous = last;
        let mut cpu = 0.;
        let sequence: &[usize] = match case {
            "sweep" => &[2, 1, 0, 1, 2, 3],
            "jump" => &[5, 0],
            _ => &[],
        };
        let mut transitions = Vec::with_capacity(count);
        let mut due_frames = 0;
        let mut events = 0;
        for i in 0..(count + 12) {
            assert!(window.is_open());
            if i == 12 {
                if gpu_timing {
                    output
                        .gpu
                        .as_mut()
                        .expect("requested GPU timing")
                        .time_frames(count);
                }
                cpu = cpu_ms();
                start = Instant::now();
                last = start;
                previous = start;
            }
            output.begin(window);
            let now = Instant::now();
            let cpu_start = sample();
            let elapsed = now - last;
            last = now;
            if i >= 12 {
                pacer.accrue(elapsed * rate);
                pump::pump_until(&mut pacer, || {
                    let before = sample();
                    let tick = Instant::now();
                    events += run.step().len();
                    ticks.push(tick.elapsed().as_nanos());
                    if trace_cpu {
                        cpu_ticks.push((run.simulation().ticks(), sample() - before));
                    }
                    false
                });
                debt = debt.max(pacer.due());
                due_frames += usize::from(pacer.due() > 0);
            }
            if matches!(
                case,
                "pan"
                    | "campaign-pan"
                    | "minimap-pan"
                    | "trade-pan"
                    | "ship-pan"
                    | "load-pan"
                    | "course-pan"
            ) {
                camera.pan_screen(run.world(), 7, 0);
            }
            let transition = (!sequence.is_empty() && i >= 12 || case == "zoom" && i % 6 == 0)
                .then(|| {
                    let started = Instant::now();
                    let next = if !sequence.is_empty() {
                        Zoom::ALL[sequence[(i - 12) % sequence.len()]]
                    } else if i % 12 == 0 {
                        zoom.step(zoom != Zoom::ALL[Zoom::ALL.len() - 1])
                    } else {
                        zoom
                    };
                    camera.zoom_at(run.world(), next, size.center());
                    started
                });
            let view = viewport::Viewport::new(size, window.get_size(), Scaling::Sharp);
            if i == 10 {
                eprintln!("client {:?} center {:?}", view.window, view.center());
            }
            let mouse = window
                .get_mouse_pos(MouseMode::Discard)
                .and_then(|(x, y)| view.logical((x as i32, y as i32)));
            ui.input(&run, &mut camera, &flags, mouse, false, false);
            scene.ambient_time(now - start);
            scene.motion_substep(pacer.substep());
            let cpu_draw = sample();
            let a = Instant::now();
            let frame = scene.draw_live_indexed(
                camera,
                (now - start).as_millis() as usize / 150,
                &run,
                (&flags, &workers),
                &ui,
                || None,
            );
            let b = Instant::now();
            let cpu_submit = sample();
            let c = if output.present_gl(window, view, frame.presentation()) {
                b
            } else {
                let pixels = presenter.scale(view, frame.into_rgb());
                let scaled = Instant::now();
                output.submit(window, pixels, view.window).unwrap();
                scaled
            };
            let end = Instant::now();
            if i >= 12 {
                if let Some(t) = transition {
                    transitions.push((end - t).as_nanos());
                }
                if trace_cpu {
                    cpu_frames.push((
                        cpu_draw - cpu_start,
                        cpu_submit - cpu_draw,
                        sample() - cpu_submit,
                    ));
                }
                if trace {
                    samples.push((
                        run.simulation().ticks(),
                        pacer.due(),
                        (now - previous).as_nanos(),
                        (a - now).as_nanos(),
                    ));
                }
                frames.push((end - previous).as_nanos());
                previous = end;
                draw.push((b - a).as_nanos());
                scale.push((c - b).as_nanos());
                present.push((end - c).as_nanos());
            }
        }
        let secs = start.elapsed().as_secs_f64();
        let util = (cpu_ms() - cpu) / secs / 10.;
        let gpu = if gpu_timing {
            let (ns, upload) = output.gpu.as_mut().unwrap().finish_timings();
            eprintln!(
                "STAGES {case} {} {rate} {} {} {} {} {}",
                u16::from(zoom),
                upload.iter().sum::<u64>(),
                ns.iter().sum::<u64>(),
                proc_value("/proc/self/status", "VmHWM:"),
                transitions.first().copied().unwrap_or_default(),
                transitions.iter().skip(sequence.len()).sum::<u128>()
            );
            assert_eq!(ns.len(), count);
            ns
        } else {
            Vec::new()
        };
        let [tiles, sprites, buffers, view_bytes, assets] = scene.counters();
        let mean = |ns: u64| ns as f64 / count as f64 / 1e6;
        let sim = mean(cpu_ticks.iter().map(|t| t.1).sum());
        let paint = mean(cpu_frames.iter().map(|t| t.1).sum());
        let gpu_ms = mean(gpu.iter().sum());
        let swap = mean(present.iter().sum::<u128>() as u64);
        if !sequence.is_empty() {
            eprintln!("SWITCH {case} {rate} {transitions:?}");
        }
        transitions.sort_unstable();
        if trace_cpu && trace {
            eprintln!("CPU case rate frame sim_ui_ns draw_ns submit_ns");
            for (i, (work, paint, show)) in cpu_frames.into_iter().enumerate() {
                eprintln!("CPU {case} {rate} {i} {work} {paint} {show}");
            }
            eprintln!("TICK case rate tick wall_ns cpu_ns");
            for ((tick, used), wall) in cpu_ticks.into_iter().zip(&ticks) {
                eprintln!("TICK {case} {rate} {tick} {wall} {used}");
            }
        }
        // Keep trace I/O outside the measured interval and retain frame order.
        if trace {
            eprintln!("TRACE case rate frame tick debt total_ns wait_poll_ns sim_ui_ns draw_ns scale_ns submit_ns");
            for (i, (tick, due, wait, work)) in samples.into_iter().enumerate() {
                eprintln!(
                    "TRACE {case} {rate} {i} {tick} {due} {} {wait} {work} {} {} {}",
                    frames[i], draw[i], scale[i], present[i]
                );
            }
        }
        for v in [&mut frames, &mut draw, &mut ticks, &mut scale, &mut present] {
            v.sort_unstable();
        }
        let slow = &frames[count - count.div_ceil(100)..];
        let low = 1e9 * slow.len() as f64 / slow.iter().sum::<u128>() as f64;
        let fps = count as f64 / secs;
        let rss = proc_value("/proc/self/status", "VmRSS:");
        if trace_cpu && gpu_timing {
            let low01 = &frames[count - count.div_ceil(1000)..];
            let low01 = 1e9 * low01.len() as f64 / low01.iter().sum::<u128>() as f64;
            let over = |limit| frames.iter().filter(|&&t| t > limit).count();
            let (w, h) = size.size();
            eprintln!("MEASURE {w}x{h},{case},{},{rate},{count},{fps:.2},{low:.2},{low01:.2},{:.3},{:.3},{:.3},{:.3},{},{},{},{sim:.4},{paint:.4},{gpu_ms:.4},{swap:.4},{tiles},{sprites},{buffers},{view_bytes},{},{rss},{due_frames},{debt},{},{},{:.3},{:.3}",
            u16::from(zoom),quantile(&frames,50),quantile(&frames,95),quantile(&frames,99),quantile(&frames,100),
            over(16_670_000),over(25_000_000),over(33_330_000),assets-cache_start,pacer.due(),transitions.len(),
            quantile(&transitions,50),quantile(&transitions,95));
        }
        eprintln!(
            "FRAME {case} {rate} {fps:.2} {low:.2} {:.3} {:.3} {:.3} {:.3} {} \
             {:.4} {:.4} {:.4} {:.4} {debt} {} {util:.1} {rss} {:.3} {:.3} {:.3} {events}",
            quantile(&frames, 50),
            quantile(&frames, 95),
            quantile(&frames, 99),
            quantile(&frames, 100),
            ticks.len(),
            quantile(&ticks, 50),
            quantile(&ticks, 95),
            quantile(&ticks, 99),
            quantile(&ticks, 100),
            pacer.due(),
            quantile(&draw, 50),
            quantile(&scale, 50),
            quantile(&present, 50)
        );
    }
}
#[test]
#[ignore = "interactive X11 benchmark with installed graphics"]
fn frame_matrix() {
    if std::env::var_os("S2_FRAMES").is_none() {
        return;
    }
    let path = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let root = &path;
    let mut window = Window::new(
        "Settlement frame benchmark",
        scene_size().size().0,
        scene_size().size().1,
        WindowOptions {
            resize: true,
            scale_mode: minifb::ScaleMode::UpperLeft,
            ..Default::default()
        },
    )
    .unwrap();
    window.set_cursor_visibility(false);
    let mut wm = wm::Manager::new(&window).unwrap();
    wm.resize(scene_size().size()).unwrap();
    wm.toggle().unwrap();
    eprintln!("logical {:?}", scene_size().size());
    let stock = GoldStart::load(root, Stock::Normal).unwrap();
    let rules = WorldRules::load(root).unwrap();
    eprintln!("FRAME case rate fps low1 p50_ms p95_ms p99_ms worst_ms ticks tick50_ms tick95_ms tick99_ms tickmax_ms peak_debt end_debt cpu_pct rss_kib draw50_ms scale50_ms submit50_ms commands");
    let only = std::env::var("S2_CASES").unwrap_or_default();
    let wanted = |name: &str| only.is_empty() || only.split(',').any(|s| s == name);
    if wanted("fresh") {
        let spec = Mission::load(root, 1).unwrap();
        let mut m = Map::load(&root.join(spec.path())).unwrap();
        let mut run = Replay::mission(&mut m.world, &rules, spec, stock.clone(), 1234).unwrap();
        for _ in 0..30 {
            if run.campaign().unwrap().diary().is_some() {
                run.schedule(
                    Stamp {
                        tick: run.simulation().ticks() + 1,
                        sequence: 0,
                    },
                    Command::Campaign(Order::Continue),
                )
                .unwrap();
            }
            run.step();
        }
        bench(
            root,
            "fresh",
            &run,
            m.set,
            run.logistics().unwrap().depot().position,
            &mut window,
        );
    }
    if [
        "medium", "windows", "labels", "aid", "pan", "build", "zoom", "sweep", "jump",
    ]
    .into_iter()
    .any(wanted)
    {
        let mut m = Map::load(&root.join(ECONOMY_MAP)).unwrap();
        let at = m.start.unwrap();
        let mut run = Replay::with_hq(&mut m.world, &rules, at, stock.clone(), 1234).unwrap();
        schedule_economy(&mut run).unwrap();
        if wanted("build") {
            bench(root, "build", &run, m.set, at, &mut window);
        }
        for _ in 0..30000 {
            run.step();
        }
        for case in [
            "medium", "pan", "windows", "aid", "labels", "zoom", "sweep", "jump",
        ] {
            if wanted(case) {
                bench(root, case, &run, m.set, at, &mut window);
            }
        }
    }
    if wanted("frontier") {
        let spec = Mission::load(root, 5).unwrap();
        let mut m = Map::load(&root.join(spec.path())).unwrap();
        let run = crate::logistics::campaign::Campaign::display_frontier(
            &mut m.world,
            &rules,
            spec,
            stock.clone(),
        );
        let at = run.logistics().unwrap().depot().position;
        bench(root, "frontier", &run, m.set, at, &mut window);
    }
    for (case, variable) in [
        ("combat", "S2_DISPATCH_SAVE"),
        ("siege", "S2_SIEGE_SAVE"),
        ("maritime", "S2_WATER_SAVE"),
        ("campaign-pan", "S2_PAN_SAVE"),
        ("minimap-pan", "S2_PAN_SAVE"),
        ("ship-pan", "S2_PAN_SAVE"),
        ("load-pan", "S2_DOCK_SAVE"),
        ("course-pan", "S2_DOCK_SAVE"),
        ("trade-pan", "S2_PAN_SAVE"),
    ] {
        if !wanted(case) {
            continue;
        }
        let Some(file) = std::env::var_os(variable) else {
            eprintln!("SKIP {case} requires {variable}");
            continue;
        };
        let save = Save::read(Path::new(&file)).unwrap();
        let mut m = Map::load(&root.join(save.map())).unwrap();
        let base = Replay::mission(
            &mut m.world,
            &rules,
            save.mission_base(root).unwrap().unwrap(),
            stock.clone(),
            1234,
        )
        .unwrap();
        let mut run = save.resume(&base).unwrap();
        if case == "maritime" {
            let at = run.campaign().unwrap().ships()[0].position();
            bench(root, case, &run, m.set, at, &mut window);
            continue;
        }
        if case == "siege" {
            // Warm up outside the measured interval. Start all rates at
            // the first visible frame of the same airborne stone.
            let mut shot = None;
            for _ in 0..1000 {
                let now = run.simulation().ticks();
                let c = run.campaign().unwrap();
                shot = c.projectiles(now).next();
                if shot.is_some() {
                    break;
                }
                if c.diary().is_some() {
                    run.schedule(
                        Stamp {
                            tick: now + 1,
                            sequence: 0,
                        },
                        Command::Campaign(Order::Continue),
                    )
                    .unwrap();
                }
                run.step();
            }
            let (from, to, _, _) = shot.expect("no siege flight in fixture");
            let at = Node {
                x: (from.x + to.x) / 2,
                y: (from.y + to.y) / 2,
            };
            bench(root, case, &run, m.set, at, &mut window);
            continue;
        }
        if matches!(
            case,
            "campaign-pan" | "minimap-pan" | "trade-pan" | "ship-pan" | "load-pan" | "course-pan"
        ) {
            let at = run.logistics().unwrap().depot().position;
            bench(root, case, &run, m.set, at, &mut window);
            continue;
        }
        for (sequence, (x, y)) in [(28, 22), (33, 27), (36, 31)].into_iter().enumerate() {
            run.schedule(
                Stamp {
                    tick: run.simulation().ticks() + 1,
                    sequence: sequence as u32,
                },
                Command::Campaign(Order::Sortie(Node { x, y }, 1, true)),
            )
            .unwrap();
        }
        // Wait for contact at all three barracks, including the last defender.
        for _ in 0..450 {
            run.step();
        }
        let battles = run.campaign().unwrap().armies();
        assert_eq!(battles.len(), 3);
        assert!(battles.iter().all(|b| b.exchange().1 > 0));
        bench(
            root,
            "combat",
            &run,
            m.set,
            Node { x: 33, y: 27 },
            &mut window,
        );
    }
    if wanted("ai") {
        let mut cfg = FreeConfig::default();
        cfg.reset_roster(4);
        cfg.cycle(0);
        cfg.alliances = 1;
        cfg.explore = false;
        cfg.stock = Stock::High;
        cfg.shuffle = Some(42);
        let file = "DATA/MAPS4/KARTE01.WLD";
        let mut m = Map::load(&root.join(file)).unwrap();
        let mut run = Replay::mission(
            &mut m.world,
            &rules,
            cfg.mission(root, file).unwrap(),
            stock,
            1234,
        )
        .unwrap();
        for _ in 0..15000 {
            run.step();
        }
        let at = run
            .campaign()
            .unwrap()
            .opponents()
            .next()
            .unwrap()
            .depot
            .position;
        bench(root, "ai", &run, m.set, at, &mut window);
    }
    if wanted("large") {
        with_grid(24, 100, |mut run, point| {
            for _ in 0..40000 {
                run.step();
            }
            assert!(run.logistics().unwrap().workers().count() > 1000);
            bench(root, "large", &run, 0, point(2, 2), &mut window);
        });
    }
}

/// Only this explicit test reads back the server window. Keep it visible.
#[test]
#[ignore = "requires an unobscured X11 window and OpenGL"]
fn gl_pixels() {
    use x11rb::protocol::xproto::{ConnectionExt as _, ImageFormat};
    if std::env::var_os("S2_GL_VERIFY").is_none() {
        return;
    }
    let mut window = Window::new(
        "M013 RGB comparison",
        533,
        333,
        WindowOptions {
            resize: true,
            scale_mode: minifb::ScaleMode::UpperLeft,
            ..Default::default()
        },
    )
    .unwrap();
    let mut wm = wm::Manager::new(&window).unwrap();
    let mut output = output::Output::new(&mut window);
    let mut cpu = viewport::Presenter::default();
    window.set_position(64, 64);
    let (conn, _) = x11rb::connect(None).unwrap();
    let xid = window.get_window_handle() as usize as u32;
    for size in [Some((533, 333)), Some((971, 797)), None] {
        if let Some(size) = size {
            wm.resize(size).unwrap();
        } else {
            wm.toggle().unwrap();
            output.set_fullscreen(wm.fullscreen);
        }
        for _ in 0..12 {
            output.begin(&mut window);
        }
        let (w, h) = window.get_size();
        if let Some(size) = size {
            assert_eq!(size, (w, h));
        }
        eprintln!("Testing {w} × {h}");
        for mode in Resolution::ALL
            .into_iter()
            .chain([Resolution::full_hd_fixture()])
        {
            let (sw, sh) = mode.size();
            let src: Vec<_> = (0..(sw * sh) as u32)
                .map(|p| {
                    if p < sw as u32 * 4 {
                        (p & 255) * 0x010101
                    } else {
                        0x303030 + (p.wrapping_mul(0x397b17) & 0x3f3f3f)
                    }
                })
                .collect();
            let ids: Vec<_> = (0..sw * sh).map(|i| i as u8).collect();
            let ink: Vec<u32> = src
                .iter()
                .zip(&ids)
                .map(|(&c, &id)| crate::assets::visual::scale(0xff000000 | c, u32::from(id)))
                .collect();
            let palette = std::array::from_fn(|i| (i as u32 * 0x397b17) & 0xffffff);
            let mut rotated = palette;
            rotated[240..248].rotate_left(1);
            rotated[248..252].rotate_left(1);
            for scaling in [Scaling::Sharp, Scaling::Integer, Scaling::Stretch] {
                let view = viewport::Viewport::new(mode, (w, h), scaling);
                for frame in [
                    Pixels::Rgb(&src),
                    Pixels::Indexed(&ids, &palette),
                    Pixels::Indexed(&ids, &rotated),
                    Pixels::Layered(&ids, &rotated, &ink),
                ] {
                    let rgb: Vec<u32>;
                    let reference = match frame {
                        Pixels::Rgb(pixels) => pixels,
                        Pixels::Composed(..) => unreachable!(),
                        Pixels::Layered(base, colors, ink) => {
                            rgb = base
                                .iter()
                                .zip(ink)
                                .map(|(&id, &i)| {
                                    crate::assets::visual::over(i, colors[id as usize]) & 0xffffff
                                })
                                .collect();
                            &rgb
                        }
                        Pixels::Indexed(indices, colors) => {
                            rgb = indices.iter().map(|&i| colors[usize::from(i)]).collect();
                            &rgb
                        }
                    };
                    let expected = cpu.scale(view, reference).pixels;
                    // A resize can take effect on the first swap.
                    for _ in 0..2 {
                        output.begin(&mut window);
                        assert!(output.present_gl(&mut window, view, frame));
                    }
                    std::thread::sleep(std::time::Duration::from_millis(50));
                    let bytes = conn
                        .get_image(
                            ImageFormat::Z_PIXMAP,
                            xid,
                            0,
                            0,
                            w as u16,
                            h as u16,
                            u32::MAX,
                        )
                        .unwrap()
                        .reply()
                        .unwrap()
                        .data;
                    assert_eq!(bytes.len(), expected.len() * 4);
                    let different = bytes
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .zip(expected)
                        .filter(|(px, want)| u32::from_le_bytes(**px) & 0xffffff != **want)
                        .count();
                    assert_eq!(different, 0, "{view:?} {scaling:?}");
                }
            }
        }
    }
}

#[test]
#[ignore = "requires German Gold and the private Roman IV service replay"]
fn service_ticks() {
    let Some(path) = std::env::var_os("S2_SERVICE_SAVE") else {
        return;
    };
    let dir = std::path::PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let save = Save::read(Path::new(&path)).unwrap();
    assert_eq!(save.map(), "DATA/MAPS/MISS203.WLD");
    assert_eq!(save.tick(), 36_363);
    let file = save.map().to_owned();
    let scenario = save.scenario();
    let mut map = Map::load(&dir.join(&file)).unwrap();
    let rules = WorldRules::load(&dir).unwrap();
    let base = Replay::mission(
        &mut map.world,
        &rules,
        save.mission_base(&dir).unwrap().unwrap(),
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut run = save.resume(&base).unwrap();
    let mut production = Vec::new();
    let mut other = Vec::new();
    for _ in 0..800 {
        let start = thread_ns();
        run.step();
        let elapsed = thread_ns() - start;
        let tick = run.simulation().ticks();
        if tick % 48 == 45 {
            production.push(elapsed);
        } else {
            other.push(elapsed);
        }
        // The first sample still predates P1's replacement quarry.
        // Subsequent full save CRCs include the new order and its road.
        if tick == 36_481 {
            let rival = run.campaign().unwrap().opponents().next().unwrap();
            let site = rival.building_at(Node { x: 99, y: 29 }).unwrap();
            assert_eq!(site.kind, BuildingKind::Quarry);
            assert!(rival
                .buildings()
                .any(|b| b.kind == BuildingKind::Quarry && b.exhausted));
        }
        let expected = match tick {
            36_477 => 0xd727_599a,
            36_621 => 0xe8af_7826,
            37_163 => 0xeb25_1c40,
            _ => continue,
        };
        let bytes = Save::capture(&run, &file, scenario)
            .unwrap()
            .encode()
            .unwrap();
        if tick == 37_163 {
            let rival = run.campaign().unwrap().opponents().next().unwrap();
            assert!(rival
                .expeditions()
                .any(|w| w.job == crate::logistics::Job::Geologist));
        }
        assert_eq!(crc32fast::hash(&bytes), expected, "tick {tick}");
        let restored = Save::decode(&bytes).unwrap().resume(&base).unwrap();
        assert!(run.checkpoint() == restored.checkpoint());
    }
    eprintln!(
        "PRODUCTION {production:?} other_ns={}",
        other.iter().sum::<u64>()
    );
}
