//! Private review frames from the live renderer. Pipe PPM to a viewer or ffmpeg.
use settlers2_rs::{
    assets::{
        FlagSprites, Graphics, InterfaceArt, Language, Map, Mission, VisualProfile, Visuals,
        Workers,
    },
    logistics::{campaign::Order, GoldStart, Stock},
    render::{Camera, Interface, Renderer, Resolution, Zoom},
    sim::replay::{Command, Replay, Stamp},
    world::{Node, WorldRules},
};
use std::{
    env,
    io::{self, Write},
    path::{Path, PathBuf},
    time::Instant,
};

fn main() {
    let mut args = env::args().skip(1);
    let view = args.next().expect("expected a coast or lava view");
    let roman_iv = "MAPS/MISS203.WLD";
    let adventure = "MAPS4/KARTE12.WLD";
    let (path, x, y, dx, dy) = match view.as_str() {
        "roman-i" => ("MAPS/MISS200.WLD", 33, 39, -369, 36),
        "islands" => (roman_iv, 18, 65, 0, 0),
        "harbor" => (roman_iv, 39, 39, 0, 0),
        "inlet" => (roman_iv, 24, 82, 0, 0),
        "rocks" => (roman_iv, 63, 34, 0, 0),
        "wrap" => (roman_iv, 0, 35, 0, 0),
        "basin" => (adventure, 83, 66, 0, 0),
        "slope" => (adventure, 73, 72, 0, 0),
        "vent" => (adventure, 77, 45, 0, 0),
        "island" => ("MAPS3/AKARTE00.WLD", 113, 113, 0, 0),
        "roman-x" => ("MAPS/MISS209.WLD", 82, 69, 0, 0),
        _ => panic!("unknown view"),
    };
    let zoom = Zoom::try_from(args.next().unwrap_or("100".into()).parse::<u16>().unwrap()).unwrap();
    let frames = args.next().map_or(1, |s| s.parse::<usize>().unwrap());
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut map = Map::load(&root.join("DATA").join(path)).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut run = if view == "roman-i" {
        let spec = Mission::load(&root, 1).unwrap();
        Replay::mission(&mut map.world, &rules, spec, stock, 1234).unwrap()
    } else {
        Replay::with_hq(&mut map.world, &rules, map.start.unwrap(), stock, 1234).unwrap()
    };
    for tick in 1..=30 {
        if run.campaign().is_some_and(|c| c.diary().is_some()) {
            run.schedule(
                Stamp { tick, sequence: 0 },
                Command::Campaign(Order::Continue),
            )
            .unwrap();
        }
        run.step();
    }
    let size = Resolution::ALL[3];
    let visuals = Visuals::load(
        if env::var_os("S2_GOLD").is_some() {
            VisualProfile::Gold
        } else {
            VisualProfile::Cozy
        },
        Path::new("visuals/cozy"),
    )
    .unwrap();
    let gfx = Graphics::load(&root, map.set)
        .unwrap()
        .with_visuals(&visuals);
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let ui = Interface::with_resolution(
        InterfaceArt::for_player(&root, &gfx, Language::De, run.campaign()).unwrap(),
        size,
    );
    let world = run.world();
    let mut camera = Camera::at_site(world, run.network(), Node { x, y })
        .with_resolution(size)
        .with_zoom(zoom);
    camera.pan(world, dx, dy);
    let mut scene = Renderer::with_resolution(world, &gfx, size);
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut samples = Vec::new();
    let (w, h) = size.size();
    let mut rgb = Vec::with_capacity(w * h * 3);
    for f in 0..frames {
        if env::var_os("S2_STILL").is_none() {
            scene.ambient_time(std::time::Duration::from_nanos(
                (f as u64 * 1_000_000_000).div_ceil(30),
            ));
        }
        let start = Instant::now();
        let pixels = scene.draw_live(camera, 0, &run, (&flags, &workers), &ui, || None);
        samples.push(start.elapsed().as_micros());
        if env::var_os("S2_BENCH").is_none() {
            writeln!(out, "P6\n{w} {h}\n255").unwrap();
            rgb.clear();
            for p in pixels {
                rgb.extend_from_slice(&p.to_be_bytes()[1..]);
            }
            out.write_all(&rgb).unwrap();
        }
        std::hint::black_box((f, pixels));
    }
    out.flush().unwrap();
    eprintln!("{view} cold {} us", samples[0]);
    if frames > 1 {
        let s = &mut samples[1..];
        s.sort();
        eprintln!(
            "{} frames, median {} us, p95 {} us",
            s.len(),
            s[s.len() / 2],
            s[s.len() * 95 / 100]
        );
    }
}
