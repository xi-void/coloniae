//! Opt-in profile regressions. Use the same private capture convention as
//! the Gold matrix. No approved Gold image or digest is updated here.
use super::*;
use crate::{
    assets::{VisualProfile, Visuals},
    logistics::{
        campaign::{FreeConfig, Order},
        schedule_economy, schedule_timber, ECONOMY_MAP,
    },
    render::{StartAction, Zoom},
    sim::replay::{save::Scenario, Command, Stamp},
};

fn cozy() -> Visuals {
    Visuals::load(VisualProfile::Cozy, Path::new("visuals/cozy")).unwrap()
}

fn gallery(root: &Path, run: &Replay, set: u8, at: Node, name: &str, size: Resolution) {
    let before = run.checkpoint();
    let mut hashes = vec![];
    let mut worlds = vec![];
    for (profile, visuals) in [("gold", Visuals::default()), ("cozy", cozy())] {
        let gfx = Graphics::load(root, set).unwrap().with_visuals(&visuals);
        let flags = FlagSprites::load(root, set).unwrap();
        let workers = Workers::load(root, &gfx, &flags).unwrap();
        let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
        let cam = Camera::at_site(run.world(), run.network(), at).with_resolution(size);
        let mut ui = Interface::with_resolution(
            InterfaceArt::for_player(root, &gfx, Language::De, run.campaign()).unwrap(),
            size,
        );
        ui.set_ui_scale(UiScale::Auto);
        let world = scene.draw_settlement(cam, 0, run, &flags, &workers);
        worlds.push(crc32fast::hash(bytemuck::cast_slice(world)));
        let image = scene.draw_play(cam, 0, run, &flags, &workers, &ui);
        capture(Language::De, size, &format!("{name}-{profile}"), image);
        hashes.push(crc32fast::hash(bytemuck::cast_slice(image)));
        assert!(run.checkpoint() == before);
    }
    eprintln!("gallery {name} {at:?} set={set} {hashes:08x?}");
    assert_eq!(worlds[0] == worlds[1], set != 0);
    assert_ne!(hashes[0], hashes[1]); // Sakura also frames the other two sets.
}

#[test]
#[ignore = "installed German Gold, optional private coast"]
fn visual_gallery() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let rules = crate::world::WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let size = Resolution::ALL[3];
    let spec = Mission::load(&root, 1).unwrap();
    let mut m = Map::load(&root.join(spec.path())).unwrap();
    let mut run = Replay::mission(&mut m.world, &rules, spec, stock.clone(), 1234).unwrap();
    for tick in 1..=30 {
        if run.campaign().unwrap().diary().is_some() {
            run.schedule(
                Stamp { tick, sequence: 0 },
                Command::Campaign(Order::Continue),
            )
            .unwrap();
        }
        run.step();
    }
    let hq = run.logistics().unwrap().depot().position;
    for size in [Resolution::VGA, size, Resolution::ALL[5]] {
        gallery(&root, &run, m.set, hq, "roman", size);
    }
    let mut m = Map::load(&root.join(ECONOMY_MAP)).unwrap();
    let mut run =
        Replay::with_hq(&mut m.world, &rules, m.start.unwrap(), stock.clone(), 1234).unwrap();
    schedule_economy(&mut run).unwrap();
    for _ in 0..30000 {
        run.step();
    }
    let l = run.logistics().unwrap();
    for (name, kind) in [
        ("farms", BuildingKind::Farm),
        ("industry", BuildingKind::Metalworks),
    ] {
        let at = l.buildings().find(|b| b.kind == kind).unwrap().position;
        gallery(&root, &run, m.set, at, name, size);
    }
    let w = run.world();
    let nodes = || (0..w.height()).flat_map(|y| (0..w.width()).map(move |x| Node { x, y }));
    let trees = nodes()
        .max_by_key(|n| {
            (-4..=4)
                .flat_map(|dy| {
                    (-4..=4).map(move |dx| Node {
                        x: n.x + dx,
                        y: n.y + dy,
                    })
                })
                .filter(|&p| run.network().queries().object(w.wrap(p)) & 0xfc00 == 0xc400)
                .count()
        })
        .unwrap();
    gallery(&root, &run, m.set, trees, "forest", size);
    gallery(
        &root,
        &run,
        m.set,
        Node { x: 28, y: 16 }, // Snow, bare rock and meadow meet below the summit.
        "mountain",
        size,
    );
    let spec = Mission::load(&root, 5).unwrap();
    let mut m = Map::load(&root.join(spec.path())).unwrap();
    let run = crate::logistics::campaign::Campaign::display_frontier(
        &mut m.world,
        &rules,
        spec,
        stock.clone(),
    );
    gallery(
        &root,
        &run,
        m.set,
        run.logistics().unwrap().depot().position,
        "frontier",
        size,
    );
    if let Some(path) = std::env::var_os("S2_SIEGE_SAVE") {
        let save = Save::read(Path::new(&path)).unwrap();
        let mut m = Map::load(&root.join(save.map())).unwrap();
        let base = Replay::mission(
            &mut m.world,
            &rules,
            save.mission_base(&root).unwrap().unwrap(),
            stock,
            1234,
        )
        .unwrap();
        let mut run = save.resume(&base).unwrap();
        let mut twin = Save::read(Path::new(&path)).unwrap().resume(&base).unwrap();
        let port = run
            .logistics()
            .unwrap()
            .buildings()
            .find(|b| b.kind == BuildingKind::Harbor)
            .unwrap()
            .position;
        gallery(&root, &run, m.set, port, "port", size);
        let mut launched = None;
        for _ in 0..1200 {
            let now = run.simulation().ticks();
            let c = run.campaign().unwrap();
            if launched.is_none() {
                if let Some((from, to, _, _)) = c.projectiles(now).next() {
                    let at = Node {
                        x: (from.x + to.x) / 2,
                        y: (from.y + to.y) / 2,
                    };
                    gallery(&root, &run, m.set, at, "siege", size);
                    launched = Some(now);
                }
            }
            if c.diary().is_some() {
                for r in [&mut run, &mut twin] {
                    r.schedule(
                        Stamp {
                            tick: now + 1,
                            sequence: 0,
                        },
                        Command::Campaign(Order::Continue),
                    )
                    .unwrap();
                }
            }
            assert_eq!(run.step(), twin.step());
            assert!(run.checkpoint() == twin.checkpoint());
            if launched.is_some_and(|t| now >= t + 128) {
                eprintln!("siege launch {launched:?}, matched to {}", now + 1);
                return;
            }
        }
        panic!("no complete siege flight in fixture");
    }
}

