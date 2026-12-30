//! Matched captures and cold versus live cache checks. Captures are opt-in.
use super::*;

#[test]
fn construction_cells_follow_both_gold_orders() {
    use crate::assets::visual::construction::SLOTS;
    use Aid::*;
    let sites = [Flag, Small, Medium, Large, Mine, Harbor];
    assert_eq!(sites.map(Aid::slot), SLOTS[..6]);
    assert_eq!(sites.map(Aid::cursor), SLOTS[6..12]);
    assert_eq!(&SLOTS[12..], &[20, 21, 22, 60, 61, 62, 63, 64, 65, 66, 67]);
    let visuals = cozy();
    let kit = visuals.hud.as_ref().unwrap().construction.as_ref().unwrap();
    for (zoom, side) in Zoom::ALL.into_iter().zip([10, 20, 30, 40, 60, 80]) {
        assert!(kit.marker(23, zoom).is_none());
        for slot in SLOTS {
            let cell = kit.marker(slot, zoom).unwrap();
            assert_eq!(cell.w, side);
            assert_eq!(cell.anchor, [side as i32 / 2, side as i32 * 7 / 10]);
            assert!(cell.pixels.iter().any(|&p| p != 0));
        }
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn free_play_construction_shows_each_human_nation() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let path = "DATA/MAPS4/KARTE12.WLD";
    let gfx = Graphics::load(&root, 0).unwrap();
    let flags = FlagSprites::load(&root, 0).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut galleries = std::collections::BTreeSet::new();
    for nation in 0..4 {
        let mut map = Map::load(&root.join(path)).unwrap();
        let mut config = FreeConfig::default();
        config.reset_roster(2);
        config.human = Some(1);
        config.leaders[1] = (0..12)
            .find(|&cast| workers.national(&flags, cast).nation == nation)
            .unwrap();
        config.leaders[0] = (config.leaders[1] + 1) % 12;
        let run = Replay::mission(
            &mut map.world,
            gfx.rules(),
            config.mission(&root, path).unwrap(),
            stock.clone(),
            1234,
        )
        .unwrap();
        let before = run.checkpoint();
        let art = InterfaceArt::for_player(&root, &gfx, Language::En, run.campaign()).unwrap();
        // Distinct map thumbnails could also produce four different galleries.
        // Check the installed icon list selected for the human's leader.
        let expected = [None, Some("VIK_ICON"), Some("JAP_ICON"), Some("AFR_ICON")];
        assert_eq!(
            art.construction_icons.as_ref().map(|icons| icons.source),
            expected[nation]
        );
        let size = Resolution::VGA;
        let mut ui = Interface::with_resolution(art, size);
        let w = run.world();
        let node = (0..w.height())
            .flat_map(|y| (0..w.width()).map(move |x| Node { x, y }))
            .find(|&n| Aid::at(run.network(), n) == Some(Aid::Large))
            .unwrap();
        let cam = Camera::at_site(w, run.network(), node).with_resolution(size);
        ui.inspect(&run, node, (320, 240));
        let menu = ui.menu().unwrap();
        let mut renderer = Renderer::with_resolution(w, &gfx, size);
        let pixels = renderer.draw_play(cam, 0, &run, &flags, &workers, &ui);
        let mut gallery = Vec::new();
        for b in &menu.buttons {
            if let Icon::House(id) = b.icon {
                assert!(
                    ui.art.construction_icon(nation, id).is_some(),
                    "nation {nation}, picture {id}"
                );
                let Rect(x, y, width, height) = ui.layout.physical(menu.absolute(b.rect));
                for row in y..y + height {
                    let start = (row * size.w + x) as usize;
                    gallery.extend_from_slice(&pixels[start..start + width as usize]);
                }
            }
        }
        assert!(
            !gallery.is_empty() && galleries.insert(gallery),
            "nation {nation}"
        );
        assert!(run.checkpoint() == before);
    }
}

#[test]
#[ignore = "installed Adventure Island and optional developed Roman IV copy"]
fn visual_construction() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let rules = crate::world::WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let visuals = cozy();
    let path = "DATA/MAPS4/KARTE12.WLD";
    let mut m = Map::load(&root.join(path)).unwrap();
    let mut f = FreeConfig::default();
    f.reset_roster(2);
    f.leaders[0] = 6;
    let mut island = Replay::mission(
        &mut m.world,
        &rules,
        f.mission(&root, path).unwrap(),
        stock.clone(),
        1234,
    )
    .unwrap();
    let home = island.logistics().unwrap().depot();
    let hq = home.position;
    let gate = home.flag;
    review(&root, &visuals, &island, hq, "japan");
    for (tick, edit) in [
        (1, Edit::Begin(gate, Kind::Land)),
        (2, Edit::Step(Direction::East)),
    ] {
        island
            .schedule(Stamp { tick, sequence: 0 }, build(edit))
            .unwrap();
        island.step();
    }
    let tip = island.network().draft().unwrap().tip();
    review(&root, &visuals, &island, tip, "draft");
    if let Some(file) = std::env::var_os("S2_SIEGE_SAVE") {
        let save = Save::read(Path::new(&file)).unwrap();
        assert_eq!(save.map(), "DATA/MAPS/MISS203.WLD");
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
        review(
            &root,
            &visuals,
            &run,
            run.logistics().unwrap().depot().position,
            "roman",
        );
        let harbor = Node { x: 8, y: 36 };
        assert_eq!(
            run.logistics().unwrap().building_at(harbor).unwrap().kind,
            BuildingKind::Harbor
        );
        review(&root, &visuals, &run, harbor, "harbor");
    }
}

