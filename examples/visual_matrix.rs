//! Private, fixed-input captures. Keep the output outside the checkout.
use settlers2_rs::{
    assets::{
        FlagSprites, Graphics, InterfaceArt, Language, Map, Mission, VisualProfile, Visuals,
        Workers,
    },
    logistics::{campaign::Order, schedule_economy, GoldStart, Stock, ECONOMY_MAP},
    render::{Camera, Coverage, Interface, Renderer, Resolution, Zoom},
    sim::replay::{Command, Replay, Stamp},
    world::{Layer, Node, World, WorldRules},
};
use std::{
    env,
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

fn capture(out: &Path, name: &str, pixels: &[u32]) {
    let mut f = BufWriter::new(File::create_new(out.join(format!("{name}.ppm"))).unwrap());
    f.write_all(b"P6\n854 480\n255\n").unwrap();
    for p in pixels {
        f.write_all(&p.to_be_bytes()[1..]).unwrap();
    }
    f.flush().unwrap();
}

fn groves(w: &World) -> [(&'static str, Node); 4] {
    let nodes = || (0..w.height()).flat_map(|y| (0..w.width()).map(move |x| Node { x, y }));
    let patch = |n: Node| {
        (-4..=4).flat_map(move |dy| {
            (-4..=4).map(move |dx| {
                w.wrap(Node {
                    x: n.x + dx,
                    y: n.y + dy,
                })
            })
        })
    };
    let oak = |n: Node| w.object(n) & 0xfff8 == 0xc4b0;
    let count = |n| patch(n).filter(|&p| oak(p)).count();
    let trees = || nodes().filter(|&n| oak(n));
    let coast = nodes()
        .max_by_key(|&n| {
            let water = patch(n)
                .filter(|&p| w.get(Layer::Lower, p) & 63 == 5)
                .count();
            let grass = patch(n)
                .filter(|&p| matches!(w.get(Layer::Lower, p) & 63, 0 | 8..=10 | 14 | 15))
                .count();
            water * grass
        })
        .unwrap();
    let forest = trees().max_by_key(|&n| count(n)).unwrap();
    let edge = trees()
        .max_by_key(|&n| {
            let side = |left| patch(n).filter(|&p| (p.x < n.x) == left && oak(p)).count();
            side(true).saturating_sub(side(false))
        })
        .unwrap();
    let tree = trees()
        .min_by_key(|&n| patch(n).filter(|&p| w.object(p) != 0).count())
        .unwrap();
    [
        ("forest", forest),
        ("edge", edge),
        ("tree", tree),
        ("coast", coast),
    ]
}

fn profiles() -> [(VisualProfile, &'static str, Coverage); 4] {
    [
        (VisualProfile::Gold, "gold", Coverage::Off),
        (VisualProfile::Cozy, "cozy", Coverage::Off),
        (VisualProfile::Cozy, "coverage", Coverage::All),
        (VisualProfile::Cozy, "terrain", Coverage::Terrain),
    ]
}
fn main() {
    let root = std::path::PathBuf::from(env::var_os("S2_DATA").unwrap());
    let out = std::path::PathBuf::from(env::args_os().nth(1).expect("unused output directory"));
    std::fs::create_dir(&out).unwrap();
    gallery(&root, &out);
    let rules = WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let size = Resolution::ALL[3];
    for id in [1, 4, 0] {
        let mut map = Map::load(&root.join(match id {
            1 => "DATA/MAPS/MISS200.WLD",
            4 => "DATA/MAPS/MISS203.WLD",
            _ => ECONOMY_MAP,
        }))
        .unwrap();
        assert_eq!(map.set, 0);
        let mut run = match id {
            1 => Replay::mission(
                &mut map.world,
                &rules,
                Mission::load(&root, 1).unwrap(),
                stock.clone(),
                1234,
            )
            .unwrap(),
            _ => Replay::with_hq(
                &mut map.world,
                &rules,
                map.start.unwrap(),
                stock.clone(),
                1234,
            )
            .unwrap(),
        };
        if id == 0 {
            schedule_economy(&mut run).unwrap();
        }
        for tick in 1..=if id == 0 { 30000 } else { 30 } {
            if run.campaign().is_some_and(|c| c.diary().is_some()) {
                run.schedule(
                    Stamp { tick, sequence: 0 },
                    Command::Campaign(Order::Continue),
                )
                .unwrap();
            }
            run.step();
        }
        let world = run.world();
        let locations = match id {
            1 => vec![(
                "start",
                run.network()
                    .flag(run.logistics().unwrap().depot().flag)
                    .unwrap()
                    .position,
            )],
            4 => groves(world).to_vec(),
            _ => vec![("industry", Node { x: 9, y: 51 })],
        };
        eprintln!("{id} {locations:?}");
        for (profile, tag, filter) in profiles() {
            let v = Visuals::load(profile, Path::new("visuals/cozy")).unwrap();
            let gfx = Graphics::load(&root, map.set).unwrap().with_visuals(&v);
            let flags = FlagSprites::load(&root, map.set).unwrap();
            let actors = Workers::load(&root, &gfx, &flags).unwrap();
            let ui = Interface::with_resolution(
                InterfaceArt::for_player(&root, &gfx, Language::De, run.campaign()).unwrap(),
                size,
            );
            let mut scene = Renderer::with_resolution(world, &gfx, size);
            if filter != Coverage::Off {
                scene.set_coverage(filter, Some(&flags), Some(&actors), Some(&ui));
            }
            for &(name, at) in &locations {
                for zoom in Zoom::ALL {
                    let cam = Camera::at_site(world, run.network(), at)
                        .with_resolution(size)
                        .with_zoom(zoom);
                    let pixels = scene.draw_play(cam, 0, &run, &flags, &actors, &ui);
                    capture(&out, &format!("{name}-{}-{tag}", u16::from(zoom)), pixels);
                }
            }
            if filter == Coverage::All {
                let mut report = BufWriter::new(
                    File::create_new(out.join(format!("session-{id}.csv"))).unwrap(),
                );
                scene.write_coverage(&mut report).unwrap();
                report.flush().unwrap();
            }
        }
        if id == 4 && env::var_os("S2_VISUAL_MOTION").is_some() {
            let v = Visuals::load(VisualProfile::Cozy, Path::new("visuals/cozy")).unwrap();
            let gfx = Graphics::load(&root, map.set).unwrap().with_visuals(&v);
            let flags = FlagSprites::load(&root, map.set).unwrap();
            let workers = Workers::load(&root, &gfx, &flags).unwrap();
            let ui = Interface::with_resolution(
                InterfaceArt::for_player(&root, &gfx, Language::De, None).unwrap(),
                size,
            );
            let mut cam = Camera::at(run.world(), locations[1].1)
                .with_resolution(size)
                .with_zoom(Zoom::ALL[5]);
            let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
            for frame in 0..144 {
                if (32..112).contains(&frame) {
                    cam.pan_screen(run.world(), -3, 0);
                }
                if frame % 3 == 0 {
                    run.step();
                }
                scene.motion_substep((frame % 3 * 5) as u8);
                capture(
                    &out,
                    &format!("move-{frame:03}"),
                    scene.draw_play(cam, frame / 3, &run, &flags, &workers, &ui),
                );
            }
        }
    }
}
fn landscape(face: Option<u8>, slope: bool) -> Map {
    let mut bytes = b"WORLD_V1.0".to_vec();
    bytes.resize(2342, 0);
    bytes.extend(10001u16.to_le_bytes());
    let rect = [0, 0, 0, 0, 128, 0, 128, 0];
    bytes.extend(rect);
    let materials = [
        [2, 1, 11, 18, 3, 5],
        [12, 13, 4, 8, 7, 5],
        [0, 9, 10, 15, 14, 3],
        [16, 20, 21, 22, 17, 6],
    ];
    for layer in 0..14 {
        bytes.extend(10000u16.to_le_bytes());
        bytes.extend(rect);
        bytes.extend([1, 0, 0, 64, 0, 0]);
        for y in 0..128 {
            for x in 0..128 {
                let v = ((x + 64) % 128, y);
                let a = std::f64::consts::TAU / 32.;
                let t = a * (x + 2 * y) as f64;
                bytes.push(match layer {
                    0 if slope => (11. + 3. * t.sin()) as u8,
                    0 => 10,
                    1 | 2 => face.unwrap_or_else(|| {
                        let xx = (v.0 + 12 + (y % 2 + layer - 1) / 2) % 24 / 4;
                        let yy = (v.1 + 12) % 24 / 6;
                        materials[yy][xx]
                    }),
                    12 if slope => (64. + 40. * t.cos()) as u8,
                    12 => 64,
                    _ => 0,
                });
            }
        }
    }
    bytes.push(255);
    Map::decode(&bytes).unwrap()
}

fn gallery(root: &Path, out: &Path) {
    for (profile, tag, filter) in profiles() {
        let v = Visuals::load(profile, Path::new("visuals/cozy")).unwrap();
        let gfx = Graphics::load(root, 0).unwrap().with_visuals(&v);
        let size = Resolution::ALL[3];
        let view = |map: Map, name: &str, x, y, all: bool| {
            let world = &map.world;
            let mut scene = Renderer::with_resolution(world, &gfx, size);
            if filter != Coverage::Off {
                scene.set_coverage(filter, None, None, None);
            }
            for zoom in Zoom::ALL {
                if !all && !matches!(u16::from(zoom), 100 | 50) {
                    continue;
                }
                let cam = Camera::at(world, Node { x, y })
                    .with_resolution(size)
                    .with_zoom(zoom);
                capture(
                    out,
                    &format!("{name}-{}-{tag}", u16::from(zoom)),
                    scene.draw(cam, 0, 0),
                );
            }
        };
        for id in 0..23 {
            view(
                landscape(Some(id), false),
                &format!("id{id:02X}"),
                0,
                0,
                false,
            );
        }
        for (name, slope) in [("junction", false), ("ridge", true)] {
            view(landscape(None, slope), name, 0, 0, true);
        }
        for (name, id, x, y) in [
            ("alpine", 203, 52, 14),
            ("pools", 202, 53, 92),
            ("upland", 206, 66, 30),
            ("highland", 202, 71, 86),
        ] {
            view(
                Map::load(&root.join(format!("DATA/MAPS/MISS{id}.WLD"))).unwrap(),
                name,
                x,
                y,
                true,
            );
        }
    }
}
