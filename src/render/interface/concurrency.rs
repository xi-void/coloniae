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
