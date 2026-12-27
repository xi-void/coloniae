//! Pre-game host. Each launch starts a fresh pacer and replay in the same X11 window.
//! No simulation exists during menu navigation or loading.
use super::*;
use minifb::MouseButton;

use settlers2_rs::render::{StartAction, Startup};
use std::path::Path;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Default)]
pub struct Session {
    pub inspect: Option<Node>,
    pub load_path: Option<PathBuf>,
    pub chapter: Option<(bool, u8)>,
    pub roads: bool,
    pub hq: bool,
    pub demo: bool,
    pub timber: bool,
    pub economy: bool,
    pub map_file: Option<PathBuf>,
    pub stock: Option<Stock>,
    pub free: Option<settlers2_rs::logistics::campaign::FreeConfig>,
}

pub enum Exit {
    Menu,
    Back,
    Won(bool, u8),
    Quit,
}

pub struct Launcher {
    menu: Startup,
    phase: usize,
}

impl Launcher {
    fn screen(video: &mut Video) -> Result<&mut display::Screen> {
        video.open("Settlers2-RS  |  Gold", Resolution::VGA, false)
    }
    pub fn loading(
        &mut self,
        video: &mut Video,
        root: &Path,
        path: &Path,
        set: u8,
        chapter: Option<(bool, u8)>,
    ) -> Result<()> {
        let title = Map::read_title(path).unwrap_or_default();
        let screen = Self::screen(video)?;
        match self.menu.loading(root, set, chapter, self.phase, &title) {
            Ok(picture) => screen.present(picture)?,
            Err(e) => eprintln!("Loading picture unavailable: {e}"),
        }
        self.phase = self.phase.wrapping_add(1);
        Ok(())
    }

    pub fn leave(&mut self, video: &mut Video) -> Result<()> {
        // Drain queued launch clicks before handing input to a fresh session.
        let screen = Self::screen(video)?;
        loop {
            screen.drain_input();
            let w = &screen.window;
            if !w.is_open() {
                return Err("menu closed".into());
            }
            if !w.get_mouse_down(MouseButton::Left)
                && !w.get_mouse_down(MouseButton::Right)
                && w.get_keys().is_empty()
            {
                break;
            }
        }
        Ok(())
    }

    fn next(&mut self, audio: &mut Audio, video: &mut Video) -> Result<StartAction> {
        let screen = Self::screen(video)?;
        let mut current = self.menu.resolution();
        while screen.begin_frame() {
            if current != self.menu.resolution() {
                current = self.menu.resolution();
                audio.set_size(current);
            }
            let presses = screen.take_presses();
            let mut used = false;
            for press in presses {
                used = true;
                let key = match press {
                    Press::Fullscreen => {
                        screen.toggle(audio)?;
                        continue;
                    }
                    Press::Game(Key::LeftAlt | Key::RightAlt) => continue,
                    Press::Game(key) => key,
                    Press::CloseFiles => Key::Escape,
                    _ => continue,
                };
                let action = if let Some(dialog) = self.menu.dialog() {
                    files::key_action(key, dialog).and_then(|a| self.menu.file(a))
                } else {
                    self.menu.key(key)
                };
                if let Some(request) = action {
                    return Ok(request);
                }
            }
            if !used {
                let point = screen.mouse();
                let (left, right) = screen.buttons(point.is_some());
                audio.pointer(left && point.is_some());
                if let Some(a) = self.menu.input(point, left, right) {
                    return Ok(a);
                }
            }
            screen.present(self.menu.draw())?;
        }
        Ok(StartAction::Quit)
    }

    fn progress(&mut self) {
        let read = |r: std::io::Result<u16>, fallback| {
            r.unwrap_or_else(|e| {
                eprintln!("Cannot read campaign profile: {e}");
                fallback
            })
        };
        self.menu.progress(
            read(missions::progress(false), 1),
            read(missions::progress(true), 1),
            read(missions::world_completed(), 0),
        );
    }
}

pub fn mission(root: &Path, chapter: Option<(bool, u8)>) -> Result<Option<Mission>> {
    Ok(match chapter {
        Some((true, n)) => Some(Mission::world(root, n)?),
        Some((false, n)) => Some(Mission::load(root, n)?),
        None => None,
    })
}

