//! Reproducible indexed desktop checks. Optional RGB captures go to a
//! caller-provided, private temp directory. Never update fixtures here.
use super::*;
use crate::{
    assets::{Graphics, Language, Map, Mission, Workers},
    logistics::{GoldStart, Stage, Stock},
    render::Renderer,
    sim::replay::save::Save,
};
use minifb::Key;
use std::path::{Path, PathBuf};

pub(super) fn capture(language: Language, size: Resolution, name: &str, rgb: &[u32]) {
    assert_eq!(rgb.len(), (size.w * size.h) as usize);
    let Some(dir) = std::env::var_os("S2_UI_FRAMES") else {
        return;
    };
    let dir = PathBuf::from(dir).canonicalize().unwrap();
    assert!(dir.starts_with(std::env::temp_dir()));
    let file = dir.join(format!("{language:?}-{}x{}-{name}.ppm", size.w, size.h));
    let mut data = format!("P6\n{} {}\n255\n", size.w, size.h).into_bytes();
    data.reserve(rgb.len() * 3);
    for c in rgb {
        data.extend_from_slice(&c.to_be_bytes()[1..]);
    }
    use std::io::Write;
    std::fs::File::create_new(file)
        .unwrap()
        .write_all(&data)
        .unwrap();
}

fn click(ui: &mut Interface, run: &Replay, camera: &mut Camera, flags: &FlagSprites, p: Point) {
    let target = ui.layout.screen(p);
    for down in [true, false] {
        assert!(ui
            .input(run, camera, flags, Some(target), down, false)
            .is_none());
    }
}