#[test]
#[ignore = "installed Gold map and menus"]
fn visual_zoom_seams_and_bilingual_options() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&root, map.set)
        .unwrap()
        .with_visuals(&cozy());
    let size = Resolution::ALL[3];
    let mut scene = Renderer::with_resolution(&map.world, &gfx, size);
    let mut camera = Camera::at(&map.world, Node::default()).with_resolution(size);
    for zoom in Zoom::ALL.into_iter().chain(Zoom::ALL.into_iter().rev()) {
        camera.zoom_at(&map.world, zoom, (313, 130));
        for (x, y) in [(-7, -3), (7, 3), (0, 0)] {
            camera.pan_screen(&map.world, x, y);
            let mut cold = Renderer::with_resolution(&map.world, &gfx, size);
            assert!(
                scene.draw(camera, 4, 3) == cold.draw(camera, 4, 3),
                "{zoom:?} {x} {y}"
            );
        }
        let mut wrapped = camera;
        wrapped.pan(&map.world, map.world.width() * 56, -map.world.height() * 28);
        assert_eq!(wrapped, camera);
    }
    for lang in [Language::De, Language::En] {
        let mut menu = Startup::localized(&root, lang).unwrap();
        menu.options();
        let before = menu.draw().to_vec();
        menu.input(Some((320, 240)), true, false);
        assert_eq!(
            menu.input(Some((320, 240)), false, false),
            Some(StartAction::VisualStyle)
        );
        menu.set_visual_profile(VisualProfile::Cozy);
        menu.input(None, false, false);
        assert_ne!(before, menu.draw());
        assert_eq!(lang, menu.language());
        capture(lang, Resolution::VGA, "cozy-options", menu.draw());
    }
}

