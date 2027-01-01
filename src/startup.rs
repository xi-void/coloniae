//! Pre-game host. Each launch starts a fresh pacer and replay in the same X11 window.
//! No simulation exists during menu navigation or loading.
use super::*;

use coloniae::{
    assets::VisualProfile,
    render::{CozyMenu, StartAction, Startup},
};
use std::path::Path;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Default)]
pub struct Session {
    pub inspect: Option<Node>,
    pub load_path: Option<PathBuf>,
    pub chapter: Option<(bool, u8)>,
    pub native: Option<coloniae::assets::native::Key>,
    pub roads: bool,
    pub hq: bool,
    pub demo: bool,
    pub timber: bool,
    pub economy: bool,
    pub map_file: Option<PathBuf>,
    pub stock: Option<Stock>,
    pub free: Option<coloniae::logistics::campaign::FreeConfig>,
}

pub enum Exit {
    Menu,
    Back,
    Won(bool, u8),
    Quit,
}

pub struct Launcher {
    menu: Startup,
    cozy: Option<CozyMenu>,
    epoch: Instant,
    phase: usize,
}

impl Launcher {
    pub fn check_snapshot(&self, save: &coloniae::sim::replay::save::Save) -> Result<()> {
        if let Some(expected) = self.cozy.as_ref().and_then(CozyMenu::expected_snapshot) {
            if files::fingerprint(save)? != expected {
                return Err("selected save changed while browsing".into());
            }
        }
        Ok(())
    }

