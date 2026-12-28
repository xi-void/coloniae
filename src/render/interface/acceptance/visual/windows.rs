//! Exercise the live desktop. Optional captures use the same phase and
//! coordinates in both profiles and never enter the source tree.
use super::*;

#[test]
#[ignore = "installed Roman IV, optional private siege save"]
fn visual_sakura_windows() {
    review_windows(Review::Windows);
}

#[test]
#[ignore = "installed Roman IV, optional private siege save for Harbor 8,36"]
fn visual_sakura_window_icons() {
    review_windows(Review::Icons);
}

enum Review {
    Windows,
    Inventory,
    Icons,
}

fn review_windows(review_set: Review) {
    use crate::logistics::{mail::Mailbox, Logistics};
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let path = "DATA/MAPS/MISS203.WLD";
    let rules = crate::world::WorldRules::load(&root).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut m = Map::load(&root.join(path)).unwrap();
    let run = if let Some(file) = std::env::var_os("S2_SIEGE_SAVE") {
        let save = Save::read(Path::new(&file)).unwrap();
        assert_eq!(save.map(), path);
        let base = Replay::mission(
            &mut m.world,
            &rules,
            save.mission_base(&root).unwrap().unwrap(),
            stock,
            1234,
        )
        .unwrap();
        save.resume(&base).unwrap()
    } else {
        let (net, mut l) = Logistics::found(&mut m.world, &rules, m.start.unwrap(), stock).unwrap();
        l.mailbox = Mailbox::fixture(Node { x: 4, y: 7 });
        Replay::prepared(net, l, 1234)
    };
    let before = run.checkpoint();
    let home = run.logistics().unwrap().depot().position;
    let flags = FlagSprites::load(&root, m.set).unwrap();
    for (profile, visuals) in [("gold", Visuals::default()), ("cozy", cozy())] {
        let gfx = Graphics::load(&root, m.set).unwrap().with_visuals(&visuals);
        let workers = Workers::load(&root, &gfx, &flags).unwrap();
        let double = Resolution { w: 1280, h: 960 };
        let icons = [Resolution::VGA, double].map(|size| {
            [Language::En, Language::De].map(|lang| (size, UiScale::Auto, Zoom::ORIGINAL, lang))
        });
        let standard = [
            (
                Resolution::ALL[3],
                UiScale::Auto,
                Zoom::ORIGINAL,
                Language::En,
            ),
            (
                Resolution::ALL[6],
                UiScale::Auto,
                Zoom::ALL[4],
                Language::De,
            ),
        ];
        let cases = match review_set {
            Review::Icons => icons.as_flattened(),
            _ => &standard[..],
        };
        for &(size, scale, zoom, lang) in cases {
            let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
            let cam = Camera::at_site(run.world(), run.network(), home)
                .with_resolution(size)
                .with_zoom(zoom);
            let mut camera = cam;
            let mut ui = Interface::with_resolution(
                InterfaceArt::for_player(&root, &gfx, lang, run.campaign()).unwrap(),
                size,
            );
            ui.set_ui_scale(scale);
            ui.set_rate(1);
            let mut review = |ui: &Interface, camera: Camera, name: &str| {
                let rgb = scene.draw_play(camera, 0, &run, &flags, &workers, ui);
                if profile == "cozy" && matches!(review_set, Review::Icons) {
                    if let Some(win) = ui.desktop.front().filter(|w| w.view == View::Goods) {
                        // Caption outlines used to overwrite the top border.
                        // Check the final pixels after scaled text is composited.
                        for row in 0..win.group().rows().len() {
                            let bar = win.bar(row);
                            let edge = bar.offset(1, 0, bar.2 - 2, 1);
                            let Rect(x, y, w, h) = ui.layout.physical(edge);
                            for line in y..y + h {
                                let start = (line * size.w + x) as usize;
                                let strip = &rgb[start..start + w as usize];
                                assert!(
                                    strip.iter().all(|&p| p == strip[0]),
                                    "{lang:?} {name} row {row}"
                                );
                            }
                        }
                    }
                }
                capture(lang, size, &format!("{profile}-{name}"), rgb);
                eprintln!(
                    "{profile} {size:?} {name} {:08x}",
                    crc32fast::hash(bytemuck::cast_slice(rgb))
                );
            };
            if matches!(review_set, Review::Icons) {
                assert_eq!(ui.size, Resolution::VGA);
                if profile == "cozy" {
                    // Only the campaign lock and fleet compass, landing and
                    // recall have an installed IO icon in this matrix.
                    ui.art.icons.retain(|&id, _| matches!(id, 163..=170 | 195));
                    ui.art.sprites.remove("iocon_012");
                }
                icon_windows(&mut ui, &run, &flags, cam, review);
                if profile == "cozy" && lang == Language::En {
                    expedition_button(&mut ui, &run, &gfx, &flags, cam);
                }
                continue;
            }
            if matches!(review_set, Review::Inventory) {
                inventory_windows(&mut ui, &run, &flags, cam, review);
                continue;
            }
            let sample = |ui: &mut Interface, camera: &mut Camera, p, left, right| {
                assert!(ui
                    .input(&run, camera, &flags, Some(p), left, right)
                    .is_none());
            };
            ui.toggle_main();
            let width = ui.size.w;
            let set_pos = |ui: &mut Interface, x, y| {
                let Some(Pane::Settings(w)) = ui.desktop.stack.last_mut() else {
                    panic!()
                };
                w.area.0 = x;
                w.area.1 = y;
            };
            set_pos(&mut ui, 54, 34);
            ui.post_key(Key::N, false, &run, &mut camera);
            set_pos(&mut ui, width - 295, 32);
            let mail = run.logistics().unwrap().mailbox();
            for _ in 0..mail.letters.len() {
                if ui.desktop.post.current(mail).unwrap().0.at.is_some() {
                    break;
                }
                ui.post_action(mail::PostAction::Previous, &run, &mut camera, false);
            }
            assert!(ui.desktop.post.current(mail).unwrap().0.at.is_some());
            let go = ui
                .layout
                .screen(ui.desktop.front().unwrap().rect(189, 240, 24, 24).center());
            for (name, left) in [("hover", false), ("hold", true), ("go", false)] {
                sample(&mut ui, &mut camera, go, left, false);
                let action = settings::Part::PostButton(mail::PostAction::Go);
                assert_eq!(
                    ui.desktop.state(View::Post, action),
                    (left, name == "hover")
                );
                review(&ui, camera, name);
            }
            assert_ne!(camera, cam);
            camera = cam;
            let p = (size.w / 2 - 12, size.h / 2 + 20);
            sample(&mut ui, &mut camera, p, false, false);
            review(&ui, camera, "pair");
            while ui.dismiss() {}
            let p = (size.w * 7 / 10, size.h * 6 / 10);
            for (name, left, right, point) in [
                ("idle", false, false, p),
                ("left", true, false, p),
                ("scroll", false, true, p),
                ("drag", false, true, (p.0 + 9, p.1 - 5)),
                ("restored", false, false, p),
            ] {
                sample(&mut ui, &mut camera, point, left, right);
                ui.fit_ui(false);
                ui.reposition_pointer(|_| true);
                review(&ui, camera, name);
            }
            let mut expected = cam;
            expected.pan_screen(run.world(), 27, -15);
            assert_eq!(camera, expected);
            while ui.dismiss() {}
            ui.desktop.toggle(View::Military, &ui.art);
            set_pos(&mut ui, 30, 30);
            ui.inspect(&run, home, (width / 2, ui.size.h / 2));
            review(&ui, cam, "context");
            ui.open_files(FileDialog::new(
                FileMode::Save,
                Default::default(),
                Interval::Off,
            ));
            ui.files_input(Some(p), false, false);
            review(&ui, cam, "files");
            if profile == "cozy" {
                if size == ui.size {
                    // A selected interval must lose its hover edge when
                    // the keyboard takes focus, even with a stationary hand.
                    let r = ui
                        .files
                        .as_ref()
                        .unwrap()
                        .rect(files::Part::Interval(Interval::Off));
                    let edge = |ui: &Interface| {
                        let mut dst = Surface::new(size, 0);
                        ui.draw(&mut dst, &gfx, cam, &run, (&flags, None), || None);
                        dst.ink[((r.1 + 1) * size.w + r.center().0) as usize]
                    };
                    let passive = edge(&ui);
                    ui.files_input(Some(r.center()), false, false);
                    assert_ne!(edge(&ui), passive);
                    ui.files.as_mut().unwrap().select(0);
                    assert_eq!(edge(&ui), passive);
                    ui.files_input(Some(p), false, false);
                }
                ui.files.as_mut().unwrap().waiting = true;
                review(&ui, cam, "wait");
                ui.files = None;
                while ui.dismiss() {}
                ui.toggle_main();
                let roll = ui.desktop.front().unwrap().rect(173, 1, 16, 16).center();
                click(&mut ui, &run, &mut camera, &flags, roll);
                assert!(ui.desktop.front().unwrap().folded);
                review(&ui, cam, "fold");
                ui.dismiss();
                if lang == Language::De {
                    ui.set_ui_scale(UiScale::Large);
                    ui.toggle_main();
                    ui.desktop.toggle(View::Tools, &ui.art);
                    ui.fit_ui(false);
                    ui.change_language(
                        InterfaceArt::for_player(&root, &gfx, Language::En, run.campaign())
                            .unwrap(),
                    );
                    ui.fit_ui(false);
                    review(&ui, cam, "stack");
                    assert_eq!(cam.zoom(), zoom);
                }
                if lang == Language::En {
                    for view in [
                        View::Options,
                        View::Quit,
                        View::Midi,
                        View::Document(0),
                        View::General,
                        View::Production,
                        View::Inventory,
                        View::Productivity,
                        View::Buildings,
                        View::Goods,
                        View::Transport,
                        View::Tools,
                        View::Help(0),
                        View::Map,
                        View::Fleet,
                    ] {
                        match view {
                            View::Map => ui.toggle_map(&run),
                            View::Fleet => ui.open_register(&run, 0),
                            _ => ui.desktop.toggle(view, &ui.art),
                        }
                        ui.fit_ui(false);
                        review(&ui, cam, &format!("{view:?}"));
                        if view == View::Options {
                            // The bar must change with the host volume, even
                            // at a fixed tick. Restore it for the cold match.
                            let original = ui.audio();
                            let pixels = |ui: &Interface| {
                                let mut dst = Surface::new(size, 0);
                                ui.draw(&mut dst, &gfx, cam, &run, (&flags, None), || None);
                                dst.ink
                            };
                            let full = pixels(&ui);
                            ui.set_audio(AudioSettings {
                                music_volume: 0,
                                ..original
                            });
                            assert!(full != pixels(&ui));
                            ui.set_audio(original);
                            assert!(full == pixels(&ui));
                        }
                        assert!(ui.dismiss());
                    }
                    if run.campaign().is_some_and(|c| !c.ships().is_empty()) {
                        ui.open_vessel(&run, 0);
                        review(&ui, cam, "vessel");
                        while ui.dismiss() {}
                        ui.open_trade(&run, None, None);
                        ui.fit_ui(false);
                        review(&ui, cam, "trade");
                    }
                }
            }
        }
    }
    assert!(run.checkpoint() == before);
}