#[test]
#[ignore = "three paired 100k continuations with installed data"]
fn visual_cross_profile_100k() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    const TIMBER: &str = "DATA/MAPS/MISS200.WLD";
    const OAK: Node = Node { x: 28, y: 37 };
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    for (path, scenario) in [
        (TIMBER, Scenario::Settlement),
        (ECONOMY_MAP, Scenario::Economy),
        ("DATA/MAPS4/KARTE01.WLD", Scenario::Settlement),
    ] {
        let gold = Graphics::load(&root, 0).unwrap();
        let pack = Graphics::load(&root, 0).unwrap().with_visuals(&cozy());
        let mut first = Map::load(&root.join(path)).unwrap();
        let mut second = Map::load(&root.join(path)).unwrap();
        assert_eq!(first.set, 0);
        fn make<'a>(
            m: &'a mut Map,
            g: &'a Graphics,
            root: &Path,
            path: &str,
            stock: &GoldStart,
            scenario: Scenario,
        ) -> Replay<'a> {
            if path == TIMBER {
                // In-memory growth control. Rewind just the stage of an
                // actual oak, retaining its family, phase and position.
                let at = (OAK.y * m.world.width() + OAK.x) as usize;
                m.world.plane_mut(crate::world::Layer::ObjectLow)[at] &= !0x30;
            }
            if scenario == Scenario::Economy || path == TIMBER {
                let mut run = Replay::with_hq(
                    &mut m.world,
                    g.rules(),
                    m.start.unwrap(),
                    stock.clone(),
                    1234,
                )
                .unwrap();
                if path == TIMBER {
                    schedule_timber(&mut run).unwrap();
                } else {
                    schedule_economy(&mut run).unwrap();
                }
                run
            } else {
                let mut f = FreeConfig::default();
                f.reset_roster(4);
                f.explore = false;
                Replay::mission(
                    &mut m.world,
                    g.rules(),
                    f.mission(root, path).unwrap(),
                    stock.clone(),
                    1234,
                )
                .unwrap()
            }
        }
        let mut a = make(&mut first, &gold, &root, path, &stock, scenario);
        let mut b = make(&mut second, &pack, &root, path, &stock, scenario);
        let flags = FlagSprites::load(&root, 0).unwrap();
        let size = Resolution::ALL[3];
        let workers = Workers::load(&root, &gold, &flags).unwrap();
        let mut de = Interface::with_resolution(
            InterfaceArt::localized(&root, &gold, Language::De).unwrap(),
            size,
        );
        let mut en = Interface::with_resolution(
            InterfaceArt::localized(&root, &pack, Language::En).unwrap(),
            size,
        );
        let mut left = Renderer::with_resolution(a.world(), &gold, size);
        let mut right = Renderer::with_resolution(b.world(), &pack, size);
        let mut cam =
            Camera::at(a.world(), a.logistics().unwrap().depot().position).with_resolution(size);
        let save = |r: &Replay| Save::capture(r, path, scenario).unwrap().encode().unwrap();
        use crate::logistics::campaign::evaluation::DecisionLog;
        let mut log_a = DecisionLog::new(4);
        let mut log_b = DecisionLog::new(4);
        let mut scale = UiScale::Auto;
        for tick in 1..=100_000 {
            assert_eq!(log_a.observing(|| a.step()), log_b.observing(|| b.step()));
            assert_eq!(a.simulation(), b.simulation());
            assert_eq!(a.network().state.objects, b.network().state.objects);
            assert_eq!(
                a.logistics().unwrap().economy(),
                b.logistics().unwrap().economy()
            );
            let economy = a.logistics().unwrap();
            assert_eq!(
                economy.production_stats(),
                b.logistics().unwrap().production_stats()
            );
            if path == TIMBER && matches!(tick, 75 | 76 | 588 | 1100) {
                let stage = match tick {
                    75 => 0,
                    76 => 1,
                    588 => 2,
                    _ => 3,
                };
                assert_eq!(
                    a.network().queries().object(OAK) & 0xfff8,
                    0xc480 + 16 * stage
                );
            }
            if tick % 5000 != 0 {
                continue;
            }
            cam = cam.with_zoom(Zoom::ALL[(tick / 5000) % 6]);
            scale = scale.next();
            de.set_ui_scale(scale);
            en.set_ui_scale(scale);
            for (dx, dy) in [(0, 0), (-11, 9), (11, -9)] {
                cam.pan_screen(a.world(), dx, dy);
                let one = left
                    .draw_live_indexed(cam, 1, &a, (&flags, &workers), &de, || None)
                    .into_rgb();
                let two = right
                    .draw_live_indexed(cam, 1, &b, (&flags, &workers), &en, || None)
                    .into_rgb();
                assert!(one != two);
                let mut cold = Renderer::with_resolution(b.world(), &pack, size);
                assert!(two == cold.draw_play(cam, 1, &b, &flags, &workers, &en));
            }
            let events = log_a.compare(&log_b);
            assert!(a.checkpoint() == b.checkpoint());
            let bytes = save(&a);
            assert!(bytes == save(&b));
            if tick == 50000 {
                a = Save::decode(&save(&b)).unwrap().resume(&a).unwrap();
                b = Save::decode(&bytes).unwrap().resume(&b).unwrap();
                left = Renderer::with_resolution(a.world(), &gold, size);
                right = Renderer::with_resolution(b.world(), &pack, size);
            }
            if tick == 100000 {
                let econ = b.logistics().unwrap().economy();
                eprintln!(
                    "{path} save CRC32 {:08x} events={events} felled={} sawn={} rival buildings={:?}",
                    crc32fast::hash(&bytes),
                    econ.felled,
                    econ.sawn,
                    b.campaign()
                        .into_iter()
                        .flat_map(|c| c.opponents())
                        .map(|l| l.buildings().count())
                        .collect::<Vec<_>>()
                );
                if path == TIMBER {
                    assert!(econ.felled > 0 && econ.sawn > 0);
                } else if scenario == Scenario::Economy {
                    assert!(econ.built > 0 && econ.boards_used > 0);
                } else {
                    assert!(b
                        .campaign()
                        .unwrap()
                        .opponents()
                        .any(|l| l.buildings().count() > 1));
                }
            }
        }
    }
}