pub fn settlement<'a>(
    root: &Path,
    map: &'a mut Map,
    rules: &'a WorldRules,
    spec: Option<Mission>,
    stock: Option<Stock>,
) -> Result<Replay<'a>> {
    let stock = GoldStart::load(root, stock.unwrap_or(Stock::Normal))?;
    if let Some(spec) = spec {
        Ok(Replay::mission(&mut map.world, rules, spec, stock, 1234)?)
    } else {
        let start = map.start.ok_or("map has no valid player start")?;
        Replay::with_hq(&mut map.world, rules, start, stock, 1234)
            .map_err(|e| format!("HQ placement failed at {start:?} ({e:?})").into())
    }
}

fn selection(action: StartAction, files: &Files) -> Result<Session> {
    let mut launch = Session::default();
    match action {
        StartAction::Campaign(world, n) => launch.chapter = Some((world, n)),
        StartAction::Play(path, mut config) => {
            if config.randomized() {
                // Resolve this single host input once. From here on replay
                // and restore use only the seed in the selected options.
                use std::io::Read;
                let mut seed = [0; 4];
                std::fs::File::open("/dev/urandom")?.read_exact(&mut seed)?;
                config = config.with_seed(u32::from_le_bytes(seed));
            }
            launch.hq = true;
            launch.map_file = Some(path);
            launch.free = Some(config);
        }
        StartAction::Slot(i) => launch.load_path = Some(files.path(i)?),
        StartAction::Resume => {
            launch.load_path = Some(files.path(files.newest().ok_or("no saved game")?)?)
        }
        _ => return Err("expected session selection".into()),
    }
    Ok(launch)
}

pub fn run(root: PathBuf, audio: &mut Audio, video: &mut Video) -> Result<()> {
    let mut host = Launcher {
        menu: Startup::localized(&root, audio.language())?,
        phase: 0,
    };
    host.menu.set_resolution(video.mode);
    host.progress();
    loop {
        let current = video.overrides.visuals.profile();
        host.menu.set_visual_profile(current);
        host.menu.configure(audio.display().ui_scale);
        let action = host.next(audio, video)?;
        if action == StartAction::VisualStyle {
            use settlers2_rs::assets::VisualProfile::*;
            let next = match current {
                Gold => Cozy,
                Cozy => Gold,
            };
            if let Err(e) = video.overrides.select(next) {
                eprintln!("Cannot switch visual style: {e}");
                host.menu.failed();
            }
            continue;
        }
        if action == StartAction::Scale {
            audio.set_ui_scale(audio.display().ui_scale.next());
            continue;
        }
        if action == StartAction::Language {
            let language = audio.language().other();
            match Startup::localized(&root, language) {
                Ok(mut menu) => {
                    menu.set_resolution(host.menu.resolution());
                    menu.options();
                    host.menu = menu;
                    host.progress();
                    audio.set_language(language);
                }
                Err(e) => eprintln!("Cannot switch language: {e}"),
            }
            continue;
        }
        video.mode = host.menu.resolution();
        if action == StartAction::Quit {
            break;
        }
        let files = Files::new(
            &root,
            Path::new(""),
            matches!(
                action,
                StartAction::Load | StartAction::Slot(_) | StartAction::Resume
            ),
        );
        if action == StartAction::Load {
            host.menu.open_load(files.open(FileMode::Load));
            continue;
        }
        match selection(action, &files)
            .and_then(|opts| session(&root, opts, Some(&mut host), audio, video))
        {
            Ok(Exit::Quit) => break,
            Ok(end) => {
                if host.menu.language() != audio.language() {
                    host.menu = Startup::localized(&root, audio.language())?;
                    host.menu.set_resolution(video.mode);
                }
                host.progress();
                host.menu.returned(if let Exit::Won(world, n) = end {
                    Some((world, n))
                } else {
                    None
                });
            }
            Err(e) => {
                eprintln!("Cannot launch game: {e}");
                host.menu.failed();
            }
        }
    }
    Ok(())
}

#[test]
fn no_valid_snapshot_cannot_create_a_new_session_by_resume() {
    let files = Files::new(Path::new(""), Path::new(""), false);
    assert!(selection(StartAction::Resume, &files).is_err());
    assert!(selection(StartAction::Slot(12), &files).is_err());
    assert!(selection(StartAction::Load, &files).is_err());
}