#[test]
#[ignore = "installed Roman IV and Sakura pack"]
fn visual_sakura_cursor_roles_and_capture() {
    use crate::assets::theme::Ornament::*;
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut m = Map::load(&root.join("DATA/MAPS/MISS203.WLD")).unwrap();
    let gfx = Graphics::load(&root, m.set).unwrap().with_visuals(&cozy());
    let flags = FlagSprites::load(&root, m.set).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut run =
        Replay::with_hq(&mut m.world, gfx.rules(), m.start.unwrap(), stock, 1234).unwrap();
    let home = run.logistics().unwrap().depot();
    let gate = home.flag;
    let size = Resolution::ALL[6];
    let mut camera =
        Camera::at_site(run.world(), run.network(), home.position).with_resolution(size);
    let mut ui = Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), size);
    ui.set_ui_scale(UiScale::Large);
    let p = (913, 391);
    let moved = (950, 340);
    let sample = |ui: &mut Interface, camera: &mut Camera, run: &Replay, p, left, right| {
        ui.input(run, camera, &flags, Some(p), left, right);
        ui.cursor(run.network(), None).unwrap()
    };
    let cursor_pixels = |ui: &Interface, run: &Replay| {
        let (role, point) = ui.cursor(run.network(), None).unwrap();
        let mut layer = Surface::world(size, Some(crate::assets::visual::shadow()));
        let (source, image) = ui.sakura.as_ref().unwrap().cursor(role).unwrap();
        sakura::draw(&mut layer, source, image, point);
        layer.ink
    };
    assert_eq!(
        sample(&mut ui, &mut camera, &run, p, false, false),
        (Pointer, p)
    );
    let idle = cursor_pixels(&ui, &run);
    assert!(idle[(p.1 * size.w + p.0) as usize] >> 24 > 128);
    ui.toggle_main();
    let target = ui
        .layout
        .screen(ui.desktop.front().unwrap().rect(12, 22, 54, 44).center());
    sample(&mut ui, &mut camera, &run, target, false, false);
    let over = cursor_pixels(&ui, &run);
    for _ in 0..2 {
        assert_eq!(
            sample(&mut ui, &mut camera, &run, target, true, false),
            (Pressed, target)
        );
        assert!(over == cursor_pixels(&ui, &run));
    }
    // A window dismissal is never a pan. Capture is lost on cancellation.
    assert_eq!(
        sample(&mut ui, &mut camera, &run, target, false, true).0,
        Pointer
    );
    assert!(ui.scroll.is_none() && ui.desktop.stack.is_empty());
    ui.cancel_pointer();
    assert_eq!(
        sample(&mut ui, &mut camera, &run, p, false, true),
        (Scroll, p)
    );
    let pan = cursor_pixels(&ui, &run);
    assert!(pan != idle && pan[(p.1 * size.w + p.0) as usize] >> 24 > 128);
    assert_eq!(
        sample(&mut ui, &mut camera, &run, moved, false, true),
        (Scroll, p)
    );
    assert!(pan == cursor_pixels(&ui, &run));
    // The logical UI cell covers several world pixels at this scale.
    // Release must not round the physical anchor to the cell center.
    assert_ne!(ui.layout.screen(ui.layout.point(p)), p);
    sample(&mut ui, &mut camera, &run, moved, false, false);
    ui.reposition_pointer(|point| {
        assert_eq!(point, p);
        true
    });
    assert_eq!(ui.cursor(run.network(), None), Some((Pointer, p)));
    ui.reposition_pointer(|_| panic!("duplicate scroll restoration"));
    assert_eq!(
        sample(&mut ui, &mut camera, &run, p, false, true),
        (Scroll, p)
    );
    ui.cancel_pointer();
    assert!(ui.cursor(run.network(), None).is_none());
    assert_eq!(
        sample(&mut ui, &mut camera, &run, p, false, false),
        (Pointer, p)
    );
    assert!(idle == cursor_pixels(&ui, &run));
    run.schedule(
        Stamp {
            tick: 1,
            sequence: 0,
        },
        build(Edit::Begin(gate, Kind::Land)),
    )
    .unwrap();
    run.step();
    assert!(run.network().draft().is_some());
    // A final position query can move over or away from a window
    // without an intervening input event. It must not move capture.
    ui.toggle_main();
    let field = (90, 120);
    assert_eq!(
        sample(&mut ui, &mut camera, &run, field, false, false),
        (Road, field)
    );
    assert_eq!(
        ui.cursor(run.network(), Some(target)),
        Some((Pointer, target))
    );
    assert_eq!(ui.cursor(run.network(), None), Some((Road, field)));
    assert_eq!(
        sample(&mut ui, &mut camera, &run, target, false, false),
        (Pointer, target)
    );
    assert_eq!(ui.cursor(run.network(), Some(field)), Some((Road, field)));
    ui.toggle_main();
    for (down, role, dy) in [(false, Road, 7), (true, RoadPressed, 6)] {
        assert_eq!(
            sample(&mut ui, &mut camera, &run, p, down, false),
            (role, p)
        );
        let (_, image) = ui.sakura.as_ref().unwrap().cursor(role).unwrap();
        assert_eq!(
            image.anchor,
            [10, dy].map(|n| (n * image.w as i32 + 16) / 32)
        );
        assert!(cursor_pixels(&ui, &run)[(p.1 * size.w + p.0) as usize] >> 24 > 0);
        let mut dst = Surface::new(size, 0);
        ui.draw(&mut dst, &gfx, camera, &run, (&flags, None), || None);
        assert!(dst.ink[(p.1 * size.w + p.0) as usize] >> 24 > 0);
    }
    ui.open_files(FileDialog::new(
        FileMode::Load,
        Default::default(),
        Interval::Off,
    ));
    ui.files_input(Some(p), true, true);
    ui.files.as_mut().unwrap().waiting = true;
    assert_eq!(ui.cursor(run.network(), None), Some((Wait, p)));
    let mut dst = Surface::new(size, 0);
    ui.draw(&mut dst, &gfx, camera, &run, (&flags, None), || None);
}