#[test]
#[ignore = "installed Roman I and Cozy reference artwork"]
fn visual_flower_faces_above_and_left_of_hq() {
    use crate::world::{Direction, Layer, Queries, WorldRules};
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let path = root.join(Mission::load(&root, 1).unwrap().path());
    let original = Map::load(&path).unwrap().world;
    let mut plain = Map::load(&path).unwrap().world;
    let rules = WorldRules::load(&root).unwrap();
    let gfx = Graphics::load(&root, 0).unwrap().with_visuals(&cozy());
    let size = Resolution::ALL[3];
    let flag = Node { x: 33, y: 39 };
    let cam = Camera::at(&original, flag).with_resolution(size);
    let render = |w: &crate::world::World| {
        let mut scene = Renderer::with_resolution(w, &gfx, size);
        scene.draw(cam, 0, 0);
        scene.terrain.ink
    };
    let painted = render(&original);

    // In a disposable control only, substitute the first ordinary meadow
    // on one plane at a time. Leave the opposite face and flag bits alone.
    for (layer, opposite, node, cx, cy) in [
        (Layer::Lower, Layer::Right, Node { x: 30, y: 37 }, 259, 190),
        (Layer::Right, Layer::Lower, Node { x: 32, y: 36 }, 371, 159),
    ] {
        let raw = plain.get(layer, node);
        assert_eq!(raw & 63, 15);
        assert_eq!(plain.get(opposite, node) & 63, 9);
        let index = (node.y * plain.width() + node.x) as usize;
        plain.plane_mut(layer)[index] = (raw & !63) | 8;
        let control = render(&plain);
        let mut changes = 0;
        for (i, (a, b)) in painted.iter().zip(control).enumerate() {
            if *a != b {
                let (x, y) = (i as i32 % size.w, i as i32 / size.w);
                assert!(
                    (x - cx).abs() <= 30 && (y - cy).abs() <= 30,
                    "leaked into surroundings at {x},{y}"
                );
                changes += 1;
            }
        }
        assert!(changes > 10, "{layer:?} at {node:?} lost its flowers");
        let a = Queries::new(&original, &rules);
        let b = Queries::new(&plain, &rules);
        for n in std::iter::once(node).chain(Direction::ALL.map(|d| original.neighbour(node, d))) {
            assert_eq!(a.site(n), b.site(n));
            assert_eq!(a.terrain(n), b.terrain(n));
            assert_eq!(a.terrain(n).fertile(), b.terrain(n).fertile());
            for d in Direction::ALL {
                assert_eq!(a.terrain(n).edge(d), b.terrain(n).edge(d));
            }
        }
        plain.plane_mut(layer)[index] = raw;
    }
}