#[test]
#[ignore = "requires a verified Gold installation"]
fn installed_interface_matrix() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let lang = Language::installed(&root);
    let mut menu = Startup::load(&root).unwrap();
    menu.key(Key::Space);
    capture(lang, Resolution::VGA, "menu", menu.draw());
    for (name, y) in [("campaigns", 160), ("free", 265), ("preferences", 300)] {
        menu.returned(None);
        for down in [true, false] {
            menu.input(Some((120, y)), down, false);
        }
        capture(lang, Resolution::VGA, name, menu.draw());
    }
    let mut map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&root, map.set).unwrap();
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let stock = || GoldStart::load(&root, Stock::Normal).unwrap();
    let run = Replay::with_hq(
        &mut map.world,
        gfx.rules(),
        map.start.unwrap(),
        stock(),
        1234,
    )
    .unwrap();
    let gate = run.logistics().unwrap().depot().flag;
    let home = run.network().flag(gate).unwrap().position;
    let corners = crate::assets::theme::gold_reference(&root).unwrap();
    for world in Resolution::ALL {
        let mut camera = Camera::at(run.world(), home).with_resolution(world);
        let mut scene = Renderer::with_resolution(run.world(), &gfx, world);
        let mut ui = Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), world);
        let mut scale = UiScale::Auto;
        for _ in 0..6 {
            ui.set_ui_scale(scale);
            assert_eq!(ui.theme_id(), "gold");
            let size = ui.size;
            let image = scene.draw_play(camera, 0, &run, &flags, &workers, &ui);
            if scale == UiScale::Auto || world.w == 1920 {
                capture(lang, world, &format!("desktop-{scale:?}"), image);
            }
            // Compare against a separately painted, unscaled Gold layer.
            let mut reference = Surface::new(size, 0);
            let mut opaque = Surface::new(size, 255);
            for layer in [&mut reference, &mut opaque] {
                let mut desk = paint::Desk {
                    dst: layer,
                    gfx: &gfx,
                    ui: &ui,
                };
                desk.sprite(&ui.mask, (0, 0));
                for (shape, p) in corners.iter().zip([
                    (12, 12),
                    (size.w - 60, 12),
                    (12, size.h - 124),
                    (size.w - 108, size.h - 124),
                ]) {
                    desk.sprite(shape, p);
                }
            }
            for y in 0..world.h {
                for x in 0..world.w {
                    let (u, v) = ui.layout.point((x, y));
                    let index = (v * size.w + u) as usize;
                    if reference[index] == opaque[index]
                        && (v < size.h - 40 || (u - size.w / 2).abs() > 118)
                    {
                        assert_eq!(
                            image[(y * world.w + x) as usize],
                            gfx.palette[reference[index] as usize],
                            "{world:?} {scale:?} {x} {y}"
                        );
                    }
                }
            }
            let aid = panel(size, 2).center();
            click(&mut ui, &run, &mut camera, &flags, aid);
            assert!(ui.aid_visible());
            click(&mut ui, &run, &mut camera, &flags, aid);
            assert!(!ui.aid_visible());
            ui.option_key(Key::F12);
            ui.fit_ui(false);
            let w = ui.desktop.front().unwrap();
            let button = w.rect(124, 57, 103, 23).center();
            click(&mut ui, &run, &mut camera, &flags, button);
            assert_eq!(ui.host_request(), Some(HostRequest::Language));
            let w = ui.desktop.front().unwrap();
            let p = ui.layout.screen(w.rect(40, 2, 100, 16).center());
            let edge = (world.w - 1, world.h - 1);
            for (p, left) in [(p, true), (edge, true), (edge, false)] {
                ui.input(&run, &mut camera, &flags, Some(p), left, false);
            }
            let area = ui.desktop.front().unwrap().area;
            assert!(ui.size.contains((area.0 + area.2 - 1, area.1 + area.3 - 1)));
            let p = ui.layout.screen(area.center());
            ui.input(&run, &mut camera, &flags, Some(p), false, true);
            ui.input(&run, &mut camera, &flags, Some(p), false, false);
            assert!(ui.desktop.stack.is_empty());
            let cursor = (world.w / 3, world.h / 3);
            ui.open_files(FileDialog::new(
                FileMode::Load,
                Default::default(),
                Interval::Off,
            ));
            ui.files_input(Some(cursor), false, false);
            assert_eq!(ui.world_mouse, Some(cursor));
            assert_eq!(ui.mouse, Some(ui.layout.point(cursor)));
            ui.files = None;
            ui.warp = Some(Warp::Ui((32, 63)));
            ui.reposition_pointer(|_| true);
            let restored = ui.layout.screen((32, 63));
            assert_eq!(ui.world_mouse, Some(restored));
            assert_eq!(ui.mouse, Some(ui.layout.point(restored)));
            ui.mouse = None;
            ui.fit_ui(false);
            scale = scale.next();
        }
    }
    let mut map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let mut mission = Replay::mission(
        &mut map.world,
        gfx.rules(),
        Mission::load(&root, 1).unwrap(),
        stock(),
        1234,
    )
    .unwrap();
    mission.initialize_reserve();
    for _ in 0..13 {
        if mission.campaign().unwrap().diary().is_some() {
            break;
        }
        mission.step();
    }
    assert!(mission.campaign().unwrap().diary().is_some());
    let mut ui =
        Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), Resolution::VGA);
    ui.set_ui_scale(UiScale::Auto);
    let mut scene = Renderer::with_resolution(mission.world(), &gfx, Resolution::VGA);
    capture(
        lang,
        Resolution::VGA,
        "diary",
        scene.draw_play(
            Camera::at(mission.world(), home),
            0,
            &mission,
            &flags,
            &workers,
            &ui,
        ),
    );
}