    fn screen<'a>(&self, video: &'a mut Video) -> Result<&'a mut display::Screen> {
        if let Some(cozy) = &self.cozy {
            let size = Resolution::ALL[self.menu.resolution()];
            // Stay hidden across loading and screen changes. The first
            // launcher sample restores the OS pointer for packs without a hand.
            let title = format!("{}  |  {SUBTITLE}  |  Cozy", cozy.title(&self.menu));
            video.open(&title, size, false)
        } else {
            let title = format!("{DISPLAY_NAME}  |  {SUBTITLE}  |  Gold");
            video.open(&title, Resolution::VGA, false)
        }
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
        let screen = self.screen(video)?;
        match self.menu.loading(root, set, chapter, self.phase, &title) {
            Ok(picture) => screen.present_at(Resolution::VGA, picture)?,
            Err(e) => eprintln!("Loading picture unavailable: {e}"),
        }
        self.phase = self.phase.wrapping_add(1);
        Ok(())
    }

    pub fn leave(&mut self, video: &mut Video) -> Result<()> {
        // Drain queued launch clicks before handing input to a fresh session.
        let screen = self.screen(video)?;
        loop {
            screen.drain_input();
            let w = &screen.window;
            if !w.is_open() {
                return Err("menu closed".into());
            }
            if screen.released() {
                break;
            }
        }
        Ok(())
    }

    fn next(&mut self, audio: &mut Audio, video: &mut Video) -> Result<StartAction> {
        let timing = std::env::var_os("S2_TIMING").is_some();
        let mut start = Instant::now();
        let mut paint = Duration::ZERO;
        let mut frames = 0;
        let mut wheel = display::Wheel::default();
        let mut current = self.menu.resolution();
        let mut screen = self.screen(video)?;
        while screen.begin_frame() {
            let active = (!cfg!(windows) && self.cozy.is_none()) || screen.window.is_active();
            let presses = screen.take_presses();
            let mut used = false;
            for press in presses {
                used = true;
                let key = match press {
                    Press::Text(c) => {
                        if let Some(cozy) = &mut self.cozy {
                            cozy.text(c)
                        }
                        continue;
                    }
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
                } else if let Some(cozy) = &mut self.cozy {
                    cozy.key(&mut self.menu, key)
                } else {
                    self.menu.key(key)
                };
                if let Some(request) = action {
                    return Ok(request);
                }
            }
            if !used {
                let point = screen.mouse().filter(|_| active);
                let (left, right) = screen.buttons(point.is_some());
                audio.pointer(left && point.is_some());
                let delta = screen.window.get_scroll_wheel().map_or(0., |(_, y)| y);
                if let Some(up) = wheel.sample(delta, point.is_some()) {
                    if let Some(cozy) = &mut self.cozy {
                        cozy.wheel(&mut self.menu, up)
                    } else {
                        self.menu.wheel(up)
                    }
                }
                let action = if let Some(cozy) = &mut self.cozy {
                    cozy.input(&mut self.menu, point, left, right)
                } else {
                    self.menu.input(point, left, right)
                };
                if let Some(a) = action {
                    return Ok(a);
                }
            }
            if current != self.menu.resolution() {
                current = self.menu.resolution();
                audio.set_size(current);
                if self.cozy.is_some() {
                    screen = self.screen(video)?;
                }
            }
            if let Some(cozy) = &mut self.cozy {
                let owns_pointer = cozy.cursor(screen.mouse().filter(|_| active));
                screen.system_cursor(!owns_pointer);
                let before = Instant::now();
                let instant = self.epoch.elapsed();
                let pixels = cozy.compose(&mut self.menu, instant, screen.has_gpu());
                if timing {
                    paint += before.elapsed();
                    frames += 1;
                    if frames == 120 {
                        eprintln!(
                            "Cozy {:?} paint={:.3}ms fps={:.2}",
                            self.menu.size(),
                            paint.as_secs_f64() * 1000. / 120.,
                            120. / start.elapsed().as_secs_f64()
                        );
                        start = Instant::now();
                        frames = 0;
                        paint = Duration::ZERO;
                    }
                }
                match pixels {
                    coloniae_gl_present::Pixels::Rgb(rgb) => screen.present(rgb)?,
                    frame if !screen.present_layers(frame) => {
                        screen.present(cozy.draw(&mut self.menu, instant))?
                    }
                    _ => {}
                }
                if !active {
                    std::thread::sleep(Duration::from_millis(100));
                }
            } else {
                screen.present(self.menu.draw())?;
            }
        }
        Ok(StartAction::Quit)
    }

    fn switch_profile(
        &mut self,
        root: &Path,
        audio: &mut Audio,
        options: &mut display::Options,
        next: VisualProfile,
    ) -> Result<()> {
        // Prepare the replacement before changing either the active pack
        // or language. Failure leaves the existing options page usable.
        let language = audio.language_for(next);
        let replacement = (language != self.menu.language())
            .then(|| Startup::localized(root, language))
            .transpose()?;
        options.select(next)?;
        audio.follow_profile(next);
        if let Some(mut menu) = replacement {
            menu.set_resolution(self.menu.resolution());
            self.menu = menu;
            self.progress(root);
        }
        self.menu.options();
        self.cozy = shell(options);
        if let Some(cozy) = &mut self.cozy {
            cozy.enter(&mut self.menu, continue_slot(root));
        }
        Ok(())
    }

    fn progress(&mut self, root: &Path) {
        let read = |r: std::io::Result<u16>, fallback| {
            r.unwrap_or_else(|e| {
                eprintln!("Cannot read campaign profile: {e}");
                fallback
            })
        };
        if let Some(c) = &mut self.cozy {
            c.roman_completed(read(missions::roman_completed(), 0))
        }
        self.menu.campaigns(missions::listings(root));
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
        StartAction::Native(key) => launch.native = Some(key),
        StartAction::Campaign(world, n) => launch.chapter = Some((world, n)),
        StartAction::Play(path, mut config) => {
            if config.randomized() {
                // Resolve this single host input once. From here on replay
                // and restore use only the seed in the selected options.
                #[cfg(unix)]
                let seed = {
                    use std::io::Read;
                    let mut seed = [0; 4];
                    std::fs::File::open("/dev/urandom")?.read_exact(&mut seed)?;
                    u32::from_le_bytes(seed)
                };
                #[cfg(windows)]
                let seed = windows::seed()?;
                config = config.with_seed(seed);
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

// Use the very same map, mission and resume checks as an actual launch.
// A readable header or a matching sidecar alone does not establish compatibility.
fn compatible(root: &Path, source: &Path) -> Result<()> {
    let (save, path) = files::startup(source, root, None)?;
    let spec = save.mission_base(root)?;
    let mut map = Map::load(&path)?;
    let rules = WorldRules::load(root)?;
    let mut base = settlement(root, &mut map, &rules, spec, None)?;
    base.initialize_reserve();
    save.resume(&base)?;
    Ok(())
}

fn continue_slot(root: &Path) -> Option<usize> {
    Files::new(root, Path::new(""), true).newest_matching(|source| compatible(root, source).is_ok())
}

fn shell(options: &display::Options) -> Option<CozyMenu> {
    if options.visuals.profile() != VisualProfile::Cozy {
        return None;
    }
    match options
        .pack_directory()
        .and_then(|dir| Ok(CozyMenu::with_visuals(&dir, &options.visuals)?))
    {
        Ok(mut menu) => {
            menu.state_directory(user_data::state_dir());
            menu.roman_completed(missions::roman_completed().unwrap_or_default());
            Some(menu)
        }
        Err(e) => {
            eprintln!("Cozy menu unavailable, retaining installed launcher: {e}");
            None
        }
    }
}

pub fn run(root: PathBuf, audio: &mut Audio, video: &mut Video) -> Result<()> {
    audio.follow_profile(video.overrides.visuals.profile());
    let mut host = Launcher {
        cozy: shell(&video.overrides),
        epoch: Instant::now(),
        menu: Startup::localized(&root, audio.language())?,
        phase: 0,
    };
    host.menu.set_resolution(video.mode);
    host.progress(&root);
    if let Some(cozy) = &mut host.cozy {
        cozy.enter(&mut host.menu, continue_slot(&root))
    }
    loop {
        let current = video.overrides.visuals.profile();
        host.menu.set_visual_profile(current);
        host.menu.configure(audio.display().ui_scale);
        let action = host.next(audio, video)?;
        if action == StartAction::VisualStyle {
            use coloniae::assets::VisualProfile::*;
            let next = match current {
                Gold => Cozy,
                Cozy => Gold,
            };
            if let Err(e) = host.switch_profile(&root, audio, &mut video.overrides, next) {
                eprintln!("Cannot switch visual style: {e}");
                if let Some(cozy) = &mut host.cozy {
                    cozy.setting_failed(&mut host.menu, &action);
                } else {
                    host.menu.failed();
                }
            }
            continue;
        }
        if action == StartAction::Scale {
            audio.set_ui_scale(audio.display().ui_scale.next());
            continue;
        }
        let language = match action {
            StartAction::Language => Some(audio.language().other()),
            StartAction::ChooseLanguage(lang) => Some(lang),
            _ => None,
        };
        if let Some(language) = language {
            if language == audio.language() {
                audio.set_language(language);
                continue;
            }
            match Startup::localized(&root, language) {
                Ok(mut menu) => {
                    menu.set_resolution(host.menu.resolution());
                    menu.options();
                    host.menu = menu;
                    host.progress(&root);
                    if let Some(cozy) = &mut host.cozy {
                        cozy.localized(&mut host.menu)
                    }
                    audio.set_language(language);
                }
                Err(e) => {
                    eprintln!("Cannot switch language: {e}");
                    if let Some(cozy) = &mut host.cozy {
                        cozy.setting_failed(&mut host.menu, &action);
                    }
                }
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
            if let Some(cozy) = &mut host.cozy {
                cozy.refresh_resume(
                    files.newest_matching(|source| compatible(&root, source).is_ok()),
                );
                cozy.open_saves(&mut host.menu, files.browse());
                continue;
            }
            host.menu.open_load(files.open(FileMode::Load));
            continue;
        }
        let loading_slot = matches!(action, StartAction::Slot(_));
        match selection(action, &files)
            .and_then(|opts| session(&root, opts, Some(&mut host), audio, video))
        {
            Ok(Exit::Quit) => break,
            Ok(end) => {
                if host.menu.language() != audio.language() {
                    host.menu = Startup::localized(&root, audio.language())?;
                    host.menu.set_resolution(video.mode);
                }
                host.progress(&root);
                host.menu.returned(if let Exit::Won(world, n) = end {
                    Some((world, n))
                } else {
                    None
                });
                if let Some(cozy) = &mut host.cozy {
                    cozy.enter(&mut host.menu, continue_slot(&root))
                }
            }
            Err(e) => {
                eprintln!("Cannot launch game: {e}");
                if let Some(cozy) = &mut host.cozy {
                    if loading_slot {
                        // A file can disappear or be replaced after preflight.
                        // Update the offer, but never silently load a different slot.
                        let current = Files::new(&root, Path::new(""), true);
                        cozy.refresh_resume(
                            current.newest_matching(|p| compatible(&root, p).is_ok()),
                        );
                        if cozy.expected_snapshot().is_some() {
                            host.menu.failed();
                            cozy.open_saves(&mut host.menu, current.browse());
                            continue;
                        }
                    }
                    if let Some(dialog) = host.menu.dialog() {
                        // Only the dialog rectangle is composited over the bay.
                        dialog.message = "startup.error".into();
                        continue;
                    }
                }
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
    use coloniae::sim::replay::save::Save;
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
    for (play, chapter, path) in [
        ((120, 423), None, "DATA/MAPS4/KARTE01.WLD"),
        ((315, 270), Some((false, 1)), "DATA/MAPS/MISS200.WLD"),
        ((315, 390), Some((true, 1)), "DATA/MAPS2/EUROPE.WLD"),
    ] {
        if let Some((world, _)) = chapter {
            click(&mut menu, 120, 160);
            click(&mut menu, 315, if world { 160 } else { 135 });
        } else {
            click(&mut menu, 120, 265);
        }
        for _ in 0..4 {
            menu.draw();
        }
        let request = click(&mut menu, play.0, play.1).unwrap();
        compare(selection(request, &files).unwrap(), chapter, path);
        menu.returned(None);
    }
    for _ in 0..4 {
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
    pub prepared: coloniae::sim::replay::save::Prepared,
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
        save: coloniae::sim::replay::save::Save,
        override_map: Option<PathBuf>,
        visuals: &coloniae::assets::Visuals,
        language: coloniae::assets::Language,
        (size, scale): (Resolution, coloniae::render::UiScale),
    ) -> Result<Self> {
        let path = files::resolve(&save, root, override_map)?;
        let spec = save.mission_base(root)?;
        let economy = save.scenario() == Scenario::Economy;
        let mut files = Files::new(root, &path, true);
        files.restore_interval(source, &save);
        let map = Map::load(&path)?;
        let graphics = Graphics::load(root, map.set)?.with_visuals(visuals);
        let sprites = FlagSprites::load(root, map.set)?;
        let workers = Workers::load(root, &graphics, &sprites)?;
        let mut desktop = None;
        let prepared = coloniae::sim::replay::save::Prepared::new(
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
    use coloniae::sim::replay::save::Save;
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut launch = Startup::load(&root).unwrap();
    launch.key(Key::Space);
    launch.input(Some((120, 265)), true, false);
    launch.input(Some((120, 265)), false, false);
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
            &Default::default(),
            coloniae::assets::Language::En,
            (size, coloniae::render::UiScale::Large),
        )
        .unwrap();
        assert_eq!(session.desktop.language(), coloniae::assets::Language::En);
        assert_eq!(session.desktop.ui_scale(), coloniae::render::UiScale::Large);
        let mut live = session.prepared.take().unwrap();
        assert_eq!(live.checkpoint(), run.checkpoint());
        if let Some(bad) = previous.as_deref() {
            let before = live.checkpoint();
            assert!(Candidate::load(
                &root,
                source,
                Save::decode(bad).unwrap(),
                Some(root.join(path)),
                &Default::default(),
                coloniae::assets::Language::De,
                (size, coloniae::render::UiScale::Auto)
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

#[test]
#[ignore = "requires German Gold and the external v1 Die Schuhe campaign"]
fn native_campaign_menu_launch_and_resume() {
    use coloniae::sim::replay::save::Save;
    use coloniae::sim::replay::Stamp;
    let root = PathBuf::from(env::var_os("S2_DATA").unwrap());
    let mut menu = Startup::load(&root).unwrap();
    let books = missions::listings(&root);
    let i = books
        .iter()
        .position(|book| {
            book.missions
                .iter()
                .any(|m| m.key.campaign == "tyrannus" && m.key.mission == "die_schuhe")
        })
        .unwrap();
    menu.campaigns(books);
    menu.key(Key::Space);
    menu.key(Key::Down);
    menu.key(Key::Enter);
    for _ in 0..i + 3 {
        menu.key(Key::Down);
    }
    menu.key(Key::Enter);
    assert_eq!(menu.screen(), coloniae::render::StartScreen::Missions(i));
    menu.key(Key::Down);
    let action = menu.key(Key::Enter).unwrap();
    let files = Files::new(&root, Path::new(""), false);
    let key = selection(action, &files).unwrap().native.unwrap();
    let spec = key.load(&root).unwrap();
    let name = spec.path();
    let path = key.map_path(&name).unwrap();
    let mut map = Map::load(&path).unwrap();
    let rules = WorldRules::load(&root).unwrap();
    let mut live = settlement(&root, &mut map, &rules, Some(spec), None).unwrap();
    let home = live.logistics().unwrap().depot();
    assert_eq!(home.position, Node { x: 63, y: 49 });
    assert_eq!((home.stock.boards(), home.stock.helpers()), (22, 26));
    let campaign = live.campaign().unwrap();
    assert_eq!(campaign.opponents().count(), 5);
    assert_eq!(campaign.diary(), Some(0));
    assert!(campaign.briefing().unwrap().0.starts_with(b"Bis jetzt"));
    live.initialize_reserve();
    live.schedule(
        Stamp {
            tick: 1,
            sequence: 0,
        },
        Command::Campaign(Order::Continue),
    )
    .unwrap();
    for _ in 0..48 {
        live.step();
    }
    assert!(live.campaign().unwrap().diary().is_none());
    let bytes = Save::capture(&live, &name, Scenario::Settlement)
        .unwrap()
        .encode()
        .unwrap();
    assert_eq!(bytes[8..10], 22u16.to_le_bytes());
    let save = Save::decode(&bytes).unwrap();
    assert_eq!(save.native_key(), Some(&key));
    assert_eq!(save.mission(), None);
    let mut replacement = Candidate::load(
        &root,
        Path::new("test.s2rs"),
        save,
        None,
        &Default::default(),
        coloniae::assets::Language::En,
        (Resolution::VGA, coloniae::render::UiScale::Auto),
    )
    .unwrap();
    let mut resumed = replacement.prepared.take().unwrap();
    assert_eq!(live.checkpoint(), resumed.checkpoint());
    for _ in 0..100 {
        assert_eq!(live.step(), resumed.step());
    }
    assert_eq!(live.checkpoint(), resumed.checkpoint());
}