#[test]
#[ignore = "installed Roman V and Sakura pack"]
fn visual_sakura_watch_on_indexed_landscape() {
    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let spec = Mission::load(&root, 5).unwrap();
    let mut m = Map::load(&root.join(spec.path())).unwrap();
    let gfx = Graphics::load(&root, m.set).unwrap().with_visuals(&cozy());
    let flags = FlagSprites::load(&root, m.set).unwrap();
    let workers = Workers::load(&root, &gfx, &flags).unwrap();
    let run = crate::logistics::campaign::Campaign::display_frontier(
        &mut m.world,
        gfx.rules(),
        spec,
        GoldStart::load(&root, Stock::Normal).unwrap(),
    );
    let home = run.logistics().unwrap().depot().position;
    let size = Resolution::ALL[3];
    let cam = Camera::at_site(run.world(), run.network(), home).with_resolution(size);
    let mut ui = Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), size);
    // A cold desktop must accept the helpers even without a landscape pack.
    assert!(gfx.pack.is_none());
    let mut scene = Renderer::with_resolution(run.world(), &gfx, size);
    ui.toggle_aid();
    scene.draw_live(cam, 0, &run, (&flags, &workers), &ui, || None);
    assert!(scene.indexed.ink.iter().any(|&p| p != 0));
    ui.toggle_aid();
    scene.draw_live(cam, 0, &run, (&flags, &workers), &ui, || None);
    assert!(scene.indexed.ink.iter().all(|&p| p == 0));
    ui.inspect(&run, home, (300, 240));
    let Some(Pane::Context(menu)) = ui.desktop.stack.last_mut() else {
        panic!()
    };
    menu.change(&run, &ui.art, Page::Watch(0, 1));
    let area = menu.area;
    let mut dst = Surface::new(size, 0);
    ui.draw(&mut dst, &gfx, cam, &run, (&flags, Some(&workers)), || None);
    // Indexed terrain must clear the RGBA shell underneath the inset.
    let (x, y) = area.center();
    assert_eq!(dst.ink[(y * size.w + x) as usize], 0);
}