fn review(root: &Path, cozy: &Visuals, run: &Replay, at: Node, name: &str) {
    let before = run.checkpoint();
    let flags = FlagSprites::load(root, 0).unwrap();
    let size = Resolution::ALL[3];
    for (profile, visuals) in [("gold", Visuals::default()), ("cozy", cozy.clone())] {
        let gfx = Graphics::load(root, 0).unwrap().with_visuals(&visuals);
        let workers = Workers::load(root, &gfx, &flags).unwrap();
        let lang = if name == "japan" {
            Language::En
        } else {
            Language::De
        };
        let mut ui = Interface::with_resolution(
            InterfaceArt::for_player(root, &gfx, lang, run.campaign()).unwrap(),
            size,
        );
        let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
        let mut cam = Camera::at_site(run.world(), run.network(), at).with_resolution(size);
        for zoom in Zoom::ALL {
            cam = cam.with_zoom(zoom);
            let point = (size.w / 2 + 57, size.h / 2 + 2);
            ui.input(run, &mut cam, &flags, Some(point), false, false);
            for aid in [false, true] {
                if ui.aid_visible() != aid {
                    ui.toggle_aid();
                }
                let id = format!("{profile}-{name}-{}-{aid}", u16::from(zoom));
                let rgb = scene.draw_live(cam, 0, run, (&flags, &workers), &ui, || None);
                eprintln!(
                    "frame {id} {:08x} {at:?}",
                    crc32fast::hash(bytemuck::cast_slice(rgb))
                );
                if matches!(u16::from(zoom), 100 | 200) && profile == "cozy" {
                    capture(lang, size, &id, rgb);
                }
                let mut cold = Renderer::with_resolution(run.world(), &gfx, size);
                assert!(
                    rgb == cold.draw_play(cam, 0, run, &flags, &workers, &ui),
                    "{id}"
                );
            }
            if zoom == Zoom::ORIGINAL
                && profile == "cozy"
                && name != "draft"
                && std::env::var_os("S2_UI_FRAMES").is_some()
            {
                // Include the buildable edge of the developed settlement
                // alongside occupied nodes and the busy roads at its centre.
                let mut comparison = cam;
                if name == "roman" {
                    comparison.pan(run.world(), -220, -158);
                }
                for (id, percent) in [("50", Some(50)), ("default", None), ("original", Some(100))]
                {
                    scene.helper_percent = percent;
                    capture(
                        lang,
                        size,
                        &format!("{name}-opacity-{id}"),
                        scene.draw_play(comparison, 0, run, &flags, &workers, &ui),
                    );
                }
                scene.helper_percent = None;
            }
        }
        if name == "roman" {
            cam = cam.with_zoom(Zoom::ORIGINAL);
            ui.toggle_aid();
            let mut timings = vec![];
            for i in 0..51 {
                cam.pan_screen(run.world(), if i % 2 == 0 { 3 } else { -3 }, 0);
                let start = std::time::Instant::now();
                std::hint::black_box(scene.draw_play(cam, 0, run, &flags, &workers, &ui));
                timings.push(start.elapsed());
            }
            timings.sort();
            eprintln!(
                "pan {profile} median {:?} p95 {:?}",
                timings[25], timings[48]
            );
        }
        if profile == "cozy" && matches!(name, "draft" | "japan") {
            let node = if name == "draft" {
                at
            } else {
                let w = run.world();
                (0..w.height())
                    .flat_map(|y| (0..w.width()).map(move |x| Node { x, y }))
                    .find(|&n| Aid::at(run.network(), n) == Some(Aid::Large))
                    .unwrap()
            };
            for scale in [UiScale::Smaller, UiScale::Largest] {
                ui.set_ui_scale(scale);
                let mut cam =
                    Camera::at_site(run.world(), run.network(), node).with_resolution(size);
                let p = cam.screen(run.world(), run.network(), node);
                ui.input(run, &mut cam, &flags, Some(p), false, false);
                if name == "japan" {
                    // With the full hover, toggling passive assistance must
                    // leave this node untouched, including translucent edges.
                    let crop = |pixels: &[u32]| {
                        let j = (p.1 - 28) * size.w + p.0 - 20;
                        pixels[j as usize..]
                            .chunks(size.w as usize)
                            .take(40)
                            .flat_map(|row| row[..40].iter().copied())
                            .collect::<Vec<_>>()
                    };
                    let on = crop(scene.draw_live(cam, 0, run, (&flags, &workers), &ui, || None));
                    ui.toggle_aid();
                    let off = crop(scene.draw_live(cam, 0, run, (&flags, &workers), &ui, || None));
                    assert!(on == off);
                    ui.toggle_aid();
                    ui.input(run, &mut cam, &flags, Some((p.0 + 56, p.1)), false, false);
                    let live = scene.draw_live(cam, 0, run, (&flags, &workers), &ui, || None);
                    let mut cold = Renderer::with_resolution(run.world(), &gfx, size);
                    assert!(live == cold.draw_play(cam, 0, run, &flags, &workers, &ui));
                }
                ui.inspect(run, node, ui.layout.point(p));
                let menu = ui.menu().unwrap();
                let button = menu
                    .buttons
                    .iter()
                    .find(|b| matches!(b.icon, Icon::Tab(49, _) | Icon::Io(92)))
                    .unwrap();
                let target = ui.layout.screen(menu.absolute(button.rect).center());
                for held in [false, true] {
                    assert!(ui
                        .input(run, &mut cam, &flags, Some(target), held, false)
                        .is_none());
                    let pixels = scene.draw_live(cam, 0, run, (&flags, &workers), &ui, || None);
                    capture(
                        lang,
                        size,
                        &format!("{name}-activity-{scale:?}-{held}"),
                        pixels,
                    );
                }
                ui.cancel_pointer();
                assert!(ui.dismiss());
            }
        }
        assert!(run.checkpoint() == before);
    }
}