#[test]
#[ignore = "installed German campaign and Cozy"]
fn visual_coverage_filters_are_reversible() {
    use crate::render::Coverage;
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let rules = crate::world::WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let spec = Mission::load(&root, 1).unwrap();
    let mut m = Map::load(&root.join(spec.path())).unwrap();
    let mut run = Replay::mission(&mut m.world, &rules, spec, stock, 1234).unwrap();
    for tick in 1..=30 {
        if run.campaign().unwrap().diary().is_some() {
            run.schedule(
                Stamp { tick, sequence: 0 },
                Command::Campaign(Order::Continue),
            )
            .unwrap();
        }
        run.step();
    }
    let before = run.checkpoint();
    let size = Resolution::ALL[3];
    for visuals in [Visuals::default(), cozy()] {
        let gfx = Graphics::load(&root, 0).unwrap().with_visuals(&visuals);
        let flags = FlagSprites::load(&root, 0).unwrap();
        let workers = Workers::load(&root, &gfx, &flags).unwrap();
        let mut ui = Interface::with_resolution(
            InterfaceArt::for_player(&root, &gfx, Language::De, run.campaign()).unwrap(),
            size,
        );
        let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
        let camera = Camera::at_site(run.world(), run.network(), Node { x: 33, y: 39 })
            .with_resolution(size);
        let draw = |scene: &mut Renderer, cam, ui: &Interface| {
            let pixels = scene.draw_live(cam, 0, &run, (&flags, &workers), ui, || Some((417, 200)));
            crc32fast::hash(bytemuck::cast_slice(pixels))
        };
        let plain = draw(&mut scene, camera, &ui);
        scene.set_coverage(Coverage::All, Some(&flags), Some(&workers), Some(&ui));
        let all = draw(&mut scene, camera, &ui);
        assert_ne!(all, plain);
        assert_eq!(all, draw(&mut scene, camera, &ui));
        assert_eq!(scene.cycle_coverage_filter(), Coverage::Terrain);
        let terrain = draw(&mut scene, camera, &ui);
        assert!(terrain != all && terrain != plain);
        for z in Zoom::ALL {
            let mut cam = camera.with_zoom(z);
            draw(&mut scene, cam, &ui);
            cam.pan_screen(run.world(), 7, -3);
            let mut cold = Renderer::with_resolution(run.world(), &gfx, size);
            cold.set_coverage(Coverage::Terrain, Some(&flags), Some(&workers), Some(&ui));
            assert_eq!(
                draw(&mut scene, cam, &ui),
                draw(&mut cold, cam, &ui),
                "{z:?}"
            );
        }
        ui.set_ui_scale(UiScale::Large);
        scene.set_coverage(Coverage::All, Some(&flags), Some(&workers), Some(&ui));
        scene.draw_live(camera, 0, &run, (&flags, &workers), &ui, || None);
        let hits = scene.desktop.trace.as_ref().unwrap().ids.clone();
        let scaled = draw(&mut scene, camera, &ui);
        assert!(hits == scene.desktop.trace.as_ref().unwrap().ids);
        assert_eq!(scaled, draw(&mut scene, camera, &ui));
        ui.set_ui_scale(UiScale::Auto);
        scene.set_coverage(Coverage::Off, None, None, None);
        assert_eq!(plain, draw(&mut scene, camera, &ui));
        let mut report = vec![];
        scene.write_coverage(&mut report).unwrap();
        let report = String::from_utf8(report).unwrap();
        assert!(report.lines().all(|l| l.split(',').count() == 10));
        assert!(report.contains("summary,0,Terrain,"));
        for id in ["mis0.6", "mis0.7.shadow"] {
            assert!(report.contains(&format!(
                "Buildings,{id},MIS0BOBS.LST,Gold,MIS0BOBS.LST,true,,"
            )));
        }
        assert!(report
            .lines()
            .any(|l| l.contains(",Cursors,") && l.ends_with(",true,,")));
        assert!(
            !report.contains(",Missing,"),
            "{:?}",
            report.lines().find(|l| l.contains(",Missing,"))
        );
        for id in [
            "iocon_178",
            "iocon_179",
            "iocon_200",
            "iocon_201",
            "iocon_300.full",
            "iocon_301.full",
        ] {
            assert_eq!(
                report.contains(&format!(",{id},")),
                visuals.profile() == VisualProfile::Gold
            );
        }
        assert_eq!(
            report.contains(",Fonts,hud.reading,fonts/nunito-bold.ttf,"),
            visuals.profile() == VisualProfile::Cozy
        );
        if visuals.profile() == VisualProfile::Cozy {
            for name in [
                "corner-top-left",
                "corner-bottom-left",
                "rail",
                "crest",
                "blossom",
                "clock",
                "toolbar",
                "map",
                "main-selection",
                "build-assistance",
                "mail",
                "pointer",
            ] {
                assert!(
                    report.contains(&format!("hud.{name},hud/{name}.png,Unverified,,true,,")),
                    "{name}"
                );
            }
            for scale in 1..=3 {
                let name = format!("window-{scale}x");
                assert!(report.contains(&format!("hud.{name},window-icons/{name}.png,Unverified,")));
            }
            assert!(!report.contains(",iocon_014,"));
            assert!(report.contains(",map.23,"));
            assert!(report.contains(",map.41.2x,construction/map-2x.png,Unverified,"));
            assert!(report.contains(",Cursors,activity.Road.1x,construction/interface-1x.png,"));
            assert!(report.contains(",road.11.junction.3x,construction/roads-3x.png,"));
            assert!(!report.contains(",handk,") && !report.contains(",handw,"));
            assert!(!report.contains(",iocon_061,") && !report.contains(",iocon_205,"));
            assert!(!report.contains(",handa,") && !report.contains(",dskbobic,"));
            assert!(report.contains("greenland.void.11,terrain/void.png,Placeholder,,false"));
            assert!(report
                .lines()
                .any(|l| l.contains("oak.mature") && l.ends_with(",true,,")));
        } else {
            assert!(!report.contains(",hud."));
        }
        assert!(before == run.checkpoint());
    }
}