#[test]
#[ignore = "installed Roman IV, optional private siege save"]
fn visual_sakura_inventory() {
    review_windows(Review::Inventory);
}

fn inventory_windows(
    ui: &mut Interface,
    run: &Replay,
    flags: &FlagSprites,
    cam: Camera,
    mut review: impl FnMut(&Interface, Camera, &str),
) {
    use crate::logistics::{Job, Manage, Material, StockItem};
    use context::{Action, Page};

    fn check_cells(ui: &Interface, flag: FlagId, people: bool) {
        let m = ui.menu().unwrap();
        let cells = m
            .buttons
            .iter()
            .filter(|b| matches!(b.icon, context::Icon::Cell));
        let mut count = 0;
        for (i, b) in cells.enumerate() {
            let (item, tip) = if people {
                let key = ui.art.jobs[i].0;
                (StockItem::Worker(Job::ALL[key]), 120 + key)
            } else {
                (StockItem::Ware(Material::ALL[i]), i)
            };
            assert_eq!(b.tip, context::NAMES + tip);
            let order = Manage::Storage(flag, item, m.mode);
            assert!(
                m.hit(m.absolute(b.rect).center()) == Some(Action::Stay(Command::Manage(order)))
            );
            count += 1;
        }
        assert_eq!(count, if people { 30 } else { 31 });
    }

    let mut camera = cam;
    let home = run.logistics().unwrap().depot().position;
    let l = run.logistics().unwrap();
    let mail = l.mailbox();
    use BuildingKind::*;
    let mut cases = vec![("HQ".to_string(), home)];
    for kind in [
        Harbor,
        Storehouse,
        Farm,
        Guardhouse,
        Barracks,
        Watchtower,
        Fortress,
        IronMine,
        Metalworks,
        Bakery,
        DonkeyBreeder,
    ] {
        if let Some(b) = l
            .buildings()
            .filter(|b| b.kind == kind && b.stage == Stage::Ready)
            .min_by_key(|b| b.position != Node { x: 8, y: 36 })
        {
            cases.push((format!("{kind:?}"), b.position));
        }
    }
    if let Some(b) = l.buildings().find(|b| b.stage != Stage::Ready) {
        cases.push(("Site".into(), b.position));
    }
    for (name, node) in cases {
        while ui.dismiss() {}
        ui.inspect(run, node, (110, 240));
        let m = ui.menu().expect("visible player building");
        if let Some(depot) = l.depot_at(node) {
            assert!(m.page == Page::Stock(false));
            check_cells(ui, depot.flag, false);
        }
        review(ui, cam, &name);
        for suffix in ["people", "reserve"] {
            let Some(b) = ui
                .menu()
                .unwrap()
                .buttons
                .iter()
                .find(|b| matches!(b.action, Action::Page(Page::Stock(true) | Page::Reserve)))
            else {
                break;
            };
            let center = ui.menu().unwrap().absolute(b.rect).center();
            click(ui, run, &mut camera, flags, center);
            if suffix == "people" {
                assert!(ui.menu().unwrap().page == Page::Stock(true));
                check_cells(ui, l.depot_at(node).unwrap().flag, true);
            } else {
                assert!(ui.menu().unwrap().page == Page::Reserve);
            }
            review(ui, cam, &format!("{name}-{suffix}"));
        }
    }
    while ui.dismiss() {}
    ui.desktop.toggle(View::Inventory, &ui.art);
    let area = ui.desktop.front().unwrap().area;

    review(ui, cam, "global");
    click(
        ui,
        run,
        &mut camera,
        flags,
        area.offset(50, 323, 64, 32).center(),
    );
    assert_eq!(ui.desktop.front().unwrap().page, 1);
    review(ui, cam, "global-people");
    while ui.dismiss() {}
    ui.post_key(Key::N, false, run, &mut camera);

    for _ in 0..mail.letters.len() {
        if ui.desktop.post.current(mail).unwrap().0.notice == crate::logistics::mail::Notice::NoOre
        {
            review(ui, cam, "mine");
            if ui.sakura.is_some() {
                // Same notification and artwork, a taller caption.
                let text = ui.art.labels.get_mut(&481).unwrap();
                let original = text.clone();
                text.extend_from_slice(b"@...");
                review(ui, cam, "mine-long");
                ui.art.labels.insert(481, original);
            }
            break;
        }
        ui.post_action(mail::PostAction::Previous, run, &mut camera, false);
    }
}

