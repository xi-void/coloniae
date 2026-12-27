//! Private, fixed-input captures. Keep the output outside the checkout.
use settlers2_rs::{
    assets::{
        FlagSprites, Graphics, InterfaceArt, Language, Map, Mission, VisualProfile, Visuals,
        Workers,
    },
    logistics::{campaign::Order, schedule_economy, GoldStart, Stock, ECONOMY_MAP},
    render::{Camera, Interface, Renderer, Resolution, Zoom},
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

fn main() {
    let root = std::path::PathBuf::from(env::var_os("S2_DATA").unwrap());
    let out = std::path::PathBuf::from(env::args_os().nth(1).expect("unused output directory"));
    std::fs::create_dir(&out).unwrap();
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
        for (profile, tag) in [(VisualProfile::Gold, "gold"), (VisualProfile::Cozy, "cozy")] {
            let v = Visuals::load(profile, Path::new("visuals/cozy")).unwrap();
            let gfx = Graphics::load(&root, map.set).unwrap().with_visuals(&v);
            let flags = FlagSprites::load(&root, map.set).unwrap();
            let actors = Workers::load(&root, &gfx, &flags).unwrap();
            let ui = Interface::with_resolution(
                InterfaceArt::for_player(&root, &gfx, Language::De, run.campaign()).unwrap(),
                size,
            );
            let mut scene = Renderer::with_resolution(world, &gfx, size);
            for &(name, at) in &locations {
                for zoom in Zoom::ALL {
                    let cam = Camera::at_site(world, run.network(), at)
                        .with_resolution(size)
                        .with_zoom(zoom);
                    let pixels = scene.draw_play(cam, 0, &run, &flags, &actors, &ui);
                    capture(&out, &format!("{name}-{}-{tag}", u16::from(zoom)), pixels);
                }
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