#[test]
#[ignore = "installed Roman I and Cozy"]
fn visual_shoreline_time_scroll_and_restore() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let path = "DATA/MAPS/MISS200.WLD";
    let rules = crate::world::WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut m = Map::load(&root.join(path)).unwrap();
    let mut run = Replay::mission(
        &mut m.world,
        &rules,
        Mission::load(&root, 1).unwrap(),
        stock,
        1234,
    )
    .unwrap();
    for tick in 1..=30 {
        if run.campaign().unwrap().diary().is_some() {
            run.schedule(
                Stamp { tick, sequence: 0 },
                Command::Campaign(Order::Continue),
            )
            .unwrap();
        }
        run.step();
    }
    check_ambient(&root, run, path, Node { x: 26, y: 39 });
}

#[test]
#[ignore = "installed Abenteuerland and Cozy"]
fn visual_lava_time_scroll_and_restore() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let path = "DATA/MAPS4/KARTE12.WLD";
    let rules = crate::world::WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    for at in [Node { x: 83, y: 66 }, Node { x: 73, y: 72 }] {
        let mut m = Map::load(&root.join(path)).unwrap();
        let mut run =
            Replay::with_hq(&mut m.world, &rules, m.start.unwrap(), stock.clone(), 1234).unwrap();
        for _ in 0..30 {
            run.step();
        }
        check_ambient(&root, run, path, at);
    }
}

fn check_ambient(root: &Path, mut run: Replay<'_>, path: &str, at: Node) {
    use std::time::Duration;
    let save = |r: &Replay| {
        Save::capture(r, path, Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap()
    };
    let before = save(&run);
    let mut twin = Save::decode(&before).unwrap().resume(&run).unwrap();
    let flags = FlagSprites::load(root, 0).unwrap();
    for v in [Visuals::default(), cozy()] {
        let gfx = Graphics::load(root, 0).unwrap().with_visuals(&v);
        let workers = Workers::load(root, &gfx, &flags).unwrap();
        let size = Resolution::ALL[3];
        let ui = Interface::with_resolution(
            InterfaceArt::for_player(root, &gfx, Language::De, run.campaign()).unwrap(),
            size,
        );
        let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
        let draw = |r: &Replay, s: &mut Renderer, cam, ms| {
            s.ambient_time(Duration::from_millis(ms));
            let px = s.draw_live(cam, 0, r, (&flags, &workers), &ui, || None);
            crc32fast::hash(bytemuck::cast_slice(px))
        };
        let cam = Camera::at_site(run.world(), run.network(), at).with_resolution(size);
        let still = draw(&run, &mut scene, cam, 0);
        let moved = draw(&run, &mut scene, cam, 980);
        assert_eq!(still != moved, v.profile() == VisualProfile::Cozy);
        assert_eq!(still, draw(&run, &mut scene, cam, 17_067)); // frame 512
        assert_eq!(still, draw(&run, &mut scene, cam, 0));
        for z in Zoom::ALL {
            let mut c = cam.with_zoom(z);
            draw(&run, &mut scene, c, 500);
            c.pan_screen(run.world(), -9, 3);
            let mut fresh = Renderer::with_resolution(twin.world(), &gfx, size);
            assert_eq!(
                draw(&run, &mut scene, c, 1267),
                draw(&twin, &mut fresh, c, 1267),
                "{z:?}"
            );
        }
        assert_eq!(before, save(&run));
    }
    for _ in 0..256 {
        assert_eq!(run.step(), twin.step());
    }
    assert!(run.checkpoint() == twin.checkpoint());
    assert_eq!(save(&run), save(&twin));
}

#[test]
#[ignore = "installed forest and Cozy"]
fn visual_inland_wind_without_simulation_or_water() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let path = "DATA/MAPS/MISS203.WLD";
    let rules = crate::world::WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut m = Map::load(&root.join(path)).unwrap();
    let at = Node { x: 91, y: 54 };
    // Remove water and lava in this in-memory control so that only the
    // independent leaf clock can invalidate a stationary live scene.
    for layer in [crate::world::Layer::Lower, crate::world::Layer::Right] {
        for v in m.world.plane_mut(layer) {
            if matches!(*v & 63, 5 | 6 | 16 | 19..=22) {
                *v = 8
            }
        }
    }
    let run = Replay::with_hq(&mut m.world, &rules, m.start.unwrap(), stock, 1234).unwrap();
    check_ambient(&root, run, path, at);
}