#[test]
#[ignore = "installed Roman IV and external Cozy inventory"]
fn visual_sakura_storage_badges() {
    use crate::logistics::{Job, Manage, Policy, StockItem};
    use context::{Action, Page};

    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let m = Map::load(&root.join("DATA/MAPS/MISS203.WLD")).unwrap();
    let gfx = Graphics::load(&root, m.set).unwrap().with_visuals(&cozy());
    let flags = FlagSprites::load(&root, m.set).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let item = StockItem::Worker(Job::Geologist);
    for (size, scale) in [
        (Resolution::ALL[3], UiScale::Auto),
        (Resolution::ALL[3], UiScale::Smaller),
        (Resolution::ALL[6], UiScale::Large),
    ] {
        let mut world = Map::load(&root.join("DATA/MAPS/MISS203.WLD"))
            .unwrap()
            .world;
        let mut run = Replay::with_hq(
            &mut world,
            gfx.rules(),
            m.start.unwrap(),
            stock.clone(),
            1234,
        )
        .unwrap();
        let depot = run.logistics().unwrap().depot();
        let (home, flag) = (depot.position, depot.flag);
        let mut cam = Camera::at_site(run.world(), run.network(), home).with_resolution(size);
        let mut ui = Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), size);
        ui.set_ui_scale(scale);
        ui.inspect(&run, home, (100, 240));
        ui.fit_ui(false);
        let button = |ui: &Interface, action| {
            let menu = ui.menu().unwrap();
            let b = menu.buttons.iter().find(|b| b.action == action).unwrap();
            menu.absolute(b.rect).center()
        };
        let page = button(&ui, Action::Page(Page::Stock(true)));
        click(&mut ui, &run, &mut cam, &flags, page);
        let index = ui
            .art
            .jobs
            .iter()
            .position(|&(j, _)| j == Job::Geologist as usize)
            .unwrap();
        let (x, y) = context::stock_pos(index);
        let well = ui.menu().unwrap().area.offset(14 + x, 23 + y, 24, 24);
        let point = ui.layout.screen(well.center());
        let cell = ui.layout.physical(well);
        let draw = |ui: &Interface, run: &Replay, cam| {
            let mut dst = Surface::world(size, Some(crate::assets::visual::shadow()));
            ui.draw(&mut dst, &gfx, cam, run, (&flags, None), || None);
            dst.ink
        };
        for mode in [Policy::Export, Policy::Stop] {
            let target = button(&ui, Action::Mode(mode));
            click(&mut ui, &run, &mut cam, &flags, target);
            let order = ui.input(&run, &mut cam, &flags, Some(point), true, false);
            assert_eq!(
                order,
                Some(Command::Manage(Manage::Storage(flag, item, mode)))
            );
            assert_eq!(
                ui.input(&run, &mut cam, &flags, Some(point), false, false),
                None
            );
            ui.input(&run, &mut cam, &flags, None, false, false);
            let before = draw(&ui, &run, cam);
            run.schedule(
                Stamp {
                    tick: run.simulation().ticks() + 1,
                    sequence: 0,
                },
                order.unwrap(),
            )
            .unwrap();
            run.step();
            let after = draw(&ui, &run, cam);
            let mut changed = 0;
            for (i, (a, b)) in before.iter().zip(after).enumerate() {
                if *a == b {
                    continue;
                }
                let p = (i as i32 % size.w, i as i32 / size.w);
                if ui.layout.physical(ui.menu().unwrap().area).contains(p) {
                    assert!(cell.contains(p) && p.0 >= cell.center().0);
                    assert_eq!(p.1 < cell.center().1, mode == Policy::Stop);
                    changed += 1;
                }
            }
            assert!(changed > 0);
        }
        let management = run.logistics().unwrap().management();
        for policy in [Policy::Stop, Policy::Export] {
            assert!(management.policy(flag, item, policy));
        }
    }
}

