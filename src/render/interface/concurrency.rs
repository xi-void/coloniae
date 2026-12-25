//! Exercise the real pointer dispatcher and installed controls. Fixtures
//! remain external. Only explicit commands are allowed to reach a replay.
use super::*;
use crate::{
    assets::{Graphics, Map, Workers},
    logistics::{schedule_timber, GoldStart, Manage, Stock},
    render::Renderer,
    sim::replay::{save::Save, Stamp},
};
use std::path::PathBuf;

fn root() -> PathBuf {
    std::env::var_os("S2_DATA").unwrap().into()
}

struct Mouse<'a> {
    ui: Interface,
    camera: Camera,
    flags: &'a FlagSprites,
}

impl Mouse<'_> {
    fn press(&mut self, run: &Replay, p: Point, left: bool, right: bool) -> Option<Command> {
        self.ui
            .input(run, &mut self.camera, self.flags, Some(p), left, right)
    }

    fn click(&mut self, run: &Replay, p: Point) -> Option<Command> {
        assert_eq!(self.press(run, p, true, false), None);
        self.press(run, p, false, false)
    }

    fn select(&mut self, run: &Replay, p: Point) {
        assert_eq!(self.click(run, p), None);
    }

    fn close(&mut self, run: &Replay, p: Point) {
        for down in [true, true, false] {
            assert_eq!(self.press(run, p, false, down), None);
        }
    }

    fn drag(&mut self, run: &Replay, start: Point, end: Point) {
        for (p, held) in [(start, true), (end, true), (end, false)] {
            assert_eq!(self.press(run, p, held, false), None);
        }
    }

    fn at(&mut self, run: &Replay, node: Node) {
        let size = self.ui.size;
        self.camera = Camera::at_site(run.world(), run.network(), node).with_resolution(size);
        self.select(run, size.center());
        assert_eq!(self.ui.selection(), Some(node));
    }

    fn area(&self) -> Rect {
        self.ui.desktop.stack.last().unwrap().area()
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn independent_inspections_and_controls_at_all_resolutions() {
    let dir = root();
    let mut map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let g = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let hq = map.start.unwrap();
    let mut run = Replay::with_hq(
        &mut map.world,
        g.rules(),
        hq,
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    schedule_timber(&mut run).unwrap();
    for _ in 0..21 {
        run.step();
    }
    let site = run
        .logistics()
        .unwrap()
        .buildings()
        .next()
        .unwrap()
        .position;
    let before = run.checkpoint();
    for size in Resolution::ALL {
        let mut mouse = Mouse {
            ui: Interface::with_resolution(InterfaceArt::load(&dir, &g).unwrap(), size),
            camera: Camera::at(run.world(), hq).with_resolution(size),
            flags: &flags,
        };
        let (cx, cy) = size.center();
        // Open settings first. Drag completely outside the content area,
        // crossing the future building location. Release remains captured.
        mouse.ui.toggle_priorities();
        let r = mouse.area();
        mouse.drag(&run, (cx, r.1 + 9), (size.w - 1, 0));
        let right = mouse.area();
        assert_eq!((right.0, right.1), (size.w - 226, 0));
        mouse.at(&run, hq);
        let r = mouse.area();
        mouse.drag(&run, (r.0 + 70, r.1 + 10), (5, 5));
        assert_eq!((mouse.area().0, mouse.area().1), (0, 0));
        mouse.at(&run, site);
        assert!(matches!(mouse.ui.menu().unwrap().page, Page::Site));
        assert_eq!(mouse.ui.desktop.stack.len(), 3);
        // Rapid duplicate selection, independent folding and restoration.
        for _ in 0..3 {
            mouse.select(&run, (cx, cy));
        }
        assert_eq!(mouse.ui.desktop.stack.len(), 3);
        let r = mouse.area();
        mouse.select(&run, (r.0 + r.2 - 10, r.1 + 10));
        assert_eq!(mouse.area().3, 32);
        assert!(mouse.ui.take_roll());
        mouse.select(&run, (cx, cy));
        assert_eq!(mouse.area().3, r.3);
        assert!(mouse.ui.take_roll());
        assert!(!mouse.ui.take_roll());
        mouse.select(&run, (157, 10));
        assert_eq!(mouse.area().3, 32);
        mouse.select(&run, (157, 10));
        assert_eq!(mouse.area().3, 416);
        // Drop the site over the settings window. Its blank interior
        // shields a settings button. Right-click removes only the site.
        mouse.drag(&run, (r.0 + 80, r.1 + 10), (right.0 + 80, 10));
        let covered = (right.0 + 38, 91);
        mouse.select(&run, covered);
        assert_eq!(mouse.ui.selection(), Some(site));
        mouse.close(&run, covered);
        assert_eq!(mouse.ui.selection(), Some(hq));
        assert!(matches!(
            mouse.click(&run, covered),
            Some(Command::Adjust { up: false, .. })
        ));
        assert_eq!(mouse.ui.desktop.front().unwrap().view, View::Goods);
        // A release over an exposed building must not fire either button.
        mouse.drag(&run, covered, (75, 383));
        assert_eq!(mouse.ui.desktop.stack.len(), 2);
        // Clicking an exposed map node still opens its own panel.
        mouse.at(&run, site);
        let r = mouse.area();
        mouse.select(&run, (r.0 + 66, r.1 + 160));
        assert!(mouse.ui.confirmation_open());
        mouse.select(&run, panel(size, 2).center());
        mouse.close(&run, (15, 70));
        mouse.ui.toggle_main();
        assert!(!mouse.ui.aid_visible());
        assert_eq!(mouse.ui.desktop.stack.len(), 3);
        mouse.close(&run, mouse.area().center());
        assert!(!mouse.ui.confirmation_open());
        assert_eq!(mouse.ui.desktop.stack.len(), 2);
        // Each nonmodal panel keeps its identity behind a file dialog.
        for view in [View::Transport, View::Tools, View::Military] {
            mouse.ui.desktop.toggle(view, &mouse.ui.art);
        }
        mouse.ui.open_files(FileDialog::new(
            FileMode::Save,
            Default::default(),
            Interval::Off,
        ));
        assert_eq!(mouse.ui.files_input(Some((25, 60)), false, true), None);
        mouse.ui.files_input(Some((25, 60)), false, false);
        assert_eq!(
            mouse.ui.files_input(Some(size.center()), false, true),
            Some(FileAction::Cancel)
        );
        mouse.ui.files = None;
        mouse.press(&run, (25, 60), false, false);
        assert_eq!(mouse.ui.desktop.stack.len(), 5);
        mouse.ui.confirm_quit();
        mouse.select(&run, panel(size, 1).center());
        mouse.close(&run, (15, 70));
        assert!(mouse.ui.confirmation_open());
        assert!(mouse.ui.dismiss());
        assert_eq!(mouse.ui.desktop.stack.len(), 5);
        assert!(run.checkpoint() == before);
    }
}

#[test]
#[ignore = "requires German Gold and S2_SOLDIER_SAVE pointing to a private copy"]
fn fortress_updates_under_military_settings_and_drops_invalid_capture() {
    let Some(path) = std::env::var_os("S2_SOLDIER_SAVE") else {
        eprintln!("Private fortress fixture unavailable. Set S2_SOLDIER_SAVE to a temporary copy.");
        return;
    };
    let dir = root();
    let load = || Save::read(std::path::Path::new(&path)).unwrap();
    let save = load();
    let mut map = Map::load(&dir.join(save.map())).unwrap();
    let g = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let workers = Workers::load(&dir, &g, &flags).unwrap();
    let base = Replay::mission(
        &mut map.world,
        g.rules(),
        save.mission_base(&dir).unwrap().unwrap(),
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let mut run = load().resume(&base).unwrap();
    let mut reference = load().resume(&base).unwrap();
    let fort = Node { x: 25, y: 79 };
    let size = Resolution::ALL[3];
    let mut renderer = Renderer::with_resolution(run.world(), &g, size);
    let mut mouse = Mouse {
        ui: Interface::with_resolution(InterfaceArt::load(&dir, &g).unwrap(), size),
        camera: Camera::at_site(run.world(), run.network(), fort).with_resolution(size),
        flags: &flags,
    };
    mouse.at(&run, fort);
    let r = mouse.area();
    mouse.drag(&run, (r.0 + 90, r.1 + 10), (110, 121));
    mouse.select(&run, panel(size, 1).center());
    let r = mouse.area();
    mouse.select(&run, (r.0 + 95, r.1 + 140));
    assert_eq!(mouse.ui.desktop.front().unwrap().view, View::Military);
    let r = mouse.area();
    mouse.drag(&run, (r.0 + 80, r.1 + 10), (738, 90));
    mouse.ui.toggle_main();
    assert_eq!(mouse.ui.desktop.stack.len(), 2);
    assert_eq!(mouse.ui.selection(), Some(fort));
    assert!(reference.checkpoint() == run.checkpoint());
    let mut update = |run: &Replay, mouse: &Mouse| {
        let pixels = renderer.draw_play(mouse.camera, 0, run, &flags, &workers, &mouse.ui);
        // Soldier row inside the stationary Festung window.
        (210..234)
            .flat_map(|y| pixels[y * 854 + 34..y * 854 + 232].iter().copied())
            .collect::<Vec<_>>()
    };
    for _ in 0..192 {
        run.step();
        reference.step();
    }
    mouse.ui.refresh_windows(&run);
    let full = run.campaign().unwrap().reserves(fort);
    assert_eq!(full, 8);
    let pixels = update(&run, &mouse);
    let cmd = mouse.click(&run, (688, 246)).unwrap();
    let expected = Command::Manage(Manage::Military(4, false));
    assert_eq!(cmd, expected);
    let stamp = Stamp {
        tick: run.simulation().ticks() + 1,
        sequence: 0,
    };
    run.schedule(stamp, cmd).unwrap();
    reference.schedule(stamp, expected).unwrap();
    for _ in 0..256 {
        run.step();
        reference.step();
        mouse.ui.refresh_windows(&run);
    }
    assert!(run.checkpoint() == reference.checkpoint());
    assert!(run.campaign().unwrap().reserves(fort) < full);
    assert!(pixels != update(&run, &mouse));
    assert_eq!(mouse.ui.desktop.stack.len(), 2);
    mouse.select(&run, (87, 120));
    assert!(matches!(
        mouse.ui.desktop.stack.last(),
        Some(Pane::Context(_))
    ));
    mouse.select(&run, (738, 90));
    assert_eq!(mouse.ui.desktop.front().unwrap().view, View::Military);
    mouse.close(&run, (738, 90));
    assert_eq!(mouse.ui.selection(), Some(fort));
    // Keep an unrelated building behind a button held on the doomed one.
    let post = Node { x: 20, y: 77 };
    mouse.at(&run, post);
    let r = mouse.area();
    assert_eq!(mouse.press(&run, (r.0 + 66, r.1 + 162), true, false), None);
    let gate = run.logistics().unwrap().building_at(post).unwrap().flag;
    run.schedule(
        Stamp {
            tick: run.simulation().ticks() + 1,
            sequence: 0,
        },
        Command::Demolish {
            at: post,
            entrance: gate,
            remove_flag: false,
        },
    )
    .unwrap();
    run.step();
    assert!(run.logistics().unwrap().building_at(post).is_none());
    assert_eq!(mouse.press(&run, (86, 273), false, false), None);
    assert_eq!(mouse.ui.selection(), Some(fort));
    assert_eq!(mouse.ui.desktop.stack.len(), 1);
    let bytes = Save::capture(&run, save.map(), save.scenario())
        .unwrap()
        .encode()
        .unwrap();
    let restored = Save::decode(&bytes).unwrap().resume(&base).unwrap();
    mouse.ui.after_load();
    assert!(mouse.ui.desktop.stack.is_empty());
    assert!(restored.checkpoint() == run.checkpoint());
}

fn fingerprint(pixels: impl Iterator<Item = u32>) -> u64 {
    pixels.fold(0xcbf29ce484222325, |h, v| {
        (h ^ u64::from(v)).wrapping_mul(0x100000001b3)
    })
}

impl Mouse<'_> {
    fn choose(&mut self, run: &Replay, action: Action) -> Option<Command> {
        let m = self.ui.menu().unwrap();
        let b = m
            .buttons
            .iter()
            .find(|b| b.action == action)
            .expect("missing action");
        self.click(run, m.absolute(b.rect).center())
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn independent_gold_labels_are_presentation_only_at_every_size() {
    use minifb::Key;
    let dir = root();
    let mut map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let g = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let workers = Workers::load(&dir, &g, &flags).unwrap();
    let hq = map.start.unwrap();
    let mut run = Replay::with_hq(
        &mut map.world,
        g.rules(),
        hq,
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    schedule_timber(&mut run).unwrap();
    for _ in 0..21 {
        run.step();
    }
    let site = run
        .logistics()
        .unwrap()
        .buildings()
        .next()
        .unwrap()
        .position;
    let before = run.checkpoint();
    for size in Resolution::ALL {
        let mut mouse = Mouse {
            ui: Interface::with_resolution(InterfaceArt::load(&dir, &g).unwrap(), size),
            camera: Camera::at_site(run.world(), run.network(), site).with_resolution(size),
            flags: &flags,
        };
        let mut renderer = Renderer::with_resolution(run.world(), &g, size);
        let mut draw = |mouse: &Mouse| {
            renderer
                .draw_play(mouse.camera, 0, &run, &flags, &workers, &mouse.ui)
                .to_vec()
        };
        let key = |m: &mut Mouse, k, paused| assert!(m.ui.map_key(k, paused, &run, &mut m.camera));
        let base = draw(&mouse);
        key(&mut mouse, Key::C, false);
        let names = draw(&mouse);
        key(&mut mouse, Key::S, false);
        let both = draw(&mouse);
        key(&mut mouse, Key::C, false);
        let stats = draw(&mouse);
        let (x, y) = size.center();
        let line = |pixels: &[u32], dy| {
            (y + dy..y + dy + 8)
                .flat_map(|row| {
                    let at = (row * size.w + x) as usize;
                    pixels[at - 25..at + 25].iter().copied()
                })
                .collect::<Vec<_>>()
        };
        for (dy, enabled, disabled) in [(-24, &names, &stats), (-16, &stats, &names)] {
            assert_ne!(line(&base, dy), line(enabled, dy));
            assert_eq!(line(&base, dy), line(disabled, dy));
            assert_eq!(line(&both, dy), line(enabled, dy));
        }
        mouse.ui.toggle_aid();
        for k in [Key::C, Key::S, Key::H] {
            key(&mut mouse, k, true);
        }
        assert!(mouse.ui.aid_visible() && mouse.ui.house_status && !mouse.ui.house_names);
        mouse.ui.toggle_aid();
        key(&mut mouse, Key::H, false);
        let home_x = x + (1 + (hq.y & 1)) * 28;
        assert_eq!(
            mouse.camera.screen(run.world(), run.network(), hq),
            (home_x, y)
        );
        mouse.camera = Camera::at_site(run.world(), run.network(), hq).with_resolution(size);
        // The DOS HQ foreground at (330,216), 92 × 8 on a 640 × 480
        // desktop. Mask just the yellow pixels to ignore the terrain.
        key(&mut mouse, Key::C, false);
        let labeled = draw(&mouse);
        let yellow = (y - 24..y - 16)
            .flat_map(|row| {
                let at = (row * size.w + x) as usize;
                labeled[at - 46..at + 46].iter()
            })
            .map(|&px| px == 0xffff00);
        assert_eq!(fingerprint(yellow.map(u32::from)), 0xd004382262b94f44);
        key(&mut mouse, Key::C, false);
        let status_at_hq = draw(&mouse);
        key(&mut mouse, Key::S, false);
        assert_eq!(line(&status_at_hq, -16), line(&draw(&mouse), -16));
        key(&mut mouse, Key::B, false);
        let shift = (1 + (site.y & 1)) * 28;
        assert_eq!(
            mouse.camera.screen(run.world(), run.network(), site),
            (x + shift, y)
        );
        mouse.camera.pan(run.world(), shift, 0);
        assert!(base == draw(&mouse));
        // The magnifier has a combined switch. From either single-line
        // mode the first click turns both off, the second enables both.
        key(&mut mouse, Key::C, false);
        for on in [false, true] {
            mouse.at(
                &run,
                run.network()
                    .flag(run.logistics().unwrap().depot().flag)
                    .unwrap()
                    .position,
            );
            assert_eq!(mouse.choose(&run, Action::Page(Page::Display)), None);
            assert_eq!(mouse.choose(&run, Action::HouseLabels), None);
            assert!(mouse.ui.menu().is_none());
            assert_eq!((mouse.ui.house_names, mouse.ui.house_status), (on, on));
        }
        mouse.camera = Camera::at_site(run.world(), run.network(), site).with_resolution(size);
        mouse.ui.mouse = None;
        let positioned = draw(&mouse);
        mouse.camera.pan(
            run.world(),
            run.world().width() * 56,
            run.world().height() * 28,
        );
        assert!(positioned == draw(&mouse));
        mouse.at(&run, hq);
        mouse.drag(
            &run,
            (mouse.area().0 + 50, mouse.area().1 + 10),
            (x - 25, y - 160),
        );
        let window = draw(&mouse);
        key(&mut mouse, Key::C, false);
        assert_eq!(line(&window, -24), line(&draw(&mouse), -24));
        assert!(run.checkpoint() == before);
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn stock_press_captures_once_and_all_switch_is_local_to_the_window() {
    use crate::logistics::{Material, Policy, StockItem};
    let dir = root();
    let mut map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let g = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let hq = map.start.unwrap();
    let run = Replay::with_hq(
        &mut map.world,
        g.rules(),
        hq,
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    let flag = run.logistics().unwrap().depot().flag;
    let before = run.checkpoint();
    let mut mouse = Mouse {
        ui: Interface::new(InterfaceArt::load(&dir, &g).unwrap()),
        camera: Camera::at(run.world(), hq),
        flags: &flags,
    };
    mouse.at(&run, hq);
    let r = mouse.area();
    // Gold routes the leftmost four columns of a cell to the item
    // even outside its visible tip area. Dragging to another cell
    // while still down must not generate a second order.
    let log = (r.0 + 25, r.1 + 22);
    mouse.ui.set_paused(true);
    mouse.select(&run, log);
    assert_eq!(mouse.choose(&run, Action::SelectAll(flag, false)), None);
    mouse.ui.set_paused(false);
    for mode in [Policy::Export, Policy::Stop] {
        assert_eq!(mouse.choose(&run, Action::Mode(mode)), None);
        for _ in 0..3 {
            assert_eq!(
                mouse.press(&run, log, true, false),
                Some(Command::Manage(Manage::Storage(
                    flag,
                    StockItem::Ware(Material::Log),
                    mode
                )))
            );
            for held in [true, true, false] {
                assert_eq!(mouse.press(&run, (log.0 + 28, log.1), held, false), None);
            }
        }
        let on = mode == Policy::Export;
        assert_eq!(
            mouse.choose(&run, Action::SelectAll(flag, false)),
            Some(Command::Manage(Manage::SetStoragePage(
                flag, false, mode, on
            )))
        );
    }
    assert_eq!(mouse.choose(&run, Action::Page(Page::Stock(true))), None);
    assert_eq!(
        mouse.choose(&run, Action::SelectAll(flag, true)),
        Some(Command::Manage(Manage::SetStoragePage(
            flag,
            true,
            Policy::Stop,
            true
        )))
    );
    mouse.close(&run, r.center());
    mouse.at(&run, hq);
    assert_eq!(
        mouse.choose(&run, Action::SelectAll(flag, false)),
        Some(Command::Manage(Manage::SetStoragePage(
            flag,
            false,
            Policy::Export,
            true
        )))
    );
    assert!(run.checkpoint() == before);

    let mut run = run;
    for mode in [Policy::Export, Policy::Stop] {
        assert_eq!(mouse.choose(&run, Action::Mode(mode)), None);
        let cmd = mouse.press(&run, log, true, false).unwrap();
        assert_eq!(mouse.press(&run, log, false, false), None);
        run.schedule(
            Stamp {
                tick: run.simulation().ticks() + 1,
                sequence: 0,
            },
            cmd,
        )
        .unwrap();
        run.step();
    }
    mouse.press(&run, (20, 20), false, false);
    let workers = Workers::load(&dir, &g, &flags).unwrap();
    let mut scene = Renderer::new(run.world(), &g);
    let pixels = scene.draw_play(mouse.camera, 0, &run, &flags, &workers, &mouse.ui);
    // Both marks on the log, before the stock-dependent number.
    // DOS at (420,38), captured in a 640 × 480 Roman settlement.
    let log_pixels = (r.1 + 19..r.1 + 49).flat_map(|y| {
        let start = (y * W + r.0 + 27) as usize;
        pixels[start..start + 33].iter().copied()
    });
    assert_eq!(fingerprint(log_pixels), 0x21c12f7fc1ddb9d9);
}

#[test]
#[ignore = "requires German Gold game files"]
fn hauptauswahl_statistics_share_windows_but_never_change_the_settlement() {
    let dir = root();
    let mut map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let g = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let workers = Workers::load(&dir, &g, &flags).unwrap();
    let hq = map.start.unwrap();
    let mut run = Replay::with_hq(
        &mut map.world,
        g.rules(),
        hq,
        GoldStart::load(&dir, Stock::Normal).unwrap(),
        1234,
    )
    .unwrap();
    schedule_timber(&mut run).unwrap();
    for _ in 0..3400 {
        run.step();
    }
    let before = run.checkpoint();
    let snapshot = |r: &Replay| {
        Save::capture(
            r,
            "DATA/MAPS/MISS200.WLD",
            crate::sim::replay::save::Scenario::Settlement,
        )
        .unwrap()
        .encode()
        .unwrap()
    };
    let saved = snapshot(&run);
    for size in Resolution::ALL {
        let mut mouse = Mouse {
            ui: Interface::with_resolution(InterfaceArt::load(&dir, &g).unwrap(), size),
            camera: Camera::at(run.world(), hq).with_resolution(size),
            flags: &flags,
        };
        let mut renderer = Renderer::with_resolution(run.world(), &g, size);
        let mut draw = |mouse: &Mouse| {
            renderer
                .draw_play(mouse.camera, 0, &run, &flags, &workers, &mouse.ui)
                .to_vec()
        };
        mouse.ui.toggle_main();
        let main = mouse.area();
        for (dx, dy, view, w, h) in [
            (32, 92, View::General, 252, 336),
            (74, 92, View::Production, 252, 310),
            (116, 92, View::Buildings, 187, 370),
            (158, 92, View::Inventory, 167, 370),
            (39, 140, View::Productivity, 246, 376),
        ] {
            mouse.select(&run, (main.0 + dx, main.1 + dy));
            assert_eq!(mouse.ui.desktop.front().unwrap().view, view);
            let Rect(x, y, width, height) = mouse.area();
            assert_eq!(
                (x, y, width, height),
                (size.w / 2 - w / 2, (size.h - h) / 2, w, h)
            );
            let original = draw(&mouse);
            // German Gold 1.51 at 640 × 480, fixed control groups
            // outside the changing plot, counts and portraits.
            if size == Resolution::VGA {
                let check = |x, y, w, h, expected| {
                    let rgb = (y..y + h).flat_map(|row: i32| {
                        let start = (row * size.w + x) as usize;
                        original[start..start + w].iter().copied()
                    });
                    assert_eq!(fingerprint(rgb), expected, "{view:?} at {x},{y}");
                };
                match view {
                    View::General => {
                        check(212, 322, 215, 30, 0xf1b5a97ebb89aaca);
                        check(212, 360, 211, 28, 0xb7a155ce594d50ab);
                        check(277, 170, 82, 20, 0x749a776c6646279f);
                    }
                    View::Production => check(245, 349, 186, 28, 0xf473eb944a8bcd2c),
                    View::Inventory => check(253, 378, 98, 32, 0x16b0b7809a1cdfff),
                    _ => {}
                }
            }
            let mut select = |dx, dy| mouse.select(&run, (x + dx, y + dy));
            match view {
                View::General => {
                    for i in 0..8 {
                        select(28 + i * 27, 265);
                    }
                    for i in 0..4 {
                        select(71 + i * 45, 302);
                    }
                    assert_eq!(mouse.ui.desktop.graphs.metric, 7);
                    assert_eq!(mouse.ui.desktop.graphs.period, [3, 1]);
                    assert_ne!(original, draw(&mouse));
                }
                View::Production => {
                    select(62, 280);
                    for i in 0..14 {
                        select(30 + i % 7 * 31, 207 + i / 7 * 35);
                    }
                    for i in 0..4 {
                        select(98 + i * 38, 280);
                    }
                    assert_eq!(mouse.ui.desktop.graphs.period, [3, 3]);
                    assert_eq!(mouse.ui.desktop.graphs.products, (1 << 14) - 1);
                    assert_ne!(original, draw(&mouse));
                }
                View::Inventory => {
                    select(83, 340);
                    assert_eq!(mouse.ui.desktop.front().unwrap().page, 1);
                    assert_ne!(original, draw(&mouse));
                }
                View::Buildings | View::Productivity => {
                    // ICON and TIPAREA are read-only, not navigation buttons.
                    select(29, 34);
                    assert_eq!(mouse.ui.desktop.stack.len(), 2);
                }
                _ => unreachable!(),
            }
            if view != View::Productivity {
                let info_y = match view {
                    View::Buildings => 310,
                    View::Inventory => 334,
                    _ => h - 32,
                };
                mouse.select(&run, (x + 31, y + info_y));
                assert!(matches!(
                    mouse.ui.desktop.front().unwrap().view,
                    View::Help(_)
                ));
                draw(&mouse);
                let help = mouse.area();
                mouse.close(&run, help.center());
            }
            mouse.close(&run, (x + 46, y + 8));
            assert_eq!(mouse.ui.desktop.front().unwrap().view, View::Main);
        }
        let totals = mouse.ui.desktop.graphs.totals.borrow();
        assert_eq!(totals.as_ref().unwrap().1, run.overview());
        assert!(before == run.checkpoint());
        assert_eq!(saved, snapshot(&run));
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn mail_toolbar_filter_camera_read_and_delete() {
    use crate::logistics::{mail::Mailbox, Logistics};
    use minifb::Key;
    let dir = root();
    let mut map = Map::load(&dir.join("DATA/MAPS/MISS200.WLD")).unwrap();
    let g = Graphics::load(&dir, map.set).unwrap();
    let flags = FlagSprites::load(&dir, map.set).unwrap();
    let hq = map.start.unwrap();
    let (n, mut l) = Logistics::found(
        &mut map.world,
        g.rules(),
        hq,
        GoldStart::load(&dir, Stock::Normal).unwrap(),
    )
    .unwrap();
    l.mailbox = Mailbox::fixture(Node { x: 4, y: 7 });
    let mut run = Replay::prepared(n, l, 1234);
    let initial = run.checkpoint();
    let size = Resolution::VGA;
    let camera = Camera::at(run.world(), hq).with_resolution(size);
    let mut mouse = Mouse {
        ui: Interface::with_resolution(InterfaceArt::load(&dir, &g).unwrap(), size),
        camera,
        flags: &flags,
    };
    mouse.ui.post_key(Key::N, true, &run, &mut mouse.camera);
    assert!(mouse.ui.desktop.stack.is_empty());
    mouse.select(&run, panel(size, 3).center());
    let Rect(x, y, w, h) = mouse.area();
    assert_eq!((w, h), (252, 284));
    assert_eq!(
        mouse.ui.read_post(&run),
        Some(Command::Manage(Manage::ReadMail(3)))
    );
    assert!(mouse.ui.read_post(&run).is_none());
    let selected = |m: &Mouse| {
        m.ui.desktop
            .post
            .current(run.logistics().unwrap().mailbox())
            .map(|(m, i, n)| (m.id, i, n))
    };
    assert_eq!(selected(&mouse), Some((3, 3, 3)));
    let draw = |m: &Mouse| {
        let mut frame = Surface::new(size, 0);
        m.ui.draw(&mut frame, &g, m.camera, &run, &flags, None);
        frame
    };
    let latest = draw(&mouse);
    mouse.select(&run, (x + 90, y + 250));
    assert_eq!(selected(&mouse), Some((2, 2, 3)));
    assert!(latest != draw(&mouse));
    mouse.select(&run, (x + 201, y + 250));
    assert_eq!(camera, mouse.camera);
    mouse.select(&run, (x + 67, y + 37));
    assert_eq!(selected(&mouse), None);
    let empty = draw(&mouse);
    assert!(latest != empty);
    // FNV-1a over the RGB words of the 230 × 162 empty scroll, derived
    // from German DOS Gold at 640 × 480 with the pointer outside.
    let mut hash = 0xcbf29ce484222325u64;
    for row in y + 69..y + 231 {
        for col in x + 11..x + 241 {
            let i = empty[row as usize * empty.stride() + col as usize];
            hash = (hash ^ u64::from(g.palette[usize::from(i)])).wrapping_mul(0x100000001b3);
        }
    }
    assert_eq!(hash, 0xec7d15d95ddb241c);
    mouse.select(&run, (x + 103, y + 37));
    assert_eq!(selected(&mouse), Some((1, 1, 1)));
    assert!(draw(&mouse) != empty);
    mouse.select(&run, (x + 201, y + 250));
    assert_ne!(camera, mouse.camera);
    assert_eq!(
        mouse.click(&run, (x + 225, y + 250)),
        Some(Command::Manage(Manage::DeleteMail(1)))
    );
    mouse.close(&run, (x + 14, y + 88));
    assert!(mouse.ui.desktop.stack.is_empty());
    mouse
        .ui
        .post_key(Key::NumPad4, false, &run, &mut mouse.camera);
    assert_eq!(selected(&mouse), Some((3, 3, 3)));
    let delete = (x + 225, y + 250);
    assert_eq!(mouse.press(&run, delete, true, false), None);
    mouse
        .ui
        .post_key(Key::NumPadMinus, false, &run, &mut mouse.camera);
    assert_eq!(selected(&mouse), Some((2, 2, 3)));
    assert_eq!(mouse.press(&run, delete, false, false), None);
    let command = mouse
        .ui
        .post_key(Key::Delete, false, &run, &mut mouse.camera);
    assert_eq!(command, Some(Some(Command::Manage(Manage::DeleteMail(2)))));
    mouse.ui.post_key(Key::N, false, &run, &mut mouse.camera);
    assert!(mouse.ui.desktop.stack.is_empty());
    assert_eq!(run.checkpoint(), initial);
    let stamp = crate::sim::replay::Stamp {
        tick: 1,
        sequence: u32::MAX - 1,
    };
    run.schedule(stamp, Command::Manage(Manage::RemindSave { hour: false }))
        .unwrap();
    let pending = Save::capture(
        &run,
        "DATA/MAPS/MISS200.WLD",
        crate::sim::replay::save::Scenario::Settlement,
    )
    .unwrap()
    .encode()
    .unwrap();
    let mut resumed = Save::decode(&pending).unwrap().resume(&run).unwrap();
    assert_eq!(run.step(), resumed.step());
    assert_eq!(run.checkpoint(), resumed.checkpoint());
    mouse.ui.post_key(Key::N, false, &run, &mut mouse.camera);
    let mut frame = Surface::new(size, 0);
    mouse
        .ui
        .draw(&mut frame, &g, mouse.camera, &run, &flags, None);
    mouse.select(&run, (x + 201, y + 250));
    assert_eq!(
        mouse.ui.host_request(),
        Some(HostRequest::Files(FileMode::Save))
    );
}