#[test]
#[ignore = "installed Gold map and Cozy pack, optional private captures"]
fn visual_sakura_hud() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut map = Map::load(&root.join(ECONOMY_MAP)).unwrap();
    let gfx = Graphics::load(&root, map.set)
        .unwrap()
        .with_visuals(&cozy());
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut run =
        Replay::with_hq(&mut map.world, gfx.rules(), map.start.unwrap(), stock, 1234).unwrap();
    schedule_economy(&mut run).unwrap();
    for _ in 0..30000 {
        run.step();
    }
    let before = run.checkpoint();
    let at = run.logistics().unwrap().depot().position;
    for (size, scale, zoom) in [
        (Resolution::ALL[3], UiScale::Auto, Zoom::ORIGINAL),
        (Resolution::ALL[6], UiScale::Large, Zoom::ALL[4]),
    ] {
        let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
        let mut camera = Camera::at_site(run.world(), run.network(), at)
            .with_resolution(size)
            .with_zoom(zoom);
        let mut ui = Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), size);
        ui.set_ui_scale(scale);
        ui.set_rate(1);
        let p = (size.w * 57 / 100, size.h * 68 / 100);
        ui.input(&run, &mut camera, &flags, Some(p), false, false);
        let rgb = scene.draw_play(camera, 0, &run, &flags, &workers, &ui);
        capture(Language::De, size, "sakura", rgb);
        eprintln!(
            "HUD {size:?} {scale:?} {zoom:?} {:08x}",
            crc32fast::hash(bytemuck::cast_slice(rgb))
        );
        assert!(run.checkpoint() == before);
    }
}

#[test]
#[ignore = "installed Gold, optional cropped private HUD states"]
fn visual_sakura_states() {
    use crate::logistics::Manage;
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&root, map.set)
        .unwrap()
        .with_visuals(&cozy());
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let at = map.start.unwrap();
    let mut run = Replay::with_hq(&mut map.world, gfx.rules(), at, stock, 1234).unwrap();
    let size = Resolution::ALL[6];
    let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
    let mut camera = Camera::at_site(run.world(), run.network(), at).with_resolution(size);
    let mut ui = Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), size);
    ui.set_ui_scale(UiScale::Auto);
    let mut speeds = std::collections::BTreeSet::new();
    let mut bars = std::collections::BTreeSet::new();
    let mut review = |ui: &Interface, run: &Replay, camera: Camera, name: &str| {
        let rgb = scene.draw_live(camera, 0, run, (&flags, &workers), ui, || None);
        let crop = |part, Rect(x, y, w, h)| {
            let pixels: Vec<_> = (y..y + h)
                .flat_map(|row| {
                    let start = (row * size.w + x) as usize;
                    rgb[start..start + w as usize].iter().copied()
                })
                .collect();
            capture(
                Language::De,
                Resolution { w, h },
                &format!("{part}-{name}"),
                &pixels,
            );
            crc32fast::hash(bytemuck::cast_slice(&pixels))
        };
        assert!(speeds.insert(crop("speed", Rect(1590, 28, 160, 79))));
        assert!(bars.insert(crop("toolbar", Rect(630, 968, 660, 112))));
    };
    let p = ui.layout.screen(panel(ui.size, 2).center());
    ui.set_rate(1);
    review(&ui, &run, camera, "normal");
    ui.input(&run, &mut camera, &flags, Some(p), false, false);
    ui.set_rate(2);
    review(&ui, &run, camera, "hover");
    ui.input(&run, &mut camera, &flags, Some(p), true, false);
    ui.set_rate(4);
    review(&ui, &run, camera, "pressed");
    ui.input(&run, &mut camera, &flags, None, false, false);
    assert!(ui.aid_visible());
    ui.set_rate(8);
    review(&ui, &run, camera, "active");
    ui.toggle_aid();
    for sequence in 0..12 {
        run.schedule(
            Stamp { tick: 1, sequence },
            Command::Manage(Manage::RemindSave { hour: false }),
        )
        .unwrap();
    }
    run.step();
    assert!(run.logistics().unwrap().mailbox().fresh());
    ui.set_rate(16);
    review(&ui, &run, camera, "unread");
    let mail = panel(ui.size, 3).center();
    click(&mut ui, &run, &mut camera, &flags, mail);
    let ack = ui.read_post(&run).unwrap();
    assert_eq!(ack, Command::Manage(Manage::ReadMail(12)));
    run.schedule(
        Stamp {
            tick: 2,
            sequence: 0,
        },
        ack,
    )
    .unwrap();
    run.step();
    assert!(!run.logistics().unwrap().mailbox().fresh());
    ui.dismiss();
    ui.open_files(FileDialog::new(
        FileMode::Load,
        Default::default(),
        Interval::Off,
    ));
    ui.files_input(None, false, false);
    ui.set_paused(true);
    review(&ui, &run, camera, "disabled");
}