fn icon_windows(
    ui: &mut Interface,
    run: &Replay,
    flags: &FlagSprites,
    mut cam: Camera,
    mut review: impl FnMut(&Interface, Camera, &str),
) {
    use crate::logistics::Policy;
    use context::{Action, Page};
    let fixed = cam;
    let mut draw = |ui: &Interface, name: &str| {
        let r = ui.desktop.stack.last().unwrap().area();
        assert!(r.0 >= 0 && r.1 >= 0 && r.0 + r.2 <= ui.size.w && r.1 + r.3 <= ui.size.h);
        review(ui, fixed, &format!("icons-{name}"));
    };
    for view in [
        View::Options,
        View::Document(0),
        View::Document(1),
        View::Quit,
        View::Midi,
        View::Cd,
        View::General,
        View::Production,
        View::Military,
        View::Tools,
        View::Transport,
        View::Goods,
        View::Inventory,
        View::Buildings,
        View::Fleet,
    ] {
        if view == View::Fleet {
            ui.open_register(run, 0);
        } else {
            ui.desktop.toggle(view, &ui.art);
        }
        ui.fit_ui(false);
        draw(ui, &format!("{view:?}"));
        match view {
            View::Options => {
                let initial = ui.audio();
                for (effects, track, name) in [
                    (false, 1, "fx-off"),
                    (false, 0, "mute"),
                    (true, 0, "music-off"),
                ] {
                    ui.set_audio(AudioSettings {
                        effects,
                        track,
                        ..initial
                    });
                    draw(ui, name);
                }
                ui.set_audio(initial);
            }
            View::Production => {
                let area = ui.desktop.front().unwrap().area;
                for i in [3, 11, 12] {
                    let previous = ui.desktop.graphs.products;
                    click(
                        ui,
                        run,
                        &mut cam,
                        flags,
                        area.offset(18 + i % 7 * 31, 193 + i / 7 * 35, 30, 30)
                            .center(),
                    );
                    assert_eq!(ui.desktop.graphs.products, previous ^ (1 << i));
                }
                draw(ui, "products");
                click(
                    ui,
                    run,
                    &mut cam,
                    flags,
                    area.offset(50, 264, 30, 28).center(),
                );
                assert_eq!(ui.desktop.graphs.products, 0);
            }
            View::General => {
                let area = ui.desktop.front().unwrap().area;
                for i in 0..8 {
                    click(
                        ui,
                        run,
                        &mut cam,
                        flags,
                        area.offset(18 + 27 * i, 250, 26, 30).center(),
                    );
                    assert_eq!(ui.desktop.graphs.metric, i as usize);
                }
                draw(ui, "victories");
            }
            View::Goods => {
                let area = ui.desktop.front().unwrap().area;
                for i in 1..6 {
                    click(
                        ui,
                        run,
                        &mut cam,
                        flags,
                        area.offset(11 + 34 * i, 21, 34, 34).center(),
                    );
                    assert_eq!(ui.desktop.front().unwrap().page, i as usize);
                    draw(ui, &format!("goods-{i}"));
                }
            }
            _ => {}
        }
        assert!(ui.dismiss());
    }
    let l = run.logistics().unwrap();
    let mut sites = vec![("HQ", l.depot().position)];
    if std::env::var_os("S2_SIEGE_SAVE").is_some() {
        let harbor = Node { x: 8, y: 36 };
        assert_eq!(l.building_at(harbor).unwrap().kind, BuildingKind::Harbor);
        sites.push(("Harbor", harbor));
        sites.push((
            "Storehouse",
            l.buildings()
                .find(|b| b.kind == BuildingKind::Storehouse && b.stage == Stage::Ready)
                .unwrap()
                .position,
        ));
    }
    for (name, site) in sites {
        ui.inspect(run, site, (110, 240));
        ui.fit_ui(false);
        draw(ui, name);
        for (action, suffix) in [
            (Action::Mode(Policy::Stop), "stop"),
            (Action::Page(Page::Stock(true)), "people"),
            (Action::Page(Page::Reserve), "reserve"),
        ] {
            let menu = ui.menu().unwrap();
            let button = menu.buttons.iter().find(|b| b.action == action);
            if action == Action::Page(Page::Reserve) && site != l.depot().position {
                assert!(button.is_none(), "{name} has a reserve page");
                continue;
            }
            let b = button.unwrap_or_else(|| panic!("{name} missing {suffix} control"));
            click(ui, run, &mut cam, flags, menu.absolute(b.rect).center());
            assert!(ui.menu().unwrap().mode == Policy::Stop);
            if let Action::Page(page) = action {
                assert!(ui.menu().unwrap().page == page, "{name} {suffix}");
            }
            draw(ui, &format!("{name}-{suffix}"));
        }
        assert!(ui.dismiss());
    }
}