#[test]
#[ignore = "optional private Roman IV continuations"]
fn presentation_continuation() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let lang = Language::installed(&root);
    for (slot, var) in [
        (4, "S2_INPUT_SAVE"),
        (6, "S2_WATER_SAVE"),
        (7, "S2_SIEGE_SAVE"),
    ] {
        let Some(file) = std::env::var_os(var) else {
            continue;
        };
        let load = || Save::read(Path::new(&file)).unwrap();
        let save = load();
        let mut map = Map::load(&root.join(save.map())).unwrap();
        let gfx = Graphics::load(&root, map.set).unwrap();
        let flags = FlagSprites::load(&root, map.set).unwrap();
        let workers = Workers::load(&root, &gfx, &flags).unwrap();
        let mut base = Replay::mission(
            &mut map.world,
            gfx.rules(),
            save.mission_base(&root).unwrap().unwrap(),
            GoldStart::load(&root, Stock::Normal).unwrap(),
            1234,
        )
        .unwrap();
        base.initialize_reserve();
        let mut run = load().resume(&base).unwrap();
        let mut twin = load().resume(&base).unwrap();
        let world = Resolution::ALL[3];
        let mut scene = Renderer::with_resolution(run.world(), &gfx, world);
        let mut ui = Interface::with_resolution(
            InterfaceArt::for_player(&root, &gfx, lang, run.campaign()).unwrap(),
            world,
        );
        ui.set_ui_scale(UiScale::Auto);
        let l = run.logistics().unwrap();
        let mut camera =
            Camera::at_site(run.world(), run.network(), l.depot().position).with_resolution(world);
        let mut frame = |ui: &mut Interface, name: &str, camera: Camera| {
            ui.fit_ui(false);
            capture(
                lang,
                world,
                &format!("slot{slot}-{name}"),
                scene.draw_play(camera, 3, &run, &flags, &workers, ui),
            );
            ui.after_load();
        };
        use BuildingKind::*;
        let mut locations = vec![("hq", l.depot().position)];
        for (name, kinds) in [
            ("store", vec![Storehouse]),
            ("harbor", vec![Harbor]),
            ("military", vec![Barracks, Fortress, Guardhouse, Watchtower]),
            ("production", vec![Smelter, Sawmill]),
            ("catapult", vec![Catapult]),
        ] {
            if let Some(b) = l
                .buildings()
                .find(|b| b.stage == Stage::Ready && kinds.contains(&b.kind))
            {
                locations.push((name, b.position));
            }
        }
        let world_ref = run.world();
        if let Some(n) = (0..world_ref.height())
            .flat_map(|y| (0..world_ref.width()).map(move |x| Node { x, y }))
            .find(|&n| Aid::at(run.network(), n) == Some(Aid::Large))
        {
            locations.push(("construction", n));
        }
        for (name, n) in locations {
            ui.inspect(&run, n, ui.size.center());
            assert!(!ui.desktop.stack.is_empty(), "{name}");
            frame(
                &mut ui,
                name,
                Camera::at_site(run.world(), run.network(), n).with_resolution(world),
            );
        }
        if slot == 6 {
            for (view, name) in [
                (View::General, "statistics"),
                (View::Options, "settings"),
                (View::Transport, "transport"),
                (View::Military, "army"),
            ] {
                ui.desktop.toggle(view, &ui.art);
                frame(&mut ui, name, camera);
            }
            ui.map_key(Key::L, false, &run, &mut camera);
            frame(&mut ui, "minimap", camera);
            for (mode, name) in [(FileMode::Load, "load"), (FileMode::Save, "save")] {
                ui.open_files(FileDialog::new(mode, Default::default(), Interval::Off));
                frame(&mut ui, name, camera);
                ui.files = None;
            }
            ui.open_trade(&run, None, None);
            frame(&mut ui, "trade", camera);
            let c = run.campaign().unwrap();
            if !c.ships().is_empty() {
                let ship = (0..c.ships().len())
                    .find(|&i| c.moored(run.network(), l, i).is_some() && c.can_command_ship(i))
                    .unwrap_or(0);
                ui.open_vessel(&run, ship);
                frame(&mut ui, "ship", camera);
                ui.open_vessel(&run, ship);
                ui.route_action(
                    &run,
                    &mut camera,
                    trade::Control::Direct(trade::ShipPage::Load),
                );
                if ui
                    .desktop
                    .front()
                    .unwrap()
                    .trade
                    .as_ref()
                    .unwrap()
                    .captain
                    .as_ref()
                    .unwrap()
                    .page
                    == trade::ShipPage::Load
                {
                    frame(&mut ui, "manual-load", camera);
                }
            }
        }
        ui.option_key(Key::F12);
        ui.change_language(
            InterfaceArt::for_player(&root, &gfx, lang.other(), run.campaign()).unwrap(),
        );
        assert_eq!(ui.theme_id(), "gold");
        ui.set_ui_scale(UiScale::Smaller);
        for step in 0..64 {
            if step % 8 == 0 {
                scene.draw_play(camera, step, &run, &flags, &workers, &ui);
            }
            run.step();
            twin.step();
        }
        let snapshot = |r: &Replay| {
            Save::capture(r, save.map(), save.scenario())
                .unwrap()
                .encode()
                .unwrap()
        };
        let a = snapshot(&run);
        assert_eq!(a, snapshot(&twin));
        eprintln!(
            "slot {slot} tick {} continuation {:08x}",
            run.simulation().ticks(),
            crc32fast::hash(&a)
        );
    }
}