#[test]
#[ignore = "installed Gold and Cozy pack"]
fn visual_sakura_input() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&root, map.set)
        .unwrap()
        .with_visuals(&cozy());
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let at = map.start.unwrap();
    let run = Replay::with_hq(&mut map.world, gfx.rules(), at, stock, 1234).unwrap();
    let before = run.checkpoint();
    for size in [Resolution::ALL[3], Resolution::ALL[6]] {
        let mut ui = Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), size);
        assert_eq!(ui.theme_id(), "cozy.sakura");
        let mut scale = UiScale::Auto;
        for zoom in Zoom::ALL {
            let mut camera = Camera::at_site(run.world(), run.network(), at)
                .with_resolution(size)
                .with_zoom(zoom);
            ui.set_ui_scale(scale);
            assert_eq!(camera.zoom(), zoom);
            let mut layer = Surface::new(size, 0);
            let hud = ui.sakura.as_ref().unwrap();
            hud.draw(&mut layer, &ui, &run);
            let (w, h) = (ui.size.w, ui.size.h);
            // The crescent between bell and side rail and the old statue
            // footprint must be clickable. Cover both mirrored corners.
            for (p, open) in [
                ((27, 45), false),
                ((w - 28, 45), false),
                ((16, 54), true),
                ((w - 17, 54), true),
                ((31, h - 79), true),
                ((w - 32, h - 79), true),
                ((w / 2, 4), false),
                ((w - 101, 30), false),
                ((w / 2 - 106, h - 24), false),
                ((w / 2 + 106, h - 24), false),
                ((w / 2, h - 54), true),
            ] {
                let point = ui.layout.screen(p);
                assert_eq!(
                    ui.zoom_target(point, &run),
                    open,
                    "{size:?} {scale:?} {p:?}"
                );
                assert_eq!(layer.ink[(point.1 * size.w + point.0) as usize] == 0, open);
            }
            // Native samples on either side of the border use the exact
            // same cutout as the final paint, even on a fractional grid.
            for x in (0..size.w).step_by(7) {
                for y in [
                    0,
                    5,
                    11,
                    16,
                    24,
                    44,
                    63,
                    76,
                    91,
                    size.h - 2,
                    size.h - 22,
                    size.h - 43,
                ] {
                    let p = (x, y);
                    let hit = layer.ink[(y * size.w + x) as usize] != 0;
                    assert_eq!(ui.zoom_target(p, &run), !hit, "{size:?} {scale:?} {p:?}");
                }
            }
            let point = (size.w / 2 + 7, size.h / 2 + 3);
            let (role, image) = hud.cursor(crate::assets::theme::Ornament::Pointer).unwrap();
            sakura::draw(&mut layer, role, image, point);
            assert!(layer.ink[(point.1 * size.w + point.0) as usize] >> 24 > 128);
            for (i, view) in [(0, View::Map), (1, View::Main), (3, View::Post)] {
                let p = panel(ui.size, i).center();
                click(&mut ui, &run, &mut camera, &flags, p);
                assert!(ui.view_open(view));
                assert!(ui.dismiss());
            }
            for expected in [true, false] {
                let p = panel(ui.size, 2).center();
                click(&mut ui, &run, &mut camera, &flags, p);
                assert_eq!(ui.aid_visible(), expected);
            }
            let clock = ui.layout.screen((w - 101, 30));
            for blocked in [clock, ui.layout.screen((w / 2 + 106, h - 24))] {
                for (p, left, right) in [
                    (blocked, true, false),
                    (point, false, false),
                    (blocked, false, true),
                    (point, false, true),
                    (point, false, false),
                ] {
                    assert!(ui
                        .input(&run, &mut camera, &flags, Some(p), left, right)
                        .is_none());
                    assert!(ui.desktop.stack.is_empty() && ui.scroll.is_none());
                }
            }
            let mut expected = camera;
            expected.pan_screen(run.world(), 21, -9);
            for (p, right) in [
                (point, true),
                ((point.0 + 7, point.1 - 3), true),
                (point, false),
            ] {
                assert!(ui
                    .input(&run, &mut camera, &flags, Some(p), false, right)
                    .is_none());
            }
            assert_eq!(camera, expected);
            scale = scale.next();
        }
    }
    assert!(run.checkpoint() == before);
}

mod construction;
mod production;
mod reading;
mod windows;