#[test]
#[ignore = "installed Roman IV and Cozy window icons"]
fn visual_sakura_icon_state() {
    use crate::logistics::PriorityGroup;
    use settings::Part;

    let root = PathBuf::from(std::env::var_os("S2_DATA").unwrap());
    let mut m = Map::load(&root.join("DATA/MAPS/MISS203.WLD")).unwrap();
    let gfx = Graphics::load(&root, m.set).unwrap().with_visuals(&cozy());
    let flags = FlagSprites::load(&root, m.set).unwrap();
    let stock = GoldStart::load(&root, Stock::Normal).unwrap();
    let mut run =
        Replay::with_hq(&mut m.world, gfx.rules(), m.start.unwrap(), stock, 1234).unwrap();
    let home = run.logistics().unwrap().depot().position;
    for size in [Resolution::VGA, Resolution { w: 1280, h: 960 }] {
        let mut cam = Camera::at_site(run.world(), run.network(), home).with_resolution(size);
        let mut ui = Interface::with_resolution(InterfaceArt::load(&root, &gfx).unwrap(), size);
        ui.set_ui_scale(UiScale::Auto);
        let rect = |ui: &Interface, key| {
            let mut found = None;
            ui.desktop
                .front()
                .unwrap()
                .buttons(&ui.art, |part, r, _, _| {
                    if part == key {
                        found = Some(r);
                    }
                });
            found.unwrap()
        };
        let draw = |ui: &Interface, run: &Replay, cam| {
            let mut dst = Surface::world(size, Some(crate::assets::visual::shadow()));
            ui.draw(&mut dst, &gfx, cam, run, (&flags, None), || None);
            dst.ink
        };
        let crop = |ui: &Interface, pixels: &[u32], r| {
            let Rect(x, y, w, h) = ui.layout.physical(r);
            let mut out = vec![];
            for row in y..y + h {
                let i = (row * size.w + x) as usize;
                out.extend_from_slice(&pixels[i..i + w as usize]);
            }
            out
        };
        let mut press = |ui: &mut Interface, run: &mut Replay, target| {
            let p = ui.layout.screen(rect(ui, target).center());
            assert!(ui
                .input(run, &mut cam, &flags, Some(p), true, false)
                .is_none());
            let cmd = ui
                .input(run, &mut cam, &flags, Some(p), false, false)
                .unwrap();
            ui.input(run, &mut cam, &flags, None, false, false);
            run.schedule(
                Stamp {
                    tick: run.simulation().ticks() + 1,
                    sequence: 0,
                },
                cmd,
            )
            .unwrap();
            run.step();
        };
        let fixed = Camera::at_site(run.world(), run.network(), home).with_resolution(size);
        ui.desktop.toggle(View::Transport, &ui.art);
        let initial = run.logistics().unwrap().transport_order();
        let pixels = draw(&ui, &run, fixed);
        // The translucent outside bevel picks up the shell pattern at
        // each zigzag position. Compare the entire picture inside it.
        let tab = |ui: &Interface, i| rect(ui, Part::Tab(i)).offset(2, 2, 26, 26);
        let sample = crop(&ui, &pixels, tab(&ui, 4));
        for (shift, to) in [(0, 0), (3, 13), (1, 12), (2, 13)] {
            press(&mut ui, &mut run, Part::Shift(shift));
            assert_eq!(ui.desktop.front().unwrap().page, to);
            assert_eq!(run.logistics().unwrap().transport_order()[to], initial[4]);
            let frame = draw(&ui, &run, fixed);
            assert!(sample == crop(&ui, &frame, tab(&ui, to)), "shift {shift}");
        }
        press(&mut ui, &mut run, Part::Reset);
        assert_eq!(run.logistics().unwrap().transport_order(), initial);
        assert!(ui.dismiss());
        for (view, rows) in [(View::Tools, 12), (View::Military, 7)] {
            ui.desktop.toggle(view, &ui.art);
            let normal = draw(&ui, &run, fixed);
            for up in [false, true] {
                for i in 0..rows {
                    let key = Part::Step(i, up);
                    for _ in 0..11 {
                        press(&mut ui, &mut run, key);
                    }
                    let l = run.logistics().unwrap();
                    let value = if view == View::Tools {
                        l.priorities().get(PriorityGroup::Tools.rows()[i]).unwrap()
                    } else {
                        l.management().military(i as u8)
                    };
                    assert_eq!(value, if up { 100 } else { 0 });
                }
                let limit = draw(&ui, &run, fixed);
                for i in 0..rows {
                    for side in [false, true] {
                        let r = rect(&ui, Part::Step(i, side));
                        assert!(
                            crop(&ui, &normal, r) == crop(&ui, &limit, r),
                            "{view:?} row {i}"
                        );
                    }
                }
            }
            press(&mut ui, &mut run, Part::Reset);
            assert!(ui.dismiss());
        }
    }
}