#[test]
#[ignore = "requires German Gold game files"]
fn installed_menu_and_direct_launch_have_identical_first_tick_and_continuation() {
    use settlers2_rs::sim::replay::save::Save;
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let rules = WorldRules::load(&root).unwrap();
    let files = Files::new(&root, Path::new(""), false);
    let mut menu = Startup::load(&root).unwrap();
    menu.key(Key::Space);
    let compare = |choice: Session, chapter: Option<(bool, u8)>, path: &str| {
        assert_eq!(choice.chapter, chapter);
        assert!(choice.hq || chapter.is_some());
        assert!(choice.load_path.is_none() && !choice.economy && !choice.demo && !choice.timber);
        let spec = if let Some(config) = choice.free {
            Some(config.mission(&root, path).unwrap())
        } else {
            mission(&root, choice.chapter).unwrap()
        };
        let selected = choice
            .map_file
            .or_else(|| spec.as_ref().map(|m| PathBuf::from(m.path())))
            .unwrap();
        assert_eq!(selected, Path::new(path));
        let mut a = Map::load(&root.join(selected)).unwrap();
        let mut b = Map::load(&root.join(path)).unwrap();
        let mut native = settlement(&root, &mut a, &rules, spec, choice.stock).unwrap();
        let mut direct = settlement(
            &root,
            &mut b,
            &rules,
            if let Some(config) = choice.free {
                Some(config.mission(&root, path).unwrap())
            } else {
                mission(&root, chapter).unwrap()
            },
            None,
        )
        .unwrap();
        assert_eq!(native.simulation().ticks(), 0);
        assert_eq!(native.checkpoint(), direct.checkpoint());
        for tick in 1..=64 {
            assert_eq!(native.step(), direct.step());
            if chapter == Some((false, 2)) && tick == 13 {
                let campaign = native.campaign().unwrap();
                assert_eq!(campaign.diary(), Some(0));
                let (entry, task) = campaign.briefing().unwrap();
                // Both records from the installed German MISS_002.GER.
                assert_eq!(crc32fast::hash(entry), 0xc6330c41);
                assert_eq!(crc32fast::hash(task), 0xd7592221);
            }
            if tick == 1 {
                assert_eq!(native.checkpoint(), direct.checkpoint());
            }
        }
        assert_eq!(native.checkpoint(), direct.checkpoint());
        let snap = Save::capture(&native, path, Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        assert_eq!(
            Save::decode(&snap)
                .unwrap()
                .resume(&direct)
                .unwrap()
                .checkpoint(),
            native.checkpoint()
        );
    };
    let click = |m: &mut Startup, x, y| {
        m.input(Some((x, y)), true, false);
        m.input(Some((x, y)), false, false)
    };
    for (enter, play, chapter, path) in [
        (270, (120, 423), None, "DATA/MAPS4/KARTE01.WLD"),
        (150, (315, 270), Some((false, 1)), "DATA/MAPS/MISS200.WLD"),
        (180, (315, 390), Some((true, 1)), "DATA/MAPS2/EUROPE.WLD"),
    ] {
        click(&mut menu, 120, enter);
        for _ in 0..4 {
            menu.draw();
        }
        let request = click(&mut menu, play.0, play.1).unwrap();
        compare(selection(request, &files).unwrap(), chapter, path);
        menu.returned(None);
    }
    for _ in 0..3 {
        assert_eq!(menu.key(Key::Down), None);
        assert_eq!(menu.key(Key::Enter), None);
    }
    let request = menu.key(Key::Enter).unwrap();
    compare(
        selection(request, &files).unwrap(),
        Some((false, 2)),
        "DATA/MAPS/MISS201.WLD",
    );

    for stock in [Stock::Low, Stock::High] {
        let mut a = Map::load(&root.join("DATA/MAPS4/KARTE01.WLD")).unwrap();
        let mut b = Map::load(&root.join("DATA/MAPS4/KARTE01.WLD")).unwrap();
        let run = settlement(&root, &mut a, &rules, None, Some(stock)).unwrap();
        let base = settlement(&root, &mut b, &rules, None, None).unwrap();
        assert_ne!(run.checkpoint(), base.checkpoint());
        let save = Save::capture(&run, "WORLDS/test.SWD", Scenario::Settlement).unwrap();
        assert_eq!(save.resume(&base).unwrap().checkpoint(), run.checkpoint());
    }
}

/// Nothing here mutates the active desktop, X11, audio, or the save clock.
pub struct Candidate {
    pub prepared: settlers2_rs::sim::replay::save::Prepared,
    pub path: PathBuf,
    pub files: Files,
    pub graphics: Graphics,
    pub sprites: FlagSprites,
    pub workers: Workers,
    pub desktop: Interface,
    pub economy: bool,
}

impl Candidate {
    pub fn load(
        root: &Path,
        source: &Path,
        save: settlers2_rs::sim::replay::save::Save,
        override_map: Option<PathBuf>,
        size: Resolution,
        language: settlers2_rs::assets::Language,
        scale: settlers2_rs::render::UiScale,
    ) -> Result<Self> {
        let path = files::resolve(&save, root, override_map)?;
        let spec = save.mission_base(root)?;
        let economy = save.scenario() == Scenario::Economy;
        let mut files = Files::new(root, &path, true);
        files.restore_interval(source, &save);
        let map = Map::load(&path)?;
        let graphics = Graphics::load(root, map.set)?;
        let sprites = FlagSprites::load(root, map.set)?;
        let workers = Workers::load(root, &graphics, &sprites)?;
        let mut desktop = None;
        let prepared = settlers2_rs::sim::replay::save::Prepared::new(
            save,
            map,
            graphics.rules(),
            |map, rules| -> Result<_> {
                let base = settlement(root, map, rules, spec, None)?;
                let art = InterfaceArt::for_player(root, &graphics, language, base.campaign())?;
                let mut ui = Interface::with_resolution(art, size);
                ui.set_ui_scale(scale);
                desktop = Some(ui);
                Ok(base)
            },
        )?;
        let desktop = desktop.expect("prepared session initialized");
        Ok(Self {
            prepared,
            path,
            files,
            graphics,
            sprites,
            workers,
            desktop,
            economy,
        })
    }
}

#[test]
#[ignore = "requires German Gold game files"]
fn replacement_prepares_free_roman_and_world_without_reusing_the_active_base() {
    use settlers2_rs::sim::replay::save::Save;
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut launch = Startup::load(&root).unwrap();
    launch.key(Key::Space);
    launch.input(Some((120, 270)), true, false);
    launch.input(Some((120, 270)), false, false);
    for _ in 0..4 {
        launch.draw();
    }
    launch.input(Some((120, 423)), true, false);
    let Some(StartAction::Play(_, free)) = launch.input(Some((120, 423)), false, false) else {
        panic!("missing free play")
    };
    let size = Resolution::ALL[3];
    let rules = WorldRules::load(&root).unwrap();
    let mut previous = None;
    for (chapter, path) in [
        (Some((false, 4)), "DATA/MAPS/MISS203.WLD"),
        (Some((true, 1)), "DATA/MAPS2/EUROPE.WLD"),
        (Some((true, 5)), "DATA/MAPS2/GREEN.WLD"),
        (Some((false, 5)), "DATA/MAPS/MISS204.WLD"),
        (None, "DATA/MAPS4/KARTE01.WLD"),
        (Some((false, 2)), "DATA/MAPS/MISS201.WLD"),
        (Some((false, 4)), "DATA/MAPS/MISS203.WLD"),
    ] {
        let mut map = Map::load(&root.join(path)).unwrap();
        let spec = if chapter.is_none() {
            Some(free.mission(&root, path).unwrap())
        } else {
            mission(&root, chapter).unwrap()
        };
        let mut run = settlement(&root, &mut map, &rules, spec, None).unwrap();
        run.initialize_reserve();
        for _ in 0..25 {
            run.step();
        }
        let bytes = Save::capture(&run, path, Scenario::Settlement)
            .unwrap()
            .encode()
            .unwrap();
        let source = Path::new("not-a-slot.s2rs");
        let mut session = Candidate::load(
            &root,
            source,
            Save::decode(&bytes).unwrap(),
            None,
            size,
            settlers2_rs::assets::Language::En,
            settlers2_rs::render::UiScale::Large,
        )
        .unwrap();
        assert_eq!(
            session.desktop.language(),
            settlers2_rs::assets::Language::En
        );
        assert_eq!(
            session.desktop.ui_scale(),
            settlers2_rs::render::UiScale::Large
        );
        let mut live = session.prepared.take().unwrap();
        assert_eq!(live.checkpoint(), run.checkpoint());
        if let Some(bad) = previous.as_deref() {
            let before = live.checkpoint();
            assert!(Candidate::load(
                &root,
                source,
                Save::decode(bad).unwrap(),
                Some(root.join(path)),
                size,
                settlers2_rs::assets::Language::De,
                settlers2_rs::render::UiScale::Auto
            )
            .is_err());
            assert_eq!(before, live.checkpoint());
        }
        for _ in 0..64 {
            assert_eq!(live.step(), run.step());
        }
        assert_eq!(live.checkpoint(), run.checkpoint());
        previous = Some(bytes);
    }
}