#[test]
#[ignore = "requires installed interface artwork"]
fn warm_management_panels_match_fresh_controls_and_coverage() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut map = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let gfx = Graphics::load(&root, map.set).unwrap();
    let flags = FlagSprites::load(&root, map.set).unwrap();
    let run = Replay::with_hq(
        &mut map.world,
        gfx.rules(),
        map.start.unwrap(),
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let size = Resolution::ALL[3];
    let mut ui = Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), size);
    for view in [View::Main, View::Goods, View::Tools, View::Military] {
        ui.desktop.toggle(view, &ui.art);
        let mut camera = Camera::at(run.world(), map.start.unwrap()).with_resolution(size);
        let area = ui.desktop.front().unwrap().area;
        let over = (area.0 + 25, area.1 + 34);
        for (point, down) in [
            (None, false),
            (Some(over), false),
            (Some(over), true),
            (None, false),
        ] {
            ui.input(&run, &mut camera, &flags, point, down, false);
            let win = ui.desktop.front().unwrap();
            let render = || {
                let mut layer = Surface::layer(size);
                ui.draw(&mut layer, &gfx, camera, &run, (&flags, None), || None);
                layer
            };
            let first = render();
            let warm = render();
            assert!(win.panel.take().is_some());
            let fresh = render();
            for frame in [first, warm] {
                assert!(frame[..] == fresh[..], "{view:?} pixels");
                assert!(frame.coverage == fresh.coverage, "{view:?} coverage");
            }
        }
        ui.desktop.stack.clear();
    }
}