// Reuse the matched campaign state on an isolated branch of the replay.
// A new preparation disables the existing control on the next refresh.
fn expedition_button(
    ui: &mut Interface,
    run: &Replay,
    gfx: &Graphics,
    flags: &FlagSprites,
    mut cam: Camera,
) {
    use context::{Action, Icon, Shared};
    let Some(file) = std::env::var_os("S2_SIEGE_SAVE") else {
        return;
    };
    let mut copy = Save::read(Path::new(&file)).unwrap().resume(run).unwrap();
    let at = Node { x: 8, y: 36 };
    ui.cancel_pointer();
    ui.inspect(&copy, at, (110, 240));
    let button = |ui: &Interface| {
        let menu = ui.menu().unwrap();
        assert!(menu
            .buttons
            .iter()
            .any(|b| b.action == Action::RenameHarbor));
        let b = menu
            .buttons
            .iter()
            .find(|b| matches!(b.icon, Icon::Shared(Shared::Expedition)))
            .unwrap();
        (menu.absolute(b.rect), b.action.clone())
    };
    let (r, action) = button(ui);
    let command = Command::Campaign(Order::Expedition(at));
    assert!(action == Action::Stay(command.clone()));
    let pixels = |ui: &Interface, run: &Replay, camera| {
        let size = ui.layout.world;
        let mut dst = Surface::world(size, Some(crate::assets::visual::shadow()));
        ui.draw(&mut dst, gfx, camera, run, (flags, None), || None);
        let Rect(x, y, w, h) = ui.layout.physical(r.offset(2, 2, r.2 - 4, r.3 - 4));
        let mut pixels = vec![];
        for row in y..y + h {
            let start = (row * size.w + x) as usize;
            pixels.extend_from_slice(&dst.ink[start..start + w as usize]);
        }
        pixels
    };
    let enabled = pixels(ui, &copy, cam);
    let p = ui.layout.screen(r.center());
    assert_eq!(ui.input(&copy, &mut cam, flags, Some(p), true, false), None);
    assert_eq!(
        ui.input(&copy, &mut cam, flags, Some(p), false, false),
        Some(command.clone())
    );
    copy.schedule(
        Stamp {
            tick: copy.simulation().ticks() + 1,
            sequence: 0,
        },
        command,
    )
    .unwrap();
    copy.step();
    ui.refresh_windows(&copy);
    ui.cancel_pointer();
    assert!(button(ui).1 == Action::Disabled);
    let disabled = pixels(ui, &copy, cam);
    // Compare the entire icon, including bright sails at physical density.
    // Rounding can differ when a translucent edge is composited last.
    for (on, off) in enabled.into_iter().zip(disabled) {
        let expected = crate::assets::visual::shade(on, [3, 14, 39, 116]);
        for (a, b) in expected.to_be_bytes().into_iter().zip(off.to_be_bytes()) {
            assert!(
                a.abs_diff(b) <= 2,
                "{on:08x} -> {off:08x}, expected {expected:08x}"
            );
        }
    }
    click(ui, &copy, &mut cam, flags, r.center());
}