#[test]
#[ignore = "installed Greenland and supplied Cozy pack"]
fn visual_construction_surfaces() {
    use crate::{
        render::Coverage,
        roads::Change,
        world::{Ground, Layer, World, WorldRules},
    };
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let gfx = Graphics::load(&root, 0).unwrap().with_visuals(&cozy());
    let flags = FlagSprites::load(&root, 0).unwrap();
    let size = Resolution::VGA;
    let mut world = World::new(16, 16).unwrap().with_fixture_owner(0).unwrap();
    world.plane_mut(Layer::Light).fill(64);
    // A fork on both map seams. Forward fields include paving and a
    // mountain override. A separate open-water lane tests actual edits.
    world.plane_mut(Layer::Roads)[0] = 0x40 | 1 | (2 << 2) | (1 << 4);
    world.plane_mut(Layer::Roads)[16] = 0x42;
    world.plane_mut(Layer::Right)[16] = 0x40;
    world.plane_mut(Layer::Roads)[15] = 0x41;
    world.plane_mut(Layer::Height)[15] = 3;
    for layer in [Layer::Lower, Layer::Right] {
        world.plane_mut(layer)[7 * 16..10 * 16].fill(5);
    }
    let lane = 8 * 16;
    for x in [0, 4] {
        world.plane_mut(Layer::Lower)[lane + x] = 0;
    }
    let mut rules = WorldRules::uniform_fixture(Ground::Meadow);
    rules.grounds[5] = Ground::Water;
    let mut net = Network::new(&world, &rules);
    let at = Node { x: 0, y: 8 };
    let Change::Placed(from) = net.apply(0, Edit::Place(at)).unwrap() else {
        panic!()
    };
    net.apply(0, Edit::Place(Node { x: 4, y: 8 })).unwrap();
    let mut scene = Renderer::with_resolution(&world, &gfx, size);
    let camera = Camera::at(&world, Node { x: 2, y: 8 }).with_resolution(size);
    let draw = |scene: &mut Renderer, net: &Network| {
        crc32fast::hash(bytemuck::cast_slice(
            scene.draw_roads(camera, 0, 0, net, &flags),
        ))
    };
    let idle = draw(&mut scene, &net);
    net.apply(0, Edit::Begin(from, Kind::Water)).unwrap();
    net.apply(0, Edit::Step(Direction::East)).unwrap();
    assert_ne!(idle, draw(&mut scene, &net));
    net.apply(0, Edit::Cancel).unwrap();
    assert_eq!(idle, draw(&mut scene, &net));
    net.apply(0, Edit::Begin(from, Kind::Water)).unwrap();
    for _ in 0..3 {
        net.apply(0, Edit::Step(Direction::East)).unwrap();
    }
    let Change::Built { road, .. } = net.apply(0, Edit::Step(Direction::East)).unwrap() else {
        panic!()
    };
    assert_ne!(idle, draw(&mut scene, &net));
    for zoom in Zoom::ALL {
        for (name, site) in [("fork", Node::default()), ("water", Node { x: 2, y: 8 })] {
            let mut cam = Camera::at(&world, site)
                .with_resolution(size)
                .with_zoom(zoom);
            for shift in [0, 7, -7] {
                cam.pan_screen(&world, shift, -shift);
                let mut cold = Renderer::with_resolution(&world, &gfx, size);
                let live = scene.draw_roads(cam, 0, 0, &net, &flags);
                assert!(
                    live == cold.draw_roads(cam, 0, 0, &net, &flags),
                    "{zoom:?} {site:?} {shift}"
                );
                if shift == 0 && zoom == Zoom::ALL[5] {
                    capture(Language::De, size, name, live);
                }
            }
        }
    }
    net.apply(0, Edit::RemoveRoad(road)).unwrap();
    assert_eq!(draw(&mut scene, &net), idle);
    scene.set_coverage(Coverage::Infrastructure, Some(&flags), None, None);
    scene.draw_roads(Camera::at(&world, Node::default()), 0, 0, &net, &flags);
    let mut report = vec![];
    scene.write_coverage(&mut report).unwrap();
    let report = String::from_utf8(report).unwrap();
    for id in [1, 2, 11] {
        assert!(report
            .lines()
            .any(|l| l.contains(&format!(",road.{id}.strip.1x,")) && l.ends_with(",true,,")));
    }
}