#[test]
#[ignore = "installed Gold map and sprites, extended replay"]
fn zoom_scroll_and_restore_match_cold_pixels_and_headless_100k() {
    use crate::{
        logistics::{schedule_economy, ECONOMY_MAP},
        render::Zoom,
        sim::replay::save::Scenario,
    };
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut m = Map::load(&root.join(ECONOMY_MAP)).unwrap();
    let g = Graphics::load(&root, m.set).unwrap();
    let f = FlagSprites::load(&root, m.set).unwrap();
    let workers = Workers::load(&root, &g, &f).unwrap();
    let at = m.start.unwrap();
    let mut run = Replay::with_hq(
        &mut m.world,
        g.rules(),
        at,
        GoldStart::load(&root, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    schedule_economy(&mut run).unwrap();
    let snapshot = |r: &Replay| {
        Save::capture(r, ECONOMY_MAP, Scenario::Economy)
            .unwrap()
            .encode()
            .unwrap()
    };
    let mut twin = Save::decode(&snapshot(&run)).unwrap().resume(&run).unwrap();
    let size = Resolution::ALL[3];
    let mut ui = Interface::with_resolution(InterfaceArt::load(&root, &g).unwrap(), size);
    ui.set_ui_scale(UiScale::Large);
    let mut scene = Renderer::with_resolution(run.world(), &g, size);
    let mut camera = Camera::at(run.world(), at).with_resolution(size);
    for tick in 1..=100_000 {
        assert_eq!(run.step(), twin.step());
        if tick % 5000 != 0 {
            continue;
        }
        let z = Zoom::ALL[(tick / 5000) % 6];
        camera.zoom_at(run.world(), z, (407, 207));
        ui.toggle_aid();
        for (dx, dy) in [(0, 0), (1, -1), (-7, 13), (591, -479), (-585, 467)] {
            camera.pan_screen(run.world(), dx, dy);
            let step = (tick / 5000 + dx.unsigned_abs() as usize) % 16;
            scene.motion_substep(step as u8);
            let live = scene.draw_live_indexed(camera, step, &run, (&f, &workers), &ui, || None);
            let mut cold = Renderer::with_resolution(run.world(), &g, size);
            cold.motion_substep(step as u8);
            let fresh = cold.draw_play(camera, step, &run, &f, &workers, &ui);
            assert!(live.into_rgb() == fresh, "{tick} {z:?} {dx} {dy}");
        }
        let bytes = snapshot(&run);
        assert!(bytes == snapshot(&twin));
        if tick == 50_000 {
            run = Save::decode(&bytes).unwrap().resume(&run).unwrap();
            scene = Renderer::with_resolution(run.world(), &g, size);
            assert_eq!(scene.recent.bytes(), 0);
            let mut reference = Renderer::with_resolution(twin.world(), &g, size);
            for z in [z, z.step(z == Zoom::ALL[0]), z] {
                let view = camera.with_zoom(z);
                assert!(
                    scene.draw_play(view, 2, &run, &f, &workers, &ui)
                        == reference.draw_play(view, 2, &twin, &f, &workers, &ui)
                );
            }
        }
    }
    assert!(twin.checkpoint() == run.checkpoint());
    eprintln!(
        "100000 zoom replay CRC32 {:08x}",
        crc32fast::hash(&snapshot(&run))
    );
}

#[test]
#[ignore = "requires installed German Gold"]
fn zoom_wrapped_pixels_and_cache_plateau() {
    use crate::render::Zoom;
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let m = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let g = Graphics::load(&root, m.set).unwrap();
    let size = Resolution::ALL[3];
    let mut scene = Renderer::with_resolution(&m.world, &g, size);
    let mut c = Camera::at(&m.world, Node::default()).with_resolution(size);
    let mut hashes = Vec::new();
    let mut memory = None;
    for cycle in 0..5 {
        let mut current = Vec::new();
        for z in Zoom::ALL {
            c.zoom_at(&m.world, z, (701, 209));
            for (dx, dy) in [(0, 0), (-7, 9), (7, -9)] {
                c.pan_screen(&m.world, dx, dy);
                let pixels = scene.draw(c, 3, 7);
                current.push(crc32fast::hash(bytemuck::cast_slice(pixels)));
                if cycle == 0 {
                    let mut cold = Renderer::with_resolution(&m.world, &g, size);
                    assert!(cold.draw(c, 3, 7) == pixels, "{z:?} {dx} {dy}");
                }
            }
        }
        c.zoom_at(&m.world, Zoom::ORIGINAL, (701, 209));
        if cycle == 0 {
            hashes = current;
        } else {
            assert_eq!(hashes, current);
        }
        let now = scene.counters();
        assert_eq!(memory.get_or_insert(now), &now);
    }
}

#[test]
#[ignore = "optional private Roman IV review and installed Roman V frontier"]
fn zoom_review_series() {
    use crate::{logistics::campaign::Campaign, render::Zoom, sim::replay::Stamp};
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let size = Resolution::ALL[5];
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let series = |run: &Replay, set, locations: Vec<(&str, Node, Language)>| {
        let g = Graphics::load(&root, set).unwrap();
        let flags = FlagSprites::load(&root, set).unwrap();
        let workers = Workers::load(&root, &g, &flags).unwrap();
        let mut scene = Renderer::with_resolution(run.world(), &g, size);
        let before = run.checkpoint();
        for (name, node, lang) in locations {
            let mut ui = Interface::with_resolution(
                InterfaceArt::for_player(&root, &g, lang, run.campaign()).unwrap(),
                size,
            );
            ui.set_ui_scale(UiScale::Auto);
            let mut camera =
                Camera::at_site(run.world(), run.network(), node).with_resolution(size);
            match name {
                "aid" => ui.toggle_aid(),
                "windows" => ui.toggle_priorities(),
                "minimap" => {
                    ui.map_key(Key::L, false, run, &mut camera);
                }
                "trade" => ui.open_trade(run, None, None),
                _ => {}
            }
            ui.fit_ui(false);
            let reference = ui.size;
            for z in Zoom::ALL {
                camera = camera.with_zoom(z);
                let image = scene.draw_play(camera, 3, run, &flags, &workers, &ui);
                capture(
                    lang,
                    size,
                    &format!("zoom-{name}-{:03}", u16::from(z)),
                    image,
                );
                assert_eq!(ui.size, reference);
                assert_eq!(camera.selected(run.world(), run.network()), node);
                if name == "minimap" {
                    let area = ui.desktop.minimap.area(ui.desktop.front().unwrap());
                    let p = (area.0 + area.2 - 2, area.1 + 2);
                    let dest = minimap::Minimap::node(run.world(), area, p);
                    click(&mut ui, run, &mut camera, &flags, p);
                    assert_eq!(camera.selected(run.world(), run.network()), dest);
                    assert_eq!(camera.zoom(), z);
                    camera =
                        Camera::at_site(run.world(), run.network(), node).with_resolution(size);
                }
            }
        }
        assert!(before == run.checkpoint());
    };
    use Language::{De, En};
    let spec = Mission::load(&root, 5).unwrap();
    let mut m = Map::load(&root.join(spec.path())).unwrap();
    let rules = crate::world::WorldRules::load(&root).unwrap();
    let mut frontier = Campaign::display_frontier(&mut m.world, &rules, spec, stock.clone());
    let hq = frontier.logistics().unwrap().depot().position;
    let snapshot = Save::capture(
        &frontier,
        "scene.wld",
        crate::sim::replay::save::Scenario::Settlement,
    )
    .unwrap();
    let mut restored = snapshot.resume(&frontier).unwrap();
    for _ in 66..87 {
        assert_eq!(frontier.step(), restored.step());
    }
    assert!(restored.checkpoint() == frontier.checkpoint());
    assert!(frontier
        .campaign()
        .unwrap()
        .projectiles(87)
        .next()
        .is_some());
    series(&frontier, m.set, vec![("siege", hq, De)]);
    let mut m = Map::load(&root.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let mut run =
        Replay::with_hq(&mut m.world, &rules, m.start.unwrap(), stock.clone(), 1234).unwrap();
    let flag = run.logistics().unwrap().depot().flag;
    for edit in [Edit::Begin(flag, Kind::Land), Edit::Step(Direction::East)] {
        run.schedule(
            Stamp {
                tick: run.simulation().ticks() + 1,
                sequence: 0,
            },
            build(edit),
        )
        .unwrap();
        assert!(matches!(
            run.step()[0].outcome,
            crate::sim::replay::Outcome::Build(Ok(_))
        ));
    }
    series(
        &run,
        m.set,
        vec![("road", run.network().draft().unwrap().tip(), En)],
    );
    let Some(path) = std::env::var_os("S2_SIEGE_SAVE") else {
        return;
    };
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
    let run = save.resume(&base).unwrap();
    let l = run.logistics().unwrap();
    let home = l.depot().position;
    let c = run.campaign().unwrap();
    let ship = c.ships()[0].position();
    let harbor = l
        .buildings()
        .find(|b| b.kind == BuildingKind::Harbor)
        .unwrap()
        .position;
    let w = run.world();
    let mountain = (0..w.height())
        .flat_map(|y| (0..w.width()).map(move |x| Node { x, y }))
        .filter(|&n| c.seen(n))
        .max_by_key(|&n| w.elevation(n))
        .unwrap();
    series(
        &run,
        m.set,
        vec![
            ("dense", home, De),
            ("windows", home, En),
            ("minimap", home, De),
            ("aid", home, De),
            ("coast", harbor, De),
            ("ship", ship, En),
            ("trade", harbor, En),
            ("mountain", mountain, De),
        ],
    );
}

mod visual;
